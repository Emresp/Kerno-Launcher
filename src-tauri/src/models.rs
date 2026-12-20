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

/// Seçili Minecraft sürümü için proaktif Java uygunluk durumu.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct JavaVersionStatus {
    pub version_id: String,
    /// `"ready"` | `"mismatch"` | `"missing"`
    pub status: String,
    pub compatible: bool,
    pub required_major: u32,
    /// Mojang `javaVersion.component` bileşen adı (eski sürümlerde `"jre-legacy"`).
    pub required_component: String,
    /// Uyumlu seçilen veya sistemde tespit edilen en yüksek Java ana sürümü.
    pub detected_major: Option<u32>,
    /// Uygun Java'nın kaynağı: `"system"` | `"managed"` | `None`.
    pub source: Option<String>,
    /// Sistemde tespit edilen benzersiz Java ana sürümleri (küçükten büyüğe).
    pub installed_majors: Vec<u32>,
    /// Uyumlu Java ikilisinin yolu (uyumluysa).
    pub selected_path: Option<String>,
}

/// `java-runtime-progress` Tauri olayı için Java runtime kurulum ilerleme yükü.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct JavaRuntimeProgressEvent {
    pub component: String,
    /// `"manifest"` | `"downloading"` | `"verifying"` | `"done"`
    pub stage: String,
    pub current_files: usize,
    pub total_files: usize,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: u8,
    pub file_name: String,
}

/// `mc_data/runtimes/<component>` altındaki Kerno tarafından yönetilen Java runtime bilgisi.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ManagedRuntimeInfo {
    pub component: String,
    pub major_version: Option<u32>,
    pub size_bytes: u64,
    pub valid: bool,
    pub java_path: String,
}
