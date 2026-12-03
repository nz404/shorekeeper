# Menjalankan Shorekeeper dengan Docker

## 1. Prasyarat

- Docker Engine dan Docker Compose v2 (`docker compose`), atau Portainer.
- Salin `.env.example` menjadi `.env`, lalu isi konfigurasi. Jangan commit `.env`.
- `TELEGRAM_TOKEN`, `MY_CHAT_ID`, dan akses database yang valid harus tersedia.
- Gunakan `WEB_PASSWORD` kuat, minimal 12 karakter.

## 2. Pilih skenario database

### A. Database di server lain

Atur `DB_HOST` ke IP/hostname server DB dan `DB_PORT`, `DB_USER`, `DB_PASSWORD`, `DB_NAME` sesuai database itu. Jalankan aplikasi saja:

```sh
docker compose up -d --build
```

Port database tidak dipublish oleh Compose aplikasi.

### B. Database di host yang sama dengan Docker

Atur `DB_HOST=host.docker.internal` dan variabel DB lainnya di `.env`. Alias host sudah disediakan melalui `extra_hosts` pada Linux dan Docker Desktop.

```sh
docker compose up -d --build
```

MySQL/MariaDB pada host harus menerima koneksi dari jaringan Docker dan firewall host harus membatasi akses DB hanya dari jaringan/container aplikasi.

### C. Database MariaDB di container

Compose lokal menggabungkan file aplikasi dengan override MariaDB:

```sh
docker compose -f docker-compose.yml -f docker-compose.localdb.yml up -d --build
```

Port MariaDB tidak dipublish. Compose menunggu healthcheck database sebelum menjalankan Shorekeeper. DB disimpan pada volume bernama `shorekeeper_db_data`.

Untuk Portainer gunakan `docker-compose.portainer.localdb.yml`, yang berisi stack lengkap aplikasi dan MariaDB.

## 3. Menyiapkan database di server lain

Di server DB, buat database dan user khusus. Ganti `IP_APP` dengan alamat sumber koneksi aplikasi dan ganti nilai contoh password secara langsung pada server DB:

```sql
CREATE DATABASE shorekeeper_db CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
CREATE USER 'shorekeeper'@'IP_APP' IDENTIFIED BY 'PASSWORD_KUAT';
GRANT ALL PRIVILEGES ON shorekeeper_db.* TO 'shorekeeper'@'IP_APP';
FLUSH PRIVILEGES;
```

Atur konfigurasi MySQL/MariaDB agar `bind-address` mendengarkan pada alamat jaringan privat DB (atau `0.0.0.0` hanya jika firewall membatasi akses). Jangan biarkan server hanya bind ke `127.0.0.1` bila aplikasi berada di host lain. Restart layanan database setelah mengubah konfigurasi.

Buka TCP 3306 di firewall **hanya dari IP server aplikasi**. Jangan membuka port 3306 ke internet; gunakan jaringan privat atau VPN/Tailscale bila memungkinkan. Dari server aplikasi, tes koneksi:

```sh
mysql --connect-timeout=5 -h DB_HOST -P DB_PORT -u DB_USER -p DB_NAME
```

Periksa juga bahwa user database diizinkan dari alamat asal aplikasi, bukan hanya dari `localhost`.

## 4. Nginx Proxy Manager (NPM)

Di NPM buat **Hosts → Proxy Hosts → Add Proxy Host**:

1. **Domain Names**: masukkan nama host milik Anda.
2. **Scheme**: `http`.
3. **Forward Hostname / IP** dan **Forward Port** mengikuti salah satu cara berikut.
4. Aktifkan **Websockets Support**. Dashboard chat memakai WebSocket pada path `/ws`; tanpa opsi ini login dapat berfungsi tetapi chat tidak tersambung.
5. Pada tab **SSL**, pilih **Request a new SSL Certificate** dan aktifkan **Force SSL**.

**Cara 1 — akses melalui port host (default):** Compose mempublish port `WEB_PORT` (default 3000). Arahkan NPM ke IP server Docker dan port `3000`. Jika port host diubah, gunakan port yang sama di NPM. Batasi akses langsung ke port itu dengan firewall bila semua trafik harus melewati NPM.

**Cara 2 — jaringan Docker bersama:** pastikan NPM dan Shorekeeper terhubung ke jaringan Docker yang sama. Pada file Compose, hapus baris `ports:` aplikasi dan uncomment blok jaringan NPM. Default nama jaringan eksternal adalah `npm_default`; ubah `NPM_NETWORK` jika jaringan NPM Anda bernama lain. Di Proxy Host, gunakan Forward Hostname `shorekeeper` dan port `3000`.

## 5. Menjalankan image GHCR dan Portainer

Image registry: `ghcr.io/nz404/shorekeeper`. Compose CLI dengan database eksternal memakai `docker-compose.portainer.yml`:

```sh
docker compose -f docker-compose.portainer.yml up -d
```

Untuk stack Portainer:

1. Buka **Stacks → Add stack → Web editor**.
2. Tempel `docker-compose.portainer.yml` untuk database eksternal, atau `docker-compose.portainer.localdb.yml` untuk MariaDB di container.
3. Isi **Environment variables**. Stack eksternal wajib memiliki `TELEGRAM_TOKEN`, `MY_CHAT_ID`, `DB_HOST`, `DB_USER`, dan `DB_PASSWORD`; `DB_PORT` default 3306 dan `DB_NAME` default `shorekeeper_db`. Stack localdb wajib memiliki `TELEGRAM_TOKEN`, `MY_CHAT_ID`, dan `DB_PASSWORD`; `DB_USER`/`DB_NAME` punya default. Set `WEB_PASSWORD` kuat.
4. Deploy stack. Saat pembaruan, pilih **Re-pull image and redeploy**.
5. Untuk jaringan Docker bersama NPM, uncomment blok jaringan di stack dan hapus `ports:`; isi `NPM_NETWORK` hanya jika bukan `npm_default`.

Jika package GHCR **Private**, daftarkan registry `ghcr.io` di Portainer dengan Personal Access Token scope `read:packages`, lalu pilih registry itu saat deploy.

## 6. Visibilitas GHCR dan autentikasi

Package baru biasanya bersifat private. Agar image dapat di-pull tanpa autentikasi, buka pengaturan package di GitHub lalu ubah **Package settings → Change visibility → Public**. Perubahan visibilitas dilakukan oleh pemilik package.

Untuk package private, buat Personal Access Token (classic) scope `read:packages`, lalu login tanpa menaruh token sebagai argumen perintah:

```sh
read -rsp "GitHub token: " GHCR_TOKEN; echo
printf '%s' "$GHCR_TOKEN" | docker login ghcr.io -u USERNAME --password-stdin
unset GHCR_TOKEN
```

## 7. Variabel environment

Nama variabel aplikasi mengikuti `.env.example`. Untuk database eksternal, isi `DB_*` dengan endpoint dan kredensial database yang dipilih. Pada skenario C, `DB_HOST` dan `DB_PORT` diatur ke `db:3306` oleh Compose.

| Variabel | Wajib? | Contoh/default | Keterangan |
|---|---|---|---|
| `TELEGRAM_TOKEN` | Ya | — | Token bot Telegram. |
| `MY_CHAT_ID` | Ya | — | Chat ID utama/admin. |
| `TELEGRAM_ADMIN_USER_IDS` | Tidak | kosong | ID admin tambahan, dipisahkan koma. |
| `TELEGRAM_ALLOWED_USER_IDS` | Tidak | kosong | ID pengguna yang diizinkan. |
| `TELEGRAM_ALERT_CHAT_IDS` | Tidak | kosong | Tujuan notifikasi alert, dipisahkan koma. |
| `DB_HOST` | Ya untuk A/B | IP/hostname, atau `host.docker.internal` | Host MySQL/MariaDB. Skenario C memakai `db`. |
| `DB_PORT` | Tidak | `3306` | Port MySQL/MariaDB. |
| `DB_USER` | Ya untuk A/B | `shorekeeper` | User database aplikasi. |
| `DB_PASSWORD` | Ya | — | Password database. |
| `DB_NAME` | Tidak | `shorekeeper_db` | Nama database aplikasi. |
| `WEB_PORT` | Tidak | `3000` | Port dashboard container dan host saat publish. |
| `WEB_ADMIN_USER` | Tidak | `admin` | Nama pengguna dashboard. |
| `WEB_PASSWORD` | Tidak, sangat disarankan | — | Password dashboard; minimal 12 karakter. |
| `WEB_TRUST_PROXY` | Tidak | `false` | Percayai header proxy hanya jika proxy tepercaya. |
| `AI_PROVIDER` | Tidak | `groq` | Provider AI kompatibel OpenAI. |
| `AI_API_KEY` | Tidak | kosong | API key provider AI. |
| `AI_MODEL` | Tidak | `llama-3.3-70b-versatile` | Nama model AI. |
| `AI_BASE_URL` | Tidak | kosong | URL dasar API AI kustom. |
| `ENABLE_SNMP_MONITOR` | Tidak | `true` | Aktif/nonaktifkan pemantauan SNMP. |
| `MONITOR_CPU_THRESHOLD` | Tidak | `80` | Ambang CPU (%). |
| `MONITOR_RAM_THRESHOLD` | Tidak | `85` | Ambang RAM (%). |
| `MONITOR_DISK_THRESHOLD` | Tidak | `90` | Ambang disk (%). |
| `MONITOR_INTERVAL_MS` | Tidak | `300000` | Interval pemantauan (milidetik). |
| `SSH_CMD_TIMEOUT_MS` | Tidak | `30000` | Timeout perintah SSH (milidetik). |
| `SSH_LONG_TIMEOUT_MS` | Tidak | `600000` | Timeout perintah SSH panjang (milidetik). |
| `SSH_SESSION_TIMEOUT_MS` | Tidak | `300000` | Timeout sesi SSH (milidetik). |
| `SK_MASTER_KEY` | Tidak | kosong | Kunci enkripsi; simpan dengan aman jika fitur terkait digunakan. |
| `PROXMOX_TLS_INSECURE` | Tidak | `true` | Izinkan sertifikat Proxmox tak tervalidasi; gunakan `false` bila CA tersedia. |
| `PROXMOX_CA_FILE` | Tidak | kosong | Path file CA Proxmox di container; mount file jika digunakan. |
| `SYSTEM_CA_BUNDLE` | Tidak | kosong | Path CA bundle sistem kustom. |
| `ELEVENLABS_API_KEY` | Tidak | kosong | API key ElevenLabs untuk TTS. |
| `ELEVENLABS_VOICE_ID` | Tidak | `EXAVITQu4vr4xnSDxMaL` | ID suara ElevenLabs. |
| `TIMEZONE` | Tidak | `Asia/Jakarta` | Zona waktu aplikasi dan container. |
| `ADMIN_NAME` | Tidak | `Irvan` | Nama admin di aplikasi. |
| `IMAGE_TAG` | Tidak | `latest` | Tag image GHCR pada stack Portainer. |
| `NPM_NETWORK` | Tidak | `npm_default` | Nama jaringan Docker eksternal NPM saat memakai jaringan bersama. |

## 8. Backup dan restore

Volume `shorekeeper_db_data` hanya digunakan skenario C; volume `shorekeeper_backups` menyimpan backup aplikasi. Contoh berikut memakai shell Linux/macOS. Backup DB eksternal harus dilakukan pada server/database tersebut.

```sh
docker run --rm -v shorekeeper_db_data:/data -v "$PWD:/backup" alpine \
  sh -c 'tar czf /backup/shorekeeper-db.tar.gz -C /data .'
docker run --rm -v shorekeeper_backups:/data -v "$PWD:/backup" alpine \
  sh -c 'tar czf /backup/shorekeeper-backups.tar.gz -C /data .'
```

Untuk restore, hentikan stack localdb terlebih dahulu, lalu ekstrak arsip ke volume:

```sh
docker compose -f docker-compose.yml -f docker-compose.localdb.yml down
docker run --rm -v shorekeeper_db_data:/data -v "$PWD:/backup" alpine \
  sh -c 'tar xzf /backup/shorekeeper-db.tar.gz -C /data'
docker run --rm -v shorekeeper_backups:/data -v "$PWD:/backup" alpine \
  sh -c 'tar xzf /backup/shorekeeper-backups.tar.gz -C /data'
docker compose -f docker-compose.yml -f docker-compose.localdb.yml up -d
```

## 9. Pemecahan masalah

- **Can't connect to MySQL server:** cek `DB_HOST`/`DB_PORT`, `bind-address`, firewall, dan hak user untuk host asal aplikasi. Jangan gunakan `localhost` untuk DB di mesin host/container lain.
- **Ping selalu down:** pastikan capability `NET_RAW` tersedia pada service Shorekeeper.
- **SNMP tidak jalan:** cek konektivitas/perangkat dan konfigurasi SNMP; image menyertakan `snmpget`.
- **Dashboard kosong:** pastikan `web-public/` ikut dalam image dan build ulang jika memakai Compose lokal.
- **Timezone salah:** atur `TIMEZONE` ke zona IANA, misalnya `Asia/Jakarta`.
- **Login dashboard berfungsi tetapi chat tidak terhubung:** aktifkan **Websockets Support** pada Proxy Host NPM.

## 10. Keamanan

Dashboard dapat menjalankan perintah pada server melalui SSH dan menyimpan kredensial server. Jangan publikasikan dashboard ke internet tanpa HTTPS dan `WEB_PASSWORD` kuat (minimal 12 karakter). Jangan expose port database 3306 ke internet. Lebih aman batasi DB dan dashboard ke jaringan privat/VPN.
