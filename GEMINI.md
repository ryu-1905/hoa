---
description: Quy tắc làm việc cho dự án hoa — đề xuất rule/skill và quy ước frontend/backend/cấu trúc.
---

# Quy tắc dự án hoa

## Chủ động đề xuất rule và skill

Trong quá trình coding, nếu phát hiện quy ước lặp lại, lỗi thường gặp, kiến trúc mới, hoặc quy trình nhiều bước đáng tái sử dụng:

- **Chủ động đề xuất** cho người dùng nên **tạo mới** hoặc **chỉnh sửa** rule / skill nào.
- Nêu ngắn gọn:
  1. Nên là **rule** (ràng buộc/quy ước luôn áp dụng) hay **skill** (quy trình nhiều bước, dùng khi cần).
  2. Mục đích và phạm vi (dự án hay global).
  3. Lý do đề xuất (tránh lặp lại lỗi, chuẩn hóa code, tiết kiệm thao tác).
- Chỉ tạo hoặc sửa file rule/skill sau khi người dùng đồng ý.

## Cấu trúc & môi trường

- Giữ đúng bố cục: `frontend/` (SvelteKit), `backend/` (Rust), `doc/` (tài liệu), `scripts/` (lệnh hay chạy).
- **Đọc tài liệu trước khi làm**: trước khi thay đổi kiến trúc, thêm route/API mới hoặc sửa biến môi trường, đọc `doc/README.md` (và tài liệu con tương ứng: `architecture.md`, `frontend.md`, `backend.md`); cập nhật lại `doc/` khi thay đổi luồng chính.
- `frontend/` và `backend/` có file `.env` riêng (kèm `.env.example`), tuyệt đối không commit `.env`.
- Không tạo file source SvelteKit hoặc Cargo ở thư mục gốc.

## Quy ước Frontend (`frontend/`)

- **Chỉ dùng dark mode**: sử dụng biến CSS trong `frontend/src/app.css` (`color-scheme: dark`), không tự thêm light mode hay toggle theme.
- **Tái sử dụng UI**: tách button, input/field, alert, modal... vào `frontend/src/lib/components/` và export qua `frontend/src/lib/components/index.ts`. Khi làm màn hình mới, luôn ưu tiên dùng hoặc mở rộng component có sẵn (`Button`, `SectionCard`, `PageHeader`, `FormField`, `SelectField`, `FilterChips`, `QuantityStepper`, ...) thay vì tự viết CSS cục bộ lặp lại cho nút, thẻ, chip hay select.
- **Chủ động gợi ý tách component**: trong lúc coding, nếu phát hiện khối UI lặp lại hoặc có thể tái sử dụng, chủ động gợi ý cho người dùng tách thành component mới trong `frontend/src/lib/components/` (kèm lý do ngắn gọn).
- **Svelte 5**: dùng runes (`$state`, `$derived`, `$props`, `$bindable`); tránh `class:` directive (dùng `class={[...]}`) và `{@const}` trong runes mode (để tránh warning deprecation).
- **Data loading (SSR-first)**: ưu tiên load dữ liệu chính bên server (`+page.server.ts` / `+layout.server.ts`); với dữ liệu nặng/phụ dùng streaming Promise (`{#await}` + skeleton) để không chặn chuyển trang; chỉ dùng client-side cho tương tác realtime tại chỗ.
- **Form & API (Form Actions + SSR)**: ưu tiên dùng SvelteKit Form Actions (`+page.server.ts` + `{@attach enhance(...)}` từ `$app/forms`) để gọi server-to-server sang Rust backend qua `frontend/src/lib/server/api.ts` (giữ cookie `HttpOnly`, tránh CORS).
- **Validation với Zod**: khai báo schema dùng chung trong `frontend/src/lib/schemas/` (`parseFormData` + Zod schemas) cho cả client và `+page.server.ts` Form Actions, tránh tự parse `FormData` / ép kiểu `Number(...)` lặp lại.
- **Biến môi trường & import (SvelteKit 3)**: khai báo trong `frontend/src/env.ts` bằng `defineEnvVars` (`@sveltejs/kit/env`) rồi import từ `$app/env/private` / `$app/env/public` (không dùng `$env/dynamic/private`); dùng `dev` từ `$app/env`, `Handle` từ `@sveltejs/kit/hooks`, và `resolve(...)` theo route ID (ví dụ `'/(app)/profile'`).
- **Routing**: nhóm các trang xác thực dưới `/auth/*` (ví dụ `/auth/login`, `/auth/register`).

## Quy ước Backend (`backend/`)

- Stack chuẩn: Rust + Axum + Tokio + SQLx (PostgreSQL) + `tower-http` (CORS) + `dotenvy`.
- **Phân tầng & DB (PostgreSQL 19)**: giữ luồng `routes` → `services` → `repositories` (dùng chung `models`, `AppError` trả `{ "message": "..." }`); ưu tiên khóa chính `UUID PRIMARY KEY DEFAULT uuidv7()`, cột thời gian `TIMESTAMPTZ`, hash mật khẩu Argon2id trong `spawn_blocking`, phiên đăng nhập lưu SHA-256 `token_hash` trong bảng `sessions`.
- **SQL đơn giản, logic ở `services`**: giữ câu SQL ở `repositories/` đơn giản trên từng bảng (tránh CTE/JOIN phức tạp), nhận `impl sqlx::PgExecutor<'_>` để hỗ trợ transaction; điều phối transaction (`pool.begin()` → `tx.commit()`), chạy song song truy vấn đọc bằng `tokio::try_join!` và ghép dữ liệu ở tầng `services/`; dùng Axum extractor ở `routes/`.
- Endpoint kiểm tra sức khỏe chuẩn: `GET /health` trả về JSON gồm trạng thái server và PostgreSQL.
