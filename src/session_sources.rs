//! Local sign-in hints only. Startup must never decrypt a secret or unlock a keychain.
use serde_json::{Value, json};

#[cfg(any(windows, test))]
pub fn relative_path(desktop: bool) -> &'static str {
    if desktop {
        "IdleMasterExtended/steam-session.bin"
    } else {
        "IdleMasterRust/session.bin"
    }
}

#[cfg(any(windows, test))]
fn exists(base: &std::path::Path, desktop: bool) -> Option<bool> {
    match base.join(relative_path(desktop)).metadata() {
        Ok(meta) => Some(meta.is_file() && meta.len() > 0),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(false),
        Err(_) => None,
    }
}

pub fn status() -> Value {
    #[cfg(windows)]
    {
        let base = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from);
        let present = |desktop| base.as_deref().and_then(|path| exists(path, desktop));
        json!({"rust":present(false), "desktop":present(true)})
    }
    #[cfg(not(windows))]
    {
        // Keychain and Secret Service may ask the user to unlock the vault.
        json!({"rust":null, "desktop":false})
    }
}

#[test]
fn presence_is_not_authentication() {
    use std::fs;
    let path = std::env::temp_dir().join(format!(
        "idle-sources-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&path).unwrap();
    assert_eq!(exists(&path, false), Some(false));
    let file = path.join(relative_path(true));
    fs::create_dir(file.parent().unwrap()).unwrap();
    fs::write(&file, []).unwrap();
    assert_eq!(exists(&path, true), Some(false));
    fs::write(&file, b"synthetic").unwrap();
    assert_eq!(exists(&path, true), Some(true));
    assert_eq!(exists(&path, false), Some(false));
    fs::remove_file(&file).unwrap();
    fs::remove_dir(file.parent().unwrap()).unwrap();
    fs::remove_dir(path).unwrap();
}
