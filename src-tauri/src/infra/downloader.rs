//! Dayanıklı paralel indirme motoru: Semaphore, atomik `.part` yazma, SHA-1 doğrulama ve üstel bekleme.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use sha1::{Digest, Sha1};
use tokio::fs;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::error::KernoError;
use crate::models::ProgressEvent;

/// Aynı anda çalıştırılacak en fazla paralel indirme sayısı (PLAN.md: 8-16, Faz 2: 8-12).
pub const MAX_CONCURRENT_DOWNLOADS: usize = 10;

/// Ağ kopması veya geçici hatalarda en fazla yeniden deneme sayısı.
pub const MAX_RETRY_ATTEMPTS: u32 = 3;

/// İlk yeniden deneme bekleme süresi (üstel artar: 500ms, 1000ms, 2000ms).
const INITIAL_BACKOFF_MS: u64 = 500;

/// PLAN.md Bölüm 2 kapsamında izin verilen resmi Mojang alan adları.
pub const ALLOWED_MOJANG_HOSTS: &[&str] = &[
    "piston-meta.mojang.com",
    "launchermeta.mojang.com",
    "launcher.mojang.com",
    "piston-data.mojang.com",
    "libraries.minecraft.net",
    "resources.download.minecraft.net",
];

#[derive(Debug, Clone)]
pub struct DownloadTask {
    pub url: String,
    pub dest_path: PathBuf,
    pub expected_sha1: Option<String>,
    pub stage: String,
    pub display_name: String,
}

#[derive(Debug, Clone)]
pub struct SizedDownloadTask {
    pub task: DownloadTask,
    pub size_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct BatchByteProgress {
    pub current_files: usize,
    pub total_files: usize,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub file_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadOutcome {
    Skipped,
    Downloaded,
}

/// Tüm resmi Mojang istekleri için paylaşılan HTTP istemcisini oluşturur.
pub fn build_http_client() -> Result<reqwest::Client, KernoError> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(30))
        .user_agent(concat!("Kerno-Launcher/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| KernoError::NetworkUnavailable)
}

/// URL'nin yalnızca HTTPS üzerinden resmi Mojang alan adlarına gittiğini doğrular.
pub fn validate_mojang_url(raw_url: &str) -> Result<(), KernoError> {
    let parsed = reqwest::Url::parse(raw_url)
        .map_err(|_| KernoError::DisallowedHost(raw_url.to_string()))?;

    if parsed.scheme() != "https" {
        return Err(KernoError::DisallowedHost(raw_url.to_string()));
    }

    let host = parsed
        .host_str()
        .ok_or_else(|| KernoError::DisallowedHost(raw_url.to_string()))?;

    if !ALLOWED_MOJANG_HOSTS
        .iter()
        .any(|allowed| allowed.eq_ignore_ascii_case(host))
    {
        return Err(KernoError::DisallowedHost(host.to_string()));
    }

    Ok(())
}

/// Hedef dosya yolunun sonuna UTF-8 / uzantı güvenli şekilde `.part` ekler.
/// Örnek: `1.21.4.jar` -> `1.21.4.jar.part`
pub fn part_path_for(dest_path: &Path) -> PathBuf {
    let mut os: OsString = dest_path.as_os_str().to_os_string();
    os.push(".part");
    PathBuf::from(os)
}

fn format_sha1_hex(digest: &[u8]) -> String {
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

/// Bellekteki bayt dizisinin küçük harfli SHA-1 özetini hesaplar.
pub fn compute_sha1_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(bytes);
    format_sha1_hex(&hasher.finalize())
}

/// Diskteki bir dosyanın SHA-1 özetini 64 KiB bloklarla akış halinde hesaplar.
pub async fn compute_file_sha1(path: &Path) -> Result<String, KernoError> {
    let mut file = fs::File::open(path)
        .await
        .map_err(|e| KernoError::Io(format!("{}: {e}", path.display())))?;
    let mut hasher = Sha1::new();
    let mut buf = [0u8; 64 * 1024];

    loop {
        let read = file
            .read(&mut buf)
            .await
            .map_err(|e| KernoError::Io(format!("{}: {e}", path.display())))?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }

    Ok(format_sha1_hex(&hasher.finalize()))
}

/// Diskteki bir dosyanın beklenen SHA-1 özetiyle eşleşip eşleşmediğini kontrol eder.
pub async fn verify_file_sha1(path: &Path, expected_sha1: &str) -> Result<bool, KernoError> {
    let actual = compute_file_sha1(path).await?;
    Ok(actual.eq_ignore_ascii_case(expected_sha1.trim()))
}

/// Resmi Mojang alan adı kontrolü ile tek bir dosyayı atomik ve SHA-1 doğrulamalı indirir.
pub async fn download_file(
    client: &reqwest::Client,
    task: &DownloadTask,
) -> Result<DownloadOutcome, KernoError> {
    validate_mojang_url(&task.url)?;
    download_file_inner(client, task, INITIAL_BACKOFF_MS).await
}

async fn download_file_inner(
    client: &reqwest::Client,
    task: &DownloadTask,
    initial_backoff_ms: u64,
) -> Result<DownloadOutcome, KernoError> {
    download_file_inner_with_chunk_cb(client, task, initial_backoff_ms, None).await
}

async fn download_file_inner_with_chunk_cb(
    client: &reqwest::Client,
    task: &DownloadTask,
    initial_backoff_ms: u64,
    on_chunk: Option<&(dyn Fn(i64) + Send + Sync)>,
) -> Result<DownloadOutcome, KernoError> {
    let part_path = part_path_for(&task.dest_path);

    // 1. Mevcut dosya bütünlük kontrolü: geçerliyse tekrar indirme (atla), bozuksa sil.
    if fs::try_exists(&task.dest_path).await.unwrap_or(false) {
        if let Some(expected) = &task.expected_sha1 {
            match verify_file_sha1(&task.dest_path, expected).await {
                Ok(true) => {
                    // Geçerli hedef dosya varken önceki kesintiden kalmış .part varsa temizle.
                    let _ = fs::remove_file(&part_path).await;
                    return Ok(DownloadOutcome::Skipped);
                }
                Ok(false) | Err(_) => {
                    let _ = fs::remove_file(&task.dest_path).await;
                }
            }
        }
    }

    // 2. Önceki zorla kapatma / kesintiden kalmış yarım .part dosyasını temizle.
    if fs::try_exists(&part_path).await.unwrap_or(false) {
        let _ = fs::remove_file(&part_path).await;
    }

    // 3. Hedef üst klasörlerini oluştur.
    if let Some(parent) = task.dest_path.parent() {
        fs::create_dir_all(parent)
            .await
            .map_err(|e| KernoError::Io(format!("{}: {e}", parent.display())))?;
    }

    // 4. Üstel bekleme ile en fazla MAX_RETRY_ATTEMPTS kez dene.
    let mut last_error = String::new();
    for attempt in 1..=MAX_RETRY_ATTEMPTS {
        match attempt_download_to_part(client, task, &part_path, on_chunk).await {
            Ok(()) => {
                // Atomik olarak asıl hedefine taşı (Windows'ta hedef varsa önce sil).
                if fs::try_exists(&task.dest_path).await.unwrap_or(false) {
                    let _ = fs::remove_file(&task.dest_path).await;
                }
                fs::rename(&part_path, &task.dest_path).await.map_err(|e| {
                    KernoError::Io(format!(
                        "{} -> {}: {e}",
                        part_path.display(),
                        task.dest_path.display()
                    ))
                })?;
                return Ok(DownloadOutcome::Downloaded);
            }
            Err(err) => {
                // Bozuk veya yarım kalmış .part dosyasını kesinlikle temizle.
                let _ = fs::remove_file(&part_path).await;
                last_error = err.to_string();

                if attempt < MAX_RETRY_ATTEMPTS && initial_backoff_ms > 0 {
                    let backoff_ms = initial_backoff_ms.saturating_mul(1u64 << (attempt - 1));
                    tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
                }
            }
        }
    }

    Err(KernoError::DownloadFailed {
        file_name: task.display_name.clone(),
        attempts: MAX_RETRY_ATTEMPTS,
        reason: last_error,
    })
}

async fn attempt_download_to_part(
    client: &reqwest::Client,
    task: &DownloadTask,
    part_path: &Path,
    on_chunk: Option<&(dyn Fn(i64) + Send + Sync)>,
) -> Result<(), KernoError> {
    let mut response = client.get(&task.url).send().await.map_err(|err| {
        if err.is_timeout() {
            KernoError::NetworkTimeout
        } else {
            KernoError::NetworkUnavailable
        }
    })?;

    if !response.status().is_success() {
        return Err(KernoError::HttpStatus(response.status().as_u16()));
    }

    let mut file = fs::File::create(part_path)
        .await
        .map_err(|e| KernoError::Io(format!("{}: {e}", part_path.display())))?;
    let mut hasher = Sha1::new();
    let mut attempt_bytes: u64 = 0;

    let stream_result: Result<(), KernoError> = async {
        while let Some(chunk) = response.chunk().await.map_err(|err| {
            if err.is_timeout() {
                KernoError::NetworkTimeout
            } else {
                KernoError::NetworkUnavailable
            }
        })? {
            file.write_all(&chunk)
                .await
                .map_err(|e| KernoError::Io(format!("{}: {e}", part_path.display())))?;
            hasher.update(&chunk);
            let len = chunk.len() as u64;
            attempt_bytes = attempt_bytes.saturating_add(len);
            if let Some(cb) = on_chunk {
                cb(len as i64);
            }
        }

        file.flush()
            .await
            .map_err(|e| KernoError::Io(format!("{}: {e}", part_path.display())))?;
        file.sync_all()
            .await
            .map_err(|e| KernoError::Io(format!("{}: {e}", part_path.display())))?;
        drop(file);

        if let Some(expected) = &task.expected_sha1 {
            let actual = format_sha1_hex(&hasher.finalize());
            if !actual.eq_ignore_ascii_case(expected.trim()) {
                return Err(KernoError::Sha1Mismatch {
                    file_name: task.display_name.clone(),
                    expected: expected.to_lowercase(),
                    actual,
                });
            }
        }

        Ok(())
    }
    .await;

    if let Err(err) = stream_result {
        if attempt_bytes > 0 {
            if let Some(cb) = on_chunk {
                cb(-(attempt_bytes as i64));
            }
        }
        return Err(err);
    }

    Ok(())
}

/// Dosya listesini Semaphore sınırlı paralel görevlerle indirir ve her adımda ilerleme bildirir.
pub async fn download_batch<F>(
    client: reqwest::Client,
    tasks: Vec<DownloadTask>,
    max_concurrency: usize,
    on_progress: F,
) -> Result<(), KernoError>
where
    F: Fn(ProgressEvent) + Send + Sync + 'static,
{
    let total = tasks.len();
    if total == 0 {
        return Ok(());
    }

    // Başlamadan önce tüm URL'lerin resmi Mojang alan adlarına gittiğini doğrula.
    for task in &tasks {
        validate_mojang_url(&task.url)?;
    }

    let concurrency = max_concurrency.clamp(1, 16);
    let semaphore = Arc::new(Semaphore::new(concurrency));
    let completed = Arc::new(AtomicUsize::new(0));
    let callback = Arc::new(on_progress);
    let mut join_set: JoinSet<Result<(), KernoError>> = JoinSet::new();

    for task in tasks {
        let permit = semaphore
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| KernoError::Io("İndirme semaforu kapandı.".to_string()))?;
        let client_clone = client.clone();
        let completed_clone = completed.clone();
        let callback_clone = callback.clone();

        join_set.spawn(async move {
            let _permit = permit;
            download_file_inner(&client_clone, &task, INITIAL_BACKOFF_MS).await?;

            let done = completed_clone.fetch_add(1, Ordering::SeqCst) + 1;
            callback_clone(ProgressEvent {
                stage: task.stage,
                current: done,
                total,
                file_name: task.display_name,
            });

            Ok(())
        });
    }

    let mut first_error: Option<KernoError> = None;
    while let Some(result) = join_set.join_next().await {
        match result {
            Ok(Ok(())) => {}
            Ok(Err(err)) => {
                if first_error.is_none() {
                    first_error = Some(err);
                    join_set.abort_all();
                }
            }
            Err(join_err) => {
                if !join_err.is_cancelled() && first_error.is_none() {
                    first_error = Some(KernoError::Io(format!(
                        "İndirme görevi beklenmedik şekilde sonlandı: {join_err}"
                    )));
                    join_set.abort_all();
                }
            }
        }
    }

    if let Some(err) = first_error {
        return Err(err);
    }

    Ok(())
}

/// Boyut bilgili dosya listesini Semaphore sınırlı paralel görevlerle indirir;
/// hem dosya sayısını hem de akan bayt (MB) ilerlemesini bildirir.
pub async fn download_batch_with_bytes<F>(
    client: reqwest::Client,
    tasks: Vec<SizedDownloadTask>,
    max_concurrency: usize,
    on_progress: F,
) -> Result<(), KernoError>
where
    F: Fn(BatchByteProgress) + Send + Sync + 'static,
{
    let total_files = tasks.len();
    if total_files == 0 {
        return Ok(());
    }

    let mut total_bytes: u64 = 0;
    for sized in &tasks {
        validate_mojang_url(&sized.task.url)?;
        total_bytes = total_bytes.saturating_add(sized.size_bytes);
    }

    let concurrency = max_concurrency.clamp(1, 16);
    let semaphore = Arc::new(Semaphore::new(concurrency));
    let completed_files = Arc::new(AtomicUsize::new(0));
    let downloaded_bytes = Arc::new(AtomicU64::new(0));
    let started_at = Instant::now();
    let last_emit_ms = Arc::new(AtomicU64::new(0));
    let callback = Arc::new(on_progress);
    let mut join_set: JoinSet<Result<(), KernoError>> = JoinSet::new();

    for sized in tasks {
        let permit = semaphore
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| KernoError::Io("İndirme semaforu kapandı.".to_string()))?;
        let client_clone = client.clone();
        let completed_files_clone = completed_files.clone();
        let downloaded_bytes_clone = downloaded_bytes.clone();
        let last_emit_ms_clone = last_emit_ms.clone();
        let callback_clone = callback.clone();

        join_set.spawn(async move {
            let _permit = permit;
            let file_name_for_chunks = sized.task.display_name.clone();

            let chunk_cb = |delta: i64| {
                let current_bytes = if delta >= 0 {
                    downloaded_bytes_clone
                        .fetch_add(delta as u64, Ordering::Relaxed)
                        .saturating_add(delta as u64)
                } else {
                    let sub = delta.unsigned_abs();
                    let mut cur = downloaded_bytes_clone.load(Ordering::Relaxed);
                    while downloaded_bytes_clone
                        .compare_exchange_weak(
                            cur,
                            cur.saturating_sub(sub),
                            Ordering::Relaxed,
                            Ordering::Relaxed,
                        )
                        .is_err()
                    {
                        cur = downloaded_bytes_clone.load(Ordering::Relaxed);
                    }
                    downloaded_bytes_clone.load(Ordering::Relaxed)
                };

                let now_ms = started_at.elapsed().as_millis() as u64;
                let prev_ms = last_emit_ms_clone.load(Ordering::Relaxed);
                if now_ms.saturating_sub(prev_ms) >= 120
                    && last_emit_ms_clone
                        .compare_exchange(prev_ms, now_ms, Ordering::Relaxed, Ordering::Relaxed)
                        .is_ok()
                {
                    callback_clone(BatchByteProgress {
                        current_files: completed_files_clone.load(Ordering::Relaxed),
                        total_files,
                        downloaded_bytes: current_bytes.min(total_bytes),
                        total_bytes,
                        file_name: file_name_for_chunks.clone(),
                    });
                }
            };

            let outcome = download_file_inner_with_chunk_cb(
                &client_clone,
                &sized.task,
                INITIAL_BACKOFF_MS,
                Some(&chunk_cb),
            )
            .await?;

            if outcome == DownloadOutcome::Skipped && sized.size_bytes > 0 {
                downloaded_bytes_clone.fetch_add(sized.size_bytes, Ordering::Relaxed);
            }

            let done_files = completed_files_clone.fetch_add(1, Ordering::SeqCst) + 1;
            let cur_bytes = downloaded_bytes_clone
                .load(Ordering::Relaxed)
                .min(total_bytes);
            callback_clone(BatchByteProgress {
                current_files: done_files,
                total_files,
                downloaded_bytes: cur_bytes,
                total_bytes,
                file_name: sized.task.display_name,
            });

            Ok(())
        });
    }

    let mut first_error: Option<KernoError> = None;
    while let Some(result) = join_set.join_next().await {
        match result {
            Ok(Ok(())) => {}
            Ok(Err(err)) => {
                if first_error.is_none() {
                    first_error = Some(err);
                    join_set.abort_all();
                }
            }
            Err(join_err) => {
                if !join_err.is_cancelled() && first_error.is_none() {
                    first_error = Some(KernoError::Io(format!(
                        "İndirme görevi beklenmedik şekilde sonlandı: {join_err}"
                    )));
                    join_set.abort_all();
                }
            }
        }
    }

    if let Some(err) = first_error {
        return Err(err);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    use tokio::net::TcpListener;

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("kerno_dl_test_{label}_{nanos}"));
        std::fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    async fn spawn_mock_http_server(
        body: Vec<u8>,
        max_requests: usize,
    ) -> (String, Arc<AtomicUsize>, tokio::task::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind loopback");
        let addr = listener.local_addr().expect("local addr");
        let counter = Arc::new(AtomicUsize::new(0));
        let counter_clone = counter.clone();

        let handle = tokio::spawn(async move {
            for _ in 0..max_requests {
                let Ok((mut stream, _)) = listener.accept().await else {
                    break;
                };
                counter_clone.fetch_add(1, Ordering::SeqCst);
                let mut req_buf = [0u8; 1024];
                let _ = stream.read(&mut req_buf).await;
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(header.as_bytes()).await;
                let _ = stream.write_all(&body).await;
                let _ = stream.shutdown().await;
            }
        });

        (format!("http://{addr}/test.jar"), counter, handle)
    }

    #[tokio::test]
    async fn sha1_verification_passes_and_detects_corruption() {
        let temp_dir = unique_temp_dir("sha1");
        let file_path = temp_dir.join("sample.bin");
        let payload = b"kerno-sha1-integrity-payload";
        let expected_sha1 = compute_sha1_bytes(payload);

        fs::write(&file_path, payload).await.expect("write sample");
        assert!(verify_file_sha1(&file_path, &expected_sha1)
            .await
            .expect("verify ok"));

        fs::write(&file_path, b"bozulmus-icerik")
            .await
            .expect("write corrupt");
        assert!(!verify_file_sha1(&file_path, &expected_sha1)
            .await
            .expect("verify mismatch"));

        let _ = fs::remove_dir_all(&temp_dir).await;
    }

    #[tokio::test]
    async fn existing_valid_file_is_skipped_without_downloading() {
        let temp_dir = unique_temp_dir("skip");
        let dest = temp_dir.join("client.jar");
        let stale_part = part_path_for(&dest);
        let payload = b"valid-minecraft-client-bytes".to_vec();
        let expected_sha1 = compute_sha1_bytes(&payload);

        fs::write(&dest, &payload).await.expect("write existing");
        fs::write(&stale_part, b"stale-part")
            .await
            .expect("write stale part");

        let (url, counter, server) = spawn_mock_http_server(payload, 1).await;
        let client = build_http_client().expect("http client");
        let task = DownloadTask {
            url,
            dest_path: dest.clone(),
            expected_sha1: Some(expected_sha1),
            stage: "client".to_string(),
            display_name: "client.jar".to_string(),
        };

        let outcome = download_file_inner(&client, &task, 1)
            .await
            .expect("should skip valid file");

        assert_eq!(outcome, DownloadOutcome::Skipped);
        assert_eq!(counter.load(Ordering::SeqCst), 0);
        assert!(!stale_part.exists(), "artık .part dosyası temizlenmeliydi");

        server.abort();
        let _ = fs::remove_dir_all(&temp_dir).await;
    }

    #[tokio::test]
    async fn corrupt_file_and_leftover_part_are_recovered_atomically() {
        let temp_dir = unique_temp_dir("türkçe klasör ğüş");
        let dest = temp_dir.join("versions").join("1.21.4").join("1.21.4.jar");
        let leftover_part = part_path_for(&dest);
        let valid_payload = b"clean-recovered-jar-content-12345".to_vec();
        let expected_sha1 = compute_sha1_bytes(&valid_payload);

        fs::create_dir_all(dest.parent().expect("parent"))
            .await
            .expect("mkdir");
        fs::write(&dest, b"bozuk-hedef-dosya")
            .await
            .expect("write corrupt dest");
        fs::write(&leftover_part, b"yarim-kalmis-part")
            .await
            .expect("write leftover part");

        let (url, counter, server) = spawn_mock_http_server(valid_payload.clone(), 1).await;
        let client = build_http_client().expect("http client");
        let task = DownloadTask {
            url,
            dest_path: dest.clone(),
            expected_sha1: Some(expected_sha1.clone()),
            stage: "client".to_string(),
            display_name: "1.21.4.jar".to_string(),
        };

        let outcome = download_file_inner(&client, &task, 1)
            .await
            .expect("should recover corrupt/part files");

        assert_eq!(outcome, DownloadOutcome::Downloaded);
        assert_eq!(counter.load(Ordering::SeqCst), 1);
        assert!(!leftover_part.exists(), ".part dosyası taşınmış olmalı");
        assert!(verify_file_sha1(&dest, &expected_sha1)
            .await
            .expect("verify recovered"));
        assert_eq!(fs::read(&dest).await.expect("read dest"), valid_payload);

        let _ = server.await;
        let _ = fs::remove_dir_all(&temp_dir).await;
    }

    #[tokio::test]
    async fn sha1_mismatch_from_server_retries_and_leaves_no_part() {
        let temp_dir = unique_temp_dir("mismatch");
        let dest = temp_dir.join("asset.dat");
        let part = part_path_for(&dest);
        let wrong_payload = b"yanlis-sunucu-verisi".to_vec();
        let expected_sha1 = compute_sha1_bytes(b"beklenen-gercek-veri");

        let (url, counter, server) =
            spawn_mock_http_server(wrong_payload, MAX_RETRY_ATTEMPTS as usize).await;
        let client = build_http_client().expect("http client");
        let task = DownloadTask {
            url,
            dest_path: dest.clone(),
            expected_sha1: Some(expected_sha1),
            stage: "assets".to_string(),
            display_name: "asset.dat".to_string(),
        };

        let err = download_file_inner(&client, &task, 1)
            .await
            .expect_err("should fail on repeated SHA-1 mismatch");

        assert!(matches!(
            err,
            KernoError::DownloadFailed {
                attempts: MAX_RETRY_ATTEMPTS,
                ..
            }
        ));
        assert_eq!(counter.load(Ordering::SeqCst), MAX_RETRY_ATTEMPTS as usize);
        assert!(!part.exists(), "hatalı .part dosyası bırakılmamalı");
        assert!(!dest.exists(), "bozuk hedef dosya oluşturulmamalı");

        let _ = server.await;
        let _ = fs::remove_dir_all(&temp_dir).await;
    }

    #[test]
    fn mojang_host_allowlist_blocks_disallowed_urls() {
        assert!(validate_mojang_url(
            "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json"
        )
        .is_ok());
        assert!(validate_mojang_url(
            "https://resources.download.minecraft.net/ab/abcdef123456"
        )
        .is_ok());
        assert!(validate_mojang_url("https://libraries.minecraft.net/org/test.jar").is_ok());

        // İzin verilmeyen alan adı ve şifresiz HTTP reddedilmeli
        assert!(validate_mojang_url("https://example.com/evil.jar").is_err());
        assert!(validate_mojang_url("http://piston-data.mojang.com/file.jar").is_err());
    }
}
