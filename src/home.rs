//! Home: run history, the restart that is still owed, the counts over time, the support report and updates.
use crate::app::{App, Dialog, APP_NAME, VERSION};
use crate::catalog::{self, FEATURES};
use crate::pages::action_card;
use crate::theme::*;
use crate::{native, sys, updater};
use eframe::egui::{self, Align2, Pos2, Sense, Stroke, StrokeKind, Ui, Vec2};
use std::collections::BTreeSet;
use std::path::PathBuf;

fn file(name: &str) -> PathBuf { sys::data_dir().join(name) }
fn read_set(name: &str) -> BTreeSet<String> {
    std::fs::read_to_string(file(name)).map(|t| t.lines().map(|l| l.trim().trim_start_matches('\u{feff}').to_owned()).filter(|l| !l.is_empty()).collect()).unwrap_or_default()
}
fn write_set<'a>(name: &str, items: impl Iterator<Item = &'a String>) {
    let _ = std::fs::create_dir_all(sys::data_dir());
    let _ = sys::write_whole(&file(name), &items.map(|s| format!("{s}\r\n")).collect::<String>());
}

pub fn numbers_after(text: &str, word: &str, labels: &[&str]) -> Option<Vec<u32>> {
    let mut rest = &text[text.find(word)? + word.len()..];
    let mut out = Vec::new();
    for label in labels {
        rest = &rest[rest.find(label)? + label.len()..];
        let t = rest.trim_start();
        let digits = t.bytes().take_while(|b| b.is_ascii_digit()).count();
        if digits == 0 { return None; }
        out.push(t[..digits].parse().ok()?);
        rest = &t[digits..];
    }
    Some(out)
}

pub fn read_counts() -> Vec<(u64, u32, u32)> {
    let mut out = Vec::new();
    if let Ok(t) = std::fs::read_to_string(file("counts.txt")) {
        for l in t.lines() {
            let f: Vec<&str> = l.trim().split('|').collect();
            if f.len() >= 3 { if let (Ok(t), Ok(p), Ok(s)) = (f[0].parse::<u64>(), f[1].parse::<u32>(), f[2].parse::<i64>()) { if p > 0 { out.push((t, p, s.max(0) as u32)); } } }
        }
    }
    out
}

fn add_counts(processes: u32, services: u32) {
    if processes == 0 { return; }
    let mut lines: Vec<String> = std::fs::read_to_string(file("counts.txt")).map(|t| t.lines().map(|l| l.trim().to_owned()).filter(|l| !l.is_empty()).collect()).unwrap_or_default();
    lines.push(format!("{}|{processes}|{}", sys::dotnet_ticks_now(), if services > 0 { services as i64 } else { -1 }));
    if lines.len() > 120 { lines.drain(..lines.len() - 120); }
    let _ = std::fs::create_dir_all(sys::data_dir());
    let _ = sys::write_whole(&file("counts.txt"), &(lines.join("\r\n") + "\r\n"));
}

/// Every engine call writes a log, including the read-only ones, so they pile up fast. Keep the newest and every log
/// of a run that changed something (those are few and go with an undo journal).
pub fn prune_logs(keep: usize) {
    let Ok(dir) = std::fs::read_dir(sys::data_dir()) else { return };
    let mut logs: Vec<String> = dir.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.starts_with("run-") && n.ends_with(".log")).collect();
    logs.sort_by(|a, b| b.cmp(a));
    let old: Vec<String> = logs.into_iter().skip(keep).collect();
    if old.is_empty() { return; }
    std::thread::spawn(move || for name in old {
        let changed = std::fs::read(file(&name)).map(|b| String::from_utf8_lossy(&b).contains("Undo journal written")).unwrap_or(true);
        if !changed { let _ = std::fs::remove_file(file(&name)); }
    });
}

pub fn last_run_needs_restart() -> bool { read_set("last-run.txt").iter().any(|s| catalog::RESTART.contains(&s.as_str())) }

/// The apps "Remove bloat apps" uninstalls, by the names people know, with the packages behind each. Game Bar is not
/// here because it has its own switch.
pub const BLOAT_APPS: &[(&str, &[&str])] = &[
    ("Camera", &["Microsoft.WindowsCamera"]),
    ("Clock and alarms", &["Microsoft.WindowsAlarms"]),
    ("Sticky Notes", &["Microsoft.MicrosoftStickyNotes"]),
    ("Sound Recorder", &["Microsoft.WindowsSoundRecorder"]),
    ("Media Player and Films & TV", &["Microsoft.ZuneMusic", "Microsoft.ZuneVideo"]),
    ("Outlook (new)", &["Microsoft.OutlookForWindows"]),
    ("Mail and Calendar (old)", &["Microsoft.windowscommunicationsapps"]),
    ("Teams", &["Microsoft.Windows.Teams", "MicrosoftTeams", "MSTeams"]),
    ("Phone Link", &["Microsoft.YourPhone", "MicrosoftWindows.CrossDevice"]),
    ("Widgets", &["Microsoft.StartExperiencesApp", "Microsoft.WidgetsPlatformRuntime", "MicrosoftWindows.Client.WebExperience"]),
    ("Copilot", &["Microsoft.Windows.Copilot", "Microsoft.Copilot", "Microsoft.Windows.Ai.Copilot.Provider"]),
    ("Microsoft 365 (Office hub)", &["Microsoft.MicrosoftOfficeHub"]),
    ("Microsoft 365 companions", &["Microsoft.M365Companions"]),
    ("OneNote (Store version)", &["Microsoft.Office.OneNote"]),
    ("To Do", &["Microsoft.Todos"]),
    ("Clipchamp", &["Microsoft.Clipchamp", "Clipchamp.Clipchamp"]),
    ("Weather", &["Microsoft.BingWeather"]),
    ("News", &["Microsoft.BingNews"]),
    ("Bing web search in Start", &["Microsoft.BingSearch"]),
    ("Maps", &["Microsoft.WindowsMaps"]),
    ("Solitaire", &["Microsoft.MicrosoftSolitaireCollection"]),
    ("Quick Assist", &["MicrosoftCorporationII.QuickAssist"]),
    ("Family", &["MicrosoftCorporationII.MicrosoftFamily"]),
    ("Get Help", &["Microsoft.GetHelp"]),
    ("Tips", &["Microsoft.Getstarted"]),
    ("Feedback Hub", &["Microsoft.WindowsFeedbackHub"]),
    ("People", &["Microsoft.People"]),
    ("Whiteboard", &["Microsoft.Whiteboard"]),
    ("Journal", &["Microsoft.MicrosoftJournal"]),
    ("Power Automate", &["Microsoft.PowerAutomateDesktop"]),
    ("Dev Home", &["Microsoft.Windows.DevHome"]),
    ("Cortana", &["Microsoft.549981C3F5F10"]),
    ("3D Viewer", &["Microsoft.Microsoft3DViewer"]),
    ("Mixed Reality Portal", &["Microsoft.MixedReality.Portal"]),
    ("Xbox speech-to-text overlay", &["Microsoft.XboxSpeechToTextOverlay"]),
];

pub fn free_space() -> Option<u64> {
    let root: String = native::windows_dir().to_string_lossy().chars().take(3).collect();
    native::drive_space(if root.ends_with(":\\") { &root } else { "C:\\" }).map(|s| s.0)
}


pub fn parse_setups(text: &str) -> Vec<(String, Vec<String>)> {
    text.lines().filter_map(|l| { let (n, s) = l.trim().trim_start_matches('\u{feff}').split_once('|')?; let n = n.trim(); if n.is_empty() { return None; } Some((n.to_owned(), s.split(',').map(|x| x.trim().to_owned()).filter(|x| !x.is_empty()).collect())) }).collect()
}
pub fn read_setups() -> Vec<(String, Vec<String>)> { std::fs::read(file("setups.txt")).map(|b| parse_setups(&String::from_utf8_lossy(&b))).unwrap_or_default() }
pub fn setups_text(list: &[(String, Vec<String>)]) -> String { list.iter().map(|(n, s)| format!("{n}|{}\r\n", s.join(","))).collect() }
/// What a name may hold: nothing that would break the line it is kept on.
pub fn setup_name(name: &str) -> String { name.chars().filter(|c| !c.is_control() && *c != '|').take(40).collect::<String>().trim().to_owned() }

pub const WHATS_NEW: &[(&str, &str)] = &[
    ("OpenMouse opens again", "Fixed in 2.3.1. In 2.2 and 2.3 the OpenMouse panel could not start, and its empty window stayed on top of every page until the app was closed. If the panel ever fails now, the page says why and offers it in your browser."),
    ("Strip Windows", "New in 2.3. A tab under Debloat that takes parts out of Windows itself, one by one: Xbox, Edge, Photos, Paint, the new Notepad, the Store, Windows Hello face, speech, handwriting, old components, drivers for hardware you don't have, WSL, Hyper-V and more, 42 in all. Nothing on it is ticked for you, and each card says what you lose."),
    ("What you use stays", "New in 2.3. A part this PC needs is held back and the card says why: Xbox parts with a Game Pass game or Minecraft installed, WSL with a Linux system in it, Hyper-V with a virtual machine, the network drivers for your own adapter, your own languages."),
    ("Put it back", "New in 2.3. Every removed part has a Put back link, and undoing the run that removed it works too. Windows downloads it again, so that needs a connection. Edge is the exception: undo, then install it from Microsoft."),
    ("Lightest Windows", "New in 2.3. A profile that ticks everything that lowers the process count, Edge, and every part on Strip Windows that is not held back, Photos and Snipping Tool included, so read the list before you apply. It leaves the Store and anything else with a warning for you to decide."),
    ("Choose which apps go", "New in 2.3. Remove bloat apps has a Choose apps link: untick the ones you use, the Camera, Clock or Sticky Notes for example, and they stay. Up to 2.2 the card said the Camera app was kept while it was in fact removed; it is on the list now, and yours to keep. If you lost it, it is in the Microsoft Store as Windows Camera."),
    ("My setups", "New in 2.3. Profile > My setups keeps what you ticked under a name, as many as you like, and loads it back with one click."),
    ("Seven new tweaks", "New in 2.3, all on Desktop: no app adverts and no sharing entries in the right-click menu, taskbar buttons with names, Settings without its Home page, wallpaper at full quality, Num Lock on at sign-in, and start-up and shutdown messages that say what Windows is waiting for."),
    ("Groups", "New in 2.3. Desktop, Strip Windows and Services & memory are sorted under headings, and each heading ticks its whole group."),
    ("After a run", "New in 2.3. The summary shows how much disk space came free, and Copy result puts the before and after on the clipboard, ready to paste."),
    ("Old drivers", "New in 2.3. Cleanup finds copies of older audio, network, chipset and other drivers when a newer version of the same one is in use."),
    ("F1", "New in 2.3. Lists the keyboard shortcuts."),
    ("Undo any run", "New in 2.2. Home > Restore lists every run that can still be taken back, with what it changed in plain words and an Undo of its own. Undoing twice now goes back two runs; before, it repeated the last one."),
    ("Search finds everything", "New in 2.2. The search box shows every matching tweak from every tab on one page, and the tools as well: try \u{201c}bsod\u{201d}, \u{201c}shader\u{201d} or \u{201c}polling\u{201d}."),
    ("Since you were last here", "New in 2.2. Overview says when Windows or the graphics driver was updated, when a program added itself to start-up, and which of your tweaks were put back. You can stop tracking the ones you changed yourself."),
    ("Untick before you apply", "New in 2.2. The Recommend window has a tick box on every item, Apply names everything that is selected, and the summary afterwards can show what was changed."),
    ("Your power plan is safe", "New in 2.2. If you run a power plan of your own, Recommend and the profiles leave it alone and the card says so."),
    ("Services in use", "New in 2.2. The Services tab sees what an optional service is used for on this PC (virtual machines, Bluetooth, printers, network drives, shared folders, VPN) and leaves it out of Turn off all. One that is switched off but still running until the restart now says so."),
    ("Locked folder", "New in 2.2, a security fix. The app's data folder can now only be written to by administrators, and the engine, the undo records and updates are only used from there. Up to 2.1 another program on the PC could have planted files there for this app to use."),
    ("Four new tweaks", "New in 2.2. No press-and-hold on a drawing tablet, Print Screen without Snipping Tool, no snap layout pop-ups, and no share tray while dragging files."),
    ("Smaller things", "New in 2.2. The last PC check is kept, Cleanup shows how full each drive is, the uninstaller sorts by size and date, web links open in the browser again instead of a folder window, the graphics card is recognised after a swap between makers, and 16 GB PCs are no longer treated as having less."),
    ("Handhelds and integrated graphics", "New in 2.1. Event Horizon now recognises gaming handhelds (ROG Ally and Xbox Ally, Legion Go, MSI Claw, Steam Deck on Windows, GPD, AYANEO and others) and PCs that run on integrated graphics. On a handheld the recommended setup keeps Game Bar (the Xbox button and Xbox mode open through it), hibernate, background apps, the maker's control app and the sensor services, and each of those options says why. PC check adds a handheld section and, for integrated graphics, how much memory is set aside for them. On laptops, hibernate is no longer part of the recommended setup."),
    ("Check this install", "New in 2.1. Home > Restore has a self-check: it tests the engine, the graphics driver interface, the mouse link, the update server and the program's own files, and shows what passed. Read-only. The result is kept as self-check.txt and goes into the support report."),
    ("Rests when you do", "New in 2.1. After half a minute without a key or the pointer, with nothing running, the window stops animating and stops redrawing, so an open Event Horizon costs the processor and graphics card nothing. Any input wakes it, and the disc carries on from where it stopped."),
    ("Taskbar flash", "New in 2.1. A run that finishes while you are in another window flashes the taskbar button."),
    ("Links open the normal way", "New in 2.1. Web links, and the browser view of the Mouse panel, are handed to Explorer, so your browser is no longer started with this app's administrator rights."),
    ("Rebuilt", "Event Horizon is now a native program written in Rust, with the same tweak engine underneath. Settings, logs and undo journals carry over from 1.6."),
    ("Six sections", "Home, Tweaks, Debloat, Mouse, Tools and Diagnose, each with its tabs across the top, instead of one long list of pages."),
    ("OpenMouse", "The Mouse section carries OpenMouse's control panel for DPI, polling rate, buttons and lift-off distance on supported mice. The link to the mouse runs only while that tab is open: nothing sits in the tray."),
    ("Leftover tweaks, one by one", "The Lab lists what other tweak tools left behind item by item, with a Put back switch and Keep mine, so a value you set on purpose stays where it is."),
    ("Start-up list", "Programs that start from a scheduled task at sign-in are listed with the rest and switch off the same way."),
    ("Memory slots", "Boards that give every slot the same name now show the channel too, so two modules no longer appear under one label."),
    ("Licence", "Event Horizon is now licensed under the AGPL-3.0, the licence OpenMouse's panel comes under. Credits are under Home > Restore."),
];

pub const SHORTCUTS: &[(&str, &str)] = &[
    ("Ctrl+F", "Search every tweak and tool. Esc clears the search."),
    ("Ctrl+1 to Ctrl+6", "The six sections. Ctrl+Tab and Ctrl+Shift+Tab step through the tabs."),
    ("F5", "Scan this PC again."),
    ("Ctrl+Enter", "Apply what is ticked. It asks first."),
    ("F1", "This list."),
];

pub const CREDITS: &[(&str, &str)] = &[
    ("OpenMouse", "The control panel on Mouse > OpenMouse is OpenMouse 2.0.0, copyright the OpenMouse Project, AGPL-3.0-or-later. github.com/OpenMouse-Project/openmouse"),
    ("OpenMouse Bridge", "The link between the panel and the mouse uses the HID code of OpenMouse Bridge 1.0.5, MIT. github.com/OpenMouse-Project/OpenMouse-Bridge"),
    ("egui and eframe", "The window is drawn with egui, by Emil Ernerfeldt and contributors, MIT or Apache-2.0."),
    ("wry and WebView2", "The panel is shown with wry (the Tauri project, MIT or Apache-2.0) in Microsoft's WebView2, which ships with Windows 11."),
    ("axum, tokio, hidapi and others", "The full list of the open-source code compiled into this program, with licences, is in THIRD-PARTY-NOTICES.txt next to the program."),
    ("Event Horizon", "Copyright EtherealAim. AGPL-3.0-or-later: you may use, study, change and share it, and anything built from it has to stay open in the same way. The licence text is in LICENSE.txt next to the program."),
];

pub fn stamp() -> String { let (y, m, d, h, mi, _) = native::local_now(); format!("{d} {} {y}, {h:02}:{mi:02}", sys::MONTHS[(m as usize).clamp(1, 12) - 1]) }

fn share_text(cpu: &str, gpu: &str, before: Option<[u32; 3]>, after: Option<[u32; 3]>, then: Option<[u32; 2]>, delta: &[(String, String)]) -> String {
    let pc: Vec<&str> = [cpu, gpu].into_iter().filter(|s| !s.is_empty()).collect();
    let mut out = format!("{APP_NAME} {VERSION}{}\r\n", if pc.is_empty() { String::new() } else { format!(" on {}", pc.join(" + ")) });
    if let (Some(b), Some(a)) = (before, after) {
        let to = |k: usize| match then { Some(f) if f[k] < a[k] => format!("about {} after a restart", f[k]), _ => a[k].to_string() };
        out.push_str(&format!("Processes: {} \u{2192} {}\r\nRunning services: {} \u{2192} {}\r\n", b[0], to(0), b[1], to(1)));
        if b[2] > 0 && a[2] > 0 { out.push_str(&format!("Memory in use: {:.1} GB \u{2192} {:.1} GB\r\n", b[2] as f32 / 1024.0, a[2] as f32 / 1024.0)); }
    }
    if let Some(d) = delta.iter().find(|d| d.0 == "Free disk space") { out.push_str(&format!("Disk space: {}\r\n", d.1)); }
    out.trim_end().to_owned()
}

fn since_text(before: Option<&str>, windows: &str, driver: &str) -> (Vec<String>, bool) {
    let Some(before) = before else { return (Vec::new(), false) };
    let old = |k: &str| before.lines().find_map(|l| l.trim().strip_prefix(k)).unwrap_or("").to_owned();
    let (w, d) = (old("windows="), old("driver="));
    let mut out = Vec::new();
    if !w.is_empty() && !windows.is_empty() && w != windows { out.push(format!("Windows was updated ({w} \u{2192} {windows}).")); }
    let changed = !d.is_empty() && !driver.is_empty() && d != driver;
    if changed { out.push(format!("The graphics driver changed ({d} \u{2192} {driver}).")); }
    (out, changed)
}

impl App {
    pub fn check_since(&mut self) {
        let now = (sys::windows_build(), sys::gpu_driver());
        let before = std::fs::read_to_string(file("last-seen.txt")).ok();
        let (list, driver) = since_text(before.as_deref(), &now.0, &now.1);
        self.since = list; self.since_driver = driver;
        let old = |k: &str| before.as_deref().and_then(|t| t.lines().find_map(|l| l.trim().strip_prefix(k).map(String::from))).unwrap_or_default();
        // one that could not be read this time keeps its earlier value, so the next comparison still works
        let keep = |v: &str, k: &str| if v.is_empty() { old(k) } else { v.to_owned() };
        let _ = std::fs::create_dir_all(sys::data_dir());
        let _ = sys::write_whole(&file("last-seen.txt"), &format!("windows={}\r\ndriver={}\r\n", keep(&now.0, "windows="), keep(&now.1, "driver=")));
    }

    pub fn save_checks(&mut self) {
        self.checks_when = stamp();
        self.check_short = Some((self.checks.iter().filter(|c| c.0 == "WARN" || c.0 == "FAIL").count(), self.checks_when.clone()));
        let body: String = self.checks.iter().map(|(s, n, d)| format!("{s}|{}|{}\r\n", n.replace('|', "/"), d.replace(['\r', '\n'], " "))).collect();
        let _ = sys::write_whole(&file("last-check.txt"), &format!("{}\r\n{body}", self.checks_when));
    }
    pub fn load_checks(&mut self) {
        let Ok(t) = std::fs::read_to_string(file("last-check.txt")) else { return };
        let mut lines = t.lines();
        self.checks_when = lines.next().unwrap_or("").trim().to_owned();
        self.checks = lines.filter_map(|l| { let mut f = l.splitn(3, '|'); Some((f.next()?.to_owned(), f.next()?.to_owned(), f.next()?.to_owned())) }).filter(|c| ["PASS", "WARN", "INFO", "FAIL"].contains(&c.0.as_str())).collect();
        if !self.checks.is_empty() { self.check_short = Some((self.checks.iter().filter(|c| c.0 == "WARN" || c.0 == "FAIL").count(), self.checks_when.clone())); }
    }


    /// What was applied in earlier sessions, so a later scan can tell when Windows has put something back.
    pub fn record_run(&mut self, mode: &str) {
        let mut history = read_set("applied-history.txt");
        match mode {
            "Apply" => { for s in &self.run_switches { history.insert(s.clone()); } write_set("last-run.txt", self.run_switches.iter()); }
            "Revert" => { for s in &self.run_switches { history.remove(s); } }
            "Undo" => {
                let Some(journal) = self.rows("UNDONE").last().and_then(|r| r.first()).map(|s| s.trim().to_owned()) else { return };
                match crate::runs::origin(&journal) {
                    Some((m, sw)) if m == "Revert" => { for s in sw { history.insert(s); } }
                    Some((_, sw)) => { for s in &sw { history.remove(s); } }
                    None if self.undo_pick.is_empty() => { for s in read_set("last-run.txt") { history.remove(&s); } write_set("last-run.txt", std::iter::empty()); }
                    None => {}
                }
            }
            _ => return,
        }
        write_set("applied-history.txt", history.iter());
    }

    pub fn check_drift(&mut self) {
        self.drift_checked = true;
        let history = read_set("applied-history.txt");
        self.tracked = history.len();
        self.drift = FEATURES.iter().filter(|f| history.contains(f.sw) && !self.hidden(f) && self.detected.get(f.sw).map(|d| d == "0").unwrap_or(false) && !(self.restart_pending && catalog::RESTART.contains(&f.sw))).map(|f| f.sw).collect();
    }

    fn retick_drift(&mut self) {
        let mut n = 0;
        for sw in self.drift.clone() {
            let Some(f) = catalog::feature(sw) else { continue };
            if self.hidden(f) || f.danger || !f.confirm.is_empty() { continue; }
            self.sel.insert(f.sw, true); n += 1;
            if !f.parent.is_empty() { if let Some(p) = catalog::feature(f.parent) { self.sel.insert(p.sw, true); } }
        }
        self.save_settings();
        self.status = format!("{n} re-ticked{}. Press Apply to put them back.", if n < self.drift.len() { format!(" ({} with a warning left for you to tick by hand)", self.drift.len() - n) } else { String::new() });
        self.drift.clear();
    }


    pub fn read_restart_pending(&mut self) {
        let Ok(text) = std::fs::read_to_string(file("pending-restart.txt")) else { return };
        let parts: Vec<&str> = text.trim().split('|').collect();
        let Some(stamp) = parts.first().and_then(|p| p.parse::<u64>().ok()) else { return };
        let boot = sys::dotnet_ticks_now().saturating_sub(native::uptime_ms() * 10_000);
        if boot > stamp {
            // restarted since: keep the counts from that run so the forecast can be checked against what happened
            let n: Vec<u32> = parts.iter().skip(1).take(6).filter_map(|p| p.parse().ok()).collect();
            if n.len() == 6 { self.restart_result = Some([n[0], n[1], n[2], n[3], n[4], n[5]]); }
            let _ = std::fs::remove_file(file("pending-restart.txt"));
        } else { self.restart_pending = true; }
    }


    pub fn record_counts(&mut self) {
        if self.counts_recorded { return; }
        self.counts_recorded = true;
        let (p, s) = (native::process_count(), native::services_running());
        add_counts(p, s);
        self.counts = read_counts();
    }

    pub fn refresh_records(&mut self) {
        self.runs = crate::runs::read(40);
        self.baseline = std::fs::read_to_string(file("baseline.txt")).ok().and_then(|t| { let n: Vec<u32> = t.trim().split('|').skip(1).filter_map(|x| x.parse().ok()).collect(); if n.len() >= 3 { Some([n[0], n[1], n[2]]) } else { None } });
    }

    pub fn live(&mut self) -> (u32, u32) {
        if self.live_read.map(|t| t.elapsed().as_secs() >= 3).unwrap_or(true) { self.live_counts = (native::process_count(), native::services_running()); self.live_read = Some(std::time::Instant::now()); }
        self.live_counts
    }

    pub fn baseline_text(&self) -> String {
        match self.baseline { Some(b) => format!("{} processes, {} services, {:.1} GB in use", b[0], b[1], b[2] as f64 / 1024.0), None => "recorded on your first Apply".into() }
    }

    pub fn trend_panel(&mut self, ui: &mut Ui) {
        let (procs, svcs) = self.live();
        if procs == 0 { return; }
        let pts = &self.counts;
        let head = format!("{procs} processes{}", if svcs > 0 { format!("  \u{b7}  {svcs} services") } else { String::new() });
        let mut parts: Vec<String> = Vec::new();
        if pts.len() >= 2 { if let Some(low) = pts.iter().min_by_key(|p| p.1) { parts.push(format!("Lowest seen: {}{} on {}", low.1, if low.2 > 0 { format!(" and {}", low.2) } else { String::new() }, sys::ticks_day(low.0))); } }
        if let Some(b) = self.baseline { parts.push(format!("before the first run: {} and {}", b[0], b[1])); }
        if self.hw_text("session").parse::<u32>().unwrap_or(0) > 0 { parts.push("match mode is on".into()); }
        let detail = if parts.is_empty() { "The Processes tab shows where these come from.".to_owned() } else { parts.join("  \u{b7}  ") };
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 106.0), Sense::hover());
        let p = ui.painter().clone();
        p.rect_filled(rect, 10.0, fade(CARD, 0.92));
        p.rect_stroke(rect, 10.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
        p.text(Pos2::new(rect.left() + 18.0, rect.top() + 19.0), Align2::LEFT_CENTER, "RUNNING NOW", semi(10.0), FAINT);
        p.text(Pos2::new(rect.left() + 18.0, rect.top() + 44.0), Align2::LEFT_CENTER, head, semi(18.0), TEXT);
        p.with_clip_rect(rect.shrink(8.0)).text(Pos2::new(rect.left() + 18.0, rect.top() + 82.0), Align2::LEFT_CENTER, detail, ui_font(12.0), MUTED);
        let recent: Vec<&(u64, u32, u32)> = pts.iter().skip(pts.len().saturating_sub(40)).collect();
        if recent.len() < 2 { return; }
        let area = egui::Rect::from_min_max(Pos2::new(rect.right() - 180.0, rect.top() + 18.0), Pos2::new(rect.right() - 20.0, rect.top() + 62.0));
        for k in [1usize, 0] {
            let vals: Vec<u32> = recent.iter().map(|r| if k == 0 { r.1 } else { r.2 }).filter(|v| *v > 0).collect();
            if vals.len() < 2 { continue; }
            let (min, max) = (*vals.iter().min().unwrap() as f32, (*vals.iter().max().unwrap() as f32).max(*vals.iter().min().unwrap() as f32 + 1.0));
            let line: Vec<Pos2> = vals.iter().enumerate().map(|(i, v)| Pos2::new(area.left() + area.width() * i as f32 / (vals.len() - 1) as f32, area.bottom() - area.height() * (*v as f32 - min) / (max - min))).collect();
            let col = if k == 0 { ACCENT_TEXT } else { FAINT };
            p.add(egui::Shape::line(line.clone(), Stroke::new(if k == 0 { 2.0_f32 } else { 1.4_f32 }, col)));
            p.circle_filled(*line.last().unwrap(), 3.0, col);
        }
    }

    pub fn overview_cards(&mut self, ui: &mut Ui) {
        if self.restart_pending && action_card(ui, "pending", "Restart pending", "Some of what you applied last time only takes effect after a restart, and Windows hasn't been restarted since. Until then those options can read as not applied.", "Restart now", true) {
            self.dialog = Some(Dialog::Confirm { title: "Restart pending".into(), text: "Restart Windows now?\n\nSave your work first: Windows restarts five seconds after you press Restart.".into(), yes: "Restart".into(), no: "Cancel".into(), danger: false, then: crate::app::Pending::RestartWindows });
        }
        if let Some(r) = self.restart_result {
            let (procs, svcs) = self.live();
            if procs > 0 && action_card(ui, "since", &format!("Since the restart: {procs} processes{}", if svcs > 0 { format!(", {svcs} running services") } else { String::new() }),
                &format!("The last run forecast about {} processes and {} services for after the restart. Before that run it was {} and {}. The number moves by a few as programs start and stop; the Processes tab shows where it comes from.", r[2], r[3], r[4], r[5]), "OK", true) { self.restart_result = None; }
        }
        if !self.since.is_empty() {
            let nv = self.since_driver && self.gpu_vendor == "nvidia";
            let mut text = self.since.join(" ");
            if self.since_driver { text.push_str(if nv { " A driver install can put NVIDIA's own settings (power mode, low latency, shader cache) and MSI mode back to their defaults." } else { " A driver install can put MSI mode and other driver settings back to their defaults." }); }
            text.push_str(if self.drift.is_empty() && self.drift_checked && self.tracked > 0 { " Every tweak you applied is still in place." } else { "" });
            let pressed = crate::pages::action_card2(ui, "since-last", "Since you were last here", &text, if nv { "NVIDIA settings" } else { "OK" }, !nv || (!self.busy() && self.nv_rx.is_none()), if nv { "Dismiss" } else { "" });
            if pressed > 0 { self.since.clear(); }
            if pressed == 1 && nv { self.open_nvidia(); }
        }
        if !self.drift.is_empty() {
            let names: Vec<&str> = self.drift.iter().filter_map(|s| catalog::feature(s).map(|f| f.title)).collect();
            let list = format!("{}{}", names.iter().take(8).cloned().collect::<Vec<_>>().join(", "), if names.len() > 8 { format!(" and {} more", names.len() - 8) } else { String::new() });
            let n = self.drift.len();
            let pressed = crate::pages::action_card2(ui, "drift", &format!("{n} tweak{} you applied {} been put back", if n == 1 { "" } else { "s" }, if n == 1 { "has" } else { "have" }),
                &format!("{list}.  Windows updates and driver installs can reset things; so can a restart you haven't done yet after the last Apply. Re-tick them, then press Apply. If you changed them back yourself, stop tracking them."), "Re-tick them", !self.busy(), "Stop tracking");
            if pressed == 1 { self.retick_drift(); }
            if pressed == 2 {
                let mut history = read_set("applied-history.txt");
                for s in &self.drift { history.remove(*s); }
                write_set("applied-history.txt", history.iter());
                self.status = format!("{n} no longer tracked. Applying one again brings it back.");
                self.drift.clear();
            }
        }
        if !self.startup_new.is_empty() && !self.startup_read {
            let n = self.startup_new.len();
            let list = format!("{}{}", self.startup_new.iter().take(6).cloned().collect::<Vec<_>>().join(", "), if n > 6 { format!(" and {} more", n - 6) } else { String::new() });
            let pressed = crate::pages::action_card2(ui, "sunew", &format!("{n} new program{} with Windows", if n == 1 { " starts" } else { "s start" }), &format!("{list}.  Added since you last looked at the list, usually by an installer. Each one keeps running in the background unless it is switched off."), "Open Startup", true, "Dismiss");
            if pressed > 0 { crate::startup::mark_known(&crate::startup::read()); }
            if pressed == 1 { if let Some((s, t)) = catalog::locate("Startup") { self.go(s, t); } }
            if pressed == 2 { self.startup_new.clear(); }
        }
    }


    pub fn after_change_run(&mut self, mode: &str) {
        self.record_run(mode);
        self.drift.clear();
        let restart = self.needs_restart;
        let mut delta: Vec<(String, String)> = Vec::new();
        let mut note = String::new();
        if mode == "Apply" {
            if let Some(b) = self.snap_before { if !file("baseline.txt").exists() { let (y, m, d, ..) = native::local_now(); let _ = std::fs::write(file("baseline.txt"), format!("{y:04}-{m:02}-{d:02}|{}|{}|{}", b[0], b[1], b[2])); } }
            if let (Some(b), Some(a)) = (self.snap_before, self.snap_after) {
                if let Some(f) = self.snap_forecast {
                    let (p_now, s_now) = (a[0], a[1]);
                    let (p_then, s_then) = (p_now.min(f[0]), s_now.min(f[1]));
                    let pending = p_then < p_now || s_then < s_now;
                    delta.push(("Processes".into(), if p_then < p_now { format!("{p_now} now  \u{2192}  about {p_then} after a restart") } else { format!("{p_now}, no change expected after a restart") }));
                    delta.push(("Running services".into(), if s_then < s_now { format!("{s_now} now  \u{2192}  about {s_then} after a restart") } else { format!("{s_now}, no change expected after a restart") }));
                    note = if pending { "Predicted from services that are switched off but keep running until Windows restarts.".into() } else { "Nothing that is switched off is still running, so a restart will not lower these further.".into() };
                    self.status = if pending { format!("After a restart: about {p_then} processes ({p_now} now) and {s_then} running services ({s_now} now).") } else { format!("{p_now} processes and {s_now} running services. A restart will not lower these further.") };
                    if restart { let _ = std::fs::write(file("pending-restart.txt"), format!("{}|{p_now}|{s_now}|{p_then}|{s_then}|{}|{}", sys::dotnet_ticks_now(), b[0], b[1])); }
                } else {
                    delta.push(("Processes".into(), format!("{}  \u{2192}  {}", b[0], a[0])));
                    delta.push(("Running services".into(), format!("{}  \u{2192}  {}", b[1], a[1])));
                    note = "Measured straight after the run. Whatever was only switched off for next time drops out after a restart.".into();
                    self.status = format!("Processes {} \u{2192} {}     Running services {} \u{2192} {}     Restart for the settled figure.", b[0], a[0], b[1], a[1]);
                }
            }
        }
        if let (Some(before), Some(now)) = (self.free_before.take(), free_space()) {
            if now >= before + (100 << 20) { delta.push(("Free disk space".into(), format!("{} more  \u{2192}  {} free", crate::tools::pretty((now - before) as f64), crate::tools::pretty(now as f64)))); }
        }
        if mode == "Apply" && !delta.is_empty() { self.share_text = share_text(&sys::short_cpu(&self.cpu), &self.gpu_short(), self.snap_before, self.snap_after, self.snap_forecast, &delta); }
        if restart && !file("pending-restart.txt").exists() { let _ = std::fs::write(file("pending-restart.txt"), sys::dotnet_ticks_now().to_string()); }
        if restart { self.restart_pending = true; }
        self.refresh_records();
        if self.auto_close { return; }
        self.dialog = Some(Dialog::Finish { mode: mode.to_owned(), errors: self.errors, notes: self.warnings, delta, note, restart });
    }


    pub fn native_report() -> String {
        let d = native::display();
        let (y, mo, da, h, mi, _) = native::local_now();
        let mut s = format!("{APP_NAME} {VERSION} native read-out, {y:04}-{mo:02}-{da:02} {h:02}:{mi:02}\r\n");
        s.push_str(&format!("windows: {}\r\ncpu: {}\r\nram: {:?}\r\ngpu vendor: {}\r\n", sys::windows_name(), sys::cpu_name(), sys::ram(), sys::gpu_vendor()));
        s.push_str(&format!("display: ok={} {}x{} at {} Hz, highest {} Hz\r\n", d.ok, d.width, d.height, d.hz, d.max_hz));
        s.push_str(&format!("fixed drives: {}\r\n", native::fixed_drives().join(" ")));
        s.push_str(&format!("processes: {}   running services: {}\r\n", native::process_count(), native::services_running()));
        s.push_str(&format!("threads per core: {}   logical CPUs: {}\r\n", native::threads_per_core(), std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0)));
        s.push_str(&format!("uptime: {} min\r\ndesktop: {}\r\ndata: {}\r\n", native::uptime_ms() / 60000, native::desktop_dir().display(), sys::data_dir().display()));
        let su = crate::startup::read();
        s.push_str(&format!("start-up entries (registry and folders): {}, {} switched off\r\n", su.len(), su.iter().filter(|e| !e.enabled).count()));
        for e in su.iter().take(40) { s.push_str(&format!("  [{}] {}  ({})\r\n", if e.enabled { "on " } else { "off" }, e.display(), e.source)); }
        let g = crate::games::read();
        s.push_str(&format!("games found: {}\r\n", g.len()));
        for x in &g { s.push_str(&format!("  {}  [{}]  gpu={} fso={}  {}\r\n", x.name, x.source, x.high_gpu, x.no_fso, x.exe)); }
        s.push_str("\r\nself-test\r\n");
        s.push_str(&crate::selftest().replace('\n', "\r\n"));
        s.push_str("\r\n");
        s
    }

    pub fn save_support_report(&mut self) {
        let (y, mo, da, h, mi, se) = native::local_now();
        let mut about = format!("{APP_NAME} {VERSION}\r\nSaved {y:04}-{mo:02}-{da:02} {h:02}:{mi:02}\r\n{}\r\nProcessor: {}\r\nGraphics: {}\r\n", sys::windows_name(), self.cpu, self.gpu_vendor);
        let mut keys: Vec<(&String, &String)> = self.hw.iter().collect();
        keys.sort();
        for (k, v) in keys { about.push_str(&format!("  {k} = {v}\r\n")); }
        let mut files: Vec<(String, Vec<u8>)> = vec![("about.txt".into(), about.into_bytes())];
        if !self.rows("SPEC").is_empty() {
            let mut out = String::new(); let mut last = String::new();
            for r in self.rows("SPEC") { if r.len() < 3 { continue; } if r[0] != last { if !out.is_empty() { out.push_str("\r\n"); } out.push_str(&format!("{}\r\n", r[0])); last = r[0].clone(); } out.push_str(&format!("  {}: {}\r\n", r[1], r[2..].join("|"))); }
            files.push(("my-pc.txt".into(), out.into_bytes()));
        }
        let mut scan: Vec<&catalog::Feature> = FEATURES.iter().collect();
        scan.sort_by_key(|f| (f.page, f.sw));
        files.push(("scan.txt".into(), scan.iter().map(|f| format!("{:<24}{}{}\r\n", f.sw, match self.detected.get(f.sw).map(|s| s.as_str()) { Some("1") => "applied", Some("0") => "not applied", _ => "unknown" }, if self.on(f.sw) { "   ticked" } else { "" })).collect::<String>().into_bytes()));
        files.push(("native.txt".into(), Self::native_report().into_bytes()));
        for f in ["app-settings.txt", "applied-history.txt", "last-run.txt", "baseline.txt", "counts.txt", "nvidia.log", "nvidia-before.txt", "rust-crash.txt", "games.txt", "self-check.txt", "tour.txt", "last-check.txt", "last-seen.txt", "undo-switches.txt", "folder-note.txt"] { if let Ok(b) = std::fs::read(file(f)) { files.push((f.into(), b)); } }
        let mut logs: Vec<(String, u64)> = std::fs::read_dir(sys::data_dir()).map(|d| d.flatten().filter_map(|e| { let n = e.file_name().to_string_lossy().into_owned(); if n.starts_with("run-") && n.ends_with(".log") { Some((n, e.metadata().map(|m| m.len()).unwrap_or(0))) } else { None } }).collect()).unwrap_or_default();
        logs.sort_by(|a, b| b.0.cmp(&a.0));
        let picked: Vec<&(String, u64)> = logs.iter().take(12).chain(logs.iter().skip(12).filter(|l| l.1 > 3000).take(6)).collect();
        for (name, _) in picked { if let Ok(b) = std::fs::read(file(name)) { files.push((format!("logs/{name}"), b)); } }
        let zip = native::desktop_dir().join(format!("Event Horizon report {y:04}-{mo:02}-{da:02} {h:02}{mi:02}.zip"));
        match std::fs::write(&zip, zip_stored(&files, (y, mo, da, h, mi, se))) {
            Ok(()) => { self.status = format!("Saved to the desktop: {} ({} files: logs, settings and the hardware read-out).", zip.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), files.len()); sys::show_in_folder(&zip.to_string_lossy()); }
            Err(e) => self.status = format!("The report could not be saved ({e})."),
        }
    }


    pub fn auto_apply(&mut self, ctx: &egui::Context, path: &str) {
        let name = path.rsplit(['\\', '/']).next().unwrap_or(path).to_owned();
        let want: Vec<String> = match std::fs::read_to_string(path) {
            Ok(t) => t.lines().map(|l| l.trim().trim_start_matches('\u{feff}').to_owned()).filter(|l| !l.is_empty() && !l.starts_with('#')).collect(),
            Err(e) => { self.status = format!("Could not read the file: {e}"); self.console_open = true; return; }
        };
        if self.import_list(&want) == 0 { self.status = format!("Nothing in {name} applies to this PC. Nothing was changed."); self.console_open = true; return; }
        let applied = |app: &App, sw: &str| app.detected.get(sw).map(|d| d == "1").unwrap_or(false);
        for f in FEATURES.iter() {
            if self.on(f.sw) && applied(self, f.sw) && f.parent.is_empty() && !FEATURES.iter().any(|k| k.parent == f.sw && self.on(k.sw) && !applied(self, k.sw)) { self.sel.insert(f.sw, false); }
        }
        if self.ticked().is_empty() { self.status = format!("Everything in {name} is already applied. Nothing to do."); ctx.send_viewport_cmd(egui::ViewportCommand::Close); return; }
        self.auto_close = true;
        self.confirmed(ctx, crate::app::Pending::Apply);
    }


    fn shareable(&self) -> Vec<&'static str> { FEATURES.iter().filter(|f| self.on(f.sw) && !self.hidden(f)).map(|f| f.sw).collect() }

    pub fn save_setup(&mut self, name: &str) {
        let (name, on) = (setup_name(name), self.shareable());
        if name.is_empty() || on.is_empty() { return; }
        let mut list = read_setups();
        let item = (name.clone(), on.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        match list.iter().position(|s| s.0.eq_ignore_ascii_case(&name)) { Some(i) => list[i] = item, None => list.push(item) }
        self.status = match sys::write_whole(&file("setups.txt"), &setups_text(&list)) { Ok(()) => format!("\u{201c}{name}\u{201d} saved: {} options.", on.len()), Err(e) => format!("The setup could not be saved: {e}") };
    }
    pub fn delete_setup(&mut self, name: &str) {
        let list: Vec<_> = read_setups().into_iter().filter(|s| s.0 != name).collect();
        self.status = match sys::write_whole(&file("setups.txt"), &setups_text(&list)) { Ok(()) => format!("\u{201c}{name}\u{201d} deleted."), Err(e) => format!("The setup could not be deleted: {e}") };
    }
    /// Your own setup comes back as it was saved, warnings included; those are named, because it may be a while since
    /// you read them.
    pub fn load_setup(&mut self, name: &str) {
        let Some((_, want)) = read_setups().into_iter().find(|s| s.0 == name) else { return };
        let (mut n, mut warned) = (0, Vec::new());
        for f in FEATURES.iter() {
            let mut v = want.iter().any(|w| w == f.sw) && !self.hidden(f);
            if f.sw == "NoWifi" && self.network() == "wifi" { v = false; }
            if v { n += 1; if f.danger || !f.confirm.is_empty() { warned.push(f.title); } }
            self.sel.insert(f.sw, v);
        }
        self.save_settings();
        self.status = format!("\u{201c}{name}\u{201d}: {n} ticked{}. Nothing has changed yet: Preview or Apply.", if warned.is_empty() { String::new() } else { format!(", with a warning on {}", warned.join(", ")) });
    }

    /// Ticks what the list names and nothing else. A shared list never arms an option that carries a warning.
    pub fn import_list(&mut self, want: &[String]) -> usize {
        let (mut ticked, mut unknown, mut not_here, mut risky) = (0, 0, 0, 0);
        for s in want { match catalog::feature(s) { None => unknown += 1, Some(f) if self.hidden(f) => not_here += 1, _ => {} } }
        for f in FEATURES.iter() {
            let mut v = want.iter().any(|w| w == f.sw) && !self.hidden(f);
            if v && (f.danger || !f.confirm.is_empty()) { v = false; risky += 1; }
            if f.sw == "NoWifi" && self.network() == "wifi" { v = false; }
            if v { ticked += 1; }
            self.sel.insert(f.sw, v);
        }
        self.save_settings();
        self.status = format!("Imported: {ticked} ticked{}{}{}. Nothing has changed yet: Preview or Apply.",
            if risky > 0 { format!(", {risky} with a warning left off (tick those yourself)") } else { String::new() },
            if not_here > 0 { format!(", {not_here} not for this PC's hardware") } else { String::new() },
            if unknown > 0 { format!(", {unknown} not recognised") } else { String::new() });
        ticked
    }

    pub fn copy_share_code(&mut self, ctx: &egui::Context) {
        let on = self.shareable();
        if on.is_empty() { self.status = "Nothing is ticked, so there is nothing to share. Tick a setup first (Profile, or Recommend for my PC).".into(); return; }
        ctx.copy_text(crate::share::encode(&on));
        self.status = format!("Share code for {} options copied. Anyone can use Profile > Paste share code; risky options never arrive ticked.", on.len());
    }

    pub fn paste_share_code(&mut self) {
        match native::clipboard_text().and_then(|t| crate::share::decode(&t)) {
            Some(list) => { self.import_list(&list); }
            None => self.status = "No share code on the clipboard. Copy the whole code (it starts with EH1-) and try again.".into(),
        }
    }

    pub fn export_selection(&mut self) {
        let on = self.shareable();
        if on.is_empty() { self.status = "Nothing is ticked, so there is nothing to export.".into(); return; }
        let Some(path) = native::save_file(self.hwnd, "Export selection", "Event Horizon profile (*.ehp)", "*.ehp", "my-profile.ehp") else { return };
        let (y, m, d, ..) = native::local_now();
        let text = format!("# Event Horizon profile\r\n# {} options, exported {d} {} {y}\r\n# One option per line. Risky options are never switched on by an import.\r\n{}\r\n", on.len(), sys::MONTHS[(m as usize).clamp(1, 12) - 1], on.join("\r\n"));
        self.status = match std::fs::write(&path, text) { Ok(()) => format!("{} options exported to {path}", on.len()), Err(e) => format!("Could not write the file: {e}") };
    }

    pub fn import_selection(&mut self) {
        let Some(path) = native::pick_file(self.hwnd, "Import selection", "Event Horizon profile (*.ehp;*.txt)", "*.ehp;*.txt") else { return };
        match std::fs::read_to_string(&path) {
            Ok(t) => { let want: Vec<String> = t.lines().map(|l| l.trim().trim_start_matches('\u{feff}').to_owned()).filter(|l| !l.is_empty() && !l.starts_with('#')).collect(); self.import_list(&want); }
            Err(e) => self.status = format!("Could not read the file: {e}"),
        }
    }


    pub fn check_updates(&mut self, manual: bool) {
        if self.update_rx.is_some() { return; }
        if manual { self.status = "Checking GitHub for a newer version...".into(); }
        let (tx, rx) = std::sync::mpsc::channel();
        self.update_rx = Some((manual, rx));
        std::thread::spawn(move || { let _ = tx.send(Fetched::Checked(updater::check())); });
    }

    pub fn install_update(&mut self) {
        let Some(info) = self.update.clone() else { return };
        if self.update_rx.is_some() { return; }
        if self.busy() { self.status = "Busy: wait for the current run to finish, then update.".into(); return; }
        self.status = format!("Downloading version {}...", info.version);
        let (tx, rx) = std::sync::mpsc::channel();
        self.update_rx = Some((true, rx));
        std::thread::spawn(move || { let _ = tx.send(Fetched::Downloaded(updater::fetch(&info, VERSION))); });
    }

    /// --tour: opens every tab in turn, notes what it showed in tour.txt, runs the self-check and closes. Changes nothing.
    pub fn tour_step(&mut self, ctx: &egui::Context) {
        let Some(mut tr) = self.tour.take() else { return };
        ctx.request_repaint();
        let now = std::time::Instant::now();
        tr.beat.store(self.started.elapsed().as_millis() as u64, std::sync::atomic::Ordering::Relaxed);
        if ctx.input(|i| i.viewport().close_requested()) { tr.save(&format!("STOPPED: the window was closed by hand (its X, Alt+F4 or Windows) on {} > {}", catalog::SECTIONS[tr.s].name, catalog::SECTIONS[tr.s].tabs[tr.t].name)); }
        if self.intro || !self.boot_scan { tr.since = now; self.tour = Some(tr); return; }
        if !tr.begun {
            tr.begun = true; tr.since = now; self.go(0, 0); tr.save("now on: Home > Overview");
            crate::native::watch_this_thread(tr.beat.clone(), self.started);
            self.tour = Some(tr); return;
        }
        tr.frames += 1;
        if tr.frames == 3 { tr.save(&format!("now on: {} > {} (drawn)", catalog::SECTIONS[tr.s].name, catalog::SECTIONS[tr.s].tabs[tr.t].name)); }
        let sec = &catalog::SECTIONS[tr.s];
        let tab = &sec.tabs[tr.t];
        let waited = now.duration_since(tr.since).as_secs_f32();
        let least = if tab.name == "OpenMouse" && tr.extra { 12.0 } else { 2.5 };
        if waited < least || (self.busy() && waited < 150.0) { self.tour = Some(tr); return; }
        if !tr.extra && !self.busy() {
            tr.extra = true;
            if tab.name == "OpenMouse" { self.mouse_start(); tr.since = now; self.tour = Some(tr); return; }
            let run = match tab.name { "PC check" => Some(("System check", "-Report")), "Cleanup" => Some(("Leftover scan", "-CleanScan")), "Restore" => Some(("Vanguard check", "-VanguardCheck")), _ => None };
            if let Some((mode, arg)) = run { self.run_engine(ctx, mode, arg, false, true); tr.since = now; self.tour = Some(tr); return; }
        }
        let mut line = format!("{} > {}: {:.1} s, {} errors{}. Status: {}", sec.name, tab.name, waited, self.errors, if self.busy() { ", STILL BUSY after 150 s" } else { "" }, self.status.replace('\n', " "));
        if tab.name == "OpenMouse" {
            line.push_str(&format!(" | link running: {}, panel shown in the window: {}, panel connected: {}, mouse interfaces open: {}", omlink::is_running(), self.web.is_some(), omlink::panel_connected(), omlink::open_devices()));
            if !self.web_err.is_empty() { line.push_str(&format!(", panel error: {}", self.web_err)); }
            if !self.mouse_err.is_empty() { line.push_str(&format!(", link error: {}", self.mouse_err)); }
            if let Ok(list) = omlink::hid_devices() { line.push_str(&format!(", HID interfaces listed: {}", list.len())); }
        }
        if let Some(d) = self.dialog.take() { line.push_str(&format!(" | a window was open: {}", match d { Dialog::Info { title, .. } | Dialog::List { title, .. } | Dialog::Confirm { title, .. } => title, _ => "another kind".into() })); }
        tr.lines.push(line);
        if tr.t + 1 < sec.tabs.len() { tr.t += 1; } else { tr.s += 1; tr.t = 0; }
        if tr.s >= catalog::SECTIONS.len() {
            tr.save("tour finished; running the self-check");
            let (bad, _) = crate::diag::run_and_save();
            tr.save(&format!("tour and self-check finished ({bad} self-check failures, see self-check.txt)"));
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        self.go(tr.s, tr.t);
        tr.since = now;
        tr.extra = false;
        tr.frames = 0;
        tr.save(&format!("now on: {} > {}", catalog::SECTIONS[tr.s].name, catalog::SECTIONS[tr.s].tabs[tr.t].name));
        self.tour = Some(tr);
    }

    pub fn start_self_check(&mut self, ctx: &egui::Context) {
        if self.diag_rx.is_some() { return; }
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || { let _ = tx.send(crate::diag::run_and_save()); ctx.request_repaint(); });
        self.diag_rx = Some(rx);
        self.status = "Checking this install: the engine, the driver interface, the mouse link and the update server. Nothing is changed.".into();
    }
    fn diag_pump(&mut self) {
        let Some(rx) = &self.diag_rx else { return };
        let Ok((bad, body)) = rx.try_recv() else { return };
        self.diag_rx = None;
        self.status = if bad == 0 { "Self-check finished: nothing failed. Saved as self-check.txt next to the logs.".into() } else { format!("Self-check finished: {bad} failed. Saved as self-check.txt next to the logs.") };
        self.dialog = Some(Dialog::Info { title: if bad == 0 { "Self-check: all good".into() } else { format!("Self-check: {bad} failed") }, text: body.replace("\r\n", "\n") });
    }

    pub fn update_pump(&mut self, ctx: &egui::Context) {
        self.diag_pump();
        let Some((manual, rx)) = &self.update_rx else { return };
        let Ok(got) = rx.try_recv() else { return };
        let manual = *manual;
        self.update_rx = None;
        match got {
            Fetched::Checked(Err(e)) => { if manual { self.status = e; } }
            Fetched::Checked(Ok(None)) => { if manual { self.status = format!("You're on the newest version ({VERSION})."); } }
            Fetched::Checked(Ok(Some(info))) => {
                if !updater::is_newer(VERSION, &info.version) { if manual { self.status = format!("You're on the newest version ({VERSION})."); } return; }
                if !manual { self.status = format!("Version {} is out. Click \"Update {} available\" at the bottom left to see what changed.", info.version, info.version); }
                self.update = Some(info);
                if manual { self.dialog = Some(Dialog::Update); }
            }
            Fetched::Downloaded(Err(e)) => self.status = e,
            Fetched::Downloaded(Ok(path)) => {
                self.save_settings();
                match updater::run_installer(&path) {
                    Ok(()) => { self.status = "The installer is starting. Event Horizon closes so it can be replaced.".into(); ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
                    Err(e) => self.status = e,
                }
            }
        }
    }
}

pub enum Fetched { Checked(Result<Option<updater::Info>, String>), Downloaded(Result<PathBuf, String>) }

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in data { c ^= b as u32; for _ in 0..8 { c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 }; } }
    !c
}

pub fn zip_stored(files: &[(String, Vec<u8>)], now: (u32, u32, u32, u32, u32, u32)) -> Vec<u8> {
    let time = ((now.3 << 11) | (now.4 << 5) | (now.5 / 2)) as u16;
    let date = ((now.0.saturating_sub(1980) << 9) | (now.1 << 5) | now.2) as u16;
    let (mut out, mut central): (Vec<u8>, Vec<u8>) = (Vec::new(), Vec::new());
    let w16 = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());
    let w32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    for (name, data) in files {
        let (crc, offset, n) = (crc32(data), out.len() as u32, name.as_bytes());
        w32(&mut out, 0x0403_4b50); w16(&mut out, 20); w16(&mut out, 0x0800); w16(&mut out, 0); w16(&mut out, time); w16(&mut out, date);
        w32(&mut out, crc); w32(&mut out, data.len() as u32); w32(&mut out, data.len() as u32); w16(&mut out, n.len() as u16); w16(&mut out, 0);
        out.extend_from_slice(n); out.extend_from_slice(data);
        w32(&mut central, 0x0201_4b50); w16(&mut central, 20); w16(&mut central, 20); w16(&mut central, 0x0800); w16(&mut central, 0); w16(&mut central, time); w16(&mut central, date);
        w32(&mut central, crc); w32(&mut central, data.len() as u32); w32(&mut central, data.len() as u32); w16(&mut central, n.len() as u16); w16(&mut central, 0); w16(&mut central, 0);
        w16(&mut central, 0); w16(&mut central, 0); w32(&mut central, 0); w32(&mut central, offset); central.extend_from_slice(n);
    }
    let cd_offset = out.len() as u32;
    out.extend_from_slice(&central);
    w32(&mut out, 0x0605_4b50); w16(&mut out, 0); w16(&mut out, 0); w16(&mut out, files.len() as u16); w16(&mut out, files.len() as u16); w32(&mut out, central.len() as u32); w32(&mut out, cd_offset); w16(&mut out, 0);
    out
}

pub fn self_test() -> String {
    let mut bad: Vec<&str> = Vec::new();
    if numbers_after("[10:00:01] BEFORE  processes: 142   running services: 96   RAM in use: 5123 MB", "BEFORE", &["processes:", "running services:", "RAM in use:"]) != Some(vec![142, 96, 5123]) { bad.push("snapshot line"); }
    if numbers_after("FORECAST processes: 118 running services: 74", "FORECAST", &["processes:", "running services:"]) != Some(vec![118, 74]) { bad.push("forecast line"); }
    if numbers_after("nothing here", "BEFORE", &["processes:"]).is_some() { bad.push("no match"); }
    if crc32(b"123456789") != 0xCBF4_3926 { bad.push("crc32"); }
    let z = zip_stored(&[("a.txt".into(), b"hello".to_vec()), ("logs/b.log".into(), b"world!".to_vec())], (2026, 12, 17, 9, 30, 0));
    if &z[0..4] != b"PK\x03\x04" || &z[z.len() - 22..z.len() - 18] != b"PK\x05\x06" || z[z.len() - 12] != 2 { bad.push("zip layout"); }
    if sys::ticks_day(639_330_624_000_000_000) != "17 Dec" { bad.push("stamp to day"); }
    let seen = Some("windows=26200.7462\r\ndriver=591.44\r\n");
    if since_text(None, "1", "2").0.len() != 0 || since_text(seen, "26200.7462", "591.44").0.len() != 0 || since_text(seen, "", "").0.len() != 0 { bad.push("nothing changed"); }
    if since_text(seen, "26200.7623", "591.44") != (vec!["Windows was updated (26200.7462 \u{2192} 26200.7623).".to_owned()], false) || !since_text(seen, "26200.7462", "595.10").1 { bad.push("since last time"); }
    if sys::nvidia_version("32.0.15.9144") != "591.44" || sys::nvidia_version("31.0.24") != "31.0.24" { bad.push("driver version"); }
    if bad.is_empty() { "run records, zip: 10 of 10 ok".into() } else { format!("run records FAILED: {}", bad.join(", ")) }
}

pub struct Tour { pub s: usize, pub t: usize, pub since: std::time::Instant, pub begun: bool, pub extra: bool, pub frames: u32, pub beat: std::sync::Arc<std::sync::atomic::AtomicU64>, pub lines: Vec<String> }
impl Tour {
    pub fn new() -> Self { Tour { s: 0, t: 0, since: std::time::Instant::now(), begun: false, extra: false, frames: 0, beat: Default::default(), lines: Vec::new() } }
    pub fn save(&self, last: &str) {
        let mut body = format!("{APP_NAME} {VERSION} tour\r\n");
        for l in &self.lines { body.push_str(l); body.push_str("\r\n"); }
        body.push_str(last); body.push_str("\r\n");
        let _ = std::fs::create_dir_all(sys::data_dir());
        let _ = std::fs::write(sys::data_dir().join("tour.txt"), body);
    }
}

pub fn lists_check() -> String {
    let mut bad: Vec<String> = Vec::new();
    let engine = crate::engine::ENGINE;
    let bloat: Vec<&str> = engine.split("$Bloat = @(").nth(1).and_then(|t| t.split("\n)").next()).unwrap_or("").lines()
        .flat_map(|l| l.split('#').next().unwrap_or("").split('\'').skip(1).step_by(2)).collect();
    let named: Vec<&str> = BLOAT_APPS.iter().flat_map(|a| a.1.iter().copied()).collect();
    for b in &bloat { if !b.starts_with("Microsoft.XboxGam") && !named.contains(b) { bad.push(format!("no name for {b}")); } }
    for n in &named { if !bloat.contains(n) { bad.push(format!("not in the engine: {n}")); } if n.contains(['\'', ' ', ',', ';']) { bad.push(format!("cannot be passed on: {n}")); } }
    if bloat.len() < 40 { bad.push(format!("only {} apps read from the engine", bloat.len())); }
    for page in ["Strip Windows", "Desktop", "Services & memory"] {
        for f in FEATURES.iter().filter(|f| f.page == page && f.parent.is_empty()) { if catalog::place(f).0 == usize::MAX { bad.push(format!("{} has no heading", f.sw)); } }
    }
    for g in catalog::GROUPS { for s in g.2 { match catalog::feature(s) { Some(f) if f.page == g.0 && f.parent.is_empty() => {} _ => bad.push(format!("{s} is under the wrong heading")) } } }
    let list = vec![("Tournament".to_owned(), vec!["GamingTweaks".to_owned(), "Reg_numlock".to_owned()]), ("\u{e9}t\u{e9} 2".to_owned(), vec!["DarkMode".to_owned()])];
    if parse_setups(&setups_text(&list)) != list { bad.push("setups do not read back".into()); }
    if setup_name(" a|b\r\n") != "ab" || !setup_name(" | ").is_empty() { bad.push("setup names".into()); }
    if !parse_setups("|x\n\nnothing here\n").is_empty() { bad.push("a damaged setups file".into()); }
    let s = share_text("Ryzen", "RTX", Some([142, 96, 6120]), Some([131, 84, 5480]), Some([118, 71]), &[("Free disk space".into(), "3.4 GB more".into())]);
    if !s.contains("142 \u{2192} about 118 after a restart") || !s.contains("3.4 GB more") || !s.contains("Ryzen + RTX") { bad.push("result text".into()); }
    if bad.is_empty() { format!("app names, headings, setups: ok ({} apps, {} headings)", BLOAT_APPS.len(), catalog::GROUPS.len()) } else { format!("app names, headings, setups FAILED: {}", bad.join("; ")) }
}
