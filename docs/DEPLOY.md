# Single-host deployment

The reference topology is Internet → Caddy → one Rust application → a local SQLite volume. It requires neither Redis nor a separate worker service. Do not run multiple app replicas on the same SQLite database. A file lease prevents accidental double recovery.

1. Point DNS at the host. Expose only ports 80/443. Do not expose port 4180 to the Internet.
2. Set `SITE_ADDRESS=lab.example.org` in your shell or an untracked .env file (replace the example). Caddy handles HTTPS. The fallback :80 site is for local tests, **not** private submissions over the public Internet.
3. Run `docker compose config --quiet`, then `docker compose up -d --build`. Check `docker compose ps` and the health endpoint at `/api/health`.
4. Back up the jobs volume securely if needed; it holds private job data. Stop the service or use a SQLite-aware backup. Avoid deleting the named volumes on updates. Queue entries and reports made with a different engine/data fingerprint are invalidated rather than replayed against different mechanics.

| Variable | Local default | Meaning |
|---|---|---|
| RANGER_BIND | 127.0.0.1:4180 | HTTP listener. Docker uses the internal network. |
| RANGER_DB | ranger.sqlite | SQLite path. The app needs write access to the parent directory. |
| RANGER_CAPACITY | 48 | Maximum queued + running jobs (1–256). |
| RANGER_WORKERS | 1 | Dedicated calculation threads (1–4). Start with one and measure. |
| RANGER_PROXY_IP | unset | A single trusted peer allowed to supply X-Real-IP. Never use an arbitrary forwarded address. |

Compose pins the app to 172.29.218.3 and the trusted Caddy peer to 172.29.218.2 and overwrites X-Real-IP. Adjust both addresses, RANGER_PROXY_IP and the network together if that subnet conflicts. If you put another CDN in front, configure its trusted networks separately; otherwise all users may appear to come from the same IP. Apply edge request/connection limits and bandwidth controls before accepting public traffic. Audit and pin container versions for your production release. Test the deployed topology under representative load.

## API

The client creates 32 random bytes, stored as hex in localStorage. Except catalog and health, requests require `Authorization: Bearer <64 hex characters>`. This is a bearer capability, not an account. Never put it in a URL. Keep other scripts off the origin.

| Route | Result |
|---|---|
| GET /api/catalog | Defaults, skills, zone profiles, route count, engine version |
| POST /api/jobs | JSON with the same fields as catalog.defaults; 202 and job ID |
| GET /api/jobs | Owner-only recent jobs and aggregate queue estimates |
| DELETE /api/jobs/{id} | Cancel an owned queued or running job |
| GET /api/jobs/{id}/result | Ranked candidates and trial data |
| GET /api/jobs/{id}/replay/{rank}/{trial} | Zero-based indexes; server reconstructs the held-out trial |

Queue position excludes running jobs. The ETA places pending jobs in FIFO order into the next available worker slot, using recent 75th percentile durations by job type. A running job contributes an estimated remaining time based on elapsed time and phase. Estimates can move. HTTP 429 or 503 responses include Retry-After. The UI polls, with slower polling in the background. There is no recurring scheduler.

## Operational limits

The HTTP layer bounds body size, concurrency and API time; the edge also caps headers and read/write time. There are separate token buckets for submissions, status requests and replay requests. Queue limits are two simultaneous jobs per owner and five per client network, within the deployment-wide cap. IPv6 is grouped by /64. A CPU job checks cancellation and a 30-second soft wall-clock deadline between batches. The container has CPU, PID and memory limits, a read-only root filesystem and no Linux capabilities. Two concurrent replay builders are permitted. Finished jobs are retained for up to 24 hours, with a global ceiling of 2,000 recent records. The UI displays at most 25 per browser. SQLite space is reused; retention does not promise secure erasure.

Monitor free disk, request rates, wait times, failure rate, memory, CPU and unusual job churn. Raise concurrency only with spare CPU and memory. This is not distributed denial-of-service protection. For a busy multi-host service, migrate the queue and rate limiter to shared infrastructure and enforce admission at the edge.
