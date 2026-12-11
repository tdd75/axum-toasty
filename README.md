# axum-toasty

`axum-toasty` is a Rust workspace built around an Axum HTTP API, Toasty models, Toasty migrations, an embedded Redis-backed background worker, and a small runbook CLI for operational tasks. The current project includes JWT authentication, user management, OpenAPI docs, runbook operations, and WebSocket endpoints for real-time updates.

Local development defaults to PostgreSQL for application data and Redis as the message broker.

## Current Scope

- Axum HTTP server with routes under `/api/v1/...`
- Swagger UI at `/docs` and OpenAPI JSON at `/docs/openapi.json`
- Auth flows: register, login, refresh token, logout, profile, change password, forgot password (email code → `verify-reset-otp` → `reset-password`). Registering returns `202` and emails a 6-digit code plus a confirmation link (both valid 24 hours); there is no session until the code is sent to `POST /api/v1/auth/verify-email-code/` (5 wrong tries void it) or the link is opened, and either signs the user in. Signing in to an unconfirmed account returns `403` and sends a fresh code and link, `POST /api/v1/auth/resend-verification/` (Turnstile action `resend_verification`) does the same and always answers `204`, unconfirmed accounts get no reset code, and a new sign-up or Google sign-in for the same email replaces an unconfirmed account. Accounts without a password (the seeded admin) are the exception: Google sign-in or a reset code claims and confirms them. Users an admin creates get the same confirmation email and must confirm before signing in. Emails are stored trimmed and lowercased. Access and refresh JWTs carry a `typ` claim and are not interchangeable, and travel in `HttpOnly; Secure; SameSite=Lax` cookies. Login takes an optional `remember` (default `true`); `false` sets session cookies without `Max-Age`, and refreshes and password changes keep that choice through a `session` claim on the refresh token. Each refresh rotates the refresh token; the old one stays valid for 30 more seconds so parallel requests or tabs refreshing at once all succeed; changing or resetting the password ends every other session (change password re-issues the current one)
- User search and CRUD endpoints
- Presigned file uploads to S3-compatible storage (AWS S3, Cloudflare R2, Backblaze B2, MinIO)
- File storage sample: upload, list, download, delete, and previews, and zip export of selected files with live progress
- Admin-only runbook API and CLI
- Admin log viewer at `/admin/logs`
- Embedded background worker for async tasks
- WebSocket endpoints for user sync and task progress
- Toasty migration artifacts under root-level `toasty/`
- Shared infrastructure and utilities under `src/core/` and `src/util/`
- Integration tests under `tests/`
- k6 load test script under `benchmark/`

## Workspace Layout

```text
axum-toasty/
├── src/
│   ├── main.rs                    # HTTP server entrypoint
│   ├── lib.rs
│   ├── api/                       # Axum handlers, route resources, websockets, runbook adapters
│   ├── config/                    # Stable config, app bootstrap, binary entrypoints
│   ├── core/                      # Shared application infrastructure
│   ├── dto/                       # API-facing request/response DTOs
│   ├── model/                     # Toasty models grouped by domain
│   │   ├── auth/                  # Password reset and refresh token models
│   │   └── user/                  # User model
│   ├── repository/                # Toasty persistence access grouped by domain
│   │   ├── auth/
│   │   └── user/
│   ├── service/                   # Reusable domain behavior grouped by domain
│   │   ├── auth/
│   │   └── user/
│   ├── task/                      # Background task handlers grouped by domain
│   │   ├── auth/
│   │   └── user/
│   ├── use_case/                  # Application workflows, grouped by module
│   └── util/                      # Shared adapter utilities
├── tests/                         # API, core, config, and setup integration tests
├── scripts/                       # Local development helper scripts
├── benchmark/                     # k6 benchmark script
├── deploy/                        # Production nginx template and certbot scripts
├── docker-compose.yml             # Local PostgreSQL + Redis
├── docker-compose.prod.yml        # Production-oriented compose starter
├── Dockerfile
└── Makefile
```

## Local Setup

### Prerequisites

- A recent stable Rust toolchain
- Docker with Docker Compose
- `nc` available locally for `make db-wait`
- poppler's `pdftoppm` (`brew install poppler` or `apt install poppler-utils`) for PDF thumbnails
- `k6` only if you want to run the benchmark script

### Environment

Start from `.env.example`:

```bash
cp .env.example .env
```

Important variables:

| Variable | Default | Purpose |
| --- | --- | --- |
| `APP_HOST` | `localhost` | HTTP bind host |
| `APP_PORT` | `8000` | HTTP bind port |
| `DATABASE_URL` | `postgresql://postgres:password@localhost:5432/axum_toasty` | Main database |
| `REDIS_URL` | `redis://localhost:6379` | Redis connection |
| `MESSAGE_BROKER` | `redis` | Broker for background jobs. Only `redis` is supported. |
| `JWT_SECRET` | `very-secured-secret` | JWT signing secret; override outside local development |
| `MAIL_PROVIDER` | `smtp` | Email backend: `smtp` or `resend` |
| `SMTP_HOST`, `SMTP_PORT`, `SMTP_TLS` | `smtp.gmail.com`, `465`, `true` | SMTP server |
| `SMTP_USER`, `SMTP_PASSWORD` | unset | SMTP credentials; the user is also the sender |
| `RESEND_API_KEY`, `RESEND_FROM` | unset | Resend API key and verified sender, used when `MAIL_PROVIDER=resend` |
| `TURNSTILE_SECRET_KEY` | unset | Cloudflare Turnstile secret; when set, login, register and forgot password need a valid `X-Turnstile-Token` header issued for that action |
| `ALLOWED_ORIGINS` | `*` | CORS origins |
| `WORKER_POOL_SIZE` | `10` | Concurrent worker task slots |
| `PAGE_SIZE_LIMIT` | unset | Optional maximum `page_size` accepted by paginated APIs |
| `S3_ENDPOINT`, `S3_BUCKET`, `S3_ACCESS_KEY`, `S3_SECRET_KEY` | unset | S3-compatible storage for file uploads; upload endpoints return `503` when unset |
| `S3_REGION` | `auto` | Storage region (`auto` for R2) |
| `S3_PUBLIC_URL` | `<S3_ENDPOINT>/<S3_BUCKET>` | Public base URL used to build file links, e.g. an R2 custom domain or `r2.dev` URL |
| `BACKUP_S3_BUCKET` | unset | Private bucket for database dumps, reached with the `S3_*` endpoint and keys; enables the daily backup |

If `MESSAGE_BROKER` is unset, the HTTP app can still run, but producer-based flows and the worker will not.

The SMTP defaults in `.env.example` send every email to Mailpit from `make docker-dev`; read them at http://localhost:8025.

### Quick Start

```bash
cp .env.example .env
make setup
make docker-dev
make db-migrate
make db-seed
make dev
```

The default `make` target is a first-time bootstrap shortcut and runs:

```bash
make
# equivalent to: make setup docker-dev db-migrate db-seed
```

Once the app is running:

- API: `http://localhost:8000`
- Swagger UI: `http://localhost:8000/docs`
- OpenAPI JSON: `http://localhost:8000/docs/openapi.json`
- Admin home: `http://localhost:8000/admin`
- Admin log viewer: `http://localhost:8000/admin/logs`

When `MESSAGE_BROKER` is configured, `make dev` starts the HTTP server and the background worker in the same process.

### Seed Data

`make db-seed` runs the `seed` runbook, which creates the admin account from `ADMIN_EMAIL` (required) if it does not already exist. The account has no password and is unconfirmed: its owner signs in with Google, or sets a password through forgot password, which also confirms it. Re-running it does not duplicate or modify the account.

## Common Commands

| Command | Description |
| --- | --- |
| `make setup` | Install `pre-commit` and `cargo-llvm-cov` |
| `make dev` | Run the HTTP server and embedded worker with debug logging |
| `make prod` | Run the HTTP server and embedded worker in release mode |
| `make test` | Run tests across the entire Rust workspace |
| `make test-cov` | Print workspace coverage summary |
| `make test-cov-report` | Generate and open the workspace HTML coverage report |
| `make lint` | Run `cargo fmt` and fail on any Clippy warning |
| `make ci` | Run the CI checks on a clean copy of `HEAD` without `.env` (also the pre-push hook) |
| `make db-generate [name=...]` | Generate a new Toasty migration from model changes |
| `make db-migrate` | Apply Toasty migrations |
| `make db-reset` | Reset the database through Toasty CLI |
| `make db-snapshot` | Print the current Toasty schema snapshot |
| `make db-seed` | Run the seed runbook |
| `make db-backup` / `make db-backups` / `make db-restore [key=...]` | Dump the database to the backup bucket, list dumps, or restore one (the newest by default); `prod-db-*` run the same inside the production container |
| `make docker-dev` | Start local PostgreSQL, Redis and Mailpit containers |
| `make benchmark` | Run the k6 benchmark script |

## HTTP API

Refer to the Swagger UI at `/docs` or the OpenAPI JSON at `/docs/openapi.json` for a complete and up-to-date list of available endpoints and their requirements.

Authenticated HTTP routes use `Authorization: Bearer <access_token>`.

### Users

`/api/v1/user/` is admin-only CRUD. Users carry a `role` (`admin` or `user`), which admins set on create and can filter by with `?role=`; `PATCH /api/v1/user/{id}/` only edits `email`, `first_name`, `last_name` and `phone`. Every user carries a `display_name`, set at creation to the full name or the email's local part; users change it through `PATCH /api/v1/user/profile/`, where a blank value resets it. Each other admin action has its own endpoint, all admin-only and returning the updated user:

- `PUT /api/v1/user/{id}/password/` (`{password}`): sets a new password and ends every session.
- `PUT /api/v1/user/{id}/status/` (`{active}`): `false` locks the account and ends every session; locked accounts get `403` on every sign-in method and `401` on refresh or with an existing access token.
- `PUT /api/v1/user/{id}/email-verification/` (`{verified}`)
- `PUT /api/v1/user/{id}/role/` (`{role}`)
- `PUT /api/v1/user/{id}/quota/` (`{quota_bytes}`): a per-user file quota; `null` falls back to the default.
- `DELETE /api/v1/user/{id}/sessions/`: ends every session (`204`).

Admins cannot delete or lock themselves or change their own role. Deleting a user also deletes their uploads and stored files. Users returned to admins include `active`, `has_password`, `google_linked` and `storage_quota_bytes`; `GET /api/v1/user/{id}/` and the action endpoints also include `security` (`passkey_count`, `session_count`).

The list accepts `order_by` (`id`, `email`, `first_name`, `last_name`, `created_at`, `updated_at`; prefix `-` for descending) and always puts the requesting admin first. The user list includes each user's file `storage` (`file_count`, `used_bytes`, `shared_count`, `quota_bytes`). `GET /api/v1/admin/stats/` (admin-only) returns totals: `user_count`, `admin_count`, `file_count`, `used_bytes` and `shared_count`.

Phone numbers are stored in E.164 (`+84912345678`); spaces, dashes, dots and brackets are stripped, and numbers without a country code are rejected.

### Google Sign-In

Set `GOOGLE_CLIENT_ID` and `GOOGLE_CLIENT_SECRET` from a Google Cloud OAuth client (type "Web application") and register `{APP_URL}/api/v1/auth/google/callback/` as its redirect URI. `GET /api/v1/auth/google/` sends the browser to Google; the callback signs in the account with that email, creating it on first use, replaces an unconfirmed account with the same email (anyone could have registered it), uses the Google picture as the avatar when the account has none, sets the auth cookies and opens `/`. Failures redirect to `/auth/login?error=google_failed` (or `google_unavailable` when not configured). Accounts created this way have no password, and every Google sign-in marks the account as linked; `GET /api/v1/user/profile/` reports it as `google_linked`, and `has_password` is false for accounts without a password, which set their first one through change password without `old_password`.

### Passkeys

WebAuthn passkeys use the `APP_URL` host as the relying party ID, so they only work from that origin. A signed-in user adds one with `POST /api/v1/user/profile/passkeys/options/` and then `POST /api/v1/user/profile/passkeys/` (`{token, name?, credential}`), lists them with `GET /api/v1/user/profile/passkeys/` and removes one with `DELETE /api/v1/user/profile/passkeys/{id}/`. Signing in has no email step: `POST /api/v1/auth/passkey/options/` returns a discoverable challenge, and `POST /api/v1/auth/passkey/` (`{token, credential}`) checks the assertion, sets the auth cookies and answers `204`. Only confirmed accounts can sign in this way. Challenges are single-use, expire after 5 minutes and are removed by the token cleanup task.

### Email Verification

Registering, admin-created users, unconfirmed sign-ins and `resend-verification` email a 6-digit code (valid 24 hours). The email's button opens `{APP_URL}/auth/verify-email?email=...&code=...`, which posts the same code to `POST /api/v1/auth/verify-email-code/`, so the code and the link are one credential. Profiles expose `email_verified`. Uploads of `kind: "file"` need a verified email, admins included; changing a user's email clears the verification.

### File Uploads

Files go straight from the client to the bucket through a presigned URL; the API never receives file bytes.

1. `POST /api/v1/upload/presign/` with `{"kind": "avatar", "content_type": "image/png", "size": 12345}`. The response contains `upload_id`, `method`, `upload_url`, `headers` and `expires_in` (600 seconds).
2. Send the file to `upload_url` using `method` and every header in `headers`.
3. Pass `upload_id` to the endpoint that uses the file, e.g. `PATCH /api/v1/user/profile/` with `{"avatar_upload_id": 12}`. `{"avatar_upload_id": null}` removes the avatar. The previous file is deleted.

```bash
curl -X PUT "<upload_url>" -H "content-type: image/png" --data-binary @avatar.png
```

Each `kind` (`UploadKind` in `src/constant/`) defines its allowed content types and maximum size; `avatar` accepts JPEG, PNG, WebP or GIF up to 5 MB. To add an upload type, add a kind and call `upload_service::attach` from the endpoint that receives the `*_upload_id`. Uploads are tracked in the `uploads` table; ones never attached are removed by an hourly cron task after 24 hours. `DELETE /api/v1/upload/{id}/` drops an unfinished upload right away so its size stops counting toward the quota.

### Google Drive Transfer

Users can copy a folder from Google Drive into their files, or from their files to Google Drive. It uses the Google sign-in client (`GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`); enable the Google Drive API for it, add the `https://www.googleapis.com/auth/drive` scope to the consent screen and register `{APP_URL}/api/v1/drive/callback/` as another redirect URI. While the consent screen is unverified, Google only lets its test users connect. Leave `GOOGLE_API_URL` empty: when set, every Google OAuth and Drive call goes to that base URL instead (`/token`, `/revoke`, `/userinfo`, `/drive/v3`, `/upload/drive/v3`), which the tests use to point at a local mock.

- `GET /api/v1/drive/connect/`: sends the browser to Google; the callback stores the connection (the refresh token is encrypted with a key derived from `JWT_SECRET`, so changing it means reconnecting) and opens `/user/files?connections=1` (the Connections dialog on the Files page), adding `&drive_error=failed` (or `unavailable`) on failure.
- `GET /api/v1/drive/`: `available`, `connected` and `email`.
- `GET /api/v1/drive/item/?parent_id=…`: lists a Drive folder (My Drive's top level without `parent_id`) for picking; Google Docs, Sheets and the like are left out since they have no file content.
- `POST /api/v1/drive/transfer/` with `{"direction": "from_drive", "drive_folder_id": "…", "folder_id": 7}`: `202` with a `task_id`; progress streams on `/ws/v1/task/{task_id}/`. `from_drive` copies the Drive folder into the app folder, `to_drive` copies the app folder into the Drive folder; a missing `drive_folder_id` means My Drive and a missing `folder_id` the top level.
- `DELETE /api/v1/drive/`: disconnects and withdraws access; copied files stay on both sides.

A transfer is a one-off copy: the source folder becomes a subfolder of the destination (a top-level source copies its contents), and the originals are left alone. Folders with the same name are merged and files the destination already has with the same name and size are skipped, so running it again only copies what is new. Files over the size limit or the user's quota are skipped.

### File Storage

`GET /api/v1/health/` returns `{"status": "ok"}` once the app can serve requests and reach the database; container healthchecks use it.

`/api/v1/file/` is a sample resource built on uploads with `kind: "file"` (any content type, up to 5 GB each, the largest single presigned PUT, and 2 GB per user by default, set by `quota_bytes` in `UploadKind` and overridable per user by admins; send `file_name` when presigning):

- `GET /api/v1/file/`: the current user's files in one folder (`folder_id`, the top level when absent), paginated, with `used_bytes`, `quota_bytes` and `extensions` (the user's file extensions, most common first). `order_by` takes `name`, `size` or `created_at` (prefix `-` for descending); newest first by default. `name` searches every folder by part of the file name, ignoring case (`%` and `_` match literally); `ext` (e.g. `pdf`) does the same by file extension, and `media` (`audio`, `video`, `image` or `document`: PDFs, office files, EPUBs and text) by content type. Each item has a `preview_url` (inline, valid for one hour) for thumbnails and previews.
- `POST /api/v1/file/conflicts/` with `{"folder_id": 3, "names": ["a.txt", "b.txt"]}`: returns `{"names": [...]}`, the given names that already exist in that folder, so the client can ask before uploading.
- `POST /api/v1/file/` with `{"upload_id": 12, "folder_id": 3, "on_conflict": "keep_both"}`: saves an uploaded file, in a folder when `folder_id` is set. `on_conflict` decides what happens when the folder already has a file with that name: `replace` deletes the existing ones, `keep_both` renames the new file to `name (1).ext`, `name (2).ext`, ...; without it duplicates are kept as they are. Images, EPUB books (their cover) and PDFs (their first page, drawn with poppler's `pdftoppm`) get a 320px thumbnail from a background task; it appears as `thumbnail_url` once ready. `cargo run --bin runbook -- run generate-thumbnails` creates missing ones for files stored earlier.
- `GET /api/v1/file/{id}/`: file details plus a `download_url` valid for one hour that downloads under the original name.
- `PATCH /api/v1/file/{id}/` with `{"name": "..."}`: renames a file. Names are trimmed and must be 1–255 characters without `/` or `\`.
- `DELETE /api/v1/file/{id}/`: deletes the record and the object.
- `POST /api/v1/file/move/` with `{"file_ids": [1], "folder_ids": [2], "target_id": 3}`: moves files and folders into a folder, or to the top level when `target_id` is absent (`204`). A folder cannot move into itself or its subfolders.
- `PUT /api/v1/file/{id}/cover/` with `{"file_id": 9}` (an image in the library) or `{"upload_id": 14}` (a picture uploaded with `kind: "cover"`, deleted once used): renders a 640px cover and stores it as the file's `thumbnail_url`, e.g. a track cover in the music player.
- `POST /api/v1/file/cover/find/` with `{"scope": "missing"}` (`all`, `missing` or `selected` with `file_ids`): `202` with a `task_id`; progress streams on `/ws/v1/task/{task_id}/`. Songs go in the order of the music list (by name), four at a time, and each one found streams in the progress `result` as `{"file": ...}`. A song takes its embedded artwork when it has one; otherwise its tags (or a file name such as `Title - Artist` or `Title_Artist_-123456`) are looked up on Deezer, then on the iTunes Search API, each paced to stay under its rate limit (iTunes allows one search about every 3 seconds). A file name that also carries the original Chinese, Japanese or Korean title is searched by that. The closest match by title and artist, in either order and ignoring accents, becomes the cover. Songs with no close enough match keep what they had.
- `POST /api/v1/file/{id}/share/`: turns on a public link and returns the file with its `share_token`. Anyone opening `GET /api/v1/share/{share_token}/` is redirected to the file, shown inline under its original name. `DELETE` on the same path turns the link off.
- `POST /api/v1/folder/{id}/share/`: shares a folder with everything nested in it and returns the folder with its `share_token`; `DELETE` turns it off. Without signing in, `GET /api/v1/share/folder/{share_token}/` (optionally `?folder_id=` for a nested folder) lists `path`, `folders` and `files` with preview links, and `GET /api/v1/share/folder/{share_token}/file/{id}/` redirects to a download of a file inside it. The frontend shows this at `/s/{share_token}`.
- `POST /api/v1/file/export/` with `{"ids": [1, 2], "folder_ids": [3]}`: returns `202` with a `task_id` and the zip `name` (`<folder>.zip` for a single folder, otherwise `files-<UTC time>.zip`) and zips the selected files, and everything inside the selected folders, in the background, keeping the folder layout. Only text-like files are deflated; media and archives are stored as-is, small files are fetched from storage in parallel, and the zip streams straight into a multipart upload without touching the disk. Progress arrives on `/ws/v1/task/{task_id}/`; the final message carries `result.download_url` and `result.name`. Zips are stored as pending uploads and cleaned up after 24 hours. Each user runs up to `export.concurrent_per_user` exports at once: later ones wait in a queue (reporting a waiting message) and start when an earlier one finishes, or after an hour if a worker died. Up to `export.queue_max` can be unfinished; more return `429`.
- `DELETE /api/v1/file/export/{task_id}/`: cancels a queued or running export, whose task reports `Export cancelled` within a few seconds, or deletes a finished export's zip right away (`204`; `404` when there is nothing left). The web app calls it when the user closes an export.

Folders live under `/api/v1/folder/`:

- `GET /api/v1/folder/`: subfolders of `parent_id` (the top level when absent), sorted by name; `name` searches every folder instead.
- `POST /api/v1/folder/` with `{"name": "...", "parent_id": 3}`: creates a folder.
- `GET /api/v1/folder/{id}/`: the folder with its `path` of ancestors from the top level down.
- `PATCH /api/v1/folder/{id}/` with `{"name": "..."}`: renames it.
- `DELETE /api/v1/folder/{id}/`: deletes it with its subfolders and files.

The music player's state lives under `/api/v1/player/`, so playback resumes after a reload and on the user's other devices (volume stays per device):

- `GET /api/v1/player/`: the saved `queue` (files with fresh `preview_url`s, deleted ones dropped), `current` index, `position` in seconds, `shuffle`, `repeat` (`off`, `all` or `one`) and `updated_at` (`null` before the first save).
- `PUT /api/v1/player/` with `{"queue": [1, 2], "current": 0, "position": 12.5, "shuffle": false, "repeat": "off"}`: saves it (`204`); the latest save wins. Queues hold up to 500 tracks.
- `POST /api/v1/player/play/` with `{"media": "audio", "name": "lofi", "file_id": 7, "shuffle": true, "repeat": "all"}`: queues every matching track (all of them when `name` is absent, or a playlist's tracks with `playlist_id`), shuffled on the server when `shuffle` is set with `file_id` first, saves it and returns the new state. `position` keeps `file_id` playing where it was, e.g. when toggling shuffle.

Playlists live under `/api/v1/playlist/`. Every user has one `liked` playlist, made on first use, that can't be renamed or deleted; liking a track adds it there. Tracks whose file is deleted drop out of every playlist.

- `GET /api/v1/playlist/`: the user's playlists (liked first) with `track_count`. `POST` with `{"name": "Chill"}` creates one (`201`); `GET`, `PUT` (rename) and `DELETE` work on `/api/v1/playlist/{id}/`.
- Document shelves, photo albums and video collections reuse the same endpoints with `kind` set to `shelf`, `album` or `collection`: `POST` with `{"name": "To read", "kind": "shelf"}` creates one, and `GET /api/v1/playlist/?kind=shelf` lists them, each with `recent`: up to 6 of its latest added files, newest first, for showing covers. The plain list leaves these out, so they never show up among music playlists.
- `GET /api/v1/playlist/{id}/track/?page=1&page_size=50`: the tracks as files, liked ones newest first and others in the order they were added. `POST` with `{"file_ids": [1, 2]}` adds tracks, skipping ones already there (at most 500 per request); `DELETE /api/v1/playlist/{id}/track/{file_id}/` removes one.
- `GET /api/v1/like/`: ids of every liked file. `PUT` and `DELETE` on `/api/v1/like/{file_id}/` like and unlike a file (`204`).

Browser uploads need a CORS rule on the bucket that allows `PUT` with the `content-type` header from the frontend origin.

- Cloudflare R2: `S3_ENDPOINT=https://<account_id>.r2.cloudflarestorage.com`, `S3_REGION=auto`, and `S3_PUBLIC_URL` set to the bucket's public domain.
- AWS S3: `S3_ENDPOINT=https://s3.<region>.amazonaws.com`, `S3_REGION=<region>`. Allow public reads on `avatar/*` (bucket policy) or put CloudFront in front and set `S3_PUBLIC_URL` to it.

### System Config

Admins can change some limits at runtime without a deploy. Each one is declared in `SYSTEM_CONFIGS` (`src/constant/mod.rs`) with a default and an allowed range; the `system_configs` table only stores overrides, so a key without a row uses its default. Values are read from the database when needed, so changes apply on every instance right away.

- `GET /api/v1/admin/config/`: every config with `value` (in effect), `default_value`, `min`, `max`, a localized `description` and `updated_at` (`null` while the default applies).
- `POST /api/v1/admin/config/` with `{"key": "export.concurrent_per_user", "value": 3}`: sets an override (`201`; `409` if already set, `404` for unknown keys, `400` when out of range).
- `GET /api/v1/admin/config/{key}/`, `PATCH /api/v1/admin/config/{key}/` with `{"value": 3}` (creates the override if missing), `DELETE /api/v1/admin/config/{key}/` (back to the default, `204`).

| Key | Default | Meaning |
| --- | --- | --- |
| `export.concurrent_per_user` | 2 | Exports one user runs at once |
| `export.queue_max` | 5 | Unfinished exports per user, running or waiting |
| `export.prefetch_concurrency` | 8 | Files fetched in parallel while zipping |
| `export.prefetch_max_mb` | 8 | Files up to this size are fetched ahead into memory |
| `download.url_expires_minutes` | 60 | Lifetime of download links (previews stay at one hour) |
| `upload.pending_ttl_hours` | 24 | Age at which unfinished uploads and export zips are removed |

## Database Backups

With `BACKUP_S3_BUCKET` set, the worker dumps Postgres every day at 20:00 UTC (03:00 in Vietnam) with `pg_dump --format=custom` to `postgres/<APP_URL host>/<YYYYMMDD-HHMMSS>.dump` in that bucket and keeps the newest 14 per host, so environments can share one bucket. Use a bucket with no public access: the upload bucket is usually served publicly, and a dump holds every account.

```bash
make db-backup                                   # back up now
make db-backups                                  # list dumps, newest first
make db-restore                                  # restore the newest dump
make db-restore key=postgres/example.com/20260101-200000.dump
make prod-db-backup                              # the same, inside the running production container
```

Restoring runs `pg_restore --clean --if-exists --single-transaction`, replacing every table, migration history included. Local runs need `pg_dump`/`pg_restore` of the server's major version on `PATH` (the production image installs them).

## Code Organization

Runtime code is grouped by function first, then by module where useful:

- `src/api/`: HTTP handlers and adapter boundaries. Handlers should stay thin: extract inputs, call a use case, and map the response.
- `src/dto/*_dto.rs`: API-facing data shapes.
- `src/use_case/<module>/*_use_case.rs`: endpoint workflow and transaction-aware orchestration.
- `src/service/*_service.rs`: reusable behavior shared across use cases.
- `src/repository/*_repository.rs`: Toasty query and persistence code.
- `src/task/*_task.rs`: background task handlers.
- `src/model/*.rs`: Toasty models, kept flat until a larger cohesive group warrants its own module.
- `src/constant/`: app constants.
- `src/util/`: shared adapter utilities such as JWT, password, mailer (SMTP / Resend), CORS, and URL helpers.
- `src/core/`: shared infrastructure such as database access, middleware, background processing, caching, broadcasting, and operational tooling.

Tests intentionally focus on API behavior and a small set of core/business-critical flows. Prefer request/response tests in `tests/api/` for user-visible behavior, plus focused external tests under `tests/core/`, `tests/config/`, or `tests/util/` when the logic is genuinely reusable or risky.

## Monitoring (Grafana Cloud)

Traces, logs and metrics are exported over OTLP/HTTP to Grafana Cloud (Tempo, Loki, Mimir) when `OTEL_EXPORTER_OTLP_ENDPOINT` is set; tests never export.

- `OTEL_EXPORTER_OTLP_ENDPOINT`: the stack's OTLP gateway, e.g. `https://otlp-gateway-prod-ap-southeast-1.grafana.net/otlp`.
- `OTEL_EXPORTER_OTLP_HEADERS`: `Authorization=Basic%20<base64(instance_id:token)>`, using a Cloud access policy token with metrics, logs and traces write scopes.
- `OTEL_RESOURCE_ATTRIBUTES`: `deployment.environment=dev` or `prod`, used to filter one stack by environment. `service.name` defaults to `axum-toasty`.

The dashboard in `monitoring/grafana-dashboard.json` (uid `axum-toasty`, environment picker) can be imported into the stack.

Each request becomes a server span named `{method} {route}`, INFO logs carry their trace id, and `http.server.request.duration` (seconds) is recorded per method, route and status.

## Toasty Schema Management

Toasty migrations follow the project-local CLI pattern from the Toasty guide: the `toasty-cli` crate is used by the [toasty binary](./src/config/bin/toasty.rs), because the CLI needs access to this project's model types. Configuration lives in [Toasty.toml](./Toasty.toml).

Typical schema workflow:

```bash
# edit Toasty models under src/model/
make db-generate name=describe_change
# review generated SQL under toasty/migrations/
make db-migrate
```

Useful direct commands:

```bash
cargo run --bin toasty -- migration generate
cargo run --bin toasty -- migration apply
cargo run --bin toasty -- migration snapshot
cargo run --bin toasty -- migration drop --latest
cargo run --bin toasty -- migration reset
```

`migration generate` compares the current registered Toasty models with the latest snapshot and writes artifacts under root-level `toasty/`. `migration apply` records applied migrations in Toasty's `__toasty_migrations` table. `migration drop` removes migration files and history only; it does not undo changes already applied to the database. Use `migration reset` when you intentionally want to drop tables and rebuild from migration history.

## Admin Log Viewer

The app includes a browser-based admin log viewer for inspecting request-scoped logs without using external tools.

Routes:

- `GET /admin`: small admin navigation page
- `GET /admin/logs`: request log viewer UI and JSON data endpoint

Current capabilities:

- Search requests by `request_id` or path text
- Filter requests by UTC time range
- Download all events for a selected request as a JSON file

Notes:

- The viewer reads from the latest `logs/axum/app.log.*` file by default.
- `/admin` and `/admin/logs` do not run inside the transaction middleware.


### WebSocket Endpoints

WebSocket authentication uses the `access_token` cookie or a query parameter (e.g., `?token=<access_token>`).
For locale-aware task updates, clients can also pass `?lang=<locale>` on the websocket URL.

- `/ws/v1/user/`: user data sync; send a user id, which must be your own unless you are an admin.
- `/ws/v1/task/{task_id}/`: progress of a background task. On connect the last cached state is sent, then every update as `{"event_type": "task_progress", "data": {"task_id", "user_id", "percent", "status", "message", "result"}}`, where `status` is `running`, `completed` or `failed`. A task is marked alive in Redis when queued and keeps refreshing that mark while it runs. A task left `running` without the mark (its server restarted mid-way, e.g. in a deploy) is reported, and cached, as `failed` with a "start it again" message, here and in `GET /api/v1/task/`; so is a task with no cached state and no mark, e.g. one lost over an hour ago.
- `GET /api/v1/task/?ids=a,b`: the last cached state of up to 50 of the caller's tasks in one request, as `{"items": [...]}` with the same `data` shape; unknown or other users' ids are left out. Clients use it to restore progress after a reload, then subscribe only to tasks still running.
- `DELETE /api/v1/task/{task_id}/`: asks one of the caller's running tasks to stop (`204`, or `404` when it isn't running). A Google Drive transfer or cover search stops before its next file and completes with what it did so far.

## Runbook CLI and API

The runbook binary is intended for operational scripts that reuse application services and data access.

List available runbooks:

```bash
cargo run --bin runbook -- list
```

Run the seed script:

```bash
cargo run --bin runbook -- run seed
```

Delete refresh tokens for a user:

```bash
cargo run --bin runbook -- run delete-refresh-tokens-by-email --email user@example.com
```

Create missing thumbnails for stored images and EPUB books:

```bash
cargo run --bin runbook -- run generate-thumbnails
```

The same functionality is exposed over HTTP for authenticated admin users:

```bash
curl http://localhost:8000/api/v1/runbook/ \
  -H "Authorization: Bearer <admin_access_token>"
```

```bash
curl -X POST http://localhost:8000/api/v1/runbook/run/ \
  -H "Authorization: Bearer <admin_access_token>" \
  -H "Content-Type: application/json" \
  -d '{"name":"delete-refresh-tokens-by-email","args":["--email","user@example.com"]}'
```

## Background Worker

The main `axum-toasty` server process consumes background jobs from Redis and also initializes scheduled job publishing. There is no separate worker process to start.

Notes:

- Local `docker-compose.yml` starts PostgreSQL and Redis only.
- Redis is the only supported broker in this project.
- Email delivery goes through the `Mailer` trait (`src/util/mailer.rs`); `MAIL_PROVIDER` picks SMTP or the Resend HTTP API, and the matching credentials must be set.

## Testing and Benchmarking

- `make test` runs the complete `axum-toasty` test suite with `cargo test`
- The test suite prefers lightweight SQLite-backed execution where possible
- Use PostgreSQL-backed tests only when behavior depends on the real database engine
- `make test-cov` and `make test-cov-report` use workspace coverage with the exclusions configured in `Makefile`
- `make benchmark` runs the k6 script in `benchmark/index.js`

The benchmark script expects the API to be running and logs in with `ADMIN_EMAIL` and `ADMIN_PASSWORD` passed to k6; the seeded admin has no password, so set one through forgot password first.

`benchmark/realistic.js` models signed-in people using the Files app with human pauses (open the page, browse folders, search, preview, share, rename, upload now and then). It never logs in, so Turnstile stays on:

1. `runbook run bench-seed --users 500 --files 30 --out bench-sessions.json` creates verified `bench-N@bench.invalid` users with folders, file records and a session each, and writes the sessions as JSON.
2. `k6 run -e BASE_URL=https://example.com -e SESSIONS=bench-sessions.json -e VUS=200 benchmark/realistic.js` ramps to `VUS` people (`RAMP`, default `30s`) and holds them (`HOLD`, default `3m`). Set `API_URL` when the API is on another origin.
3. `runbook run bench-cleanup` deletes every `bench-*@bench.invalid` user with their sessions, folders, files and stored objects.

## Deployment Notes

The repo includes a `Dockerfile`, `docker-compose.prod.yml`, and the nginx/certbot files under `deploy/`. Treat them as a deployment starting point rather than the default local path. Review environment variables, bootstrap commands, and enabled broker services before using them in production.

To run the backend stack on a single VPS:

```bash
cp .env.prod.example .env.prod   # fill in JWT_SECRET, POSTGRES_PASSWORD (also in DATABASE_URL), ADMIN_EMAIL, APP_URL and PUBLIC_HOST
make docker-prod   # first start, or when compose services/networks change: restarts the whole stack
make deploy        # later releases: no downtime
```

From a workstation, `make release-prod` ships `main` of this repo and the frontend (`FE_DIR`, default `../my-sveltekit`) to the server in `PROD_HOST` (`user@host`, set in `.env`). It refuses to run unless both repos are clean and match `origin/main`, backs up the database, copies the code to `/opt/axum-toasty` and `/opt/my-sveltekit` with rsync, stops if the server's `.env.prod` lacks a variable from `.env.prod.example`, runs `make deploy` for the backend then the frontend (logs in `/root/deploy-be.log` and `/root/deploy-fe.log`), and checks `PROD_URL/api/v1/health/`.

`make deploy` builds the image while the old container keeps serving, runs migrations and the seed in a one-off container, then `scripts/rollout.sh` starts a new axum container next to the old one, waits until its healthcheck (`GET /api/v1/health/`) passes, points the nginx upstream at it and reloads nginx, and only then stops the old one with `SIGTERM` (in-flight requests finish). If the new container never becomes healthy it is removed and the old one keeps running. Upstreams live in `data/nginx/upstreams/` (defaults come from `BACKEND_UPSTREAM` and `FRONTEND_UPSTREAM`); after a rollout they point back at the service name. The frontend repository's `make deploy` uses the same script. Because old and new code briefly run side by side, migrations must stay backward compatible: add columns or tables in one release, drop or rename them in a later one. Scheduled jobs may run twice during that short overlap.

- nginx is the only public entry point (`80`, `443`). It serves `PUBLIC_HOST` over HTTPS, redirects HTTP to HTTPS, routes `/api/*`, `/ws/*` and `/docs` to axum, and everything else to `frontend:3000`. Upstreams keep idle keepalive connections and resolve at runtime, so nginx starts without the apps.
- Services deployed separately share the external Docker network `web` (`make docker-prod` creates it). The frontend is expected there as `frontend:3000`; if it is not running, non-API paths return `502` while the API keeps working. nginx joins `web` with the alias `api` and proxies port `8000` to axum, so other services call the API as `http://api:8000` and get the same failover during a rollout.
- certbot issues and renews the Let's Encrypt certificate through the webroot challenge. A bare IPv4 `PUBLIC_HOST` gets a short-lived (~6 day) IP certificate; a domain gets a regular one. nginx starts with a temporary self-signed certificate and reloads automatically once the real one is in `data/certbot/`.
- The same stack runs on a workstation without pushing code: set `ENV_FILE=.env.dev` in `.env` (as `.env.example` does) and build `.env.dev` from `.env.prod.example` with `postgres`/`redis` as hosts. `make deploy` then builds from the working tree. Set `CERTBOT_ENABLED=false` when a tunnel such as Cloudflare Tunnel serves HTTPS in front; point it at `https://localhost:443` with TLS verification off, since nginx keeps its self-signed certificate.
- FE and BE share one origin, so the `Secure; SameSite=Strict` auth cookies work without CORS.
- PostgreSQL and Redis are reachable only on the internal Compose network.
- Migrations and the seed run before the app starts (`make docker-prod`, `make deploy`). The seed creates the `ADMIN_EMAIL` account if it is missing. The container refuses to start without `JWT_SECRET` and `APP_URL`.
- Building the release binary needs a few GB of RAM; add swap on small VPS plans or build the image elsewhere.

## License

Distributed under the [MIT License](./LICENSE).
