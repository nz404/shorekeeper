# Shorekeeper

Shorekeeper is a Rust workspace containing the Telegram bot and web dashboard for
monitoring and maintaining infrastructure.

## Workspace layout

- `crates/app` — application startup and service wiring.
- `crates/sk-config` — environment configuration and shared validation helpers.
- `crates/sk-db` — MySQL models, repositories, schema initialization, and SQL files.
- `crates/sk-infra` — SSH, Proxmox, SNMP, Docker, and ping integrations.
- `crates/sk-ai` — AI provider integration, mood, and response persona.
- `crates/sk-charts` — chart generation.
- `crates/sk-jobs` — monitoring, reporting, reminders, and maintenance jobs.
- `crates/sk-telegram` — Telegram handlers and menu dispatch.
- `crates/sk-web` — HTTP API, WebSocket, and static-file serving.
- `web-public/` — static dashboard files served from the project root at runtime.

## Requirements

Install Rust (stable), a C build toolchain, and the system libraries/tools used by
the integrations. On Debian/Ubuntu:

```sh
sudo apt-get update
sudo apt-get install build-essential pkg-config libssl-dev snmp iputils-ping
```

MySQL must be available and reachable by the application.

## Build and run

Create a local `.env` using the variables below, then run:

```sh
cargo check --workspace
cargo build --workspace --release
cargo run --release -p app
```

Keep `web-public/` at the repository root when running the backend; the web
service serves that directory directly.

## Environment variables

Required:

- `TELEGRAM_TOKEN` — Telegram bot token.
- `MY_CHAT_ID` — primary Telegram chat ID.

Optional:

| Variable | Default / purpose |
| --- | --- |
| `DB_HOST`, `DB_PORT`, `DB_USER`, `DB_PASSWORD`, `DB_NAME` | MySQL connection (`localhost`, `3306`, and `shorekeeper_db` are defaults). |
| `WEB_PORT`, `WEB_ADMIN_USER`, `WEB_PASSWORD`, `WEB_TRUST_PROXY` | Web listener and optional dashboard authentication; port defaults to `3000`. |
| `NODE_ENV` or `ENVIRONMENT` | Set to `production` to enable production mode. |
| `TELEGRAM_ADMIN_USER_IDS`, `TELEGRAM_ALLOWED_USER_IDS`, `TELEGRAM_ALERT_CHAT_IDS` | Comma-separated Telegram user/chat IDs. |
| `AI_PROVIDER`, `AI_API_KEY`, `AI_MODEL`, `AI_BASE_URL` | AI provider configuration; provider defaults to `groq`. |
| `ENABLE_SNMP_MONITOR` | Enable SNMP monitoring; enabled unless set to `false`. |
| `MONITOR_CPU_THRESHOLD`, `MONITOR_RAM_THRESHOLD`, `MONITOR_DISK_THRESHOLD` | Alert thresholds; defaults are `80`, `85`, and `90`. |
| `MONITOR_INTERVAL_MS` | SSH monitoring interval; defaults to `300000`. |
| `SSH_CMD_TIMEOUT_MS`, `SSH_LONG_TIMEOUT_MS`, `SSH_SESSION_TIMEOUT_MS` | SSH timeouts; defaults to `30000`, `600000`, and `300000`. |
| `PROXMOX_TLS_INSECURE`, `PROXMOX_CA_FILE`, `SYSTEM_CA_BUNDLE` | Proxmox TLS configuration. |
| `ELEVENLABS_API_KEY`, `ELEVENLABS_VOICE_ID` | Optional text-to-speech configuration. |
| `TIMEZONE`, `ADMIN_NAME` | Schedule timezone and display name; defaults to `Asia/Jakarta` and `Irvan`. |
| `SK_MASTER_KEY` | Optional master key for protected configuration. |

See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for the crate dependency
overview.
