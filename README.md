# Shorekeeper

Shorekeeper is a Telegram bot and web dashboard for monitoring and managing servers and infrastructure. It combines SSH, Docker, Proxmox, SNMP, ping monitoring, reminders, notes, scheduled reports, and an AI assistant in one Docker-deployed service.

[![Docker build](https://github.com/nz404/shorekeeper/actions/workflows/docker-publish.yaml/badge.svg?branch=main)](https://github.com/nz404/shorekeeper/actions/workflows/docker-publish.yaml) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/nz404/shorekeeper)

Repository: [nz404/shorekeeper](https://github.com/nz404/shorekeeper). Docker image: `ghcr.io/nz404/shorekeeper`. The workflow publishes `latest`, branch tags, `sha-<short>`, and semantic-version tags.

## Features

- Telegram bot and web dashboard
- SSH aliases and guarded command execution
- Docker container management over SSH
- Ping/HTTP and SNMP monitoring
- Proxmox VM/CT visibility
- Scheduled maintenance and reports
- Reminders, notes, alerts, and infrastructure troubleshooting
- OpenAI-compatible AI chat

## Documentation

- [Docker deployment](docs/docker.md)
- [Architecture](docs/architecture.md)

## Prerequisites

- Docker Engine and Docker Compose v2
- A MySQL or MariaDB database
- A Telegram bot token and admin chat ID
- Network access to monitored servers and devices

## Deploy with Docker Compose

External or host database:

```sh
docker compose -f compose.yaml up -d --build
```

Bundled MariaDB:

```sh
docker compose -f compose.bundled-db.yaml up -d
```

Copy `.env.example` to `.env` and set at least `TELEGRAM_TOKEN`, `MY_CHAT_ID`, `DB_PASSWORD`, and, for external databases, `DB_HOST` and `DB_USER`.

Build from source instead of pulling GHCR:

```sh
docker compose -f compose.yaml -f compose.build.yaml up -d --build
```

## Deploy with GHCR

```sh
docker compose -f compose.yaml up -d
```

Bundled MariaDB:

```sh
docker compose -f compose.bundled-db.yaml up -d
```

Download the selected stack without checking out a repository:

```sh
curl -fLO https://raw.githubusercontent.com/nz404/shorekeeper/main/compose.yaml
```

```sh
curl -fLO https://raw.githubusercontent.com/nz404/shorekeeper/main/compose.bundled-db.yaml
```

Optional source build override:

```sh
curl -fLO https://raw.githubusercontent.com/nz404/shorekeeper/main/compose.build.yaml
```

## Portainer

1. Open **Stacks > Add stack > Web editor**.
2. Use `compose.yaml` for an external database or `compose.bundled-db.yaml` for bundled MariaDB.
3. Set the required environment variables.
4. Deploy the stack and wait for Shorekeeper to become healthy.
5. For updates, choose **Re-pull image and redeploy**.

The external stack requires `TELEGRAM_TOKEN`, `MY_CHAT_ID`, `DB_HOST`, `DB_USER`, and `DB_PASSWORD`. The bundled stack requires `TELEGRAM_TOKEN`, `MY_CHAT_ID`, and `DB_PASSWORD`.

### Portainer migration

Stacks already deployed in Repository mode must re-point their compose path to the new stack file, or paste the new file contents in the Portainer Web editor. Named volumes and variables are unchanged, so existing data is retained.

## Database setup

Create the database and application user on the database server:

```sql
CREATE DATABASE shorekeeper_db
  CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

CREATE USER 'shorekeeper'@'APP_HOST_IP'
  IDENTIFIED BY 'STRONG_PASSWORD';

GRANT ALL PRIVILEGES ON shorekeeper_db.*
  TO 'shorekeeper'@'APP_HOST_IP';

FLUSH PRIVILEGES;
```

Configure MySQL/MariaDB `bind-address` for the private network and restrict TCP port `3306` to the Shorekeeper application server. Do not expose the database port to the public internet.

Setup C uses MariaDB 11, named volume `shorekeeper_db_data`, and does not publish the database port.

## Environment variables

| Variable | Required? | Default | Description |
|---|---|---|---|
| `TELEGRAM_TOKEN` | Yes | — | Telegram bot token. |
| `MY_CHAT_ID` | Yes | — | Primary/admin chat ID. |
| `TELEGRAM_ADMIN_USER_IDS` | No | Empty | Additional comma-separated admin IDs. |
| `TELEGRAM_ALLOWED_USER_IDS` | No | Empty | Legacy/allowed user IDs. |
| `TELEGRAM_ALERT_CHAT_IDS` | No | Empty | Comma-separated alert destinations. |
| `DB_HOST` | Yes for external/host DB | — | Database host; use `db` in setup C. |
| `DB_PORT` | No | `3306` | Database port. |
| `DB_USER` | Yes for external/host DB | `shorekeeper` | Database username. |
| `DB_PASSWORD` | Yes | — | Database password. |
| `DB_NAME` | No | `shorekeeper_db` | Database name. |
| `WEB_PORT` | No | `3000` | Dashboard port. |
| `WEB_ADMIN_USER` | No | `admin` | Dashboard administrator name. |
| `WEB_PASSWORD` | Recommended | — | Dashboard password. |
| `WEB_TRUST_PROXY` | No | `false` | Trust proxy headers only behind a trusted proxy. |
| `AI_PROVIDER` | No | `groq` | OpenAI-compatible provider. |
| `AI_API_KEY` | No | Empty | AI provider API key. |
| `AI_MODEL` | No | `llama-3.3-70b-versatile` | AI model name. |
| `AI_BASE_URL` | No | Empty | Custom API base URL. |
| `ENABLE_SNMP_MONITOR` | No | `true` | Enable SNMP monitoring. |
| `MONITOR_CPU_THRESHOLD` | No | `80` | CPU alert threshold (%). |
| `MONITOR_RAM_THRESHOLD` | No | `85` | RAM alert threshold (%). |
| `MONITOR_DISK_THRESHOLD` | No | `90` | Disk alert threshold (%). |
| `MONITOR_INTERVAL_MS` | No | `300000` | Monitoring interval in milliseconds. |
| `SSH_CMD_TIMEOUT_MS` | No | `30000` | SSH command timeout. |
| `SSH_LONG_TIMEOUT_MS` | No | `600000` | Long SSH command timeout. |
| `SSH_SESSION_TIMEOUT_MS` | No | `300000` | SSH session timeout. |
| `SK_MASTER_KEY` | No | Empty | Reserved encryption master key. |
| `PROXMOX_TLS_INSECURE` | No | `true` | Allow unverified Proxmox certificates. |
| `TIMEZONE` | No | `Asia/Jakarta` | IANA timezone. |
| `ADMIN_NAME` | No | `Irvan` | Administrator display name. |
| `IMAGE_TAG` | No | `latest` | GHCR tag used by Portainer stacks. |
| `NPM_NETWORK` | No | `npm_default` | External NPM Docker network name. |

Full variable definitions and examples are in [docs/docker.md](docs/docker.md).

## Telegram commands and menus

| English command | Purpose |
|---|---|
| `/help` or `/menu` | Show the main menu. |
| `/status` | Check all monitored servers. |
| `/ping-target` | Add a ping/HTTP target. |
| `/ssh-add` | Add an SSH alias. |
| `/ssh <alias> <command>` | Run a command on an SSH alias. |
| `/note` | Add a note. |
| `/note-find` | Search notes. |
| `/schedule` | Set morning or evening report time. |
| `/maintenance-set` | Configure SSH maintenance. |
| `/ai-provider`, `/ai-model`, `/ai-key` | Configure AI provider, model, or key. |

### Deprecated aliases

| Deprecated alias | Current command |
|---|---|
| `/monitor`, `/cek server` | `/status` |
| `/jadwal` | `/schedule` |
| `/maint_set` | `/maintenance-set` |
| `/ping_add` | `/ping-target` |
| `/ssh_add` | `/ssh-add` |
| `/note_find` | `/note-find` |
| `/ai_provider` | `/ai-provider` |
| `/ai_model` | `/ai-model` |
| `/ai_key` | `/ai-key` |

The main Telegram menu includes Server Monitor, Ping Target, Docker, Proxmox, SNMP/MikroTik, SSH Aliases, Reminders, Notes, Report Schedule, AI Configuration, Troubleshoot, and Maintenance.

## Nginx Proxy Manager

Create an HTTPS Proxy Host, set **Scheme** to `http`, forward to the Docker host on `WEB_PORT` or to `shorekeeper:3000` on a shared Docker network, and enable **Websockets Support**. Do not expose port `3306`.

## Backup and restore

Setup C stores MariaDB data in `shorekeeper_db_data` and application backups in `shorekeeper_backups`. Back up the database with `mariadb-dump`; stop live database writes or use database-native backup tools for consistent external-database backups.

## Troubleshooting

| Problem | Check |
|---|---|
| Cannot connect to MariaDB/MySQL | `DB_HOST`, `DB_PORT`, `bind-address`, firewall, and user host permissions |
| Ping monitor reports targets down | `NET_RAW`, network reachability, and target availability |
| SSH login fails | Alias host, port, username, password, and target account permissions |
| Dashboard login works but chat does not connect | Nginx Proxy Manager Websockets Support |
| AI chat error: `error decoding response body` | Use an OpenAI-compatible Base URL ending in `/v1`. Likely causes: missing `/v1`; a reverse proxy or login/challenge page returning HTML with HTTP 200; wrong scheme or port (`http` vs `https`); an SSE stream; wrong API key (401/403). From the container console run `curl -i <base_url>/chat/completions -H "Authorization: Bearer <key>" -H "Content-Type: application/json" -d '{"model":"<model>","messages":[{"role":"user","content":"hi"}],"stream":false}'`. HTML means wrong URL/proxy page; JSON with `choices` means healthy; `data:` lines mean SSE; 401/403 means key; refused/timeout means network. Set it with `/ai_provider custom <base_url>`, `/ai_model <name>`, and `/ai_key <key>`, then test with the AI Config menu button. The model must exactly match the router listing. Saved database settings take priority over `AI_*` environment variables. |
| Wrong timezone | Set `TIMEZONE` to an IANA timezone |

> **Security:** Shorekeeper executes commands on target servers over SSH and stores alias credentials in the configured database. The current alias save path writes credential values directly to database fields. Do not assume credentials are encrypted at rest.

## License

The Docker image metadata declares `MIT`. Docker users should refer to the OCI label and repository license metadata.
