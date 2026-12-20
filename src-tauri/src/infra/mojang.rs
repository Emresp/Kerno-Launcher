//! Resmi Mojang sürüm manifestini çekme ve kararlı (`release`) sürümleri ayrıştırma.

use std::time::Duration;

use serde::Deserialize;

use crate::error::KernoError;
use crate::models::VersionSummary;

/// PLAN.md Bölüm 2 kapsamında izin verilen resmi Mojang manifest adresi.
const VERSION_MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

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
}

/// Resmi Mojang sunucusundan yalnızca kararlı (`release`) sürümleri çeker.
pub async fn fetch_release_versions() -> Result<Vec<VersionSummary>, KernoError> {
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(15))
        .user_agent("Kerno-Launcher/0.1.0")
        .build()
        .map_err(|_| KernoError::NetworkUnavailable)?;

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

    let releases = manifest
        .versions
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
