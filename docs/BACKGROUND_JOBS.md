# Background jobs and async generation

Generation runs **outside the HTTP request** so clients are not blocked for long LLM calls.

## Current implementation (Phase A)

1. `POST /api/projects/:id/generate` returns **202 Accepted** with `{ "jobId": "..." }` immediately.
2. A **Tokio task** (`tokio::spawn`) runs the multi-step orchestrator: each step persists JSON to PostgreSQL.
3. The UI **polls** `GET /api/projects/:id` every ~2 seconds while `status` is `pending` or `running`.

This matches the plan’s “Phase A: spawned Tokio task + DB status + frontend polling” and does not require Redis.

## Optional Phase B (Redis queue)

For multiple API replicas or stricter fairness, enqueue a job in **Redis** (e.g. a list or Redis Streams) and run a **separate worker** process that:

- pops jobs,
- runs the same orchestrator code,
- updates `projects.status` and `blueprint_outputs` the same way.

The HTTP API would only enqueue and return `jobId`; polling stays the same.

## Rate limiting and caching

Not implemented in the MVP. For production, add:

- per-IP limits on `POST /generate` and `POST /regenerate`,
- optional response caching keyed by normalized prompt hash (often backed by Redis).
