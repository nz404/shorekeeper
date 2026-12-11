use std::collections::HashSet;
use std::env;
use thiserror::Error;

/// Potong string maksimal `max_bytes` byte tanpa memotong di tengah karakter UTF-8.
/// Slicing `&s[..n]` langsung akan panic jika `n` jatuh di tengah karakter multi-byte
/// (emoji, "—", huruf non-ASCII), dan panic di task `tokio::spawn` mematikan job diam-diam.
pub fn truncate_utf8(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// Checks the shared lowercase alias format used by the web and Telegram handlers.
pub fn valid_alias(alias: &str) -> bool {
    let mut chars = alias.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() || c.is_ascii_digit() => {}
        _ => return false,
    }
    alias.len() <= 100
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Variabel environment '{0}' wajib diisi.")]
    MissingVar(&'static str),

    #[error("Variabel environment '{0}' tidak valid: {1}")]
    InvalidValue(&'static str, String),
}

#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub user: Option<String>,
    pub password: Option<String>,
    pub name: String,
}

impl DatabaseConfig {
    pub fn connection_url(&self) -> String {
        let user = self.user.as_deref().unwrap_or("root");
        let pass = self.password.as_deref().unwrap_or("");
        let host = &self.host;
        let port = self.port;
        let name = &self.name;

        if pass.is_empty() {
            format!("mysql://{user}@{host}:{port}/{name}")
        } else {
            format!("mysql://{user}:{pass}@{host}:{port}/{name}")
        }
    }
}

#[derive(Debug, Clone)]
pub struct WebConfig {
    pub port: u16,
    pub admin_user: Option<String>,
    pub password: Option<String>,
    pub trust_proxy: String,
    pub is_production: bool,
}

#[derive(Debug, Clone)]
pub struct TelegramConfig {
    pub token: String,
    pub primary_chat_id: String,
    pub admin_user_ids: HashSet<String>,
    pub allowed_user_ids: Vec<String>,
    pub alert_chat_ids: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct AiConfig {
    pub provider: String,
    pub api_key: Option<String>,
    pub model: Option<String>,
    pub base_url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct MonitoringConfig {
    pub enable_snmp: bool,
    pub cpu_threshold: u8,
    pub ram_threshold: u8,
    pub disk_threshold: u8,
    pub interval_ms: u64,
}

#[derive(Debug, Clone)]
pub struct SshConfigSettings {
    pub cmd_timeout_ms: u64,
    pub long_timeout_ms: u64,
    pub session_timeout_ms: u64,
}

#[derive(Debug, Clone)]
pub struct ProxmoxConfig {
    pub tls_insecure: bool,
    pub ca_file: Option<String>,
    pub system_ca_bundle: Option<String>,
}

#[derive(Debug, Clone)]
pub struct TtsConfig {
    pub elevenlabs_api_key: Option<String>,
    pub elevenlabs_voice_id: String,
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database: DatabaseConfig,
    pub web: WebConfig,
    pub telegram: TelegramConfig,
    pub ai: AiConfig,
    pub monitoring: MonitoringConfig,
    pub ssh: SshConfigSettings,
    pub proxmox: ProxmoxConfig,
    pub tts: TtsConfig,
    pub timezone: String,
    pub admin_name: String,
    pub master_key: Option<String>,
}

impl AppConfig {
    pub fn load_from_env() -> Result<Self, ConfigError> {
        dotenvy::dotenv().ok();

        let is_production = env::var("NODE_ENV")
            .or_else(|_| env::var("ENVIRONMENT"))
            .map(|v| v.trim().eq_ignore_ascii_case("production"))
            .unwrap_or(false);

        // Telegram
        let telegram_token = env::var("TELEGRAM_TOKEN")
            .map(|s| s.trim().to_string())
            .map_err(|_| ConfigError::MissingVar("TELEGRAM_TOKEN"))?;
        if telegram_token.is_empty() {
            return Err(ConfigError::MissingVar("TELEGRAM_TOKEN"));
        }

        let primary_chat_id = env::var("MY_CHAT_ID")
            .map(|s| s.trim().to_string())
            .map_err(|_| ConfigError::MissingVar("MY_CHAT_ID"))?;
        if primary_chat_id.is_empty() {
            return Err(ConfigError::MissingVar("MY_CHAT_ID"));
        }

        let mut admin_user_ids = HashSet::new();
        admin_user_ids.insert(primary_chat_id.clone());
        if let Ok(admins_str) = env::var("TELEGRAM_ADMIN_USER_IDS") {
            for id in admins_str.split(',') {
                let trimmed = id.trim();
                if !trimmed.is_empty() && trimmed.chars().all(|c| c.is_ascii_digit()) {
                    admin_user_ids.insert(trimmed.to_string());
                }
            }
        }

        let allowed_user_ids = env::var("TELEGRAM_ALLOWED_USER_IDS")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()))
            .collect();

        let alert_chat_ids = env::var("TELEGRAM_ALERT_CHAT_IDS")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit() || c == '-'))
            .collect();

        // Database
        let db_host = env::var("DB_HOST").unwrap_or_else(|_| "localhost".to_string());
        let db_port = env::var("DB_PORT")
            .ok()
            .map(|s| {
                s.parse::<u16>()
                    .map_err(|_| ConfigError::InvalidValue("DB_PORT", s))
            })
            .transpose()?
            .unwrap_or(3306);
        let db_user = env::var("DB_USER").ok().map(|s| s.trim().to_string());
        let db_password = env::var("DB_PASSWORD").ok();
        let db_name = env::var("DB_NAME").unwrap_or_else(|_| "shorekeeper_db".to_string());

        // Web
        let web_port = env::var("WEB_PORT")
            .ok()
            .map(|s| {
                s.parse::<u16>()
                    .map_err(|_| ConfigError::InvalidValue("WEB_PORT", s))
            })
            .transpose()?
            .unwrap_or(3000);
        let web_admin_user = env::var("WEB_ADMIN_USER")
            .ok()
            .map(|s| s.trim().to_string());
        let web_password = env::var("WEB_PASSWORD").ok();
        let web_trust_proxy = env::var("WEB_TRUST_PROXY").unwrap_or_else(|_| "false".to_string());

        if let Some(ref pass) = web_password {
            if pass.len() < 12 {
                tracing::warn!("WARNING: WEB_PASSWORD kurang dari 12 karakter; sangat disarankan minimal 12 karakter.");
            }
        }

        // AI
        let ai_provider = env::var("AI_PROVIDER")
            .map(|s| s.trim().to_lowercase())
            .unwrap_or_else(|_| "groq".to_string());
        let ai_api_key = env::var("AI_API_KEY").ok().map(|s| s.trim().to_string());
        let ai_model = env::var("AI_MODEL").ok().map(|s| s.trim().to_string());
        let ai_base_url = env::var("AI_BASE_URL").ok().map(|s| s.trim().to_string());

        // Monitoring
        let enable_snmp = env::var("ENABLE_SNMP_MONITOR")
            .map(|s| !s.trim().eq_ignore_ascii_case("false"))
            .unwrap_or(true);
        let cpu_threshold = env::var("MONITOR_CPU_THRESHOLD")
            .ok()
            .and_then(|s| s.parse::<u8>().ok())
            .unwrap_or(80);
        let ram_threshold = env::var("MONITOR_RAM_THRESHOLD")
            .ok()
            .and_then(|s| s.parse::<u8>().ok())
            .unwrap_or(85);
        let disk_threshold = env::var("MONITOR_DISK_THRESHOLD")
            .ok()
            .and_then(|s| s.parse::<u8>().ok())
            .unwrap_or(90);
        let interval_ms = env::var("MONITOR_INTERVAL_MS")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(300_000);

        // SSH Timeouts
        let cmd_timeout_ms = env::var("SSH_CMD_TIMEOUT_MS")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(30_000);
        let long_timeout_ms = env::var("SSH_LONG_TIMEOUT_MS")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(600_000);
        let session_timeout_ms = env::var("SSH_SESSION_TIMEOUT_MS")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(300_000);

        // Proxmox
        let tls_insecure = env::var("PROXMOX_TLS_INSECURE")
            .map(|s| !s.trim().eq_ignore_ascii_case("false"))
            .unwrap_or(true);
        let ca_file = env::var("PROXMOX_CA_FILE")
            .ok()
            .map(|s| s.trim().to_string());
        let system_ca_bundle = env::var("SYSTEM_CA_BUNDLE")
            .ok()
            .map(|s| s.trim().to_string());

        // TTS
        let elevenlabs_api_key = env::var("ELEVENLABS_API_KEY")
            .ok()
            .map(|s| s.trim().to_string());
        let elevenlabs_voice_id =
            env::var("ELEVENLABS_VOICE_ID").unwrap_or_else(|_| "EXAVITQu4vr4xnSDxMaL".to_string());

        // General
        let timezone = env::var("TIMEZONE").unwrap_or_else(|_| "Asia/Jakarta".to_string());
        let admin_name = env::var("ADMIN_NAME").unwrap_or_else(|_| "Irvan".to_string());
        let master_key = env::var("SK_MASTER_KEY").ok().map(|s| s.trim().to_string());

        Ok(Self {
            database: DatabaseConfig {
                host: db_host,
                port: db_port,
                user: db_user,
                password: db_password,
                name: db_name,
            },
            web: WebConfig {
                port: web_port,
                admin_user: web_admin_user,
                password: web_password,
                trust_proxy: web_trust_proxy,
                is_production,
            },
            telegram: TelegramConfig {
                token: telegram_token,
                primary_chat_id,
                admin_user_ids,
                allowed_user_ids,
                alert_chat_ids,
            },
            ai: AiConfig {
                provider: ai_provider,
                api_key: ai_api_key,
                model: ai_model,
                base_url: ai_base_url,
            },
            monitoring: MonitoringConfig {
                enable_snmp,
                cpu_threshold,
                ram_threshold,
                disk_threshold,
                interval_ms,
            },
            ssh: SshConfigSettings {
                cmd_timeout_ms,
                long_timeout_ms,
                session_timeout_ms,
            },
            proxmox: ProxmoxConfig {
                tls_insecure,
                ca_file,
                system_ca_bundle,
            },
            tts: TtsConfig {
                elevenlabs_api_key,
                elevenlabs_voice_id,
            },
            timezone,
            admin_name,
            master_key,
        })
    }
}
