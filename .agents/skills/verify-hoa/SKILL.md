---
name: verify-hoa
description: >-
  Runs formatting, type-checking, linting, and compile checks for the hoa
  full-stack project (SvelteKit frontend and Rust/Axum/SQLx backend). Use when
  verifying changes before committing, finishing a feature, or checking project
  health.
---

# Verify hoa Project

Run the standard quality checks for both `frontend/` and `backend/` in `C:\Project\hoa`.

## Steps

1. **Frontend checks** (SvelteKit, TypeScript, Prettier, ESLint, unit tests):
   ```powershell
   npm --prefix frontend run format
   if ($LASTEXITCODE -eq 0) { npm --prefix frontend run check }
   if ($LASTEXITCODE -eq 0) { npm --prefix frontend run lint }
   if ($LASTEXITCODE -eq 0) { npm --prefix frontend run test }
   ```
   - Confirm `svelte-check found 0 errors and 0 warnings`.
   - Confirm Prettier, ESLint, and `node --test` exit with code `0`.

2. **Backend checks** (Rust, Clippy, rustfmt, unit + integration tests):
   ```powershell
   Set-Location C:\Project\hoa\backend
   cargo fmt --check
   if ($LASTEXITCODE -eq 0) { cargo clippy --all-targets -- -D warnings }
   if ($LASTEXITCODE -eq 0) { cargo test }
   ```
   - If `cargo fmt --check` reports formatting diffs, run `cargo fmt` and re-check.
   - Confirm `cargo clippy --all-targets -- -D warnings` and `cargo test` pass with exit code `0`.

3. **Optional production build check** (when changing routing, Vite config, or dependencies):
   ```powershell
   npm --prefix frontend run build
   ```

## Verification

Report the exact status (errors/warnings count) for both `frontend/` and `backend/`, and fix any failures before concluding.
