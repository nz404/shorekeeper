use chrono::{DateTime, Local, Timelike, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SKMood {
    Tenang,
    Khawatir,
    Siaga,
    Frustrasi,
    Santai,
    Hangat,
}

impl SKMood {
    pub fn as_str(&self) -> &'static str {
        match self {
            SKMood::Tenang => "tenang",
            SKMood::Khawatir => "khawatir",
            SKMood::Siaga => "siaga",
            SKMood::Frustrasi => "frustrasi",
            SKMood::Santai => "santai",
            SKMood::Hangat => "hangat",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            SKMood::Tenang => "Tenang",
            SKMood::Khawatir => "Khawatir",
            SKMood::Siaga => "Siaga",
            SKMood::Frustrasi => "Perlu perhatian",
            SKMood::Santai => "Santai",
            SKMood::Hangat => "Hangat",
        }
    }

    pub fn expression(&self) -> &'static str {
        match self {
            SKMood::Tenang => "heart",
            SKMood::Khawatir => "confused",
            SKMood::Siaga => "surprised",
            SKMood::Frustrasi => "angry",
            SKMood::Santai => "heart",
            SKMood::Hangat => "heart",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoodState {
    pub mood: SKMood,
    pub expression: String,
    pub reason: String,
    pub updated_at: DateTime<Utc>,
}

impl Default for MoodState {
    fn default() -> Self {
        Self {
            mood: SKMood::Tenang,
            expression: "heart".to_string(),
            reason: "Semua sistem berjalan normal.".to_string(),
            updated_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerStatus {
    pub alias: String,
    pub online: bool,
    pub cpu: f32,
    pub ram: f32,
    pub disk: f32,
    pub errors: u32,
}

pub const PRAISE_KEYWORDS: &[&str] = &[
    "bagus",
    "keren",
    "hebat",
    "pintar",
    "cantik",
    "cakep",
    "mantap",
    "top",
    "luar biasa",
    "sempurna",
    "terbaik",
    "amazing",
    "good job",
    "terima kasih",
    "makasih",
    "thanks",
    "thank you",
    "suka",
    "love",
    "sayang",
    "pandai",
    "jenius",
    "canggih",
    "wow",
    "kerja bagus",
];

pub fn calculate_mood(servers: &[ServerStatus], admin_name: &str) -> MoodState {
    let now = Utc::now();
    let local_now: DateTime<Local> = DateTime::from(now);
    let hour = local_now.hour();
    let is_santai_time = !(6..22).contains(&hour);

    if servers.is_empty() {
        return MoodState {
            mood: if is_santai_time {
                SKMood::Santai
            } else {
                SKMood::Tenang
            },
            expression: "heart".to_string(),
            reason: if is_santai_time {
                "Aktivitas rendah di jam malam.".to_string()
            } else {
                "Belum ada server yang dipantau.".to_string()
            },
            updated_at: now,
        };
    }

    let down_servers: Vec<&ServerStatus> = servers.iter().filter(|s| !s.online).collect();
    let warning_servers: Vec<&ServerStatus> = servers
        .iter()
        .filter(|s| s.online && (s.cpu > 80.0 || s.ram > 85.0 || s.disk > 90.0))
        .collect();
    let error_servers: Vec<&ServerStatus> = servers.iter().filter(|s| s.errors > 5).collect();
    let total_errors: u32 = servers.iter().map(|s| s.errors).sum();

    let (mood, reason) = if !down_servers.is_empty() {
        let names = down_servers
            .iter()
            .map(|s| s.alias.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        (
            SKMood::Siaga,
            format!("{} server down: {}", down_servers.len(), names),
        )
    } else if !error_servers.is_empty() || total_errors > 10 {
        (
            SKMood::Frustrasi,
            format!("Error berulang terdeteksi ({total_errors} total error)."),
        )
    } else if !warning_servers.is_empty() {
        let names = warning_servers
            .iter()
            .map(|s| s.alias.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        (
            SKMood::Khawatir,
            format!(
                "{} server mendekati threshold: {}",
                warning_servers.len(),
                names
            ),
        )
    } else if is_santai_time {
        (
            SKMood::Santai,
            format!("Malam yang tenang, Kak {admin_name}. Semua server berjalan normal."),
        )
    } else {
        (
            SKMood::Tenang,
            format!("Semua sistem berjalan normal, Kak {admin_name}."),
        )
    };

    MoodState {
        mood,
        expression: mood.expression().to_string(),
        reason,
        updated_at: now,
    }
}
