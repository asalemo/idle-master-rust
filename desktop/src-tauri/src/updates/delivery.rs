//! Signed per-installation updates. The original executable stays the entry point.
use super::{CURRENT, artifact, platform};
use base64::{Engine, engine::general_purpose::STANDARD};
use ed25519_dalek::{Signature, VerifyingKey};
use semver::Version;
use sha2::{Digest, Sha256};
use std::{
    env,
    fs::{self, File},
    io::{self, Cursor, Read, Write},
    path::{Component, Path, PathBuf},
    process::Command,
    sync::Mutex,
    time::{Duration, Instant},
};

const PIN: &str = include_str!("../../../../packaging/update.pub");
const DOMAIN: &str = "asalemo/idle-master-rust/updates/v1\n";
const LIMIT: u64 = 128 * 1024 * 1024;
static STAGED: Mutex<Option<(PathBuf, String)>> = Mutex::new(None);
fn invalid() -> io::Error {
    io::Error::other("Invalid update")
}
fn hash(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut result = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        write!(result, "{byte:02x}").unwrap();
    }
    result
}

fn signed_hash(data: &[u8], name: &str, pin: &str) -> io::Result<String> {
    let (header, sums) = std::str::from_utf8(data)
        .map_err(|_| invalid())?
        .split_once('\n')
        .ok_or_else(invalid)?;
    let raw = header
        .strip_prefix("# IdleMaster-Ed25519-v1 ")
        .ok_or_else(invalid)?;
    let key: [u8; 32] = STANDARD
        .decode(pin.trim())
        .map_err(|_| invalid())?
        .try_into()
        .map_err(|_| invalid())?;
    let signature = Signature::from_slice(&STANDARD.decode(raw).map_err(|_| invalid())?)
        .map_err(|_| invalid())?;
    VerifyingKey::from_bytes(&key)
        .map_err(|_| invalid())?
        .verify_strict(format!("{DOMAIN}{sums}").as_bytes(), &signature)
        .map_err(|_| invalid())?;
    let mut matched = sums
        .lines()
        .filter_map(|line| line.split_once("  "))
        .filter(|(_, file)| *file == name);
    let digest = matched.next().ok_or_else(invalid)?.0;
    if matched.next().is_some() || !is_hash(digest) {
        return Err(invalid());
    }
    Ok(digest.into())
}

pub(super) fn expected(data: &[u8], name: &str) -> io::Result<String> {
    signed_hash(data, name, PIN)
}

fn is_hash(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}
fn stable(s: &str) -> io::Result<Version> {
    let v = Version::parse(s).map_err(|_| invalid())?;
    if v.pre.is_empty() && v.build.is_empty() && v.to_string() == s {
        Ok(v)
    } else {
        Err(invalid())
    }
}
fn read(path: &Path, max: u64) -> io::Result<Vec<u8>> {
    if !path.symlink_metadata()?.is_file() {
        return Err(invalid());
    }
    let mut bytes = Vec::new();
    File::open(path)?.take(max + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max {
        return Err(invalid());
    }
    Ok(bytes)
}
fn pointer(dir: &Path, key: &str) -> Option<String> {
    let text = String::from_utf8(read(&dir.join(key), 64).ok()?).ok()?;
    stable(&text).ok()?;
    Some(text)
}
fn write_pointer(dir: &Path, key: &str, version: &str) -> io::Result<()> {
    stable(version)?;
    let mut f = tempfile::NamedTempFile::new_in(dir)?;
    f.write_all(version.as_bytes())?;
    f.as_file().sync_all()?;
    f.persist(dir.join(key)).map_err(|e| e.error)?;
    Ok(())
}

fn root() -> io::Result<PathBuf> {
    let exe = env::current_exe()?;
    let origin = if cfg!(target_os = "linux") {
        env::var_os("APPIMAGE").map(PathBuf::from).unwrap_or(exe)
    } else {
        exe
    };
    let parent = env::home_dir()
        .ok_or_else(invalid)?
        .join(".idle-master-updates");
    let id = origin
        .strip_prefix(&parent)
        .ok()
        .and_then(|p| p.iter().next())
        .and_then(|s| s.to_str())
        .filter(|s| is_hash(s))
        .map(String::from)
        .unwrap_or_else(|| hash(origin.as_os_str().as_encoded_bytes()));
    Ok(parent.join(id))
}

fn program(target: &str) -> (&'static str, &'static str, &'static str) {
    match target {
        "win32-x64.zip" => (
            "idle-master-desktop.exe",
            "idle-master-cli.exe",
            "steam_api64.dll",
        ),
        "darwin-arm64.tar.gz" => (
            "Idle Master.app/Contents/MacOS/idle-master-desktop",
            "Idle Master.app/Contents/MacOS/idle-master-cli",
            "Idle Master.app/Contents/MacOS/libsteam_api.dylib",
        ),
        _ => ("idle-master-desktop", "idle-master-cli", "libsteam_api.so"),
    }
}

// Extract only regular files in a fresh directory, without restoring ownership or links.
struct Output<'a> {
    dir: &'a Path,
    remaining: u64,
    entries: usize,
    compare: bool,
}
impl Output<'_> {
    fn file(&mut self, path: &Path, mut source: impl Read, executable: bool) -> io::Result<()> {
        if self.entries >= 256
            || path.as_os_str().is_empty()
            || path
                .components()
                .any(|c| !matches!(c, Component::Normal(_)))
            || path.to_string_lossy().contains(':')
        {
            return Err(invalid());
        }
        self.entries += 1;
        let dest = self.dir.join(path);
        if self.compare {
            let mut original = Vec::new();
            source
                .by_ref()
                .take(self.remaining + 1)
                .read_to_end(&mut original)?;
            self.remaining = self
                .remaining
                .checked_sub(original.len() as u64)
                .ok_or_else(invalid)?;
            if read(&dest, original.len() as u64)? != original {
                return Err(invalid());
            }
            return Ok(());
        }
        fs::create_dir_all(dest.parent().ok_or_else(invalid)?)?;
        let mut f = File::create_new(&dest)?;
        let n = io::copy(&mut source.by_ref().take(self.remaining + 1), &mut f)?;
        self.remaining = self.remaining.checked_sub(n).ok_or_else(invalid)?;
        if executable {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                f.set_permissions(fs::Permissions::from_mode(0o755))?;
            }
        }
        Ok(())
    }
}

// Reject extra files (especially DLLs) and links before comparing cached bytes.
fn count_files(dir: &Path, depth: u8) -> io::Result<usize> {
    if depth > 16 || !dir.symlink_metadata()?.is_dir() {
        return Err(invalid());
    }
    let mut total = 0;
    for item in fs::read_dir(dir)? {
        let item = item?;
        let kind = item.file_type()?;
        if kind.is_file() {
            total += 1
        } else if kind.is_dir() {
            total += count_files(&item.path(), depth + 1)?
        } else {
            return Err(invalid());
        }
        if total > 256 {
            return Err(invalid());
        }
    }
    Ok(total)
}

fn extract(dir: &Path, target: &str, data: &[u8]) -> io::Result<PathBuf> {
    let compare = dir.try_exists()?;
    if compare && !dir.symlink_metadata()?.is_dir() {
        return Err(invalid());
    }
    let mut out = Output {
        dir,
        remaining: 384 * 1024 * 1024,
        entries: 0,
        compare,
    };
    let (desktop, cli, library) = program(target);
    if target.ends_with(".AppImage") {
        if !data.starts_with(b"\x7fELF") {
            return Err(invalid());
        }
        out.file(Path::new("IdleMaster.AppImage"), data, true)?;
        if compare && count_files(dir, 0)? != 1 {
            return Err(invalid());
        }
        return Ok(dir.join("IdleMaster.AppImage"));
    }
    if target.ends_with(".zip") {
        let mut zip = zip::ZipArchive::new(Cursor::new(data)).map_err(|_| invalid())?;
        if zip.len() > 256 {
            return Err(invalid());
        }
        for i in 0..zip.len() {
            let mut item = zip.by_index(i).map_err(|_| invalid())?;
            if !item.is_file() || item.is_symlink() {
                return Err(invalid());
            }
            let path = item.enclosed_name().ok_or_else(invalid)?;
            out.file(&path, &mut item, false)?;
        }
    } else {
        let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(data).take(385 * 1024 * 1024));
        for entry in tar.entries()? {
            let mut entry = entry?;
            let ty = entry.header().entry_type();
            if ty.is_dir() {
                continue;
            }
            if !ty.is_file() {
                return Err(invalid());
            }
            let path = entry.path()?.into_owned();
            let executable = entry.header().mode()? & 0o111 != 0;
            out.file(&path, &mut entry, executable)?;
        }
    }
    if compare && count_files(dir, 0)? != out.entries {
        return Err(invalid());
    }
    for required in [desktop, cli, library] {
        let meta = dir.join(required).symlink_metadata()?;
        if !meta.is_file() || meta.len() == 0 {
            return Err(invalid());
        }
    }
    Ok(dir.join(desktop))
}

fn validate(
    version: &str,
    manifest: &[u8],
    bytes: &[u8],
    target: &str,
    pin: &str,
) -> io::Result<()> {
    let name = artifact(&stable(version)?, target);
    if bytes.is_empty()
        || bytes.len() as u64 > LIMIT
        || hash(bytes) != signed_hash(manifest, &name, pin)?
    {
        return Err(invalid());
    }
    Ok(())
}

fn package(base: &Path, version: &str, target: &str, pin: &str) -> io::Result<PathBuf> {
    stable(version)?;
    let dir = base.join(version);
    if !dir.symlink_metadata()?.is_dir() {
        return Err(invalid());
    }
    let manifest = read(&dir.join("manifest"), 16384)?;
    let bytes = read(&dir.join("payload"), LIMIT)?;
    validate(version, &manifest, &bytes, target, pin)?;
    extract(&dir.join("app"), target, &bytes)
}

fn stage(
    base: &Path,
    version: &str,
    manifest: &[u8],
    bytes: &[u8],
    target: &str,
    pin: &str,
) -> io::Result<()> {
    validate(version, manifest, bytes, target, pin)?;
    fs::create_dir_all(base)?;
    let dest = base.join(version);
    if dest.exists() {
        package(base, version, target, pin)?;
        return Ok(());
    }
    let scratch = tempfile::tempdir_in(base)?;
    fs::write(scratch.path().join("manifest"), manifest)?;
    fs::write(scratch.path().join("payload"), bytes)?;
    extract(&scratch.path().join("app"), target, bytes)?;
    fs::rename(scratch.path(), dest)?;
    Ok(())
}

pub(super) fn prepare(version: &str, manifest: &[u8], bytes: &[u8]) -> Result<(), ()> {
    let base = root().map_err(|_| ())?;
    stage(&base, version, manifest, bytes, platform().ok_or(())?, PIN).map_err(|_| ())?;
    *STAGED.lock().map_err(|_| ())? = Some((base, version.into()));
    Ok(())
}

// The running queue never changes binaries. Only a normal exit arms the next launch.
pub fn commit() {
    if let Ok(mut staged) = STAGED.lock()
        && let Some((base, v)) = staged.take()
    {
        let _ = write_pointer(&base, "next", &v);
    }
}

const HEALTH: &str = "IDLE_MASTER_STARTUP_CHECK";
pub fn ready() {
    if let Ok(id) = env::var(HEALTH)
        && is_hash(&id)
        && let Ok(base) = root()
    {
        let _ = File::create_new(base.join(id).join("ready"));
    }
}

fn candidates(base: &Path, current: &Version) -> Vec<String> {
    let mut list = Vec::new();
    for key in ["next", "active", "previous"] {
        if let Some(v) = pointer(base, key)
            && stable(&v).is_ok_and(|n| n > *current)
            && !list.contains(&v)
        {
            list.push(v)
        }
    }
    list
}

enum Boot {
    Healthy,
    Existing,
    Failed,
    Unresponsive,
}
fn boot(base: &Path, exe: &Path) -> io::Result<Boot> {
    let scratch = tempfile::tempdir_in(base)?;
    let id = hash(scratch.path().as_os_str().as_encoded_bytes());
    let signal = base.join(&id);
    fs::create_dir(&signal)?;
    let result = watch(exe, &signal, &id);
    let _ = fs::remove_file(signal.join("ready"));
    let _ = fs::remove_dir(signal);
    result
}
fn watch(exe: &Path, signal: &Path, id: &str) -> io::Result<Boot> {
    let mut child = Command::new(exe).env(HEALTH, id).spawn()?;
    let start = Instant::now();
    loop {
        if signal.join("ready").is_file() {
            return Ok(Boot::Healthy);
        }
        if let Some(status) = child.try_wait()? {
            return Ok(if status.success() {
                Boot::Existing
            } else {
                Boot::Failed
            });
        }
        if start.elapsed() > Duration::from_secs(60) {
            // Do not kill another process or start a second queue on a slow desktop.
            return Ok(Boot::Unresponsive);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn activate(
    base: &Path,
    current: &Version,
    mut attempt: impl FnMut(&str) -> io::Result<Boot>,
) -> bool {
    for version in candidates(base, current) {
        match attempt(&version) {
            Ok(Boot::Healthy) => {
                if let Some(old) = pointer(base, "active")
                    && old != version
                    && stable(&old).is_ok_and(|v| v < stable(&version).unwrap())
                {
                    let _ = write_pointer(base, "previous", &old);
                }
                if write_pointer(base, "active", &version).is_ok() {
                    let _ = fs::remove_file(base.join("next"));
                }
                return true;
            }
            Ok(Boot::Existing) => return true,
            outcome => {
                for key in ["next", "active", "previous"] {
                    if pointer(base, key).as_deref() == Some(&version) {
                        let _ = fs::remove_file(base.join(key));
                    }
                }
                if matches!(outcome, Ok(Boot::Unresponsive)) {
                    return true;
                }
            }
        }
    }
    false
}

pub fn launch() -> bool {
    if env::var_os(HEALTH).is_some() {
        return false;
    }
    let (Ok(base), Some(target), Ok(current)) = (root(), platform(), stable(CURRENT)) else {
        return false;
    };
    if !base.is_dir() {
        return false;
    }
    let Ok(lock) = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(base.join("launch.lock"))
    else {
        return false;
    };
    match lock.try_lock() {
        Ok(()) => {}
        Err(fs::TryLockError::WouldBlock) => return true,
        Err(_) => return false,
    }
    activate(&base, &current, |version| {
        let exe = package(&base, version, target, PIN)?;
        boot(&base, &exe)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};
    fn fixture(bytes: &[u8], target: &str) -> (String, Vec<u8>) {
        let key = SigningKey::from_bytes(&[17; 32]);
        let sums = format!("{}  IdleMaster-2.3.0-{}\n", hash(bytes), target);
        let signature = key.sign(format!("{DOMAIN}{sums}").as_bytes());
        (
            STANDARD.encode(key.verifying_key().as_bytes()),
            format!(
                "# IdleMaster-Ed25519-v1 {}\n{}",
                STANDARD.encode(signature.to_bytes()),
                sums
            )
            .into_bytes(),
        )
    }
    fn archive(target: &str) -> Vec<u8> {
        let (desktop, cli, lib) = program(target);
        if target.ends_with(".zip") {
            let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
            for name in [desktop, cli, lib] {
                zip.start_file(name, zip::write::SimpleFileOptions::default())
                    .unwrap();
                zip.write_all(b"offline").unwrap();
            }
            zip.finish().unwrap().into_inner()
        } else if target.ends_with("AppImage") {
            b"\x7fELFfixture".to_vec()
        } else {
            let gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
            let mut tar = tar::Builder::new(gzip);
            for name in [desktop, cli, lib] {
                let mut h = tar::Header::new_gnu();
                h.set_size(7);
                h.set_mode(0o755);
                h.set_cksum();
                tar.append_data(&mut h, name, &b"offline"[..]).unwrap();
            }
            tar.into_inner().unwrap().finish().unwrap()
        }
    }
    #[test]
    fn signatures_bind_version_target_and_bytes() {
        let target = "win32-x64.zip";
        let (pin, m) = fixture(b"data", target);
        assert!(validate("2.3.0", &m, b"data", target, &pin).is_ok());
        assert!(validate("2.3.0", &m, b"data", target, PIN).is_err());
        assert!(validate("2.3.0", &m, b"changed", target, &pin).is_err());
        assert!(validate("2.4.0", &m, b"data", target, &pin).is_err());
        assert!(validate("2.3.0", &m, b"data", "linux-x64.tar.gz", &pin).is_err());
        assert!(validate("2.3.0", &m[2..], b"data", target, &pin).is_err());
    }
    #[test]
    fn all_formats_stage_without_launching_and_reject_corruption() {
        for target in [
            "win32-x64.zip",
            "darwin-arm64.tar.gz",
            "linux-x64.tar.gz",
            "linux-x64.AppImage",
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let base = tmp.path();
            let bytes = archive(target);
            let (pin, m) = fixture(&bytes, target);
            stage(base, "2.3.0", &m, &bytes, target, &pin).unwrap();
            assert!(pointer(base, "next").is_none());
            let exe = package(base, "2.3.0", target, &pin).unwrap();
            let extra = exe.with_file_name("unexpected.dll");
            fs::write(&extra, b"x").unwrap();
            assert!(package(base, "2.3.0", target, &pin).is_err());
            fs::remove_file(extra).unwrap();
            fs::write(exe, b"tampered").unwrap();
            assert!(package(base, "2.3.0", target, &pin).is_err());
        }
    }
    #[test]
    fn bad_paths_and_incomplete_packages_are_rejected() {
        let tmp = tempfile::tempdir().unwrap();
        let mut out = Output {
            dir: tmp.path(),
            remaining: 4,
            entries: 0,
            compare: false,
        };
        for name in ["../escape", "a/../../escape", "/absolute", "stream:extra"] {
            assert!(out.file(Path::new(name), &b"a"[..], false).is_err());
        }
        assert!(out.file(Path::new("big"), &b"large"[..], false).is_err());
        assert!(extract(tmp.path(), "win32-x64.zip", b"broken").is_err());
    }
    #[test]
    fn failed_activation_restores_the_last_healthy_version() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path();
        let current = stable("2.2.0").unwrap();
        for version in ["2.3.0", "2.4.0"] {
            write_pointer(base, "next", version).unwrap();
            assert!(activate(base, &current, |_| Ok(Boot::Healthy)));
            assert_eq!(pointer(base, "active").as_deref(), Some(version));
            assert!(pointer(base, "next").is_none());
        }
        assert_eq!(pointer(base, "previous").as_deref(), Some("2.3.0"));
        let mut attempts = Vec::new();
        assert!(activate(base, &current, |v| {
            attempts.push(v.to_string());
            Ok(if v == "2.4.0" {
                Boot::Failed
            } else {
                Boot::Healthy
            })
        }));
        assert_eq!(attempts, ["2.4.0", "2.3.0"]);
        write_pointer(base, "next", "2.5.0").unwrap();
        assert!(activate(base, &current, |_| Ok(Boot::Unresponsive)));
        assert!(pointer(base, "next").is_none());
        assert_eq!(pointer(base, "active").as_deref(), Some("2.3.0"));
        assert!(!activate(base, &current, |_| Err(invalid())));
        assert!(candidates(base, &current).is_empty());
    }
}

#[test]
#[ignore = "requires a locally built release package and an ephemeral signature"]
fn signed_native_package() {
    let dir = tempfile::tempdir().unwrap();
    let input = PathBuf::from(env::var_os("IDLE_FIXTURE").unwrap());
    let bytes = read(&input, LIMIT).unwrap();
    let manifest = env::var("IDLE_FIXTURE_SUMS").unwrap();
    let pin = env::var("IDLE_FIXTURE_PIN").unwrap();
    assert_ne!(pin, PIN.trim());
    let target = platform().unwrap();
    stage(
        dir.path(),
        CURRENT,
        manifest.as_bytes(),
        &bytes,
        target,
        &pin,
    )
    .unwrap();
    assert!(
        package(dir.path(), CURRENT, target, &pin)
            .unwrap()
            .is_file()
    );
    assert!(pointer(dir.path(), "next").is_none());
}
