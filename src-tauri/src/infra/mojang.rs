//! Resmi Mojang sürüm manifesti, sürüm detay JSON'u ve asset indeksi ayrıştırma.

use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

use crate::error::KernoError;
use crate::infra::downloader::{
    build_http_client, compute_sha1_bytes, validate_mojang_url, DownloadTask, SizedDownloadTask,
};
use crate::models::VersionSummary;

/// PLAN.md Bölüm 2 kapsamında izin verilen resmi Mojang manifest adresi.
const VERSION_MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

/// Resmi Mojang Java Runtime ürün manifesti (Windows x64 dahil).
pub const JAVA_RUNTIME_ALL_URL: &str = "https://piston-meta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

/// Resmi Mojang asset indirme sunucusu.
const RESOURCES_BASE_URL: &str = "https://resources.download.minecraft.net";

/// `javaVersion` alanı olmayan eski Minecraft sürümleri için varsayılan Mojang runtime bileşeni.
pub const DEFAULT_JAVA_COMPONENT: &str = "jre-legacy";
/// `javaVersion` alanı olmayan eski Minecraft sürümleri için varsayılan Java ana sürümü.
pub const DEFAULT_JAVA_MAJOR: u32 = 8;

#[derive(Debug, Deserialize)]
struct MojangVersionManifest {
    versions: Vec<MojangVersionEntry>,
}

#[derive(Debug, Deserialize)]
struct MojangVersionEntry {
    id: String,
    #[serde(rename = "type")]
    version_type: String,
    url: String,
    #[serde(rename = "releaseTime")]
    release_time: String,
    #[serde(default)]
    sha1: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ManifestVersionMeta {
    pub id: String,
    pub url: String,
    pub sha1: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct VersionDetails {
    pub id: String,
    #[serde(rename = "mainClass", default = "default_main_class")]
    pub main_class: String,
    #[serde(rename = "javaVersion", default)]
    pub java_version: Option<JavaVersionRef>,
    pub downloads: VersionDownloads,
    #[serde(rename = "assetIndex")]
    pub asset_index: AssetIndexRef,
    #[serde(default)]
    pub libraries: Vec<MojangLibrary>,
}

fn default_main_class() -> String {
    "net.minecraft.client.main.Main".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequiredJavaSpec {
    pub component: String,
    pub major_version: u32,
}

#[derive(Debug, Deserialize)]
pub struct JavaVersionRef {
    #[serde(default)]
    pub component: Option<String>,
    #[serde(rename = "majorVersion")]
    pub major_version: u32,
}

fn fallback_component_for_major(major: u32) -> &'static str {
    match major {
        0..=8 => DEFAULT_JAVA_COMPONENT,
        9..=16 => "java-runtime-alpha",
        17..=20 => "java-runtime-gamma",
        21..=24 => "java-runtime-delta",
        _ => "java-runtime-epsilon",
    }
}

fn resolve_java_spec_from_ref(java_ref: Option<&JavaVersionRef>) -> RequiredJavaSpec {
    match java_ref {
        Some(j) => {
            let component = j
                .component
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| fallback_component_for_major(j.major_version).to_string());
            RequiredJavaSpec {
                component,
                major_version: j.major_version,
            }
        }
        None => RequiredJavaSpec {
            component: DEFAULT_JAVA_COMPONENT.to_string(),
            major_version: DEFAULT_JAVA_MAJOR,
        },
    }
}

impl VersionDetails {
    /// Sürüm JSON'undaki `javaVersion.majorVersion` değerini döner (eski sürümlerde varsayılan 8).
    pub fn required_java_major(&self) -> u32 {
        self.required_java_spec().major_version
    }

    /// Sürüm JSON'undaki `javaVersion.component` ve `majorVersion` bilgisini döner
    /// (eski sürümlerde varsayılan: `jre-legacy` / `8`).
    pub fn required_java_spec(&self) -> RequiredJavaSpec {
        resolve_java_spec_from_ref(self.java_version.as_ref())
    }
}

#[derive(Debug, Deserialize)]
pub struct VersionDownloads {
    pub client: DownloadArtifact,
}

#[derive(Debug, Deserialize)]
pub struct AssetIndexRef {
    pub id: String,
    pub sha1: String,
    pub url: String,
}

#[derive(Debug, Deserialize)]
pub struct DownloadArtifact {
    #[serde(default)]
    pub path: Option<String>,
    pub sha1: String,
    pub url: String,
}

#[derive(Debug, Deserialize)]
pub struct MojangLibrary {
    pub name: String,
    #[serde(default)]
    pub downloads: Option<LibraryDownloads>,
    #[serde(default)]
    pub rules: Option<Vec<LibraryRule>>,
    #[serde(default)]
    pub natives: Option<HashMap<String, String>>,
}

#[derive(Debug, Deserialize)]
pub struct LibraryDownloads {
    #[serde(default)]
    pub artifact: Option<DownloadArtifact>,
    #[serde(default)]
    pub classifiers: Option<HashMap<String, DownloadArtifact>>,
}

#[derive(Debug, Deserialize)]
pub struct LibraryRule {
    pub action: String,
    #[serde(default)]
    pub os: Option<OsRule>,
}

#[derive(Debug, Deserialize)]
pub struct OsRule {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub arch: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AssetIndexFile {
    pub objects: HashMap<String, AssetObject>,
}

#[derive(Debug, Deserialize)]
pub struct AssetObject {
    pub hash: String,
}

/// Resmi Mojang sunucusundan yalnızca kararlı (`release`) sürümleri çeker.
pub async fn fetch_release_versions() -> Result<Vec<VersionSummary>, KernoError> {
    let client = build_http_client()?;
    let entries = fetch_manifest_entries(&client).await?;

    let releases = entries
        .into_iter()
        .filter(|entry| entry.version_type == "release")
        .map(|entry| VersionSummary {
            id: entry.id,
            version_type: entry.version_type,
            release_time: entry.release_time,
            url: entry.url,
        })
        .collect();

    Ok(releases)
}

/// Seçilen `version_id` için manifest meta bilgisini (URL ve SHA-1) getirir.
pub async fn fetch_version_meta(
    client: &reqwest::Client,
    version_id: &str,
) -> Result<ManifestVersionMeta, KernoError> {
    let entries = fetch_manifest_entries(client).await?;

    let found = entries
        .into_iter()
        .find(|entry| entry.id == version_id && entry.version_type == "release")
        .ok_or_else(|| KernoError::VersionNotFound(version_id.to_string()))?;

    validate_mojang_url(&found.url)?;

    Ok(ManifestVersionMeta {
        id: found.id,
        url: found.url,
        sha1: found.sha1,
    })
}

async fn fetch_manifest_entries(
    client: &reqwest::Client,
) -> Result<Vec<MojangVersionEntry>, KernoError> {
    validate_mojang_url(VERSION_MANIFEST_URL)?;

    let response = client
        .get(VERSION_MANIFEST_URL)
        .send()
        .await
        .map_err(|err| {
            if err.is_timeout() {
                KernoError::NetworkTimeout
            } else {
                KernoError::NetworkUnavailable
            }
        })?;

    if !response.status().is_success() {
        return Err(KernoError::HttpStatus(response.status().as_u16()));
    }

    let manifest = response
        .json::<MojangVersionManifest>()
        .await
        .map_err(|err| KernoError::ManifestParse(err.to_string()))?;

    Ok(manifest.versions)
}

#[derive(Debug, Deserialize)]
struct MinimalVersionJavaMeta {
    #[serde(rename = "javaVersion", default)]
    java_version: Option<JavaVersionRef>,
}

pub fn parse_version_details(raw_json: &str) -> Result<VersionDetails, KernoError> {
    serde_json::from_str::<VersionDetails>(raw_json)
        .map_err(|err| KernoError::ManifestParse(err.to_string()))
}

/// Sürüm JSON içeriğinden `javaVersion.component` ve `javaVersion.majorVersion` alanlarını hafifçe ayrıştırır.
/// Eski sürümlerde `javaVersion` alanı yoksa varsayılan olarak `jre-legacy` ve `8` döner.
pub fn parse_required_java_spec(raw_json: &str) -> Result<RequiredJavaSpec, KernoError> {
    let parsed = serde_json::from_str::<MinimalVersionJavaMeta>(raw_json)
        .map_err(|err| KernoError::ManifestParse(err.to_string()))?;
    Ok(resolve_java_spec_from_ref(parsed.java_version.as_ref()))
}

/// Sürüm JSON içeriğinden yalnızca `javaVersion.majorVersion` alanını hafifçe ayrıştırır.
/// Eski sürümlerde `javaVersion` alanı yoksa varsayılan olarak 8 döner.
pub fn parse_required_java_major(raw_json: &str) -> Result<u32, KernoError> {
    Ok(parse_required_java_spec(raw_json)?.major_version)
}

/// Yalnızca tek bir sürümün resmi Mojang JSON adresinden gereken Java bileşen ve ana sürümünü çeker.
pub async fn fetch_required_java_spec_from_url(
    client: &reqwest::Client,
    version_url: &str,
) -> Result<RequiredJavaSpec, KernoError> {
    validate_mojang_url(version_url)?;

    let response = client.get(version_url).send().await.map_err(|err| {
        if err.is_timeout() {
            KernoError::NetworkTimeout
        } else {
            KernoError::NetworkUnavailable
        }
    })?;

    if !response.status().is_success() {
        return Err(KernoError::HttpStatus(response.status().as_u16()));
    }

    let raw = response
        .text()
        .await
        .map_err(|err| KernoError::ManifestParse(err.to_string()))?;

    parse_required_java_spec(&raw)
}

/// Java bileşen adını (`java-runtime-delta`, `jre-legacy` vb.) yol kaçışına karşı doğrular.
pub fn validate_runtime_component(component: &str) -> Result<&str, KernoError> {
    let trimmed = component.trim();
    if trimmed.is_empty()
        || trimmed.len() > 64
        || trimmed.contains("..")
        || !trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
    {
        return Err(KernoError::InvalidRuntimeComponent(component.to_string()));
    }
    Ok(trimmed)
}

#[derive(Debug, Deserialize)]
struct MojangRuntimeComponentEntry {
    manifest: MojangRuntimeManifestLink,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MojangRuntimeManifestLink {
    pub sha1: String,
    #[serde(default)]
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Deserialize)]
struct MojangRuntimeFilesManifest {
    files: HashMap<String, MojangRuntimeFileEntry>,
}

#[derive(Debug, Deserialize)]
struct MojangRuntimeFileEntry {
    #[serde(rename = "type")]
    entry_type: String,
    #[serde(default)]
    downloads: Option<MojangRuntimeFileDownloads>,
}

#[derive(Debug, Deserialize)]
struct MojangRuntimeFileDownloads {
    #[serde(default)]
    raw: Option<MojangRuntimeRawDownload>,
}

#[derive(Debug, Deserialize)]
struct MojangRuntimeRawDownload {
    sha1: String,
    #[serde(default)]
    size: u64,
    url: String,
}

#[derive(Debug)]
pub struct RuntimeDownloadPlan {
    pub directories: Vec<PathBuf>,
    pub files: Vec<SizedDownloadTask>,
    pub total_bytes: u64,
}

/// Mojang `all.json` ürün manifestinden belirtilen platform (`windows-x64`) ve bileşenin manifest bağlantısını çıkarır.
pub fn parse_runtime_all_manifest(
    raw_json: &str,
    platform: &str,
    component: &str,
) -> Result<MojangRuntimeManifestLink, KernoError> {
    let valid_component = validate_runtime_component(component)?;
    let platforms: HashMap<String, HashMap<String, Vec<MojangRuntimeComponentEntry>>> =
        serde_json::from_str(raw_json)
            .map_err(|err| KernoError::ManifestParse(err.to_string()))?;

    let entry = platforms
        .get(platform)
        .and_then(|components| components.get(valid_component))
        .and_then(|entries| entries.first())
        .ok_or_else(|| KernoError::RuntimeComponentNotFound(valid_component.to_string()))?;

    validate_mojang_url(&entry.manifest.url)?;
    Ok(entry.manifest.clone())
}

/// Mojang Java runtime bileşen manifestindeki `files` haritasını doğrular ve indirme planı oluşturur.
/// Yalnızca `"directory"` ve `"file"` türleri işlenir; `"link"` ve beklenmeyen türler güvenle yoksayılır.
/// Tüm göreli yollar mutlak yol, sürücü harfi ve `..` kaçışına karşı engellenir.
pub fn build_runtime_download_plan(
    runtime_dir: &Path,
    raw_manifest_json: &str,
) -> Result<RuntimeDownloadPlan, KernoError> {
    let manifest: MojangRuntimeFilesManifest = serde_json::from_str(raw_manifest_json)
        .map_err(|err| KernoError::ManifestParse(err.to_string()))?;

    let mut sorted_entries: Vec<(&String, &MojangRuntimeFileEntry)> =
        manifest.files.iter().collect();
    sorted_entries.sort_by(|a, b| a.0.cmp(b.0));

    let mut directories = Vec::new();
    let mut files = Vec::new();
    let mut total_bytes: u64 = 0;

    for (rel_path, entry) in sorted_entries {
        match entry.entry_type.as_str() {
            "directory" => {
                let dir_path = safe_join_relative(runtime_dir, rel_path)?;
                directories.push(dir_path);
            }
            "file" => {
                let dest_path = safe_join_relative(runtime_dir, rel_path)?;
                let raw = entry
                    .downloads
                    .as_ref()
                    .and_then(|d| d.raw.as_ref())
                    .ok_or_else(|| {
                        KernoError::ManifestParse(format!(
                            "Java runtime manifestinde '{rel_path}' dosyası için downloads.raw eksik."
                        ))
                    })?;

                validate_mojang_url(&raw.url)?;
                if raw.sha1.trim().is_empty() {
                    return Err(KernoError::ManifestParse(format!(
                        "Java runtime manifestinde '{rel_path}' dosyası için SHA-1 eksik."
                    )));
                }

                total_bytes = total_bytes.saturating_add(raw.size);
                files.push(SizedDownloadTask {
                    task: DownloadTask {
                        url: raw.url.clone(),
                        dest_path,
                        expected_sha1: Some(raw.sha1.clone()),
                        stage: "java-runtime".to_string(),
                        display_name: rel_path.clone(),
                    },
                    size_bytes: raw.size,
                });
            }
            // "link" veya beklenmeyen türler güvenlik gereği kesinlikle oluşturulmaz, güvenle yoksayılır.
            _ => {}
        }
    }

    Ok(RuntimeDownloadPlan {
        directories,
        files,
        total_bytes,
    })
}

/// Resmi Mojang `all.json` üzerinden `windows-x64` altındaki seçili bileşenin manifest JSON'unu
/// alan adı beyaz listesi ve SHA-1 doğrulamasıyla çeker.
pub async fn fetch_java_runtime_manifest_json(
    client: &reqwest::Client,
    component: &str,
) -> Result<String, KernoError> {
    let valid_component = validate_runtime_component(component)?;
    validate_mojang_url(JAVA_RUNTIME_ALL_URL)?;

    let all_resp = client.get(JAVA_RUNTIME_ALL_URL).send().await.map_err(|err| {
        if err.is_timeout() {
            KernoError::NetworkTimeout
        } else {
            KernoError::NetworkUnavailable
        }
    })?;
    if !all_resp.status().is_success() {
        return Err(KernoError::HttpStatus(all_resp.status().as_u16()));
    }

    let all_raw = all_resp
        .text()
        .await
        .map_err(|err| KernoError::ManifestParse(err.to_string()))?;
    let manifest_link = parse_runtime_all_manifest(&all_raw, "windows-x64", valid_component)?;

    validate_mojang_url(&manifest_link.url)?;
    let manifest_resp = client
        .get(&manifest_link.url)
        .send()
        .await
        .map_err(|err| {
            if err.is_timeout() {
                KernoError::NetworkTimeout
            } else {
                KernoError::NetworkUnavailable
            }
        })?;
    if !manifest_resp.status().is_success() {
        return Err(KernoError::HttpStatus(manifest_resp.status().as_u16()));
    }

    let manifest_bytes = manifest_resp
        .bytes()
        .await
        .map_err(|err| KernoError::ManifestParse(err.to_string()))?;

    if !manifest_link.sha1.trim().is_empty() {
        let actual_sha1 = compute_sha1_bytes(&manifest_bytes);
        if !actual_sha1.eq_ignore_ascii_case(manifest_link.sha1.trim()) {
            return Err(KernoError::Sha1Mismatch {
                file_name: format!("{valid_component}/manifest.json"),
                expected: manifest_link.sha1.to_lowercase(),
                actual: actual_sha1,
            });
        }
    }

    String::from_utf8(manifest_bytes.to_vec())
        .map_err(|err| KernoError::ManifestParse(err.to_string()))
}

pub fn parse_asset_index(raw_json: &str) -> Result<AssetIndexFile, KernoError> {
    serde_json::from_str::<AssetIndexFile>(raw_json)
        .map_err(|err| KernoError::ManifestParse(err.to_string()))
}

/// Manifestten gelen göreli yolu yol kaçışı (`..`, mutlak yol, sürücü harfi vb.) korumasıyla `base` altına birleştirir.
pub fn safe_join_relative(base: &Path, relative: &str) -> Result<PathBuf, KernoError> {
    let normalized = relative.replace('\\', "/");
    if normalized.is_empty()
        || normalized.starts_with('/')
        || normalized.contains(':')
        || normalized.contains('\0')
    {
        return Err(KernoError::InvalidManifestPath(relative.to_string()));
    }

    let mut result = base.to_path_buf();
    let mut pushed_any = false;
    for component in Path::new(&normalized).components() {
        match component {
            Component::Normal(part) => {
                result.push(part);
                pushed_any = true;
            }
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(KernoError::InvalidManifestPath(relative.to_string()));
            }
        }
    }

    if !pushed_any {
        return Err(KernoError::InvalidManifestPath(relative.to_string()));
    }

    Ok(result)
}

fn current_mojang_os_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

fn current_mojang_arch() -> &'static str {
    match std::env::consts::ARCH {
        "x86" => "x86",
        "aarch64" => "arm64",
        _ => "x86_64",
    }
}

fn current_arch_bits() -> &'static str {
    if cfg!(target_pointer_width = "32") {
        "32"
    } else {
        "64"
    }
}

/// Mojang kütüphane `rules` listesini belirtilen işletim sistemi ve mimariye göre değerlendirir.
pub fn library_allowed_for_os(rules: Option<&[LibraryRule]>, os_name: &str, arch: &str) -> bool {
    let Some(rules) = rules else {
        return true;
    };
    if rules.is_empty() {
        return true;
    }

    let mut allowed = false;
    for rule in rules {
        let matches = match &rule.os {
            None => true,
            Some(os_rule) => {
                let name_matches = os_rule
                    .name
                    .as_deref()
                    .map(|n| n.eq_ignore_ascii_case(os_name))
                    .unwrap_or(true);

                let arch_matches = os_rule
                    .arch
                    .as_deref()
                    .map(|a| {
                        let a_lower = a.to_ascii_lowercase();
                        match arch {
                            "x86" => a_lower == "x86" || a_lower == "i386",
                            "arm64" => a_lower == "arm64" || a_lower == "aarch64",
                            _ => a_lower == "x86_64" || a_lower == "amd64" || a_lower == "x64",
                        }
                    })
                    .unwrap_or(true);

                name_matches && arch_matches
            }
        };

        if matches {
            allowed = rule.action == "allow";
        }
    }

    allowed
}

/// Maven koordinatından (`group:artifact:version[:classifier]`) göreli kütüphane yolu türetir.
fn maven_name_to_relative_path(name: &str) -> Result<String, KernoError> {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 {
        return Err(KernoError::InvalidManifestPath(name.to_string()));
    }

    let group_path = parts[0].replace('.', "/");
    let artifact = parts[1];
    let version = parts[2];
    let file_name = if parts.len() >= 4 {
        format!("{artifact}-{version}-{}.jar", parts[3])
    } else {
        format!("{artifact}-{version}.jar")
    };

    Ok(format!("{group_path}/{artifact}/{version}/{file_name}"))
}

/// İstemci `.jar`, işletim sistemine uygun kütüphaneler, native `.jar`'lar ve asset dosyaları için
/// yinelenmeyen tam indirme listesini oluşturur.
pub fn build_version_download_tasks(
    game_dir: &Path,
    details: &VersionDetails,
    asset_index: &AssetIndexFile,
) -> Result<Vec<DownloadTask>, KernoError> {
    build_version_download_tasks_for_platform(
        game_dir,
        details,
        asset_index,
        current_mojang_os_name(),
        current_mojang_arch(),
        current_arch_bits(),
    )
}

pub fn build_version_download_tasks_for_platform(
    game_dir: &Path,
    details: &VersionDetails,
    asset_index: &AssetIndexFile,
    os_name: &str,
    arch: &str,
    arch_bits: &str,
) -> Result<Vec<DownloadTask>, KernoError> {
    let mut tasks = Vec::new();
    let mut seen_paths: HashSet<PathBuf> = HashSet::new();

    // 1. İstemci `.jar` dosyası (`versions/<id>/<id>.jar`)
    validate_mojang_url(&details.downloads.client.url)?;
    let client_jar_rel = format!("versions/{}/{}.jar", details.id, details.id);
    let client_jar_path = safe_join_relative(game_dir, &client_jar_rel)?;
    if seen_paths.insert(client_jar_path.clone()) {
        tasks.push(DownloadTask {
            url: details.downloads.client.url.clone(),
            dest_path: client_jar_path,
            expected_sha1: Some(details.downloads.client.sha1.clone()),
            stage: "client".to_string(),
            display_name: format!("{}.jar", details.id),
        });
    }

    // 2. İşletim sistemi kurallarına göre filtrelenmiş kütüphaneler ve native `.jar` dosyaları
    let libraries_dir = game_dir.join("libraries");
    for lib in &details.libraries {
        if !library_allowed_for_os(lib.rules.as_deref(), os_name, arch) {
            continue;
        }

        let Some(downloads) = &lib.downloads else {
            continue;
        };

        // 2a. Ana kütüphane (veya modern 1.19+ sürümlerdeki natives-windows artifact'i)
        if let Some(artifact) = &downloads.artifact {
            validate_mojang_url(&artifact.url)?;
            let rel_path = match &artifact.path {
                Some(p) if !p.is_empty() => p.clone(),
                _ => maven_name_to_relative_path(&lib.name)?,
            };
            let dest_path = safe_join_relative(&libraries_dir, &rel_path)?;
            if seen_paths.insert(dest_path.clone()) {
                let stage = if rel_path.contains("natives") || lib.name.contains("natives") {
                    "natives"
                } else {
                    "libraries"
                };
                let display_name = dest_path
                    .file_name()
                    .map(|f| f.to_string_lossy().into_owned())
                    .unwrap_or_else(|| lib.name.clone());

                tasks.push(DownloadTask {
                    url: artifact.url.clone(),
                    dest_path,
                    expected_sha1: Some(artifact.sha1.clone()),
                    stage: stage.to_string(),
                    display_name,
                });
            }
        }

        // 2b. Eski sürümlerde (1.8-1.18) `natives` + `classifiers` ile tanımlanan Windows native `.jar`'ları
        if let (Some(natives_map), Some(classifiers)) = (&lib.natives, &downloads.classifiers) {
            if let Some(raw_classifier_key) = natives_map.get(os_name) {
                let classifier_key = raw_classifier_key.replace("${arch}", arch_bits);
                if let Some(native_artifact) = classifiers.get(&classifier_key) {
                    validate_mojang_url(&native_artifact.url)?;
                    let rel_path = match &native_artifact.path {
                        Some(p) if !p.is_empty() => p.clone(),
                        _ => {
                            let base_rel = maven_name_to_relative_path(&lib.name)?;
                            base_rel.replace(".jar", &format!("-{classifier_key}.jar"))
                        }
                    };
                    let dest_path = safe_join_relative(&libraries_dir, &rel_path)?;
                    if seen_paths.insert(dest_path.clone()) {
                        let display_name = dest_path
                            .file_name()
                            .map(|f| f.to_string_lossy().into_owned())
                            .unwrap_or_else(|| classifier_key.clone());

                        tasks.push(DownloadTask {
                            url: native_artifact.url.clone(),
                            dest_path,
                            expected_sha1: Some(native_artifact.sha1.clone()),
                            stage: "natives".to_string(),
                            display_name,
                        });
                    }
                }
            }
        }
    }

    // 3. Asset nesneleri (`assets/objects/<hh>/<hash>`) — aynı hash'e sahip kayıtlar tekilleştirilir
    let objects_dir = game_dir.join("assets").join("objects");
    let mut sorted_assets: Vec<(&String, &AssetObject)> = asset_index.objects.iter().collect();
    sorted_assets.sort_by(|a, b| a.0.cmp(b.0));

    for (logical_name, asset) in sorted_assets {
        let hash = asset.hash.trim();
        if hash.len() < 2 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(KernoError::InvalidManifestPath(hash.to_string()));
        }

        let prefix = &hash[0..2];
        let dest_path = objects_dir.join(prefix).join(hash);
        if seen_paths.insert(dest_path.clone()) {
            let url = format!("{RESOURCES_BASE_URL}/{prefix}/{hash}");
            validate_mojang_url(&url)?;
            tasks.push(DownloadTask {
                url,
                dest_path,
                expected_sha1: Some(hash.to_string()),
                stage: "assets".to_string(),
                display_name: logical_name.clone(),
            });
        }
    }

    Ok(tasks)
}

/// İşletim sistemine uygun kütüphane `.jar` yollarını + istemci `.jar` yolunu (`-cp` için) döner.
pub fn resolve_classpath_jars(
    game_dir: &Path,
    details: &VersionDetails,
) -> Result<Vec<PathBuf>, KernoError> {
    let os_name = current_mojang_os_name();
    let arch = current_mojang_arch();
    let libraries_dir = game_dir.join("libraries");

    let mut jars = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();

    for lib in &details.libraries {
        if !library_allowed_for_os(lib.rules.as_deref(), os_name, arch) {
            continue;
        }
        let Some(downloads) = &lib.downloads else {
            continue;
        };
        if let Some(artifact) = &downloads.artifact {
            let rel_path = match &artifact.path {
                Some(p) if !p.is_empty() => p.clone(),
                _ => maven_name_to_relative_path(&lib.name)?,
            };
            let full_path = safe_join_relative(&libraries_dir, &rel_path)?;
            if seen.insert(full_path.clone()) {
                jars.push(full_path);
            }
        }
    }

    let client_jar = safe_join_relative(
        game_dir,
        &format!("versions/{}/{}.jar", details.id, details.id),
    )?;
    if seen.insert(client_jar.clone()) {
        jars.push(client_jar);
    }

    Ok(jars)
}

/// Mevcut işletim sistemi için çıkarılacak native `.jar` yollarını döner (hem modern hem eski manifest formatı).
pub fn resolve_native_jars(
    game_dir: &Path,
    details: &VersionDetails,
) -> Result<Vec<PathBuf>, KernoError> {
    let os_name = current_mojang_os_name();
    let arch = current_mojang_arch();
    let arch_bits = current_arch_bits();
    let libraries_dir = game_dir.join("libraries");

    let mut native_jars = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();

    for lib in &details.libraries {
        if !library_allowed_for_os(lib.rules.as_deref(), os_name, arch) {
            continue;
        }
        let Some(downloads) = &lib.downloads else {
            continue;
        };

        // Modern 1.19+ sürümlerde native kütüphaneler doğrudan `artifact` içinde gelir
        if let Some(artifact) = &downloads.artifact {
            let rel_path = match &artifact.path {
                Some(p) if !p.is_empty() => p.clone(),
                _ => maven_name_to_relative_path(&lib.name)?,
            };
            if rel_path.contains("natives") || lib.name.contains("natives") {
                let full_path = safe_join_relative(&libraries_dir, &rel_path)?;
                if seen.insert(full_path.clone()) {
                    native_jars.push(full_path);
                }
            }
        }

        // Eski 1.8-1.18 sürümlerde `natives` + `classifiers` altında gelir
        if let (Some(natives_map), Some(classifiers)) = (&lib.natives, &downloads.classifiers) {
            if let Some(raw_classifier_key) = natives_map.get(os_name) {
                let classifier_key = raw_classifier_key.replace("${arch}", arch_bits);
                if let Some(native_artifact) = classifiers.get(&classifier_key) {
                    let rel_path = match &native_artifact.path {
                        Some(p) if !p.is_empty() => p.clone(),
                        _ => {
                            let base_rel = maven_name_to_relative_path(&lib.name)?;
                            base_rel.replace(".jar", &format!("-{classifier_key}.jar"))
                        }
                    };
                    let full_path = safe_join_relative(&libraries_dir, &rel_path)?;
                    if seen.insert(full_path.clone()) {
                        native_jars.push(full_path);
                    }
                }
            }
        }
    }

    Ok(native_jars)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_library_rules_filter_correctly() {
        let allow_windows = vec![LibraryRule {
            action: "allow".to_string(),
            os: Some(OsRule {
                name: Some("windows".to_string()),
                arch: None,
            }),
        }];
        assert!(library_allowed_for_os(Some(&allow_windows), "windows", "x86_64"));
        assert!(!library_allowed_for_os(Some(&allow_windows), "osx", "x86_64"));

        let allow_all_except_osx = vec![
            LibraryRule {
                action: "allow".to_string(),
                os: None,
            },
            LibraryRule {
                action: "disallow".to_string(),
                os: Some(OsRule {
                    name: Some("osx".to_string()),
                    arch: None,
                }),
            },
        ];
        assert!(library_allowed_for_os(
            Some(&allow_all_except_osx),
            "windows",
            "x86_64"
        ));
        assert!(!library_allowed_for_os(
            Some(&allow_all_except_osx),
            "osx",
            "x86_64"
        ));

        let x86_only = vec![LibraryRule {
            action: "allow".to_string(),
            os: Some(OsRule {
                name: Some("windows".to_string()),
                arch: Some("x86".to_string()),
            }),
        }];
        assert!(!library_allowed_for_os(Some(&x86_only), "windows", "x86_64"));
        assert!(library_allowed_for_os(Some(&x86_only), "windows", "x86"));
    }

    #[test]
    fn build_tasks_filters_os_and_deduplicates_assets() {
        let version_json = r#"{
            "id": "1.21.4",
            "downloads": {
                "client": {
                    "sha1": "1111111111111111111111111111111111111111",
                    "url": "https://piston-data.mojang.com/v1/objects/1111/client.jar"
                }
            },
            "assetIndex": {
                "id": "19",
                "sha1": "2222222222222222222222222222222222222222",
                "url": "https://piston-meta.mojang.com/v1/packages/2222/19.json"
            },
            "libraries": [
                {
                    "name": "org.lwjgl:lwjgl:3.3.3",
                    "downloads": {
                        "artifact": {
                            "path": "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.jar",
                            "sha1": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                            "url": "https://libraries.minecraft.net/org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.jar"
                        }
                    }
                },
                {
                    "name": "org.lwjgl:lwjgl:3.3.3:natives-macos",
                    "rules": [{ "action": "allow", "os": { "name": "osx" } }],
                    "downloads": {
                        "artifact": {
                            "path": "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-macos.jar",
                            "sha1": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                            "url": "https://libraries.minecraft.net/org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-macos.jar"
                        }
                    }
                },
                {
                    "name": "org.lwjgl:lwjgl:3.3.3:natives-windows",
                    "natives": { "windows": "natives-windows-${arch}" },
                    "downloads": {
                        "classifiers": {
                            "natives-windows-64": {
                                "path": "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-windows-64.jar",
                                "sha1": "cccccccccccccccccccccccccccccccccccccccc",
                                "url": "https://libraries.minecraft.net/org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-windows-64.jar"
                            }
                        }
                    }
                }
            ]
        }"#;

        let asset_json = r#"{
            "objects": {
                "icons/icon_16x16.png": { "hash": "abcdef0123456789abcdef0123456789abcdef01" },
                "icons/duplicate_icon.png": { "hash": "abcdef0123456789abcdef0123456789abcdef01" }
            }
        }"#;

        let details = parse_version_details(version_json).expect("parse version");
        let assets = parse_asset_index(asset_json).expect("parse assets");

        let tasks = build_version_download_tasks_for_platform(
            Path::new("C:/test/mc_data"),
            &details,
            &assets,
            "windows",
            "x86_64",
            "64",
        )
        .expect("build tasks");

        // 1 client + 1 common lib + 1 windows native + 1 deduplicated asset = 4 görev
        assert_eq!(tasks.len(), 4);
        assert!(tasks.iter().any(|t| t.stage == "client"));
        assert!(tasks.iter().any(|t| t.stage == "libraries"));
        assert!(tasks.iter().any(|t| t.stage == "natives"));
        assert_eq!(tasks.iter().filter(|t| t.stage == "assets").count(), 1);
        assert!(!tasks.iter().any(|t| t.display_name.contains("macos")));
    }

    #[test]
    fn safe_join_blocks_path_traversal() {
        let base = Path::new("C:/Kerno/mc_data");
        assert!(safe_join_relative(base, "org/lwjgl/test.jar").is_ok());
        assert!(safe_join_relative(base, "../disari.jar").is_err());
        assert!(safe_join_relative(base, "bin/../../disari.jar").is_err());
        assert!(safe_join_relative(base, "/etc/passwd").is_err());
        assert!(safe_join_relative(base, r"\Windows\System32\cmd.exe").is_err());
        assert!(safe_join_relative(base, r"C:\Windows\System32\cmd.exe").is_err());
        assert!(safe_join_relative(base, "C:relative.dll").is_err());
    }

    #[test]
    fn parses_required_java_spec_with_component_and_legacy_fallback() {
        let modern = r#"{ "id": "26.4.1", "javaVersion": { "component": "java-runtime-epsilon", "majorVersion": 25 } }"#;
        let modern_spec = parse_required_java_spec(modern).expect("modern");
        assert_eq!(modern_spec.component, "java-runtime-epsilon");
        assert_eq!(modern_spec.major_version, 25);

        let delta = r#"{ "id": "1.21.4", "javaVersion": { "component": "java-runtime-delta", "majorVersion": 21 } }"#;
        assert_eq!(parse_required_java_major(delta).expect("delta"), 21);

        let legacy = r#"{ "id": "1.8.9" }"#;
        let legacy_spec = parse_required_java_spec(legacy).expect("legacy");
        assert_eq!(legacy_spec.component, "jre-legacy");
        assert_eq!(legacy_spec.major_version, 8);

        assert!(parse_required_java_spec("{ bozuk json").is_err());
    }

    #[test]
    fn parses_runtime_all_and_files_manifest_safely() {
        let all_json = r#"{
            "windows-x64": {
                "java-runtime-epsilon": [
                    {
                        "manifest": {
                            "sha1": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                            "size": 1234,
                            "url": "https://piston-meta.mojang.com/v1/packages/aaaa/manifest.json"
                        }
                    }
                ],
                "empty-comp": []
            }
        }"#;

        let link = parse_runtime_all_manifest(all_json, "windows-x64", "java-runtime-epsilon")
            .expect("find epsilon");
        assert_eq!(
            link.url,
            "https://piston-meta.mojang.com/v1/packages/aaaa/manifest.json"
        );

        assert!(matches!(
            parse_runtime_all_manifest(all_json, "windows-x64", "empty-comp"),
            Err(KernoError::RuntimeComponentNotFound(_))
        ));
        assert!(matches!(
            parse_runtime_all_manifest(all_json, "windows-x64", "../evil"),
            Err(KernoError::InvalidRuntimeComponent(_))
        ));

        let files_manifest = r#"{
            "files": {
                "bin": { "type": "directory" },
                "bin/java.exe": {
                    "type": "file",
                    "executable": true,
                    "downloads": {
                        "raw": {
                            "sha1": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                            "size": 45000,
                            "url": "https://piston-data.mojang.com/v1/objects/bbbb/java.exe"
                        }
                    }
                },
                "lib/symlink_entry": {
                    "type": "link",
                    "target": "../something"
                },
                "weird/unknown_type": {
                    "type": "socket"
                }
            }
        }"#;

        let base = Path::new("C:/Kerno/mc_data/runtimes/java-runtime-epsilon");
        let plan = build_runtime_download_plan(base, files_manifest).expect("build plan");
        assert_eq!(plan.directories.len(), 1);
        assert_eq!(plan.files.len(), 1);
        assert_eq!(plan.total_bytes, 45000);
        assert_eq!(plan.files[0].task.display_name, "bin/java.exe");
    }

    #[test]
    fn runtime_manifest_rejects_traversal_drive_letter_and_disallowed_host() {
        let base = Path::new("C:/Kerno/mc_data/runtimes/java-runtime-epsilon");

        let traversal = r#"{
            "files": {
                "../escape.exe": {
                    "type": "file",
                    "downloads": {
                        "raw": {
                            "sha1": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                            "size": 100,
                            "url": "https://piston-data.mojang.com/v1/objects/bbbb/escape.exe"
                        }
                    }
                }
            }
        }"#;
        assert!(matches!(
            build_runtime_download_plan(base, traversal),
            Err(KernoError::InvalidManifestPath(_))
        ));

        let drive_letter = r#"{
            "files": {
                "C:\\Windows\\evil.dll": {
                    "type": "file",
                    "downloads": {
                        "raw": {
                            "sha1": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                            "size": 100,
                            "url": "https://piston-data.mojang.com/v1/objects/bbbb/evil.dll"
                        }
                    }
                }
            }
        }"#;
        assert!(matches!(
            build_runtime_download_plan(base, drive_letter),
            Err(KernoError::InvalidManifestPath(_))
        ));

        let bad_host = r#"{
            "files": {
                "bin/java.exe": {
                    "type": "file",
                    "downloads": {
                        "raw": {
                            "sha1": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                            "size": 100,
                            "url": "https://evil.example.com/java.exe"
                        }
                    }
                }
            }
        }"#;
        assert!(matches!(
            build_runtime_download_plan(base, bad_host),
            Err(KernoError::DisallowedHost(_))
        ));
    }
}
