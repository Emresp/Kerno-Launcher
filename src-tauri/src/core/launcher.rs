//! Sürüm indirme ve kurulum orkestrasyonu (Faz 2 kapsamı).

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use tokio::fs;

use crate::core::config;
use crate::error::KernoError;
use crate::infra::downloader::{
    build_http_client, download_batch, download_file, DownloadTask, MAX_CONCURRENT_DOWNLOADS,
};
use crate::infra::mojang::{
    build_version_download_tasks, fetch_version_meta, parse_asset_index, parse_version_details,
    safe_join_relative,
};
use crate::models::ProgressEvent;

static INSTALL_ACTIVE: AtomicBool = AtomicBool::new(false);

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

/// Seçilen Minecraft sürümünün manifest, istemci `.jar`, kütüphane, native `.jar` ve asset dosyalarını
/// izole `game_dir` altına paralel, atomik (`.part`) ve SHA-1 doğrulamalı olarak indirir.
pub async fn install_version<F>(version_id: &str, on_progress: F) -> Result<(), KernoError>
where
    F: Fn(ProgressEvent) + Send + Sync + 'static,
{
    let _guard = InstallGuard::acquire()?;

    let trimmed_id = version_id.trim();
    if trimmed_id.is_empty()
        || trimmed_id.contains('/')
        || trimmed_id.contains('\\')
        || trimmed_id.contains("..")
    {
        return Err(KernoError::VersionNotFound(version_id.to_string()));
    }

    let cfg = config::load_config();
    let game_dir = PathBuf::from(&cfg.game_dir);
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

    let progress_cb = std::sync::Arc::new(on_progress);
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
