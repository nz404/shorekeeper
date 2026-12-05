# Shorekeeper

Shorekeeper is a Telegram bot and web dashboard for monitoring and managing servers and infrastructure. It brings SSH, Docker, Proxmox, SNMP, ping monitoring, reminders, notes, scheduled reports, and an AI assistant together in one Docker-deployed service.

[![Docker build](https://github.com/nz404/shorekeeper/actions/workflows/docker-publish.yml/badge.svg?branch=main)](https://github.com/nz404/shorekeeper/actions/workflows/docker-publish.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/nz404/shorekeeper)

Repository: [nz404/shorekeeper](https://github.com/nz404/shorekeeper). Docker image: `ghcr.io/nz404/shorekeeper`; the workflow configures `latest`, branch tags such as `main`, `sha-<short>`, and semver tags.

## Table of contents

- [Features](#features)
- [Project status](#project-status)
- [Architecture](#architecture)
- [Prerequisites](#prerequisites)
- [Choose a database setup](#choose-a-database-setup)
- [Deploy with Portainer](#deploy-with-portainer)
- [Deploy with Docker Compose](#deploy-with-docker-compose-without-a-repository-checkout)
- [Environment variables](#environment-variables)
- [Nginx Proxy Manager](#nginx-proxy-manager)
- [First use](#first-use)
- [Telegram commands and menu](#telegram-commands-and-menu)
- [Web dashboard and API](#web-dashboard-and-api)
- [Update the image](#update-the-image)
- [Backup and restore](#backup-and-restore)
- [Troubleshooting](#troubleshooting)
- [Security](#security)
- [License and contributions](#license-and-contributions)

## Features

- Monitor Linux servers over SSH and run permitted remote commands.
- Manage Docker containers on configured servers, including container actions and logs.
- View Proxmox cluster resources and manage clusters from the dashboard.
- Monitor SNMP devices, including MikroTik, and ping or HTTP targets.
- Use a Telegram bot and web dashboard with a WebSocket chat.
- Create reminders and notes, schedule monitoring reports, and configure SSH maintenance.
- Configure an AI provider for chat and troubleshooting summaries.

## Project status

Shorekeeper is a migration from Node.js to Rust. Some areas have not yet been verified with real-world data, so evaluate the features you need in a non-production environment before relying on them.

The GitHub Actions badge above reports the Docker publishing workflow status; it is not a claim that every feature has been tested. The workflow currently defines `latest`, branch tags (including `main`), and `sha-<short>` tags. Its semver pattern is `{{version}}`, which produces a version tag without the leading `v` for a source tag such as `vX.Y.Z`.

## Architecture

```text
Telegram user ----\
                   +--> Shorekeeper --> MySQL / MariaDB
Browser ----------/        |
                            +--> Target servers and devices
                                 SSH / Docker / Proxmox API / SNMP / ping
```

The web dashboard listens on port `3000` by default (`WEB_PORT`) and has a `GET /api/health` endpoint.

## Prerequisites

- Docker Engine 24 or newer, or Portainer. For the Compose method, use Docker Compose v2 (`docker compose`).
- Network access to GitHub Container Registry (`ghcr.io`).
- Either a reachable MySQL/MariaDB server or the bundled MariaDB setup described below.
- A Telegram bot token from [@BotFather](https://t.me/BotFather).
- The Telegram numeric user ID for the administrator. You can obtain it using a bot such as [@userinfobot](https://t.me/userinfobot).
- For server monitoring, network access from Shorekeeper to the target servers and devices.

## Choose a database setup

| Setup | Database location | Compose file | `DB_HOST` |
|---|---|---|---|
| A. Remote database | A separate database server | `docker-compose.portainer.yml` | Database server IP or hostname |
| B. Database on the Docker host | MySQL/MariaDB on the same host as Docker | `docker-compose.portainer.yml` | `host.docker.internal` |
| C. Bundled database | MariaDB in a separate container in the stack | `docker-compose.portainer.localdb.yml` | Set automatically to `db` |

Setups A and B require a MySQL/MariaDB database and a dedicated database user. On the database server, substitute the application server's source IP for `IP_APP` and choose a unique password:

```sql
CREATE DATABASE shorekeeper_db
  CHARACTER SET utf8mb4
  COLLATE utf8mb4_unicode_ci;
CREATE USER 'shorekeeper'@'IP_APP'
  IDENTIFIED BY 'GANTI_DENGAN_PASSWORD_KUAT';
GRANT ALL PRIVILEGES ON shorekeeper_db.* TO 'shorekeeper'@'IP_APP';
FLUSH PRIVILEGES;
```

Configure MySQL/MariaDB `bind-address` to listen on the appropriate private network address. Do not expose the database port to the public internet. Restrict the database firewall to allow TCP port `3306` only from the Shorekeeper application server's IP, and make sure the database user is allowed to connect from that IP.

For setup B, the database on the Docker host must accept connections from the Docker application. Use `DB_HOST=host.docker.internal`; the Portainer Compose file includes the host-gateway mapping for this name.

Setup C uses the MariaDB `11` image, stores database files in the Docker volume `shorekeeper_db_data`, and does not publish the database port. Set a strong `DB_PASSWORD`; the database root password is generated by the container.

## Deploy with Portainer

1. If the GHCR package is private, add a registry in Portainer for `ghcr.io`. Authenticate with your GitHub username and a Personal Access Token that has the `read:packages` scope. The package's current visibility has not been verified.
2. Open **Stacks → Add stack → Web editor**.
3. Paste the complete contents of the appropriate file:
   - Setups A and B: `docker-compose.portainer.yml`
   - Setup C: `docker-compose.portainer.localdb.yml`
4. Add the environment variables for the selected setup. In **Environment variables**, switch to **Advanced mode** if you want to paste the variables together. The minimum required variables are:
   - Setups A and B: `TELEGRAM_TOKEN`, `MY_CHAT_ID`, `DB_HOST`, `DB_USER`, `DB_PASSWORD`, and `WEB_PASSWORD`.
   - Setup C: `TELEGRAM_TOKEN`, `MY_CHAT_ID`, `DB_PASSWORD`, and `WEB_PASSWORD`.
5. For setup B, set `DB_HOST` to `host.docker.internal`. For setup A, use the database server IP or hostname.
6. Deploy the stack. Wait for the Shorekeeper container health status to become **healthy**, then open its **Logs** if it does not start successfully.
7. For upgrades, use the stack's **Update the stack** action and select **Re-pull image and redeploy** so Portainer fetches the selected image tag.

## Deploy with Docker Compose (without a repository checkout)

These steps download only the published-image Compose file. Create a deployment folder, download the correct Portainer Compose file, and rename it to `compose.yml`.

For setups A and B:

```sh
mkdir shorekeeper
cd shorekeeper
curl -fLO https://raw.githubusercontent.com/nz404/shorekeeper/main/docker-compose.portainer.yml
```

Rename the downloaded file:

```sh
mv docker-compose.portainer.yml compose.yml
```

For setup C, download the complete stack file instead:

```sh
mkdir shorekeeper
cd shorekeeper
curl -fLO https://raw.githubusercontent.com/nz404/shorekeeper/main/docker-compose.portainer.localdb.yml
mv docker-compose.portainer.localdb.yml compose.yml
```

Create a `.env` file in the same folder using the example below. Replace every `GANTI_...` placeholder. For setup A, use the remote database host; for setup B, use `host.docker.internal`; for setup C, the Compose file sets the database host and port itself.

```dotenv
TELEGRAM_TOKEN=GANTI_DENGAN_TOKEN_BOT
MY_CHAT_ID=GANTI_DENGAN_ID_TELEGRAM_ADMIN
TELEGRAM_ADMIN_USER_IDS=GANTI_DENGAN_ID_ADMIN_TAMBAHAN
TELEGRAM_ALLOWED_USER_IDS=GANTI_DENGAN_ID_USER_YANG_DIIZINKAN
DB_HOST=GANTI_DENGAN_HOST_DATABASE
DB_PORT=3306
DB_USER=shorekeeper
DB_PASSWORD=GANTI_DENGAN_PASSWORD_DATABASE
DB_NAME=shorekeeper_db
WEB_PORT=3000
WEB_ADMIN_USER=admin
WEB_PASSWORD=GANTI_DENGAN_PASSWORD_KUAT_MINIMAL_12_KARAKTER
TIMEZONE=Asia/Jakarta
IMAGE_TAG=latest
```

For setup C, the `DB_USER` and `DB_NAME` values configure the bundled MariaDB. The application connects to that database using the service name `db`.

Start or update the stack:

```sh
docker compose up -d
```

The root `docker-compose.yml` is for development and builds an image from the repository's source. It is not the Compose file used in this deployment guide.

## Environment variables

The table covers `.env.example` and the variables exposed or interpolated by the Portainer Compose files. “Required” means required for the secure setup documented here; some values that the application can technically omit should still be configured.

| Variable | Required? | Default / example | Description |
|---|---|---|---|
| `TELEGRAM_TOKEN` | Yes | None | Telegram bot token. The application requires a non-empty value. |
| `MY_CHAT_ID` | Yes | None | Primary administrator's Telegram numeric ID. |
| `TELEGRAM_ADMIN_USER_IDS` | Recommended | Empty | Comma-separated additional administrator user IDs. |
| `TELEGRAM_ALLOWED_USER_IDS` | Optional | Empty | Comma-separated authorized user IDs imported for bot access. |
| `TELEGRAM_ALERT_CHAT_IDS` | Optional | Empty | Comma-separated Telegram chat IDs for alerts. |
| `DB_HOST` | Yes for A/B | `.env.example`: `127.0.0.1`; set for your setup | Database hostname or IP. Use `host.docker.internal` for setup B or a database server address for setup A. |
| `DB_PORT` | Optional | `3306` | MySQL/MariaDB port. Setup C sets it to `3306`. |
| `DB_USER` | Yes for A/B; recommended for C | `.env.example`: `shorekeeper`; setup C default: `shorekeeper` | Database username. |
| `DB_PASSWORD` | Yes | None | Database password. Setup C requires this for MariaDB initialization. |
| `DB_NAME` | Optional | `shorekeeper_db` | Database name. |
| `MARIADB_DATABASE` | Set automatically in setup C | Value of `DB_NAME` or `shorekeeper_db` | MariaDB container database name; configured by the Compose file, not normally set separately. |
| `MARIADB_USER` | Set automatically in setup C | Value of `DB_USER` or `shorekeeper` | MariaDB container user; configured by the Compose file. |
| `MARIADB_PASSWORD` | Set automatically in setup C | Value of `DB_PASSWORD` | MariaDB container password; configured by the Compose file. |
| `MARIADB_RANDOM_ROOT_PASSWORD` | Set automatically in setup C | `1` | Instructs the MariaDB image to generate a root password. |
| `WEB_PORT` | Optional | `3000` | Dashboard listener and published host port. |
| `WEB_ADMIN_USER` | Optional | `admin` | Dashboard login username. |
| `WEB_PASSWORD` | Yes for a secure deployment | Empty in Compose if omitted | Dashboard password. Use at least 12 characters; an empty or unset password leaves dashboard authentication disabled. |
| `WEB_TRUST_PROXY` | Optional | `false` | Proxy-header trust flag. The current login handler derives a client-IP value from forwarded headers but discards it; no functional benefit from enabling this setting is verified. Leave it `false`. |
| `AI_PROVIDER` | Optional | `groq` | AI provider selection. |
| `AI_API_KEY` | Optional | Empty | AI provider API key. |
| `AI_MODEL` | Optional | `llama-3.3-70b-versatile` | AI model name. |
| `AI_BASE_URL` | Optional | Empty | Custom AI API base URL, if applicable. |
| `ENABLE_SNMP_MONITOR` | Optional | `true` | Enable scheduled SNMP monitoring. |
| `MONITOR_CPU_THRESHOLD` | Optional | `80` | CPU alert threshold. |
| `MONITOR_RAM_THRESHOLD` | Optional | `85` | RAM alert threshold. |
| `MONITOR_DISK_THRESHOLD` | Optional | `90` | Disk alert threshold. |
| `MONITOR_INTERVAL_MS` | Optional | `300000` | Monitoring interval in milliseconds. |
| `SSH_CMD_TIMEOUT_MS` | Optional | `30000` | Standard SSH command timeout in milliseconds. |
| `SSH_LONG_TIMEOUT_MS` | Optional | `600000` | Long SSH operation timeout in milliseconds. |
| `SSH_SESSION_TIMEOUT_MS` | Optional | `300000` | SSH session timeout in milliseconds. |
| `SK_MASTER_KEY` | No | Empty in Portainer template | **Not used by the current application flow.** The configuration reads this value and crypto helper functions exist, but no current runtime call to those helpers was found. |
| `PROXMOX_TLS_INSECURE` | Optional | `true` | Proxmox TLS verification setting. Prefer `false` when a trusted CA is configured. |
| `PROXMOX_CA_FILE` | Optional | Empty | CA file path inside the container, if used. |
| `SYSTEM_CA_BUNDLE` | Optional | Empty | System CA bundle path, if used. |
| `ELEVENLABS_API_KEY` | Optional | Empty | API key for optional text-to-speech configuration. |
| `ELEVENLABS_VOICE_ID` | Optional | `EXAVITQu4vr4xnSDxMaL` | ElevenLabs voice ID. |
| `TIMEZONE` | Optional | `Asia/Jakarta` | Application time zone. The Compose files also set container `TZ` from this value. |
| `ADMIN_NAME` | Optional | `Irvan` | Administrator display name used by the application. |
| `IMAGE_TAG` | Optional | `latest` | Image tag used by the Portainer Compose files; set this to pin a release. |
| `NPM_NETWORK` | Optional | `npm_default` | External Docker network name when using a shared network with Nginx Proxy Manager. |
| `TZ` | Set automatically | Value of `TIMEZONE` | Container time-zone environment value set by the Compose files; normally do not set it separately. |

## Nginx Proxy Manager

1. Create a **Proxy Host** for your domain.
2. Set **Scheme** to `http`, **Forward Hostname / IP** to the Docker host IP, and **Forward Port** to `3000` (or your configured `WEB_PORT`).
3. **Enable Websockets Support.** Dashboard chat connects through the `/ws` WebSocket endpoint.
4. In the **SSL** tab, request a certificate and enable **Force SSL**.
5. Do not expose the dashboard port directly to the internet; restrict direct access to the Docker host port if all external traffic should pass through the proxy.

You can instead connect Shorekeeper and Nginx Proxy Manager to the same Docker network. In the Compose file, remove the Shorekeeper `ports:` mapping and uncomment the provided `networks` block. Set `NPM_NETWORK` to the external network name if it is not `npm_default`. Then configure the Proxy Host to forward to `shorekeeper` on port `3000`.

`WEB_TRUST_PROXY` currently has no verified user-visible effect: the login handler computes a forwarded client IP but does not use it. Keep the default `false`; enabling it is not required for WebSockets or HTTPS proxying.

## First use

1. Open the dashboard at the Docker host's IP address on port `3000`, or through your configured HTTPS domain, and log in using `WEB_ADMIN_USER` and `WEB_PASSWORD`.
2. Open Telegram and send `/start` to your bot.
3. Add a server with `/ssh_add <alias> <host> <port> <user> <password>`. The bot attempts to delete the message containing the password; deletion is best-effort.
4. Test the connection with `/ssh <alias> uptime`.
5. Open **Monitor Server** in the bot menu to request a server report.

## Telegram commands and menu

The bot requires an authorized Telegram user. Commands marked **Admin** require an administrator ID configured for the bot.

| Command | Access | Description |
|---|---|---|
| `/start` | Authorized user | Show the bot menu and help. |
| `/monitor` | Authorized user | Generate a report for configured servers. |
| `/ssh <alias> <command>` | Authorized user | Run a command on a configured SSH alias. |
| `/ssh_add <alias> <host> <port> <user> <password>` | Admin | Test and add an SSH server alias. The bot attempts to delete the submitted message. |
| `/ping_add <type> <name> <target>` | Admin | Add a ping target; use `http` or `ip` for `<type>`. |
| `/note` | Authorized user | Save a note; separate the title and content with a vertical bar. |
| `/note_find <keyword>` | Authorized user | Search your notes. |
| `/jadwal <session> <HH:MM>` | Admin | Set a report schedule; `<session>` is `pagi` or `malam`. |
| `/maint_set <days> <alias...>` | Admin | Set the SSH maintenance interval and aliases. |
| `/ai_provider <provider> [base_url]` | Admin | Configure the AI provider. |
| `/ai_model <model>` | Admin | Set the AI model. |
| `/ai_key <api-key>` | Admin | Save an AI key; the bot attempts to delete the submitted message. |
| `ingatkan ...` or `remind ...` | Authorized user | Create a reminder using a natural-language request. |

The `/start` menu includes **Monitor Server**, **Ping Target**, **Docker**, **Proxmox**, **SNMP / MikroTik**, **Alias SSH**, **Reminder**, **Notes**, **Jadwal Laporan**, **AI Config**, **Troubleshoot**, and **Maintenance**.

## Web dashboard and API

The dashboard frontend provides infrastructure monitoring, SSH server management, uptime history, Proxmox cluster and VM/container views, Ping & Web Monitor, Docker & Uptime, SNMP/MikroTik device management, SSH maintenance and run history, reminders, notes, scheduled reports, and chat.

The API is served under `/api`; the health endpoint is `GET /api/health`. Other route groups in the current web router include:

- `/api/dashboard`, `/api/aliases`, `/api/uptime`, and `/api/ssh/aliases`
- `/api/monitoring/infrastructure`, `/api/monitoring/servers`, `/api/monitoring/ping`, and `/api/monitoring/snmp`
- `/api/docker/servers`, `/api/docker/containers`, `/api/docker/action`, and `/api/docker/logs`
- `/api/proxmox/clusters` and `/api/proxmox/resources`
- `/api/reminders`, `/api/notes`, `/api/report-schedule`, and `/api/ssh-maintenance`
- WebSocket chat at `/ws`

The health endpoint returns the service status and version. Protected dashboard API routes require a valid session when `WEB_PASSWORD` is set and non-empty.

## Update the image

### Portainer

Open the stack, select **Update the stack**, enable **Re-pull image and redeploy**, and apply the update. If you have set a pinned `IMAGE_TAG`, keep that value to stay on the selected release.

### Docker Compose

Run these commands in the directory containing `compose.yml` and `.env`:

```sh
docker compose pull
docker compose up -d
```

The workflow's image tags include `latest`, branch tags such as `main`, and `sha-<short>`. The workflow uses a semver pattern of `{{version}}`; a source tag such as `v1.2.3` therefore corresponds to the version tag `1.2.3`, without the `v` prefix. Pin a release by setting `IMAGE_TAG` to a tag that actually exists in GHCR.

## Backup and restore

The application backup volume is named `shorekeeper_backups`. Setup C also uses `shorekeeper_db_data` for MariaDB files. Keep backups off the Docker host and protect them like other sensitive data.

For setup A or B, run the dump and restore commands from a host that can reach the database and has the MySQL/MariaDB client tools available. `--password` prompts for the password rather than putting it in the command:

```sh
mariadb-dump --host=DB_HOST --port=3306 --user=DB_USER --password DB_NAME > shorekeeper.sql
mariadb --host=DB_HOST --port=3306 --user=DB_USER --password DB_NAME < shorekeeper.sql
```

For setup C, dump the database from the `db` service. Replace `compose.yml` with the Compose file in use if necessary:

```sh
docker compose exec -T db sh -c 'mariadb-dump --user="$MARIADB_USER" --password="$MARIADB_PASSWORD" "$MARIADB_DATABASE"' > shorekeeper.sql
```

Stop the stack before restoring the setup C database dump:

```sh
docker compose stop shorekeeper
docker compose exec -T db sh -c 'mariadb --user="$MARIADB_USER" --password="$MARIADB_PASSWORD" "$MARIADB_DATABASE"' < shorekeeper.sql
docker compose start shorekeeper
```

Back up and restore the application backup volume as a tar archive:

```sh
docker run --rm -v shorekeeper_backups:/data alpine tar -czf - -C /data . > shorekeeper-backups.tar.gz
docker run --rm -i -v shorekeeper_backups:/data alpine sh -c 'tar -xzf - -C /data' < shorekeeper-backups.tar.gz
```

For setup C, a database dump is preferable to copying the live `shorekeeper_db_data` volume. If you choose a file-level backup of that volume, stop the database service first and include its restore in your recovery procedure.

## Troubleshooting

| Symptom | Possible cause | What to check |
|---|---|---|
| Container is not healthy | Missing required configuration, failed database connection, or startup error | Check container **Logs**, confirm `TELEGRAM_TOKEN` and `MY_CHAT_ID`, and verify database settings. The Docker health check calls `GET /api/health` on `WEB_PORT`. |
| `Can't connect to MySQL server` | Wrong database host/port, bind address, firewall, or user grant | Check `DB_HOST`, `DB_PORT`, MySQL/MariaDB `bind-address`, the firewall rule for application-server IP only, and the database user's host grant. |
| `127.0.0.1` used as `DB_HOST` but database is outside the container | Inside the application container, loopback points back to that container | Use the remote database address for setup A or `host.docker.internal` for setup B. Setup C uses `db` automatically. |
| Bot does not respond | Invalid token, wrong administrator ID, or Telegram access not configured | Check `TELEGRAM_TOKEN`, `MY_CHAT_ID`, `TELEGRAM_ADMIN_USER_IDS`, and authorized user setup in the container environment and logs. |
| Dashboard login works but chat will not connect | WebSocket proxying is disabled | Enable **Websockets Support** on the Nginx Proxy Manager Proxy Host; the dashboard uses `/ws`. |
| Ping Monitor reports every target down | Raw network capability is unavailable or target is unreachable | Confirm the Shorekeeper service has `NET_RAW` (included in the supplied Portainer Compose files) and check target reachability. |
| SNMP monitoring does not work | Monitoring disabled or device/network settings are incorrect | Check `ENABLE_SNMP_MONITOR`, device SNMP configuration, credentials, and network reachability. |
| SSH login fails | Alias host, port, username, password, or target access is incorrect | Retest the target's SSH access and the values used in `/ssh_add`; use an account with only the permissions Shorekeeper needs. |
| Reminder time is wrong | Application time zone does not match your location | Set `TIMEZONE` to the appropriate IANA time zone, for example `Asia/Jakarta`, then recreate or verify the reminder. |
| Image cannot be pulled | GHCR package is private or Docker/Portainer is not authenticated | Check package visibility. If private, log in to `ghcr.io` or add it in Portainer using a GitHub token with `read:packages`. |

## Security

> **Important:** Shorekeeper can run commands on target servers over SSH. SSH alias credentials are saved in the configured database. The current SSH alias save path writes credential values directly to database fields; do not assume those values are encrypted at rest.

- Set a unique, strong `WEB_PASSWORD` of at least 12 characters. Do not leave it empty: the application allows dashboard access without login when the password is missing or empty.
- Do not expose port `3000` directly to the public internet without HTTPS. Prefer Nginx Proxy Manager with SSL and restrict direct access to the published port.
- Keep MySQL/MariaDB private. Never expose database port `3306` to the internet; allow connections only from the application server.
- Configure `TELEGRAM_ADMIN_USER_IDS` and `TELEGRAM_ALLOWED_USER_IDS` deliberately. Limit administration to trusted Telegram user IDs and authorize only users who need bot access.
- Use a dedicated SSH account with limited permissions on each target server. Avoid using a server-wide privileged account.
- Treat the database, `.env`, backup volume, and exported database dumps as sensitive. Do not share them or store real tokens/passwords in example configuration.
- The default `PROXMOX_TLS_INSECURE=true` allows insecure TLS verification behavior. Set it to `false` when the Proxmox endpoint has a trusted certificate and CA configuration.

## License and contributions

The Docker image metadata declares the project license as MIT; a root `LICENSE` file was not present in the repository checkout reviewed for this README, so the license text could not be verified here. Contributions and issue reports can be submitted through the [Shorekeeper GitHub repository](https://github.com/nz404/shorekeeper).
