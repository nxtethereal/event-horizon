//! Updates come from one place only: the public repository below. It holds latest.json, a small manifest naming the
//! newest version, its notes, its SHA-256 and where the installer is. Nothing is sent except ordinary HTTPS requests
//! to GitHub, made with Windows' own downloader.
//!
//! The manifest's top level describes the 1.x line (the .NET app reads it and ignores everything else). This app reads
//! the "v2" object next to it. A download is run only if it (1) came from that repository, (2) matches the SHA-256 in
//! the manifest and (3) is named as a newer version than this one.
use crate::{native, sys};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

pub const REPO: &str = "nxtethereal/event-horizon";
pub fn page() -> String { format!("https://github.com/{REPO}") }
fn manifest_url() -> String { format!("https://raw.githubusercontent.com/{REPO}/main/latest.json") }
fn from_our_repo(url: &str) -> bool {
    let l = url.to_lowercase();
    l.starts_with(&format!("https://github.com/{REPO}/releases/download/")) || l.starts_with(&format!("https://raw.githubusercontent.com/{REPO}/"))
}

#[derive(Clone, Debug, Default)]
pub struct Info { pub version: String, pub notes: String, pub url: String, pub sha256: String, pub size: u64 }

/// "v3.10" / "3.10.0" / "Event Horizon 3.10" -> comparable numbers. None when there is no version in the text.
pub fn parse_version(text: &str) -> Option<[u32; 3]> {
    let start = text.find(|c: char| c.is_ascii_digit())?;
    let mut v = [0u32; 3];
    let mut rest = &text[start..];
    for (i, slot) in v.iter_mut().enumerate() {
        let digits = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
        if digits == 0 { break; }
        *slot = rest[..digits].parse().unwrap_or(0);
        rest = &rest[digits..];
        if i == 2 || !rest.starts_with('.') || !rest[1..].starts_with(|c: char| c.is_ascii_digit()) { break; }
        rest = &rest[1..];
    }
    Some(v)
}

pub fn is_newer(current: &str, candidate: &str) -> bool {
    match (parse_version(current), parse_version(candidate)) { (Some(a), Some(b)) => b > a, _ => false }
}

/// Reads the manifest. Ok(None) = it is readable but names no 2.x build.
pub fn parse(json: &str) -> Result<Option<Info>, String> {
    let root: serde_json::Value = serde_json::from_str(json).map_err(|e| format!("Could not read the update manifest ({e})."))?;
    let Some(v2) = root.get("v2").filter(|v| v.is_object()) else { return if root.is_object() { Ok(None) } else { Err("The update manifest is not what was expected.".into()) } };
    let text = |k: &str| v2.get(k).and_then(|v| v.as_str()).unwrap_or("").to_owned();
    let Some(ver) = parse_version(&text("version")) else { return Err("The update manifest has no version number.".into()) };
    let mut info = Info { version: if ver[2] > 0 { format!("{}.{}.{}", ver[0], ver[1], ver[2]) } else { format!("{}.{}", ver[0], ver[1]) }, notes: text("notes").replace("\r\n", "\n").trim().to_owned(), ..Default::default() };
    let url = text("url");
    if from_our_repo(&url) && url.to_lowercase().ends_with(".exe") { info.url = url; }
    let sha = text("sha256");
    if sha.len() == 64 && sha.bytes().all(|b| b.is_ascii_hexdigit()) { info.sha256 = sha.to_lowercase(); }
    info.size = v2.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
    Ok(Some(info))
}

/// Downloads go into a folder only administrators can write to, not the temp folder: between the check and the start of
/// the installer nothing else can swap the file.
fn folder() -> PathBuf { sys::data_dir().join("update") }
fn temp(name: &str) -> PathBuf { let d = folder(); let _ = std::fs::create_dir_all(&d); d.join(name) }

/// At start: an installer from the last update is of no use any more. It can still be finishing, so it is given a moment.
pub fn clear_downloads() {
    let (d, started) = (folder(), std::time::SystemTime::now());
    if !d.is_dir() { return; }
    std::thread::spawn(move || for wait in [6u64, 30] {
        std::thread::sleep(std::time::Duration::from_secs(wait));
        // only what was there before this start: a check or an update of this session may be writing here
        if let Ok(list) = std::fs::read_dir(&d) { for f in list.flatten() { if f.metadata().and_then(|m| m.modified()).map(|m| m < started).unwrap_or(false) { let _ = std::fs::remove_file(f.path()); } } }
        if std::fs::remove_dir(&d).is_ok() { break; }
    });
}

/// Asks GitHub for the manifest. Blocking: call it off the UI thread.
pub fn check() -> Result<Option<Info>, String> {
    let file = temp(&format!("eh-latest-{}.json", std::process::id()));
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    // the query string only stops Windows handing back a cached copy
    let got = native::download(&format!("{}?t={stamp}", manifest_url()), &file).map_err(|e| format!("Could not reach GitHub: {e}."));
    let text = got.and_then(|_| std::fs::read_to_string(&file).map_err(|e| format!("Could not read the update manifest ({e}).")));
    let _ = std::fs::remove_file(&file);
    parse(&text?)
}

pub fn sha256_of(path: &std::path::Path) -> Result<String, String> {
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    std::io::copy(&mut f, &mut h).map_err(|e| e.to_string())?;
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Downloads the installer and checks it. Returns its path.
pub fn fetch(info: &Info, current: &str) -> Result<PathBuf, String> {
    if info.url.is_empty() || !from_our_repo(&info.url) { return Err("This release has no installer to download.".into()); }
    if info.sha256.is_empty() { return Err("This release publishes no SHA-256 for its installer, so it won't be installed automatically. Download it from the GitHub page instead.".into()); }
    if !is_newer(current, &info.version) { return Err("That is not a newer version than this one.".into()); }
    let _ = std::fs::remove_dir_all(folder());   // a fresh folder, so nobody else holds rights on it
    let file = temp(&format!("EventHorizon-Setup-{}.exe", info.version));
    native::download(&info.url, &file).map_err(|e| format!("Download failed: {e}. Nothing was changed."))?;
    let size = std::fs::metadata(&file).map(|m| m.len()).unwrap_or(0);
    if size == 0 || size > 96 * 1024 * 1024 { let _ = std::fs::remove_file(&file); return Err("The download is not the size an installer for this app should be, so it was thrown away. Nothing was changed.".into()); }
    match sha256_of(&file) {
        Ok(got) if got.eq_ignore_ascii_case(&info.sha256) => Ok(file),
        _ => { let _ = std::fs::remove_file(&file); Err("The download does not match its published SHA-256, so it was thrown away. Nothing was changed.".into()) }
    }
}

/// Starts the checked installer; the app closes straight after so its files can be replaced.
pub fn run_installer(file: &std::path::Path) -> Result<(), String> {
    if cfg!(not(windows)) { let _ = std::fs::write(sys::data_dir().join("rig-installer-run.txt"), file.to_string_lossy().as_bytes()); return Ok(()); }
    std::process::Command::new(file).arg("/UPDATE").spawn().map(|_| ()).map_err(|e| format!("The installer could not start ({e}). It is at {}.", file.display()))
}

pub fn self_test() -> String {
    let (mut ok, mut n) = (0, 0);
    let mut t = |c: bool| { n += 1; if c { ok += 1; } };
    t(is_newer("3.8", "v3.9")); t(is_newer("3.9", "3.10")); t(!is_newer("3.10", "3.9")); t(!is_newer("3.8", "3.8.0")); t(is_newer("3.8", "3.8.1")); t(!is_newer("3.8", "banana"));
    t(is_newer("2.0", "Event Horizon 2.0.1")); t(parse_version("v2.") == Some([2, 0, 0]));
    let h = "a".repeat(64);
    let good = format!("{{\"version\":\"1.6\",\"url\":\"https://raw.githubusercontent.com/{REPO}/abc/EventHorizon.exe\",\"sha256\":\"{h}\",\"v2\":{{\"version\":\"2.1\",\"notes\":\"a\\r\\nb\",\"sha256\":\"{}\",\"size\":12000000,\"url\":\"https://github.com/{REPO}/releases/download/v2.1/EventHorizon-Setup.exe\"}}}}", h.to_uppercase());
    let u = parse(&good).ok().flatten();
    t(u.as_ref().map(|u| u.version == "2.1" && u.sha256 == h && u.size == 12000000 && u.url.ends_with("/v2.1/EventHorizon-Setup.exe") && u.notes == "a\nb").unwrap_or(false));
    // an installer hosted anywhere else is ignored
    let evil = parse(&good.replace(&format!("https://github.com/{REPO}/releases/download/v2.1/"), "https://example.com/")).ok().flatten();
    t(evil.map(|e| e.url.is_empty()).unwrap_or(false));
    let other = parse(&good.replace(&format!("github.com/{REPO}/releases"), "github.com/someone-else/event-horizon/releases")).ok().flatten();
    t(other.map(|e| e.url.is_empty()).unwrap_or(false));
    // the 1.x manifest as it is published today: readable, no 2.x build named
    t(matches!(parse(&format!("{{\"version\":\"1.6\",\"notes\":\"x\",\"sha256\":\"{h}\",\"size\":1158144,\"url\":\"https://raw.githubusercontent.com/{REPO}/174f836/EventHorizon.exe\"}}")), Ok(None)));
    t(parse("not json").is_err()); t(parse("[1,2]").is_err());
    t(parse("{\"v2\":{\"notes\":\"no version\"}}").is_err());
    format!("updater: {ok} of {n} ok")
}
