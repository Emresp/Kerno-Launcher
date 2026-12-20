//! Sistemde uygun Java sürümü tespiti (`JAVA_HOME`, `PATH` ve yaygın Windows JDK/JRE dizinleri).

use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use crate::error::KernoError;
use crate::models::JavaVersionStatus;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaInstallation {
    pub path: PathBuf,
    pub major_version: u32,
}

/// `java -version` çıktısından ana sürüm numarasını (8, 17, 21 vb.) ayrıştırır.
pub fn parse_java_major_version(output: &str) -> Option<u32> {
    for line in output.lines() {
        let lower = line.to_ascii_lowercase();
        if !lower.contains("version") {
            continue;
        }
        if let Some(version_token) = extract_quoted_token(line) {
            if let Some(major) = parse_version_token(version_token) {
                return Some(major);
            }
        }
    }

    // Yedek: tırnak içindeki ilk sürüm benzeri ifadeyi kontrol et
    if let Some(version_token) = extract_quoted_token(output) {
        return parse_version_token(version_token);
    }

    None
}

fn extract_quoted_token(text: &str) -> Option<&str> {
    let start = text.find('"')?;
    let rest = &text[start + 1..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn parse_version_token(token: &str) -> Option<u32> {
    let parts: Vec<&str> = token
        .trim()
        .split(|c| c == '.' || c == '-' || c == '_' || c == '+')
        .filter(|s| !s.is_empty())
        .collect();

    if parts.is_empty() {
        return None;
    }

    let first = parts[0].parse::<u32>().ok()?;
    if first == 1 {
        // Java 8 ve öncesi: "1.8.0_421" -> 8
        parts.get(1)?.parse::<u32>().ok()
    } else {
        Some(first)
    }
}

/// Aday Java ikilisi için `java -version` çalıştırıp ana sürümü tespit eder.
/// Kabuk (cmd/powershell) kullanılmaz; doğrudan `std::process::Command` ile çağrılır.
pub fn probe_java_version(java_exe: &Path) -> Option<u32> {
    if !java_exe.is_file() {
        return None;
    }

    let mut cmd = Command::new(java_exe);
    cmd.arg("-version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd.output().ok()?;
    let mut combined = String::from_utf8_lossy(&output.stderr).into_owned();
    combined.push('\n');
    combined.push_str(&String::from_utf8_lossy(&output.stdout));

    parse_java_major_version(&combined)
}

/// Sistemdeki tüm olası `java.exe` / `java` aday yollarını toplar.
pub fn discover_java_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();

    let exe_name = if cfg!(target_os = "windows") {
        "java.exe"
    } else {
        "java"
    };

    let mut push_candidate = |path: PathBuf| {
        if !path.is_file() {
            return;
        }
        let normalized = fs::canonicalize(&path).unwrap_or(path);
        if seen.insert(normalized.clone()) {
            candidates.push(normalized);
        }
    };

    // 1. JAVA_HOME
    if let Ok(java_home) = env::var("JAVA_HOME") {
        let bin = PathBuf::from(&java_home).join("bin");
        push_candidate(bin.join(exe_name));
    }

    // 2. PATH
    if let Some(path_os) = env::var_os("PATH") {
        for dir in env::split_paths(&path_os) {
            push_candidate(dir.join(exe_name));
            #[cfg(target_os = "windows")]
            {
                let javaw = dir.join("javaw.exe");
                if javaw.is_file() {
                    push_candidate(dir.join("java.exe"));
                }
            }
        }
    }

    // 3. Yaygın Windows JDK/JRE kurulum dizinleri
    #[cfg(target_os = "windows")]
    {
        let mut vendor_roots: Vec<PathBuf> = vec![
            PathBuf::from(r"C:\Program Files\Java"),
            PathBuf::from(r"C:\Program Files\Eclipse Adoptium"),
            PathBuf::from(r"C:\Program Files\AdoptOpenJDK"),
            PathBuf::from(r"C:\Program Files\Microsoft"),
            PathBuf::from(r"C:\Program Files\Zulu"),
            PathBuf::from(r"C:\Program Files\Amazon Corretto"),
            PathBuf::from(r"C:\Program Files\BellSoft"),
            PathBuf::from(r"C:\Program Files\Temurin"),
            PathBuf::from(r"C:\Program Files (x86)\Java"),
        ];

        if let Ok(local_app_data) = env::var("LOCALAPPDATA") {
            vendor_roots.push(PathBuf::from(&local_app_data).join("Programs").join("Eclipse Adoptium"));
            vendor_roots.push(PathBuf::from(&local_app_data).join("Programs").join("Java"));
        }
        if let Ok(user_profile) = env::var("USERPROFILE") {
            vendor_roots.push(PathBuf::from(&user_profile).join(".jdks"));
        }

        for root in vendor_roots {
            if !root.is_dir() {
                continue;
            }
            push_candidate(root.join("bin").join(exe_name));
            if let Ok(entries) = fs::read_dir(&root) {
                for entry in entries.flatten() {
                    let sub = entry.path();
                    if sub.is_dir() {
                        push_candidate(sub.join("bin").join(exe_name));
                        push_candidate(sub.join("jre").join("bin").join(exe_name));
                    }
                }
            }
        }
    }

    candidates
}

/// Bulunan Java kurulumları arasından istenen ana sürüme en uygun olanı seçer.
/// Önce tam eşleşme (`== required_major`), yoksa en küçük uyumlu üst sürüm (`> required_major`).
pub fn select_best_java(
    installations: &[JavaInstallation],
    required_major: u32,
) -> Result<JavaInstallation, KernoError> {
    if installations.is_empty() {
        return Err(KernoError::JavaNotFound {
            required: required_major,
        });
    }

    if let Some(exact) = installations
        .iter()
        .find(|j| j.major_version == required_major)
    {
        return Ok(exact.clone());
    }

    let mut compatible: Vec<&JavaInstallation> = installations
        .iter()
        .filter(|j| j.major_version >= required_major)
        .collect();
    compatible.sort_by_key(|j| j.major_version);

    if let Some(best) = compatible.first() {
        return Ok((*best).clone());
    }

    let mut found_versions: Vec<u32> = installations.iter().map(|j| j.major_version).collect();
    found_versions.sort_unstable();
    found_versions.dedup();
    let found_str = found_versions
        .into_iter()
        .map(|v| format!("Java {v}"))
        .collect::<Vec<_>>()
        .join(", ");

    Err(KernoError::IncompatibleJava {
        required: required_major,
        found: found_str,
    })
}

/// Sistemde tespit edilebilen tüm geçerli Java kurulumlarını döner.
pub fn discover_all_java_installations() -> Vec<JavaInstallation> {
    let candidates = discover_java_candidates();
    let mut installations = Vec::new();

    for path in candidates {
        if let Some(major_version) = probe_java_version(&path) {
            installations.push(JavaInstallation {
                path,
                major_version,
            });
        }
    }

    installations
}

/// Önbellekteki/tespit edilen Java listesini belirli bir sürüm gereksinimine göre değerlendirir.
pub fn evaluate_java_status(
    version_id: &str,
    required_major: u32,
    installations: &[JavaInstallation],
) -> JavaVersionStatus {
    let mut installed_majors: Vec<u32> = installations.iter().map(|j| j.major_version).collect();
    installed_majors.sort_unstable();
    installed_majors.dedup();

    match select_best_java(installations, required_major) {
        Ok(best) => JavaVersionStatus {
            version_id: version_id.to_string(),
            status: "ready".to_string(),
            compatible: true,
            required_major,
            detected_major: Some(best.major_version),
            installed_majors,
            selected_path: Some(best.path.to_string_lossy().into_owned()),
        },
        Err(KernoError::IncompatibleJava { .. }) => JavaVersionStatus {
            version_id: version_id.to_string(),
            status: "mismatch".to_string(),
            compatible: false,
            required_major,
            detected_major: installed_majors.last().copied(),
            installed_majors,
            selected_path: None,
        },
        Err(_) => JavaVersionStatus {
            version_id: version_id.to_string(),
            status: "missing".to_string(),
            compatible: false,
            required_major,
            detected_major: None,
            installed_majors,
            selected_path: None,
        },
    }
}

/// Sistemde `required_major` gereksinimini karşılayan en uygun Java kurulumunu döner.
pub fn find_compatible_java(required_major: u32) -> Result<JavaInstallation, KernoError> {
    let installations = discover_all_java_installations();
    select_best_java(&installations, required_major)
}

/// IPC `check_java(required_major)` komutu için uyumlu Java yolunu (varsa) döner.
pub fn check_java_path(required_major: u32) -> Option<String> {
    find_compatible_java(required_major)
        .ok()
        .map(|j| j.path.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_java_8_17_21_and_ea_version_outputs() {
        let java8 = "java version \"1.8.0_421\"\nJava(TM) SE Runtime Environment (build 1.8.0_421-b09)";
        assert_eq!(parse_java_major_version(java8), Some(8));

        let java17 = "openjdk version \"17.0.12\" 2024-07-16\nOpenJDK Runtime Environment Temurin-17.0.12+7";
        assert_eq!(parse_java_major_version(java17), Some(17));

        let java21 = "openjdk version \"21.0.5\" 2024-10-15 LTS\nOpenJDK 64-Bit Server VM";
        assert_eq!(parse_java_major_version(java21), Some(21));

        let java22_ea = "openjdk version \"22-ea\" 2024-03-19";
        assert_eq!(parse_java_major_version(java22_ea), Some(22));

        assert_eq!(parse_java_major_version("no version here"), None);
    }

    #[test]
    fn selects_exact_or_lowest_compatible_java_and_rejects_older() {
        let installs = vec![
            JavaInstallation {
                path: PathBuf::from(r"C:\Java\jdk-17\bin\java.exe"),
                major_version: 17,
            },
            JavaInstallation {
                path: PathBuf::from(r"C:\Java\jdk-21\bin\java.exe"),
                major_version: 21,
            },
        ];

        let exact_17 = select_best_java(&installs, 17).expect("exact 17");
        assert_eq!(exact_17.major_version, 17);

        let compat_16 = select_best_java(&installs, 16).expect("lowest >= 16");
        assert_eq!(compat_16.major_version, 17);

        let err_25 = select_best_java(&installs, 25).expect_err("25 unavailable");
        assert!(matches!(
            err_25,
            KernoError::IncompatibleJava { required: 25, .. }
        ));

        let err_empty = select_best_java(&[], 21).expect_err("no java");
        assert!(matches!(err_empty, KernoError::JavaNotFound { required: 21 }));
    }

    #[test]
    fn evaluates_java_status_ready_mismatch_and_missing() {
        let installs = vec![
            JavaInstallation {
                path: PathBuf::from(r"C:\Java\jdk-17\bin\java.exe"),
                major_version: 17,
            },
            JavaInstallation {
                path: PathBuf::from(r"C:\Java\jdk-21\bin\java.exe"),
                major_version: 21,
            },
        ];

        let ready_exact = evaluate_java_status("1.21.4", 21, &installs);
        assert_eq!(ready_exact.status, "ready");
        assert!(ready_exact.compatible);
        assert_eq!(ready_exact.required_major, 21);
        assert_eq!(ready_exact.detected_major, Some(21));
        assert_eq!(ready_exact.installed_majors, vec![17, 21]);
        assert!(ready_exact.selected_path.is_some());

        let ready_higher = evaluate_java_status("1.16.5", 8, &installs);
        assert_eq!(ready_higher.status, "ready");
        assert!(ready_higher.compatible);
        assert_eq!(ready_higher.detected_major, Some(17));

        let mismatch = evaluate_java_status("26.1", 25, &installs);
        assert_eq!(mismatch.status, "mismatch");
        assert!(!mismatch.compatible);
        assert_eq!(mismatch.required_major, 25);
        assert_eq!(mismatch.detected_major, Some(21));
        assert!(mismatch.selected_path.is_none());

        let missing = evaluate_java_status("1.21.4", 21, &[]);
        assert_eq!(missing.status, "missing");
        assert!(!missing.compatible);
        assert_eq!(missing.detected_major, None);
        assert!(missing.installed_majors.is_empty());
    }
}
