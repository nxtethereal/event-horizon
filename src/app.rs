//! App state and everything that is not drawing: selection, engine runs, settings, recommendation.
use crate::catalog::{self, Feature, FEATURES};
use crate::{engine, sys, theme};
use eframe::egui::{self, Color32};
use std::collections::{HashMap, HashSet};
use std::time::Instant;

pub const VERSION: &str = "2.7";
pub const APP_NAME: &str = "Event Horizon";
pub const PREVIEW: bool = false;

#[derive(Clone)]
pub enum Pending { Apply, One(&'static str), KeepTicked(&'static str), RevertAll, Engine(String, String), RestartWindows }

pub enum Dialog {
    Confirm { title: String, text: String, yes: String, no: String, danger: bool, then: Pending },
    Recommend { hw: String, apply: Vec<&'static str>, already: Vec<&'static str>, held: Vec<(&'static str, String)> },
    Match { close: HashSet<String>, stop: bool, extra: HashSet<String>, rec: bool },
    Info { title: String, text: String },
    Leftovers { name: String, items: Vec<Vec<String>>, ticks: Vec<bool> },
    Nvidia,
    Finish { mode: String, errors: u32, notes: u32, delta: Vec<(String, String)>, note: String, restart: bool },
    Update,
    List { title: String, items: &'static [(&'static str, &'static str)] },
    Apps { keep: HashSet<String> },
    Setups { name: String },
    KeepHz { hz: u32, old: u32, until: Instant },
}

pub struct App {
    pub started: Instant,
    pub intro: bool,
    pub intro_frozen: Option<f32>,
    pub intro_skip_at: Option<f32>,
    pub opening: crate::opening::Opening,
    pub cpu: String,
    pub cpu_class: &'static str,
    pub gpu_vendor: String,
    /// Set by hand on GPU & display, and remembered; empty = detected.
    pub gpu_picked: String,
    pub ram_gb: u32,
    pub ram_pct: u32,
    pub ram_read: Instant,
    /// Waiting to be switched on, and to be switched off. What is in place already is in `detected`.
    pub sel: HashMap<&'static str, bool>,
    pub off: HashSet<&'static str>,
    /// How many options the engine reported on during the last run.
    pub read_back: usize,
    pub detected: HashMap<&'static str, String>,
    pub hw: HashMap<String, String>,
    pub notes: HashMap<&'static str, (String, Color32)>,
    pub expanded: HashSet<&'static str>,
    pub changes: HashMap<String, Vec<String>>,
    pub section: usize,
    pub tabs: [usize; 6],
    pub filter: usize,
    pub search: String,
    pub run: Option<engine::Run>,
    pub mode: String,
    pub args_last: String,
    pub quiet: bool,
    pub warnings: u32,
    pub errors: u32,
    pub log: Vec<(String, Color32)>,
    pub console_open: bool,
    pub status: String,
    /// What the bar should say once the follow-up run (a re-list, a re-scan) has finished, instead of that run's own
    /// line.
    pub sticky: Option<String>,
    pub dialog_key: u64,
    pub dialog_gen: u64,
    pub ever_scanned: bool,
    pub boot_scan: bool,
    pub needs_restart: bool,
    pub rows: HashMap<String, Vec<Vec<String>>>,
    pub checks: Vec<(String, String, String)>,
    pub checks_when: String,
    pub check_short: Option<(usize, String)>,
    pub specs_asked: bool,
    pub proc_listed: bool,
    pub lab_lines: Vec<String>,
    pub lab_args: String,
    pub lab_results: HashMap<&'static str, String>,
    pub lab_keep: HashSet<String>,
    pub keep_apps: HashSet<String>,
    pub share_text: String,
    pub share_copied: bool,
    pub free_before: Option<u64>,
    pub lab_pick: HashMap<String, bool>,
    pub lab_state_read: bool,
    pub match_close: HashSet<String>,
    pub match_extra: HashSet<String>,
    pub match_rec: bool,
    pub svc_listed: bool,
    pub svc_all: bool,
    pub svc_filter: String,
    pub clean_pick: HashMap<&'static str, bool>,
    pub drives: Vec<(String, u64, u64)>,
    pub drives_read: Option<Instant>,
    pub app_sort: usize,
    pub app_listed: bool,
    pub app_filter: String,
    pub app_done_name: String,
    pub app_done_sid: String,
    pub snap_before: Option<[u32; 3]>,
    pub snap_after: Option<[u32; 3]>,
    pub snap_forecast: Option<[u32; 2]>,
    pub run_switches: Vec<String>,
    /// The options the run in progress is about, when it came from a button in the list.
    pub one: Vec<&'static str>,
    /// Pressed while another run was busy: option, on or off.
    pub queue: Vec<(&'static str, bool)>,
    pub restart_pending: bool,
    pub restart_result: Option<[u32; 6]>,
    pub drift: Vec<&'static str>,
    pub drift_checked: bool,
    pub counts_recorded: bool,
    pub counts: Vec<(u64, u32, u32)>,
    pub live_counts: (u32, u32),
    pub live_read: Option<Instant>,
    pub runs: Vec<crate::runs::Run>,
    pub runs_all: bool,
    pub journal: String,
    pub last_journal: String,
    pub undo_pick: String,
    pub startup_new: Vec<String>,
    pub since: Vec<String>,
    pub since_driver: bool,
    pub tracked: usize,
    pub baseline: Option<[u32; 3]>,
    pub auto_apply: Option<String>,
    pub auto_close: bool,
    pub update: Option<crate::updater::Info>,
    pub update_rx: Option<(bool, std::sync::mpsc::Receiver<crate::home::Fetched>)>,
    pub anim_t: f32,
    pub anim_last: Instant,
    pub last_input: Instant,
    pub resting: bool,
    pub tour: Option<crate::home::Tour>,
    pub diag_rx: Option<std::sync::mpsc::Receiver<(usize, String)>>,
    pub update_asked: bool,
    pub whats_new_due: bool,
    pub win_rect: Option<[f32; 4]>,
    pub win_max: bool,
    pub nv: Option<crate::nvidia::State>,
    pub nv_rx: Option<std::sync::mpsc::Receiver<(&'static str, crate::nvidia::State)>>,
    pub nv_note: (String, Color32),
    pub display: Option<crate::native::Display>,
    pub display_read: Instant,
    pub local: HashMap<&'static str, (crate::labtools::Shared, std::sync::Arc<std::sync::atomic::AtomicBool>)>,
    pub bios_rows: Vec<(String, String, String)>,
    pub bios_ran: bool,
    pub startup: Vec<crate::startup::Entry>,
    pub startup_read: bool,
    pub startup_tasks_due: bool,
    pub games: Vec<crate::games::Game>,
    pub games_read: bool,
    pub hwnd: isize,
    pub mouse_on: bool,
    pub mouse_err: String,
    pub web: Option<crate::webpanel::WebPanel>,
    pub web_rect: Option<egui::Rect>,
    pub web_err: String,
    pub poll_rx: Option<std::sync::mpsc::Receiver<Result<Vec<f64>, String>>>,
    pub poll_text: String,
    pub poll_hz: f64,
    pub budget_fps: f64,
    pub budget_rate: f64,
    pub dialog: Option<Dialog>,
    pub seen: String,
    pub updates_at_start: bool,
    pub intro_setting: bool,
    pub other_settings: Vec<String>,
    pub chords: Vec<(egui::Key, bool)>,
    pub window: Option<[f32; 2]>,
}

/// What has to be read before this option goes on.
fn warning(f: &Feature) -> Option<&'static str> {
    if f.sw == "RemoveDefender" && f.confirm.is_empty() {
        return Some("Turning Defender off leaves this PC with no antivirus.\n\nTamper Protection has to be switched off by hand first (Windows Security > Virus & threat protection > Manage settings), otherwise Windows ignores this.\n\nMemory Integrity and everything Vanguard checks stay on.\n\nKeep this option selected?");
    }
    (!f.confirm.is_empty()).then_some(f.confirm)
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install(&cc.egui_ctx);
        let cpu = sys::cpu_name();
        let (ram_gb, ram_pct) = sys::ram();
        let mut app = App {
            started: Instant::now(),
            intro: true,
            intro_frozen: std::env::var("EVENTHORIZON_INTRO_T").ok().and_then(|v| v.parse().ok()),
            intro_skip_at: None,
            opening: crate::opening::Opening::new(),
            cpu_class: catalog::cpu_class(&cpu),
            cpu,
            gpu_vendor: sys::gpu_vendor().to_owned(), gpu_picked: String::new(),
            ram_gb, ram_pct, ram_read: Instant::now(),
            sel: FEATURES.iter().map(|f| (f.sw, false)).collect(),
            off: HashSet::new(), read_back: 0,
            detected: HashMap::new(), hw: HashMap::new(), notes: HashMap::new(), expanded: HashSet::new(),
            changes: parse_changes(include_str!("../assets/changes.txt")),
            section: 0, tabs: [0; 6], filter: 0, search: String::new(),
            run: None, mode: String::new(), args_last: String::new(), quiet: false, warnings: 0, errors: 0,
            log: Vec::new(), console_open: false,
            status: "Reading what is already set on this PC.".into(), sticky: None, dialog_key: 0, dialog_gen: 0,
            ever_scanned: false, boot_scan: false, needs_restart: false,
            rows: HashMap::new(), checks: Vec::new(), specs_asked: false, proc_listed: false,
            lab_lines: Vec::new(), lab_args: String::new(), lab_results: HashMap::new(), lab_keep: HashSet::new(), keep_apps: HashSet::new(), share_text: String::new(), share_copied: false, free_before: None, lab_pick: HashMap::new(), lab_state_read: false,
            match_close: HashSet::new(), match_extra: HashSet::new(), match_rec: false,
            svc_listed: false, svc_all: false, svc_filter: String::new(), clean_pick: HashMap::new(), drives: Vec::new(), drives_read: None, app_sort: 0, checks_when: String::new(), check_short: None, app_listed: false, app_filter: String::new(), app_done_name: String::new(), app_done_sid: String::new(),
            snap_before: None, snap_after: None, snap_forecast: None, run_switches: Vec::new(), one: Vec::new(), queue: Vec::new(), restart_pending: false, restart_result: None, drift: Vec::new(), drift_checked: false,
            counts_recorded: false, counts: Vec::new(), live_counts: (0, 0), live_read: None, runs: Vec::new(), runs_all: false, journal: String::new(), last_journal: String::new(), undo_pick: String::new(), startup_new: Vec::new(), since: Vec::new(), since_driver: false, tracked: 0, baseline: None, auto_apply: { let a: Vec<String> = std::env::args().collect(); if a.len() == 3 && a[1] == "--apply" { Some(a[2].clone()) } else { None } }, auto_close: false, update: None, update_rx: None, diag_rx: None, tour: if std::env::args().any(|a| a == "--tour") { Some(crate::home::Tour::new()) } else { None }, anim_t: 0.0, anim_last: Instant::now(), last_input: Instant::now(), resting: false, update_asked: false, whats_new_due: false, win_rect: None, win_max: false,
            nv: None, nv_rx: None, nv_note: (String::new(), theme::MUTED), display: None, display_read: Instant::now(), local: HashMap::new(),
            bios_rows: Vec::new(), bios_ran: false, startup: Vec::new(), startup_read: false, startup_tasks_due: false, games: Vec::new(), games_read: false, hwnd: 0,
            mouse_on: false, mouse_err: String::new(), web: None, web_rect: None, web_err: String::new(), poll_rx: None, poll_text: String::new(), poll_hz: 0.0, budget_fps: 400.0, budget_rate: 1000.0,
            dialog: None, seen: String::new(), updates_at_start: true, intro_setting: true, other_settings: Vec::new(), chords: Vec::new(), window: None,
        };
        app.load_settings();
        app.whats_new_due = !app.seen.is_empty() && app.seen != VERSION && std::env::var("EVENTHORIZON_NO_WHATSNEW").is_err();
        app.read_restart_pending();
        app.refresh_records();
        app.load_checks();
        if !app.intro_setting || std::env::var("EVENTHORIZON_NO_INTRO").is_ok() { app.intro = false; }
        app.apply_hardware_rules();
        app
    }


    pub fn on(&self, sw: &str) -> bool { self.sel.get(sw).copied().unwrap_or(false) }
    pub fn steer_cpu(&self) -> bool { catalog::steers(self.cpu_class) }

    /// GPU-vendor and CPU-type gating: a card that does not fit this PC is never shown and never sent.
    pub fn hidden(&self, f: &Feature) -> bool {
        (!f.vendor.is_empty() && f.vendor != self.gpu_vendor) || (f.cpu == "steer" && !self.steer_cpu())
    }
    pub fn enabled(&self, f: &Feature) -> bool {
        if f.sw == "NoWifi" && self.network() == "wifi" { return false; }
        f.parent.is_empty() || catalog::feature(f.parent).map(|p| self.lit(p)).unwrap_or(true)
    }
    pub fn network(&self) -> &str {
        if self.hw_is("wifi") { "wifi" } else if self.hw_is("wired") { "wired" } else { "" }
    }
    pub fn hw_is(&self, k: &str) -> bool { self.hw.get(k).map(|v| v == "1").unwrap_or(false) }
    pub fn hw_text(&self, k: &str) -> &str { self.hw.get(k).map(|s| s.as_str()).unwrap_or("") }

    pub fn shown(&self, f: &Feature) -> bool {
        if self.hidden(f) { return false; }
        let d = self.detected.get(f.sw).map(|s| s.as_str()).unwrap_or("");
        let pass = match self.filter { 1 => d != "1", 2 => d == "1", 3 => self.pending(f), _ => true };
        if !pass { return false; }
        let q = self.search.trim();
        q.is_empty() || crate::finder::matches(&format!("{} {} {} {} {}", f.title, f.desc, f.sw, f.page, f.used_for), q)
    }

    pub fn set(&mut self, sw: &'static str, v: bool) {
        self.sel.insert(sw, v);
        if v {
            if let Some(f) = catalog::feature(sw) {
                if !f.group.is_empty() {
                    for o in FEATURES.iter().filter(|o| o.group == f.group && o.sw != sw) { self.sel.insert(o.sw, false); self.off.remove(o.sw); }
                }
            }
        }
    }

    pub fn applied(&self, sw: &str) -> bool { self.detected.get(sw).map(|d| d == "1").unwrap_or(false) }
    /// What the switch shows: in place or about to be, and not about to go.
    pub fn lit(&self, f: &Feature) -> bool {
        self.on(f.sw) || self.applied(f.sw) && !self.off.contains(f.sw) && !(!f.group.is_empty() && FEATURES.iter().any(|o| o.group == f.group && o.sw != f.sw && self.on(o.sw)))
    }
    pub fn pending(&self, f: &Feature) -> bool { if self.applied(f.sw) { self.off.contains(f.sw) } else { self.on(f.sw) && self.enabled(f) } }
    /// Can go again on its own. What was uninstalled for good, or was never on this PC, cannot.
    pub fn can_go(&self, f: &Feature) -> bool { if f.is_part() { self.part_link(f).is_some() } else { !catalog::ONE_WAY.contains(&f.sw) && !f.sw.starts_with("Install") } }
    /// Waiting to be switched off.
    pub fn going(&self) -> Vec<&'static Feature> { FEATURES.iter().filter(|f| !self.hidden(f) && self.off.contains(f.sw) && self.applied(f.sw)).collect() }
    /// After a scan: whatever is in place needs no switching on, whatever is not needs no switching off.
    pub fn settle(&mut self) {
        for f in FEATURES { if self.applied(f.sw) { self.sel.insert(f.sw, false); } else { self.off.remove(f.sw); } }
    }
    pub fn discard(&mut self) {
        for f in FEATURES { self.sel.insert(f.sw, false); }
        self.off.clear();
        self.save_settings();
        self.status = "Changes dropped. Nothing on this PC was touched.".into();
    }

    pub fn user_toggle(&mut self, f: &'static Feature, v: bool) {
        if self.applied(f.sw) {
            if !v && !self.can_go(f) {
                self.status = format!("{}: done, and it can't be switched off from here.{}", f.title, if f.sw.starts_with("Install") { " Tools > Uninstaller takes it off." } else if f.sw == "KeepApps" { " The apps come back from the Microsoft Store." } else { "" });
                return;
            }
            // its own sub-options go and stay with it
            let kids: Vec<&'static str> = FEATURES.iter().filter(|c| c.parent == f.sw && self.applied(c.sw) && self.can_go(c)).map(|c| c.sw).collect();
            for sw in std::iter::once(f.sw).chain(kids) { if v { self.off.remove(sw); } else { self.off.insert(sw); } }
            self.sel.insert(f.sw, false);
            if v && !f.group.is_empty() { for o in FEATURES.iter().filter(|o| o.group == f.group && o.sw != f.sw) { self.sel.insert(o.sw, false); } }
            self.save_settings();
            return;
        }
        self.set(f.sw, v);
        if v { if let Some(text) = warning(f) {
            self.dialog = Some(Dialog::Confirm { title: f.title.to_owned(), text: text.to_owned(), yes: "Keep it ticked".into(), no: "Untick".into(), danger: true, then: Pending::KeepTicked(f.sw) });
        } }
        self.save_settings();
    }

    /// The word on the button next to an option, or nothing when there is nothing left to do with it.
    pub fn one_word(&self, f: &Feature) -> Option<&'static str> {
        if self.applied(f.sw) {
            if !self.can_go(f) { return None; }
            return Some(if f.is_part() { self.part_link(f).unwrap_or("Put back") } else if f.is_swap() { "Put back" } else { "Revert" });
        }
        Some(if f.is_part() || f.sw == "RemoveEdge" || f.sw == "KeepOneDrive" { "Remove" } else if f.is_swap() { "Swap" } else if f.sw.starts_with("Install") { "Install" } else { "Apply" })
    }
    /// Why the button cannot be pressed now.
    pub fn one_blocked(&self, f: &Feature) -> Option<String> {
        if !self.ever_scanned { return Some("Still reading what is set on this PC.".into()); }
        if self.busy() && !matches!(self.mode.as_str(), "Apply" | "Scan") { return Some("Wait for the current run to finish.".into()); }
        if self.applied(f.sw) { return None; }
        if let Some((_, why)) = self.part_holds().into_iter().find(|h| h.0 == f.sw) { return Some(format!("Stays, because this PC uses it: {why}.")); }
        if f.sw == "NoWifi" && self.network() == "wifi" { return Some("This PC is on Wi-Fi.".into()); }
        if !self.enabled(f) { return catalog::feature(f.parent).map(|p| format!("Part of \u{201c}{}\u{201d}. Apply that first.", p.title)); }
        None
    }
    /// The button: this option only, now. What else is flipped stays flipped and waits for Apply.
    pub fn press_one(&mut self, ctx: &egui::Context, f: &'static Feature) {
        if let Some(i) = self.queue.iter().position(|q| q.0 == f.sw) { self.queue.remove(i); return; }
        if self.one_blocked(f).is_some() || self.one.contains(&f.sw) { return; }
        if !self.applied(f.sw) {
            let once = "It can't be switched off again from here.";
            let text = if let Some(t) = warning(f) { ["\n\nKeep this option selected?", "\n\nContinue with this option?", " Keep it selected?", "\n\nKeep it selected?"].iter().find_map(|q| t.strip_suffix(q)).unwrap_or(t).trim_end().to_owned() }
                else if f.is_part() { "This comes out of Windows now. It can take a few minutes, so leave the app open.".to_owned() }
                else if f.is_swap() { format!("The new program is downloaded from its maker through winget and gets your files{}. Stay online.", if f.sw == "Swap_sumatra" { "" } else { ", then the Windows one goes" }) }
                else if f.sw == "KeepApps" { "The apps on the list go for every user. They come back from the Microsoft Store.".to_owned() }
                else if f.sw == "KeepOneDrive" { format!("OneDrive goes, and it doesn't reinstall itself. Files that are only online stay at onedrive.com. {once}") }
                else if catalog::ONE_WAY.contains(&f.sw) { once.to_owned() }
                else { String::new() };
            if !text.is_empty() {
                self.dialog = Some(Dialog::Confirm { title: f.title.to_owned(), text, yes: self.one_word(f).unwrap_or("Apply").into(), no: "Cancel".into(), danger: f.danger, then: Pending::One(f.sw) });
                return;
            }
        }
        self.run_one(ctx, f.sw);
    }
    fn run_one(&mut self, ctx: &egui::Context, sw: &'static str) {
        self.queue.push((sw, !self.applied(sw)));
        if !self.busy() { self.log.clear(); self.next_in_queue(ctx); }
    }
    /// Everything that was pressed so far, in one run.
    pub fn next_in_queue(&mut self, ctx: &egui::Context) {
        let list: Vec<(&'static str, bool)> = std::mem::take(&mut self.queue).into_iter().filter(|(sw, on)| self.applied(sw) != *on).collect();
        if list.is_empty() || self.busy() { return; }
        let args = self.one_args(&list);
        self.one = self.run_switches.iter().filter_map(|s| catalog::feature(s.trim_start_matches('-'))).map(|f| f.sw).collect();
        let (open, status) = (self.console_open, self.run_words("Applying", "Reverting"));
        // the first run ever also notes where the counts started
        let count = if sys::data_dir().join("baseline.txt").exists() { "" } else { " -Benchmark" };
        let more = !self.log.is_empty();
        self.run_engine(ctx, "Apply", &format!("{args} -Quick{count}"), more, false);
        self.console_open = open;
        if self.busy() { self.status = status; } else { self.one.clear(); }
    }
    /// What the engine is told for these options alone. The rest of the selection is put aside meanwhile.
    fn one_args(&mut self, list: &[(&'static str, bool)]) -> String {
        let (sel, off) = (self.sel.clone(), std::mem::take(&mut self.off));
        for v in self.sel.values_mut() { *v = false; }
        let mut rivals: Vec<&'static str> = Vec::new();
        for (sw, on) in list {
            let Some(f) = catalog::feature(sw) else { continue };
            if *on {
                if !f.group.is_empty() { for o in FEATURES.iter().filter(|o| o.group == f.group && o.sw != f.sw) { self.sel.insert(o.sw, false); rivals.push(o.sw); } }
                self.sel.insert(f.sw, true);
                if !f.parent.is_empty() { if let Some(p) = catalog::feature(f.parent) { if !self.applied(p.sw) { self.sel.insert(p.sw, true); } } }
                for c in FEATURES.iter().filter(|c| c.parent == f.sw) { if !self.applied(c.sw) && sel.get(c.sw) == Some(&true) { self.sel.insert(c.sw, true); } }
            } else {
                self.off.insert(f.sw);
                for c in FEATURES.iter().filter(|c| c.parent == f.sw) { if self.applied(c.sw) && self.can_go(c) { self.off.insert(c.sw); } }
            }
        }
        self.needs_restart = self.restart_count() > 0;
        self.run_switches = self.ticked().iter().map(|f| f.sw.to_owned()).chain(self.going().iter().map(|f| format!("-{}", f.sw))).collect();
        let args = self.build_args();
        self.sel = sel; self.off = off;
        for o in rivals { self.sel.insert(o, false); }
        args
    }

    pub fn ticked(&self) -> Vec<&'static Feature> {
        FEATURES.iter().filter(|f| !self.hidden(f) && self.on(f.sw) && !self.applied(f.sw) && self.enabled(f)).collect()
    }
    pub fn restart_count(&self) -> usize { self.ticked().iter().chain(self.going().iter()).filter(|f| catalog::RESTART.contains(&f.sw)).count() }
    pub fn page_count(&self, page: &str) -> (usize, usize) {
        let all: Vec<&Feature> = FEATURES.iter().filter(|f| f.page == page && !self.hidden(f)).collect();
        let narrowed = self.filter != 0 || !self.search.trim().is_empty();
        let n = if narrowed { all.iter().filter(|f| self.shown(f)).count() } else { all.iter().filter(|f| self.pending(f)).count() };
        (n, all.len())
    }
    pub fn narrowed(&self) -> bool { self.filter != 0 || !self.search.trim().is_empty() }

    pub fn build_args(&self) -> String {
        let mut a: Vec<String> = Vec::new();
        let mut reg: Vec<&str> = Vec::new();
        let mut parts: Vec<&str> = Vec::new();
        let mut swaps: Vec<&str> = Vec::new();
        let want = |sw: &str| self.on(sw) && !self.applied(sw);
        // the inverted sub-options are part of their parent's work, so it runs again for them
        let runs = |p: &str| want(p) || FEATURES.iter().any(|c| c.parent == p && c.inverted && want(c.sw) && !self.hidden(c));
        for f in FEATURES {
            if self.hidden(f) { continue; }
            let on = want(f.sw) && self.enabled(f) || f.parent.is_empty() && !f.inverted && runs(f.sw);
            if f.sw.starts_with("Dns") { continue; }
            if f.is_reg() { if on { reg.push(f.reg_id()); } continue; }
            if f.is_part() { if on { parts.push(&f.sw[5..]); } continue; }
            if f.is_swap() { if on { swaps.push(&f.sw[5..]); } continue; }
            if f.sw == "XboxAchievements" { if on || self.applied(f.sw) && (want("KeepTelemetry") || want("KeepServices")) { a.push(format!("-{}", f.sw)); } continue; }
            if !f.parent.is_empty() {
                if f.inverted { if runs(f.parent) && !on { a.push(format!("-{}", f.sw)); } }
                else if on { a.push(format!("-{}", f.sw)); }
                else if runs(f.parent) { a.push(format!("-{}:$false", f.sw)); }
                continue;
            }
            if f.inverted { if !on { a.push(format!("-{}", f.sw)); } continue; }
            if f.sw == "DebloatBrave" && want("InstallBrave") { if !on { a.push("-DebloatBrave:$false".into()); } continue; }
            if !on { continue; }
            if f.sw == "NoWifi" && self.network() == "wifi" { continue; }
            a.push(format!("-{}", f.sw));
            if f.sw == "RemoveDefender" { a.push("-IAcceptDefenderRisk".into()); }
        }
        if !reg.is_empty() { a.push(format!("-RegTweaks '{}'", reg.join(","))); }
        if !parts.is_empty() { a.push(format!("-RemoveParts '{}'", parts.join(","))); }
        if !swaps.is_empty() { a.push(format!("-SwapApps '{}'", swaps.join(","))); }
        for (sw, name) in [("DnsCloudflare", "cloudflare"), ("DnsGoogle", "google"), ("DnsQuad9", "quad9"), ("DnsAdguard", "adguard")] {
            if want(sw) { a.push(format!("-DnsProvider {name}")); break; }
        }
        if self.gpu_vendor == "nvidia" || self.gpu_vendor == "amd" { a.push(format!("-GpuVendor {}", self.gpu_vendor)); }
        if want("KeepApps") { a.extend(self.keep_bloat_arg()); }
        let going: Vec<&str> = self.going().iter().map(|f| f.sw).collect();
        if !going.is_empty() {
            a.push(format!("-SwitchOff '{}'", going.join(",")));
            let stay: Vec<&str> = FEATURES.iter().filter(|f| !self.hidden(f) && !f.is_part() && !f.is_swap() && self.applied(f.sw) && !going.contains(&f.sw)).map(|f| f.sw).collect();
            if !stay.is_empty() { a.push(format!("-StillOn '{}'", stay.join(","))); }
        }
        a.join(" ")
    }


    pub fn busy(&self) -> bool { self.run.is_some() }

    pub fn run_engine(&mut self, ctx: &egui::Context, mode: &str, args: &str, keep_log: bool, quiet: bool) {
        if self.busy() { self.status = "Busy: wait for the current run to finish.".into(); return; }
        self.read_back = 0;
        self.mode = mode.to_owned(); self.args_last = args.to_owned(); self.warnings = 0; self.errors = 0; self.quiet = quiet;
        self.snap_before = None; self.snap_after = None; self.snap_forecast = None; self.journal.clear();
        if matches!(mode, "Apply" | "Revert" | "Undo") { self.free_before = crate::home::free_space(); self.share_text.clear(); self.share_copied = false; }
        let own_view = matches!(mode, "Service switch" | "Process close" | "Match mode" | "Cleanup" | "Uninstall" | "Leftover removal" | "Quarantine restore" | "Quarantine empty" | "Startup task switch");
        if !quiet && !own_view { self.console_open = true; }
        if keep_log { self.push("", theme::FAINT); self.push("--------", theme::FAINT); } else { self.log.clear(); }
        self.push(&format!("> {mode}{}", if args.trim().is_empty() { String::new() } else { format!("   {}", args.trim()) }), theme::FAINT);
        self.push("", theme::FAINT);
        self.status = format!("{mode}...");
        let stale: &[&str] = match mode { "Process list" => &["PROC", "PROCSUM"], "Hardware read-out" => &["SPEC"], "Update info" => &["UPD"], "Service list" => &["SVC", "SVCSUM"],
            "Startup tasks" => &["STASK"], "Leftover scan" => &["CLEAN"], "Biggest files" => &["BIG"], "Program list" => &["APP", "QUAR"], "Uninstall" => &["APPDONE"], "Leftover search" => &["LEFT"], "Undo" => &["UNDONE"], "Scan" => &["PARTHOLD", "PARTMARK", "BLOAT", "NOOPEN", "SWAPASK"], "Apply" => &["REDO", "HELD", "STOCK"], "Revert" => &["HELD", "STOCK"], _ => &[] };
        for k in stale { self.rows.remove(*k); }
        match engine::start(ctx, mode, args) {
            Ok(run) => self.run = Some(run),
            Err(e) => { self.errors += 1; self.push(&e, theme::DANGER); self.status = e; }
        }
    }

    pub fn push(&mut self, text: &str, col: Color32) {
        self.log.push((text.to_owned(), col));
        if self.log.len() > 6000 { self.log.drain(..1000); }
    }

    pub fn start_scan(&mut self, ctx: &egui::Context, keep_log: bool, quiet: bool) {
        if self.busy() { return; }
        let vendor = if self.gpu_vendor == "nvidia" || self.gpu_vendor == "amd" { format!(" -GpuVendor {}", self.gpu_vendor) } else { String::new() };
        self.run_engine(ctx, "Scan", &format!("-Detect{vendor}{}", self.keep_bloat_arg().map(|k| format!(" {k}")).unwrap_or_default()), keep_log, quiet);
    }

    pub fn pump(&mut self, ctx: &egui::Context) {
        let mut lines = Vec::new();
        let mut done = false;
        if let Some(run) = &self.run {
            while let Ok(ev) = run.rx.try_recv() {
                match ev { engine::Ev::Done => { done = true; break; } other => lines.push(other) }
            }
        }
        for ev in lines {
            match ev {
                engine::Ev::Out(l) => self.handle_line(&l),
                engine::Ev::Err(l) => { self.errors += 1; self.push(&l, theme::DANGER); }
                engine::Ev::Done => {}
            }
        }
        if done { self.run = None; self.finished(ctx); }
    }

    fn handle_line(&mut self, line: &str) {
        let (level, text) = engine::split(line);
        if level.is_empty() { self.push(line, theme::LOG_TEXT); return; }
        match level {
            "HW" => { if let Some((k, v)) = text.split_once('=') { self.hw.insert(k.trim().to_owned(), v.trim().to_owned()); } return; }
            "DETECT" => {
                if let Some((k, v)) = text.split_once('=') {
                    if let Some(f) = catalog::feature(k.trim()) {
                        if self.hidden(f) { return; }
                        let v = v.trim();
                        self.detected.insert(f.sw, v.to_owned());
                        self.read_back += 1;
                        if self.mode != "Scan" { return; }
                        if v == "1" && f.is_part() { self.push(&format!("  not installed: {}", f.title), theme::FAINT); }
                        else if v == "1" { self.push(&format!("  applied:      {}", f.title), theme::GOOD); }
                        else if v == "?" { self.push(&format!("  can't tell:   {}", f.title), theme::FAINT); }
                    }
                }
                return;
            }
            _ => {}
        }
        if let Some(n) = crate::home::numbers_after(text, "FORECAST", &["processes:", "running services:"]) { self.snap_forecast = Some([n[0], n[1]]); }
        for word in ["BEFORE", "AFTER"] {
            if let Some(n) = crate::home::numbers_after(text, word, &["processes:", "running services:", "RAM in use:"]) {
                if word == "BEFORE" { if self.snap_before.is_none() { self.snap_before = Some([n[0], n[1], n[2]]); } } else { self.snap_after = Some([n[0], n[1], n[2]]); }
            }
        }
        if let Some(i) = text.find("Undo journal written: ") { self.journal = text[i + 22..].trim().rsplit(['\\', '/']).next().unwrap_or("").to_owned(); }
        if self.mode == "System check" { if let Some(c) = crate::pages::parse_check(text) { self.checks.push(c); } }
        if self.mode == "BIOS read-out" { if let Some(c) = crate::pages::parse_check(text) { if c.1 != "Motherboard" { self.bios_rows.push(c); } } }
        if self.mode.starts_with("Lab: ") { if let Some(l) = crate::pages::lab_line(level, text) { self.lab_lines.push(l); } }
        let col = match level {
            "OK" => theme::GOOD,
            "WARN" => { self.warnings += 1; theme::WARN }
            "ERR" | "ERROR" => { self.errors += 1; theme::DANGER }
            "STEP" => { if self.one.is_empty() { self.status = format!("{}:  {}", self.mode, engine::unstamp(text).trim_end_matches('.')); } theme::ACCENT_TEXT }
            "DRY" => theme::DRY,
            "INFO" => theme::MUTED,
            "STEP_" => theme::MUTED,
            _ => {
                self.rows.entry(level.to_owned()).or_default().push(text.split('|').map(|s| s.to_owned()).collect());
                return;
            }
        };
        self.push(text, col);
    }

    pub fn result_line(&self) -> Option<String> {
        self.log.iter().rev().take_while(|(l, _)| !l.starts_with("> ")).find(|(l, c)| (*c == theme::GOOD || *c == theme::WARN || *c == theme::DANGER) && !l.trim().is_empty()).map(|(l, _)| crate::engine::unstamp(l).trim().to_owned())
    }

    fn finished(&mut self, ctx: &egui::Context) {
        let sticky = self.sticky.take();
        if self.mode != "Scan" && !ctx.input(|i| i.focused) { crate::native::flash(self.hwnd); }
        if self.errors > 0 && self.mode != "Scan" { self.console_open = true; }
        if matches!(self.mode.as_str(), "Apply" | "Revert" | "Undo") { self.last_journal = self.journal.clone(); }
        if !self.journal.is_empty() {
            let sw = if matches!(self.mode.as_str(), "Apply" | "Revert") { self.run_switches.clone() } else { Vec::new() };
            crate::runs::remember(&self.journal, self.mode.strip_prefix("Lab: ").unwrap_or(&self.mode), &sw);
            self.refresh_records();
        }
        self.finished_run(ctx);
        if let Some(s) = sticky { self.status = s; }
        if !self.busy() && !self.queue.is_empty() { self.next_in_queue(ctx); }
    }

    fn finished_run(&mut self, ctx: &egui::Context) {
        let mode = self.mode.clone();
        let tail = if self.errors > 0 { format!(" with {} error(s)", self.errors) } else if self.warnings > 0 { format!(" - {} note(s)", self.warnings) } else { String::new() };
        self.status = format!("{mode} finished{tail}.   Logs: {}", sys::data_dir().display());
        match mode.as_str() {
            "Scan" => {
                self.ever_scanned = true;
                if let Some(list) = self.rows.get_mut("NOOPEN") { list.retain(|r| r.get(2).is_some_and(|t| t.split(' ').any(|e| !crate::native::file_opens(e)))); }
                self.settle();
                self.apply_hardware_rules();
                let checkable = FEATURES.iter().filter(|f| !f.is_part() && !f.is_swap() && !self.hidden(f) && self.detected.get(f.sw).map(|d| d != "?").unwrap_or(false)).count();
                let applied = FEATURES.iter().filter(|f| !f.is_part() && !f.is_swap() && !self.hidden(f) && self.detected.get(f.sw).map(|d| d == "1").unwrap_or(false)).count();
                self.status = format!("{applied} of {checkable} tweaks are on. Flip any switch and press Apply: only what you change is run.");
                if self.errors > 0 && self.read_back == 0 { self.status = "The scan could not run (see Output). Press Scan this PC to try again.".into(); self.console_open = true; }
                if !self.drift_checked { self.check_drift(); }
                if self.auto_close { ctx.send_viewport_cmd(egui::ViewportCommand::Close); return; }
                if let Some(path) = self.auto_apply.take() { self.auto_apply(ctx, &path); }
            }
            "Apply" | "Revert" | "Undo" => {
                // removing or adding apps changes more than the options themselves, so that needs a full look
                let deep = |sw: &str| { let sw = sw.trim_start_matches('-'); sw.starts_with("Part_") || sw.starts_with("Swap_") || sw.starts_with("Install") || matches!(sw, "KeepApps" | "KeepFeatures" | "KeepOneDrive" | "RemoveEdge" | "NoGameBar" | "ReclaimDisk") };
                let quick = mode == "Apply" && self.errors == 0 && self.read_back > 50 && !self.run_switches.iter().any(|s| deep(s));
                let single = !std::mem::take(&mut self.one).is_empty();
                let small = quick && (single || self.run_switches.len() <= 5) && !self.auto_close;
                if mode == "Apply" && self.errors == 0 {
                    let again: Vec<String> = self.rows("REDO").iter().filter_map(|r| r.first().cloned()).collect();
                    for sw in self.run_switches.clone() { if let Some(f) = catalog::feature(&sw) { self.sel.insert(f.sw, again.iter().any(|a| a == f.sw)); } }
                    for sw in self.run_switches.clone() { if let Some(f) = sw.strip_prefix('-').and_then(catalog::feature) { self.off.remove(f.sw); } }
                    self.save_settings();
                }
                let restart = if self.needs_restart { "  Restart to finish." } else { "" };
                self.status = format!("{mode} finished{tail}.{restart}");
                self.after_change_run(&mode, small);
                if small { let not = self.not_taken(); self.status = if not.is_empty() { format!("{}{restart}", self.run_words("Switched on", "Switched off")) } else { format!("Not in place yet: {}. Restart and scan again, or press Show for the reason.", not.join(", ")) }; }
                if let Some(f) = self.rows("STOCK").first().and_then(|r| r.first()).and_then(|s| catalog::feature(s)) { self.status = format!("{}: that is how Windows comes, so there is nothing to go back to.", f.title); }
                if let Some(h) = self.held_words() { self.status.push_str("  "); self.status.push_str(&h); }
                crate::native::file_types_changed();
                if quick { self.settle(); self.apply_hardware_rules(); }
                else { self.sticky = Some(self.status.clone()); self.start_scan(ctx, true, true); }
            }
            "File types" => { crate::native::file_types_changed(); self.sticky = self.result_line(); self.start_scan(ctx, true, true); }
            "Match plan" => { self.status = "Match mode: choose what to close and stop.".into(); self.open_match_dialog(); }
            "Process close" | "Match mode" => { self.sticky = self.result_line(); self.run_engine(ctx, "Process list", "-ProcList", true, true); }
            "Match restore" => {
                let rec: Vec<Vec<String>> = self.rows("REC").iter().filter(|r| r.len() >= 5).take(10).cloned().collect();
                if !rec.is_empty() {
                    let lines: Vec<String> = rec.iter().map(|f| format!("{}   {}, {}, for {} s", f[0], f[2], f[3], f[4])).collect();
                    self.dialog = Some(Dialog::Info { title: "While match mode was on".into(), text: format!("In the background:\n\n{}\n\nThe same list is in the output.", lines.join("\n")) });
                }
                self.run_engine(ctx, "Process list", "-ProcList", true, true);
            }
            "Process list" => { let s = self.rows("PROCSUM").last().cloned().unwrap_or_default(); if s.len() >= 5 { self.status = format!("{} processes: {} Windows, {} service hosts, {} from {} programs.", s[0], s[1], s[2], s[3], s[4]); } }
            "Lab state" | "Update info" | "Hardware read-out" => self.status = "Ready.".into(),
            "BIOS read-out" => self.bios_finished(),
            "System check" => {
                if self.args_last.contains("-Report") && !self.checks.is_empty() { self.save_checks(); } else { self.checks_when = crate::home::stamp(); }
                let n = self.checks.iter().filter(|c| c.0 == "WARN" || c.0 == "FAIL").count();
                self.status = if n == 0 { "PC check finished: nothing needs attention.".into() } else { format!("PC check finished: {n} thing{} to look at.", if n == 1 { "" } else { "s" }) };
            }
            m if m.starts_with("Lab: ") => self.lab_finished(ctx),
            m => { self.tools_finished(ctx, m); }
        }
    }


    /// What was asked for but did not read back that way.
    fn not_taken(&self) -> Vec<&'static str> {
        let held: Vec<&String> = self.rows("HELD").iter().chain(self.rows("STOCK")).filter_map(|r| r.first()).collect();
        self.run_switches.iter().filter_map(|s| {
            let (sw, want) = match s.strip_prefix('-') { Some(o) => (o, "1"), None => (s.as_str(), "0") };
            let f = catalog::feature(sw)?;
            (self.detected.get(f.sw).map(|d| d == want).unwrap_or(false) && !held.iter().any(|h| h.as_str() == f.sw)).then_some(f.title)
        }).collect()
    }
    /// "Switched on: Mouse acceleration off."
    fn run_words(&self, on_word: &str, off_word: &str) -> String {
        let title = |s: &str| catalog::feature(s).map(|f| f.title).unwrap_or("").to_owned();
        let (off, on): (Vec<&String>, Vec<&String>) = self.run_switches.iter().partition(|s| s.starts_with('-'));
        let mut out = Vec::new();
        if !on.is_empty() { out.push(format!("{on_word}: {}.", on.iter().map(|s| title(s)).collect::<Vec<_>>().join(", "))); }
        if !off.is_empty() { out.push(format!("{off_word}: {}.", off.iter().map(|s| title(&s[1..])).collect::<Vec<_>>().join(", "))); }
        out.join("  ")
    }
    fn held_words(&self) -> Option<String> {
        let title = |s: &str| catalog::feature(s).map(|f| f.title);
        let r = self.rows("HELD").iter().find(|r| r.len() >= 2 && self.applied(&r[0]))?;
        let by: Vec<&str> = r[1].split(',').filter_map(title).collect();
        Some(format!("{} still shows as on, because {} sets the same thing.", title(&r[0])?, crate::home::join_words(&by)))
    }

    pub fn ask_apply(&mut self) {
        self.save_settings();
        let (on, going) = (self.ticked(), self.going());
        let n = on.len() + going.len();
        if n == 0 { self.status = "No changes to apply. Flip a switch, open Profile, or press Recommend for my PC on Home.".into(); return; }
        let mut text = format!("{n} change{}. Everything else stays as it is and isn't run again.\n\nRegistry, service, power, network and device changes can be undone from Home > Restore.{}", if n == 1 { "" } else { "s" },
            if self.on("KeepApps") && !self.applied("KeepApps") { " Apps from the bloat list have to be reinstalled from the Store." } else { "" });
        if on.iter().chain(going.iter()).any(|f| f.is_part()) { text.push_str("\n\nChanging parts of Windows can take several minutes: Windows does it one at a time. Leave the app open."); }
        if on.iter().any(|f| f.is_swap()) { text.push_str("\n\nThe new programs are downloaded from their makers through winget, so stay online."); }
        if going.iter().any(|f| f.is_part() || f.is_swap()) { text.push_str("\n\nWhat goes back in is downloaded from Microsoft, so stay online."); }
        let (gone, rest): (Vec<&Feature>, Vec<&Feature>) = on.iter().copied().partition(|f| f.is_part() || f.sw == "RemoveEdge");
        let (swapped, rest): (Vec<&Feature>, Vec<&Feature>) = rest.into_iter().partition(|f| f.is_swap());
        let (back, off): (Vec<&Feature>, Vec<&Feature>) = going.iter().copied().partition(|f| f.is_part());
        for (head, list) in [("Switch on", rest), ("Switch off", off), ("Swap", swapped), ("Remove from Windows", gone), ("Put back into Windows", back)] { if !list.is_empty() { text.push_str(&format!("\n\n{head} ({}): {}.", list.len(), list.iter().map(|f| f.title).collect::<Vec<_>>().join(", "))); } }
        if on.iter().any(|f| f.sw == "RemoveDefender") { text = format!("Defender antivirus is set to OFF.\n\n{text}"); }
        self.dialog = Some(Dialog::Confirm { title: "Apply".into(), text, yes: "Apply".into(), no: "Cancel".into(), danger: false, then: Pending::Apply });
    }

    pub fn confirmed(&mut self, ctx: &egui::Context, then: Pending) {
        match then {
            Pending::Apply => {
                self.needs_restart = self.restart_count() > 0;
                self.run_switches = self.ticked().iter().map(|f| f.sw.to_owned()).chain(self.going().iter().map(|f| format!("-{}", f.sw))).collect();
                let args = format!("{} -Benchmark", self.build_args());
                self.run_engine(ctx, "Apply", &args, false, false);
            }
            Pending::RevertAll => {
                let sel: Vec<&str> = FEATURES.iter().filter(|f| !f.is_part() && !f.is_swap() && !self.hidden(f) && self.applied(f.sw) && self.can_go(f)).map(|f| f.sw).collect();
                if sel.is_empty() { self.status = "Nothing is marked as applied. Scan first.".into(); return; }
                self.needs_restart = sel.iter().any(|s| catalog::RESTART.contains(s));
                self.run_switches = sel.iter().map(|s| s.to_string()).collect();
                self.run_engine(ctx, "Revert", &format!("-RevertTweaks '{}'", sel.join(",")), false, false);
            }
            Pending::RestartWindows => { self.save_settings(); crate::native::restart_windows(); ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
            Pending::One(sw) => self.run_one(ctx, sw),
            Pending::KeepTicked(_) => {}
            Pending::Engine(mode, args) => { if mode == "Undo" {
                    let pick = args.split("-UndoFile").nth(1).map(|s| s.trim().trim_matches(['\'', '"']).to_owned()).unwrap_or_default();
                    let run = if pick.is_empty() { self.runs.first() } else { self.runs.iter().find(|r| r.file == pick) };
                    self.needs_restart = run.map(|r| r.needs_restart()).unwrap_or_else(crate::home::last_run_needs_restart);
                    self.undo_pick = pick;
                }
                if mode.starts_with("Lab: ") { self.run_lab(ctx, &mode, &args); } else { self.run_engine(ctx, &mode, &args, false, false); } }
        }
    }
    pub fn declined(&mut self, then: Pending) {
        if let Pending::KeepTicked(sw) = then { self.sel.insert(sw, false); self.save_settings(); }
    }

    pub fn preview(&mut self, ctx: &egui::Context) {
        let args = format!("{} -DryRun", self.build_args());
        self.run_engine(ctx, "Preview", &args, false, false);
    }

    pub fn apply_profile(&mut self, name: &str, page: Option<&str>) {
        let mut held: Vec<&str> = Vec::new();
        let used: Vec<&'static str> = self.part_holds().into_iter().map(|h| h.0).collect();
        for f in FEATURES {
            if let Some(p) = page { if f.page != p { continue; } }
            let plain = !f.danger && f.confirm.is_empty() && f.sw != "XboxAchievements" && !f.sw.starts_with("Install") && !f.is_swap() && f.group.is_empty();
            let mut v = match name {
                "Competitive" => f.rec,
                "Lowest process count" => (f.rec || catalog::LOW_COUNT.contains(&f.sw)) && !f.danger,
                "Lightest Windows" => (f.rec || catalog::LOW_COUNT.contains(&f.sw) || f.is_part() && f.confirm.is_empty() || f.sw == "RemoveEdge") && !f.danger,
                "Light touch" => f.light,
                "Everything safe" => !f.hardware && plain,
                "Select all" => plain,
                _ => false,
            };
            if self.hidden(f) { v = false; }
            if v && matches!(name, "Competitive" | "Lowest process count" | "Lightest Windows") && self.wanted_here(f).1.is_some() { v = false; held.push(f.title); }
            if v && used.contains(&f.sw) { v = false; held.push(f.title); }
            if v && f.is_part() && self.detected.get(f.sw).map(|d| d == "1").unwrap_or(false) { v = false; }
            if page.is_some() && !self.shown(f) { continue; }
            if f.sw == "NoWifi" && self.network() == "wifi" { v = false; }
            self.off.remove(f.sw);
            self.sel.insert(f.sw, v && !self.applied(f.sw));
        }
        self.save_settings();
        self.status = match page {
            None => if name == "None" { "Everything cleared.".into() } else { format!("Profile: {name}{}", if held.is_empty() { String::new() } else { format!(". Left off for this PC: {}", held.join(", ")) }) },
            Some(p) => format!("{p}: {}{}", if name == "None" { "cleared".to_owned() } else { format!("{} ticked", name.to_lowercase()) },
                if name == "Select all" { if held.is_empty() { " (anything with a warning, DNS and browser installs are never auto-ticked)".to_owned() } else { format!(". Left alone because this PC uses them: {}", held.join(", ")) } } else { String::new() }),
        };
    }

    fn hw_ram(&self) -> f64 { self.hw.get("ram").and_then(|v| v.parse().ok()).unwrap_or(0.0) }

    pub fn wanted_here(&self, f: &Feature) -> (bool, Option<String>) {
        let laptop = self.hw_is("laptop");
        let handheld = self.hw_is("handheld");
        let dual = self.hw_is("dualccd") || self.steer_cpu();
        let hdd = self.hw_is("hdd");
        let wired = self.network() == "wired";
        let ram = self.hw_ram();
        let low_mem = (ram > 0.0 && ram < 15.0) || hdd;
        let no = |why: &str| (false, Some(why.to_owned()));
        match f.sw {
            "NoGameBar" if handheld => no("handheld: the Xbox button and Xbox mode need Game Bar"),
            "NoHibernate" if handheld => no("handheld: sleep drains the battery, hibernate does not"),
            "NoHibernate" if laptop => no("laptop: saves your work when the battery runs out"),
            "NoBackgroundApps" if handheld => no("handheld: the maker's app works in the background"),
            "NoVendorBloat" if handheld => no("handheld: keeps the maker's control app installable"),
            "UsbLpm" if handheld => no("handheld: costs battery"),
            "KeepPowerPlan" if handheld => no("handheld: the maker's app owns the power mode"),
            "KeepPowerPlan" if laptop => no("laptop: keeps your own power plan for battery life"),
            "KeepPowerPlan" if dual => no("dual-CCD Ryzen has to stay on Balanced"),
            "KeepPowerPlan" if self.hw_is("plancustom") => no(&format!("you run a plan of your own ({}): it would be replaced", self.hw_text("planname"))),
            "Reg_powerthrottle" if laptop && f.rec => no("laptop: costs battery"),
            "NoGameBar" if dual => no("dual-CCD Ryzen: Windows uses Game Bar to park the non-V-Cache cores"),
            "X3dSteering" => (dual, None),
            "NoSysMain" | "NoMemoryCompression" | "Reg_prefetch" if low_mem => no(if hdd { "Windows is on a hard disk, where this helps" } else { "under 16 GB of RAM, where this helps" }),
            "NicTweaks" if !wired => no("no wired network adapter in use"),
            "WifiMaxPerf" if self.network() != "wifi" => no("this PC is not on Wi-Fi"),
            "NoWifi" if self.network() == "wifi" => (false, None),
            _ => (f.rec, None),
        }
    }

    pub fn recommend(&mut self) {
        self.off.clear();
        let (mut apply, mut already, mut held) = (Vec::new(), Vec::new(), Vec::new());
        for f in FEATURES {
            if self.hidden(f) { self.sel.insert(f.sw, false); continue; }
            let (want, why) = self.wanted_here(f);
            let applied = self.detected.get(f.sw).map(|d| d == "1").unwrap_or(false);
            if let (Some(w), true) = (why, f.rec) { held.push((f.sw, w)); }
            if want && applied { already.push(f.sw); } else if want { apply.push(f.sw); }
            self.sel.insert(f.sw, want && !applied);
        }
        for sw in apply.clone() {
            let f = catalog::feature(sw).unwrap();
            if f.parent.is_empty() || self.on(f.parent) { continue; }
            if let Some(p) = catalog::feature(f.parent) {
                if self.hidden(p) { continue; }
                self.sel.insert(p.sw, true);
                already.retain(|x| *x != p.sw);
                if !apply.contains(&p.sw) { apply.push(p.sw); }
            }
        }
        let order = |sw: &&'static str| FEATURES.iter().position(|f| f.sw == *sw).unwrap_or(0);
        apply.sort_by_key(order); already.sort_by_key(order);
        self.save_settings();
        self.status = format!("Recommended for this PC: {} ticked to apply, {} already applied{}.", apply.len(), already.len(),
            if held.is_empty() { String::new() } else { format!(", {} held back for this hardware", held.len()) });
        let ram = self.hw_ram();
        let hw = format!("{}  \u{b7}  {} GB RAM  \u{b7}  {}  \u{b7}  {}{}", sys::short_cpu(&self.cpu),
            if ram > 0.0 { format!("{ram:.0}") } else { self.ram_gb.to_string() },
            if self.hw_is("handheld") { self.hw.get("handheldname").map(|n| format!("handheld ({n})")).unwrap_or_else(|| "handheld".into()) }
            else if self.hw_is("laptop") { "laptop".into() } else { "desktop".into() },
            match self.network() { "wired" => "wired", "wifi" => "Wi-Fi", _ => "no network" },
            if self.hw_is("hdd") { "  \u{b7}  hard-disk system drive" } else if self.hw_is("igpu") { "  \u{b7}  integrated graphics" } else { "" });
        self.dialog = Some(Dialog::Recommend { hw, apply, already, held });
    }

    /// "Put back" for a part this app removed, "Install" for one Windows can still supply, nothing for one it never had.
    pub fn part_link(&self, f: &Feature) -> Option<&'static str> {
        if self.rows("PARTMARK").iter().any(|r| r.first().map(|s| s == f.sw).unwrap_or(false)) { return Some("Put back"); }
        const CAN_ADD: &[&str] = &["xboxapp", "gamingservices", "xboxid", "xboxtcui", "photos", "players", "paint", "notepad", "snip", "terminal", "calc", "codecs", "hevc", "store", "openssh", "wmic", "helloface", "handwriting", "ocr", "speech", "tts", "pdfprinter", "netfx3"];
        match f.sw.trim_start_matches("Part_") { "xboxsvc" => Some("Switch on"), id if CAN_ADD.contains(&id) => Some("Install"), _ => None }
    }

    fn keep_bloat_arg(&self) -> Option<String> {
        let names: Vec<&str> = crate::home::BLOAT_APPS.iter().filter(|a| self.keep_apps.contains(a.0)).flat_map(|a| a.1.iter().copied()).collect();
        if names.is_empty() { None } else { Some(format!("-KeepBloat '{}'", names.join(","))) }
    }
    pub fn set_keep_apps(&mut self, ctx: &egui::Context, list: HashSet<String>) {
        if list == self.keep_apps { return; }
        self.keep_apps = list;
        self.save_settings();
        if !self.busy() { self.start_scan(ctx, false, true); }
        let text: String = match self.keep_apps.len() { 0 => "Every app on the list goes when Remove bloat apps is applied.".into(), 1 => "1 app stays when Remove bloat apps is applied.".into(), n => format!("{n} apps stay when Remove bloat apps is applied.") };
        self.status = text.clone(); self.sticky = Some(text);
    }

    pub fn tick_group(&mut self, group: usize, on: bool) {
        let Some(g) = catalog::GROUPS.get(group) else { return };
        let used: Vec<&'static str> = self.part_holds().into_iter().map(|h| h.0).collect();
        let (mut n, mut left) = (0, Vec::new());
        for sw in g.2 {
            let Some(f) = catalog::feature(sw) else { continue };
            if self.hidden(f) || !self.shown(f) { continue; }
            if !on { self.sel.insert(f.sw, false); for c in FEATURES.iter().filter(|c| c.parent == f.sw) { self.sel.insert(c.sw, false); } continue; }
            if (f.is_part() || f.is_swap()) && self.detected.get(f.sw).map(|d| d == "1").unwrap_or(false) { continue; }
            if f.danger || !f.confirm.is_empty() || used.contains(&f.sw) { left.push(f.title); continue; }
            self.sel.insert(f.sw, true); n += 1;
        }
        self.save_settings();
        self.status = if on { format!("{n} ticked{}", if left.is_empty() { ".".to_owned() } else { format!(". Left for you to decide: {}.", left.join(", ")) }) } else { "Group cleared.".into() };
    }

    pub fn part_holds(&self) -> Vec<(&'static str, String)> { self.rows("PARTHOLD").iter().filter(|r| r.len() >= 2).filter_map(|r| catalog::feature(&r[0]).map(|f| (f.sw, r[1].clone()))).collect() }

    pub fn apply_hardware_rules(&mut self) {
        self.notes.clear();
        if self.network() == "wifi" { self.sel.insert("NoWifi", false); self.notes.insert("NoWifi", ("YOU ARE ON WI-FI".into(), theme::WARN)); }
        if self.ever_scanned && self.network() != "wired" { self.notes.insert("NicTweaks", ("NO WIRED ADAPTER".into(), theme::FAINT)); }
        if self.ram_gb > 0 && self.ram_gb < 15 {
            for sw in ["NoSysMain", "NoMemoryCompression"] { self.notes.insert(sw, ("KEPT: UNDER 16 GB".into(), theme::WARN)); }
        }
        if self.hw_is("handheld") {
            for (sw, why) in [("NoGameBar", "HANDHELD: XBOX BUTTON AND XBOX MODE NEED GAME BAR"), ("NoHibernate", "HANDHELD: HIBERNATE IS THE ZERO-DRAIN PAUSE"),
                ("NoBackgroundApps", "HANDHELD: THE MAKER'S APP RUNS IN THE BACKGROUND"), ("NoVendorBloat", "HANDHELD: KEEPS THE MAKER'S APP INSTALLABLE"),
                ("NoTouchKeyboard", "HANDHELD: THE TOUCH SCREEN NEEDS IT"), ("NoBluetooth", "HANDHELD: CONTROLLERS AND EARBUDS"),
                ("UsbLpm", "HANDHELD: COSTS BATTERY"), ("KeepPowerPlan", "HANDHELD: THE MAKER'S APP OWNS THE POWER MODE")] {
                self.notes.insert(sw, (why.into(), theme::WARN));
            }
        } else if self.hw_is("laptop") {
            self.notes.insert("NoHibernate", ("LAPTOP: SAVES YOUR WORK ON LOW BATTERY".into(), theme::WARN));
        }
        for (sw, why) in self.part_holds() { self.notes.insert(sw, (format!("STAYS: {}", why.to_uppercase()), theme::WARN)); }
        if self.hw_is("igpu") { self.notes.insert("AmdUlps", ("INTEGRATED GRAPHICS: NOTHING FOR IT TO DO".into(), theme::FAINT)); }
        if self.steer_cpu() {
            self.notes.insert("NoGameBar", ("SKIPPED: DUAL-CCD RYZEN NEEDS GAME BAR".into(), theme::WARN));
            self.notes.insert("KeepPowerPlan", ("BLOCKED: DUAL-CCD RYZEN STAYS ON BALANCED".into(), theme::WARN));
        } else if self.hw_is("plancustom") {
            let name = self.hw_text("planname").to_uppercase();
            self.notes.insert("KeepPowerPlan", (format!("REPLACES YOUR OWN PLAN ({name})"), theme::WARN));
        } else if self.cpu_class == "x3d-single" {
            self.notes.insert("KeepPowerPlan", ("SAFE ON SINGLE-CCD X3D".into(), theme::ACCENT_TEXT));
        }
    }


    fn settings_file() -> std::path::PathBuf { sys::data_dir().join("app-settings.txt") }

    fn load_settings(&mut self) {
        let Ok(text) = std::fs::read_to_string(Self::settings_file()) else { return };
        for line in text.lines() {
            let line = line.trim_start_matches('\u{feff}');
            if let Some(v) = line.strip_prefix("@seen=") { self.seen = v.trim().to_owned(); }
            else if let Some(v) = line.strip_prefix("@updates=") { self.updates_at_start = v.trim() != "0"; }
            else if let Some(v) = line.strip_prefix("@intro=") { self.intro_setting = v.trim() != "0"; }
            else if let Some(v) = line.strip_prefix("@window2=") { let n: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect(); if n.len() >= 5 { self.win_rect = Some([n[0], n[1], n[2], n[3]]); self.win_max = n[4] >= 1.0; } }
            else if let Some(v) = line.strip_prefix("@labkeep=") { self.lab_keep = v.split(';').filter(|s| !s.is_empty()).map(String::from).collect(); }
            else if let Some(v) = line.strip_prefix("@keepapps=") { self.keep_apps = v.split(';').map(|s| s.trim().to_owned()).filter(|s| crate::home::BLOAT_APPS.iter().any(|a| a.0 == s)).collect(); }
            else if let Some(v) = line.strip_prefix("@matchclose=") { self.match_close = v.split(';').filter(|s| !s.is_empty()).map(String::from).collect(); }
            else if let Some(v) = line.strip_prefix("@matchextra=") { self.match_extra = v.split(';').filter(|s| !s.is_empty()).map(String::from).collect(); }
            else if line == "@matchrec=1" { self.match_rec = true; }
            else if let Some(v) = line.strip_prefix("@gpu=") { let v = v.trim(); if v == "nvidia" || v == "amd" { self.gpu_picked = v.to_owned(); self.gpu_vendor = v.to_owned(); } }
            else if let Some(v) = line.strip_prefix("@page=") { if let Some((s, t)) = catalog::locate(v.trim()) { self.section = s; self.tabs[s] = t; } }
            else if let Some(v) = line.strip_prefix("@window=") {
                let n: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                if n.len() >= 4 && n[2] >= 900.0 && n[3] >= 600.0 { self.window = Some([n[2], n[3]]); }
                self.other_settings.push(line.to_owned());
            }
            else if line.starts_with('@') { self.other_settings.push(line.to_owned()); }
            else if let Some((k, v)) = line.split_once('=') {
                if let Some(f) = catalog::feature(k.trim()) { if !self.hidden(f) { self.sel.insert(f.sw, v.trim() == "1"); } }
            }
        }
        self.status = "Ready.".into();
    }

    pub fn save_settings(&self) {
        let mut lines: Vec<String> = FEATURES.iter().map(|f| format!("{}={}", f.sw, if self.on(f.sw) { 1 } else { 0 })).collect();
        lines.extend(self.other_settings.iter().cloned());
        let tab = &catalog::SECTIONS[self.section].tabs[self.tabs[self.section]];
        lines.push(format!("@page={}", tab.name));
        lines.push(format!("@seen={VERSION}"));
        lines.push(format!("@updates={}", if self.updates_at_start { 1 } else { 0 }));
        if !self.intro_setting { lines.push("@intro=0".into()); }
        if let Some(r) = self.win_rect { lines.push(format!("@window2={:.0},{:.0},{:.0},{:.0},{}", r[0], r[1], r[2], r[3], if self.win_max { 1 } else { 0 })); }
        let join = |s: &HashSet<String>| { let mut v: Vec<&str> = s.iter().map(|x| x.as_str()).collect(); v.sort(); v.join(";") };
        if !self.lab_keep.is_empty() { lines.push(format!("@labkeep={}", join(&self.lab_keep))); }
        if !self.keep_apps.is_empty() { lines.push(format!("@keepapps={}", join(&self.keep_apps))); }
        if !self.match_close.is_empty() { lines.push(format!("@matchclose={}", join(&self.match_close))); }
        if !self.match_extra.is_empty() { lines.push(format!("@matchextra={}", join(&self.match_extra))); }
        if self.match_rec { lines.push("@matchrec=1".into()); }
        // before the ticks in the file, because which card it is decides which ticks count
        if !self.gpu_picked.is_empty() { lines.insert(0, format!("@gpu={}", self.gpu_picked)); }
        let _ = std::fs::create_dir_all(sys::data_dir());
        let _ = sys::write_whole(&Self::settings_file(), &(lines.join("\r\n") + "\r\n"));
    }

    pub fn go(&mut self, section: usize, tab: usize) {
        self.search.clear();
        self.section = section; self.tabs[section] = tab;
        self.save_settings();
    }
    pub fn tab(&self) -> &'static catalog::Tab { &catalog::SECTIONS[self.section].tabs[self.tabs[self.section]] }
}

fn parse_changes(text: &str) -> HashMap<String, Vec<String>> {
    let mut map = HashMap::new();
    let mut key: Option<String> = None;
    let mut lines: Vec<String> = Vec::new();
    for line in text.lines() {
        let line = line.trim_end();
        if line.starts_with('[') && line.ends_with(']') {
            if let Some(k) = key.take() { map.insert(k, std::mem::take(&mut lines)); }
            key = Some(line[1..line.len() - 1].to_lowercase());
        } else if !line.is_empty() { lines.push(line.to_owned()); }
    }
    if let Some(k) = key { map.insert(k, lines); }
    map
}

impl Drop for App {
    fn drop(&mut self) { self.web = None; omlink::stop(); }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        std::env::set_var("EVENTHORIZON_DATA", std::env::temp_dir().join("eh-test"));
        let mut a = App::new(&eframe::CreationContext::_new_kittest(egui::Context::default()));
        for f in FEATURES { a.sel.insert(f.sw, false); a.detected.insert(f.sw, "0".into()); }
        a.off.clear();
        a.hw.insert("wired".into(), "1".into());
        a.ever_scanned = true;
        a
    }

    /// Every option on its own, both ways. EH_ARGS_OUT writes the lines down for the engine tests.
    #[test]
    fn one_at_a_time() {
        let mut out = String::new();
        for f in FEATURES {
            let mut a = app();
            a.gpu_vendor = if f.vendor.is_empty() { "nvidia".into() } else { f.vendor.into() };
            if a.hidden(f) { continue; }
            // something else is flipped both ways and has to stay out of it
            let other = if f.sw == "DarkMode" { "TaskbarLeft" } else { "DarkMode" };
            let gone = if f.sw == "LongPaths" { "ShowSeconds" } else { "LongPaths" };
            a.sel.insert(catalog::feature(other).unwrap().sw, true);
            a.detected.insert(catalog::feature(gone).unwrap().sw, "1".into());
            a.off.insert(catalog::feature(gone).unwrap().sw);
            assert!(a.one_word(f).is_some(), "{}", f.sw);
            let on = a.one_args(&[(f.sw, true)]);
            assert_eq!(a.run_switches.last().map(|s| s.as_str()).filter(|_| f.parent.is_empty()).unwrap_or(f.sw), f.sw);
            assert!(!on.contains(other) && !on.contains("SwitchOff"), "{}: {on}", f.sw);
            assert!(a.on(other) && a.off.contains(gone), "{}: the rest was lost", f.sw);
            a.detected.insert(f.sw, "1".into());
            if let Some(p) = catalog::feature(f.parent) { a.detected.insert(p.sw, "1".into()); }
            let off = if a.can_go(f) {
                let off = a.one_args(&[(f.sw, false)]);
                assert_eq!(a.run_switches, vec![format!("-{}", f.sw)]);
                assert!(off.contains(&format!("-SwitchOff '{}'", f.sw)) && !off.contains(&format!("-{other}")), "{}: {off}", f.sw);
                assert!(off.contains("-StillOn '") && off.contains(gone), "{}: {off}", f.sw);
                off
            } else { assert!(a.one_word(f).is_none() || f.is_part(), "{}", f.sw); String::new() };
            out.push_str(&format!("{}\t{on}\t{off}\n", f.sw));
        }
        if let Ok(p) = std::env::var("EH_ARGS_OUT") { std::fs::write(p, out).unwrap(); }
    }

    #[test]
    fn rivals_and_families() {
        let mut a = app();
        a.sel.insert("DnsCloudflare", true);
        let s = a.one_args(&[("DnsGoogle", true)]);
        assert!(s.contains("-DnsProvider google") && !a.on("DnsCloudflare"));
        let s = a.one_args(&[("DnsGoogle", true), ("DnsQuad9", true)]);
        assert!(s.contains("quad9") && !s.contains("google"), "{s}");
        // a sub-option brings its parent along only when that is not in place yet
        let s = a.one_args(&[("NoIndexing", true)]);
        assert!(s.contains("-LeanServices") && s.contains("-NoIndexing") && s.contains("-NoSysMain:$false"), "{s}");
        a.detected.insert("LeanServices", "1".into());
        let s = a.one_args(&[("NoIndexing", true)]);
        assert!(!s.contains("-LeanServices") && s.contains("-NoIndexing"), "{s}");
        // the achievements switch is remembered when telemetry is run later
        a.detected.insert("XboxAchievements", "1".into());
        assert!(a.one_args(&[("KeepTelemetry", true)]).contains("-XboxAchievements"));
        assert!(!a.one_args(&[("SnappyUI", true)]).contains("-XboxAchievements"));
    }
}
