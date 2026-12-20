//! Sistemde uygun Java sürümü tespiti (`JAVA_HOME`, `PATH` ve yaygın Windows JDK/JRE dizinleri).

use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use crate::error::KernoError;
use crate::infra::mojang::{safe_join_relative, validate_runtime_component, RequiredJavaSpec};
use crate::models::{JavaVersionStatus, ManagedRuntimeInfo};

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaInstallation {
    pub path: PathBuf,
    pub major_version: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedJava {
    pub installation: JavaInstallation,
    /// `"system"` veya `"managed"`
    pub source: &'static str,
}

pub fn java_executable_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "java.exe"
    } else {
        "java"
    }
}

/// Yönetilen runtime içindeki `mc_data/runtimes/<component>/bin/java.exe` yolunu güvenli biçimde döner.
pub fn managed_java_exe_path(game_dir: &Path, component: &str) -> Result<PathBuf, KernoError> {
    let valid = validate_runtime_component(component)?;
    safe_join_relative(
        game_dir,
        &format!("runtimes/{valid}/bin/{}", java_executable_name()),
    )
}

/// Diskteki `mc_data/runtimes/<component>/bin/java.exe` dosyasını çalıştırıp ana sürümünü doğrular.
pub fn probe_managed_runtime(game_dir: &Path, component: &str) -> Option<JavaInstallation> {
    let exe_path = managed_java_exe_path(game_dir, component).ok()?;
    let major_version = probe_java_version(&exe_path)?;
    Some(JavaInstallation {
        path: exe_path,
        major_version,
    })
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

/// Öncelik sırasına göre uygun Java kurulumunu çözer:
/// 1. Önce önbellekteki sistem Java kurulumlarında uygun sürümü arar (`"system"`).
/// 2. Sistemde yoksa `mc_data/runtimes/<component>/bin/java.exe` yönetilen runtime'ını kontrol eder (`"managed"`).
pub fn resolve_best_java_with_managed(
    system_installations: &[JavaInstallation],
    managed_installation: Option<&JavaInstallation>,
    required_major: u32,
) -> Result<ResolvedJava, KernoError> {
    if let Ok(system_best) = select_best_java(system_installations, required_major) {
        return Ok(ResolvedJava {
            installation: system_best,
            source: "system",
        });
    }

    if let Some(managed) = managed_installation {
        if managed.major_version >= required_major {
            return Ok(ResolvedJava {
                installation: managed.clone(),
                source: "managed",
            });
        }
    }

    let mut found_versions: Vec<u32> = system_installations
        .iter()
        .map(|j| j.major_version)
        .collect();
    if let Some(managed) = managed_installation {
        found_versions.push(managed.major_version);
    }

    if found_versions.is_empty() {
        return Err(KernoError::JavaNotFound {
            required: required_major,
        });
    }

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

/// Sistem ve yönetilen Java kurulumlarını belirli bir Minecraft sürümünün gereksinimine göre değerlendirir.
pub fn evaluate_java_status(
    version_id: &str,
    required: &RequiredJavaSpec,
    system_installations: &[JavaInstallation],
    managed_installation: Option<&JavaInstallation>,
) -> JavaVersionStatus {
    let mut installed_majors: Vec<u32> = system_installations
        .iter()
        .map(|j| j.major_version)
        .collect();
    installed_majors.sort_unstable();
    installed_majors.dedup();

    match resolve_best_java_with_managed(
        system_installations,
        managed_installation,
        required.major_version,
    ) {
        Ok(resolved) => JavaVersionStatus {
            version_id: version_id.to_string(),
            status: "ready".to_string(),
            compatible: true,
            required_major: required.major_version,
            required_component: required.component.clone(),
            detected_major: Some(resolved.installation.major_version),
            source: Some(resolved.source.to_string()),
            installed_majors,
            selected_path: Some(resolved.installation.path.to_string_lossy().into_owned()),
        },
        Err(KernoError::IncompatibleJava { .. }) => {
            let detected_major = installed_majors
                .last()
                .copied()
                .or_else(|| managed_installation.map(|m| m.major_version));
            JavaVersionStatus {
                version_id: version_id.to_string(),
                status: "mismatch".to_string(),
                compatible: false,
                required_major: required.major_version,
                required_component: required.component.clone(),
                detected_major,
                source: None,
                installed_majors,
                selected_path: None,
            }
        }
        Err(_) => JavaVersionStatus {
            version_id: version_id.to_string(),
            status: "missing".to_string(),
            compatible: false,
            required_major: required.major_version,
            required_component: required.component.clone(),
            detected_major: None,
            source: None,
            installed_majors,
            selected_path: None,
        },
    }
}

/// Bir klasörün toplam disk boyutunu (bayt) sembolik bağlantıları takip etmeden yinelemeli hesaplar.
pub fn directory_size_bytes(root: &Path) -> u64 {
    let mut total: u64 = 0;
    let mut stack = vec![root.to_path_buf()];

    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                stack.push(path);
            } else if meta.is_file() {
                total = total.saturating_add(meta.len());
            }
        }
    }

    total
}

/// `game_dir/runtimes/` altındaki Kerno tarafından yönetilen Java kurulumlarını listeler.
pub fn list_managed_runtimes_in_dir(game_dir: &Path) -> Vec<ManagedRuntimeInfo> {
    let runtimes_dir = game_dir.join("runtimes");
    let Ok(entries) = fs::read_dir(&runtimes_dir) else {
        return Vec::new();
    };

    let mut runtimes = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name_os) = path.file_name() else {
            continue;
        };
        let component = name_os.to_string_lossy().into_owned();
        if validate_runtime_component(&component).is_err() {
            continue;
        }

        let java_exe = path.join("bin").join(java_executable_name());
        let major_version = if java_exe.is_file() {
            probe_java_version(&java_exe)
        } else {
            None
        };
        let size_bytes = directory_size_bytes(&path);

        runtimes.push(ManagedRuntimeInfo {
            component,
            major_version,
            size_bytes,
            valid: major_version.is_some(),
            java_path: java_exe.to_string_lossy().into_owned(),
        });
    }

    runtimes.sort_by(|a, b| a.component.cmp(&b.component));
    runtimes
}

/// Yalnızca `game_dir/runtimes/<component>` alt klasörünü sıkı yol doğrulamasıyla siler.
pub fn delete_managed_runtime_in_dir(game_dir: &Path, component: &str) -> Result<(), KernoError> {
    let valid = validate_runtime_component(component)?;
    let runtimes_dir = game_dir.join("runtimes");
    let target_dir = safe_join_relative(&runtimes_dir, valid)?;

    if target_dir.parent() != Some(runtimes_dir.as_path()) {
        return Err(KernoError::InvalidRuntimeComponent(component.to_string()));
    }

    if !target_dir.is_dir() {
        return Err(KernoError::RuntimeComponentNotFound(valid.to_string()));
    }

    fs::remove_dir_all(&target_dir)
        .map_err(|e| KernoError::Io(format!("{}: {e}", target_dir.display())))?;
    Ok(())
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
    fn evaluates_java_status_priority_system_over_managed_and_fallback() {
        let system_installs = vec![
            JavaInstallation {
                path: PathBuf::from(r"C:\Java\jdk-17\bin\java.exe"),
                major_version: 17,
            },
            JavaInstallation {
                path: PathBuf::from(r"C:\Java\jdk-21\bin\java.exe"),
                major_version: 21,
            },
        ];
        let managed_21 = JavaInstallation {
            path: PathBuf::from(r"C:\Kerno\mc_data\runtimes\java-runtime-delta\bin\java.exe"),
            major_version: 21,
        };
        let managed_25 = JavaInstallation {
            path: PathBuf::from(r"C:\Kerno\mc_data\runtimes\java-runtime-epsilon\bin\java.exe"),
            major_version: 25,
        };

        let spec_21 = RequiredJavaSpec {
            component: "java-runtime-delta".to_string(),
            major_version: 21,
        };
        let spec_25 = RequiredJavaSpec {
            component: "java-runtime-epsilon".to_string(),
            major_version: 25,
        };

        // 1. Hem sistem hem yönetilen uyumluysa ÖNCE sistem seçilmeli
        let prefer_system = evaluate_java_status("1.21.4", &spec_21, &system_installs, Some(&managed_21));
        assert_eq!(prefer_system.status, "ready");
        assert!(prefer_system.compatible);
        assert_eq!(prefer_system.source.as_deref(), Some("system"));
        assert_eq!(prefer_system.detected_major, Some(21));
        assert_eq!(prefer_system.required_component, "java-runtime-delta");

        // 2. Sistem yetersizse (21 < 25) yönetilen Kerno runtime devreye girmeli
        let fallback_managed = evaluate_java_status("26.4.1", &spec_25, &system_installs, Some(&managed_25));
        assert_eq!(fallback_managed.status, "ready");
        assert!(fallback_managed.compatible);
        assert_eq!(fallback_managed.source.as_deref(), Some("managed"));
        assert_eq!(fallback_managed.detected_major, Some(25));
        assert_eq!(fallback_managed.required_component, "java-runtime-epsilon");

        // 3. İkisi de yetersizse mismatch + component dönmeli
        let mismatch = evaluate_java_status("26.4.1", &spec_25, &system_installs, None);
        assert_eq!(mismatch.status, "mismatch");
        assert!(!mismatch.compatible);
        assert_eq!(mismatch.source, None);
        assert_eq!(mismatch.required_major, 25);
        assert_eq!(mismatch.required_component, "java-runtime-epsilon");
        assert_eq!(mismatch.detected_major, Some(21));

        // 4. Hiç Java yoksa missing + component dönmeli
        let missing = evaluate_java_status("1.21.4", &spec_21, &[], None);
        assert_eq!(missing.status, "missing");
        assert!(!missing.compatible);
        assert_eq!(missing.source, None);
        assert_eq!(missing.detected_major, None);
        assert_eq!(missing.required_component, "java-runtime-delta");
    }

    #[test]
    fn managed_runtime_list_and_safe_delete_protect_outside_paths() {
        use std::time::{SystemTime, UNIX_EPOCH};

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        let temp_root = std::env::temp_dir().join(format!("kerno_java_rt_test_şğü_{nanos}"));
        let target_rt = temp_root.join("runtimes").join("java-runtime-epsilon");
        let sibling_rt = temp_root.join("runtimes").join("java-runtime-delta");
        let outside_dir = temp_root.join("versions");

        fs::create_dir_all(target_rt.join("bin")).expect("create target");
        fs::create_dir_all(sibling_rt.join("bin")).expect("create sibling");
        fs::create_dir_all(&outside_dir).expect("create outside");
        fs::write(target_rt.join("bin").join("dummy.bin"), vec![0u8; 2048]).expect("write bytes");
        fs::write(sibling_rt.join("bin").join("keep.bin"), vec![0u8; 512]).expect("write sibling");

        let listed = list_managed_runtimes_in_dir(&temp_root);
        assert_eq!(listed.len(), 2);
        let eps = listed
            .iter()
            .find(|r| r.component == "java-runtime-epsilon")
            .expect("epsilon listed");
        assert_eq!(eps.size_bytes, 2048);

        // Tehlikeli bileşen adları kesinlikle reddedilmeli
        assert!(matches!(
            delete_managed_runtime_in_dir(&temp_root, "../versions"),
            Err(KernoError::InvalidRuntimeComponent(_))
        ));
        assert!(matches!(
            delete_managed_runtime_in_dir(&temp_root, r"C:\Windows"),
            Err(KernoError::InvalidRuntimeComponent(_))
        ));
        assert!(matches!(
            delete_managed_runtime_in_dir(&temp_root, "java-runtime-epsilon/bin"),
            Err(KernoError::InvalidRuntimeComponent(_))
        ));
        assert!(outside_dir.is_dir(), "dış klasör asla silinmemeli");

        // Geçerli bileşen güvenle silinmeli, kardeş runtime korunmalı
        delete_managed_runtime_in_dir(&temp_root, "java-runtime-epsilon")
            .expect("delete valid runtime");
        assert!(!target_rt.exists());
        assert!(sibling_rt.is_dir());
        assert!(outside_dir.is_dir());

        let _ = fs::remove_dir_all(&temp_root);
    }
}
