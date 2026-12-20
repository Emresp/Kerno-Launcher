//! Native `.dll` çıkarma (Zip Slip korumalı), güvenli JVM argüman kurucu ve canlı loglu alt süreç yönetimi.

use std::env;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::thread;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use zip::ZipArchive;

use crate::error::KernoError;
use crate::models::{GameExitEvent, GameLogEvent};

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone)]
pub struct LaunchParams {
    pub java_path: PathBuf,
    pub ram_mb: u32,
    pub natives_dir: PathBuf,
    pub classpath_jars: Vec<PathBuf>,
    pub main_class: String,
    pub username: String,
    pub uuid: String,
    pub version_id: String,
    pub game_dir: PathBuf,
    pub assets_dir: PathBuf,
    pub asset_index_id: String,
}

/// Tek bir native `.jar` arşivinden işletim sistemine uygun dinamik kütüphaneleri (`.dll`)
/// Zip Slip (yol kaçışı) korumasıyla `natives_dir` içine çıkarır.
pub fn extract_natives_from_jar(jar_path: &Path, natives_dir: &Path) -> Result<usize, KernoError> {
    fs::create_dir_all(natives_dir)
        .map_err(|e| KernoError::NativeExtract(format!("{}: {e}", natives_dir.display())))?;

    let canonical_target =
        fs::canonicalize(natives_dir).unwrap_or_else(|_| natives_dir.to_path_buf());

    let file = File::open(jar_path)
        .map_err(|e| KernoError::NativeExtract(format!("{}: {e}", jar_path.display())))?;
    let mut archive = ZipArchive::new(file)
        .map_err(|e| KernoError::NativeExtract(format!("{}: {e}", jar_path.display())))?;

    let mut extracted_count = 0usize;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| KernoError::NativeExtract(e.to_string()))?;

        let raw_name = entry.name().to_string();

        // Zip Slip koruması: hem `enclosed_name()` hem bileşen bazlı yol kaçışı kontrolü
        let enclosed = validate_zip_entry_path(&raw_name, entry.enclosed_name())?;

        if entry.is_dir() {
            continue;
        }

        // META-INF ve native olmayan dosyaları atla
        let lower_path = raw_name.replace('\\', "/").to_ascii_lowercase();
        if lower_path.starts_with("meta-inf/") {
            continue;
        }
        if !is_native_library_file(&lower_path) {
            continue;
        }

        // 64-bit Windows'ta aynı JAR içindeki x86/arm64 alt klasörlerini atla
        if should_skip_wrong_arch_entry(&lower_path) {
            continue;
        }

        let Some(file_name) = enclosed.file_name() else {
            continue;
        };

        let out_path = canonical_target.join(file_name);
        if !out_path.starts_with(&canonical_target) {
            return Err(KernoError::ZipSlipDetected(raw_name));
        }

        let mut out_file = File::create(&out_path)
            .map_err(|e| KernoError::NativeExtract(format!("{}: {e}", out_path.display())))?;
        io::copy(&mut entry, &mut out_file)
            .map_err(|e| KernoError::NativeExtract(format!("{}: {e}", out_path.display())))?;

        extracted_count += 1;
    }

    Ok(extracted_count)
}

/// Birden fazla native `.jar` dosyasını `natives_dir` içine çıkarır.
pub fn extract_natives_from_jars(
    jar_paths: &[PathBuf],
    natives_dir: &Path,
) -> Result<usize, KernoError> {
    fs::create_dir_all(natives_dir)
        .map_err(|e| KernoError::NativeExtract(format!("{}: {e}", natives_dir.display())))?;

    let mut total = 0usize;
    for jar_path in jar_paths {
        if jar_path.is_file() {
            total += extract_natives_from_jar(jar_path, natives_dir)?;
        }
    }
    Ok(total)
}

fn validate_zip_entry_path(
    raw_name: &str,
    enclosed_opt: Option<PathBuf>,
) -> Result<PathBuf, KernoError> {
    if raw_name.contains('\0') {
        return Err(KernoError::ZipSlipDetected(raw_name.to_string()));
    }

    let normalized = raw_name.replace('\\', "/");
    if normalized.starts_with('/') || normalized.contains(':') {
        return Err(KernoError::ZipSlipDetected(raw_name.to_string()));
    }

    for component in Path::new(&normalized).components() {
        match component {
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(KernoError::ZipSlipDetected(raw_name.to_string()));
            }
            Component::CurDir | Component::Normal(_) => {}
        }
    }

    enclosed_opt.ok_or_else(|| KernoError::ZipSlipDetected(raw_name.to_string()))
}

fn is_native_library_file(lower_path: &str) -> bool {
    if cfg!(target_os = "windows") {
        lower_path.ends_with(".dll")
    } else if cfg!(target_os = "macos") {
        lower_path.ends_with(".dylib") || lower_path.ends_with(".jnilib")
    } else {
        lower_path.ends_with(".so")
    }
}

fn should_skip_wrong_arch_entry(lower_path: &str) -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        lower_path.contains("/x86/")
            || lower_path.starts_with("x86/")
            || lower_path.contains("/arm64/")
            || lower_path.starts_with("arm64/")
    }
    #[cfg(target_arch = "x86")]
    {
        lower_path.contains("/x64/")
            || lower_path.starts_with("x64/")
            || lower_path.contains("/arm64/")
            || lower_path.starts_with("arm64/")
    }
    #[cfg(target_arch = "aarch64")]
    {
        lower_path.contains("/x64/")
            || lower_path.starts_with("x64/")
            || lower_path.contains("/x86/")
            || lower_path.starts_with("x86/")
    }
}

/// Shell string birleştirmesi yapmadan `std::process::Command::args` için güvenli `OsString` dizisi kurar.
pub fn build_launch_args(params: &LaunchParams) -> Result<Vec<OsString>, KernoError> {
    let joined_cp = env::join_paths(&params.classpath_jars)
        .map_err(|e| KernoError::ProcessSpawn(format!("Classpath oluşturulamadı: {e}")))?;

    let mut lib_path_arg = OsString::from("-Djava.library.path=");
    lib_path_arg.push(params.natives_dir.as_os_str());

    let args: Vec<OsString> = vec![
        OsString::from(format!("-Xmx{}M", params.ram_mb)),
        lib_path_arg,
        OsString::from("-cp"),
        joined_cp,
        OsString::from(&params.main_class),
        OsString::from("--username"),
        OsString::from(&params.username),
        OsString::from("--version"),
        OsString::from(&params.version_id),
        OsString::from("--gameDir"),
        params.game_dir.as_os_str().to_os_string(),
        OsString::from("--assetsDir"),
        params.assets_dir.as_os_str().to_os_string(),
        OsString::from("--assetIndex"),
        OsString::from(&params.asset_index_id),
        OsString::from("--uuid"),
        OsString::from(&params.uuid),
        OsString::from("--accessToken"),
        OsString::from("0"),
        OsString::from("--userType"),
        OsString::from("legacy"),
        OsString::from("--versionType"),
        OsString::from("release"),
    ];

    Ok(args)
}

/// Minecraft sürecini doğrudan `std::process::Command` ile başlatır; `stdout`/`stderr` satırlarını
/// canlı olarak `on_log` ile iletir ve süreç kapandığında `on_exit` çağırır.
pub fn spawn_minecraft_process<FLog, FExit>(
    params: &LaunchParams,
    on_log: FLog,
    on_exit: FExit,
) -> Result<(), KernoError>
where
    FLog: Fn(GameLogEvent) + Send + Sync + 'static,
    FExit: FnOnce(GameExitEvent) + Send + 'static,
{
    fs::create_dir_all(&params.game_dir)
        .map_err(|e| KernoError::Io(format!("{}: {e}", params.game_dir.display())))?;

    let args = build_launch_args(params)?;

    let mut cmd = Command::new(&params.java_path);
    cmd.current_dir(&params.game_dir)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let mut child = cmd
        .spawn()
        .map_err(|e| KernoError::ProcessSpawn(format!("{}: {e}", params.java_path.display())))?;

    let log_cb = Arc::new(on_log);

    let stdout_handle = child.stdout.take().map(|stdout| {
        let cb = log_cb.clone();
        thread::spawn(move || stream_pipe_lines(stdout, "stdout", cb))
    });

    let stderr_handle = child.stderr.take().map(|stderr| {
        let cb = log_cb.clone();
        thread::spawn(move || stream_pipe_lines(stderr, "stderr", cb))
    });

    thread::spawn(move || {
        let exit_code = match child.wait() {
            Ok(status) => status.code(),
            Err(_) => None,
        };

        if let Some(h) = stdout_handle {
            let _ = h.join();
        }
        if let Some(h) = stderr_handle {
            let _ = h.join();
        }

        on_exit(GameExitEvent { code: exit_code });
    });

    Ok(())
}

fn stream_pipe_lines<R: io::Read>(reader: R, level: &'static str, cb: Arc<impl Fn(GameLogEvent)>) {
    let mut buf_reader = BufReader::new(reader);
    let mut line_bytes = Vec::new();

    loop {
        line_bytes.clear();
        match buf_reader.read_until(b'\n', &mut line_bytes) {
            Ok(0) => break,
            Ok(_) => {
                let text = String::from_utf8_lossy(&line_bytes);
                let trimmed = text.trim_end_matches(&['\r', '\n'][..]).to_string();
                cb(GameLogEvent {
                    level: level.to_string(),
                    line: trimmed,
                });
            }
            Err(_) => break,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::time::{SystemTime, UNIX_EPOCH};
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        let dir = env::temp_dir().join(format!("kerno_proc_test_{label}_{nanos}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn zip_slip_traversal_in_native_jar_is_blocked() {
        let temp_dir = unique_temp_dir("zip_slip");
        let jar_path = temp_dir.join("malicious-natives.jar");
        let natives_dir = temp_dir.join("natives");

        {
            let file = File::create(&jar_path).expect("create jar");
            let mut zip = ZipWriter::new(file);
            zip.start_file("../../evil.dll", SimpleFileOptions::default())
                .expect("start malicious entry");
            zip.write_all(b"MZ-evil-payload").expect("write payload");
            zip.finish().expect("finish zip");
        }

        let err = extract_natives_from_jar(&jar_path, &natives_dir)
            .expect_err("Zip Slip engellenmeliydi");
        assert!(matches!(err, KernoError::ZipSlipDetected(_)));
        assert!(!temp_dir.join("evil.dll").exists());

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn valid_native_dll_extracts_into_turkish_path_and_skips_meta_inf() {
        let temp_dir = unique_temp_dir("türkçe klasör ğüş");
        let jar_path = temp_dir.join("lwjgl-natives-windows.jar");
        let natives_dir = temp_dir.join("versions").join("1.21.4").join("natives");

        {
            let file = File::create(&jar_path).expect("create jar");
            let mut zip = ZipWriter::new(file);
            zip.start_file("META-INF/MANIFEST.MF", SimpleFileOptions::default())
                .expect("manifest");
            zip.write_all(b"Manifest-Version: 1.0\n").expect("write");

            let native_entry = if cfg!(target_os = "windows") {
                "windows/x64/org/lwjgl/lwjgl.dll"
            } else {
                "linux/x64/liblwjgl.so"
            };
            zip.start_file(native_entry, SimpleFileOptions::default())
                .expect("native");
            zip.write_all(b"native-binary-bytes").expect("write native");
            zip.finish().expect("finish zip");
        }

        let count = extract_natives_from_jar(&jar_path, &natives_dir).expect("extract ok");
        assert_eq!(count, 1);

        let expected_name = if cfg!(target_os = "windows") {
            "lwjgl.dll"
        } else {
            "liblwjgl.so"
        };
        assert!(natives_dir.join(expected_name).is_file());
        assert!(!natives_dir.join("MANIFEST.MF").exists());

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn launch_args_preserve_turkish_paths_and_required_flags() {
        let params = LaunchParams {
            java_path: PathBuf::from(r"C:\Program Files\Java\jdk-21\bin\java.exe"),
            ram_mb: 4096,
            natives_dir: PathBuf::from(r"C:\Kullanıcılar\Emre\Oyun Klasörü\versions\1.21.4\natives"),
            classpath_jars: vec![
                PathBuf::from(r"C:\Kullanıcılar\Emre\Oyun Klasörü\libraries\a.jar"),
                PathBuf::from(r"C:\Kullanıcılar\Emre\Oyun Klasörü\versions\1.21.4\1.21.4.jar"),
            ],
            main_class: "net.minecraft.client.main.Main".to_string(),
            username: "Emre_01".to_string(),
            uuid: "5665107a-a813-3b5c-8432-66202a460461".to_string(),
            version_id: "1.21.4".to_string(),
            game_dir: PathBuf::from(r"C:\Kullanıcılar\Emre\Oyun Klasörü"),
            assets_dir: PathBuf::from(r"C:\Kullanıcılar\Emre\Oyun Klasörü\assets"),
            asset_index_id: "19".to_string(),
        };

        let args = build_launch_args(&params).expect("build args");
        assert_eq!(args[0], OsString::from("-Xmx4096M"));
        assert_eq!(
            args[1],
            OsString::from(
                r"-Djava.library.path=C:\Kullanıcılar\Emre\Oyun Klasörü\versions\1.21.4\natives"
            )
        );
        assert_eq!(args[2], OsString::from("-cp"));
        assert_eq!(args[4], OsString::from("net.minecraft.client.main.Main"));
        assert!(args.contains(&OsString::from("--userType")));
        assert!(args.contains(&OsString::from("legacy")));
    }
}
