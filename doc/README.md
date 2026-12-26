# Tài liệu dự án `hoa`

Dự án full-stack gồm **SvelteKit 3 (dark mode, Form Actions + SSR)**, **Rust / Axum / SQLx** và **PostgreSQL 19**.

> **Dành cho AI Agent & Developer:** Đọc các tài liệu bên dưới trước khi sửa cấu trúc, thêm route/API mới hoặc thay đổi biến môi trường để tránh lặp lại các lỗi đặc thù của SvelteKit 3 / Svelte 5.57.

## Danh mục tài liệu

| File | Nội dung | Khi nào cần đọc |
| --- | --- | --- |
| [architecture.md](./architecture.md) | Stack, phiên bản, luồng request, cấu hình `.env`/port và lệnh kiểm tra | Trước khi thay đổi kiến trúc, port, `.env`, hoặc kết nối FE ↔ BE |
| [frontend.md](./frontend.md) | Route `/auth/*`, component tái sử dụng, `api.ts`, theme dark mode và các lưu ý SvelteKit 3 / Svelte 5.57 | Trước khi tạo trang, component, Form Action hoặc sửa UI |
| [backend.md](./backend.md) | Cấu trúc Rust/Axum/SQLx, endpoint hiện có, PostgreSQL local và contract API dự kiến | Trước khi thêm endpoint, bảng DB hoặc tích hợp xác thực |

## Bố cục thư mục gốc

```text
hoa/
├── GEMINI.md            # Rule dự án (luôn được nạp cho AI agent)
├── .agents/skills/      # Skill dự án: start-hoa-dev, verify-hoa
├── doc/                 # Tài liệu kiến trúc & quy ước (thư mục này)
├── scripts/             # Danh sách lệnh thường dùng (scripts/README.md)
├── frontend/            # SvelteKit 3 + TypeScript (port 5173)
└── backend/             # Rust + Axum + Tokio + SQLx (port 3000)
```

> Lưu ý: Không tạo file source SvelteKit hoặc Cargo ở thư mục gốc. Quy ước chi tiết luôn tuân theo [GEMINI.md](../GEMINI.md).
