//! Tools > Services, Cleanup and Uninstaller. All three are lists the engine fills; the app only shows and asks.
use crate::app::{App, Dialog, Pending};
use crate::pages::action_card;
use crate::theme::{self, *};
use crate::theme::Kind as Btn;
use crate::sys;
use eframe::egui::{self, Align2, CursorIcon, Id, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2};

pub fn pretty(bytes: f64) -> String {
    if bytes >= 1099511627776.0 { format!("{:.2} TB", bytes / 1099511627776.0) } else if bytes >= 1073741824.0 { format!("{:.1} GB", bytes / 1073741824.0) } else if bytes >= 1048576.0 { format!("{:.0} MB", bytes / 1048576.0) } else if bytes > 0.0 { format!("{:.0} KB", (bytes / 1024.0).max(1.0)) } else { "0 MB".into() }
}

/// (id, title, what it is, ticked by default, cannot be undone)
pub const CLEAN: &[(&str, &str, &str, bool, bool)] = &[
    ("temp", "Temp files (your account)", "Whatever programs and installers left in your temp folder. Anything written in the last hour is left alone in case an installer is still running.", true, false),
    ("wintemp", "Temp files (Windows)", "The system's own temp folder, used by services and installers. Same one-hour rule.", true, false),
    ("wucache", "Windows Update downloads", "Update packages Windows has already installed and kept. Windows re-downloads anything it still needs.", true, false),
    ("docache", "Delivery Optimization cache", "Update files held so they can be shared with other PCs.", true, false),
    ("wer", "Error reports and app crash dumps", "Queued Windows Error Reporting files and the memory dumps apps leave when they crash.", true, false),
    ("dumps", "System crash dumps", "Blue-screen dumps (Minidump, MEMORY.DMP) and live kernel reports. Keep them only if you're still chasing a crash.", true, false),
    ("logs", "Windows servicing logs", "CBS, DISM and Windows Update logs. They grow without limit and only matter when diagnosing a broken update.", true, false),
    ("gpuinst", "GPU driver installer leftovers", "The C:\\AMD and C:\\NVIDIA folders the driver installers unpack into (often several GB) and NVIDIA's downloaded driver packages. Your installed driver doesn't use them.", true, false),
    ("thumbs", "Thumbnail and icon cache", "Explorer's picture previews and icons. They rebuild as you browse folders.", true, false),
    ("prefetch", "Prefetch data", "Windows' record of what each program loads at launch. It rebuilds, but the next launch of each program is a touch slower. Worth clearing if you've turned Prefetch off.", false, false),
    ("shaders", "Shader caches", "DirectX, NVIDIA and AMD compiled shaders. Clear after a driver update or when a game stutters in new places; each game rebuilds them on its next launch.", false, false),
    ("browsers", "Browser caches", "Cached pages and images for Chrome, Edge, Brave, Vivaldi, Opera GX and Firefox. Cookies, logins, history and bookmarks are not touched. Close the browser first or most of it is in use.", false, false),
    ("appcache", "Discord, Steam, Spotify and Epic caches", "Their web caches and Spotify's offline song cache. Logins and settings are not touched. Close the apps first.", false, false),
    ("gpudrivers", "Old graphics driver packages", "Copies of earlier graphics drivers that Windows keeps in its driver store after an update, 1 to 2 GB each. Only packages from the maker of the driver in use now, that no device uses. After this, Device Manager can no longer roll back to those versions.", false, false),
    ("recycle", "Recycle Bin", "Everything in the Recycle Bin on every drive.", false, false),
    ("emptydirs", "Empty leftover folders", "Top-level folders in Program Files, ProgramData and AppData that contain no files at all: what uninstalled programs leave behind. Windows' and Microsoft's own folders are skipped. The names are listed after a scan.", false, false),
    ("rootjunk", "Loose files in the root of C:", "Stray .log, .tmp, .old, .bak, .dmp and .etl files sitting directly in C:\\. System files like the page file are never included. The names are listed after a scan.", false, false),
    ("oldwin", "Previous Windows installation", "Windows.old and the upgrade folders ($Windows.~BT, $Windows.~WS). Usually the biggest item here. Once removed you can't roll back to the previous Windows version.", false, true),
];

fn head(ui: &mut Ui, text: &str) { ui.add_space(8.0); ui.label(RichText::new(text).font(semi(10.0)).color(FAINT)); ui.add_space(1.0); }
fn blurb(ui: &mut Ui, text: &str) { ui.add(egui::Label::new(RichText::new(text).font(ui_font(12.5)).color(MUTED)).wrap()); ui.add_space(10.0); }

fn find_box(ui: &mut Ui, text: &mut String, hint: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(220.0, 34.0), Sense::hover());
    ui.painter().rect_filled(rect, 8.0, CARD);
    ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
    let mut inner = ui.new_child(UiBuilder::new().max_rect(rect.shrink2(Vec2::new(12.0, 7.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
    inner.add(egui::TextEdit::singleline(text).hint_text(RichText::new(hint).color(FAINT)).frame(false).desired_width(196.0).font(ui_font(12.5)));
}

/// A list row: name, a line under it, something right-aligned, and optionally a button. Returns true when pressed.
fn list_row(ui: &mut Ui, id: Id, name: &str, sub: &str, right: &str, button: Option<(&str, bool)>, note: &str) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 52.0), Sense::hover());
    let mut pressed = false;
    if ui.is_rect_visible(rect) {
        let p = ui.painter().clone();
        p.rect_filled(rect, 8.0, if ui.rect_contains_pointer(rect) { CARD_HOT } else { CARD });
        p.rect_stroke(rect, 8.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
        let note_w = if button.is_none() && !note.is_empty() { p.layout_no_wrap(note.to_owned(), ui_font(11.0), FAINT).size().x + 40.0 } else { 0.0 };
        let clip = p.with_clip_rect(Rect::from_min_max(rect.min, Pos2::new(rect.right() - note_w.max(250.0), rect.bottom())));
        clip.text(Pos2::new(rect.left() + 16.0, rect.top() + 17.0), Align2::LEFT_CENTER, name, semi(13.0), TEXT);
        clip.text(Pos2::new(rect.left() + 16.0, rect.top() + 36.0), Align2::LEFT_CENTER, sub, ui_font(11.5), MUTED);
        match button {
            Some((label, enabled)) => {
                p.text(Pos2::new(rect.right() - 146.0, rect.center().y), Align2::RIGHT_CENTER, right, ui_font(12.5), ACCENT_TEXT);
                let br = Rect::from_center_size(Pos2::new(rect.right() - 16.0 - 58.0, rect.center().y), Vec2::new(116.0, 32.0));
                let mut child = ui.new_child(UiBuilder::new().max_rect(br).id_salt(id));
                pressed = theme::button(&mut child, label, Btn::Plain, enabled, 116.0).clicked();
            }
            None => {
                // no switch for this one: the reason sits where the button would be, the size above it
                p.text(Pos2::new(rect.right() - 16.0, rect.top() + 17.0), Align2::RIGHT_CENTER, right, ui_font(12.5), ACCENT_TEXT);
                p.text(Pos2::new(rect.right() - 16.0, rect.top() + if right.is_empty() { 26.0 } else { 36.0 }), Align2::RIGHT_CENTER, note, ui_font(11.0), FAINT);
            }
        }
    }
    ui.add_space(-2.0);
    pressed
}

impl App {
    fn ask_engine(&mut self, title: &str, text: &str, yes: &str, danger: bool, mode: &str, args: &str) {
        self.dialog = Some(Dialog::Confirm { title: title.into(), text: text.into(), yes: yes.into(), no: "Cancel".into(), danger, then: Pending::Engine(mode.into(), args.into()) });
    }

    // ---------------------------------------------------------------- Tools > Services

    pub fn services_page(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if !self.svc_listed && !self.busy() { self.svc_listed = true; self.run_engine(&ctx, "Service list", "-SvcList", true, true); }
        self.page_scroll(ui, "svc", |app, ui| {
            blurb(ui, "Every service that is running, what it is for, and a switch for the ones that can go. Not needed: nothing on a gaming PC uses it. Optional: you lose the feature it names. Third-party: installed by a program. Anything turned off here can be turned back on here. Windows Update, the Store, Xbox, security and anti-cheat services have no switch.");
            let free = !app.busy();
            let rows: Vec<Vec<String>> = app.rows("SVC").iter().filter(|f| f.len() >= 6).cloned().collect();
            let running = |f: &Vec<String>| f[3] == "1";
            // switched off, but Windows keeps it alive until the next restart
            let pending = |f: &Vec<String>| f.get(6).map(|p| p == "1").unwrap_or(false);
            let off_here = |f: &Vec<String>| f[4] == "1" && (f[3] != "1" || pending(f));
            // what this PC uses it for right now ("a virtual machine or WSL is installed"); empty = nothing found
            let in_use = |f: &Vec<String>| f.get(7).map(|s| s.trim().to_owned()).unwrap_or_default();
            let safe: Vec<&Vec<String>> = rows.iter().filter(|f| f[2] == "safe" && running(f) && !pending(f)).collect();
            let opt: Vec<&Vec<String>> = rows.iter().filter(|f| f[2] == "opt" && running(f) && !pending(f) && in_use(f).is_empty()).collect();
            let held = rows.iter().filter(|f| f[2] == "opt" && running(f) && !pending(f) && !in_use(f).is_empty()).count();
            let ok_name = |n: &str| !n.contains([',', '"', '`']);   // a comma would split one name into two
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 34.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                find_box(ui, &mut app.svc_filter, "Find a service");
                if theme::button(ui, if app.svc_all { "Show: all running" } else { "Show: can turn off" }, Btn::Plain, true, 150.0).clicked() { app.svc_all = !app.svc_all; }
                if theme::button(ui, "Refresh", Btn::Plain, free, 90.0).clicked() { app.run_engine(&ctx, "Service list", "-SvcList", false, true); }
                if !safe.is_empty() && theme::button(ui, &format!("Turn off the {} not needed", safe.len()), Btn::Primary, free, 0.0).clicked() {
                    let names: Vec<String> = safe.iter().map(|f| f[0].clone()).collect();
                    if names.iter().all(|n| ok_name(n)) { app.ask_engine("Turn off services", &format!("Turn off the {} services nothing on a gaming PC uses?\n\nEach can be turned back on from this tab.", names.len()), "Turn off", false, "Service switch", &format!("-SvcOff {}", crate::engine::q(&names.join(",")))); }
                    else { app.status = "A service has an unusual name. Turn them off one at a time instead.".into(); }
                }
                if !opt.is_empty() && theme::button(ui, &format!("Turn off all {} optional", opt.len()), Btn::Plain, free, 0.0).clicked() {
                    let names: Vec<String> = opt.iter().map(|f| f[0].clone()).collect();
                    let list: Vec<String> = opt.iter().take(14).map(|f| format!("  \u{b7} {}", f[5])).collect();
                    if names.iter().all(|n| ok_name(n)) { app.ask_engine("Turn off optional services", &format!("Turn off all {} optional services?\n\nThese are the features that stop working:\n{}{}{}\n\nEach can be turned back on from this tab.", names.len(), list.join("\n"), if opt.len() > 14 { "\n  \u{b7} and more" } else { "" }, if held > 0 { format!("\n\n{held} more {} left on because this PC uses {}. The list says what for.", if held == 1 { "is" } else { "are" }, if held == 1 { "it" } else { "them" }) } else { String::new() }), "Turn off", true, "Service switch", &format!("-SvcOff {}", crate::engine::q(&names.join(",")))); }
                    else { app.status = "A service has an unusual name. Turn them off one at a time instead.".into(); }
                }
            });
            ui.add_space(6.0);
            if let Some(s) = app.rows("SVCSUM").last().filter(|s| s.len() >= 4) {
                let off = rows.iter().filter(|f| off_here(f)).count();
                ui.label(RichText::new(format!("{} services running  \u{b7}  {} processes  \u{b7}  {} not needed, {} optional{}", s[0], s[3], s[1], s[2], if off > 0 { format!("  \u{b7}  {off} turned off here") } else { String::new() })).font(ui_font(12.5)).color(ACCENT_TEXT));
                ui.add_space(6.0);
            }
            let q = app.svc_filter.trim().to_lowercase();
            let rank = |f: &Vec<String>| if off_here(f) { 3 } else { match f[2].as_str() { "safe" => 0, "opt" => 1, "third" => 2, _ => 4 } };
            let mut shown: Vec<&Vec<String>> = rows.iter().filter(|f| (app.svc_all || f[2] != "keep" || off_here(f)) && (q.is_empty() || format!("{} {} {}", f[0], f[1], f[5]).to_lowercase().contains(&q))).collect();
            shown.sort_by_key(|f| (rank(f), f[1].to_lowercase()));
            if shown.is_empty() { ui.label(RichText::new(if app.busy() { "Reading..." } else if rows.is_empty() { "Nothing listed yet. Press Refresh." } else { "Nothing to show. Switch to \"Show: all running\" to see the services Windows needs." }).font(ui_font(12.5)).color(FAINT)); }
            let mut act: Option<(bool, String, String, String, String)> = None;
            for f in shown {
                let title = if f[1].is_empty() || f[1].eq_ignore_ascii_case(&f[0]) { f[0].clone() } else { f[1].clone() };
                let kind = match f[2].as_str() { "safe" => "Not needed", "opt" => "Optional", "third" => "Third-party", _ => "Needed" };
                let used = in_use(f);
                let sub = if !used.is_empty() && !off_here(f) { format!("{kind}, in use: {used}  \u{b7}  {}", f[5]) } else { format!("{kind}  \u{b7}  {}{}", f[5], if off_here(f) && pending(f) { "  \u{b7}  turned off, stops at the next restart" } else if off_here(f) { "  \u{b7}  turned off here" } else { "" }) };
                let on = off_here(f);
                let button = if f[2] == "keep" && !on { None } else { Some((if on { "Turn on" } else { "Turn off" }, free)) };
                if list_row(ui, Id::new(("svc", &f[0])), &title, &sub, "", button, "needed by Windows") { act = Some((on, f[0].clone(), title, f[2].clone(), used)); }
                ui.add_space(6.0);
            }
            if let Some((on, name, title, tier, used)) = act {
                let arg = format!("{} {}", if on { "-SvcOn" } else { "-SvcOff" }, crate::engine::q(&name));
                if !on && tier == "third" { app.ask_engine("Third-party service", &format!("Turn off {title}?\n\nIt was installed by a program, not by Windows, and that program may stop working properly. It can be turned back on from this tab."), "Turn off", false, "Service switch", &arg); }
                else if !on && !used.is_empty() { app.ask_engine("Service in use", &format!("Turn off {title}?\n\nThis PC uses it: {used}. That stops working until the service is turned back on from this tab."), "Turn off", false, "Service switch", &arg); }
                else { app.run_engine(&ctx, "Service switch", &arg, false, false); }
            }
        });
    }

    // ---------------------------------------------------------------- Tools > Cleanup

    pub fn cleanup_page(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.page_scroll(ui, "clean", |app, ui| {
            blurb(ui, "Caches, logs, crash dumps, installer leftovers and empty folders that pile up on a Windows install. Scan shows what is there and how big it is; nothing is deleted until you press Clean. Documents, Desktop, Downloads and program folders are never touched.");
            let free = !app.busy();
            let found: std::collections::HashMap<String, (f64, u32, String)> = app.rows("CLEAN").iter().filter(|f| f.len() >= 3).map(|f| (f[0].clone(), (f[1].parse().unwrap_or(0.0), f[2].parse().unwrap_or(0), f.get(3).cloned().unwrap_or_default()))).collect();
            let picked: Vec<&str> = CLEAN.iter().filter(|c| *app.clean_pick.get(c.0).unwrap_or(&c.3)).map(|c| c.0).collect();
            let total: f64 = picked.iter().filter_map(|id| found.get(*id)).map(|f| f.0).sum();
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 34.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                if theme::button(ui, "Scan", Btn::Plain, free, 100.0).clicked() { app.run_engine(&ctx, "Leftover scan", "-CleanScan", false, true); }
                let label = if found.is_empty() { format!("Clean {} selected", picked.len()) } else { format!("Clean {} selected  ({})", picked.len(), pretty(total)) };
                if theme::button(ui, &label, Btn::Primary, free && !picked.is_empty(), 0.0).clicked() {
                    let forever = picked.contains(&"oldwin");
                    app.ask_engine("Clean", &format!("Delete what is ticked ({} categor{})?\n\nThese are caches and leftovers: Windows and your programs rebuild what they still need.{}", picked.len(), if picked.len() == 1 { "y" } else { "ies" }, if forever { "\n\nThe previous Windows installation is ticked: after this you cannot roll back to it." } else { "" }), "Clean", forever, "Cleanup", &format!("-CleanRun '{}'", picked.join(",")));
                }
                let all: f64 = found.values().map(|f| f.0).sum();
                if !found.is_empty() { ui.label(RichText::new(format!("{} could be cleaned in total", pretty(all))).font(ui_font(12.5)).color(ACCENT_TEXT)); }
                else if app.busy() && app.mode == "Leftover scan" { ui.label(RichText::new("Scanning...").font(ui_font(12.5)).color(ACCENT_TEXT)); }
            });
            app.drive_bars(ui);
            for (group, want) in [("SAFE TO CLEAN  \u{b7}  ticked for you", true), ("OPTIONAL  \u{b7}  off unless selected", false)] {
                head(ui, group);
                for c in CLEAN.iter().filter(|c| c.3 == want) {
                    let on = *app.clean_pick.get(c.0).unwrap_or(&c.3);
                    let p = ui.painter().clone();
                    let width = ui.available_width();
                    let detail = found.get(c.0).map(|f| f.2.clone()).unwrap_or_default();
                    let text = if detail.is_empty() { c.2.to_owned() } else { format!("{}\n{}", c.2, detail) };
                    let dg = p.layout(text, ui_font(12.0), MUTED, (width - 46.0 - 190.0).max(200.0));
                    let h = (dg.size().y + 40.0).max(56.0);
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, h), Sense::click());
                    p.rect_filled(rect, 8.0, if resp.hovered() { CARD_HOT } else { CARD });
                    p.rect_stroke(rect, 8.0, Stroke::new(1.0_f32, if on { ACCENT_EDGE } else { BORDER }), StrokeKind::Inside);
                    let b = Rect::from_center_size(Pos2::new(rect.left() + 24.0, rect.top() + 21.0), Vec2::splat(16.0));
                    if on { p.rect_filled(b, 4.0, if c.4 { DANGER } else { ACCENT }); p.add(egui::Shape::line(vec![b.min + Vec2::new(3.5, 8.5), b.min + Vec2::new(6.8, 11.5), b.min + Vec2::new(12.5, 4.8)], Stroke::new(1.8_f32, ACCENT_INK))); }
                    else { p.rect_stroke(b, 4.0, Stroke::new(1.2_f32, MUTED), StrokeKind::Inside); }
                    p.text(Pos2::new(rect.left() + 46.0, rect.top() + 21.0), Align2::LEFT_CENTER, c.1, semi(13.0), if c.4 { DANGER } else { TEXT });
                    p.galley(Pos2::new(rect.left() + 46.0, rect.top() + 32.0), dg, MUTED);
                    if let Some(f) = found.get(c.0) {
                        p.text(Pos2::new(rect.right() - 16.0, rect.top() + 21.0), Align2::RIGHT_CENTER, if f.1 == 0 { "nothing".to_owned() } else { pretty(f.0) }, semi(13.0), if f.1 == 0 { FAINT } else { ACCENT_TEXT });
                        if f.1 > 0 { p.text(Pos2::new(rect.right() - 16.0, rect.top() + 38.0), Align2::RIGHT_CENTER, format!("{} item{}", f.1, if f.1 == 1 { "" } else { "s" }), ui_font(11.0), FAINT); }
                    }
                    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() { app.clean_pick.insert(c.0, !on); }
                    ui.add_space(0.0);
                }
            }
            head(ui, "BIGGEST FILES  \u{b7}  a list, nothing is deleted");
            if action_card(ui, "big", "Find the biggest files", "Use it when the drive is full and the caches above are not the reason.\nFinds the 30 largest files on the Windows drive outside Windows itself and Program Files: forgotten recordings, old downloads, ISOs, backups. It only lists them; open the folder and decide for yourself.", "Find", free) { app.run_engine(&ctx, "Biggest files", "-BigFiles", false, true); }
            let big: Vec<(f64, String)> = app.rows("BIG").iter().take(30).filter_map(|f| if f.len() >= 2 { Some((f[0].parse().unwrap_or(0.0), f[1..].join("|"))) } else { None }).collect();
            for (i, (bytes, path)) in big.iter().enumerate() {
                let name = path.rsplit(['\\', '/']).next().unwrap_or(path);
                if list_row(ui, Id::new(("big", i)), name, path, &pretty(*bytes), Some(("Show", true)), "") { sys::show_in_folder(path); }
                ui.add_space(6.0);
            }
        });
    }

    /// How full each fixed drive is, with the bar turning amber under 15% free and red under 7%.
    fn drive_bars(&mut self, ui: &mut Ui) {
        if self.drives_read.map(|t| t.elapsed().as_secs() >= 5).unwrap_or(true) {
            self.drives_read = Some(std::time::Instant::now());
            self.drives = crate::native::fixed_drives().into_iter().filter_map(|d| crate::native::drive_space(&d).map(|(f, t)| (d.trim_end_matches('\\').to_owned(), f, t))).collect();
        }
        if self.drives.is_empty() { return; }
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(10.0, 8.0);
            for (name, free, total) in &self.drives {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(228.0, 50.0), Sense::hover());
                let p = ui.painter();
                p.rect_filled(rect, 8.0, CARD);
                p.rect_stroke(rect, 8.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
                let left = *free as f32 / *total as f32;
                p.text(Pos2::new(rect.left() + 14.0, rect.top() + 17.0), Align2::LEFT_CENTER, name, semi(13.0), TEXT);
                p.text(Pos2::new(rect.right() - 14.0, rect.top() + 17.0), Align2::RIGHT_CENTER, format!("{} free of {}", pretty(*free as f64), pretty(*total as f64)), ui_font(11.5), MUTED);
                let bar = Rect::from_min_size(Pos2::new(rect.left() + 14.0, rect.top() + 32.0), Vec2::new(rect.width() - 28.0, 5.0));
                p.rect_filled(bar, 2.5, BORDER);
                p.rect_filled(Rect::from_min_size(bar.min, Vec2::new(bar.width() * (1.0 - left), 5.0)), 2.5, if left < 0.07 { DANGER } else if left < 0.15 { WARN } else { ACCENT });
            }
        });
    }

    // ---------------------------------------------------------------- Tools > Uninstaller

    pub fn uninstaller_page(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if !self.app_listed && !self.busy() { self.app_listed = true; self.run_engine(&ctx, "Program list", "-AppList", true, true); }
        self.page_scroll(ui, "apps", |app, ui| {
            blurb(ui, "Uninstall a program, then remove what it left behind. The program's own uninstaller runs first; afterwards a strict search lists its leftover folders, registry keys, services, tasks and start-up entries. Leftovers are moved to a quarantine folder, not deleted, so a wrong pick can be put back. Matching is deliberately strict: only items named exactly after the program, never a folder another program uses, never Documents.");
            let free = !app.busy();
            let rows: Vec<Vec<String>> = app.rows("APP").iter().filter(|f| f.len() >= 8).cloned().collect();
            let quar: Vec<String> = app.rows("QUAR").last().cloned().unwrap_or_default();
            let (qb, qn): (f64, u32) = (quar.first().and_then(|s| s.parse().ok()).unwrap_or(0.0), quar.get(1).and_then(|s| s.parse().ok()).unwrap_or(0));
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 34.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                find_box(ui, &mut app.app_filter, "Find a program");
                crate::ui::segmented_id(ui, "app-sort", &mut app.app_sort, &["Name", "Largest", "Newest"]);
                if theme::button(ui, "Refresh", Btn::Plain, free, 90.0).clicked() { app.run_engine(&ctx, "Program list", "-AppList", false, true); }
                if qn > 0 {
                    if theme::button(ui, "Restore last removal", Btn::Plain, free, 0.0).clicked() { app.run_engine(&ctx, "Quarantine restore", "-AppRestore", false, false); }
                    if theme::button(ui, "Empty quarantine", Btn::Plain, free, 0.0).clicked() { app.ask_engine("Empty quarantine", &format!("Delete everything in quarantine for good ({})?\n\nAfter this, removed leftovers can no longer be restored.", pretty(qb)), "Delete", true, "Quarantine empty", "-AppPurge"); }
                }
            });
            ui.add_space(6.0);
            let total: f64 = rows.iter().map(|f| f[4].parse::<f64>().unwrap_or(0.0)).sum();
            if !rows.is_empty() { ui.label(RichText::new(format!("{} programs  \u{b7}  {}{}", rows.len(), pretty(total), if qn > 0 { format!("  \u{b7}  quarantine: {} from {qn} removal{}", pretty(qb), if qn == 1 { "" } else { "s" }) } else { String::new() })).font(ui_font(12.5)).color(ACCENT_TEXT)); ui.add_space(6.0); }
            else { ui.label(RichText::new(if app.busy() { "Reading..." } else { "Nothing listed yet. Press Refresh." }).font(ui_font(12.5)).color(FAINT)); }
            let q = app.app_filter.trim().to_lowercase();
            let mut shown: Vec<&Vec<String>> = rows.iter().filter(|f| q.is_empty() || format!("{} {}", f[1], f[2]).to_lowercase().contains(&q)).collect();
            shown.sort_by_key(|f| f[1].to_lowercase());
            if app.app_sort == 1 { shown.sort_by_key(|f| std::cmp::Reverse(f[4].parse::<f64>().unwrap_or(0.0) as u64)); }
            if app.app_sort == 2 { shown.sort_by_key(|f| std::cmp::Reverse(if f[5].trim().len() == 8 { f[5].trim().parse::<u32>().unwrap_or(0) } else { 0 })); }
            let mut act: Option<(String, String, bool)> = None;
            for f in shown {
                let own = f[1].trim().eq_ignore_ascii_case(crate::app::APP_NAME) && f[2].trim().eq_ignore_ascii_case("EtherealAim");
                let guard = if own { "this app: close it and uninstall it from Windows Settings" } else { f[6].as_str() };
                let broken = f.get(8).map(|b| b.trim() == "1").unwrap_or(false) && guard.is_empty();
                let when = installed_on(&f[5]);
                let sub = [f[2].as_str(), f[3].as_str(), when.as_str()].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join("  \u{b7}  ");
                let bytes: f64 = f[4].parse().unwrap_or(0.0);
                let button = if guard.is_empty() { Some((if broken { "Remove entry" } else { "Uninstall" }, free)) } else { None };
                if list_row(ui, Id::new(("app", &f[0])), &f[1], &if broken { format!("{sub}  \u{b7}  its uninstaller is missing") } else { sub }, &if bytes > 0.0 { pretty(bytes) } else { String::new() }, button, guard) { act = Some((f[0].clone(), f[1].clone(), broken)); }
                ui.add_space(6.0);
            }
            if let Some((id, name, broken)) = act {
                if id.contains(['"', '`']) { app.status = "This entry has an unusual id. Uninstall it from Windows Settings instead.".into(); return; }
                app.app_done_name = name.clone();
                let arg = format!("{} {}", if broken { "-AppForget" } else { "-AppRemove" }, crate::engine::q(&id));
                if broken { app.ask_engine("Remove dead entry", &format!("{name} can't be uninstalled the normal way: its uninstaller file no longer exists, so the program is already gone or half deleted.\n\nRemove its dead entry from the list (a backup is kept), then look for what it left behind?"), "Remove entry", false, "Uninstall", &arg); }
                else { app.ask_engine("Uninstall", &format!("Uninstall {name}?\n\nIts own uninstaller opens: follow it to the end. Afterwards Event Horizon looks for what it left behind and shows you the list. Nothing extra is removed until you choose."), "Uninstall", false, "Uninstall", &arg); }
            }
        });
    }

    /// What follows an uninstall: look for leftovers, ask, quarantine, list again.
    pub fn tools_finished(&mut self, ctx: &egui::Context, mode: &str) -> bool {
        match mode {
            "Startup tasks" => self.startup_tasks_arrived(),
            "Startup task switch" => { self.sticky = self.result_line(); self.run_engine(ctx, "Startup tasks", "-StartupTasks", true, true); }
            "Service switch" => { self.sticky = self.result_line(); self.run_engine(ctx, "Service list", "-SvcList", true, true); }
            "Service list" => { if let Some(s) = self.rows("SVCSUM").last().filter(|s| s.len() >= 4) { self.status = format!("{} services and {} processes running.", s[0], s[3]); } }
            "Cleanup" => { self.drives_read = None; self.sticky = self.result_line(); self.run_engine(ctx, "Leftover scan", "-CleanScan", true, true); }
            "Leftover scan" => { let all: f64 = self.rows("CLEAN").iter().filter(|f| f.len() >= 3).map(|f| f[1].parse::<f64>().unwrap_or(0.0)).sum(); self.status = format!("Leftover scan finished: about {} could be cleaned. Nothing was deleted.", pretty(all)); }
            "Biggest files" => self.status = format!("{} files listed. Nothing was deleted.", self.rows("BIG").len().min(30)),
            "Program list" => self.status = format!("{} programs listed.", self.rows("APP").len()),
            "Uninstall" => {
                let done: Vec<String> = self.rows("APPDONE").last().cloned().unwrap_or_default();
                let removed = done.get(1).map(|s| s == "1").unwrap_or(false);
                let sid = done.get(2).map(|s| s.trim().to_owned()).unwrap_or_default();
                if removed && sid.len() == 12 && sid.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()) {
                    self.app_done_sid = sid.clone();
                    self.rows.remove("LEFT");
                    self.run_engine(ctx, "Leftover search", &format!("-AppLeftovers '{sid}'"), true, true);
                } else {
                    self.sticky = Some(format!("{} was not uninstalled (its uninstaller was cancelled or did not finish). Nothing else was touched.", self.app_done_name));
                    self.run_engine(ctx, "Program list", "-AppList", true, true);
                }
            }
            "Leftover search" => {
                let items: Vec<Vec<String>> = self.rows("LEFT").iter().filter(|f| f.len() >= 6).cloned().collect();
                if items.is_empty() {
                    self.sticky = Some(format!("{} is uninstalled and left nothing behind that this app can safely tie to it.", self.app_done_name));
                    self.run_engine(ctx, "Program list", "-AppList", true, true);
                } else {
                    let ticks = items.iter().map(|f| f[3] != "1").collect();
                    self.dialog = Some(Dialog::Leftovers { name: self.app_done_name.clone(), items, ticks });
                }
            }
            "Leftover removal" | "Quarantine restore" | "Quarantine empty" => {
                let done = match mode { "Leftover removal" => "Leftovers moved to quarantine. Restore last removal puts them back.", "Quarantine restore" => "Last removal restored.", _ => "Quarantine emptied." };
                self.sticky = Some(self.result_line().filter(|_| self.errors > 0 || self.warnings > 0).unwrap_or_else(|| done.to_owned()));
                self.run_engine(ctx, "Program list", "-AppList", true, true);
            }
            _ => return false,
        }
        true
    }

    /// The leftovers dialog was answered: quarantine what was ticked, or leave everything.
    pub fn leftovers_answer(&mut self, ctx: &egui::Context, picked: Vec<String>) {
        if picked.is_empty() {
            self.sticky = Some(format!("{} is uninstalled. Its leftovers were left where they are.", self.app_done_name));
            self.run_engine(ctx, "Program list", "-AppList", true, true);
        } else {
            let sid = self.app_done_sid.clone();
            self.run_engine(ctx, "Leftover removal", &format!("-AppClean '{sid}' -AppItems {}", crate::engine::q(&picked.join(","))), true, false);
        }
    }
}

/// "20241010" (how Windows stores an install date) -> "10 Oct 2024"; anything else is shown as it is.
pub fn installed_on(raw: &str) -> String {
    let r = raw.trim();
    if r.len() == 8 && r.bytes().all(|b| b.is_ascii_digit()) {
        let (m, d) = (r[4..6].parse::<usize>().unwrap_or(0), r[6..8].parse::<u32>().unwrap_or(0));
        if (1..=12).contains(&m) && (1..=31).contains(&d) { return format!("{d} {} {}", sys::MONTHS[m - 1], &r[0..4]); }
    }
    r.to_owned()
}

pub fn leftover_label(f: &[String]) -> String {
    let what = match f[1].as_str() { "dir" => "Folder", "file" => "Shortcut", "reg" => "Registry", "svc" => "Service", "task" => "Task", _ => "Start-up" };
    let b: f64 = f[2].parse().unwrap_or(0.0);
    format!("{what}{}   {}", if b > 0.0 { format!("  ({})", pretty(b)) } else { String::new() }, f[5])
}

