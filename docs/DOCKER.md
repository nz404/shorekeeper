# Running Shorekeeper with Docker

## Prerequisites

- Docker Engine and Docker Compose v2 (`docker compose`), or Portainer.
- Copy `.env.example` to `.env` and fill in the required values. Do not commit `.env`.
- `TELEGRAM_TOKEN`, `MY_CHAT_ID`, and valid database access must be available.
- Use a strong `WEB_PASSWORD`, ideally at least 12 characters.

## Choose a database setup

### A. External database server

Set `DB_HOST`, `DB_PORT`, `DB_USER`, `DB_PASSWORD`, and `DB_NAME` for the external MySQL/MariaDB server, then run:

```sh
docker compose -f compose.yaml up -d --build
```

The Compose file does not publish the database port.

### B. Database on the Docker host

Set `DB_HOST=host.docker.internal` and the remaining database variables in `.env`. The host alias is provided on Linux and Docker Desktop through `extra_hosts`.

```sh
docker compose -f compose.yaml up -d --build
```

MySQL/MariaDB must accept connections from the Docker network. Restrict database firewall access to the Shorekeeper application host or container network.

### C. Bundled MariaDB container

Run the standalone bundled database file:

```sh
docker compose -f compose.bundled-db.yaml up -d
```

MariaDB port 3306 is not published. Compose waits for the database health check before starting Shorekeeper. Database files are stored in the named volume `shorekeeper_db_data`.

For Docker Compose, use `compose.bundled-db.yaml`.

## Prepare an external database

On the database server, create a dedicated database and user:

```sql
CREATE DATABASE shorekeeper_db CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
CREATE USER 'shorekeeper'@'IP_APP' IDENTIFIED BY 'STRONG_PASSWORD';
GRANT ALL PRIVILEGES ON shorekeeper_db.* TO 'shorekeeper'@'IP_APP';
FLUSH PRIVILEGES;
```

Replace `IP_APP` with the application server's source address. Configure MariaDB/MySQL `bind-address` to listen on the appropriate private address. Do not expose port `3306` to the public internet. Restrict the database firewall to TCP port 3306 from the Shorekeeper server only.

Test from the application server:

```sh
mysql --connect-timeout=5 -h DB_HOST -P DB_PORT -u DB_USER -p DB_NAME
```

## Nginx Proxy Manager

In Nginx Proxy Manager, open **Hosts > Proxy Hosts > Add Proxy Host**:

1. Set **Domain Names** to the hostname.
2. Set **Scheme** to `http`.
3. Set the forwarding host/IP and port.
4. Enable **Websockets Support** for `/ws`.
5. Under **SSL**, request or select a certificate and enable **Force SSL**.

The default Compose mapping forwards host port `WEB_PORT` (default `3000`) to the Shorekeeper container. You can instead place Shorekeeper and Nginx Proxy Manager on the same Docker network: remove `ports:` from `compose.yaml`, uncomment the `networks` block, and set `NPM_NETWORK` if the external network is not `npm_default`.

## GHCR and Portainer

The published image is `ghcr.io/nz404/shorekeeper`.

For Docker Compose with an external database:

```sh
docker compose -f compose.yaml up -d
```

For a Portainer stack:

1. Open **Stacks > Add stack > Web editor**.
2. Use `compose.yaml` for an external database or `compose.bundled-db.yaml` for bundled MariaDB.
3. Fill in the environment variables.
4. Deploy the stack. For updates, choose **Re-pull image and redeploy**.

Required variables for the external database stack: `TELEGRAM_TOKEN`, `MY_CHAT_ID`, `DB_HOST`, `DB_USER`, `DB_PASSWORD`. Required variables for the bundled database stack: `TELEGRAM_TOKEN`, `MY_CHAT_ID`, `DB_PASSWORD`.

If the GHCR package is private, add a `ghcr.io` registry in Portainer using a Personal Access Token with `read:packages`, then select that registry when deploying.

## Build from source

Use the optional build override to build the Docker image from the repository instead of pulling GHCR:

```sh
docker compose -f compose.yaml -f compose.build.yaml up -d --build
```

For the bundled database:

```sh
docker compose -f compose.bundled-db.yaml -f compose.build.yaml up -d --build
```

## Migration notes

Portainer stacks already deployed in **Repository** mode must be updated after this repository's file reorganization:

| Old file | New file |
|---|---|
| `docker-compose.yml` | `compose.yaml` |
| `docker-compose.localdb.yml` | `compose.bundled-db.yaml` |
| `docker-compose.portainer.yml` | `compose.yaml` |
| `docker-compose.portainer.localdb.yml` | `compose.bundled-db.yaml` |
| `deploy/portainer/stack.external-db.yaml` | `compose.yaml` |
| `deploy/portainer/stack.bundled-db.yaml` | `compose.bundled-db.yaml` |

- Re-point the stack's compose path to the new file.
- Alternatively, open the Portainer **Web editor** and paste the complete contents of `compose.yaml` or `compose.bundled-db.yaml`.

No data is lost during this migration. Named volumes and environment variable names are unchanged: `shorekeeper_backups`, `shorekeeper_db_data`, and the existing database credentials/variables continue to apply.

## Environment variables

| Variable | Required? | Default | Description |
|---|---|---|---|
| `TELEGRAM_TOKEN` | Yes | — | Telegram bot token. |
| `MY_CHAT_ID` | Yes | — | Primary/admin Telegram chat ID. |
| `TELEGRAM_ADMIN_USER_IDS` | No | Empty | Additional comma-separated admin IDs. |
| `TELEGRAM_ALLOWED_USER_IDS` | No | Empty | Legacy/allowed user IDs. |
| `TELEGRAM_ALERT_CHAT_IDS` | No | Empty | Comma-separated alert destinations. |
| `DB_HOST` | Yes for A/B | — | MySQL/MariaDB host; use `db` for setup C. |
| `DB_PORT` | No | `3306` | Database port. |
| `DB_USER` | Yes for A/B | `shorekeeper` | Database username. |
| `DB_PASSWORD` | Yes | — | Database password. |
| `DB_NAME` | No | `shorekeeper_db` | Database name. |
| `WEB_PORT` | No | `3000` | Dashboard host/container port. |
| `WEB_ADMIN_USER` | No | `admin` | Dashboard administrator name. |
| `WEB_PASSWORD` | Recommended | — | Dashboard password; use at least 12 characters. |
| `WEB_TRUST_PROXY` | No | `false` | Trust proxy headers only when behind a trusted proxy. |
| `AI_PROVIDER` | No | `groq` | OpenAI-compatible AI provider. |
| `AI_API_KEY` | No | Empty | AI provider API key. |
| `AI_MODEL` | No | `llama-3.3-70b-versatile` | AI model name. |
| `AI_BASE_URL` | No | Empty | Custom AI API base URL. |
| `ENABLE_SNMP_MONITOR` | No | `true` | Enable SNMP monitoring. |
| `MONITOR_CPU_THRESHOLD` | No | `80` | CPU alert threshold (%). |
| `MONITOR_RAM_THRESHOLD` | No | `85` | RAM alert threshold (%). |
| `MONITOR_DISK_THRESHOLD` | No | `90` | Disk alert threshold (%). |
| `MONITOR_INTERVAL_MS` | No | `300000` | Monitoring interval in milliseconds. |
| `SSH_CMD_TIMEOUT_MS` | No | `30000` | SSH command timeout. |
| `SSH_LONG_TIMEOUT_MS` | No | `600000` | Long SSH command timeout. |
| `SSH_SESSION_TIMEOUT_MS` | No | `300000` | Interactive SSH session timeout. |
| `SK_MASTER_KEY` | No | Empty | Reserved encryption master key; keep secure. |
| `PROXMOX_TLS_INSECURE` | No | `true` | Allow unverified Proxmox certificates. |
| `PROXMOX_CA_FILE` | No | Empty | Proxmox CA file path. |
| `SYSTEM_CA_BUNDLE` | No | Empty | Custom system CA bundle path. |
| `ELEVENLABS_API_KEY` | No | Empty | ElevenLabs API key. |
| `ELEVENLABS_VOICE_ID` | No | `EXAVITQu4vr4xnSDxMaL` | ElevenLabs voice ID. |
| `TIMEZONE` | No | `Asia/Jakarta` | IANA application timezone. |
| `ADMIN_NAME` | No | `Irvan` | Administrator display name. |
| `IMAGE_TAG` | No | `latest` | GHCR image tag for Portainer stacks. |
| `NPM_NETWORK` | No | `npm_default` | External NPM Docker network name. |

## Backup and restore

`shorekeeper_db_data` is used only for the bundled database. `shorekeeper_backups` stores application backups.

For an external database, use `mariadb-dump` or `mysqldump` on the database server. For bundled MariaDB:

```sh
docker compose -f compose.bundled-db.yaml exec -T db \
  sh -c 'mariadb-dump --user="$MARIADB_USER" --password="$MARIADB_PASSWORD" "$MARIADB_DATABASE"' \
  > shorekeeper.sql
```

Restore:

```sh
docker compose -f compose.bundled-db.yaml exec -T db \
  sh -c 'mariadb --user="$MARIADB_USER" --password="$MARIADB_PASSWORD" "$MARIADB_DATABASE"' \
  < shorekeeper.sql
```

Back up the application volume:

```sh
docker run --rm -v shorekeeper_backups:/data alpine \
  tar -czf - -C /data . > shorekeeper-backups.tar.gz
```

Restore the application volume:

```sh
docker run --rm -i -v shorekeeper_backups:/data alpine \
  sh -c 'tar -xzf - -C /data' < shorekeeper-backups.tar.gz
```

## Troubleshooting

- **Cannot connect to MySQL:** check `DB_HOST`, `DB_PORT`, `bind-address`, firewall rules, and database user host permissions.
- **Ping targets remain down:** confirm the container has `NET_RAW` and network reachability.
- **SNMP does not work:** verify connectivity, SNMP credentials, and the included `snmpget` dependency.
- **Dashboard is empty:** ensure `web-public/` is present and rebuild the local image.
- **Dashboard login works but chat does not connect:** enable **Websockets Support** in Nginx Proxy Manager.
- **AI chat error: `error decoding response body`:** use an OpenAI-compatible Base URL ending in `/v1`. Likely causes include a missing `/v1`, a reverse proxy or login/challenge page returning HTML with HTTP 200, the wrong scheme or port (`http` vs `https`), an SSE stream, or a wrong API key (401/403). To diagnose from the container, open its console and run:

  ```sh
  curl -i <base_url>/chat/completions -H "Authorization: Bearer <key>" -H "Content-Type: application/json" -d '{"model":"<model>","messages":[{"role":"user","content":"hi"}],"stream":false}'
  ```

  HTML means the URL is wrong or a proxy page is being returned; JSON containing `choices` means the endpoint is healthy; `data:` lines indicate SSE; 401/403 indicates a key problem; connection refused or timeout indicates a network problem. Configure the provider through Telegram with `/ai_provider custom <base_url>`, `/ai_model <name>`, and `/ai_key <key>`, then test with the AI Config menu button. The model name must exactly match a name listed by the router. Database settings saved through the bot take priority over `AI_*` environment variables, so changing an environment variable alone will not override a saved setting.
- **Wrong timezone:** set `TIMEZONE` to an IANA timezone such as `Asia/Jakarta`.

## Security

Do not expose the dashboard or database directly to the public internet without HTTPS and strict firewall rules. The dashboard can execute commands on configured servers over SSH, and SSH credentials are stored in the database. Set a strong `WEB_PASSWORD` and protect database backups.
