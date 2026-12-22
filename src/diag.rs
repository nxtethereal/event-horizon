//! The self-check: read-only tests of every part of the app that talks to Windows, the engine, the graphics driver
//! and the mouse. Nothing is changed by it. It exists so a problem on one PC can be pinned down from one page.
use crate::reg::Hive;
use crate::{engine, native, nvidia, reg, sys, updater};

#[derive(Clone, Copy, PartialEq)]
pub enum Mark { Ok, Note, Fail }

pub struct Item { pub mark: Mark, pub name: &'static str, pub detail: String }

fn add(v: &mut Vec<Item>, mark: Mark, name: &'static str, detail: impl Into<String>) { v.push(Item { mark, name, detail: detail.into() }); }

const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\EventHorizon";
const WEBVIEW_KEYS: [(Hive, &str); 3] = [
    (Hive::Machine, r"SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"),
    (Hive::Machine, r"SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"),
    (Hive::User, r"Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"),
];

/// Runs every check. Takes a few seconds: it starts PowerShell once and asks GitHub for the update manifest.
pub fn run() -> Vec<Item> {
    let mut v = Vec::new();

    // where the app keeps its files
    let dir = sys::data_dir();
    let probe = dir.join("self-check.tmp");
    match std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&probe, b"x")) {
        Ok(()) => {
            let _ = std::fs::remove_file(&probe);
            match native::lock_down(&dir) {
                Ok(_) => add(&mut v, Mark::Ok, "Data folder", format!("{} can be written, by administrators only", dir.display())),
                Err(e) => add(&mut v, Mark::Note, "Data folder", format!("{} can be written, but could not be limited to administrators ({e})", dir.display())),
            }
        }
        Err(e) => add(&mut v, Mark::Fail, "Data folder", format!("{} cannot be written ({e}): settings, logs and undo journals would be lost", dir.display())),
    }

    // the program itself
    let exe = std::env::current_exe().ok();
    let folder = exe.as_ref().and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let where_ = exe.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "unknown".into());
    match reg::get_str(Hive::Machine, UNINSTALL_KEY, "DisplayVersion") {
        Some(ver) => add(&mut v, Mark::Ok, "Program", format!("installed, version {ver}, running from {where_}")),
        None => add(&mut v, Mark::Note, "Program", format!("not installed: running straight from {where_}")),
    }
    match folder.map(|d| d.join("WebView2Loader.dll").exists()) {
        Some(true) => add(&mut v, Mark::Ok, "Panel loader", "WebView2Loader.dll is next to the program"),
        _ => add(&mut v, Mark::Fail, "Panel loader", "WebView2Loader.dll is missing next to the program, so the OpenMouse panel cannot open in the window"),
    }
    match WEBVIEW_KEYS.iter().find_map(|(h, k)| reg::get_str(*h, k, "pv")).filter(|p| !p.is_empty() && p != "0.0.0.0") {
        Some(ver) => add(&mut v, Mark::Ok, "WebView2 runtime", format!("version {ver}")),
        None => add(&mut v, Mark::Fail, "WebView2 runtime", "not found. The OpenMouse panel needs it: install \"WebView2 Runtime\" from Microsoft, or use Open in browser"),
    }

    // Windows read-outs
    match reg::get_str(Hive::Machine, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", "CurrentBuild") {
        Some(b) => add(&mut v, Mark::Ok, "Registry", format!("readable, Windows build {b}")),
        None => add(&mut v, Mark::Fail, "Registry", "the Windows version could not be read from the registry"),
    }
    let d = native::display();
    if d.ok { add(&mut v, if d.max_hz > d.hz + 1 { Mark::Note } else { Mark::Ok }, "Display", format!("{}x{} at {} Hz, highest offered {} Hz", d.width, d.height, d.hz, d.max_hz)); }
    else { add(&mut v, Mark::Fail, "Display", "the current display mode could not be read"); }
    let (procs, svcs) = (native::process_count(), native::services_running());
    add(&mut v, if procs > 0 && svcs > 0 { Mark::Ok } else { Mark::Fail }, "Counts", format!("{procs} processes, {svcs} services running"));
    let drives = native::fixed_drives();
    add(&mut v, if drives.is_empty() { Mark::Fail } else { Mark::Ok }, "Drives", if drives.is_empty() { "no fixed drive was found".to_owned() } else { drives.join(" ") });
    let desk = native::desktop_dir();
    add(&mut v, if desk.is_dir() { Mark::Ok } else { Mark::Fail }, "Desktop folder", desk.display().to_string());
    let su = crate::startup::read();
    add(&mut v, Mark::Ok, "Start-up list", format!("{} entries read, {} switched off", su.len(), su.iter().filter(|e| !e.enabled).count()));
    let games = crate::games::read();
    add(&mut v, Mark::Ok, "Games", if games.is_empty() { "none found in the usual places".to_owned() } else { format!("{} found", games.len()) });

    // the engine: one real scan, the same call the window makes when it opens
    match engine::run_blocking("-Detect", 180) {
        Err(e) => add(&mut v, Mark::Fail, "Engine", e),
        Ok((out, err)) => {
            let rows = out.iter().filter(|l| l.starts_with("@@DETECT@@")).count();
            let first_err = err.first().map(|e| e.chars().take(160).collect::<String>());
            if rows == 0 { add(&mut v, Mark::Fail, "Engine", format!("the scan returned nothing usable ({} lines){}", out.len(), first_err.map(|e| format!(": {e}")).unwrap_or_default())); }
            else if let Some(e) = first_err { add(&mut v, Mark::Note, "Engine", format!("scan returned {rows} results, with a message on the error stream: {e}")); }
            else { add(&mut v, Mark::Ok, "Engine", format!("scan returned {rows} results")); }
        }
    }

    // the mouse link
    match omlink::hid_devices() {
        Err(e) => add(&mut v, Mark::Fail, "Mouse link", format!("Windows' device list could not be read ({e})")),
        Ok(list) => {
            let named: Vec<&String> = list.iter().filter(|l| l.len() > 10).collect();
            let shown: Vec<String> = named.iter().take(14).map(|s| s.to_string()).collect();
            add(&mut v, if list.is_empty() { Mark::Note } else { Mark::Ok }, "Mouse link", format!("{} HID interfaces listed{}", list.len(), if shown.is_empty() { String::new() } else { format!(": {}", shown.join("; ")) }));
        }
    }

    // the graphics driver interface
    if sys::gpu_vendor() == "nvidia" {
        let st = nvidia::run("read", None);
        match st.error {
            Some(e) => add(&mut v, Mark::Fail, "NVIDIA driver", e),
            None => add(&mut v, Mark::Ok, "NVIDIA driver", format!("{} settings read (power: {}, low latency: {}, V-Sync: {})", st.values.len(), st.power_text(), st.latency_text(), st.vsync_text())),
        }
    } else {
        add(&mut v, Mark::Note, "NVIDIA driver", "no NVIDIA card, so the driver settings window is not offered");
    }

    // updates
    match updater::check() {
        Ok(Some(info)) => add(&mut v, Mark::Ok, "Updates", format!("GitHub answered: newest is {}{}", info.version, if updater::is_newer(crate::app::VERSION, &info.version) { " (newer than this copy)" } else { "" })),
        Ok(None) => add(&mut v, Mark::Note, "Updates", "GitHub answered, but no 2.x version is published there"),
        Err(e) => add(&mut v, Mark::Note, "Updates", e),
    }

    // the lab's own maths, briefly, on the first core
    let stop = std::sync::atomic::AtomicBool::new(false);
    let r = crate::labtools::core_run(0, 0.25, &stop, false);
    add(&mut v, if r.errors == 0 && r.rounds > 0 { Mark::Ok } else { Mark::Fail }, "Core check", format!("{} rounds on core 0, {} wrong answers{}", r.rounds, r.errors, if r.pinned { "" } else { ", could not be pinned to the core" }));
    v
}

pub fn failures(items: &[Item]) -> usize { items.iter().filter(|i| i.mark == Mark::Fail).count() }

/// The check as text, one line each, for the dialog, the saved file and the support report.
pub fn text(items: &[Item]) -> String {
    let mut s = String::new();
    for i in items {
        let tag = match i.mark { Mark::Ok => "OK  ", Mark::Note => "NOTE", Mark::Fail => "FAIL" };
        s.push_str(&format!("{tag}  {}: {}\r\n", i.name, i.detail));
    }
    s
}

/// Runs the check and keeps the result next to the logs as self-check.txt.
pub fn run_and_save() -> (usize, String) {
    let items = run();
    let (y, mo, da, h, mi, _) = native::local_now();
    let body = format!("{} {} self-check, {y:04}-{mo:02}-{da:02} {h:02}:{mi:02}\r\n{}", crate::app::APP_NAME, crate::app::VERSION, text(&items));
    let _ = std::fs::write(sys::data_dir().join("self-check.txt"), &body);
    (failures(&items), body)
}
