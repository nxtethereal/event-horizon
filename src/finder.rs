//! The search box: one page with every tweak and every tool that matches, whichever tab it lives on.
use crate::app::App;
use crate::catalog::{self, Feature, FEATURES, SECTIONS};
use crate::pages::LAB;
use crate::theme::{self, Kind as Btn, *};
use crate::tools::CLEAN;
use eframe::egui::{Align2, CursorIcon, Pos2, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};

const PLACES: &[(&str, &str, &str, &str)] = &[
    ("Undo a run", "Take back the last run or any earlier one, and see what each changed.", "restore revert roll back journal history", "Restore"),
    ("Restore point", "Create a Windows restore point, or open System Restore.", "backup system restore", "Restore"),
    ("Repair Windows system files", "DISM and System File Checker, back to back.", "sfc scannow corrupt broken", "Restore"),
    ("Check for updates", "See whether a newer Event Horizon is out.", "version upgrade release download", "Restore"),
    ("Self-check and support report", "Test this install, or save the logs and settings in one zip.", "logs log folder bug help problem", "Restore"),
    ("PC check", "Game Mode, refresh rate, memory speed, Resizable BAR, driver age and the rest.", "report assessment rebar hags xmp expo", "PC check"),
    ("Crashes and hardware errors", "What the crash and hardware-error logs of the last 30 days say.", "bsod blue screen whea unstable reboot", "PC check"),
    ("Background load", "Ten seconds of what uses the processor while the PC idles.", "cpu usage idle", "PC check"),
    ("This PC's hardware", "Processor, memory timings, graphics, drives and a live CPU clock.", "specs ram timings voltage temperature vram", "My PC"),
    ("OpenMouse", "DPI, polling rate, lift-off distance, debounce and buttons, stored in the mouse.", "dpi sensitivity polling lod debounce razer logitech atk", "OpenMouse"),
    ("Polling test", "What the mouse really delivers, and what it is plugged into.", "hz 1000 4000 8000 report rate jitter", "Polling"),
    ("Latency budget", "Where the milliseconds go between hand and screen.", "input lag delay reflex fps cap vrr", "Latency"),
    ("Games", "Full-screen optimisations and the graphics card, per game.", "fso fullscreen valorant cs2 exe gpu preference", "Games"),
    ("Start-up programs", "Switch off what launches when you sign in.", "autostart boot launch sign-in", "Startup"),
    ("Processes", "Where the process count comes from, and closing a program.", "task manager ram count", "Processes"),
    ("Match mode", "Close programs and stop services until the next restart.", "game boost session tournament", "Processes"),
    ("Services", "Every running service, what it is for, and a switch for the ones that can go.", "background service disable bluetooth printer", "Services"),
    ("Strip Windows", "Take Xbox, Edge, built-in apps, old components and drivers out of Windows, one by one.", "remove debloat lighter msedge microsoft edge xbox gaming services store features capabilities uninstall", "Strip Windows"),
    ("Swap Windows apps", "VLC, qView and SumatraPDF in place of Media Player, Photos and the browser for PDFs.", "vlc media player video music photos viewer picture pdf reader replace alternative sumatra qview", "Strip Windows"),
    ("Choose which apps go", "Which of the preinstalled apps Remove bloat apps uninstalls, and which stay.", "camera clock sticky notes keep bloat weather media player", "Privacy & apps"),
    ("My setups", "Save what you have switched on under a name and load it back. Profile, at the bottom left.", "profile preset save load backup", "Overview"),
    ("Uninstaller", "Uninstall a program and remove what it leaves behind.", "remove app revo leftovers quarantine", "Uninstaller"),
    ("Cleanup", "Temporary files, caches, crash dumps and old Windows folders.", "storage space disk junk full", "Cleanup"),
    ("Biggest files", "The 30 largest files on the Windows drive.", "storage space disk full large", "Cleanup"),
    ("BIOS settings", "What to set for this processor and motherboard, and its support page.", "uefi firmware expo xmp pbo curve optimizer c-state rebar", "BIOS"),
];

pub struct Hit { pub title: &'static str, pub what: String, pub tab: &'static str }

fn first_line(s: &str) -> String { let l = s.split('\n').next().unwrap_or(""); l.to_owned() }

pub fn matches(hay: &str, needle: &str) -> bool { let h = hay.to_lowercase(); needle.to_lowercase().split_whitespace().all(|w| h.contains(w)) }

pub fn tools(q: &str) -> Vec<Hit> {
    let mut out: Vec<Hit> = PLACES.iter().filter(|p| matches(&format!("{} {} {} {}", p.0, p.1, p.2, p.3), q)).map(|p| Hit { title: p.0, what: p.1.to_owned(), tab: p.3 }).collect();
    out.extend(LAB.iter().filter(|t| t.page == "lab" || t.page == "mouse").filter(|t| matches(&format!("{} {}", t.title, t.blurb), q)).map(|t| Hit { title: t.title, what: first_line(t.blurb), tab: if t.page == "mouse" { "Polling" } else { "Lab" } }));
    out.extend(CLEAN.iter().filter(|c| matches(&format!("{} {}", c.1, c.2), q)).map(|c| Hit { title: c.1, what: c.2.to_owned(), tab: "Cleanup" }));
    out
}

impl App {
    pub fn searching(&self) -> bool { !self.search.trim().is_empty() }

    pub fn results_page(&mut self, ui: &mut Ui) {
        let q = self.search.trim().to_owned();
        let found: Vec<(usize, usize, Vec<&'static Feature>)> = SECTIONS.iter().enumerate().flat_map(|(s, sec)| sec.tabs.iter().enumerate().filter(|(_, t)| t.kind == catalog::Kind::Tweaks).map(move |(t, tab)| (s, t, tab.page)))
            .map(|(s, t, page)| (s, t, FEATURES.iter().filter(|f| f.page == page && self.shown(f)).collect::<Vec<_>>())).filter(|x| !x.2.is_empty()).collect();
        let n: usize = found.iter().map(|x| x.2.len()).sum();
        let places = tools(&q);
        let mut go: Option<&'static str> = None;
        self.page_scroll(ui, "results", |app, ui| {
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 34.0), eframe::egui::Layout::left_to_right(eframe::egui::Align::Center), |ui| {
                ui.label(RichText::new(format!("{n} tweak{} and {} tool{} for \u{201c}{q}\u{201d}", if n == 1 { "" } else { "s" }, places.len(), if places.len() == 1 { "" } else { "s" })).font(semi(14.0)).color(TEXT));
                ui.add_space(8.0);
                if theme::button(ui, "Clear search", Btn::Plain, true, 0.0).clicked() { app.search.clear(); }
                ui.with_layout(eframe::egui::Layout::right_to_left(eframe::egui::Align::Center), |ui| {
                    crate::ui::segmented_id(ui, "seg-results", &mut app.filter, &["All", "Not applied", "Applied", "Ticked"]);
                    ui.label(RichText::new("Show:").font(ui_font(11.5)).color(FAINT));
                });
            });
            if !places.is_empty() {
                ui.add_space(8.0);
                ui.label(RichText::new("TOOLS AND PAGES").font(semi(10.0)).color(FAINT));
                for h in &places { if place_row(ui, h) { go = Some(h.tab); } ui.add_space(2.0); }
            }
            for (s, t, list) in &found {
                ui.add_space(10.0);
                ui.label(RichText::new(format!("{}  \u{b7}  {}", SECTIONS[*s].name.to_uppercase(), SECTIONS[*s].tabs[*t].name.to_uppercase())).font(semi(10.0)).color(FAINT));
                for f in list { app.feature_card(ui, f, 0.0); }
            }
            if n == 0 && places.is_empty() {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| ui.label(RichText::new(if app.filter != 0 { "Nothing matches with this Show filter. Switch it to All to see everything." } else { "Nothing matches. Try one plain word: mouse, network, Game Bar, telemetry." }).font(ui_font(12.5)).color(FAINT)));
            }
        });
        if let Some(tab) = go { if let Some((s, t)) = catalog::locate(tab) { self.go(s, t); } }
    }
}

fn place_row(ui: &mut Ui, h: &Hit) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 48.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let p = ui.painter().clone();
        p.rect_filled(rect, 8.0, if resp.hovered() { CARD_HOT } else { CARD });
        p.rect_stroke(rect, 8.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
        let g = p.layout_no_wrap(format!("Open {}", h.tab), ui_font(11.5), ACCENT_TEXT);
        let right = rect.right() - 16.0 - g.size().x;
        let col = if resp.hovered() { ACCENT_HOT } else { ACCENT_TEXT };
        p.galley_with_override_text_color(Pos2::new(right, rect.center().y - g.size().y / 2.0), g, col);
        let clip = p.with_clip_rect(eframe::egui::Rect::from_min_max(rect.min, Pos2::new(right - 16.0, rect.bottom())));
        clip.text(Pos2::new(rect.left() + 16.0, rect.top() + 16.0), Align2::LEFT_CENTER, h.title, semi(13.0), TEXT);
        clip.text(Pos2::new(rect.left() + 16.0, rect.top() + 33.0), Align2::LEFT_CENTER, h.what.as_str(), ui_font(11.5), MUTED);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

pub fn self_test() -> String {
    let mut bad: Vec<String> = Vec::new();
    for p in PLACES { if catalog::locate(p.3).is_none() { bad.push(format!("{} points at a tab that does not exist ({})", p.0, p.3)); } }
    for t in ["Lab", "Polling", "Cleanup"] { if catalog::locate(t).is_none() { bad.push(t.into()); } }
    if !matches("Mouse acceleration off", "acc mouse") || matches("Mouse", "mouse keyboard") { bad.push("word match".into()); }
    if !tools("shader").iter().any(|h| h.tab == "Cleanup") || !tools("bsod").iter().any(|h| h.tab == "PC check") { bad.push("known searches".into()); }
    if bad.is_empty() { format!("search: {} places, ok", PLACES.len()) } else { format!("search FAILED: {}", bad.join("; ")) }
}
