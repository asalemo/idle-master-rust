use base64::{Engine, engine::general_purpose::STANDARD};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

fn roots() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    #[cfg(windows)]
    {
        use winreg::{RegKey, enums::HKEY_CURRENT_USER};
        if let Ok(path) = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(r"Software\Valve\Steam")
            .and_then(|k| k.get_value::<String, _>("SteamPath"))
        {
            paths.push(PathBuf::from(path));
        }
    }
    #[cfg(not(windows))]
    if let Some(home) = std::env::var_os("HOME") {
        for sub in [
            "Library/Application Support/Steam",
            ".local/share/Steam",
            ".steam/steam",
            ".var/app/com.valvesoftware.Steam/data/Steam",
            "snap/steam/common/.local/share/Steam",
        ] {
            paths.push(PathBuf::from(&home).join(sub));
        }
    }
    let mut roots = Vec::new();
    for path in paths {
        if let Ok(dir) = path.join("appcache/librarycache").canonicalize()
            && !roots.contains(&dir)
        {
            roots.push(dir);
        }
    }
    roots
}

fn jpeg(root: &Path, file: PathBuf) -> Option<String> {
    const LIMIT: u64 = 4 * 1024 * 1024;
    let path = file.canonicalize().ok()?;
    if !path.starts_with(root) {
        return None;
    }
    let file = std::fs::File::open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.len() > LIMIT {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(LIMIT + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() > LIMIT as usize || !bytes.starts_with(&[255, 216, 255]) {
        return None;
    }
    Some(format!("data:image/jpeg;base64,{}", STANDARD.encode(bytes)))
}

fn is_hash(name: &str) -> bool {
    name.len() == 40 && name.bytes().all(|b| b.is_ascii_hexdigit())
}

fn matches_asset(name: &str, kind: &str) -> bool {
    let Some(stem) = name.strip_suffix(".jpg") else {
        return false;
    };
    if kind == "icon" {
        return is_hash(stem);
    }
    let aliases: &[&str] = match kind {
        "library_600x900" => &["library_600x900", "library_capsule"],
        "header" => &["library_header", "header"],
        "library_hero" => return stem == "library_hero",
        _ => return false,
    };
    aliases.iter().any(|base| {
        stem == *base
            || stem
                .strip_prefix(*base)
                .and_then(|tail| tail.strip_prefix('_'))
                .is_some_and(|lang| {
                    !lang.is_empty() && lang.bytes().all(|b| b.is_ascii_alphabetic())
                })
    })
}

// Newer Steam clients group artwork by hash and can append a language suffix.
fn find_asset(root: &Path, id: u32, kind: &str) -> Option<String> {
    let dir = root.join(id.to_string());
    if kind != "icon"
        && let Some(data) = jpeg(root, dir.join(format!("{kind}.jpg")))
            .or_else(|| jpeg(root, root.join(format!("{id}_{kind}.jpg"))))
    {
        return Some(data);
    }
    let dir = dir.canonicalize().ok()?;
    if !dir.starts_with(root) {
        return None;
    }
    let mut candidates = Vec::new();
    for entry in dir.read_dir().ok()?.flatten().take(128) {
        let Ok(ty) = entry.file_type() else { continue };
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if ty.is_file() && matches_asset(&name, kind) {
            candidates.push(entry.path());
        } else if kind != "icon" && ty.is_dir() && is_hash(&name) {
            let Ok(files) = entry.path().read_dir() else {
                continue;
            };
            for file in files.flatten().take(32) {
                if matches_asset(&file.file_name().to_string_lossy(), kind)
                    && file.file_type().is_ok_and(|t| t.is_file())
                {
                    candidates.push(file.path());
                }
            }
        }
    }
    candidates
        .sort_by_cached_key(|p| std::cmp::Reverse(p.metadata().and_then(|m| m.modified()).ok()));
    candidates.into_iter().find_map(|p| jpeg(&dir, p))
}

pub fn cached(id: u32, kind: &str) -> Option<String> {
    static ROOTS: OnceLock<Vec<PathBuf>> = OnceLock::new();
    if id == 0 || !matches!(kind, "library_600x900" | "library_hero" | "header" | "icon") {
        return None;
    }
    ROOTS
        .get_or_init(roots)
        .iter()
        .find_map(|root| find_asset(root, id, kind))
}

#[tauri::command]
pub async fn steam_art(id: u32, kind: String) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || cached(id, &kind))
        .await
        .ok()
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hashes_languages_and_icons() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let dir = root.join("42");
        let hash = "a".repeat(40);
        let sub = dir.join(&hash);
        std::fs::create_dir_all(&sub).unwrap();
        for name in [
            "library_capsule_french.jpg",
            "library_header.jpg",
            "library_hero_blur.jpg",
        ] {
            std::fs::write(sub.join(name), [255, 216, 255]).unwrap();
        }
        std::fs::write(dir.join(format!("{hash}.jpg")), [255, 216, 255]).unwrap();
        for kind in ["library_600x900", "header", "icon"] {
            assert!(find_asset(&root, 42, kind).is_some());
        }
        assert!(find_asset(&root, 42, "library_hero").is_none());
        assert!(cached(42, "../other").is_none());
        assert!(cached(0, "icon").is_none());
    }
}
