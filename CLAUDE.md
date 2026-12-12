# CLAUDE.md

## Working rules

- Reply in the language the user writes in (English or Japanese). Project docs under `doc/` are written in Japanese (the spec `doc/eigo-app-spec.md` is in English).
- Commit or push only when the user asks. An order for one action does not carry over to the next.
- Follow the step plans in `doc/dev-plans/` in order (see `00_overview.md` for dependencies). When implementation differs from a plan, update the plan file in the same change.
- `src/learning/` is this project's own module, not part of Laravel Rust's official layout. Keep it free of `laravel::` imports, database access and direct clock/random calls (time and seed are arguments).

### Development workflow (dev-plan orders)

- **Do not implement anything until the user orders it** with "implement dev-plan-XX" (XX = step number, e.g. `implement dev-plan-01`). Before an order, only read, investigate, explain, and propose.
- An order covers **only that one step**. Do not start the next step, commit, or push without a new order.
- On an order:
  1. Read `doc/dev-plans/XX_*.md` and check its dependencies are done (their result files exist with status 完了). If not, stop and tell the user.
  2. Implement every task in the plan and tick its checkboxes (`- [x]`) in the plan file.
  3. Run the plan's 完了条件 (finish criteria) checks and the relevant tests.
  4. Create the result file `doc/dev-results/XX_<same-name-as-plan>.md` (in Japanese) using the template below.
  5. Report to the user in chat: a short summary, test results, and anything left undone.
- If a task cannot be done (needs a user decision, VPS/Cloudflare/GitHub access, real data, or credentials), do everything else, mark the task `- [ ] (保留: reason)` in the plan, and list it in the result file. Never fake a passing check.
- Step 01.4 is a spike on a beta framework: record what works, what does not, and the fallback in `doc/dev-results/01_*.md`, and update the later plans that depend on the answer.

### Result file template

```markdown
# 結果 Step XX — <plan title>

**実施日:** YYYY-MM-DD
**状態:** 完了 | 一部完了 | 未完了
**計画:** [XX_<name>.md](../dev-plans/XX_<name>.md)

## 実施内容
- (what was implemented, per task section)

## 作成・変更したファイル
| ファイル | 内容 |
|---|---|

## 完了条件の確認
| 条件 | 結果 | 確認方法 |
|---|---|---|
| (each 完了条件 from the plan) | OK / NG / 保留 | (command or manual check) |

## テスト結果
(commands run and pass/fail counts; paste failures verbatim)

## 計画との差異
- (what differs from the plan and why; the plan file was updated to match)

## 保留・ユーザー対応が必要な事項
- (decisions, credentials, server work the user must do)

## 次のステップへの申し送り
- (notes for the next dev-plan)
```

## Privacy rules (highest priority)

The user is a high-school student studying English. Treat her study history as personal data.

- The GitHub repo (`github.com/mitakeig/...`) is **public** (user decision, 2026-12-10). Everything committed is world-readable: no secrets, no server details (IPs, SSH hosts/users, VPS paths, Traefik/Cloudflare settings), no runbooks, no operation records. `.gitignore` excludes `.env*`, `deploy/compose.prod.yml`, `deploy/deploy.sh`, `deploy/backup/`, `doc/runbook/` and `doc/dev-results/`; keep those files local only. Before every commit, check `git status` for anything that should be ignored.
- Do not put the student's name, school, family details or exam results in committed files. Use "the student" and "the admin".
- Never commit `.env` files, `APP_KEY`, database dumps, real answer history, real names or photos. Dev, test and demo data are fictional only.
- No analytics trackers, ads or external CDNs. Fonts are self-hosted.
- Photos (Step 15) stay on her device (IndexedDB) and are never uploaded.
- Do not log passwords, session cookies, `APP_KEY`, sign-in codes or email addresses. Production refuses to boot with `MAIL_MAILER=log`.
- Question content: only original sentences plus an optional source link. No copied articles, lyrics or fan posts; skip rumors, dating, health and scandals; imported questions are always `draft` until the admin approves them.

## Project overview

eigo: a Eiken grammar trainer for private family use for one student (the learner) and one admin (the parent), planned at `https://eigo.hannari.app` on the same self-managed VPS as skyers.

- Spec: `doc/eigo-app-spec.md` (draft v0.1). **Local only: git-ignored and not in the public repo** (it contains family details). "Spec §N" in the plans refers to its sections. Draft screens: `doc/Eiken Grammar Trainer - Draft UI-png/`.
- Plan: `doc/dev-plans/00_overview.md` – `11_later.md`. Open decisions are D-1 … D-9 in `00_overview.md`.
- Where this project differs from the spec: Laravel Rust backend (not Go) with Inertia + React (not Next.js); PWA on top.
- Reference project for process and deploy: `../skyers` (its `CLAUDE.md`, `doc/dev-plans/`, `deploy/`, `doc/runbook/`).

## Laravel Rust (beta)

- Current release is **0.x (0.3.0 at planning time), not 1.0**. Breaking changes may land in any release. Pin `laravel-rust = "=x.y.z"` in `Cargo.toml` and commit `Cargo.lock`. Upgrade only on its own branch after reading the changelog (D-7); never together with a feature.
- The crate is `laravel-rust`, imported as `laravel::prelude::*`. The app's library crate is always named `app`. Needs Rust 1.99+.
- Docs: the crate bundles the full Markdown docs for the exact version. Find them with `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs` (from `sys/laravel/`) (under `~/.cargo/registry/src/*/laravel-rust-<ver>/docs/`). Never guess the API from Laravel PHP; read the guide first. Framework conventions and skills for this app are in `sys/laravel/AGENTS.md` and `sys/laravel/.agents/skills/`; follow them.
- Breaking changes between versions are recorded in the bundled `docs/upgrade.md`. Upstream repo: `laravel/rust-framework`.
- The scaffold has no login/registration routes; login is written by us (Step 05). Migrations are Rust files in `database/migrations/`.
- Migrations are forward-only. Do not edit a migration that has run in production; add a new one.

## Authorization model (must hold everywhere)

- Two accounts only: one `student`, one `admin`. Registration, email verification and social login are disabled. Accounts are created only with the CLI (`user:create`). Sign-in can require a 6-digit code emailed through AWS SES (Step 16); the address (`users.email`) and the 2FA switch (`users.two_factor_enabled`) are changed only with the CLI (`user:set-email`, `user:two-factor`), never from a screen.
- Every screen and API requires login except the login page and `/up`.
- The student sees **only her own** data. APIs never take a user ID from the path, query or body; they use the session's user.
- `/admin/*` is admin only. IDs outside the user's permission return 404.
- Correct answers are never sent to the client before the answer is recorded. Students never receive `draft` or `retired` questions.
- Every new route must be added to the authorization-matrix test `tests/authorization_matrix.rs` (a route missing from it fails the test).
- Sign-in uses `users.login_name`. The only real email address stored is each account's 2FA address (`users.email`, optional, not unique, never serialized to the client, shown only masked as `k***@gmail.com`, never logged). Tests use fictional `example.test` addresses. Routes live in `routes/web.rs` only; JSON endpoints go under `/api` there (the framework's `api` group has no session).

## Learning rules (spec §6; implemented in `src/learning/`)

- Review intervals `[1, 3, 7, 14]` days. Correct in review → next step; correct after step 4 → graduated. Wrong at any time → step 1, due tomorrow.
- Mastery = accuracy over the last 20 attempts. Locked in at ≥ 70% with ≥ 10 attempts. "Building now" = lowest mastery among topics with ≥ 5 attempts. Fewer than 5 attempts = not measured (never show it as 0%).
- Streak: a day counts with ≥ 1 finished round; one rest day per 7 days is forgiven.
- Round of 5: 3 weak-topic, 1 due review, 1 strong-topic question; no repeats within a round; approved questions only.
- Dates are Asia/Tokyo calendar days. Mastery, streak and tower are computed from `attempts`, never stored.

## Repo layout

The repo root holds only `doc/`, `sys/`, `CLAUDE.md`, `.gitignore` and `.github/` (GitHub requires workflows at the root). `sys/` is split by role:

- `sys/laravel/` — the Laravel Rust app and everything its tools need: source, the scaffold's `AGENTS.md` and AI skills (`.agents/skills/`), `Cargo.toml`, `package.json`, `node_modules/`, `target/`, `.env`. Run `cargo`, `npm` and `laravel` here.
- `sys/deploy/` — Docker and server files (not part of the Laravel project).
- `sys/Makefile` — runs everything; **run `make` from `sys/`** (it enters `laravel/` itself).

| Path | Contents |
| --- | --- |
| `doc/` | Spec (local only), draft screens, dev plans, dev results (local only), runbooks (local only) |
| `sys/laravel/src/` | Laravel Rust app: `app.rs`, `routes/web.rs` (no `api.rs`: the `api` group has no session; JSON goes under `/api` in `web.rs`), `policies/`, `http/handlers/`, `actions/`, `models/`, `jobs/`, `config/`, plus `learning/` and `content/` (own modules, pure Rust) and `actions/` (DB glue for import/review) |
| `sys/laravel/resources/js/pages/` | Inertia pages (Home, Question, Tower, Review, Settings, Admin) |
| `sys/laravel/resources/views/` | Server-side templates |
| `sys/laravel/AGENTS.md`, `sys/laravel/.agents/` | Scaffold's framework conventions and AI `skills/` (e.g. `writing-laravel-rust-apps`) |
| `sys/laravel/database/` | `migrations/` (Rust schema builder, forward-only), `seeders/`, `schema/` |
| `sys/laravel/tests/` | `#[laravel::test]` tests and the authorization matrix |
| `sys/laravel/e2e/` | Playwright scenario |
| `sys/deploy/` | `compose.dev.yml` + `Dockerfile.dev` + `dev-entrypoint.sh` (local), `Dockerfile`, `compose.prod.yml`, `deploy.sh`, `backup/` (Step 02, prod files are git-ignored), `.env.example` |
| `sys/Makefile` | Entry point for all commands (`cd laravel` inside each target) |
| `sys/laravel/Cargo.toml`, `package.json`, `.env.example` | Build and config files |
| `.github/workflows/` | `ci.yml` only (runs with `working-directory: sys`) |

## Stack

- Backend: Laravel Rust (Axum, Tokio, SQLx), PostgreSQL 17.
- Frontend: Inertia v3, React, TypeScript, Tailwind, Vite; `vite-plugin-pwa`. No SSR. Charts are hand-written SVG.
- Local dev: either on the host (`make db-up` + `make dev`) or fully in Docker (`make up`; `sys/deploy/compose.dev.yml`, profile `full`). In containers `node_modules` and `target` are named volumes, so host and container artifacts never mix. Docker Desktop on Windows does not forward file-change events, so Vite uses polling there and Rust changes may need `docker compose restart app`.
- Infra: Docker Compose + Traefik v3 + Cloudflare (zone `hannari.app`). No image registry: build on the admin's PC, `docker save | ssh docker load`, then `deploy.sh <sha>` on the VPS (it runs `migrate --force`, switches the app, checks `/up`, restores on failure). Runbook: `doc/runbook/deploy.md` (local only). The prod image is built from `sys/laravel` with `sys/deploy/Dockerfile`; `compose.prod.yml` and `deploy.sh` are git-ignored.
- Tests: `cargo test` (`#[laravel::test]`), `cargo clippy --all-targets`, `npm run check`, Playwright.

## Commands

Tools: Rust 1.99+ (1.100.1 installed), Node.js 22+, Docker Desktop, GNU make (`scoop install make`), the `laravel` CLI (installed to `~/.laravel/bin`; add it to PATH in Git Bash). Run `make` targets from `sys/` in Git Bash.

```bash
make help            # list targets
make install         # npm ci
make env             # create .env and APP_KEY (first run)
make db-up           # local PostgreSQL 17 (deploy/compose.dev.yml), waits until healthy
make dev             # = laravel dev (app on the host; needs Rust + Node)
make up              # everything in containers (PostgreSQL + app + Vite): http://localhost:8000
make down            # stop the containers (data kept); make logs / make sh for the app container
make db-reset        # wipe containers and volumes (DB data, node_modules, target)
make image           # production image eigo:local (IMAGE_TAG=<40-char sha> for a release)
make image-run       # smoke-test that image against the local DB (http://localhost:8080)
make test            # cargo test + npm run check + types:check
make lint            # cargo fmt --check + clippy -D warnings
make build           # production build (npm run build + cargo build --release)

laravel migrate      # run migrations (offers to create the DB)
laravel dev          # server + queue worker + Vite on http://127.0.0.1:8000
laravel route:list   # list routes (also: cargo run -- route:list)
cargo test           # backend tests (cargo test learning:: for the core logic)
cargo fmt --check && cargo clippy --all-targets
npm run check        # frontend lint, format and types
npm run build        # production frontend build
```

## Security conventions

- Cookies: HttpOnly, Secure, SameSite=Lax. Sessions are encrypted with `APP_KEY`, which lives only in `.env` (VPS and local), never in the repo, chat or logs.
- Production: `APP_ENV=production`, `APP_DEBUG=false`.
- Personal-data pages and JSON send `Cache-Control: no-store`; the service worker caches static assets only, never Inertia pages or `/api/*`.
- `sw.js` and `manifest.webmanifest` are `no-cache`; built assets are immutable. The site sends `noindex`.
- Login attempts are rate-limited.
