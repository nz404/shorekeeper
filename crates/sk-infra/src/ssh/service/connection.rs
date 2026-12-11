use regex::Regex;
use sqlx::MySqlPool;
use std::io::Read;
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::OnceLock;
use std::time::Duration;
use tracing::warn;

use super::super::types::*;
static DANGEROUS_CMD_REGEX: OnceLock<Regex> = OnceLock::new();

pub fn is_dangerous_command(cmd: &str) -> bool {
    let re = DANGEROUS_CMD_REGEX.get_or_init(|| {
        Regex::new(r"(?i)\b(rm\s+-rf\s+/|mkfs\b|dd\s+if=|shutdown\b|reboot\b|init\s+0\b|:\(\)\{\s*:\|\:&\s*\};:|>\s*/dev/sd[a-z])").unwrap()
    });
    re.is_match(cmd)
}

/// Maksimum byte stdout/stderr yang dibaca dari satu perintah (cegah OOM).
const MAX_SSH_OUTPUT_BYTES: u64 = 2 * 1024 * 1024;

/// TOFU (Trust On First Use): simpan fingerprint saat pertama kali melihat host,
/// tolak koneksi jika fingerprint berubah.
pub(super) async fn tofu_check(
    pool: &MySqlPool,
    host: &str,
    port: i32,
    fingerprint: &str,
) -> Result<(), SshError> {
    if let Some(stored) = sk_db::repo::security::get_host_key(pool, host, port).await? {
        if stored.fingerprint != fingerprint {
            warn!(
                "Error: SSH Host key mismatch untuk {}:{}! Tersimpan: {}, Terdeteksi: {}",
                host, port, stored.fingerprint, fingerprint
            );
            return Err(SshError::HostKeyMismatch(host.to_string(), port));
        }
    } else {
        sk_db::repo::security::set_host_key(pool, host, port, fingerprint).await?;
    }
    Ok(())
}

/// Eksekusi satu perintah via SSH dengan autentikasi password (blocking; panggil via spawn_blocking).
///
/// Sebelumnya fungsi ini memanggil binary `ssh` tanpa pernah memakai password dari database,
/// sehingga login password selalu gagal (tidak ada TTY di service). Kode Node lama memakai
/// library `ssh2`; versi ini setara.
pub(super) fn blocking_ssh_exec(
    config: &SshConfig,
    command: &str,
    timeout_ms: u64,
    pool: Option<MySqlPool>,
    rt: tokio::runtime::Handle,
) -> Result<String, SshError> {
    let conn_err =
        |what: &str, e: &dyn std::fmt::Display| SshError::ConnectionFailed(format!("{what}: {e}"));

    let port = u16::try_from(config.port).map_err(|_| {
        SshError::ConnectionFailed(format!("Port SSH tidak valid: {}", config.port))
    })?;

    let addr = (config.host.as_str(), port)
        .to_socket_addrs()
        .map_err(|e| conn_err("Host tidak dapat di-resolve", &e))?
        .next()
        .ok_or_else(|| {
            SshError::ConnectionFailed(format!("Host {} tidak dapat di-resolve", config.host))
        })?;

    let connect_timeout = Duration::from_millis(
        config
            .ready_timeout_ms
            .unwrap_or(10_000)
            .clamp(1_000, 30_000),
    );
    let tcp = TcpStream::connect_timeout(&addr, connect_timeout)
        .map_err(|e| conn_err("Koneksi gagal", &e))?;

    let mut sess = ssh2::Session::new().map_err(|e| conn_err("Gagal membuat sesi SSH", &e))?;
    sess.set_tcp_stream(tcp);
    // Timeout operasi libssh2 (ms) berlaku untuk handshake, auth, dan baca output.
    sess.set_timeout(timeout_ms.clamp(1_000, u32::MAX as u64) as u32);
    sess.handshake()
        .map_err(|e| conn_err("Handshake SSH gagal", &e))?;

    // Verifikasi host key SEBELUM mengirim password.
    if let (Some(pool), Some(hash)) = (pool.as_ref(), sess.host_key_hash(ssh2::HashType::Sha256)) {
        let fingerprint = format!("SHA256:{}", hex::encode(hash));
        rt.block_on(tofu_check(pool, &config.host, config.port, &fingerprint))?;
    }

    sess.userauth_password(&config.username, &config.password)
        .map_err(|e| conn_err("Autentikasi SSH gagal", &e))?;
    if !sess.authenticated() {
        return Err(SshError::ConnectionFailed(
            "Autentikasi SSH ditolak".to_string(),
        ));
    }

    let mut channel = sess
        .channel_session()
        .map_err(|e| conn_err("Gagal membuka channel", &e))?;
    channel
        .exec(command)
        .map_err(|e| conn_err("Gagal menjalankan perintah", &e))?;

    let mut stdout_bytes = Vec::new();
    (&mut channel)
        .take(MAX_SSH_OUTPUT_BYTES)
        .read_to_end(&mut stdout_bytes)
        .map_err(|e| conn_err("Gagal membaca output", &e))?;

    let mut stderr_bytes = Vec::new();
    channel
        .stderr()
        .take(MAX_SSH_OUTPUT_BYTES)
        .read_to_end(&mut stderr_bytes)
        .map_err(|e| conn_err("Gagal membaca stderr", &e))?;

    let _ = channel.wait_close();
    let exit_code = channel.exit_status().ok();

    let stdout = String::from_utf8_lossy(&stdout_bytes).trim().to_string();
    let stderr = String::from_utf8_lossy(&stderr_bytes).trim().to_string();

    if exit_code.map(|c| c != 0).unwrap_or(false) && stdout.is_empty() {
        return Err(SshError::ConnectionFailed(if stderr.is_empty() {
            format!("Exit code: {:?}", exit_code)
        } else {
            stderr
        }));
    }

    Ok(if stdout.is_empty() { stderr } else { stdout })
}
