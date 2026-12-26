# Hướng dẫn Frontend (`frontend/`)

## Cấu trúc chính

```text
frontend/src/
├── app.html                  # lang="vi", meta color-scheme="dark"
├── app.css                   # Toàn bộ biến CSS dark mode & reset
├── app.d.ts                  # Khai báo App.Locals (user, sessionToken)
├── env.ts                    # Khai báo biến môi trường SvelteKit 3 (defineEnvVars)
├── hooks.server.ts           # Đọc cookie hoa_session -> gọi GET /api/auth/me -> nạp locals.user
├── lib/
│   ├── components/           # UI dùng chung, luôn export qua index.ts
│   │   ├── Alert.svelte
│   │   ├── AppHeader.svelte
│   │   ├── AuthCard.svelte
│   │   ├── AuthSection.svelte
│   │   ├── BottomNav.svelte
│   │   ├── BrandIcon.svelte
│   │   ├── Button.svelte
│   │   ├── ConfirmDialog.svelte
│   │   ├── FilterChips.svelte
│   │   ├── FloorMapGrid.svelte
│   │   ├── FormField.svelte
│   │   ├── InventoryItemRow.svelte
│   │   ├── Modal.svelte
│   │   ├── NavDrawer.svelte
│   │   ├── PageHeader.svelte
│   │   ├── QuantityStepper.svelte
│   │   ├── SectionCard.svelte
│   │   ├── SegmentedTabs.svelte
│   │   ├── SelectField.svelte
│   │   ├── StatusBadge.svelte
│   │   ├── Toast.svelte
│   │   └── index.ts
│   ├── schemas/              # Zod schemas dùng chung cho client & Form Actions (auth, inventory, parse, index)
│   ├── server/
│   │   ├── api.ts            # Helper gọi Rust backend phía server (server-only)
│   │   └── auth.ts           # Type AuthUser/AuthResponse/MeResponse + set/clear cookie hoa_session
│   ├── types/
│   │   └── inventory.ts      # Type & helper kho đồ, đi chợ, lịch sử, hộ gia đình
│   └── utils/
│       ├── validation.ts     # Helper đọc FormData & validate dùng lại Zod schemas
│       └── validation.test.ts
└── routes/
    ├── +layout.svelte        # Import ../app.css và favicon
    ├── (app)/                # Khu vực đã đăng nhập (AppHeader + NavDrawer + nút Đăng xuất)
    │   ├── +layout.server.ts # Chưa đăng nhập -> redirect /auth/login
    │   ├── +layout.svelte
    │   ├── +page.server.ts   # Load GET /api/inventory/dashboard
    │   ├── +page.svelte      # Dashboard kho gia đình (/)
    │   ├── inventory/        # Kho đồ: Danh sách (/inventory), Sơ đồ 2D (/inventory/map), Vị trí (/inventory/locations)
    │   │   ├── +layout.svelte # SegmentedTabs: Danh sách | Sơ đồ 2D | Vị trí
    │   │   ├── map/
    │   │   └── locations/
    │   ├── shopping/         # Danh sách đi chợ tự đồng bộ (/shopping)
    │   ├── history/          # Lịch sử nhập / xuất (/history)
    │   ├── household/        # Thành viên & mã mời gia đình (/household)
    │   └── profile/          # Chỉnh sửa hồ sơ cá nhân (/profile)
    └── auth/
        ├── +layout.server.ts # Đã đăng nhập -> redirect /
        ├── +layout.svelte    # Bọc AuthCard + SegmentedTabs (Đăng nhập / Đăng ký)
        ├── login/
        ├── register/
        └── logout/
```

## Bản đồ route hiện tại

| Route | Vai trò | API backend |
| --- | --- | --- |
| `/` | Dashboard tổng quan (cần mua sớm, sắp hết hạn ≤ 7 ngày, tổng số món) | `GET /api/inventory/dashboard` |
| `/inventory` | Tab **Danh sách**: tìm kiếm/lọc, thêm/sửa/xóa, tăng/giảm nhanh `− / +` | `/api/inventory/items*` |
| `/inventory/map` | Tab **Sơ đồ 2D** (lưới 8×8 nhiều tầng): xem chấm cảnh báo, tăng/giảm nhanh, chạm ô sửa vị trí/cỡ/màu | `GET /api/inventory/items`, `PATCH /api/inventory/locations/{id}/layout` |
| `/inventory/locations` | Tab **Vị trí**: thêm / đổi tên / xóa vị trí cất đồ trong nhà | `/api/inventory/locations*` |
| `/shopping` | Danh sách đi chợ, gợi ý từ kho, **Đã mua +1**, đồng bộ món đã chọn vào kho | `/api/inventory/shopping*` |
| `/history` | Lịch sử nhập/xuất (`created`, `purchased`, `used`, `adjusted`, `deleted`) kèm bộ lọc | `GET /api/inventory/logs` |
| `/household` | Xem/đổi tên hộ gia đình, quản lý thành viên, tạo/thu hồi mã mời, tham gia bằng mã | `/api/inventory/household*` |
| `/profile` | Chỉnh sửa biệt danh (`nickname`) & đổi mật khẩu | `PATCH /api/auth/profile`, `PATCH /api/auth/password` |
| `/auth/login`, `/auth/register`, `/auth/logout` | Xác thực bằng cookie `HttpOnly` `hoa_session` | `/api/auth/*` |

## Component tái sử dụng (`#lib/components/index.js`)

`Alert`, `AppHeader`, `AuthCard`, `AuthSection`, `BottomNav`, `BrandIcon`, `Button`, `ConfirmDialog`, `FilterChips`, `FloorMapGrid`, `FormField`, `InventoryItemRow`, `Modal`, `NavDrawer`, `PageHeader`, `QuantityStepper`, `SectionCard`, `SegmentedTabs`, `SelectField`, `StatusBadge`, `Toast`.

> **Điều hướng mobile-first:** Trên màn hình `<= 768px`, `BottomNav` hiển thị cố định dưới đáy gồm 3 tab chính (*Trang chủ, Kho đồ, Đi chợ*) + nút **Menu** (ẩn hamburger trên header). Các tab **Sơ đồ 2D** và **Vị trí** nằm bên trong **Kho đồ** (`/inventory`, `/inventory/map`, `/inventory/locations`). Mọi thao tác xóa / rời gia đình dùng `ConfirmDialog`.

## Theme Dark Mode (`src/app.css`)

Ứng dụng **chỉ dùng dark mode** (`color-scheme: dark`). Không tự thêm light mode hoặc nút toggle theme.

## Lưu ý đặc thù SvelteKit 3.2 & Svelte 5.57

| Không dùng | Phải dùng |
| --- | --- |
| `class:active={cond}` | `class={['item', cond && 'active']}` |
| `{@const x = ...}` trong runes mode | Tính trực tiếp hoặc dùng `$derived` |
| `use:enhance={fn}` | `{@attach enhance(fn)}` |
| `import type { SubmitFunction } from '@sveltejs/kit'` | `import type { SubmitFunction } from '$app/forms'` |
| `import { dev } from '$app/environment'` | `import { dev } from '$app/env'` |
| `import type { Handle } from '@sveltejs/kit'` | `import type { Handle } from '@sveltejs/kit/hooks'` |
| `import { env } from '$env/dynamic/private'` | Khai báo trong `src/env.ts` (`defineEnvVars`) → `$app/env/private` |
| `resolve('/profile')` với route group | `resolve('/(app)/profile')` |
| `let x = $state(data.x)` | `let x = $derived(data.x)` (writable derived) hoặc `$state('')` |
| `<aside role="dialog">` | `<div role="dialog" tabindex="-1">` |
| `String(data.get('k') ?? '')` | `getFormString(data, 'k')` |
