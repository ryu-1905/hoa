use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use backend::{config::Config, routes, state::AppState};
use http_body_util::BodyExt;
use rand::Rng;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

async fn setup_app() -> (Router, PgPool) {
    dotenvy::dotenv().ok();
    let config = Config::from_env();
    let state = AppState::new(&config);
    let pool = state
        .db
        .clone()
        .expect("DATABASE_URL must be configured for integration tests");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to apply migrations");

    let app = routes::create_router(state, &["http://localhost:5173".to_string()]);
    (app, pool)
}

fn unique_email(prefix: &str) -> String {
    let mut bytes = [0u8; 8];
    rand::rng().fill_bytes(&mut bytes);
    format!("{prefix}_{}@hoa.local", hex::encode(bytes))
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(tok) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }

    let req = if let Some(payload) = body {
        builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(payload.to_string()))
            .unwrap()
    } else {
        builder.body(Body::empty()).unwrap()
    };

    let response = app.clone().oneshot(req).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, json)
}

async fn register_user(
    app: &Router,
    nickname: &str,
    email: &str,
    password: &str,
) -> (Uuid, String) {
    let (status, body) = send_json(
        app,
        Method::POST,
        "/api/auth/register",
        None,
        Some(json!({
            "nickname": nickname,
            "email": email,
            "password": password,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "register failed: {body}");

    let user_id: Uuid = body["user"]["id"].as_str().unwrap().parse().unwrap();
    let token = body["session_token"].as_str().unwrap().to_string();
    (user_id, token)
}

async fn cleanup_test_users(pool: &PgPool, user_ids: &[Uuid]) {
    let household_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT household_id FROM household_members WHERE user_id = ANY($1)",
    )
    .bind(user_ids)
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    for hid in household_ids {
        let _ = sqlx::query("DELETE FROM households WHERE id = $1")
            .bind(hid)
            .execute(pool)
            .await;
    }

    let _ = sqlx::query("DELETE FROM users WHERE id = ANY($1)")
        .bind(user_ids)
        .execute(pool)
        .await;
}

#[tokio::test]
async fn health_and_cors_allowlist() {
    let (app, _pool) = setup_app().await;

    let allowed_req = Request::builder()
        .method(Method::GET)
        .uri("/health")
        .header(header::ORIGIN, "http://localhost:5173")
        .body(Body::empty())
        .unwrap();
    let allowed_res = app.clone().oneshot(allowed_req).await.unwrap();
    assert_eq!(allowed_res.status(), StatusCode::OK);
    assert_eq!(
        allowed_res
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .and_then(|v| v.to_str().ok()),
        Some("http://localhost:5173")
    );
    let body_bytes = allowed_res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(json["status"], "ok");
    assert_eq!(json["database"], "connected");

    let blocked_req = Request::builder()
        .method(Method::GET)
        .uri("/health")
        .header(header::ORIGIN, "https://evil.example")
        .body(Body::empty())
        .unwrap();
    let blocked_res = app.clone().oneshot(blocked_req).await.unwrap();
    assert_eq!(blocked_res.status(), StatusCode::OK);
    assert!(
        blocked_res
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none()
    );
}

#[tokio::test]
async fn auth_register_case_insensitive_conflict_and_password_revokes_other_sessions() {
    let (app, pool) = setup_app().await;
    let mixed_email = unique_email("AuthCase").to_uppercase();
    let lower_email = mixed_email.to_lowercase();

    let (user_id, session1) = register_user(&app, "Tester", &mixed_email, "secret123").await;

    let (dup_status, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/register",
        None,
        Some(json!({
            "nickname": "Dup",
            "email": lower_email,
            "password": "secret123",
        })),
    )
    .await;
    assert_eq!(dup_status, StatusCode::CONFLICT);

    let (bad_login, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/login",
        None,
        Some(json!({
            "email": lower_email,
            "password": "wrong-password",
        })),
    )
    .await;
    assert_eq!(bad_login, StatusCode::UNAUTHORIZED);

    let (login_status, login_body) = send_json(
        &app,
        Method::POST,
        "/api/auth/login",
        None,
        Some(json!({
            "email": lower_email,
            "password": "secret123",
        })),
    )
    .await;
    assert_eq!(login_status, StatusCode::OK);
    let session2 = login_body["session_token"].as_str().unwrap().to_string();

    let (pw_status, _) = send_json(
        &app,
        Method::PATCH,
        "/api/auth/password",
        Some(&session2),
        Some(json!({
            "current_password": "secret123",
            "new_password": "newpassword456",
        })),
    )
    .await;
    assert_eq!(pw_status, StatusCode::NO_CONTENT);

    let (s1_status, _) = send_json(&app, Method::GET, "/api/auth/me", Some(&session1), None).await;
    let (s2_status, _) = send_json(&app, Method::GET, "/api/auth/me", Some(&session2), None).await;
    assert_eq!(s1_status, StatusCode::UNAUTHORIZED);
    assert_eq!(s2_status, StatusCode::OK);

    cleanup_test_users(&pool, &[user_id]).await;
}

#[tokio::test]
async fn inventory_crud_adjust_clamps_to_zero_and_records_accurate_stock_logs() {
    let (app, pool) = setup_app().await;
    let (user_id, token) =
        register_user(&app, "InvTester", &unique_email("inv"), "secret123").await;

    let (create_status, created) = send_json(
        &app,
        Method::POST,
        "/api/inventory/items",
        Some(&token),
        Some(json!({
            "name": "Sữa tươi",
            "category": "Đồ uống",
            "quantity": 1,
            "unit": "hộp",
            "min_quantity": 2
        })),
    )
    .await;
    assert_eq!(create_status, StatusCode::CREATED);
    let item_id = created["item"]["id"].as_str().unwrap().to_string();

    // Decrement by 5 from 1 -> clamps to 0 and records actual_delta = -1.0
    let (dec_status, dec_body) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/inventory/items/{item_id}/adjust"),
        Some(&token),
        Some(json!({ "delta": -5 })),
    )
    .await;
    assert_eq!(dec_status, StatusCode::OK);
    assert_eq!(dec_body["item"]["quantity"].as_f64(), Some(0.0));

    let (inc_status, inc_body) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/inventory/items/{item_id}/adjust"),
        Some(&token),
        Some(json!({ "delta": 2 })),
    )
    .await;
    assert_eq!(inc_status, StatusCode::OK);
    assert_eq!(inc_body["item"]["quantity"].as_f64(), Some(2.0));

    let (upd_status, upd_body) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/inventory/items/{item_id}"),
        Some(&token),
        Some(json!({
            "name": "Sữa tươi ít đường",
            "category": "Đồ uống",
            "quantity": 5,
            "unit": "hộp",
            "min_quantity": 2
        })),
    )
    .await;
    assert_eq!(upd_status, StatusCode::OK);
    assert_eq!(upd_body["item"]["quantity"].as_f64(), Some(5.0));

    let (del_status, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/inventory/items/{item_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(del_status, StatusCode::NO_CONTENT);

    let (log_status, log_body) = send_json(
        &app,
        Method::GET,
        "/api/inventory/logs?limit=20",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(log_status, StatusCode::OK);
    let logs = log_body["logs"].as_array().unwrap();
    assert_eq!(logs.len(), 5);
    assert!(
        logs.iter()
            .any(|l| l["reason"] == "created" && l["delta"].as_f64() == Some(1.0))
    );
    assert!(
        logs.iter()
            .any(|l| l["reason"] == "used" && l["delta"].as_f64() == Some(-1.0))
    );
    assert!(
        logs.iter()
            .any(|l| l["reason"] == "purchased" && l["delta"].as_f64() == Some(2.0))
    );
    assert!(
        logs.iter()
            .any(|l| l["reason"] == "adjusted" && l["delta"].as_f64() == Some(3.0))
    );
    assert!(
        logs.iter()
            .any(|l| l["reason"] == "deleted" && l["delta"].as_f64() == Some(-5.0))
    );

    cleanup_test_users(&pool, &[user_id]).await;
}

#[tokio::test]
async fn shopping_complete_checked_syncs_inventory_and_clears_checked() {
    let (app, pool) = setup_app().await;
    let (user_id, token) =
        register_user(&app, "ShopTester", &unique_email("shop"), "secret123").await;

    let (_, created_item) = send_json(
        &app,
        Method::POST,
        "/api/inventory/items",
        Some(&token),
        Some(json!({
            "name": "Gạo",
            "quantity": 1,
            "unit": "kg",
            "min_quantity": 2
        })),
    )
    .await;
    let item_id = created_item["item"]["id"].as_str().unwrap().to_string();

    let (_, linked_shop) = send_json(
        &app,
        Method::POST,
        "/api/inventory/shopping",
        Some(&token),
        Some(json!({
            "item_id": item_id,
            "name": "Gạo",
            "quantity": 2,
            "unit": "kg"
        })),
    )
    .await;
    let linked_id = linked_shop["shopping_item"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let (_, new_shop) = send_json(
        &app,
        Method::POST,
        "/api/inventory/shopping",
        Some(&token),
        Some(json!({
            "name": "Hành lá",
            "quantity": 3,
            "unit": "bó"
        })),
    )
    .await;
    let new_shop_id = new_shop["shopping_item"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    for sid in [&linked_id, &new_shop_id] {
        let (tog_status, _) = send_json(
            &app,
            Method::PATCH,
            &format!("/api/inventory/shopping/{sid}/toggle"),
            Some(&token),
            Some(json!({ "is_checked": true })),
        )
        .await;
        assert_eq!(tog_status, StatusCode::OK);
    }

    let (sync_status, sync_body) = send_json(
        &app,
        Method::POST,
        "/api/inventory/shopping/complete-checked",
        Some(&token),
        Some(json!({ "create_missing_items": true })),
    )
    .await;
    assert_eq!(sync_status, StatusCode::OK);
    assert_eq!(sync_body["synced_count"].as_u64(), Some(2));

    let (_, inv_body) = send_json(
        &app,
        Method::GET,
        "/api/inventory/items",
        Some(&token),
        None,
    )
    .await;
    let items = inv_body["items"].as_array().unwrap();
    let rice = items.iter().find(|i| i["name"] == "Gạo").unwrap();
    let scallion = items.iter().find(|i| i["name"] == "Hành lá").unwrap();
    assert_eq!(rice["quantity"].as_f64(), Some(3.0));
    assert_eq!(scallion["quantity"].as_f64(), Some(3.0));

    let (_, shop_body) = send_json(
        &app,
        Method::GET,
        "/api/inventory/shopping",
        Some(&token),
        None,
    )
    .await;
    assert!(shop_body["shopping_items"].as_array().unwrap().is_empty());

    cleanup_test_users(&pool, &[user_id]).await;
}

#[tokio::test]
async fn location_map_layout_prevents_overlap_with_409() {
    let (app, pool) = setup_app().await;
    let (user_id, token) =
        register_user(&app, "MapTester", &unique_email("map"), "secret123").await;

    let (_, loc1) = send_json(
        &app,
        Method::POST,
        "/api/inventory/locations",
        Some(&token),
        Some(json!({ "name": "Phòng ngủ" })),
    )
    .await;
    let loc1_id = loc1["location"]["id"].as_str().unwrap().to_string();

    let (_, loc2) = send_json(
        &app,
        Method::POST,
        "/api/inventory/locations",
        Some(&token),
        Some(json!({ "name": "Ban công" })),
    )
    .await;
    let loc2_id = loc2["location"]["id"].as_str().unwrap().to_string();

    let (ok1, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/inventory/locations/{loc1_id}/layout"),
        Some(&token),
        Some(json!({ "floor": 2, "map_x": 0, "map_y": 0, "map_w": 2, "map_h": 2, "map_color": "sky" })),
    )
    .await;
    assert_eq!(ok1, StatusCode::OK);

    let (conflict, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/inventory/locations/{loc2_id}/layout"),
        Some(&token),
        Some(json!({ "floor": 2, "map_x": 1, "map_y": 1, "map_w": 2, "map_h": 2, "map_color": "amber" })),
    )
    .await;
    assert_eq!(conflict, StatusCode::CONFLICT);

    let (touching_ok, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/inventory/locations/{loc2_id}/layout"),
        Some(&token),
        Some(json!({ "floor": 2, "map_x": 2, "map_y": 0, "map_w": 2, "map_h": 2, "map_color": "amber" })),
    )
    .await;
    assert_eq!(touching_ok, StatusCode::OK);

    cleanup_test_users(&pool, &[user_id]).await;
}

#[tokio::test]
async fn household_invite_join_forbids_member_owner_actions_and_allows_leave() {
    let (app, pool) = setup_app().await;
    let (owner_id, owner_token) =
        register_user(&app, "Owner", &unique_email("owner"), "secret123").await;
    let (member_id, member_token) =
        register_user(&app, "Member", &unique_email("member"), "secret123").await;

    let (inv_status, inv_body) = send_json(
        &app,
        Method::POST,
        "/api/inventory/household/invites",
        Some(&owner_token),
        None,
    )
    .await;
    assert_eq!(inv_status, StatusCode::CREATED);
    let code = inv_body["invite"]["code"].as_str().unwrap().to_string();

    let (join_status, _) = send_json(
        &app,
        Method::POST,
        "/api/inventory/household/join",
        Some(&member_token),
        Some(json!({ "code": code })),
    )
    .await;
    assert_eq!(join_status, StatusCode::OK);

    let (rename_forbidden, _) = send_json(
        &app,
        Method::PATCH,
        "/api/inventory/household",
        Some(&member_token),
        Some(json!({ "name": "Hacked" })),
    )
    .await;
    assert_eq!(rename_forbidden, StatusCode::FORBIDDEN);

    let (invite_forbidden, _) = send_json(
        &app,
        Method::POST,
        "/api/inventory/household/invites",
        Some(&member_token),
        None,
    )
    .await;
    assert_eq!(invite_forbidden, StatusCode::FORBIDDEN);

    let (leave_status, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/inventory/household/members/{member_id}"),
        Some(&member_token),
        None,
    )
    .await;
    assert_eq!(leave_status, StatusCode::NO_CONTENT);

    cleanup_test_users(&pool, &[owner_id, member_id]).await;
}
