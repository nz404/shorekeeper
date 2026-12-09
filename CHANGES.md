## Breaking/renamed

### Renamed commands

New English command names retain compatibility with the old names:

| New command | Still-working alias |
|---|---|
| `/status` | `/monitor`, `/cek server`, `monitor` |
| `/schedule` | `/jadwal` |
| `/maintenance-set` | `/maint_set` |
| `/ping-target` | `/ping_add` |
| `/ssh-add` | `/ssh_add` |
| `/note-find` | `/note_find` |
| `/ai-provider` | `/ai_provider` |
| `/ai-model` | `/ai_model` |
| `/ai-key` | `/ai_key` |

### Renamed Docker files

The Docker entry points now use:

- `compose.yaml` for an external database and GHCR image
- `compose.bundled-db.yaml` for Shorekeeper plus MariaDB
- `compose.build.yaml` for optional source builds
- `.github/workflows/docker-publish.yaml`
- `docs/docker.md`
- `docs/architecture.md`
- `contrib/systemd/shorekeeper.service`

Portainer Repository-mode stacks must be re-pointed to the new compose path or have the new file contents pasted into the Web editor.

### Unchanged

- Environment variable names and defaults
- Database engine and schema compatibility
- REST API and WebSocket API
- Docker image `ghcr.io/nz404/shorekeeper`
- Named volumes `shorekeeper_backups` and `shorekeeper_db_data`

### AI persona review

The AI persona implementation was not changed. It remains the existing Indonesian-language SK/Shorekeeper persona and is explicitly flagged for review before any persona or voice terminology is renamed.

# Perubahan perbaikan (review statis, BELUM dikompilasi)

Perbaikan dibuat tanpa toolchain Rust. Jalankan `cargo check --workspace` dan kirim error-nya jika ada.

## Bug kritis
1. **SSH tidak pernah memakai password** (`sk-infra/src/ssh.rs`). `run_raw_ssh` memanggil binary `ssh`
   tanpa password/TTY, jadi monitoring, `/ssh`, autofix, Docker, dan maintenance selalu gagal login.
   Diganti crate `ssh2` (setara library Node lama) di `spawn_blocking`, dengan timeout nyata dan
   TOFU host key (`verify_host_key_tofu` sebelumnya tidak pernah dipanggil).
2. **Panic UTF-8** di 13 tempat (`&s[..n]` pada string berisi emoji/"—"). Panic di `tokio::spawn`
   mematikan job (reporter, monitor, SNMP, maintenance) diam-diam. Diganti `sk_config::truncate_utf8`.
3. **Auto-fix tidak pernah terkirim**: `ParseMode::MarkdownV2` tanpa escaping -> Telegram 400.
   Sekarang teks polos. Ditambah cooldown 30 menit (anti spam), pembersihan fix kadaluarsa, dan
   validasi nama service/container (anti shell injection).
4. **Reminder telat 7 jam**: `remind_at` disimpan sebagai waktu lokal tapi dibandingkan dengan `NOW()`
   DB (UTC). Sekarang dibandingkan dengan waktu lokal dari Rust. Juga: dikirim ke pembuat reminder
   (bukan selalu admin), teks polos, dan repeat harian/mingguan tidak lagi spam setelah bot mati lama.

## Bug lain
- Audit log SSH: status `"success"` tidak ada di ENUM, INSERT gagal diam-diam -> `"completed"`.
- `/ssh` kini memblokir command berbahaya (`is_dangerous_command` sebelumnya tidak dipakai).
- Migrasi kolom memakai `ADD COLUMN IF NOT EXISTS` (hanya MariaDB; di MySQL gagal & ditelan).
  Diganti cek `information_schema`.
- Koneksi DB: password dengan `@ # / :` merusak URL; sekarang pakai `MySqlConnectOptions`.
- SNMP v3 SHA-256: net-snmp butuh `SHA-256`, bukan `SHA256`.
- Maintenance interval 7 hari sebenarnya jalan tiap 8 hari (margin 1 jam ditambahkan).
- Proxmox: satu cluster mati menggagalkan semua cluster; sekarang di-skip.
- AI: balasan kosong kini error (bukan pesan kosong); pesan error menyertakan HTTP status;
  riwayat chat diurutkan by `id` (bukan `created_at` yang resolusi detik).
- Telegram: `safe_edit` fallback kini tanpa parse_mode; laporan monitor bagian ke-2+ tidak lagi
  dibuang; approve autofix dengan alias hilang kini memberi pesan.

## Dependensi baru (build/runtime)
- Build: `libssl-dev` dan `pkg-config` (untuk crate `ssh2`).
- Runtime: `snmpget` (paket `snmp`) untuk SNMP, `ping` (iputils-ping) untuk Ping Monitor.
- `contrib/systemd/shorekeeper.service`: pastikan `/opt/shorekeeper/backups` ada (ReadWritePaths) dan
  folder `web-public/` tersedia di WorkingDirectory.

## Menu Telegram (tahap 6)
Menu Ping Target, Reminder, dan Alias SSH kini berfungsi (`handlers/menus.rs`):
- Ping: daftar status + latensi, "Cek Sekarang", hapus target (admin), `/ping_add <http|ip> <nama> <target>`.
- Reminder: daftar milik user + hapus; tambah lewat teks "ingatkan ...".
- Alias SSH: daftar, hapus dengan konfirmasi (admin, cascade ke monitor/maintenance), `/ssh_add <alias> <host> <port> <user> <password>`
  (uji koneksi dulu; pesan berisi password otomatis dihapus dari chat). Teks polos agar aman dari karakter Markdown.

Tahap 7 (`handlers/menus_extra.rs`): menu Notes (daftar, buka, hapus, `/note <judul> | <isi>`, `/note_find`),
Jadwal Laporan (lihat, aktif/nonaktif pagi/malam, `/jadwal <pagi|malam> <HH:MM>`, tersimpan di settings) dan
Docker (pilih server -> daftar container -> detail, start/stop/restart (admin), log 40 baris terakhir).

Tahap 8: menu Proxmox (daftar VM/CT per cluster, jumlah berjalan/berhenti), SNMP (status, CPU/RAM, trafik; jeda/lanjutkan
monitor oleh admin) dan Maintenance (status jadwal + riwayat run, aktif/nonaktif, jalankan sekarang dengan konfirmasi,
`/maint_set <hari> <alias...>`).

Tahap 9: menu Troubleshoot (log 24 jam + analisis AI per server atau semua) dan AI Config (status provider/model/key
tanpa menampilkan key, tes koneksi, `/ai_provider`, `/ai_model`, `/ai_key` (pesan dihapus), admin saja).
Bug: `collect_server_logs` selalu `error: None`, jadi server yang mati dilaporkan "bersih" di laporan harian/troubleshoot;
sekarang ditandai tidak terjangkau jika semua perintah SSH gagal.

## Belum di-port / belum selesai
- Semua tombol menu utama Telegram kini berfungsi, tapi kode Node lama punya ~100 callback dengan alur percakapan
  bertahap (tambah target/alias/catatan dll). Di Rust, input memakai perintah teks (`/ping_add`, `/ssh_add`, `/note`, ...).
- Semua perubahan belum dikompilasi: jalankan `cargo check --workspace`.

## Tahap 10
- Aksi cepat chat dashboard (WebSocket `action`): status, proxmox, monitor, laporan, ssh. Pesan chat > 4000 karakter ditolak.
- Grafik traffic: plotters tanpa fitur font tidak menggambar teks. Ditambah fitur `ab_glyph` dan font Liberation Sans
  (SIL OFL) dibundel di `crates/sk-charts/assets/`, didaftarkan sebagai "sans-serif".

## Dashboard web (tahap 2)
Frontend lama memakai path/protokol berbeda dari backend Rust. Ditambahkan:
- Alias `POST /api/login`, `POST /api/logout`, `GET /api/verify`, `GET /api/mood`.
- WebSocket `/ws` kini mendukung `auth` (cek cookie sesi), `chat` (AI + riwayat + typing), `ping`.
  Pesan `action` (aksi cepat) belum didukung.
- Frontend hasil build ada di `old/dist/web-public`; salin ke root project:
  `cp -r old/dist/web-public web-public` (backend menyajikan folder `web-public/`).
- Tahap 3 (modul `sk-web/src/compat.rs`): `GET /api/uptime[/{alias}]`, `POST/DELETE /api/ssh/aliases`,
  `GET/POST/PUT/DELETE /api/monitoring/ping`, `GET /api/monitoring/infrastructure`, `PUT /api/monitoring/servers`
  (bentuk JSON sama dengan versi Node; password/community SNMP tidak dikirim ke browser).
- Tahap 4: `/api/reminders` (CRUD; `remindAt` ISO UTC dikonversi ke zona TIMEZONE), `/api/notes` (CRUD, cari, tag),
  `/api/report-schedule` (GET/POST, tersimpan di tabel settings), `/api/ssh-maintenance` (+ `/config`, `/run`, `/runs`, `/runs/{id}`).
- Tahap 5: `/api/proxmox/clusters` (+ `/test`, hapus), `/api/proxmox/resources` (bentuk respons diperbaiki jadi
  `{ok, resources}`; sebelumnya array polos sehingga halaman Proxmox error), `/api/docker/{servers,containers,action,logs}`,
  `/api/monitoring/snmp` (tambah dengan uji koneksi dulu, aktif/nonaktif, hapus). Secret/key tidak dikirim ke browser.
- Semua endpoint yang dipanggil frontend lama kini ada di Rust. Yang tersisa: aksi cepat WebSocket (`action`)
  dan menu Telegram yang masih placeholder.
