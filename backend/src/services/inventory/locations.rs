use uuid::Uuid;

use crate::{
    error::AppError,
    extractors::HouseholdContext,
    models::inventory::{
        CreateLocationRequest, Location, LocationsResponse, UpdateLocationLayoutRequest,
        UpdateLocationRequest,
    },
    repositories::inventory::locations::{self, LocationLayoutUpdate},
};

const MAP_GRID_SIZE: i32 = 8;
const ALLOWED_MAP_COLORS: [&str; 8] = [
    "indigo", "sky", "cyan", "teal", "emerald", "amber", "rose", "violet",
];

#[derive(Clone, Copy)]
struct MapRect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

fn rects_overlap(a: MapRect, b: MapRect) -> bool {
    a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
}

fn validate_location_name(raw: &str) -> Result<String, AppError> {
    let name = raw.trim().to_string();
    let len = name.chars().count();
    if !(1..=50).contains(&len) {
        return Err(AppError::BadRequest(
            "Tên vị trí cần từ 1 đến 50 ký tự.".to_string(),
        ));
    }
    Ok(name)
}

pub async fn list_locations(ctx: &HouseholdContext) -> Result<LocationsResponse, AppError> {
    let list = locations::list_locations(&ctx.pool, ctx.household.id).await?;
    Ok(LocationsResponse {
        household: ctx.household.clone(),
        locations: list,
    })
}

pub async fn create_location(
    ctx: &HouseholdContext,
    req: CreateLocationRequest,
) -> Result<Location, AppError> {
    let name = validate_location_name(&req.name)?;
    let existing = locations::list_locations(&ctx.pool, ctx.household.id).await?;
    let next_order = existing.iter().map(|l| l.sort_order).max().unwrap_or(0) + 1;

    match locations::create_location(&ctx.pool, ctx.household.id, &name, next_order).await {
        Ok(loc) => {
            tracing::info!(
                household_id = %ctx.household.id,
                location_id = %loc.id,
                user_id = %ctx.user.id,
                "location created"
            );
            Ok(loc)
        }
        Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("23505") => {
            Err(AppError::Conflict("Vị trí này đã tồn tại.".to_string()))
        }
        Err(err) => Err(err.into()),
    }
}

pub async fn update_location(
    ctx: &HouseholdContext,
    location_id: Uuid,
    req: UpdateLocationRequest,
) -> Result<Location, AppError> {
    let name = validate_location_name(&req.name)?;

    match locations::update_location(&ctx.pool, ctx.household.id, location_id, &name).await {
        Ok(Some(loc)) => {
            tracing::info!(
                household_id = %ctx.household.id,
                location_id = %loc.id,
                user_id = %ctx.user.id,
                "location updated"
            );
            Ok(loc)
        }
        Ok(None) => Err(AppError::NotFound("Không tìm thấy vị trí.".to_string())),
        Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("23505") => {
            Err(AppError::Conflict("Vị trí này đã tồn tại.".to_string()))
        }
        Err(err) => Err(err.into()),
    }
}

pub async fn delete_location(ctx: &HouseholdContext, location_id: Uuid) -> Result<(), AppError> {
    let deleted = locations::delete_location(&ctx.pool, ctx.household.id, location_id).await?;
    if !deleted {
        return Err(AppError::NotFound("Không tìm thấy vị trí.".to_string()));
    }
    tracing::info!(
        household_id = %ctx.household.id,
        location_id = %location_id,
        user_id = %ctx.user.id,
        "location deleted"
    );
    Ok(())
}

pub async fn update_location_layout(
    ctx: &HouseholdContext,
    location_id: Uuid,
    req: UpdateLocationLayoutRequest,
) -> Result<Location, AppError> {
    if !(1..=10).contains(&req.floor) {
        return Err(AppError::BadRequest("Số tầng cần từ 1 đến 10.".to_string()));
    }
    if !(1..=MAP_GRID_SIZE).contains(&req.map_w) || !(1..=MAP_GRID_SIZE).contains(&req.map_h) {
        return Err(AppError::BadRequest(
            "Kích thước khu vực cần từ 1 đến 8 ô.".to_string(),
        ));
    }

    let color = req
        .map_color
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .unwrap_or("indigo");
    if !ALLOWED_MAP_COLORS.contains(&color) {
        return Err(AppError::BadRequest(
            "Màu hiển thị không hợp lệ.".to_string(),
        ));
    }

    let coords = match (req.map_x, req.map_y) {
        (Some(x), Some(y)) => {
            if x < 0 || y < 0 || x + req.map_w > MAP_GRID_SIZE || y + req.map_h > MAP_GRID_SIZE {
                return Err(AppError::BadRequest(
                    "Vị trí nằm ngoài lưới 8×8.".to_string(),
                ));
            }
            Some((x, y))
        }
        (None, None) => None,
        _ => {
            return Err(AppError::BadRequest(
                "Tọa độ X và Y phải cùng được cung cấp hoặc cùng để trống.".to_string(),
            ));
        }
    };

    if let Some((x, y)) = coords {
        let all_locations = locations::list_locations(&ctx.pool, ctx.household.id).await?;
        for other in all_locations {
            if other.id == location_id || other.floor != req.floor {
                continue;
            }
            if let (Some(ox), Some(oy)) = (other.map_x, other.map_y)
                && rects_overlap(
                    MapRect {
                        x,
                        y,
                        w: req.map_w,
                        h: req.map_h,
                    },
                    MapRect {
                        x: ox,
                        y: oy,
                        w: other.map_w,
                        h: other.map_h,
                    },
                )
            {
                tracing::warn!(
                    household_id = %ctx.household.id,
                    location_id = %location_id,
                    conflict_location_id = %other.id,
                    floor = req.floor,
                    "location layout overlap conflict"
                );
                return Err(AppError::Conflict(format!(
                    "Vị trí này bị chồng lên \"{}\". Hãy chọn ô khác hoặc thu nhỏ kích thước.",
                    other.name
                )));
            }
        }
    }

    let updated = locations::update_location_layout(
        &ctx.pool,
        LocationLayoutUpdate {
            household_id: ctx.household.id,
            location_id,
            floor: req.floor,
            map_x: coords.map(|(x, _)| x),
            map_y: coords.map(|(_, y)| y),
            map_w: req.map_w,
            map_h: req.map_h,
            map_color: color,
        },
    )
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy vị trí.".to_string()))?;

    tracing::info!(
        household_id = %ctx.household.id,
        location_id = %location_id,
        user_id = %ctx.user.id,
        floor = req.floor,
        placed = coords.is_some(),
        "location layout updated"
    );
    Ok(updated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rects_overlap_detects_overlap_and_allows_touching_edges() {
        let base = MapRect {
            x: 0,
            y: 0,
            w: 2,
            h: 2,
        };
        assert!(rects_overlap(
            base,
            MapRect {
                x: 1,
                y: 1,
                w: 2,
                h: 2
            }
        ));
        assert!(rects_overlap(
            MapRect {
                x: 0,
                y: 0,
                w: 4,
                h: 4
            },
            MapRect {
                x: 1,
                y: 1,
                w: 1,
                h: 1
            }
        ));
        assert!(!rects_overlap(
            base,
            MapRect {
                x: 2,
                y: 0,
                w: 2,
                h: 2
            }
        ));
        assert!(!rects_overlap(
            base,
            MapRect {
                x: 0,
                y: 2,
                w: 2,
                h: 2
            }
        ));
        assert!(!rects_overlap(
            base,
            MapRect {
                x: 4,
                y: 4,
                w: 2,
                h: 2
            }
        ));
    }
}
