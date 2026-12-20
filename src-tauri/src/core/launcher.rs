//! Sürüm indirme ve çevrimdışı oyun başlatma orkestrasyonu (Faz 2 + Faz 3).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use tokio::fs;

use crate::core::{auth, config};
use crate::error::KernoError;
use crate::infra::downloader::{
    build_http_client, download_batch, download_batch_with_bytes, download_file, DownloadTask,
    MAX_CONCURRENT_DOWNLOADS,
};
use crate::infra::java::{self, JavaInstallation, ResolvedJava};
use crate::infra::mojang::{
    build_runtime_download_plan, build_version_download_tasks, fetch_java_runtime_manifest_json,
    fetch_required_java_spec_from_url, fetch_version_meta, parse_asset_index,
    parse_required_java_spec, parse_version_details, resolve_classpath_jars, resolve_native_jars,
    safe_join_relative, validate_runtime_component, RequiredJavaSpec,
};
use crate::infra::process::{extract_natives_from_jars, spawn_minecraft_process, LaunchParams};
use crate::models::{
    CreateProfileInput, GameExitEvent, GameLogEvent, JavaRuntimeProgressEvent, JavaVersionStatus,
    ManagedRuntimeInfo, Profile, ProgressEvent, UpdateProfileInput, VersionSummary,
};

/// Düşük bellekli uygulama önbelleği:
/// - Sistemde kurulu Java sürümlerini tek sefer tarar (isteğe bağlı yenileme destekli).
/// - Kerno tarafından yönetilen `mc_data/runtimes/<component>/bin/java.exe` doğrulamalarını yol bazlı önbelleğe alır.
/// - Sürüm bazlı `javaVersion` (`component` + `majorVersion`) bilgisini yalnızca seçilen tekil sürümler için tutar.
/// - Mojang sürüm manifestinden gelen URL eşleşmelerini tutar (ek manifest isteğini önler).
#[derive(Default)]
pub struct LauncherCacheState {
    java_installations: Mutex<Option<Vec<JavaInstallation>>>,
    managed_java_versions: Mutex<HashMap<PathBuf, u32>>,
    version_java_spec: Mutex<HashMap<String, RequiredJavaSpec>>,
    version_urls: Mutex<HashMap<String, String>>,
}

impl LauncherCacheState {
    pub fn cache_version_urls(&self, versions: &[VersionSummary]) {
        let mut urls = self
            .version_urls
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for v in versions {
            urls.insert(v.id.clone(), v.url.clone());
        }
    }

    pub fn get_cached_version_url(&self, version_id: &str) -> Option<String> {
        let urls = self
            .version_urls
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        urls.get(version_id).cloned()
    }

    pub fn set_cached_version_url(&self, version_id: &str, url: String) {
        let mut urls = self
            .version_urls
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        urls.insert(version_id.to_string(), url);
    }

    pub fn get_cached_version_java_spec(&self, version_id: &str) -> Option<RequiredJavaSpec> {
        let map = self
            .version_java_spec
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        map.get(version_id).cloned()
    }

    pub fn set_cached_version_java_spec(&self, version_id: &str, spec: RequiredJavaSpec) {
        let mut map = self
            .version_java_spec
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        map.insert(version_id.to_string(), spec);
    }

    pub fn set_cached_managed_java(&self, java_exe: PathBuf, major_version: u32) {
        let mut map = self
            .managed_java_versions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        map.insert(java_exe, major_version);
    }

    pub fn invalidate_managed_java_cache(&self) {
        let mut map = self
            .managed_java_versions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        map.clear();
    }

    pub fn invalidate_all_java_caches(&self) {
        {
            let mut guard = self
                .java_installations
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            *guard = None;
        }
        self.invalidate_managed_java_cache();
    }

    pub fn get_or_populate_java_with<F>(
        &self,
        force_refresh: bool,
        scanner: F,
    ) -> Vec<JavaInstallation>
    where
        F: FnOnce() -> Vec<JavaInstallation>,
    {
        if !force_refresh {
            let guard = self
                .java_installations
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(cached) = guard.as_ref() {
                return cached.clone();
            }
        }

        let scanned = scanner();
        let mut guard = self
            .java_installations
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *guard = Some(scanned.clone());
        scanned
    }

    pub async fn get_or_scan_java_installations(
        &self,
        force_refresh: bool,
    ) -> Result<Vec<JavaInstallation>, KernoError> {
        if !force_refresh {
            let guard = self
                .java_installations
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(cached) = guard.as_ref() {
                return Ok(cached.clone());
            }
        }

        let scanned = tokio::task::spawn_blocking(java::discover_all_java_installations)
            .await
            .map_err(|e| KernoError::ProcessSpawn(format!("Java tespiti başarısız: {e}")))?;

        let mut guard = self
            .java_installations
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *guard = Some(scanned.clone());
        Ok(scanned)
    }

    pub async fn get_or_probe_managed_runtime(
        &self,
        game_dir: &Path,
        component: &str,
        force_refresh: bool,
    ) -> Option<JavaInstallation> {
        let exe_path = java::managed_java_exe_path(game_dir, component).ok()?;
        if !exe_path.is_file() {
            let mut map = self
                .managed_java_versions
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            map.remove(&exe_path);
            return None;
        }

        if !force_refresh {
            let map = self
                .managed_java_versions
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(&major_version) = map.get(&exe_path) {
                return Some(JavaInstallation {
                    path: exe_path,
                    major_version,
                });
            }
        }

        let probe_path = exe_path.clone();
        let probed = tokio::task::spawn_blocking(move || java::probe_java_version(&probe_path))
            .await
            .ok()
            .flatten()?;

        self.set_cached_managed_java(exe_path.clone(), probed);
        Some(JavaInstallation {
            path: exe_path,
            major_version: probed,
        })
    }
}

static INSTALL_ACTIVE: AtomicBool = AtomicBool::new(false);
static JAVA_INSTALL_ACTIVE: AtomicBool = AtomicBool::new(false);
static GAME_RUNNING: AtomicBool = AtomicBool::new(false);

struct JavaInstallGuard;

impl JavaInstallGuard {
    fn acquire() -> Result<Self, KernoError> {
        JAVA_INSTALL_ACTIVE
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .map(|_| Self)
            .map_err(|_| KernoError::JavaInstallInProgress)
    }
}

impl Drop for JavaInstallGuard {
    fn drop(&mut self) {
        JAVA_INSTALL_ACTIVE.store(false, Ordering::SeqCst);
    }
}

struct InstallGuard;

impl InstallGuard {
    fn acquire() -> Result<Self, KernoError> {
        INSTALL_ACTIVE
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .map(|_| Self)
            .map_err(|_| KernoError::InstallInProgress)
    }
}

impl Drop for InstallGuard {
    fn drop(&mut self) {
        INSTALL_ACTIVE.store(false, Ordering::SeqCst);
    }
}

struct GameRunGuard;

impl GameRunGuard {
    fn acquire() -> Result<Self, KernoError> {
        GAME_RUNNING
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .map(|_| Self)
            .map_err(|_| KernoError::GameAlreadyRunning)
    }
}

impl Drop for GameRunGuard {
    fn drop(&mut self) {
        GAME_RUNNING.store(false, Ordering::SeqCst);
    }
}

fn validate_version_id(version_id: &str) -> Result<&str, KernoError> {
    let trimmed = version_id.trim();
    if trimmed.is_empty()
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains("..")
    {
        return Err(KernoError::VersionNotFound(version_id.to_string()));
    }
    Ok(trimmed)
}

/// `game_dir/versions` altındaki kurulu sürümleri tek sefer `std::fs::read_dir` ile tarar.
/// Yalnızca hem `<id>/<id>.jar` hem de `<id>/<id>.json` dosyaları mevcut olan klasörler geçerli sayılır.
pub fn list_installed_versions_in_dir(game_dir: &Path) -> Vec<String> {
    let versions_dir = game_dir.join("versions");
    let Ok(entries) = std::fs::read_dir(&versions_dir) else {
        return Vec::new();
    };

    let mut installed = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name_os) = path.file_name() else {
            continue;
        };
        let id = name_os.to_string_lossy();
        if id.is_empty() || id.contains('/') || id.contains('\\') || id.contains("..") {
            continue;
        }

        let jar_path = path.join(format!("{id}.jar"));
        let json_path = path.join(format!("{id}.json"));
        if jar_path.is_file() && json_path.is_file() {
            installed.push(id.into_owned());
        }
    }

    installed.sort_by(|a, b| b.cmp(a));
    installed
}

/// `config.json` içindeki `game_dir` altında kurulu sürümleri döner.
pub fn list_installed_versions() -> Vec<String> {
    let cfg = config::load_config();
    let game_dir = config::resolve_game_dir(&cfg.game_dir);
    list_installed_versions_in_dir(&game_dir)
}

/// Diskteki `versions/<id>/<id>.json` dosyasından `javaVersion` (`component` + `majorVersion`) bilgisini okur.
pub fn read_local_required_java_spec(game_dir: &Path, version_id: &str) -> Option<RequiredJavaSpec> {
    let version_json_path =
        safe_join_relative(game_dir, &format!("versions/{version_id}/{version_id}.json")).ok()?;
    let raw = std::fs::read_to_string(version_json_path).ok()?;
    parse_required_java_spec(&raw).ok()
}

/// Seçili sürümün gerektirdiği Java bileşeni ve ana sürümünü önce bellek önbelleğinden, yoksa diskten,
/// o da yoksa yalnızca o tek sürüm için resmi Mojang URL'sinden çekip önbelleğe alarak döner.
pub async fn resolve_required_java_spec_for_version(
    cache: &LauncherCacheState,
    game_dir: &Path,
    version_id: &str,
) -> Result<RequiredJavaSpec, KernoError> {
    let trimmed_id = validate_version_id(version_id)?;

    if let Some(cached_spec) = cache.get_cached_version_java_spec(trimmed_id) {
        return Ok(cached_spec);
    }

    if let Some(disk_spec) = read_local_required_java_spec(game_dir, trimmed_id) {
        cache.set_cached_version_java_spec(trimmed_id, disk_spec.clone());
        return Ok(disk_spec);
    }

    let client = build_http_client()?;
    let version_url = match cache.get_cached_version_url(trimmed_id) {
        Some(url) => url,
        None => {
            let meta = fetch_version_meta(&client, trimmed_id).await?;
            cache.set_cached_version_url(trimmed_id, meta.url.clone());
            meta.url
        }
    };

    let spec = fetch_required_java_spec_from_url(&client, &version_url).await?;
    cache.set_cached_version_java_spec(trimmed_id, spec.clone());
    Ok(spec)
}

/// Öncelikli Java çözümleme: 1. Sistem Java kurulumları, 2. `mc_data/runtimes/<component>/bin/java.exe`.
async fn resolve_java_for_spec(
    cache: &LauncherCacheState,
    game_dir: &Path,
    spec: &RequiredJavaSpec,
    force_refresh: bool,
) -> Result<ResolvedJava, KernoError> {
    let system_installs = cache.get_or_scan_java_installations(force_refresh).await?;
    let managed_install = cache
        .get_or_probe_managed_runtime(game_dir, &spec.component, force_refresh)
        .await;
    java::resolve_best_java_with_managed(
        &system_installs,
        managed_install.as_ref(),
        spec.major_version,
    )
}

/// Seçili sürüm için önbellekli sistem + yönetilen Java taraması ve sürüm gereksinimi karşılaştırması yapar.
pub async fn check_java_for_version(
    cache: &LauncherCacheState,
    version_id: &str,
    force_refresh: bool,
) -> Result<JavaVersionStatus, KernoError> {
    let trimmed_id = validate_version_id(version_id)?;
    let cfg = config::load_config();
    let game_dir = config::resolve_game_dir(&cfg.game_dir);

    let spec = resolve_required_java_spec_for_version(cache, &game_dir, trimmed_id).await?;
    let system_installations = cache.get_or_scan_java_installations(force_refresh).await?;
    let managed_installation = cache
        .get_or_probe_managed_runtime(&game_dir, &spec.component, force_refresh)
        .await;

    Ok(java::evaluate_java_status(
        trimmed_id,
        &spec,
        &system_installations,
        managed_installation.as_ref(),
    ))
}

fn calc_percent(downloaded_bytes: u64, total_bytes: u64, current_files: usize, total_files: usize) -> u8 {
    if total_bytes > 0 {
        ((downloaded_bytes.saturating_mul(100)) / total_bytes).min(100) as u8
    } else if total_files > 0 {
        ((current_files.saturating_mul(100)) / total_files).min(100) as u8
    } else {
        0
    }
}

/// Resmi Mojang Java Runtime manifestinden belirtilen bileşeni `mc_data/runtimes/<component>/` altına
/// paralel, `.part` atomik yazma ve SHA-1 bütünlük doğrulamasıyla indirir; ardından `java.exe -version` ile doğrular.
pub async fn install_java_runtime<F>(
    cache: &LauncherCacheState,
    component: &str,
    on_progress: F,
) -> Result<ManagedRuntimeInfo, KernoError>
where
    F: Fn(JavaRuntimeProgressEvent) + Send + Sync + 'static,
{
    let _guard = JavaInstallGuard::acquire()?;
    let valid_component = validate_runtime_component(component)?.to_string();

    let cfg = config::load_config();
    let game_dir = config::resolve_game_dir(&cfg.game_dir);
    let runtime_dir = safe_join_relative(&game_dir, &format!("runtimes/{valid_component}"))?;
    let client = build_http_client()?;

    let progress_cb = Arc::new(on_progress);
    progress_cb(JavaRuntimeProgressEvent {
        component: valid_component.clone(),
        stage: "manifest".to_string(),
        current_files: 0,
        total_files: 0,
        downloaded_bytes: 0,
        total_bytes: 0,
        percent: 0,
        file_name: format!("{valid_component} manifesti alınıyor..."),
    });

    let manifest_json = fetch_java_runtime_manifest_json(&client, &valid_component).await?;
    let plan = build_runtime_download_plan(&runtime_dir, &manifest_json)?;
    let total_files = plan.files.len();
    let total_bytes = plan.total_bytes;

    fs::create_dir_all(&runtime_dir)
        .await
        .map_err(|e| KernoError::Io(format!("{}: {e}", runtime_dir.display())))?;
    for dir_path in &plan.directories {
        fs::create_dir_all(dir_path)
            .await
            .map_err(|e| KernoError::Io(format!("{}: {e}", dir_path.display())))?;
    }

    progress_cb(JavaRuntimeProgressEvent {
        component: valid_component.clone(),
        stage: "downloading".to_string(),
        current_files: 0,
        total_files,
        downloaded_bytes: 0,
        total_bytes,
        percent: 0,
        file_name: format!("{total_files} dosya indiriliyor / doğrulanıyor..."),
    });

    let dl_cb = progress_cb.clone();
    let comp_for_cb = valid_component.clone();
    download_batch_with_bytes(client, plan.files, MAX_CONCURRENT_DOWNLOADS, move |p| {
        let percent = calc_percent(p.downloaded_bytes, p.total_bytes, p.current_files, p.total_files);
        dl_cb(JavaRuntimeProgressEvent {
            component: comp_for_cb.clone(),
            stage: "downloading".to_string(),
            current_files: p.current_files,
            total_files: p.total_files,
            downloaded_bytes: p.downloaded_bytes,
            total_bytes: p.total_bytes,
            percent,
            file_name: p.file_name,
        });
    })
    .await?;

    progress_cb(JavaRuntimeProgressEvent {
        component: valid_component.clone(),
        stage: "verifying".to_string(),
        current_files: total_files,
        total_files,
        downloaded_bytes: total_bytes,
        total_bytes,
        percent: 99,
        file_name: format!("bin/{} -version doğrulanıyor...", java::java_executable_name()),
    });

    let verify_game_dir = game_dir.clone();
    let verify_component = valid_component.clone();
    let verified = tokio::task::spawn_blocking(move || {
        java::probe_managed_runtime(&verify_game_dir, &verify_component)
    })
    .await
    .map_err(|e| KernoError::RuntimeVerificationFailed(e.to_string()))?
    .ok_or_else(|| {
        KernoError::RuntimeVerificationFailed(format!(
            "mc_data/runtimes/{valid_component}/bin/{} çalıştırılamadı veya sürüm okunamadı.",
            java::java_executable_name()
        ))
    })?;

    cache.set_cached_managed_java(verified.path.clone(), verified.major_version);

    let size_dir = runtime_dir.clone();
    let size_bytes = tokio::task::spawn_blocking(move || java::directory_size_bytes(&size_dir))
        .await
        .unwrap_or(total_bytes);

    progress_cb(JavaRuntimeProgressEvent {
        component: valid_component.clone(),
        stage: "done".to_string(),
        current_files: total_files,
        total_files,
        downloaded_bytes: total_bytes,
        total_bytes,
        percent: 100,
        file_name: format!("Java {} ({valid_component}) kuruldu ve doğrulandı", verified.major_version),
    });

    Ok(ManagedRuntimeInfo {
        component: valid_component,
        major_version: Some(verified.major_version),
        size_bytes,
        valid: true,
        java_path: verified.path.to_string_lossy().into_owned(),
    })
}

/// `mc_data/runtimes/` altındaki yönetilen Java runtime kurulumlarını listeler.
pub async fn list_managed_runtimes() -> Result<Vec<ManagedRuntimeInfo>, KernoError> {
    let cfg = config::load_config();
    let game_dir = config::resolve_game_dir(&cfg.game_dir);

    tokio::task::spawn_blocking(move || java::list_managed_runtimes_in_dir(&game_dir))
        .await
        .map_err(|e| KernoError::Io(format!("Yönetilen Java sürümleri listelenemedi: {e}")))
}

/// Yalnızca `mc_data/runtimes/<component>` klasörünü oyun çalışmıyorken güvenli şekilde siler ve Java önbelleğini yeniler.
pub async fn delete_managed_runtime(
    cache: &LauncherCacheState,
    component: &str,
) -> Result<(), KernoError> {
    if GAME_RUNNING.load(Ordering::SeqCst) {
        return Err(KernoError::CannotDeleteWhileGameRunning);
    }
    if JAVA_INSTALL_ACTIVE.load(Ordering::SeqCst) {
        return Err(KernoError::JavaInstallInProgress);
    }

    let valid_component = validate_runtime_component(component)?.to_string();
    let cfg = config::load_config();
    let game_dir = config::resolve_game_dir(&cfg.game_dir);

    tokio::task::spawn_blocking(move || {
        java::delete_managed_runtime_in_dir(&game_dir, &valid_component)
    })
    .await
    .map_err(|e| KernoError::Io(format!("Java runtime silinemedi: {e}")))??;

    cache.invalidate_managed_java_cache();
    Ok(())
}

fn open_directory_in_file_manager(dir: &Path) -> Result<(), KernoError> {
    std::fs::create_dir_all(dir).map_err(|e| KernoError::Io(e.to_string()))?;

    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(dir)
            .spawn()
            .map_err(|e| KernoError::Io(format!("Dosya gezgini açılamadı: {e}")))?;
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(dir)
            .spawn()
            .map_err(|e| KernoError::Io(format!("Klasör açılamadı: {e}")))?;
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        Command::new("xdg-open")
            .arg(dir)
            .spawn()
            .map_err(|e| KernoError::Io(format!("Klasör açılamadı: {e}")))?;
    }

    Ok(())
}

/// `config.json` içindeki `game_dir` klasörünü (yoksa oluşturarak) sistem dosya gezgininde açar.
pub fn open_game_dir() -> Result<(), KernoError> {
    let cfg = config::load_config();
    if cfg.game_dir.trim().is_empty() {
        return Err(KernoError::InvalidGameDir);
    }

    let game_dir = config::resolve_game_dir(&cfg.game_dir);
    open_directory_in_file_manager(&game_dir)
}

fn validate_profile_name(raw_name: &str) -> Result<String, KernoError> {
    let trimmed = raw_name.trim();
    let char_count = trimmed.chars().count();
    if char_count == 0 || char_count > config::MAX_PROFILE_NAME_LEN {
        return Err(KernoError::InvalidProfileName);
    }
    Ok(trimmed.to_string())
}

fn validate_optional_profile_version(
    version_id: &Option<String>,
) -> Result<Option<String>, KernoError> {
    match version_id {
        None => Ok(None),
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else {
                Ok(Some(validate_version_id(trimmed)?.to_string()))
            }
        }
    }
}

fn validate_optional_memory_mb(memory_mb: Option<u32>) -> Result<Option<u32>, KernoError> {
    if let Some(mb) = memory_mb {
        if !(config::MIN_RAM_MB..=config::MAX_RAM_MB).contains(&mb) {
            return Err(KernoError::InvalidRam(mb));
        }
    }
    Ok(memory_mb)
}

/// `game_dir/instances/<profile_id>` yolunu sıkı yol güvenliği doğrulamasıyla döner.
pub fn profile_dir_in_dir(game_dir: &Path, profile_id: &str) -> Result<PathBuf, KernoError> {
    let valid_id = config::validate_profile_id(profile_id)?;
    let instances_root = game_dir.join("instances");
    let target = safe_join_relative(game_dir, &format!("instances/{valid_id}"))?;
    if target.parent() != Some(instances_root.as_path()) {
        return Err(KernoError::InvalidProfileId(profile_id.to_string()));
    }
    Ok(target)
}

fn read_profile_from_dir(profile_dir: &Path, expected_id: &str) -> Option<Profile> {
    let profile_path = profile_dir.join("profile.json");
    let raw = std::fs::read_to_string(&profile_path).ok()?;
    let mut profile = serde_json::from_str::<Profile>(&raw).ok()?;
    if profile.id != expected_id {
        profile.id = expected_id.to_string();
    }
    if profile.name.trim().is_empty() {
        return None;
    }
    Some(profile)
}

/// `game_dir/instances/` altındaki tüm geçerli profilleri listeler.
/// Hiç profil yoksa `cfg` verilerini koruyarak `"Varsayılan"` profilini otomatik oluşturur.
pub fn list_profiles_in_dir(
    game_dir: &Path,
    cfg: &crate::models::Config,
) -> Result<Vec<Profile>, KernoError> {
    config::ensure_default_profile_for_config(game_dir, cfg)?;

    let instances_dir = game_dir.join("instances");
    let entries = std::fs::read_dir(&instances_dir)
        .map_err(|e| KernoError::Io(format!("{}: {e}", instances_dir.display())))?;

    let mut profiles = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name_os) = path.file_name() else {
            continue;
        };
        let folder_name = name_os.to_string_lossy();
        let Ok(valid_id) = config::validate_profile_id(&folder_name) else {
            continue;
        };
        if let Some(profile) = read_profile_from_dir(&path, valid_id) {
            profiles.push(profile);
        }
    }

    profiles.sort_by(|a, b| a.created_at.cmp(&b.created_at).then_with(|| a.id.cmp(&b.id)));
    Ok(profiles)
}

/// `config.json` içindeki `game_dir` altındaki profilleri listeler ve `active_profile_id` tutarlılığını korur.
pub fn list_profiles() -> Result<Vec<Profile>, KernoError> {
    let mut cfg = config::load_config();
    let game_dir = config::resolve_game_dir(&cfg.game_dir);
    let profiles = list_profiles_in_dir(&game_dir, &cfg)?;

    if !profiles.iter().any(|p| p.id == cfg.active_profile_id) {
        if let Some(first) = profiles.first() {
            cfg.active_profile_id = first.id.clone();
            if cfg.selected_version.is_none() {
                cfg.selected_version = first.version_id.clone();
            }
            let _ = config::save_config(&cfg);
        }
    }

    Ok(profiles)
}

/// `game_dir/instances/<slug>/profile.json` altında yeni bir izole profil oluşturur.
pub fn create_profile_in_dir(
    game_dir: &Path,
    input: &CreateProfileInput,
) -> Result<Profile, KernoError> {
    let name = validate_profile_name(&input.name)?;
    let version_id = validate_optional_profile_version(&input.version_id)?;
    let memory_mb = validate_optional_memory_mb(input.memory_mb)?;

    let base_slug = config::slugify_profile_name(&name);
    let instances_dir = game_dir.join("instances");
    std::fs::create_dir_all(&instances_dir)
        .map_err(|e| KernoError::Io(format!("{}: {e}", instances_dir.display())))?;

    let mut chosen_id = base_slug.clone();
    let mut suffix = 2u32;
    while instances_dir.join(&chosen_id).exists() {
        chosen_id = format!("{base_slug}-{suffix}");
        suffix += 1;
        if suffix > 9_999 {
            return Err(KernoError::Io(
                "Benzersiz profil klasörü adı üretilemedi.".to_string(),
            ));
        }
    }

    let profile_dir = profile_dir_in_dir(game_dir, &chosen_id)?;
    let profile = Profile {
        id: chosen_id,
        name,
        version_id,
        memory_mb,
        created_at: config::now_unix_secs(),
    };

    config::write_profile_json_atomic(&profile_dir.join("profile.json"), &profile)?;
    Ok(profile)
}

pub fn create_profile(input: &CreateProfileInput) -> Result<Profile, KernoError> {
    let cfg = config::load_config();
    let game_dir = config::resolve_game_dir(&cfg.game_dir);
    config::ensure_default_profile_for_config(&game_dir, &cfg)?;
    create_profile_in_dir(&game_dir, input)
}

/// Mevcut profilin adını, sürümünü veya RAM limitini günceller.
pub fn update_profile_in_dir(
    game_dir: &Path,
    input: &UpdateProfileInput,
) -> Result<Profile, KernoError> {
    let valid_id = config::validate_profile_id(&input.id)?;
    let profile_dir = profile_dir_in_dir(game_dir, valid_id)?;
    let profile_path = profile_dir.join("profile.json");

    let existing = read_profile_from_dir(&profile_dir, valid_id)
        .ok_or_else(|| KernoError::ProfileNotFound(valid_id.to_string()))?;

    let name = validate_profile_name(&input.name)?;
    let version_id = validate_optional_profile_version(&input.version_id)?;
    let memory_mb = validate_optional_memory_mb(input.memory_mb)?;

    let updated = Profile {
        id: existing.id,
        name,
        version_id,
        memory_mb,
        created_at: existing.created_at,
    };

    config::write_profile_json_atomic(&profile_path, &updated)?;
    Ok(updated)
}

pub fn update_profile(input: &UpdateProfileInput) -> Result<Profile, KernoError> {
    let mut cfg = config::load_config();
    let game_dir = config::resolve_game_dir(&cfg.game_dir);
    let updated = update_profile_in_dir(&game_dir, input)?;

    if cfg.active_profile_id == updated.id && cfg.selected_version != updated.version_id {
        cfg.selected_version = updated.version_id.clone();
        let _ = config::save_config(&cfg);
    }

    Ok(updated)
}

/// `game_dir/instances/<profile_id>` klasörünü son profil koruması ve sıkı üst dizin doğrulamasıyla siler.
pub fn delete_profile_in_dir(
    game_dir: &Path,
    cfg: &crate::models::Config,
    profile_id: &str,
) -> Result<Vec<Profile>, KernoError> {
    let valid_id = config::validate_profile_id(profile_id)?;
    let profiles = list_profiles_in_dir(game_dir, cfg)?;

    if !profiles.iter().any(|p| p.id == valid_id) {
        return Err(KernoError::ProfileNotFound(valid_id.to_string()));
    }
    if profiles.len() <= 1 {
        return Err(KernoError::CannotDeleteLastProfile);
    }

    let instances_root = game_dir.join("instances");
    let target_dir = profile_dir_in_dir(game_dir, valid_id)?;
    if !target_dir.is_dir() {
        return Err(KernoError::ProfileNotFound(valid_id.to_string()));
    }

    let canonical_root = std::fs::canonicalize(&instances_root)
        .map_err(|e| KernoError::Io(format!("{}: {e}", instances_root.display())))?;
    let canonical_target = std::fs::canonicalize(&target_dir)
        .map_err(|e| KernoError::Io(format!("{}: {e}", target_dir.display())))?;

    if canonical_target.parent() != Some(canonical_root.as_path()) {
        return Err(KernoError::InvalidProfileId(profile_id.to_string()));
    }

    std::fs::remove_dir_all(&canonical_target)
        .map_err(|e| KernoError::Io(format!("{}: {e}", canonical_target.display())))?;

    let remaining: Vec<Profile> = profiles
        .into_iter()
        .filter(|p| p.id != valid_id)
        .collect();
    Ok(remaining)
}

pub fn delete_profile(profile_id: &str) -> Result<(), KernoError> {
    if GAME_RUNNING.load(Ordering::SeqCst) {
        return Err(KernoError::CannotDeleteProfileWhileGameRunning);
    }

    let mut cfg = config::load_config();
    let game_dir = config::resolve_game_dir(&cfg.game_dir);
    let remaining = delete_profile_in_dir(&game_dir, &cfg, profile_id)?;

    if cfg.active_profile_id == profile_id {
        if let Some(next_active) = remaining.first() {
            cfg.active_profile_id = next_active.id.clone();
            cfg.selected_version = next_active.version_id.clone();
            config::save_config(&cfg)?;
        }
    }

    Ok(())
}

/// Seçili profilin izole klasörünü (`mc_data/instances/<profile_id>/`) dosya gezgininde açar.
pub fn open_profile_dir(profile_id: &str) -> Result<(), KernoError> {
    let valid_id = config::validate_profile_id(profile_id)?;
    let cfg = config::load_config();
    if cfg.game_dir.trim().is_empty() {
        return Err(KernoError::InvalidGameDir);
    }
    let game_dir = config::resolve_game_dir(&cfg.game_dir);
    let profile_dir = profile_dir_in_dir(&game_dir, valid_id)?;
    if !profile_dir.join("profile.json").is_file() {
        return Err(KernoError::ProfileNotFound(valid_id.to_string()));
    }
    open_directory_in_file_manager(&profile_dir)
}

/// Seçilen Minecraft sürümünün manifest, istemci `.jar`, kütüphane, native `.jar` ve asset dosyalarını
/// izole `game_dir` altına paralel, atomik (`.part`) ve SHA-1 doğrulamalı olarak indirir.
pub async fn install_version<F>(version_id: &str, on_progress: F) -> Result<(), KernoError>
where
    F: Fn(ProgressEvent) + Send + Sync + 'static,
{
    let _guard = InstallGuard::acquire()?;
    let trimmed_id = validate_version_id(version_id)?;

    let cfg = config::load_config();
    let game_dir = config::resolve_game_dir(&cfg.game_dir);
    let client = build_http_client()?;

    // 1. Sürüm detay JSON'unu indir ve kaydet (`versions/<id>/<id>.json`)
    on_progress(ProgressEvent {
        stage: "manifest".to_string(),
        current: 0,
        total: 2,
        file_name: format!("{trimmed_id}.json"),
    });

    let version_meta = fetch_version_meta(&client, trimmed_id).await?;
    let version_json_rel = format!("versions/{}/{}.json", version_meta.id, version_meta.id);
    let version_json_path = safe_join_relative(&game_dir, &version_json_rel)?;

    let version_json_task = DownloadTask {
        url: version_meta.url,
        dest_path: version_json_path.clone(),
        expected_sha1: version_meta.sha1,
        stage: "manifest".to_string(),
        display_name: format!("{}.json", version_meta.id),
    };
    download_file(&client, &version_json_task).await?;

    let version_json_raw = fs::read_to_string(&version_json_path)
        .await
        .map_err(|e| KernoError::Io(format!("{}: {e}", version_json_path.display())))?;
    let version_details = parse_version_details(&version_json_raw)?;

    // 2. Asset indeksi JSON'unu indir ve kaydet (`assets/indexes/<asset_index.id>.json`)
    let asset_index_file_name = format!("{}.json", version_details.asset_index.id);
    on_progress(ProgressEvent {
        stage: "manifest".to_string(),
        current: 1,
        total: 2,
        file_name: asset_index_file_name.clone(),
    });

    let asset_index_rel = format!("assets/indexes/{asset_index_file_name}");
    let asset_index_path = safe_join_relative(&game_dir, &asset_index_rel)?;

    let asset_index_task = DownloadTask {
        url: version_details.asset_index.url.clone(),
        dest_path: asset_index_path.clone(),
        expected_sha1: Some(version_details.asset_index.sha1.clone()),
        stage: "manifest".to_string(),
        display_name: asset_index_file_name.clone(),
    };
    download_file(&client, &asset_index_task).await?;

    let asset_index_raw = fs::read_to_string(&asset_index_path)
        .await
        .map_err(|e| KernoError::Io(format!("{}: {e}", asset_index_path.display())))?;
    let asset_index = parse_asset_index(&asset_index_raw)?;

    // 3. İstemci `.jar`, kütüphaneler, native `.jar` ve asset görev listesini oluştur ve paralel indir
    let tasks = build_version_download_tasks(&game_dir, &version_details, &asset_index)?;
    let total_files = tasks.len();

    on_progress(ProgressEvent {
        stage: "client".to_string(),
        current: 0,
        total: total_files,
        file_name: format!("{total_files} dosya doğrulanıyor / indiriliyor..."),
    });

    let progress_cb = Arc::new(on_progress);
    let batch_cb = progress_cb.clone();
    download_batch(client, tasks, MAX_CONCURRENT_DOWNLOADS, move |ev| {
        batch_cb(ev);
    })
    .await?;

    progress_cb(ProgressEvent {
        stage: "done".to_string(),
        current: total_files,
        total: total_files,
        file_name: format!("{} dosyaları doğrulandı ve hazır", version_details.id),
    });

    Ok(())
}

/// Yerel izole dizinde sürümün çalıştırmak için gereken temel dosyalarının hazır olup olmadığını kontrol eder.
/// Tüm dosyalar mevcutsa çevrimdışı (internetsiz) başlatmaya olanak tanır.
async fn is_version_locally_ready(game_dir: &Path, version_id: &str) -> bool {
    let Ok(version_json_path) =
        safe_join_relative(game_dir, &format!("versions/{version_id}/{version_id}.json"))
    else {
        return false;
    };

    let Ok(raw_json) = fs::read_to_string(&version_json_path).await else {
        return false;
    };
    let Ok(details) = parse_version_details(&raw_json) else {
        return false;
    };

    let Ok(asset_index_path) = safe_join_relative(
        game_dir,
        &format!("assets/indexes/{}.json", details.asset_index.id),
    ) else {
        return false;
    };
    if !asset_index_path.is_file() {
        return false;
    }

    let Ok(classpath_jars) = resolve_classpath_jars(game_dir, &details) else {
        return false;
    };
    if !classpath_jars.iter().all(|p| p.is_file()) {
        return false;
    }

    let Ok(native_jars) = resolve_native_jars(game_dir, &details) else {
        return false;
    };
    if !native_jars.iter().all(|p| p.is_file()) {
        return false;
    }

    true
}

/// Eksik dosya varsa önce kurulumu tamamlar; ardından öncelikli Java kontrolü (Sistem -> Kerno),
/// native `.dll` çıkarma, Offline UUID v3 üretimi, izole profil `--gameDir` yönlendirmesi ve canlı log akışıyla
/// Minecraft sürecini güvenli şekilde başlatır.
/// Uygun Java yoksa sessizce Java indirmez; açık Türkçe hata döner.
pub async fn launch_game<FProgress, FLog, FExit>(
    cache: &LauncherCacheState,
    version_id: &str,
    profile_id: Option<&str>,
    on_progress: FProgress,
    on_log: FLog,
    on_exit: FExit,
) -> Result<(), KernoError>
where
    FProgress: Fn(ProgressEvent) + Send + Sync + 'static,
    FLog: Fn(GameLogEvent) + Send + Sync + 'static,
    FExit: FnOnce(GameExitEvent) + Send + 'static,
{
    let game_guard = GameRunGuard::acquire()?;
    let trimmed_id = validate_version_id(version_id)?.to_string();

    // 1. Ayarları, kullanıcı adını ve aktif izole profili doğrula; standart Offline UUID v3 üret
    let cfg = config::load_config();
    config::validate_config(&cfg)?;
    let offline_uuid = auth::generate_offline_uuid(&cfg.username)?;
    let shared_game_dir = config::resolve_game_dir(&cfg.game_dir);

    let profiles = list_profiles_in_dir(&shared_game_dir, &cfg)?;
    let active_profile = if let Some(requested_id) = profile_id {
        let valid_id = config::validate_profile_id(requested_id)?;
        profiles
            .into_iter()
            .find(|p| p.id == valid_id)
            .ok_or_else(|| KernoError::ProfileNotFound(valid_id.to_string()))?
    } else {
        profiles
            .iter()
            .find(|p| p.id == cfg.active_profile_id)
            .cloned()
            .or_else(|| profiles.into_iter().next())
            .ok_or_else(|| KernoError::ProfileNotFound(cfg.active_profile_id.clone()))?
    };

    let effective_ram_mb = active_profile.memory_mb.unwrap_or(cfg.ram_mb);
    if !(config::MIN_RAM_MB..=config::MAX_RAM_MB).contains(&effective_ram_mb) {
        return Err(KernoError::InvalidRam(effective_ram_mb));
    }

    let instance_dir = profile_dir_in_dir(&shared_game_dir, &active_profile.id)?;
    fs::create_dir_all(&instance_dir)
        .await
        .map_err(|e| KernoError::Io(format!("{}: {e}", instance_dir.display())))?;

    // 2. Başlatma öncesi proaktif Java kontrolü (Java eksikse boşuna oyun dosyası indirmeden net uyarı ver)
    if let Ok(pre_spec) =
        resolve_required_java_spec_for_version(cache, &shared_game_dir, &trimmed_id).await
    {
        resolve_java_for_spec(cache, &shared_game_dir, &pre_spec, false).await?;
    }

    // 3. Eksik dosya varsa önce Faz 2 indirme/doğrulama akışını çalıştır (ortak mc_data/ kökünde)
    if !is_version_locally_ready(&shared_game_dir, &trimmed_id).await {
        install_version(&trimmed_id, on_progress).await?;
    }

    // 4. Sürüm detay JSON'unu oku ve öncelikli Java (Sistem -> Kerno) çözümlemesini doğrula
    let version_json_path = safe_join_relative(
        &shared_game_dir,
        &format!("versions/{trimmed_id}/{trimmed_id}.json"),
    )?;
    let raw_json = fs::read_to_string(&version_json_path)
        .await
        .map_err(|e| KernoError::Io(format!("{}: {e}", version_json_path.display())))?;
    let details = parse_version_details(&raw_json)?;

    let required_spec = details.required_java_spec();
    cache.set_cached_version_java_spec(&trimmed_id, required_spec.clone());
    let resolved_java =
        resolve_java_for_spec(cache, &shared_game_dir, &required_spec, false).await?;
    let java_install = resolved_java.installation;
    let java_source_label = if resolved_java.source == "managed" {
        "Kerno"
    } else {
        "Sistem"
    };

    // 5. Native `.dll` dosyalarını Zip Slip korumasıyla paylaşılan `versions/<id>/natives` altına çıkar
    let natives_dir =
        safe_join_relative(&shared_game_dir, &format!("versions/{trimmed_id}/natives"))?;
    let native_jars = resolve_native_jars(&shared_game_dir, &details)?;
    let natives_dir_clone = natives_dir.clone();
    let extracted_count = tokio::task::spawn_blocking(move || {
        extract_natives_from_jars(&native_jars, &natives_dir_clone)
    })
    .await
    .map_err(|e| KernoError::NativeExtract(e.to_string()))??;

    // 6. Paylaşılan classpath/assets + izole profil `--gameDir` ile LaunchParams hazırla
    let classpath_jars = resolve_classpath_jars(&shared_game_dir, &details)?;
    let assets_dir = shared_game_dir.join("assets");

    let launch_params = LaunchParams {
        java_path: java_install.path.clone(),
        ram_mb: effective_ram_mb,
        natives_dir,
        classpath_jars,
        main_class: details.main_class.clone(),
        username: cfg.username.clone(),
        uuid: offline_uuid,
        version_id: details.id.clone(),
        game_dir: instance_dir.clone(),
        assets_dir,
        asset_index_id: details.asset_index.id.clone(),
    };

    on_log(GameLogEvent {
        level: "stdout".to_string(),
        line: format!(
            "[Kerno] Minecraft {} başlatılıyor | Profil: {} ({}) | Java {} [{}] ({}) | RAM: {} MB | Native: {} dosya",
            details.id,
            active_profile.name,
            active_profile.id,
            java_install.major_version,
            java_source_label,
            java_install.path.display(),
            effective_ram_mb,
            extracted_count
        ),
    });

    // 7. Alt süreci başlat; `game_guard` oyun kapandığında serbest bırakılır
    spawn_minecraft_process(&launch_params, on_log, move |exit_event| {
        drop(game_guard);
        on_exit(exit_event);
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::AtomicUsize;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("kerno_launcher_test_{label}_{nanos}"));
        std::fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn list_installed_versions_detects_only_complete_versions_with_turkish_path() {
        let temp_dir = unique_temp_dir("kurulu_şğü");
        // versions klasörü yokken boş dönmeli
        assert!(list_installed_versions_in_dir(&temp_dir).is_empty());

        let versions_dir = temp_dir.join("versions");
        // Geçerli kurulum 1: 1.21.4
        let v21 = versions_dir.join("1.21.4");
        std::fs::create_dir_all(&v21).expect("create 1.21.4");
        std::fs::write(v21.join("1.21.4.jar"), b"jar").expect("write jar");
        std::fs::write(v21.join("1.21.4.json"), r#"{"id":"1.21.4"}"#).expect("write json");

        // Geçerli kurulum 2: 1.20.4
        let v20 = versions_dir.join("1.20.4");
        std::fs::create_dir_all(&v20).expect("create 1.20.4");
        std::fs::write(v20.join("1.20.4.jar"), b"jar").expect("write jar");
        std::fs::write(v20.join("1.20.4.json"), r#"{"id":"1.20.4"}"#).expect("write json");

        // Eksik kurulum (sadece json var, jar yok)
        let missing_jar = versions_dir.join("1.19.4");
        std::fs::create_dir_all(&missing_jar).expect("create 1.19.4");
        std::fs::write(missing_jar.join("1.19.4.json"), r#"{"id":"1.19.4"}"#).expect("write json");

        // Eksik kurulum (sadece jar var, json yok)
        let missing_json = versions_dir.join("1.18.2");
        std::fs::create_dir_all(&missing_json).expect("create 1.18.2");
        std::fs::write(missing_json.join("1.18.2.jar"), b"jar").expect("write jar");

        // Klasör olmayan normal dosya göz ardı edilmeli
        std::fs::write(versions_dir.join("README.txt"), "ignore").expect("write file");

        let found = list_installed_versions_in_dir(&temp_dir);
        assert_eq!(found, vec!["1.21.4".to_string(), "1.20.4".to_string()]);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn java_cache_scans_once_and_supports_force_refresh() {
        let cache = LauncherCacheState::default();
        let scan_count = AtomicUsize::new(0);

        let first = cache.get_or_populate_java_with(false, || {
            scan_count.fetch_add(1, Ordering::SeqCst);
            vec![JavaInstallation {
                path: PathBuf::from(r"C:\Java\jdk-21\bin\java.exe"),
                major_version: 21,
            }]
        });
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].major_version, 21);
        assert_eq!(scan_count.load(Ordering::SeqCst), 1);

        // İkinci çağrı önbellekten dönmeli (scanner çalışmamalı)
        let second = cache.get_or_populate_java_with(false, || {
            scan_count.fetch_add(1, Ordering::SeqCst);
            Vec::new()
        });
        assert_eq!(second.len(), 1);
        assert_eq!(scan_count.load(Ordering::SeqCst), 1);

        // force_refresh=true ile yeniden taramalı ve önbelleği güncellemeli
        let refreshed = cache.get_or_populate_java_with(true, || {
            scan_count.fetch_add(1, Ordering::SeqCst);
            vec![JavaInstallation {
                path: PathBuf::from(r"C:\Java\jdk-25\bin\java.exe"),
                major_version: 25,
            }]
        });
        assert_eq!(refreshed.len(), 1);
        assert_eq!(refreshed[0].major_version, 25);
        assert_eq!(scan_count.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn resolve_required_java_reads_disk_first_and_caches_in_memory() {
        let temp_dir = unique_temp_dir("java_disk_cache");
        let v_dir = temp_dir.join("versions").join("26.4.1");
        std::fs::create_dir_all(&v_dir).expect("create version dir");
        let json_path = v_dir.join("26.4.1.json");
        std::fs::write(
            &json_path,
            r#"{ "id": "26.4.1", "javaVersion": { "component": "java-runtime-epsilon", "majorVersion": 25 } }"#,
        )
        .expect("write version json");

        let cache = LauncherCacheState::default();

        // 1. Diskteki JSON'dan okumalı (ağ çağrısı olmadan)
        let first = resolve_required_java_spec_for_version(&cache, &temp_dir, "26.4.1")
            .await
            .expect("disk read");
        assert_eq!(first.major_version, 25);
        assert_eq!(first.component, "java-runtime-epsilon");

        // 2. Diskten silinse bile bellek içi HashMap önbelleğinden dönmeli
        std::fs::remove_file(&json_path).expect("remove json");
        let second = resolve_required_java_spec_for_version(&cache, &temp_dir, "26.4.1")
            .await
            .expect("cache hit");
        assert_eq!(second, first);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn profile_crud_path_security_and_last_profile_protection_work() {
        let temp_dir = unique_temp_dir("profiller_şğü");
        let cfg = config::default_config_for_dir(&temp_dir);

        // 1. İlk listelemede otomatik Varsayılan profil oluşturulmalı
        let initial = list_profiles_in_dir(&temp_dir, &cfg).expect("list initial");
        assert_eq!(initial.len(), 1);
        assert_eq!(initial[0].id, crate::models::DEFAULT_PROFILE_ID);
        assert_eq!(initial[0].name, crate::models::DEFAULT_PROFILE_NAME);

        // 2. Son profil silinememeli
        let err = delete_profile_in_dir(&temp_dir, &cfg, &initial[0].id)
            .expect_err("son profil silinmemeliydi");
        assert!(matches!(err, KernoError::CannotDeleteLastProfile));

        // 3. Yol kaçışı (..) ve mutlak yol girişimleri kesinlikle reddedilmeli
        for unsafe_id in ["..", "../versions", "a/b", r"a\b", r"C:\Windows", ".hidden"] {
            assert!(
                profile_dir_in_dir(&temp_dir, unsafe_id).is_err(),
                "güvensiz profil kimliği reddedilmeliydi: {unsafe_id}"
            );
            assert!(
                delete_profile_in_dir(&temp_dir, &cfg, unsafe_id).is_err(),
                "güvensiz profil silme reddedilmeliydi: {unsafe_id}"
            );
        }

        // 4. Yeni profil oluşturma + çakışan isimde benzersiz slug üretimi
        let p1 = create_profile_in_dir(
            &temp_dir,
            &CreateProfileInput {
                name: "Survival 1.21".to_string(),
                version_id: Some("1.21.4".to_string()),
                memory_mb: Some(6144),
            },
        )
        .expect("create p1");
        assert_eq!(p1.id, "survival-1-21");
        assert_eq!(p1.memory_mb, Some(6144));
        assert!(temp_dir
            .join("instances")
            .join(&p1.id)
            .join("profile.json")
            .is_file());

        let p2 = create_profile_in_dir(
            &temp_dir,
            &CreateProfileInput {
                name: "Survival 1.21".to_string(),
                version_id: Some("1.20.4".to_string()),
                memory_mb: None,
            },
        )
        .expect("create p2");
        assert_eq!(p2.id, "survival-1-21-2");

        // 5. Güncelleme testi (created_at korunmalı)
        let updated = update_profile_in_dir(
            &temp_dir,
            &UpdateProfileInput {
                id: p1.id.clone(),
                name: "Survival Güncel".to_string(),
                version_id: Some("1.21.5".to_string()),
                memory_mb: Some(8192),
            },
        )
        .expect("update p1");
        assert_eq!(updated.name, "Survival Güncel");
        assert_eq!(updated.version_id.as_deref(), Some("1.21.5"));
        assert_eq!(updated.memory_mb, Some(8192));
        assert_eq!(updated.created_at, p1.created_at);

        // 6. Birden fazla profil varken güvenli silme yalnızca hedef profil klasörünü kaldırmalı
        let remaining = delete_profile_in_dir(&temp_dir, &cfg, &p2.id).expect("delete p2");
        assert_eq!(remaining.len(), 2);
        assert!(!temp_dir.join("instances").join(&p2.id).exists());
        assert!(temp_dir.join("instances").join(&p1.id).is_dir());

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
