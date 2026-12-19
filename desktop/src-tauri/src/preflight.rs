use crate::qr::main_only;
use std::path::{Path, PathBuf};
use tauri::WebviewWindow;

#[cfg(windows)]
const RUNTIME: &str = "steam_api64.dll";
#[cfg(target_os = "linux")]
const RUNTIME: &str = "libsteam_api.so";
#[cfg(target_os = "macos")]
const RUNTIME: &str = "libsteam_api.dylib";
const ENGINE: &str = if cfg!(windows) {
    "idle-master-cli.exe"
} else {
    "idle-master-cli"
};

fn directory() -> Result<PathBuf, String> {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_owned))
        .ok_or_else(|| "Dossier de l’application indisponible.".into())
}
fn missing(dir: &Path) -> Vec<&'static str> {
    [ENGINE, RUNTIME]
        .into_iter()
        .filter(|name| {
            !dir.join(name)
                .metadata()
                .is_ok_and(|info| info.is_file() && info.len() > 0)
        })
        .collect()
}

// The startup check only looks at file metadata. It never starts Steam or reads the vault.
#[tauri::command]
pub fn check_files(window: WebviewWindow) -> Result<Vec<&'static str>, String> {
    main_only(&window)?;
    let absent = missing(&directory()?);
    if absent.is_empty() {
        crate::updates::ready();
    }
    Ok(absent)
}
pub fn engine() -> Result<PathBuf, String> {
    let dir = directory()?;
    if !missing(&dir).is_empty() {
        return Err("Installation incomplète. Extrayez toute l’archive.".into());
    }
    Ok(dir.join(ENGINE))
}

// Explicit local diagnostic only. No account data, Steam login or game launch.
#[tauri::command]
pub async fn local_check(window: WebviewWindow) -> Result<serde_json::Value, ()> {
    main_only(&window).map_err(|_| ())?;
    tauri::async_runtime::spawn_blocking(|| {
        use std::{
            process::{Command, Stdio},
            time::{Duration, Instant},
        };
        let mut cmd = Command::new(engine().map_err(|_| ())?);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd
            .arg("local-check")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| ())?;
        let start = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) if start.elapsed() < Duration::from_secs(8) => {
                    std::thread::sleep(Duration::from_millis(50))
                }
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(());
                }
            }
        }
        let output = child.wait_with_output().map_err(|_| ())?;
        if !output.status.success() {
            return Err(());
        }
        let value: serde_json::Value = serde_json::from_slice(&output.stdout).map_err(|_| ())?;
        Ok(serde_json::json!({
            "library":value["library"].as_bool().ok_or(())?,
            "running":value["running"].as_u64()
        }))
    })
    .await
    .map_err(|_| ())?
}

#[test]
fn rejects_missing_empty_or_wrong_kind() {
    use std::fs;
    let dir = std::env::temp_dir().join(format!(
        "idle-preflight-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    assert_eq!(missing(&dir), [ENGINE, RUNTIME]);
    fs::write(dir.join(ENGINE), []).unwrap();
    fs::create_dir(dir.join(RUNTIME)).unwrap();
    assert_eq!(missing(&dir), [ENGINE, RUNTIME]);
    fs::remove_dir(dir.join(RUNTIME)).unwrap();
    fs::write(dir.join(RUNTIME), b"fixture").unwrap();
    assert_eq!(missing(&dir), [ENGINE]);
    fs::write(dir.join(ENGINE), b"fixture").unwrap();
    assert!(missing(&dir).is_empty());
    for name in [ENGINE, RUNTIME] {
        fs::remove_file(dir.join(name)).unwrap()
    }
    fs::remove_dir(dir).unwrap();
}
