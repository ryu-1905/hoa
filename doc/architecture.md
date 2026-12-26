# Kiến trúc & môi trường dự án `hoa`

## Tech stack & phiên bản hiện tại

### Frontend (`frontend/`)
- `@sveltejs/kit` `^3.2.0` (`@sveltejs/adapter-auto` `^8.0.1`)
- `svelte` `^5.57.3` (bắt buộc runes mode trong `vite.config.ts`)
- `vite` `^8.3.8` (`allowedHosts: ['.trycloudflare.com']` cho mobile preview)
- `typescript` `^6.0.3`, `svelte-check` `^4.7.8`
- `eslint` `^10.15.0` (`eslint-plugin-svelte`, `typescript-eslint` strict `recommendedTypeChecked`), `prettier` `^3.10.1`
- CSS thuần — **chỉ dùng dark mode**

### Backend (`backend/`)
- Rust (`rustc 1.100.1` / `cargo 1.100.1`)
- `axum` `0.8.9`, `tokio` `1.55.0` (`full`)
- `sqlx` `0.9.1` (`runtime-tokio`, `postgres`, `macros`, `migrate`)
- `serde` `1.0.230` (`derive`), `tower-http` `0.7.1` (`cors`), `dotenvy` `0.15.7`

### Cơ sở dữ liệu
- **PostgreSQL 19** (`postgresql-x64-19` service trên Windows, lắng nghe `localhost:5432`)

## Luồng request (Cách 2 — SvelteKit Form Actions + SSR)

Dự án đã chốt **Form Actions + SSR** làm cơ chế giao tiếp chính giữa frontend và backend:

```text
Trình duyệt
  │  POST /auth/login (hoặc GET /...)
  ▼
SvelteKit Server (port 5173)
  │  +page.server.ts / +layout.server.ts
  │  gọi qua frontend/src/lib/server/api.ts (đọc private API_URL)
  ▼
Rust / Axum Backend (port 3000)
  │  SQLx PgPool
  ▼
PostgreSQL 19 (port 5432)
```

### Lý do chọn kiến trúc này
- Tránh CORS preflight giữa trình duyệt và Rust backend.
- Giấu địa chỉ backend nội bộ (`API_URL`) hoàn toàn trên server SvelteKit (`src/lib/server/api.ts`).
- Dễ quản lý cookie `HttpOnly` và kiểm tra phiên đăng nhập ngay khi SSR (không bị nháy redirect trên client).

## Bản đồ port & biến môi trường (`.env`)

Mỗi phần có file `.env` và `.env.example` riêng. **Tuyệt đối không commit file `.env`.**

| Dịch vụ | Port mặc định | File cấu hình | Biến chính |
| --- | --- | --- | --- |
| Frontend (SvelteKit) | `5173` | `frontend/.env` | `PORT`, `API_URL` (private, khai báo trong `frontend/src/env.ts`), `PUBLIC_API_URL` |
| Backend (Rust/Axum) | `3000` | `backend/.env` | `PORT`, `DATABASE_URL` |
| PostgreSQL | `5432` | Windows service | User mặc định `postgres` |

## Quy trình chạy dev & kiểm tra chất lượng

- Khởi động full stack (PostgreSQL check → Rust backend `/health` → SvelteKit dev → tùy chọn Cloudflare Quick Tunnel): xem skill `.agents/skills/start-hoa-dev/SKILL.md`.
- Kiểm tra format, type-check, lint và compile cho cả FE & BE: xem skill `.agents/skills/verify-hoa/SKILL.md`.

```powershell
# Frontend
npm --prefix frontend run format
npm --prefix frontend run check
npm --prefix frontend run lint

# Backend
Set-Location backend
cargo fmt --check
cargo clippy
cargo check
```
