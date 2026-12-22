//! Runs that can still be taken back: every Apply, Revert or service switch leaves an undo journal, and this reads them:
//! when it was, what it changed in plain words, and which switches it came from.
use crate::app::{App, Dialog, Pending};
use crate::catalog;
use crate::theme::{self, Kind as Btn, *};
use crate::sys;
use eframe::egui::{Align2, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2};
use serde_json::Value;

/// Which switches each journal belongs to: "undo-....json|Apply|NoMPO,MsiMode", newest last.
const KNOWN: &str = "undo-switches.txt";

#[derive(Clone, Default, Debug)]
pub struct Run { pub file: String, pub when: String, pub mode: String, pub switches: Vec<String>, pub changes: usize, pub kinds: String, pub lines: Vec<String> }

/// "undo-20261217-075951-414-4649.json" -> "17 Dec 2026, 07:59"
pub fn journal_when(name: &str) -> Option<String> {
    let b = name.strip_prefix("undo-")?;
    if !b.is_ascii() || b.len() < 15 || !b[..8].bytes().all(|c| c.is_ascii_digit()) || b.as_bytes()[8] != b'-' || !b[9..13].bytes().all(|c| c.is_ascii_digit()) { return None; }
    let (y, m, d, h, mi) = (&b[0..4], b[4..6].parse::<usize>().ok()?, b[6..8].parse::<u32>().ok()?, &b[9..11], &b[11..13]);
    if !(1..=12).contains(&m) { return None; }
    Some(format!("{d} {} {y}, {h}:{mi}", sys::MONTHS[m - 1]))
}

/// Only names the engine writes itself are ever handed back to it.
pub fn is_journal(name: &str) -> bool {
    name.strip_prefix("undo-").and_then(|r| r.strip_suffix(".json")).map(|m| !m.is_empty() && m.bytes().all(|c| c.is_ascii_digit() || c == b'-')).unwrap_or(false)
}

fn text(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().map(text).collect::<Vec<_>>().join(" "),
        other => other.to_string(),
    }
}
fn short(s: &str, max: usize) -> String { if s.chars().count() > max { format!("{}...", s.chars().take(max).collect::<String>()) } else { s.to_owned() } }

/// The app's own notes about what it did sit in the registry too; they are undone with the rest but say nothing to a reader.
fn own_note(e: &Value) -> bool { text(&e["path"]).to_lowercase().contains("\\software\\eventhorizon") }

/// The name of a power plan, from its id; empty when that plan is gone.
fn plan_name(id: &str) -> String {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') { return String::new(); }
    let raw = crate::reg::get_str(crate::reg::Hive::Machine, &format!(r"SYSTEM\CurrentControlSet\Control\Power\User\PowerSchemes\{id}"), "FriendlyName").unwrap_or_default();
    if raw.starts_with('@') { raw.rsplit(',').next().unwrap_or("").trim().to_owned() } else { raw.trim().to_owned() }   // "@%SystemRoot%\...powrprof.dll,-15,Balanced"
}

/// One journal entry in words: what it was before, and what it was set to when the journal says so (2.2 and later).
fn describe(e: &Value) -> (&'static str, String) {
    let g = |k: &str| text(&e[k]);
    let val = |v: String| if v.is_empty() { "empty".to_owned() } else { short(&v, 40) };
    match g("kind").as_str() {
        "reg" => {
            let path = g("path").replace("HKEY_LOCAL_MACHINE", "HKLM").replace("HKEY_CURRENT_USER", "HKCU").replace("Registry::", "");
            let name = g("name"); let name = if name.is_empty() { "(default)".to_owned() } else { name };
            let was = if e["hadValue"] == Value::Bool(true) { format!("was {}", val(g("oldValue"))) } else { "was not set".into() };
            let now = match e.get("newValue") { None => String::new(), Some(Value::Null) => ", now removed".to_owned(), Some(v) => format!(", now {}", val(text(v))) };
            ("registry value", format!("{name}: {was}{now}\n      {path}"))
        }
        "regkey" => ("registry value", format!("a key that was not there before\n      {}", g("path"))),
        "svc" => ("service", format!("{}: was {}", g("name"), match g("oldStart").as_str() { "0" | "1" => "starting with Windows".into(), "2" => "automatic".into(), "3" => "starting when needed".to_owned(), "4" => "switched off".into(), o => format!("start type {o}") })),
        "power" => ("power setting", match plan_name(&g("scheme")) { n if n.is_empty() => "another power plan was active".into(), n => format!("the power plan \u{201c}{n}\u{201d} was active") }),
        "pwrval" => ("power setting", format!("{}: was {} ({})", g("setting"), g("oldValue"), if g("mode") == "DC" { "on battery" } else { "plugged in" })),
        "nic" => ("network setting", format!("{}: {} was {}", g("adapter"), g("keyword").trim_start_matches('*'), val(g("oldValue")))),
        "dns" => ("network setting", format!("DNS on {}: was {}", g("adapter"), if g("oldStatic").trim().is_empty() { "automatic".into() } else { g("oldStatic") })),
        "devpower" => ("device setting", format!("power saving was on: {}", short(&g("instance"), 60))),
        "task" => ("scheduled task", format!("{}: was switched on", g("name"))),
        "task-disable" => ("scheduled task", format!("{}: was switched off", g("name"))),
        "mmagent" => ("memory setting", if g("feature") == "PageCombining" { "page combining was on".into() } else { "memory compression was on".into() }),
        "fsutil" => ("drive setting", format!("{}: was {}", g("setting"), g("oldValue"))),
        other => ("other change", other.to_owned()),
    }
}

/// (number of changes, "12 registry values, 3 services", every change in words)
pub fn read_journal(json: &str) -> (usize, String, Vec<String>) {
    let Ok(v) = serde_json::from_str::<Value>(json.trim_start_matches('\u{feff}')) else { return (0, String::new(), Vec::new()) };
    let mut items: Vec<Value> = match v { Value::Array(a) => a, Value::Object(_) => vec![v], _ => Vec::new() };
    items.retain(|e| !own_note(e));
    let mut groups: Vec<(&'static str, Vec<String>)> = Vec::new();
    for e in &items { let (k, l) = describe(e); match groups.iter_mut().find(|g| g.0 == k) { Some(g) => g.1.push(l), None => groups.push((k, vec![l])) } }
    let kinds = groups.iter().map(|(k, l)| format!("{} {k}{}", l.len(), if l.len() == 1 { "" } else { "s" })).collect::<Vec<_>>().join(", ");
    let mut lines = Vec::new();
    for (k, l) in &groups { lines.push(format!("{}S", k.to_uppercase())); lines.extend(l.iter().map(|x| format!("  {x}"))); lines.push(String::new()); }
    (items.len(), kinds, lines)
}

fn known() -> Vec<(String, String, Vec<String>)> {
    std::fs::read_to_string(sys::data_dir().join(KNOWN)).map(|t| t.lines().filter_map(|l| { let f: Vec<&str> = l.trim().split('|').collect(); if f.len() >= 3 { Some((f[0].to_owned(), f[1].to_owned(), f[2].split(',').filter(|s| !s.is_empty()).map(String::from).collect())) } else { None } }).collect()).unwrap_or_default()
}

/// Remembers which switches a journal came from.
pub fn remember(journal: &str, mode: &str, switches: &[String]) {
    if !is_journal(journal) { return; }
    let mut all = known();
    all.retain(|k| k.0 != journal);
    all.push((journal.to_owned(), mode.to_owned(), switches.to_vec()));
    let from = all.len().saturating_sub(200);
    let _ = std::fs::create_dir_all(sys::data_dir());
    let _ = sys::write_whole(&sys::data_dir().join(KNOWN), &all[from..].iter().map(|k| format!("{}|{}|{}\r\n", k.0, k.1, k.2.join(","))).collect::<String>());
}

/// What a journal is known to have come from: ("Apply", its switches).
pub fn origin(journal: &str) -> Option<(String, Vec<String>)> { known().into_iter().rev().find(|k| k.0 == journal).map(|k| (k.1, k.2)) }

/// Runs that can still be undone, newest first.
pub fn read(max: usize) -> Vec<Run> {
    let Ok(dir) = std::fs::read_dir(sys::data_dir()) else { return Vec::new() };
    let mut names: Vec<String> = dir.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| is_journal(n)).collect();
    names.sort_by(|a, b| b.cmp(a));
    let from = known();
    names.into_iter().filter_map(|n| {
        let when = journal_when(&n)?;
        let (changes, kinds, lines) = read_journal(&std::fs::read_to_string(sys::data_dir().join(&n)).unwrap_or_default());
        let (mode, switches) = from.iter().rev().find(|k| k.0 == n).map(|k| (k.1.clone(), k.2.clone())).unwrap_or_default();
        Some(Run { file: n, when, mode, switches, changes, kinds, lines })
    }).take(max).collect()
}

impl Run {
    /// "Apply: Mouse settings, MSI mode and 4 more", or what kind of things it changed when the switches are not known.
    pub fn about(&self) -> String {
        let titles: Vec<&str> = self.switches.iter().filter_map(|s| catalog::feature(s)).map(|f| f.title).collect();
        if titles.is_empty() {
            // a service or two: their names say more than the count
            let names: Vec<&str> = self.lines.iter().filter(|l| l.starts_with("  ") && !l.starts_with("      ")).filter_map(|l| l.trim().split(": was").next()).collect();
            if self.kinds.ends_with("service") || self.kinds.ends_with("services") && !self.kinds.contains(',') { return format!("{}: {}{}", self.kinds, names.iter().take(6).cloned().collect::<Vec<_>>().join(", "), if names.len() > 6 { " and more" } else { "" }); }
            return self.kinds.clone();
        }
        let more = titles.len().saturating_sub(3);
        format!("{}{}", titles.iter().take(3).cloned().collect::<Vec<_>>().join(", "), if more > 0 { format!(" and {more} more") } else { String::new() })
    }
    pub fn needs_restart(&self) -> bool {
        if !self.switches.is_empty() { return self.switches.iter().any(|s| catalog::RESTART.contains(&s.as_str())); }
        self.lines.iter().any(|l| ["REGISTRY", "MEMORY", "SERVICE"].iter().any(|k| l.starts_with(k)))   // not known: better one restart too many
    }
}

impl App {
    /// Home > Restore: one row per run that can still be undone.
    pub fn runs_list(&mut self, ui: &mut Ui) {
        if self.runs.is_empty() {
            ui.label(eframe::egui::RichText::new("Runs that can be undone: none yet. Every Apply, Revert and service switch is listed here.").font(ui_font(12.0)).color(MUTED));
            return;
        }
        ui.label(eframe::egui::RichText::new("RUNS THAT CAN BE UNDONE").font(semi(10.0)).color(FAINT));
        let free = !self.busy();
        let (mut show, mut undo) = (None, None);
        for (i, r) in self.runs.iter().enumerate().take(if self.runs_all { usize::MAX } else { 6 }) {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 52.0), Sense::hover());
            if ui.is_rect_visible(rect) {
                let p = ui.painter().clone();
                p.rect_filled(rect, 8.0, if ui.rect_contains_pointer(rect) { CARD_HOT } else { CARD });
                p.rect_stroke(rect, 8.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
                let clip = p.with_clip_rect(Rect::from_min_max(rect.min, Pos2::new(rect.right() - 262.0, rect.bottom())));
                let head = format!("{}{}  \u{b7}  {} change{}", r.when, if r.mode.is_empty() { String::new() } else { format!("  \u{b7}  {}", r.mode) }, r.changes, if r.changes == 1 { "" } else { "s" });
                clip.text(Pos2::new(rect.left() + 16.0, rect.top() + 17.0), Align2::LEFT_CENTER, head, semi(13.0), TEXT);
                clip.text(Pos2::new(rect.left() + 16.0, rect.top() + 36.0), Align2::LEFT_CENTER, r.about(), ui_font(11.5), MUTED);
                for (k, label, x, w, on) in [(0, "What changed", rect.right() - 16.0 - 116.0 - 8.0 - 116.0, 116.0, r.changes > 0), (1, "Undo this run", rect.right() - 16.0 - 116.0, 116.0, free)] {
                    let br = Rect::from_min_size(Pos2::new(x, rect.center().y - 16.0), Vec2::new(w, 32.0));
                    let mut child = ui.new_child(UiBuilder::new().max_rect(br).id_salt(("run", i, k)));
                    if theme::button(&mut child, label, if k == 0 { Btn::Quiet } else { Btn::Plain }, on, w).clicked() { if k == 0 { show = Some(i); } else { undo = Some(i); } }
                }
            }
            ui.add_space(4.0);
        }
        if self.runs.len() > 6 && theme::button(ui, &if self.runs_all { "Show fewer".to_owned() } else { format!("Show all {}", self.runs.len()) }, Btn::Quiet, true, 0.0).clicked() { self.runs_all = !self.runs_all; }
        if let Some(i) = show { self.show_run(i); }
        if let Some(i) = undo { self.ask_undo_run(i); }
    }

    /// Everything one run changed, in words.
    pub fn show_run(&mut self, i: usize) {
        if let Some(r) = self.runs.get(i) {
            let titles: Vec<&str> = r.switches.iter().filter_map(|s| catalog::feature(s)).map(|f| f.title).collect();
            self.dialog = Some(Dialog::Info { title: format!("{}{}", r.when, if r.mode.is_empty() { String::new() } else { format!("  \u{b7}  {}", r.mode) }),
                text: format!("{}What this run changed. Undo puts each one back to what it was.\n\n{}", if titles.is_empty() { String::new() } else { format!("{}\n\n", titles.join(", ")) }, r.lines.join("\n").trim_end()) });
        }
    }

    fn ask_undo_run(&mut self, i: usize) {
        let Some(r) = self.runs.get(i).cloned() else { return };
        let older = if i == 0 { String::new() } else { format!("\n\n{i} later run{} can have changed the same settings. Those go back to what they were before this run as well.", if i == 1 { "" } else { "s" }) };
        self.dialog = Some(Dialog::Confirm { title: "Undo this run".into(), text: format!("Take back the run of {} ({})?\n\n{}.{older}\n\nRemoved apps and features are not reinstalled.", r.when, r.kinds, r.about()),
            yes: "Undo".into(), no: "Cancel".into(), danger: false, then: Pending::Engine("Undo".into(), format!("-Undo -UndoFile {}", crate::engine::q(&r.file))) });
    }
}

pub fn self_test() -> String {
    let mut bad: Vec<&str> = Vec::new();
    if journal_when("undo-20261217-075951-414-4649.json").as_deref() != Some("17 Dec 2026, 07:59") || journal_when("undo-latest.json").is_some() { bad.push("journal name"); }
    if !is_journal("undo-20261217-075951-414-4649.json") || is_journal("undone-20261217-075951-414-4649.json") || is_journal("undo-..\\x.json") || is_journal("undo-.json") { bad.push("journal filter"); }
    let j = "\u{feff}[{\"kind\":\"reg\",\"path\":\"HKCU:\\\\Control Panel\\\\Mouse\",\"name\":\"MouseSpeed\",\"hadValue\":true,\"oldValue\":\"1\"},{\"kind\":\"svc\",\"name\":\"DiagTrack\",\"oldStart\":2},{\"kind\":\"reg\",\"path\":\"HKLM:\\\\X\",\"name\":\"Y\",\"hadValue\":false,\"oldValue\":null}]";
    let (n, kinds, lines) = read_journal(j);
    let own = "[{\"kind\":\"reg\",\"path\":\"HKLM:\\\\SOFTWARE\\\\EventHorizon\\\\Services\",\"name\":\"ALG\",\"hadValue\":false},{\"kind\":\"svc\",\"name\":\"ALG\",\"oldStart\":3},{\"kind\":\"reg\",\"path\":\"HKCU:\\\\X\",\"name\":\"Y\",\"hadValue\":true,\"oldValue\":1,\"newValue\":0}]";
    let (on, _, ol) = read_journal(own);
    if on != 2 || !ol.iter().any(|l| l.contains("Y: was 1, now 0")) { bad.push("own notes and new values"); }
    if n != 3 || kinds != "2 registry values, 1 service" { bad.push("journal count"); }
    if !lines.iter().any(|l| l.contains("MouseSpeed: was 1")) || !lines.iter().any(|l| l.contains("DiagTrack: was automatic")) || !lines.iter().any(|l| l.contains("Y: was not set")) { bad.push("journal words"); }
    // Windows PowerShell writes a single entry as an object rather than a list
    if read_journal("{\"kind\":\"power\",\"scheme\":\"x\"}").0 != 1 || read_journal("not json").0 != 0 { bad.push("journal shapes"); }
    if bad.is_empty() { "undo journals: ok".into() } else { format!("undo journals FAILED: {}", bad.join(", ")) }
}
