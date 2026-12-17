//! Per-game Windows settings: the same two values the Settings app and the exe's Properties dialog write.
//! HKCU only, one value per exe, nothing global, nothing anti-cheat reads. Not Image File Execution Options.
use crate::reg::{self, Hive};
use crate::sys;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Game { pub name: String, pub exe: String, pub source: &'static str, pub manual: bool, pub high_gpu: bool, pub no_fso: bool }

const GPU_KEY: &str = "Software\\Microsoft\\DirectX\\UserGpuPreferences";
const LAYERS_KEY: &str = "Software\\Microsoft\\Windows NT\\CurrentVersion\\AppCompatFlags\\Layers";
const FSO_FLAG: &str = "DISABLEDXMAXIMIZEDWINDOWEDMODE";

/// display name, Steam folder under steamapps\common, exe names to look for inside it
const STEAM: &[(&str, &str, &str)] = &[
    ("Counter-Strike 2", "Counter-Strike Global Offensive", "cs2.exe"),
    ("Apex Legends", "Apex Legends", "r5apex_dx12.exe;r5apex.exe"),
    ("Overwatch 2", "Overwatch", "Overwatch.exe"),
    ("Rainbow Six Siege", "Tom Clancy's Rainbow Six Siege", "RainbowSix.exe;RainbowSix_DX11.exe"),
    ("THE FINALS", "THE FINALS", "Discovery.exe"),
    ("Marvel Rivals", "MarvelRivals", "Marvel-Win64-Shipping.exe"),
    ("Deadlock", "Deadlock", "deadlock.exe;project8.exe"),
    ("PUBG", "PUBG", "TslGame.exe"),
    ("Rust", "Rust", "RustClient.exe"),
    ("Team Fortress 2", "Team Fortress 2", "tf_win64.exe"),
    ("KovaaK's", "FPSAimTrainer", "FPSAimTrainer-Win64-Shipping.exe"),
    ("Aim Lab", "Aim Lab", "AimLab_tb.exe"),
];

fn manual_file() -> PathBuf { sys::data_dir().join("games.txt") }
fn stem(path: &str) -> String { let f = path.rsplit(['\\', '/']).next().unwrap_or(path); f.rsplit_once('.').map(|(a, _)| a).unwrap_or(f).to_owned() }
fn is_exe(name: &str) -> bool { name.len() > 4 && name.to_lowercase().ends_with(".exe") }

pub fn read() -> Vec<Game> {
    let mut list: Vec<Game> = Vec::new();
    {
        let mut add = |name: &str, exe: &str, source: &'static str, manual: bool| {
            if exe.trim().is_empty() || list.iter().any(|g| g.exe.eq_ignore_ascii_case(exe)) { return; }
            list.push(Game { name: name.to_owned(), exe: exe.to_owned(), source, manual, high_gpu: false, no_fso: false });
        };
        if cfg!(not(windows)) {   // the test rig
            add("VALORANT", "C:\\Riot Games\\VALORANT\\live\\ShooterGame\\Binaries\\Win64\\VALORANT-Win64-Shipping.exe", "Riot", false);
            add("Counter-Strike 2", "D:\\SteamLibrary\\steamapps\\common\\Counter-Strike Global Offensive\\game\\bin\\win64\\cs2.exe", "Steam", false);
            add("KovaaK's", "D:\\SteamLibrary\\steamapps\\common\\FPSAimTrainer\\FPSAimTrainer\\Binaries\\Win64\\FPSAimTrainer-Win64-Shipping.exe", "Steam", false);
            add("osu!", "C:\\Users\\you\\AppData\\Local\\osu!\\osu!.exe", "Installed", false);
        } else {
            find_riot(&mut add); find_steam(&mut add); find_epic(&mut add); find_others(&mut add);
        }
        // anything already carrying one of our two settings, wherever it is installed
        for n in reg::value_names(Hive::User, GPU_KEY) { if is_exe(&n) && token(reg::get_str(Hive::User, GPU_KEY, &n).as_deref(), "GpuPreference").as_deref() == Some("2") { add(&stem(&n), &n, "Set earlier", false); } }
        for n in reg::value_names(Hive::User, LAYERS_KEY) { if is_exe(&n) && has_flag(reg::get_str(Hive::User, LAYERS_KEY, &n).as_deref(), FSO_FLAG) { add(&stem(&n), &n, "Set earlier", false); } }
        for m in read_manual() { add(&stem(&m), &m, "Added by you", true); }
    }
    let manual = read_manual();
    for g in list.iter_mut() { if manual.iter().any(|m| m.eq_ignore_ascii_case(&g.exe)) { g.manual = true; } refresh(g); }
    list.sort_by_key(|g| g.name.to_lowercase());
    list
}

pub fn refresh(g: &mut Game) {
    g.high_gpu = token(reg::get_str(Hive::User, GPU_KEY, &g.exe).as_deref(), "GpuPreference").as_deref() == Some("2");
    g.no_fso = has_flag(reg::get_str(Hive::User, LAYERS_KEY, &g.exe).as_deref(), FSO_FLAG);
}

// ---------------------------------------------------------------- the two switches

/// "GpuPreference=2;" = high performance GPU. Other tokens in the value (Windows keeps per-app VRR / Auto HDR there) are preserved.
pub fn set_gpu(g: &mut Game, on: bool) -> Result<(), String> {
    let v = with_token(reg::get_str(Hive::User, GPU_KEY, &g.exe).as_deref(), "GpuPreference", if on { Some("2") } else { None });
    if v.is_empty() { reg::delete(Hive::User, GPU_KEY, &g.exe)?; } else { reg::set_str(Hive::User, GPU_KEY, &g.exe, &v)?; }
    g.high_gpu = on;
    Ok(())
}

/// "~ DISABLEDXMAXIMIZEDWINDOWEDMODE" = the "Disable fullscreen optimizations" tick box. Other compatibility flags are preserved.
pub fn set_fso(g: &mut Game, on: bool) -> Result<(), String> {
    let v = with_flag(reg::get_str(Hive::User, LAYERS_KEY, &g.exe).as_deref(), FSO_FLAG, on);
    if v.is_empty() { reg::delete(Hive::User, LAYERS_KEY, &g.exe)?; } else { reg::set_str(Hive::User, LAYERS_KEY, &g.exe, &v)?; }
    g.no_fso = on;
    Ok(())
}

fn parts(value: Option<&str>, sep: char) -> Vec<String> { value.unwrap_or("").split(sep).map(|p| p.trim().to_owned()).filter(|p| !p.is_empty()).collect() }
fn key_is(part: &str, name: &str) -> bool { part.split_once('=').map(|(k, _)| k.trim().eq_ignore_ascii_case(name)).unwrap_or(false) }

pub fn token(value: Option<&str>, name: &str) -> Option<String> {
    parts(value, ';').iter().find(|p| key_is(p, name)).and_then(|p| p.split_once('=').map(|(_, v)| v.trim().to_owned()))
}

pub fn with_token(value: Option<&str>, name: &str, new: Option<&str>) -> String {
    let mut p: Vec<String> = parts(value, ';').into_iter().filter(|x| !key_is(x, name)).collect();
    if let Some(v) = new { p.insert(0, format!("{name}={v}")); }
    if p.is_empty() { String::new() } else { p.join(";") + ";" }
}

pub fn has_flag(value: Option<&str>, flag: &str) -> bool { parts(value, ' ').iter().any(|p| p.eq_ignore_ascii_case(flag)) }

pub fn with_flag(value: Option<&str>, flag: &str, on: bool) -> String {
    let mut p: Vec<String> = parts(value, ' ').into_iter().filter(|x| x != "~" && !x.eq_ignore_ascii_case(flag)).collect();
    if on { p.push(flag.to_owned()); }
    if p.is_empty() { String::new() } else { format!("~ {}", p.join(" ")) }
}

// ---------------------------------------------------------------- your own additions

pub fn read_manual() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Ok(t) = std::fs::read_to_string(manual_file()) {
        for l in t.lines().map(|l| l.trim().trim_start_matches('\u{feff}')).filter(|l| !l.is_empty()) { if !out.iter().any(|o| o.eq_ignore_ascii_case(l)) { out.push(l.to_owned()); } }
    }
    out
}
fn write_manual(list: &[String]) { let _ = std::fs::create_dir_all(sys::data_dir()); let _ = std::fs::write(manual_file(), list.join("\r\n") + "\r\n"); }
pub fn add_manual(exe: &str) { let mut l = read_manual(); if !l.iter().any(|o| o.eq_ignore_ascii_case(exe)) { l.push(exe.to_owned()); write_manual(&l); } }
pub fn remove_manual(exe: &str) { let l: Vec<String> = read_manual().into_iter().filter(|o| !o.eq_ignore_ascii_case(exe)).collect(); write_manual(&l); }

// ---------------------------------------------------------------- finding installed games

type Add<'a> = dyn FnMut(&str, &str, &'static str, bool) + 'a;
fn reg_any(key: &str, name: &str) -> Option<String> { reg::get_str(Hive::User, key, name).or_else(|| reg::get_str(Hive::Machine, key, name)).filter(|s| !s.is_empty()) }
fn show(p: &Path) -> String { p.to_string_lossy().into_owned() }

fn find_riot(add: &mut Add) {
    let rel = "ShooterGame\\Binaries\\Win64\\VALORANT-Win64-Shipping.exe";
    let mut roots: Vec<PathBuf> = Vec::new();
    for h in [Hive::User, Hive::Machine] {
        if let Some(loc) = reg::get_str(h, "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Riot Game valorant.live", "InstallLocation").filter(|s| !s.is_empty()) { roots.push(PathBuf::from(loc.trim_matches('"'))); }
    }
    for d in crate::native::fixed_drives() { roots.push(Path::new(&d).join("Riot Games\\VALORANT\\live")); }
    for r in roots { let exe = r.join(rel); if exe.is_file() { add("VALORANT", &show(&exe), "Riot", false); return; } }
}

/// Every "path" "..." pair in Steam's libraryfolders.vdf.
pub fn vdf_paths(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("\"path\"") {
        rest = &rest[i + 6..];
        let t = rest.trim_start();
        if let Some(body) = t.strip_prefix('"') { if let Some(end) = body.find('"') { out.push(body[..end].replace("\\\\", "\\")); rest = &body[end + 1..]; } }
    }
    out
}

fn find_steam(add: &mut Add) {
    let steam = reg::get_str(Hive::User, "Software\\Valve\\Steam", "SteamPath").filter(|s| !s.is_empty()).or_else(|| reg::get_str(Hive::Machine, "SOFTWARE\\WOW6432Node\\Valve\\Steam", "InstallPath"));
    let Some(steam) = steam.filter(|s| !s.is_empty()) else { return };
    let steam = steam.replace('/', "\\");
    let mut libs = vec![steam.clone()];
    if let Ok(vdf) = std::fs::read_to_string(Path::new(&steam).join("steamapps\\libraryfolders.vdf")) { for p in vdf_paths(&vdf) { if !libs.iter().any(|l| l.eq_ignore_ascii_case(&p)) { libs.push(p); } } }
    for lib in &libs {
        for (name, folder, exes) in STEAM {
            let dir = Path::new(lib).join("steamapps\\common").join(folder);
            if !dir.is_dir() { continue; }
            for exe in exes.split(';') { if let Some(hit) = find_file(&dir, &|n| n.eq_ignore_ascii_case(exe), 6) { add(name, &show(&hit), "Steam", false); break; } }
        }
    }
}

fn find_epic(add: &mut Add) {
    let Some(pd) = std::env::var_os("ProgramData") else { return };
    let Ok(dir) = std::fs::read_dir(Path::new(&pd).join("Epic\\EpicGamesLauncher\\Data\\Manifests")) else { return };
    for f in dir.flatten() {
        if f.path().extension().map(|e| !e.eq_ignore_ascii_case("item")).unwrap_or(true) { continue; }
        let Ok(text) = std::fs::read_to_string(f.path()) else { continue };
        let Ok(j) = serde_json::from_str::<serde_json::Value>(&text) else { continue };
        let s = |k: &str| j.get(k).and_then(|v| v.as_str()).unwrap_or("").to_owned();
        let (loc, name, launch) = (s("InstallLocation"), s("DisplayName"), s("LaunchExecutable"));
        if loc.is_empty() || !Path::new(&loc).is_dir() { continue; }
        // Unreal games launch through a small stub; the settings have to sit on the real game exe
        let mut exe = find_file(Path::new(&loc), &|n| n.to_lowercase().ends_with("-win64-shipping.exe"), 6);
        if exe.is_none() && !launch.is_empty() { let p = Path::new(&loc).join(launch.replace('/', "\\")); if p.is_file() { exe = Some(p); } }
        if let Some(exe) = exe { let e = show(&exe); add(if name.is_empty() { stem(&e) } else { name }.as_str(), &e, "Epic", false); }
    }
}

fn find_others(add: &mut Add) {
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let p = Path::new(&local).join("osu!\\osu!.exe"); if p.is_file() { add("osu!", &show(&p), "Installed", false); }
        let p = Path::new(&local).join("osulazer\\current\\osu!.exe"); if p.is_file() { add("osu!(lazer)", &show(&p), "Installed", false); }
    }
    let mut ow: Vec<PathBuf> = Vec::new();
    if let Some(loc) = reg_any("SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Overwatch", "InstallLocation") { ow.push(PathBuf::from(loc)); }
    for d in crate::native::fixed_drives() { ow.push(Path::new(&d).join("Program Files (x86)\\Overwatch")); }
    for r in ow { let exe = r.join("_retail_\\Overwatch.exe"); if exe.is_file() { add("Overwatch 2", &show(&exe), "Battle.net", false); break; } }
}

#[cfg(windows)]
fn is_link(p: &Path) -> bool { use std::os::windows::fs::MetadataExt; std::fs::symlink_metadata(p).map(|m| m.file_attributes() & 0x400 != 0).unwrap_or(true) }
#[cfg(not(windows))]
fn is_link(p: &Path) -> bool { std::fs::symlink_metadata(p).map(|m| m.file_type().is_symlink()).unwrap_or(true) }

/// Breadth-first so the shallowest match wins; bounded depth, never follows links.
pub fn find_file(root: &Path, wanted: &dyn Fn(&str) -> bool, max_depth: usize) -> Option<PathBuf> {
    let mut level = vec![root.to_path_buf()];
    for _ in 0..=max_depth {
        let mut next = Vec::new();
        for dir in &level {
            let Ok(rd) = std::fs::read_dir(dir) else { continue };
            let mut hits: Vec<PathBuf> = Vec::new();
            let mut subs: Vec<PathBuf> = Vec::new();
            for e in rd.flatten() {
                let p = e.path();
                let Ok(ft) = e.file_type() else { continue };
                if ft.is_file() { if wanted(&e.file_name().to_string_lossy()) { hits.push(p); } }
                else if ft.is_dir() && !is_link(&p) { subs.push(p); }
            }
            if !hits.is_empty() { hits.sort_by_key(|h| h.as_os_str().len()); return hits.into_iter().next(); }
            next.extend(subs);
        }
        if next.is_empty() { break; }
        level = next;
    }
    None
}

/// The value editing must never lose somebody else's tokens or flags.
pub fn self_test() -> String {
    let mut bad: Vec<String> = Vec::new();
    let mut eq = |what: &str, got: String, want: &str| if got != want { bad.push(format!("{what}: got '{got}' want '{want}'")); };
    eq("gpu on empty", with_token(None, "GpuPreference", Some("2")), "GpuPreference=2;");
    eq("gpu on keeps others", with_token(Some("GpuPreference=1;AutoHDREnable=1;"), "GpuPreference", Some("2")), "GpuPreference=2;AutoHDREnable=1;");
    eq("gpu off keeps others", with_token(Some("GpuPreference=2;VRROptimizeEnable=0;"), "GpuPreference", None), "VRROptimizeEnable=0;");
    eq("gpu off last", with_token(Some("GpuPreference=2;"), "GpuPreference", None), "");
    eq("gpu read", token(Some("AutoHDREnable=1;GpuPreference=2;"), "GpuPreference").unwrap_or_default(), "2");
    eq("fso on empty", with_flag(None, FSO_FLAG, true), &format!("~ {FSO_FLAG}"));
    eq("fso on keeps others", with_flag(Some("~ HIGHDPIAWARE"), FSO_FLAG, true), &format!("~ HIGHDPIAWARE {FSO_FLAG}"));
    eq("fso off keeps others", with_flag(Some(&format!("~ {FSO_FLAG} RUNASADMIN")), FSO_FLAG, false), "~ RUNASADMIN");
    eq("fso off last", with_flag(Some(&format!("~ {FSO_FLAG}")), FSO_FLAG, false), "");
    eq("fso twice", with_flag(Some(&format!("~ {FSO_FLAG}")), FSO_FLAG, true), &format!("~ {FSO_FLAG}"));
    eq("fso read", has_flag(Some(&format!("~ HIGHDPIAWARE {FSO_FLAG}")), FSO_FLAG).to_string(), "true");
    eq("vdf", vdf_paths("\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n\t}\n}").join("|"), "C:\\Program Files (x86)\\Steam|D:\\SteamLibrary");
    eq("stem", stem("D:\\Games\\Old\\old.exe"), "old");
    if bad.is_empty() { "games value editing: 13 of 13 ok".into() } else { format!("games value editing FAILED: {}", bad.join("; ")) }
}
