//! Stable releases from the project repository only. No account data or Steam client is involved.
use crate::qr::main_only;
use reqwest::{Client, Url, redirect::Policy};
use semver::Version;
use serde_json::{Value, json};
use std::time::Duration;
use tauri::WebviewWindow;

const API: &str = "https://api.github.com/repos/asalemo/idle-master-rust/releases/latest";
const REPO: &str = "https://github.com/asalemo/idle-master-rust";
const CURRENT: &str = env!("CARGO_PKG_VERSION");
type Result<T> = std::result::Result<T, ()>;

#[derive(Debug, PartialEq)]
struct Release {
    version: Version,
    signed: bool,
}

fn platform() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => Some("win32-x64.zip"),
        ("macos", "aarch64") => Some("darwin-arm64.tar.gz"),
        ("linux", "x86_64") if std::env::var_os("APPIMAGE").is_some() => Some("linux-x64.AppImage"),
        ("linux", "x86_64") => Some("linux-x64.tar.gz"),
        _ => None,
    }
}

fn artifact(version: &Version, target: &str) -> String {
    format!("IdleMaster-{version}-{target}")
}
fn select(doc: &Value, current: &str, target: &str) -> Result<Option<Release>> {
    if doc.get("draft") != Some(&Value::Bool(false))
        || doc.get("prerelease") != Some(&Value::Bool(false))
    {
        return Ok(None);
    }
    let tag = doc["tag_name"].as_str().ok_or(())?;
    let Some(tag) = tag.strip_prefix('v') else {
        return Ok(None);
    };
    let Ok(version) = Version::parse(tag) else {
        return Ok(None);
    };
    if !version.pre.is_empty()
        || !version.build.is_empty()
        || version.major < 2
        || version <= Version::parse(current).map_err(|_| ())?
    {
        return Ok(None);
    }
    let assets = doc["assets"].as_array().ok_or(())?;
    let has = |filename: &str, limit: u64| {
        let mut matches = assets.iter().filter(|a| a["name"] == filename);
        matches.next().is_some_and(|a| {
            a["state"] == "uploaded" && a["size"].as_u64().is_some_and(|s| s > 0 && s <= limit)
        }) && matches.next().is_none()
    };
    if !has(&artifact(&version, target), u64::MAX) {
        return Ok(None);
    }
    let update = artifact(&version, target);
    let signed = has(&update, 128 * 1024 * 1024) && has("SHA256SUMS.txt", 16384);
    Ok(Some(Release { version, signed }))
}

// Keep requests independent of Steam cookies. GitHub redirects release files to its asset CDN.
fn allowed(url: &Url) -> bool {
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && matches!(
            url.host_str(),
            Some(
                "github.com"
                    | "api.github.com"
                    | "release-assets.githubusercontent.com"
                    | "objects.githubusercontent.com"
            )
        )
}
fn client() -> Result<Client> {
    Client::builder()
        .user_agent("IdleMasterRust-Updates")
        .https_only(true)
        .redirect(Policy::custom(|attempt| {
            if attempt.previous().len() < 4 && allowed(attempt.url()) {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|_| ())
}

fn missing_stable(url: &str, status: reqwest::StatusCode) -> bool {
    url == API && status == reqwest::StatusCode::NOT_FOUND
}

async fn get(c: &Client, url: &str, max: usize, seconds: u64) -> Result<Option<Vec<u8>>> {
    if !allowed(&Url::parse(url).map_err(|_| ())?) {
        return Err(());
    }
    let mut res = c
        .get(url)
        .timeout(Duration::from_secs(seconds))
        .send()
        .await
        .map_err(|_| ())?;
    // A project with only prereleases has no latest stable release yet.
    if missing_stable(url, res.status()) {
        return Ok(None);
    }
    if res.status() != reqwest::StatusCode::OK
        || res.content_length().is_some_and(|n| n > max as u64)
    {
        return Err(());
    }
    let mut data = Vec::new();
    while let Some(chunk) = res.chunk().await.map_err(|_| ())? {
        if chunk.len() > max - data.len() {
            return Err(());
        }
        data.extend_from_slice(&chunk);
    }
    Ok(Some(data))
}

fn download(version: &Version, name: &str) -> String {
    format!("{REPO}/releases/download/v{version}/{name}")
}

async fn latest(c: &Client) -> Result<Option<(Release, Vec<u8>)>> {
    let Some(data) = get(c, API, 1024 * 1024, 12).await? else {
        return Ok(None);
    };
    let target = platform().ok_or(())?;
    let Some(mut release) = select(
        &serde_json::from_slice(&data).map_err(|_| ())?,
        CURRENT,
        target,
    )?
    else {
        return Ok(None);
    };
    let mut manifest = Vec::new();
    if release.signed {
        manifest = get(c, &download(&release.version, "SHA256SUMS.txt"), 16384, 15)
            .await?
            .ok_or(())?;
        release.signed = delivery::expected(&manifest, &artifact(&release.version, target)).is_ok();
    }
    Ok(Some((release, manifest)))
}

#[tauri::command]
pub async fn check_update(window: WebviewWindow) -> Result<Option<Value>> {
    main_only(&window).map_err(|_| ())?;
    Ok(latest(&client()?).await?.map(
        |(release, _)| json!({"version":release.version.to_string(),"installable":release.signed}),
    ))
}

#[tauri::command]
pub fn open_releases(window: WebviewWindow) -> Result<()> {
    main_only(&window).map_err(|_| ())?;
    tauri_plugin_opener::open_url(format!("{REPO}/releases"), None::<&str>).map_err(|_| ())
}

mod delivery;
pub use delivery::{commit, launch, ready};

static DOWNLOADING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
struct Download;
impl Drop for Download {
    fn drop(&mut self) {
        DOWNLOADING.store(false, std::sync::atomic::Ordering::Release)
    }
}

#[tauri::command]
pub async fn install_update(window: WebviewWindow, version: String) -> Result<()> {
    main_only(&window).map_err(|_| ())?;
    if DOWNLOADING.swap(true, std::sync::atomic::Ordering::AcqRel) {
        return Err(());
    }
    let _guard = Download;
    let c = client()?;
    let (release, manifest) = latest(&c)
        .await?
        .filter(|(r, _)| r.signed && r.version.to_string() == version)
        .ok_or(())?;
    let file = artifact(&release.version, platform().ok_or(())?);
    let bytes = get(
        &c,
        &download(&release.version, &file),
        128 * 1024 * 1024,
        120,
    )
    .await?
    .ok_or(())?;
    tauri::async_runtime::spawn_blocking(move || delivery::prepare(&version, &manifest, &bytes))
        .await
        .map_err(|_| ())?
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Value {
        json!({"tag_name":"v2.0.0","draft":false,"prerelease":false,
          "assets":[{"name":"IdleMaster-2.0.0-win32-x64.zip","state":"uploaded","size":20},
            {"name":"SHA256SUMS.txt","state":"uploaded","size":10}]})
    }
    #[test]
    fn stable_and_matching_asset_only() {
        let mut d = fixture();
        let pick = |d: &Value| select(d, "2.0.0-rc.1", "win32-x64.zip").unwrap();
        assert!(pick(&d).unwrap().signed);
        assert!(select(&d, "2.0.0", "win32-x64.zip").unwrap().is_none());
        assert!(select(&d, "2.0.0-rc.1", "linux-x64.deb").unwrap().is_none());
        d["assets"][1]["size"] = json!(0);
        assert!(!pick(&d).unwrap().signed);
        d["assets"][0]["state"] = json!("starter");
        assert!(pick(&d).is_none());
        for tag in [
            "v1.12.1",
            "v2.0.0-rc.3",
            "v3.0.0+build",
            "other",
            "v4.1.0/../",
        ] {
            let mut d = fixture();
            d["tag_name"] = json!(tag);
            assert!(pick(&d).is_none());
        }
        for field in ["draft", "prerelease"] {
            let mut d = fixture();
            d[field] = json!(true);
            assert!(pick(&d).is_none());
        }
    }
    #[test]
    fn duplicate_or_oversized_downloads_cannot_trigger_installation() {
        let pick = |d: &Value| select(d, "2.0.0-rc.3", "win32-x64.zip").unwrap();
        let mut d = fixture();
        let duplicate = d["assets"][0].clone();
        d["assets"].as_array_mut().unwrap().push(duplicate);
        assert!(pick(&d).is_none());
        for (index, size) in [(0, 128 * 1024 * 1024 + 1), (1, 16385)] {
            let mut d = fixture();
            d["assets"][index]["size"] = json!(size);
            assert!(!pick(&d).unwrap().signed);
        }
    }

    #[test]
    fn only_a_missing_latest_release_is_empty() {
        use reqwest::StatusCode;
        assert!(missing_stable(API, StatusCode::NOT_FOUND));
        assert!(!missing_stable(REPO, StatusCode::NOT_FOUND));
        assert!(!missing_stable(API, StatusCode::FORBIDDEN));
        assert!(!missing_stable(API, StatusCode::TOO_MANY_REQUESTS));
    }
    #[test]
    fn no_external_redirects_or_credentials() {
        for value in [
            "http://github.com",
            "https://github.com.example.net",
            "https://github.com@localhost",
            "https://github.com:8080",
            "https://example.net",
        ] {
            assert!(!allowed(&Url::parse(value).unwrap()));
        }
        assert!(allowed(&Url::parse(API).unwrap()));
    }
}
