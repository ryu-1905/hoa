use std::collections::HashMap;

use chrono::{Duration, Utc};
use rand::RngExt;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    error::AppError,
    extractors::HouseholdContext,
    models::{
        auth::UserRow,
        inventory::{
            Household, HouseholdDetailResponse, HouseholdInvite, HouseholdMember,
            JoinHouseholdRequest, UpdateHouseholdRequest,
        },
    },
    repositories::{self, inventory::locations::NewDefaultLocation},
};

const INVITE_TTL_DAYS: i64 = 7;
const INVITE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

const DEFAULT_LOCATIONS: [(&str, i32, i32, i32, i32, &str); 6] = [
    ("Tủ lạnh", 0, 0, 2, 2, "sky"),
    ("Ngăn đá", 2, 0, 2, 2, "cyan"),
    ("Tủ bếp", 4, 0, 4, 2, "amber"),
    ("Nhà tắm", 0, 2, 3, 2, "teal"),
    ("Tủ thuốc", 3, 2, 2, 2, "rose"),
    ("Kho", 5, 2, 3, 2, "indigo"),
];

fn generate_invite_code() -> String {
    let mut rng = rand::rng();
    let chars: Vec<char> = (0..8)
        .map(|_| INVITE_ALPHABET[rng.random_range(0..INVITE_ALPHABET.len())] as char)
        .collect();
    format!(
        "{}-{}",
        chars[..4].iter().collect::<String>(),
        chars[4..].iter().collect::<String>()
    )
}

pub async fn ensure_user_household(
    pool: &PgPool,
    user_id: Uuid,
    nickname: &str,
) -> Result<(Household, String), AppError> {
    if let Some((household_id, role)) =
        repositories::inventory::household::find_membership_by_user(pool, user_id).await?
        && let Some(household) =
            repositories::inventory::household::find_household_by_id(pool, household_id).await?
    {
        return Ok((household, role));
    }

    let mut tx = pool.begin().await?;
    repositories::inventory::household::lock_user_household_creation(&mut *tx, user_id).await?;

    if let Some((household_id, role)) =
        repositories::inventory::household::find_membership_by_user(&mut *tx, user_id).await?
        && let Some(household) =
            repositories::inventory::household::find_household_by_id(&mut *tx, household_id).await?
    {
        tx.commit().await?;
        return Ok((household, role));
    }

    let household_name = format!("Nhà của {nickname}");
    let household =
        repositories::inventory::household::create_household(&mut *tx, &household_name).await?;

    repositories::inventory::household::insert_member(&mut *tx, household.id, user_id, "owner")
        .await?;

    for (idx, (loc_name, map_x, map_y, map_w, map_h, map_color)) in
        DEFAULT_LOCATIONS.iter().enumerate()
    {
        repositories::inventory::locations::create_location_with_layout(
            &mut *tx,
            NewDefaultLocation {
                household_id: household.id,
                name: loc_name,
                sort_order: (idx + 1) as i32,
                floor: 1,
                map_x: *map_x,
                map_y: *map_y,
                map_w: *map_w,
                map_h: *map_h,
                map_color,
            },
        )
        .await?;
    }

    tx.commit().await?;
    tracing::info!(user_id = %user_id, household_id = %household.id, "created default household");
    Ok((household, "owner".to_string()))
}

pub async fn get_household_detail(
    ctx: &HouseholdContext,
) -> Result<HouseholdDetailResponse, AppError> {
    let is_owner = ctx.role == "owner";
    let (member_rows, invites) = tokio::try_join!(
        repositories::inventory::household::list_members(&ctx.pool, ctx.household.id),
        async {
            if is_owner {
                repositories::inventory::household::list_active_invites(&ctx.pool, ctx.household.id)
                    .await
            } else {
                Ok(Vec::new())
            }
        }
    )?;

    let user_ids: Vec<Uuid> = member_rows.iter().map(|m| m.user_id).collect();
    let users = repositories::auth::find_users_by_ids(&ctx.pool, &user_ids).await?;
    let user_map: HashMap<Uuid, UserRow> = users.into_iter().map(|u| (u.id, u)).collect();

    let mut members: Vec<HouseholdMember> = member_rows
        .into_iter()
        .filter_map(|row| {
            let user = user_map.get(&row.user_id)?;
            Some(HouseholdMember {
                user_id: row.user_id,
                nickname: user.nickname.clone(),
                email: user.email.clone(),
                role: row.role,
                joined_at: row.joined_at,
            })
        })
        .collect();

    members.sort_by_key(|m| (if m.role == "owner" { 0u8 } else { 1u8 }, m.joined_at));

    Ok(HouseholdDetailResponse {
        household: ctx.household.clone(),
        current_user_role: ctx.role.clone(),
        members,
        invites,
    })
}

pub async fn update_household_name(
    ctx: &HouseholdContext,
    req: UpdateHouseholdRequest,
) -> Result<Household, AppError> {
    ctx.require_owner()?;

    let name = req.name.trim().to_string();
    let len = name.chars().count();
    if !(1..=80).contains(&len) {
        return Err(AppError::BadRequest(
            "Tên hộ gia đình cần từ 1 đến 80 ký tự.".to_string(),
        ));
    }

    let updated = repositories::inventory::household::update_household_name(
        &ctx.pool,
        ctx.household.id,
        &name,
    )
    .await?;
    tracing::info!(household_id = %ctx.household.id, user_id = %ctx.user.id, "household renamed");
    Ok(updated)
}

pub async fn create_invite(ctx: &HouseholdContext) -> Result<HouseholdInvite, AppError> {
    ctx.require_owner()?;

    let expires_at = Utc::now() + Duration::days(INVITE_TTL_DAYS);
    for _ in 0..5 {
        let code = generate_invite_code();
        match repositories::inventory::household::create_invite(
            &ctx.pool,
            &code,
            ctx.household.id,
            ctx.user.id,
            expires_at,
        )
        .await
        {
            Ok(invite) => {
                tracing::info!(
                    household_id = %ctx.household.id,
                    user_id = %ctx.user.id,
                    expires_at = %invite.expires_at,
                    "household invite created"
                );
                return Ok(invite);
            }
            Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("23505") => {
                continue;
            }
            Err(err) => return Err(err.into()),
        }
    }

    Err(AppError::Internal(
        "Không thể tạo mã mời, vui lòng thử lại.".to_string(),
    ))
}

pub async fn delete_invite(ctx: &HouseholdContext, code: &str) -> Result<(), AppError> {
    ctx.require_owner()?;

    let normalized = code.trim().to_uppercase();
    let deleted =
        repositories::inventory::household::delete_invite(&ctx.pool, ctx.household.id, &normalized)
            .await?;
    if !deleted {
        return Err(AppError::NotFound("Không tìm thấy mã mời.".to_string()));
    }
    tracing::info!(household_id = %ctx.household.id, user_id = %ctx.user.id, "household invite revoked");
    Ok(())
}

pub async fn join_household(
    ctx: &HouseholdContext,
    req: JoinHouseholdRequest,
) -> Result<Household, AppError> {
    let code = req.code.trim().to_uppercase();
    if code.is_empty() {
        return Err(AppError::BadRequest("Vui lòng nhập mã mời.".to_string()));
    }

    let (_, target_household_id) =
        repositories::inventory::household::find_active_invite_by_code(&ctx.pool, &code)
            .await?
            .ok_or_else(|| {
                AppError::BadRequest("Mã mời không hợp lệ hoặc đã hết hạn.".to_string())
            })?;

    if target_household_id == ctx.household.id {
        return Err(AppError::Conflict(
            "Bạn đã ở trong hộ gia đình này rồi.".to_string(),
        ));
    }

    let mut tx = ctx.pool.begin().await?;
    let member_count =
        repositories::inventory::household::count_members(&mut *tx, ctx.household.id).await?;
    if ctx.role == "owner" && member_count > 1 {
        return Err(AppError::BadRequest(
            "Hộ gia đình hiện tại vẫn còn thành viên khác. Hãy xóa các thành viên trước khi chuyển sang nhà mới."
                .to_string(),
        ));
    }

    let old_household_ids =
        repositories::inventory::household::list_user_household_ids(&mut *tx, ctx.user.id).await?;

    repositories::inventory::household::delete_user_memberships(&mut *tx, ctx.user.id).await?;

    for old_id in old_household_ids {
        if old_id != target_household_id {
            let remaining =
                repositories::inventory::household::count_members(&mut *tx, old_id).await?;
            if remaining == 0 {
                repositories::inventory::household::delete_household(&mut *tx, old_id).await?;
            }
        }
    }

    repositories::inventory::household::insert_member(
        &mut *tx,
        target_household_id,
        ctx.user.id,
        "member",
    )
    .await?;

    let joined =
        repositories::inventory::household::find_household_by_id(&mut *tx, target_household_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Không tìm thấy hộ gia đình.".to_string()))?;

    tx.commit().await?;
    tracing::info!(
        user_id = %ctx.user.id,
        from_household_id = %ctx.household.id,
        to_household_id = %joined.id,
        "user joined household"
    );
    Ok(joined)
}

pub async fn remove_or_leave_member(
    ctx: &HouseholdContext,
    target_user_id: Uuid,
) -> Result<(), AppError> {
    if target_user_id == ctx.user.id {
        if ctx.role == "owner" {
            return Err(AppError::BadRequest(
                "Chủ hộ không thể tự rời hộ gia đình.".to_string(),
            ));
        }
    } else {
        ctx.require_owner()?;
    }

    let removed = repositories::inventory::household::remove_member(
        &ctx.pool,
        ctx.household.id,
        target_user_id,
    )
    .await?;
    if !removed {
        return Err(AppError::NotFound("Không tìm thấy thành viên.".to_string()));
    }
    tracing::info!(
        household_id = %ctx.household.id,
        actor_id = %ctx.user.id,
        target_user_id = %target_user_id,
        "member removed or left household"
    );
    Ok(())
}
