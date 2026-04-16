# Start local dev: optional Postgres via Docker, then backend + frontend.
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$env:Path = "$env:USERPROFILE\.cargo\bin;" + $env:Path

if (Get-Command docker -ErrorAction SilentlyContinue) {
  Write-Host "Starting Postgres with docker compose..." -ForegroundColor Cyan
  docker compose up -d
} else {
  Write-Host "Docker not found. Start PostgreSQL yourself (see README / docker-compose.yml) or use a cloud DATABASE_URL in backend/.env." -ForegroundColor Yellow
}

if (-not (Test-Path "$root\backend\.env")) {
  Copy-Item "$root\backend\.env.example" "$root\backend\.env"
  Write-Host "Created backend/.env from .env.example — add OPENAI_API_KEY." -ForegroundColor Yellow
}

Write-Host "`nTerminal 1 — backend:" -ForegroundColor Green
Write-Host "  cd backend`n  cargo run`n"
Write-Host "Terminal 2 — frontend:" -ForegroundColor Green
Write-Host "  cd frontend`n  npm run dev`n"
