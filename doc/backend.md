# Hướng dẫn Backend (`backend/`)

## Cấu trúc phân tầng hiện tại

```text
backend/
├── Cargo.toml           # axum, tokio, sqlx (uuid/chrono/migrate), argon2, sha2, hex, rand, tower-http (cors/trace), tracing, tracing-subscriber, dotenvy
├── Cargo.lock
├── .env.example         # Mẫu PORT và DATABASE_URL
├── .env                 # Cấu hình thật trên máy (đã ignore trong backend/.gitignore)
├── .gitignore           # Ignore /target và .env
├── migrations/
│   ├── 20261225000001_create_users_and_sessions.sql
│   ├── 20261225000002_create_household_inventory.sql
│   ├── 20261225000003_create_shopping_logs_invites.sql
│   └── 20261225000004_add_location_map_layout.sql
├── README.md
└── src/
    ├── main.rs          # Entrypoint: nạp .env, tracing, Config, AppState, migrations, cleanup nền, Router & graceful shutdown
    ├── config.rs        # Đọc biến môi trường (PORT, DATABASE_URL, DB_MAX_CONNECTIONS, CORS_ALLOWED_ORIGINS, RUST_LOG)
    ├── state.rs         # AppState dùng chung (PgPool lazy với acquire/idle timeout)
    ├── error.rs         # AppError tập trung (400/401/403/404/409/500) -> JSON { "message": "..." }
    ├── extractors.rs    # Axum Extractors (DbPool, BearerToken, AuthSession, HouseholdContext)
    ├── models/          # Struct dữ liệu, row từng bảng & DTO request/response (auth, health, inventory)
    ├── repositories/    # SQL đơn giản từng bảng (nhận impl PgExecutor): auth, health, inventory/{items,locations,shopping,logs,household}
    ├── services/        # Điều phối transaction, tokio::try_join!, ghép dữ liệu & nghiệp vụ: auth, health, inventory/{items,locations,shopping,logs,household}
    └── routes/          # Tầng HTTP gọn nhẹ dùng Extractor: auth, health, inventory
```

Luồng xử lý chuẩn: `routes` → `services` → `repositories` (PostgreSQL), dùng chung `models` và `error::AppError`.

## Database schema (PostgreSQL 19, `uuidv7()`, tự chạy migrations khi startup)

### 1. Xác thực (`20261225000001`)
- **`users`**: `id UUID PRIMARY KEY DEFAULT uuidv7()`, `nickname`, `email` (`LOWER(btrim(email))` + `UNIQUE INDEX idx_users_email_lower`), `password_hash` (Argon2id trong `spawn_blocking`), `created_at`, `updated_at`.
- **`sessions`**: `token_hash TEXT PRIMARY KEY` (SHA-256 hex), `user_id` FK `ON DELETE CASCADE`, `expires_at` (TTL 30 ngày), `created_at`.

### 2. Kho gia đình (`20261225000002`)
- **`households`**: `id`, `name`, `created_at`, `updated_at`.
- **`household_members`**: PK `(household_id, user_id)`, `role` (`owner` | `member`), `joined_at`.
- **`locations`**: `id`, `household_id`, `name` (`UNIQUE` không phân biệt hoa/thường theo từng hộ gia đình), `sort_order`, `floor` (`1..=20`), `map_x` / `map_y` (`NULL` = chưa đặt lên sơ đồ), `map_w` / `map_h`, `map_color`, `created_at`. Tự tạo 6 vị trí mặc định trên Tầng 1 (lưới 8×8): *Tủ lạnh, Ngăn đá, Tủ bếp, Nhà tắm, Tủ thuốc, Kho*.
- **`items`**: `id`, `household_id`, `location_id` (`ON DELETE SET NULL`), `name`, `category`, `quantity` (`>= 0`), `unit`, `min_quantity` (`>= 0`, `0` = tắt cảnh báo), `expires_at` (`DATE`, partial index), `note`, `created_at`, `updated_at`.

### 3. Đi chợ, Lịch sử & Mời thành viên (`20261225000003`)
- **`shopping_items`**: `id`, `household_id`, `item_id` (`ON DELETE SET NULL`), `name`, `quantity` (`> 0`), `unit`, `is_checked`, `note`, `created_by`, `created_at`, `updated_at`.
- **`stock_logs`**: `id`, `household_id`, `item_id` (`ON DELETE SET NULL`), `item_name`, `unit`, `delta`, `quantity_after`, `reason` (`created` | `purchased` | `used` | `adjusted` | `expired` | `deleted`), `actor_id`, `actor_nickname`, `note`, `created_at`. Index `(household_id, created_at DESC)`.
- **`household_invites`**: `code TEXT PRIMARY KEY` (`XXXX-XXXX`), `household_id`, `created_by`, `expires_at` (TTL 7 ngày), `created_at`.

## Endpoint hiện có

### `GET /health`
Trả về `{"status":"ok","database":"connected" | "disconnected" | "unconfigured"}`.

### Nhóm `/api/auth/*`
- `POST /api/auth/register` (`201`) · `POST /api/auth/login` (`200`) · `GET /api/auth/me` (`200`) · `POST /api/auth/logout` (`204`)
- `PATCH /api/auth/profile` (`200`) · `PATCH /api/auth/password` (`204`, xóa mọi session khác)

### Nhóm `/api/inventory/*` (tất cả yêu cầu `Authorization: Bearer <token>`)
- **Tổng quan & Kho đồ:**
  - `GET /api/inventory/dashboard`
  - `GET / POST /api/inventory/items` · `PATCH / DELETE /api/inventory/items/{id}` · `PATCH /api/inventory/items/{id}/adjust`
  - `GET / POST /api/inventory/locations` · `PATCH / DELETE /api/inventory/locations/{id}` · `PATCH /api/inventory/locations/{id}/layout` (cập nhật tầng, tọa độ lưới 8×8, kích thước & màu; chặn chồng lấp với `409 Conflict`)
- **Danh sách đi chợ:**
  - `GET / POST /api/inventory/shopping`
  - `PATCH /api/inventory/shopping/{id}/toggle` · `DELETE /api/inventory/shopping/{id}`
  - `POST /api/inventory/shopping/restock` (nhập nhanh vào kho + xóa khỏi shopping list)
  - `POST /api/inventory/shopping/complete-checked` (đồng bộ tất cả món đã tích vào kho + ghi `stock_logs`)
- **Lịch sử nhập/xuất:**
  - `GET /api/inventory/logs?limit=80` (giới hạn `1..=200`)
- **Hộ gia đình & mã mời:**
  - `GET / PATCH /api/inventory/household`
  - `POST /api/inventory/household/invites` · `DELETE /api/inventory/household/invites/{code}`
  - `POST /api/inventory/household/join` (`{ code }`)
  - `DELETE /api/inventory/household/members/{user_id}` (chủ hộ xóa thành viên, hoặc thành viên tự rời)

Format lỗi JSON thống nhất qua `AppError`: `{ "message": "..." }`.

## Lưu ý bảo mật khi lên production

- Giới hạn CORS qua biến `CORS_ALLOWED_ORIGINS` trong `backend/.env` (nhiều domain phân cách bằng dấu phẩy; để trống sẽ chặn mọi cross-origin từ trình duyệt, chỉ phục vụ server-to-server).
- Đã tích hợp **structured logging (`tracing` + `tracing-subscriber` + `tower-http::trace::TraceLayer`)** cho từng HTTP request (`req_id`, `method`, `path`, `status`, `latency_ms`), `AppError` tập trung và các sự kiện nghiệp vụ (không log mật khẩu, token hay `DATABASE_URL`). Điều chỉnh mức log qua `RUST_LOG` (mặc định `backend=info,tower_http=info,sqlx::query=warn`).
- Nên bổ sung rate limiting cho `/api/auth/*` trước khi mở công khai ra Internet.
