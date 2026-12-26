# Các lệnh hay chạy (scripts)

Thư mục này dùng để lưu trữ các script và danh sách lệnh thường dùng trong dự án.

## Frontend (SvelteKit — trong thư mục `frontend/`)

```powershell
# Vào thư mục frontend trước khi chạy
cd frontend

# Chạy dev server và tự mở trình duyệt
npm run dev -- --open

# Kiểm tra kiểu TypeScript và Svelte
npm run check

# Theo dõi kiểm tra kiểu liên tục
npm run check:watch

# Kiểm tra Prettier và ESLint
npm run lint

# Tự động format toàn bộ code bằng Prettier
npm run format

# Build bản production
npm run build

# Chạy xem thử bản build
npm run preview

# Thêm add-on mới (ví dụ: tailwindcss, vitest, playwright, drizzle...)
npx sv add
```

## Backend (Rust / Axum / SQLx — trong thư mục `backend/`)

```powershell
# Vào thư mục backend trước khi chạy
cd backend

# Chạy server (mặc định http://localhost:3000, endpoint mẫu GET /health)
cargo run

# Kiểm tra biên dịch nhanh
cargo check

# Kiểm tra lint với Clippy
cargo clippy

# Format code
cargo fmt

# Build bản release
cargo build --release
```

## PostgreSQL

```powershell
# Kiểm tra Postgres đang chạy trên port 5432
pg_isready -h localhost -p 5432

# Kết nối bằng psql (mặc định user postgres)
psql -U postgres
```
