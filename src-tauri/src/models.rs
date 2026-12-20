//! Paylaşılan veri yapıları (Frontend TypeScript arayüzleriyle birebir uyumlu).

use serde::{Deserialize, Serialize};

/// Kullanıcı başlatıcı ayarları (`config.json`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Config {
    pub username: String,
    pub ram_mb: u32,
    pub game_dir: String,
    #[serde(default)]
    pub selected_version: Option<String>,
}

/// Mojang manifestinden filtrelenmiş kararlı (release) sürüm özeti.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VersionSummary {
    pub id: String,
    pub version_type: String,
    pub release_time: String,
    pub url: String,
}

/// `download-progress` Tauri olayı için ilerleme yükü (PLAN.md Bölüm 4).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProgressEvent {
    pub stage: String,
    pub current: usize,
    pub total: usize,
    pub file_name: String,
}

/// `game-log` Tauri olayı için canlı oyun çıktısı (PLAN.md Bölüm 4).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GameLogEvent {
    pub level: String,
    pub line: String,
}

/// `game-exit` Tauri olayı için çıkış kodu bildirimi (PLAN.md Bölüm 4).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GameExitEvent {
    pub code: Option<i32>,
}
