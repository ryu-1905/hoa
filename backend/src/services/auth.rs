use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use chrono::{Duration, Utc};
use rand::Rng;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    error::AppError,
    models::auth::{
        AuthResponse, ChangePasswordRequest, LoginRequest, PublicUser, RegisterRequest,
        UpdateProfileRequest, UserRow,
    },
    repositories,
};

const SESSION_TTL_DAYS: i64 = 30;

fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

fn is_valid_email(email: &str) -> bool {
    let mut parts = email.split('@');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(local), Some(domain), None) => {
            !local.is_empty() && !domain.is_empty() && domain.contains('.') && !email.contains(' ')
        }
        _ => false,
    }
}

pub fn hash_token(raw_token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw_token.as_bytes());
    hex::encode(hasher.finalize())
}

fn generate_session_token() -> (String, String) {
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    let raw = hex::encode(bytes);
    let hashed = hash_token(&raw);
    (raw, hashed)
}

async fn hash_password(password: String) -> Result<String, AppError> {
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|h| h.to_string())
            .map_err(|err| {
                tracing::error!(error = %err, "argon2 hash error");
                AppError::Internal("Không thể mã hóa mật khẩu.".to_string())
            })
    })
    .await
    .map_err(|err| {
        tracing::error!(error = %err, "join error during password hashing");
        AppError::Internal("Lỗi máy chủ nội bộ.".to_string())
    })?
}

async fn verify_password(password: String, password_hash: String) -> Result<bool, AppError> {
    tokio::task::spawn_blocking(move || {
        let parsed = PasswordHash::new(&password_hash).map_err(|err| {
            tracing::error!(error = %err, "invalid password hash stored in DB");
            AppError::Internal("Lỗi máy chủ nội bộ.".to_string())
        })?;

        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok())
    })
    .await
    .map_err(|err| {
        tracing::error!(error = %err, "join error during password verification");
        AppError::Internal("Lỗi máy chủ nội bộ.".to_string())
    })?
}

pub async fn authenticate_session(
    pool: &PgPool,
    raw_token: &str,
) -> Result<(String, UserRow), AppError> {
    let token_hash = hash_token(raw_token);
    let user_id = repositories::auth::find_session_user_id(pool, &token_hash)
        .await?
        .ok_or_else(|| {
            AppError::Unauthorized("Phiên đăng nhập không hợp lệ hoặc đã hết hạn.".to_string())
        })?;

    let user = repositories::auth::find_user_by_id(pool, user_id)
        .await?
        .ok_or_else(|| {
            AppError::Unauthorized("Phiên đăng nhập không hợp lệ hoặc đã hết hạn.".to_string())
        })?;

    Ok((token_hash, user))
}

pub async fn register(pool: &PgPool, req: RegisterRequest) -> Result<AuthResponse, AppError> {
    let nickname = req.nickname.trim().to_string();
    let email = normalize_email(&req.email);
    let password = req.password;

    if nickname.chars().count() < 2 || nickname.chars().count() > 50 {
        return Err(AppError::BadRequest(
            "Biệt danh cần từ 2 đến 50 ký tự.".to_string(),
        ));
    }

    if !is_valid_email(&email) {
        return Err(AppError::BadRequest(
            "Email không đúng định dạng.".to_string(),
        ));
    }

    if password.chars().count() < 6 || password.chars().count() > 128 {
        return Err(AppError::BadRequest(
            "Mật khẩu cần từ 6 đến 128 ký tự.".to_string(),
        ));
    }

    let password_hash = hash_password(password).await?;
    let (session_token, token_hash) = generate_session_token();
    let expires_at = Utc::now() + Duration::days(SESSION_TTL_DAYS);

    let mut tx = pool.begin().await?;
    let user =
        match repositories::auth::create_user(&mut *tx, &nickname, &email, &password_hash).await {
            Ok(user) => user,
            Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("23505") => {
                tracing::warn!("registration conflict: email already exists");
                return Err(AppError::Conflict("Email này đã được đăng ký.".to_string()));
            }
            Err(err) => return Err(err.into()),
        };

    repositories::auth::create_session(&mut *tx, &token_hash, user.id, expires_at).await?;
    tx.commit().await?;
    tracing::info!(user_id = %user.id, "user registered");

    Ok(AuthResponse {
        user: user.into(),
        session_token,
        expires_at,
    })
}

pub async fn login(pool: &PgPool, req: LoginRequest) -> Result<AuthResponse, AppError> {
    let email = normalize_email(&req.email);
    let password = req.password;

    if !is_valid_email(&email) || password.is_empty() {
        return Err(AppError::Unauthorized(
            "Email hoặc mật khẩu không chính xác.".to_string(),
        ));
    }

    let user = repositories::auth::find_user_by_email(pool, &email)
        .await?
        .ok_or_else(|| {
            tracing::warn!("login failed: invalid credentials");
            AppError::Unauthorized("Email hoặc mật khẩu không chính xác.".to_string())
        })?;

    let valid = verify_password(password, user.password_hash.clone()).await?;
    if !valid {
        tracing::warn!("login failed: invalid credentials");
        return Err(AppError::Unauthorized(
            "Email hoặc mật khẩu không chính xác.".to_string(),
        ));
    }

    let (session_token, token_hash) = generate_session_token();
    let expires_at = Utc::now() + Duration::days(SESSION_TTL_DAYS);

    repositories::auth::create_session(pool, &token_hash, user.id, expires_at).await?;
    tracing::info!(user_id = %user.id, "user logged in");

    Ok(AuthResponse {
        user: user.into(),
        session_token,
        expires_at,
    })
}

pub async fn logout(pool: &PgPool, raw_token: &str) -> Result<(), AppError> {
    let token_hash = hash_token(raw_token);
    repositories::auth::delete_session(pool, &token_hash).await?;
    tracing::info!("session logged out");
    Ok(())
}

pub async fn update_profile(
    pool: &PgPool,
    user_id: Uuid,
    req: UpdateProfileRequest,
) -> Result<PublicUser, AppError> {
    let nickname = req.nickname.trim().to_string();
    if nickname.chars().count() < 2 || nickname.chars().count() > 50 {
        return Err(AppError::BadRequest(
            "Biệt danh cần từ 2 đến 50 ký tự.".to_string(),
        ));
    }

    let updated = repositories::auth::update_user_nickname(pool, user_id, &nickname).await?;
    tracing::info!(user_id = %user_id, "user profile updated");
    Ok(updated.into())
}

pub async fn change_password(
    pool: &PgPool,
    user: UserRow,
    keep_token_hash: &str,
    req: ChangePasswordRequest,
) -> Result<(), AppError> {
    if req.current_password.is_empty() {
        return Err(AppError::BadRequest(
            "Vui lòng nhập mật khẩu hiện tại.".to_string(),
        ));
    }

    if req.new_password.chars().count() < 6 || req.new_password.chars().count() > 128 {
        return Err(AppError::BadRequest(
            "Mật khẩu mới cần từ 6 đến 128 ký tự.".to_string(),
        ));
    }

    if req.current_password == req.new_password {
        return Err(AppError::BadRequest(
            "Mật khẩu mới phải khác mật khẩu hiện tại.".to_string(),
        ));
    }

    let valid = verify_password(req.current_password, user.password_hash).await?;
    if !valid {
        tracing::warn!(user_id = %user.id, "change password failed: incorrect current password");
        return Err(AppError::BadRequest(
            "Mật khẩu hiện tại không chính xác.".to_string(),
        ));
    }

    let new_hash = hash_password(req.new_password).await?;
    let mut tx = pool.begin().await?;
    repositories::auth::update_user_password(&mut *tx, user.id, &new_hash).await?;
    repositories::auth::delete_other_sessions(&mut *tx, user.id, keep_token_hash).await?;
    tx.commit().await?;
    tracing::info!(user_id = %user.id, "password changed and other sessions revoked");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_email_trims_and_lowercases() {
        assert_eq!(
            normalize_email("  Alice.DEV@Example.COM "),
            "alice.dev@example.com"
        );
    }

    #[test]
    fn is_valid_email_checks_basic_format() {
        assert!(is_valid_email("user@example.com"));
        assert!(!is_valid_email(""));
        assert!(!is_valid_email("userexample.com"));
        assert!(!is_valid_email("user@localhost"));
        assert!(!is_valid_email("a@b@c.com"));
        assert!(!is_valid_email("user name@example.com"));
    }

    #[test]
    fn hash_token_is_deterministic_sha256_hex() {
        let h1 = hash_token("sample-session-token");
        let h2 = hash_token("sample-session-token");
        let h3 = hash_token("other-token");
        assert_eq!(h1, h2);
        assert_ne!(h1, h3);
        assert_eq!(h1.len(), 64);
    }
}
