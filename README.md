# AI Blueprint Generator

Full-stack “AI architect + scaffolder”: a **multi-step LLM pipeline** (not one mega-prompt) that produces structured **features → architecture → database → APIs → frontend** JSON, persisted in **PostgreSQL**, with a **React + TypeScript** dashboard (tabs, **Monaco** viewers, **React Flow** architecture graph) and a **Rust (Axum)** API.

## Architecture

```mermaid
flowchart LR
  subgraph client [React_Vite]
    UI[Prompt_and_Dashboard]
  end
  subgraph api [Axum_API]
    Routes[Routes]
    Orch[Orchestrator]
    Val[JSON_parse_retry]
  end
  subgraph data [Data]
    PG[(PostgreSQL)]
  end
  subgraph ext [External]
    LLM[OpenAI_compatible_API]
  end
  UI --> Routes
  Routes --> Orch
  Orch --> Val
  Val --> LLM
  Routes --> PG
  Orch --> PG
```

- **Frontend**: Vite, React 19, TypeScript, Tailwind v4, TanStack Query (polling), Monaco Editor, React Flow (`@xyflow/react`).
- **Backend**: Axum, SQLx, PostgreSQL, `reqwest` to OpenAI-compatible chat completions, `tracing`.
- **Jobs**: background **Tokio** tasks after `202 Accepted`; see [docs/BACKGROUND_JOBS.md](docs/BACKGROUND_JOBS.md).

## Prerequisites

- **Node.js** 20.19+ (recommended for Vite 8) and npm.
- **Rust** (stable) and **Cargo**.
- **PostgreSQL** reachable on `DATABASE_URL` (local or hosted).
- An **OpenAI API key** (or compatible base URL) for `OPENAI_API_KEY`.

### Quick database (Docker)

If you have [Docker Desktop](https://www.docker.com/products/docker-desktop/) (or another Docker engine) installed:

```bash
docker compose up -d
```

This starts PostgreSQL 16 on port **5432** with user/password **postgres** / **postgres** and database **blueprint**, matching `backend/.env.example`. Then run the backend as below.

If nothing is listening on `5432`, `cargo run` will fail with a pool/connection error until Postgres is up.

## Backend setup

```bash
cd backend
cp .env.example .env
# Edit .env: DATABASE_URL, OPENAI_API_KEY
cargo run
```

- Health: `GET http://127.0.0.1:3000/health`
- API: `POST /api/projects`, `POST /api/projects/{id}/generate`, `GET /api/projects/{id}`, `POST /api/projects/{id}/regenerate/{section}`

SQL migrations run automatically on startup (`sqlx::migrate!`).

## Frontend setup

```bash
cd frontend
npm install
npm run dev
```

The project pins **Vite 5** so `npm run dev` works on **Node 20.14+** without requiring Node 20.19 (Vite 8 / Rolldown expects newer Node and optional native bindings). Upgrading to **Node 20.19+** is still recommended.

The Vite dev server proxies `/api` to `http://127.0.0.1:3000` (see `frontend/vite.config.ts`). Optional: set `VITE_API_URL` to call a remote API without the proxy.

Optional helper (prints commands; starts Docker Postgres if `docker` is on PATH):

```powershell
.\scripts\dev.ps1
```

## Deployment notes

- **Frontend**: build static assets (`npm run build`), host on Vercel / Netlify / Cloudflare Pages / any static host.
- **Backend**: deploy the Rust binary to Fly.io, Railway, Render, or a VPS; set `DATABASE_URL`, `OPENAI_*`, and `CORS_ORIGINS`.
- **Database**: use Neon, Supabase, RDS, etc., with TLS connection strings.

## Challenges and tradeoffs

- **Structured JSON**: each pipeline step must return valid JSON; the backend strips code fences and retries once with a repair prompt if parsing fails.
- **Long-running work**: generation is async (Tokio) + polling instead of holding HTTP connections open; WebSockets or SSE can be added later.
- **No Redis in MVP**: simplifies local dev; optional queue described in [docs/BACKGROUND_JOBS.md](docs/BACKGROUND_JOBS.md).

## Screenshots

Add screenshots of the prompt page and project dashboard (tabs + graph) here after your first successful run.
