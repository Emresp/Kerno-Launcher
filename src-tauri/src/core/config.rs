//! `config.json` okuma/yazma, kullanıcı adı doğrulama ve bozuk dosya fallback yönetimi.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::KernoError;
use crate::models::Config;

pub const MIN_RAM_MB: u32 = 512;
pub const MAX_RAM_MB: u32 = 32_768;
pub const DEFAULT_RAM_MB: u32 = 2048;
pub const DEFAULT_USERNAME: &str = "Player";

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

pub fn default_config_for_dir(base_dir: &Path) -> Config {
    Config {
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

pub fn validate_config(config: &Config) -> Result<(), KernoError> {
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

/// Varsayılan konumdaki `config.json` dosyasını okur.
/// Dosya yoksa varsayılanı oluşturur; bozuksa `config.json.bak` yedeği alıp varsayılana döner.
pub fn load_config() -> Config {
    let base_dir = app_base_dir();
    let config_path = base_dir.join("config.json");
    load_config_from_path(&config_path, &base_dir)
}

pub fn load_config_from_path(config_path: &Path, base_dir: &Path) -> Config {
    if !config_path.exists() {
        let defaults = default_config_for_dir(base_dir);
        let _ = save_config_to_path(&defaults, config_path);
        return defaults;
    }

    match fs::read_to_string(config_path) {
        Ok(raw) => match serde_json::from_str::<Config>(&raw) {
            Ok(parsed) if validate_config(&parsed).is_ok() => parsed,
            _ => backup_and_reset(config_path, base_dir),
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
    use std::time::{SystemTime, UNIX_EPOCH};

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
    fn corrupt_config_is_backed_up_and_reset_to_defaults() {
        let temp_dir = unique_temp_dir("corrupt_şğü");
        let config_path = temp_dir.join("config.json");
        let backup_path = temp_dir.join("config.json.bak");

        fs::write(&config_path, "{ bozuk json !!!").expect("write corrupt config");

        let loaded = load_config_from_path(&config_path, &temp_dir);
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
    fn save_and_reload_roundtrip_works_with_turkish_path() {
        let temp_dir = unique_temp_dir("türkçe klasör");
        let config_path = temp_dir.join("config.json");

        let custom = Config {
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
