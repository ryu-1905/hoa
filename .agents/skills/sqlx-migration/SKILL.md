---
name: sqlx-migration
description: >-
  Creates, applies, and verifies PostgreSQL 19 SQLx migrations for the hoa
  Rust backend following project conventions (uuidv7 primary keys, TIMESTAMPTZ,
  foreign-key indexes, case-insensitive unique indexes). Use when creating or
  modifying database tables, columns, indexes, or constraints in
  backend/migrations/.
---

# SQLx Migration (`hoa`)

Standard workflow for adding or changing PostgreSQL 19 schema in `C:\Project\hoa\backend\migrations\`.

## Steps

1. **Create a timestamped migration file:**
   - Path: `backend/migrations/<YYYYMMDDHHMMSS>_<short_snake_case_description>.sql`
   - Never modify a migration that has already been applied to a running database — create a new migration instead.

2. **Follow `hoa` PostgreSQL 19 conventions:**
   - Primary keys: `id UUID PRIMARY KEY DEFAULT uuidv7()`.
   - Timestamps: `TIMESTAMPTZ NOT NULL DEFAULT NOW()` (never bare `TIMESTAMP`).
   - Foreign keys: always add an explicit `CREATE INDEX` on every FK column (PostgreSQL does not auto-index foreign keys).
   - Case-insensitive unique columns (like `email`): normalize to lowercase in Rust `services/`, enforce with `CHECK (col = LOWER(btrim(col)) AND col <> '')`, and add `CREATE UNIQUE INDEX ... ON table (LOWER(col))`.
   - Use `IF NOT EXISTS` where safe so migrations stay clean and predictable.

3. **Update backend layers and docs:**
   - Update `backend/src/models/`, `repositories/`, `services/`, and `routes/` to match the schema change.
   - Update `doc/backend.md` with any new tables, indexes, or endpoints.

4. **Verify:**
   - Check backend compilation and lint:
     ```powershell
     Set-Location C:\Project\hoa\backend
     cargo fmt
     if ($LASTEXITCODE -eq 0) { cargo clippy -- -D warnings }
     if ($LASTEXITCODE -eq 0) { cargo check }
     ```
   - Restart the backend (`cargo run`) so `sqlx::migrate!("./migrations").run(pool)` in `main.rs` applies the new migration automatically on startup.
   - Verify the applied table and indexes in PostgreSQL (without printing `.env` secrets):
     ```powershell
     $envLine = Get-Content C:\Project\hoa\backend\.env | Where-Object { $_ -match '^DATABASE_URL=' } | Select-Object -First 1
     $dbUrl = $envLine -replace '^DATABASE_URL=', ''
     & "C:\Program Files\PostgreSQL\19\bin\psql.exe" "$dbUrl" -c "\d <table_name>"
     ```
