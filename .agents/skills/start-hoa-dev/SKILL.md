---
name: start-hoa-dev
description: >-
  Starts the complete local development stack for the hoa project: verifies
  PostgreSQL is accepting connections, launches the Rust/Axum backend and
  checks GET /health, starts the SvelteKit dev server on the port from
  frontend/.env, and optionally opens a Cloudflare Quick Tunnel for mobile
  preview. Use when asked to start, run, or restart the full hoa dev
  environment.
---

# Start hoa Dev Stack

Bring up PostgreSQL verification, the Rust backend, and the SvelteKit frontend cleanly.

## Steps

1. **Verify PostgreSQL is accepting connections:**
   ```powershell
   pg_isready -h localhost -p 5432
   ```
   - If `pg_isready` is not in `PATH`, use `C:\Program Files\PostgreSQL\19\bin\pg_isready.exe`.
   - Confirm output contains `accepting connections`.

2. **Start the Rust backend** as a daemon process (`IsDaemon: true`):
   ```powershell
   Set-Location C:\Project\hoa\backend; cargo run
   ```
   - Wait until compilation finishes and verify the health endpoint:
     ```powershell
     Invoke-RestMethod -Uri "http://localhost:3000/health" -TimeoutSec 5 | ConvertTo-Json -Compress
     ```
   - Expect `{"status":"ok","database":"connected"}`. (If `PORT` in `backend/.env` differs, use that port.)

3. **Start the SvelteKit frontend** as a daemon process (`IsDaemon: true`):
   ```powershell
   npm --prefix frontend run dev
   ```
   - Read the actual bound port from the Vite task log (configured via `PORT` in `frontend/.env`, default `5173`).

4. **Mobile preview (when requested or previewing SvelteKit):**
   - Confirm `allowedHosts: ['.trycloudflare.com']` exists under `server` in `frontend/vite.config.ts`.
   - Start `cloudflared tunnel --url http://localhost:<PORT>` as a daemon process (`IsDaemon: true`) using the exact port from step 3.
   - Extract and report the `https://*.trycloudflare.com` URL from the task log.

## Verification

Report all active URLs (local frontend, mobile preview URL if started, backend `/health` JSON response) and remind the user that daemon processes stay running until stopped.
