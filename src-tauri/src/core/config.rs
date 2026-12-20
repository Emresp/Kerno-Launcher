//! `config.json` şema v2 migrasyonu, atomik okuma/yazma, kullanıcı adı/profil kimliği doğrulama ve bozuk dosya fallback yönetimi.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Deserialize;

use crate::error::KernoError;
use crate::models::{
    Config, Profile, CONFIG_SCHEMA_VERSION, DEFAULT_PROFILE_ID, DEFAULT_PROFILE_NAME,
};

pub const MIN_RAM_MB: u32 = 512;
pub const MAX_RAM_MB: u32 = 32_768;
pub const DEFAULT_RAM_MB: u32 = 2048;
pub const DEFAULT_USERNAME: &str = "Player";
pub const MAX_PROFILE_ID_LEN: usize = 48;
pub const MAX_PROFILE_NAME_LEN: usize = 40;

const WINDOWS_RESERVED_NAMES: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

#[derive(Debug, Deserialize)]
struct RawConfig {
    schema_version: Option<u32>,
    active_profile_id: Option<String>,
    username: String,
    ram_mb: u32,
    game_dir: String,
    #[serde(default)]
    selected_version: Option<String>,
}

/// Uygulamanın taşınabilir temel dizinini UTF-8 güvenli `PathBuf` olarak döner.
/// - Geliştirme (`debug`) modunda proje kök dizini (`src-tauri` üst klasörü).
/// - Dağıtım (`release`) modunda çalıştırılabilir dosyanın bulunduğu klasör.
pub fn app_base_dir() -> PathBuf {
    #[cfg(debug_assertions)]
    {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        if let Some(root) = manifest_dir.parent() {
            return root.to_path_buf();
        }
    }

    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn default_config_path() -> PathBuf {
    app_base_dir().join("config.json")
}

pub fn default_game_dir(base_dir: &Path) -> PathBuf {
    base_dir.join("mc_data")
}

/// Yapılandırmadaki `game_dir` değerini mutlak/göreli ayrımıyla UTF-8 güvenli `PathBuf` olarak çözer.
/// Göreli yollar her zaman çalışan ikilinin temel dizinine (`base_dir`) göre çözülür (tam taşınabilirlik).
pub fn resolve_game_dir_for_base(raw_game_dir: &str, base_dir: &Path) -> PathBuf {
    let candidate = PathBuf::from(raw_game_dir.trim());
    if candidate.is_absolute() {
        candidate
    } else {
        base_dir.join(candidate)
    }
}

pub fn resolve_game_dir(raw_game_dir: &str) -> PathBuf {
    resolve_game_dir_for_base(raw_game_dir, &app_base_dir())
}

pub fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn default_config_for_dir(base_dir: &Path) -> Config {
    Config {
        schema_version: CONFIG_SCHEMA_VERSION,
        active_profile_id: DEFAULT_PROFILE_ID.to_string(),
        username: DEFAULT_USERNAME.to_string(),
        ram_mb: DEFAULT_RAM_MB,
        game_dir: default_game_dir(base_dir).to_string_lossy().into_owned(),
        selected_version: None,
    }
}

/// `^[a-zA-Z0-9_]{3,16}$` kuralına göre kullanıcı adı doğrulaması.
pub fn is_valid_username(username: &str) -> bool {
    let len = username.len();
    (3..=16).contains(&len)
        && username
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Profil kimliği (`profile_id`) yol güvenliği doğrulaması:
/// Yalnızca küçük ASCII harf, rakam, tire (`-`) ve alt çizgi (`_`) kabul edilir (1–48 karakter).
/// `..`, `/`, `\`, `:`, boşluk, mutlak yol ve Windows ayrılmış aygıt adları reddedilir.
pub fn validate_profile_id(profile_id: &str) -> Result<&str, KernoError> {
    let trimmed = profile_id.trim();
    if trimmed.is_empty()
        || trimmed.len() > MAX_PROFILE_ID_LEN
        || trimmed != profile_id
        || trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains(':')
        || trimmed.starts_with('.')
        || trimmed.starts_with('-')
        || trimmed.ends_with('.')
        || !trimmed
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
        || WINDOWS_RESERVED_NAMES.contains(&trimmed)
    {
        return Err(KernoError::InvalidProfileId(profile_id.to_string()));
    }
    Ok(trimmed)
}

/// Profil adını güvenli ASCII slug biçimine dönüştürür (Türkçe karakterler translitere edilir).
pub fn slugify_profile_name(name: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;

    for ch in name.trim().chars() {
        let mapped = match ch {
            'ç' | 'Ç' => Some('c'),
            'ğ' | 'Ğ' => Some('g'),
            'ı' | 'İ' => Some('i'),
            'ö' | 'Ö' => Some('o'),
            'ş' | 'Ş' => Some('s'),
            'ü' | 'Ü' => Some('u'),
            c if c.is_ascii_alphanumeric() => Some(c.to_ascii_lowercase()),
            '_' => Some('_'),
            _ => None,
        };

        if let Some(c) = mapped {
            slug.push(c);
            last_dash = false;
        } else if !last_dash && !slug.is_empty() {
            slug.push('-');
            last_dash = true;
        }
    }

    let trimmed = slug.trim_matches(|c| c == '-' || c == '_');
    let capped: String = trimmed.chars().take(36).collect();
    let final_slug = capped.trim_matches(|c| c == '-' || c == '_');

    if final_slug.is_empty() || WINDOWS_RESERVED_NAMES.contains(&final_slug) {
        "profil".to_string()
    } else {
        final_slug.to_string()
    }
}

pub fn validate_config(config: &Config) -> Result<(), KernoError> {
    if config.schema_version == 0 {
        return Err(KernoError::Serialize(
            "Geçersiz config şema sürümü.".to_string(),
        ));
    }
    validate_profile_id(&config.active_profile_id)?;
    if !is_valid_username(&config.username) {
        return Err(KernoError::InvalidUsername);
    }
    if !(MIN_RAM_MB..=MAX_RAM_MB).contains(&config.ram_mb) {
        return Err(KernoError::InvalidRam(config.ram_mb));
    }
    if config.game_dir.trim().is_empty() {
        return Err(KernoError::InvalidGameDir);
    }
    Ok(())
}

/// `mc_data/instances/<id>/profile.json` dosyasını atomik (`.part` -> rename) olarak yazar.
pub fn write_profile_json_atomic(profile_path: &Path, profile: &Profile) -> Result<(), KernoError> {
    if let Some(parent) = profile_path.parent() {
        fs::create_dir_all(parent).map_err(|e| KernoError::Io(e.to_string()))?;
    }

    let serialized = serde_json::to_string_pretty(profile)
        .map_err(|e| KernoError::Serialize(e.to_string()))?;

    let part_path = profile_path.with_file_name("profile.json.part");
    fs::write(&part_path, serialized).map_err(|e| KernoError::Io(e.to_string()))?;

    if profile_path.exists() {
        fs::remove_file(profile_path).map_err(|e| KernoError::Io(e.to_string()))?;
    }
    fs::rename(&part_path, profile_path).map_err(|e| KernoError::Io(e.to_string()))?;

    Ok(())
}

/// `game_dir/instances/` altında en az bir profil yoksa mevcut yapılandırmadaki sürüm ve RAM'i koruyarak
/// `"Varsayılan"` (`default`) profilini oluşturur.
pub fn ensure_default_profile_for_config(game_dir: &Path, cfg: &Config) -> Result<(), KernoError> {
    let instances_dir = game_dir.join("instances");
    if let Ok(entries) = fs::read_dir(&instances_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() && path.join("profile.json").is_file() {
                return Ok(());
            }
        }
    }

    let profile_id = validate_profile_id(&cfg.active_profile_id)
        .unwrap_or(DEFAULT_PROFILE_ID)
        .to_string();
    let profile_path = instances_dir.join(&profile_id).join("profile.json");
    if profile_path.is_file() {
        return Ok(());
    }

    let default_profile = Profile {
        id: profile_id,
        name: DEFAULT_PROFILE_NAME.to_string(),
        version_id: cfg.selected_version.clone(),
        memory_mb: Some(cfg.ram_mb),
        created_at: now_unix_secs(),
    };

    write_profile_json_atomic(&profile_path, &default_profile)
}

/// Varsayılan konumdaki `config.json` dosyasını okur.
/// - Dosya yoksa v2 varsayılanını ve `"Varsayılan"` profili oluşturur.
/// - Eski v0.1–v0.3 (`schema_version` olmayan veya < 2) yapılandırmaları veri kaybetmeden v2'ye göç ettirir.
/// - Gerçekten bozuk/geçersiz JSON durumunda `config.json.bak` yedeği alıp varsayılana döner.
pub fn load_config() -> Config {
    let base_dir = app_base_dir();
    let config_path = base_dir.join("config.json");
    load_config_from_path(&config_path, &base_dir)
}

pub fn load_config_from_path(config_path: &Path, base_dir: &Path) -> Config {
    if !config_path.exists() {
        let defaults = default_config_for_dir(base_dir);
        let _ = save_config_to_path(&defaults, config_path);
        let game_dir = resolve_game_dir_for_base(&defaults.game_dir, base_dir);
        let _ = ensure_default_profile_for_config(&game_dir, &defaults);
        return defaults;
    }

    match fs::read_to_string(config_path) {
        Ok(raw) => match serde_json::from_str::<RawConfig>(&raw) {
            Ok(parsed) => {
                let is_legacy = parsed.schema_version.is_none()
                    || parsed.schema_version.unwrap_or(0) < CONFIG_SCHEMA_VERSION;

                let active_profile_id = if is_legacy {
                    match parsed.active_profile_id {
                        Some(ref id) if validate_profile_id(id).is_ok() => id.clone(),
                        None => DEFAULT_PROFILE_ID.to_string(),
                        Some(_) => return backup_and_reset(config_path, base_dir),
                    }
                } else {
                    match parsed.active_profile_id {
                        Some(id) => id,
                        None => DEFAULT_PROFILE_ID.to_string(),
                    }
                };

                let upgraded = Config {
                    schema_version: parsed
                        .schema_version
                        .unwrap_or(CONFIG_SCHEMA_VERSION)
                        .max(CONFIG_SCHEMA_VERSION),
                    active_profile_id,
                    username: parsed.username,
                    ram_mb: parsed.ram_mb,
                    game_dir: parsed.game_dir,
                    selected_version: parsed.selected_version,
                };

                if validate_config(&upgraded).is_err() {
                    return backup_and_reset(config_path, base_dir);
                }

                if is_legacy {
                    let _ = save_config_to_path(&upgraded, config_path);
                    let game_dir = resolve_game_dir_for_base(&upgraded.game_dir, base_dir);
                    let _ = ensure_default_profile_for_config(&game_dir, &upgraded);
                }

                upgraded
            }
            Err(_) => backup_and_reset(config_path, base_dir),
        },
        Err(_) => backup_and_reset(config_path, base_dir),
    }
}

fn backup_and_reset(config_path: &Path, base_dir: &Path) -> Config {
    let backup_path = config_path.with_file_name("config.json.bak");
    if backup_path.exists() {
        let _ = fs::remove_file(&backup_path);
    }
    let _ = fs::rename(config_path, &backup_path);

    let defaults = default_config_for_dir(base_dir);
    let _ = save_config_to_path(&defaults, config_path);
    let game_dir = resolve_game_dir_for_base(&defaults.game_dir, base_dir);
    let _ = ensure_default_profile_for_config(&game_dir, &defaults);
    defaults
}

/// Ayarları doğrular ve varsayılan `config.json` konumuna atomik olarak yazar.
pub fn save_config(config: &Config) -> Result<(), KernoError> {
    let config_path = default_config_path();
    save_config_to_path(config, &config_path)
}

pub fn save_config_to_path(config: &Config, config_path: &Path) -> Result<(), KernoError> {
    validate_config(config)?;

    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent).map_err(|e| KernoError::Io(e.to_string()))?;
    }

    let serialized =
        serde_json::to_string_pretty(config).map_err(|e| KernoError::Serialize(e.to_string()))?;

    let part_path = config_path.with_file_name("config.json.part");
    fs::write(&part_path, serialized).map_err(|e| KernoError::Io(e.to_string()))?;

    // Windows'ta hedef dosya varken `fs::rename` hata verebildiği için önce kaldırıp taşıyoruz.
    if config_path.exists() {
        fs::remove_file(config_path).map_err(|e| KernoError::Io(e.to_string()))?;
    }
    fs::rename(&part_path, config_path).map_err(|e| KernoError::Io(e.to_string()))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("kerno_test_{label}_{nanos}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn username_validation_enforces_ascii_rule() {
        assert!(is_valid_username("Emre_01"));
        assert!(is_valid_username("abc"));
        assert!(is_valid_username("SixteenChars1234"));

        assert!(!is_valid_username("ab")); // çok kısa
        assert!(!is_valid_username("SeventeenChars123")); // çok uzun
        assert!(!is_valid_username("Emre Şahin")); // Türkçe karakter + boşluk
        assert!(!is_valid_username("Emre-01")); // geçersiz karakter
        assert!(!is_valid_username("Türkçe")); // ASCII dışı
    }

    #[test]
    fn profile_id_validation_rejects_traversal_and_unsafe_paths() {
        assert!(validate_profile_id("default").is_ok());
        assert!(validate_profile_id("survival-1_21").is_ok());

        assert!(validate_profile_id("").is_err());
        assert!(validate_profile_id("..").is_err());
        assert!(validate_profile_id("../escape").is_err());
        assert!(validate_profile_id("foo/bar").is_err());
        assert!(validate_profile_id(r"foo\bar").is_err());
        assert!(validate_profile_id(r"C:\Windows").is_err());
        assert!(validate_profile_id(".hidden").is_err());
        assert!(validate_profile_id("con").is_err());
        assert!(validate_profile_id("BüyükHarf").is_err());
    }

    #[test]
    fn slugify_profile_name_transliterates_turkish_characters() {
        assert_eq!(slugify_profile_name("Varsayılan"), "varsayilan");
        assert_eq!(slugify_profile_name("Survival 1.21.4!"), "survival-1-21-4");
        assert_eq!(slugify_profile_name("Şehir & Çağrı"), "sehir-cagri");
        assert_eq!(slugify_profile_name("   ...   "), "profil");
        assert_eq!(slugify_profile_name("CON"), "profil");
    }

    #[test]
    fn legacy_v03_config_migrates_losslessly_to_v2_and_creates_default_profile() {
        let temp_dir = unique_temp_dir("migrate_v03_şğü");
        let config_path = temp_dir.join("config.json");
        let backup_path = temp_dir.join("config.json.bak");
        let mc_data_dir = temp_dir.join("mc_data");

        let legacy_json = serde_json::json!({
            "username": "Emre_01",
            "ram_mb": 4096,
            "game_dir": mc_data_dir.to_string_lossy(),
            "selected_version": "1.21.4"
        });
        fs::write(
            &config_path,
            serde_json::to_string_pretty(&legacy_json).expect("serialize legacy"),
        )
        .expect("write legacy config");

        let migrated = load_config_from_path(&config_path, &temp_dir);
        assert_eq!(migrated.schema_version, CONFIG_SCHEMA_VERSION);
        assert_eq!(migrated.active_profile_id, DEFAULT_PROFILE_ID);
        assert_eq!(migrated.username, "Emre_01");
        assert_eq!(migrated.ram_mb, 4096);
        assert_eq!(migrated.selected_version.as_deref(), Some("1.21.4"));
        assert!(
            !backup_path.exists(),
            "Başarılı v1->v2 migrasyonunda config.json.bak oluşturulmamalıydı"
        );

        // Diskteki config.json şema v2 ile güncellenmiş olmalı
        let saved_raw = fs::read_to_string(&config_path).expect("read migrated config");
        let saved_val: serde_json::Value = serde_json::from_str(&saved_raw).expect("parse saved");
        assert_eq!(saved_val["schema_version"], 2);
        assert_eq!(saved_val["active_profile_id"], "default");

        // Varsayılan profil oluşturulmuş ve eski sürüm + RAM korunmuş olmalı
        let profile_path = mc_data_dir
            .join("instances")
            .join(DEFAULT_PROFILE_ID)
            .join("profile.json");
        assert!(profile_path.is_file(), "default/profile.json oluşturulmalıydı");
        let profile: Profile = serde_json::from_str(
            &fs::read_to_string(&profile_path).expect("read default profile"),
        )
        .expect("parse default profile");
        assert_eq!(profile.id, DEFAULT_PROFILE_ID);
        assert_eq!(profile.name, DEFAULT_PROFILE_NAME);
        assert_eq!(profile.version_id.as_deref(), Some("1.21.4"));
        assert_eq!(profile.memory_mb, Some(4096));

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn corrupt_config_is_backed_up_and_reset_to_defaults() {
        let temp_dir = unique_temp_dir("corrupt_şğü");
        let config_path = temp_dir.join("config.json");
        let backup_path = temp_dir.join("config.json.bak");

        fs::write(&config_path, "{ bozuk json !!!").expect("write corrupt config");

        let loaded = load_config_from_path(&config_path, &temp_dir);
        assert_eq!(loaded.schema_version, CONFIG_SCHEMA_VERSION);
        assert_eq!(loaded.active_profile_id, DEFAULT_PROFILE_ID);
        assert_eq!(loaded.username, DEFAULT_USERNAME);
        assert_eq!(loaded.ram_mb, DEFAULT_RAM_MB);
        assert!(backup_path.exists(), "config.json.bak oluşturulmalıydı");
        assert_eq!(
            fs::read_to_string(&backup_path).expect("read backup"),
            "{ bozuk json !!!"
        );

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn config_with_traversal_active_profile_id_is_rejected_and_backed_up() {
        let temp_dir = unique_temp_dir("bad_profile_id");
        let config_path = temp_dir.join("config.json");
        let backup_path = temp_dir.join("config.json.bak");

        let bad_json = r#"{
            "schema_version": 2,
            "active_profile_id": "../evil",
            "username": "Emre",
            "ram_mb": 4096,
            "game_dir": "mc_data",
            "selected_version": "1.21.4"
        }"#;
        fs::write(&config_path, bad_json).expect("write bad config");

        let loaded = load_config_from_path(&config_path, &temp_dir);
        assert_eq!(loaded.active_profile_id, DEFAULT_PROFILE_ID);
        assert!(backup_path.exists());

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn save_and_reload_roundtrip_works_with_turkish_path() {
        let temp_dir = unique_temp_dir("türkçe klasör");
        let config_path = temp_dir.join("config.json");

        let custom = Config {
            schema_version: CONFIG_SCHEMA_VERSION,
            active_profile_id: "survival-1".to_string(),
            username: "Kerno_Player".to_string(),
            ram_mb: 4096,
            game_dir: temp_dir.join("mc_data").to_string_lossy().into_owned(),
            selected_version: Some("1.21.4".to_string()),
        };

        save_config_to_path(&custom, &config_path).expect("save config");
        let loaded = load_config_from_path(&config_path, &temp_dir);
        assert_eq!(loaded, custom);

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn resolve_game_dir_supports_portable_relative_and_absolute_paths() {
        let portable_root = PathBuf::from(r"D:\Taşınabilir\Kerno");
        assert_eq!(
            resolve_game_dir_for_base("mc_data", &portable_root),
            portable_root.join("mc_data")
        );

        let explicit_abs = PathBuf::from(r"C:\Oyunlar\Özel Klasör");
        assert_eq!(
            resolve_game_dir_for_base(r"C:\Oyunlar\Özel Klasör", &portable_root),
            explicit_abs
        );
    }
}
