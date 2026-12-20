//! Paylaşılan veri yapıları (Frontend TypeScript arayüzleriyle birebir uyumlu).

use serde::{Deserialize, Serialize};

/// Güncel `config.json` şema sürümü (`v0.4.0`).
pub const CONFIG_SCHEMA_VERSION: u32 = 2;

/// Varsayılan profil kimliği ve görünen adı.
pub const DEFAULT_PROFILE_ID: &str = "default";
pub const DEFAULT_PROFILE_NAME: &str = "Varsayılan";

fn default_schema_version() -> u32 {
    CONFIG_SCHEMA_VERSION
}

fn default_active_profile_id() -> String {
    DEFAULT_PROFILE_ID.to_string()
}

/// Kullanıcı başlatıcı ayarları (`config.json`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Config {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    #[serde(default = "default_active_profile_id")]
    pub active_profile_id: String,
    pub username: String,
    pub ram_mb: u32,
    pub game_dir: String,
    #[serde(default)]
    pub selected_version: Option<String>,
}

/// `mc_data/instances/<profile_id>/profile.json` altında saklanan izole profil meta verisi.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub version_id: Option<String>,
    #[serde(default)]
    pub memory_mb: Option<u32>,
    #[serde(default)]
    pub created_at: u64,
}

/// Yeni profil oluşturma girdisi (`create_profile`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateProfileInput {
    pub name: String,
    #[serde(default)]
    pub version_id: Option<String>,
    #[serde(default)]
    pub memory_mb: Option<u32>,
}

/// Mevcut profili güncelleme girdisi (`update_profile`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateProfileInput {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub version_id: Option<String>,
    #[serde(default)]
    pub memory_mb: Option<u32>,
}

/// Ayarlar sekmesindeki manuel "Güncelleme Denetle" (`check_for_updates`) sonucu.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub release_url: Option<String>,
    pub release_name: Option<String>,
    /// `"up_to_date"` | `"update_available"` | `"not_found"` | `"error"`
    pub status: String,
    pub message: String,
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
