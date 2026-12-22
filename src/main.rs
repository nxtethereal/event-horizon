//! Event Horizon: Windows 11 debloat and latency tuning.
//! Copyright (C) EtherealAim. Licensed under the GNU Affero General Public License v3.0 or later.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod bios;
mod blackhole;
mod catalog;
mod catalog_data;
mod diag;
mod engine;
mod games;
mod gpu;
mod home;
mod labtools;
mod local;
mod mouse;
mod native;
mod nvidia;
mod pages;
mod panel;
mod reg;
mod share;
mod startup;
mod webpanel;
mod sys;
mod theme;
mod runs;
mod finder;
mod updater;
mod tools;
mod ui;

use eframe::egui;

/// A crash leaves a note next to the logs, so it can be looked into afterwards.
pub fn crash_note(text: &str) {
    let dir = sys::data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let (y, mo, d, h, mi, s) = native::local_now();
    let _ = std::fs::write(dir.join("rust-crash.txt"), format!("Event Horizon {}, {y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}\r\n{text}\r\n", app::VERSION));
}

fn main() {
    std::panic::set_hook(Box::new(|info| crash_note(&format!("{info}"))));
    native::note_faults();
    // test hook: run only the mouse link, without a window
    if std::env::var("EVENTHORIZON_LINK_ONLY").is_ok() {
        match omlink::start(panel::ASSETS) { Ok(()) => println!("link at {}", omlink::url()), Err(e) => { println!("link failed: {e}"); return; } }
        std::thread::sleep(std::time::Duration::from_secs(std::env::var("EVENTHORIZON_LINK_ONLY").ok().and_then(|v| v.parse().ok()).unwrap_or(30)));
        omlink::stop();
        return;
    }
    // the NVIDIA driver calls run in a copy of this program, so a driver fault cannot take the window down
    let argv: Vec<String> = std::env::args().collect();
    if argv.len() >= 3 && argv[1] == "--nv" { nvidia::helper(&argv[2..]); return; }
    // the checks that need no window: value editing, share codes, start-up flags
    if std::env::args().any(|a| a == "--selftest") {
        // a windowed program has no console on Windows, so the result also goes next to the logs
        let _ = native::lock_down(&sys::data_dir());
        let report = app::App::native_report();
        let _ = std::fs::create_dir_all(sys::data_dir());
        let logic = selftest();
        let _ = std::fs::write(sys::data_dir().join("selftest.txt"), format!("{report}\r\n{}\r\n", logic.replace('\n', "\r\n")));
        println!("{logic}");
        // on Windows: the same check the window offers under Home > Restore, kept as self-check.txt
        if cfg!(windows) || std::env::var("EVENTHORIZON_SELFCHECK").is_ok() { let (bad, body) = diag::run_and_save(); println!("{body}"); if bad > 0 { std::process::exit(2); } }
        return;
    }
    if !native::single_instance(std::env::args().any(|a| a == "--updated")) { native::message(app::APP_NAME, &format!("{} is already open.", app::APP_NAME)); return; }
    // administrators only from here on: the engine script, undo journals and updates in this folder are used as administrator
    if let Err(e) = native::lock_down(&sys::data_dir()) { let _ = std::fs::write(sys::data_dir().join("folder-note.txt"), format!("The folder could not be limited to administrators ({e}).\r\n")); } else { let _ = std::fs::remove_file(sys::data_dir().join("folder-note.txt")); }
    home::prune_logs(60);
    updater::clear_downloads();
    // preview builds leave a read-out of what the Windows-only parts detected next to the logs, so they can be checked
    if app::PREVIEW { std::thread::spawn(|| { let _ = std::fs::create_dir_all(sys::data_dir()); let _ = std::fs::write(sys::data_dir().join("preview-readout.txt"), app::App::native_report()); }); }
    if let Err(e) = run() { crash_note(&format!("The window could not be created: {e}")); }
}

fn run() -> eframe::Result<()> {
    // where the window was left last time: "@window2=x,y,width,height,maximised" in the settings file
    let saved: Option<Vec<f32>> = std::fs::read_to_string(sys::data_dir().join("app-settings.txt")).ok().and_then(|t| t.lines().find_map(|l| l.trim().strip_prefix("@window2=").map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect())));
    let saved = saved.filter(|n: &Vec<f32>| n.len() >= 5 && n[2] >= 980.0 && n[3] >= 640.0 && n[2] <= 8000.0 && n[3] <= 5000.0 && n[0] > -200.0 && n[1] > -50.0 && n[0] < 10000.0 && n[1] < 6000.0);
    let size = saved.as_ref().map(|n| [n[2], n[3]]).unwrap_or([1240.0, 880.0]);
    let mut viewport = egui::ViewportBuilder::default().with_title(app::APP_NAME).with_inner_size(size).with_min_inner_size([980.0, 640.0]).with_decorations(false)
        // taskbar, Alt+Tab and title icon: the same black hole as the emblem (the exe's own icon is assets/app.ico)
        .with_icon(egui::IconData { rgba: include_bytes!("../assets/icon-256.rgba").to_vec(), width: 256, height: 256 });
    if let Some(n) = &saved { viewport = viewport.with_position([n[0], n[1]]); if n[4] >= 1.0 { viewport = viewport.with_maximized(true); } }
    let opts = eframe::NativeOptions { viewport, centered: saved.is_none(), ..Default::default() };
    eframe::run_native(app::APP_NAME, opts, Box::new(|cc| Ok(Box::new(app::App::new(cc)))))
}

pub fn selftest() -> String {
    [games::self_test(), share::self_test(), startup::self_test(), bios::self_test(), nvidia::self_test(), labtools::self_test(), updater::self_test(), home::self_test(), runs::self_test(), finder::self_test(), engine::self_test()].join("\n")
}
