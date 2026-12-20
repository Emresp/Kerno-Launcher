//! Sürüm indirme ve çevrimdışı oyun başlatma orkestrasyonu (Faz 2 + Faz 3).

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tokio::fs;

use crate::core::{auth, config};
use crate::error::KernoError;
use crate::infra::downloader::{
    build_http_client, download_batch, download_file, DownloadTask, MAX_CONCURRENT_DOWNLOADS,
};
use crate::infra::java;
use crate::infra::mojang::{
    build_version_download_tasks, fetch_version_meta, parse_asset_index, parse_version_details,
    resolve_classpath_jars, resolve_native_jars, safe_join_relative,
};
use crate::infra::process::{extract_natives_from_jars, spawn_minecraft_process, LaunchParams};
use crate::models::{GameExitEvent, GameLogEvent, ProgressEvent};

static INSTALL_ACTIVE: AtomicBool = AtomicBool::new(false);
static GAME_RUNNING: AtomicBool = AtomicBool::new(false);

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

/// Eksik dosya varsa önce kurulumu tamamlar; ardından Java kontrolü, native `.dll` çıkarma,
/// Offline UUID v3 üretimi ve canlı log akışıyla Minecraft sürecini güvenli şekilde başlatır.
pub async fn launch_game<FProgress, FLog, FExit>(
    version_id: &str,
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

    // 1. Ayarları ve kullanıcı adını doğrula; standart Offline UUID v3 üret
    let cfg = config::load_config();
    config::validate_config(&cfg)?;
    let offline_uuid = auth::generate_offline_uuid(&cfg.username)?;
    let game_dir = config::resolve_game_dir(&cfg.game_dir);

    // 2. Eksik dosya varsa önce Faz 2 indirme/doğrulama akışını çalıştır
    if !is_version_locally_ready(&game_dir, &trimmed_id).await {
        install_version(&trimmed_id, on_progress).await?;
    }

    // 3. Sürüm detay JSON'unu oku ve gereken Java sürümünü belirle
    let version_json_path = safe_join_relative(
        &game_dir,
        &format!("versions/{trimmed_id}/{trimmed_id}.json"),
    )?;
    let raw_json = fs::read_to_string(&version_json_path)
        .await
        .map_err(|e| KernoError::Io(format!("{}: {e}", version_json_path.display())))?;
    let details = parse_version_details(&raw_json)?;

    let required_java = details.required_java_major();
    let java_install = tokio::task::spawn_blocking(move || java::find_compatible_java(required_java))
        .await
        .map_err(|e| KernoError::ProcessSpawn(format!("Java tespiti başarısız: {e}")))??;

    // 4. Native `.dll` dosyalarını Zip Slip korumasıyla `versions/<id>/natives` altına çıkar
    let natives_dir = safe_join_relative(&game_dir, &format!("versions/{trimmed_id}/natives"))?;
    let native_jars = resolve_native_jars(&game_dir, &details)?;
    let natives_dir_clone = natives_dir.clone();
    let extracted_count = tokio::task::spawn_blocking(move || {
        extract_natives_from_jars(&native_jars, &natives_dir_clone)
    })
    .await
    .map_err(|e| KernoError::NativeExtract(e.to_string()))??;

    // 5. Classpath ve LaunchParams hazırla
    let classpath_jars = resolve_classpath_jars(&game_dir, &details)?;
    let assets_dir = game_dir.join("assets");

    let launch_params = LaunchParams {
        java_path: java_install.path.clone(),
        ram_mb: cfg.ram_mb,
        natives_dir,
        classpath_jars,
        main_class: details.main_class.clone(),
        username: cfg.username.clone(),
        uuid: offline_uuid,
        version_id: details.id.clone(),
        game_dir: game_dir.clone(),
        assets_dir,
        asset_index_id: details.asset_index.id.clone(),
    };

    on_log(GameLogEvent {
        level: "stdout".to_string(),
        line: format!(
            "[Kerno] Minecraft {} başlatılıyor | Java {} ({}) | RAM: {} MB | Native: {} dosya",
            details.id,
            java_install.major_version,
            java_install.path.display(),
            cfg.ram_mb,
            extracted_count
        ),
    });

    // 6. Alt süreci başlat; `game_guard` oyun kapandığında serbest bırakılır
    spawn_minecraft_process(&launch_params, on_log, move |exit_event| {
        drop(game_guard);
        on_exit(exit_event);
    })?;

    Ok(())
}
