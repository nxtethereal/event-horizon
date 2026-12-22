//! Tools > Startup and Games: the two pages the app serves itself, without the engine (scheduled tasks excepted).
use crate::app::App;
use crate::pages::action_card;
use crate::theme::{self, *};
use crate::theme::Kind as Btn;
use crate::{games, native, startup, sys};
use eframe::egui::{self, Align2, CursorIcon, Id, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2};

fn blurb(ui: &mut Ui, text: &str) { ui.add(egui::Label::new(RichText::new(text).font(ui_font(12.5)).color(MUTED)).wrap()); ui.add_space(10.0); }
fn note(ui: &mut Ui, text: &str) { ui.add(egui::Label::new(RichText::new(text).font(ui_font(12.0)).color(MUTED)).wrap()); ui.add_space(6.0); }

/// Title, a small source tag after it, one clipped line underneath. Returns where the tag ended.
fn card_text(ui: &Ui, rect: Rect, right: f32, title: &str, source: &str, line: &str, dim: bool) -> f32 {
    let p = ui.painter().with_clip_rect(Rect::from_min_max(rect.min, Pos2::new(right, rect.bottom())));
    let t = p.text(Pos2::new(rect.left() + 18.0, rect.top() + 21.0), Align2::LEFT_CENTER, title, semi(13.5), if dim { MUTED } else { TEXT });
    let s = p.text(Pos2::new(t.right() + 9.0, rect.top() + 22.0), Align2::LEFT_CENTER, source.to_uppercase(), semi(10.0), FAINT);
    p.text(Pos2::new(rect.left() + 18.0, rect.top() + 42.0), Align2::LEFT_CENTER, line, ui_font(11.5), MUTED);
    s.right()
}

impl App {
    // ---------------------------------------------------------------- Tools > Startup

    pub fn startup_reload(&mut self, ctx: &egui::Context) {
        self.startup = startup::read();
        startup::mark_known(&self.startup);   // looked at now: the NEW marks stay for this session
        self.startup_read = true;
        self.startup_tasks_due = true;
        let _ = ctx;
    }

    /// The engine has listed the scheduled tasks that start at sign-in: they join the list.
    pub fn startup_tasks_arrived(&mut self) {
        let tasks: Vec<startup::Entry> = self.rows("STASK").iter().filter_map(|f| startup::from_task(f)).collect();
        self.startup.retain(|e| e.task.is_empty());
        self.startup.extend(tasks);
        self.startup.sort_by_key(|e| e.display().to_lowercase());
        let on = self.startup.iter().filter(|e| e.enabled).count();
        self.status = format!("{on} of {} programs start with Windows.", self.startup.len());
    }

    pub fn startup_page(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if !self.startup_read { self.startup_reload(&ctx); }
        // programs that start from a scheduled task come from the engine: asked for once it is free
        if self.startup_tasks_due && !self.busy() { self.startup_tasks_due = false; self.run_engine(&ctx, "Startup tasks", "-StartupTasks", true, true); }
        self.page_scroll(ui, "startup", |app, ui| {
            blurb(ui, "Every program here launches when you sign in and keeps running: each one is processes and RAM before you have opened a game. Switch off what you do not need (launchers, updaters, RGB and peripheral tools you only open now and then). It is the same switch Task Manager uses: nothing is uninstalled, the change is instant, and switching it back on undoes it. It takes effect the next time you sign in.");
            let free = !app.busy();
            let (on, all) = (app.startup.iter().filter(|e| e.enabled).count(), app.startup.len());
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 34.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                if theme::button(ui, "Refresh", Btn::Plain, free, 90.0).clicked() { app.startup_reload(&ctx); app.status = "Startup list refreshed.".into(); }
                if all > 0 { ui.label(RichText::new(format!("{on} of {all} start with Windows{}", if all > on { format!("  \u{b7}  {} switched off", all - on) } else { String::new() })).font(ui_font(12.5)).color(ACCENT_TEXT)); }
            });
            ui.add_space(8.0);
            if all == 0 { ui.label(RichText::new("Nothing is registered to start with Windows.").font(ui_font(12.5)).color(FAINT)); ui.add_space(8.0); }
            let mut flip: Option<usize> = None;
            for (i, e) in app.startup.iter().enumerate() {
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 62.0), Sense::click());
                if ui.is_rect_visible(rect) {
                    let p = ui.painter().clone();
                    p.rect_filled(rect, 10.0, if resp.hovered() { CARD_HOT } else { CARD });
                    p.rect_stroke(rect, 10.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
                    let line = if e.command.trim().is_empty() { "Nothing is recorded to run here: an empty entry, usually left behind by an app or by its own start-with-Windows setting. It starts nothing." } else { e.command.as_str() };
                    let source = if e.task.is_empty() && app.startup_new.iter().any(|n| n == e.display()) { format!("NEW  \u{b7}  {}", e.source) } else { e.source.to_owned() };
                    card_text(ui, rect, rect.right() - 84.0, e.display(), &source, line, !e.enabled);
                    let tr = Rect::from_center_size(Pos2::new(rect.right() - 18.0 - 22.0, rect.center().y), Vec2::new(44.0, 24.0));
                    let mut child = ui.new_child(UiBuilder::new().max_rect(tr).id_salt(("su", i)));
                    let mut v = e.enabled;
                    // a task goes through the engine, so its switch waits for the engine to be free
                    if e.off_limits() { ui.painter().text(Pos2::new(rect.right() - 18.0, rect.center().y), Align2::RIGHT_CENTER, "anti-cheat", ui_font(11.0), FAINT); }
                    else if theme::toggle(&mut child, &mut v, false, free || e.task.is_empty()).changed() { flip = Some(i); }
                }
                if !e.off_limits() && resp.on_hover_cursor(CursorIcon::PointingHand).clicked() && (free || e.task.is_empty()) { flip = Some(i); }
                ui.add_space(4.0);
            }
            if let Some(i) = flip {
                let want = !app.startup[i].enabled;
                let name = app.startup[i].display().to_owned();
                if !app.startup[i].task.is_empty() {
                    let path = app.startup[i].task.clone();
                    if path.contains(['"', '`']) { app.status = format!("{name} has an unusual task name. Switch it in Task Scheduler instead."); }
                    else { app.run_engine(&ctx, "Startup task switch", &format!("-StartupTaskSet {}{}", crate::engine::q(&path), if want { " -StartupTaskOn" } else { "" }), true, true); }
                } else {
                    match startup::set(&mut app.startup[i], want) {
                        Ok(()) => app.status = if want { format!("{name} starts with Windows again.") } else { format!("{name} will no longer start with Windows (from your next sign-in). Switch it back on here any time.") },
                        Err(e) => app.status = format!("Could not change {name}: {e}"),
                    }
                }
            }
            ui.add_space(6.0);
            if action_card(ui, "sumore", "Store apps", "Store apps (Xbox, Spotify from the Store, Phone Link) register with Windows in a different way and are not listed here. Windows' own list shows those too.", "Open Windows' list", true) {
                if !native::open_url("ms-settings:startupapps") { sys::launch("taskmgr.exe", &["/7", "/startup"]); }
            }
        });
    }

    // ---------------------------------------------------------------- Tools > Games

    pub fn games_page(&mut self, ui: &mut Ui) {
        if !self.games_read { self.games = games::read(); self.games_read = true; }
        self.page_scroll(ui, "games", |app, ui| {
            blurb(ui, "Two Windows settings that are stored per game, for the games found on this PC. Both are the same values Windows writes itself (Settings > Display > Graphics, and the exe's Properties > Compatibility tab), set the same way you would by hand, so there is nothing here an anti-cheat treats as tampering. Each switch works the moment you flip it, no Apply and no restart of Windows; restart the game. Switching one off removes the value again.");
            note(ui, "High-performance GPU: pins the game to your dedicated graphics card. Matters on laptops and on desktops with a monitor plugged into the motherboard, where Windows can pick the integrated chip. On a PC with one GPU it changes nothing.");
            note(ui, "Fullscreen optimizations off: makes a game's Fullscreen mode true exclusive fullscreen instead of Windows' borderless-style version. On Windows 11 the two usually perform the same, and Microsoft recommends leaving it alone. Results vary by game: some run steadier with it off, some the opposite. Test per game and keep the better result. No effect on games that only run borderless.");
            ui.add_space(4.0);
            let set = app.games.iter().filter(|g| g.high_gpu || g.no_fso).count();
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 34.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                if theme::button(ui, "Add a game...", Btn::Plain, true, 130.0).clicked() {
                    if let Some(exe) = native::pick_file(app.hwnd, "Pick the game's .exe", "Programs (*.exe)", "*.exe") {
                        games::add_manual(&exe);
                        app.games = games::read();
                        app.status = format!("{} added. Flip the switches you want.", exe.rsplit(['\\', '/']).next().unwrap_or(&exe).trim_end_matches(".exe"));
                    }
                }
                if theme::button(ui, "Refresh", Btn::Plain, true, 90.0).clicked() { app.games = games::read(); app.status = "Game list refreshed.".into(); }
                let n = app.games.len();
                if n > 0 { ui.label(RichText::new(format!("{n} game{}{}", if n == 1 { "" } else { "s" }, if set > 0 { format!("  \u{b7}  {set} with a setting on") } else { String::new() })).font(ui_font(12.5)).color(ACCENT_TEXT)); }
            });
            ui.add_space(8.0);
            if app.games.is_empty() { ui.label(RichText::new("No known game found. Use Add a game... and pick the game's own .exe (not its launcher).").font(ui_font(12.5)).color(FAINT)); }
            enum Do { Gpu(usize, bool), Fso(usize, bool), Remove(usize), Show(usize) }
            let mut act: Option<Do> = None;
            for (i, g) in app.games.iter().enumerate() {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 78.0), Sense::hover());
                if ui.is_rect_visible(rect) {
                    let p = ui.painter().clone();
                    p.rect_filled(rect, 10.0, if ui.rect_contains_pointer(rect) { CARD_HOT } else { CARD });
                    p.rect_stroke(rect, 10.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
                    let text_right = rect.right() - 290.0;
                    let tag_end = card_text(ui, rect, text_right, &g.name, g.source, "", false);
                    // the path opens its folder
                    let pg = p.layout_no_wrap(g.exe.clone(), ui_font(11.5), MUTED);
                    let pr = Rect::from_min_size(Pos2::new(rect.left() + 18.0, rect.top() + 40.0), Vec2::new(pg.size().x.min(text_right - rect.left() - 18.0), pg.size().y));
                    let presp = ui.interact(pr, Id::new(("gpath", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand).on_hover_text("Show in File Explorer");
                    p.with_clip_rect(pr).galley_with_override_text_color(pr.min, pg, if presp.hovered() { ACCENT_HOT } else { MUTED });
                    if presp.clicked() { act = Some(Do::Show(i)); }
                    if g.manual && tag_end + 120.0 < text_right {
                        let mut child = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_size(Pos2::new(tag_end + 12.0, rect.top() + 13.0), Vec2::new(120.0, 18.0))).id_salt(("grm", i)));
                        if theme::link(&mut child, "Remove from list").clicked() { act = Some(Do::Remove(i)); }
                    }
                    for (row, (label, on)) in [("High-performance GPU", g.high_gpu), ("Fullscreen optimizations off", g.no_fso)].into_iter().enumerate() {
                        let cy = rect.top() + 24.0 + row as f32 * 30.0;
                        let lg = p.layout_no_wrap(label.to_owned(), ui_font(12.0), if on { TEXT } else { MUTED });
                        let lr = Rect::from_min_size(Pos2::new(rect.right() - 18.0 - 44.0 - 12.0 - lg.size().x, cy - lg.size().y / 2.0), lg.size());
                        let lresp = ui.interact(lr, Id::new(("glab", i, row)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                        p.galley(lr.min, lg, TEXT);
                        let tr = Rect::from_center_size(Pos2::new(rect.right() - 18.0 - 22.0, cy), Vec2::new(44.0, 24.0));
                        let mut child = ui.new_child(UiBuilder::new().max_rect(tr).id_salt(("gt", i, row)));
                        let mut v = on;
                        if theme::toggle(&mut child, &mut v, false, true).changed() || lresp.clicked() { act = Some(if row == 0 { Do::Gpu(i, !on) } else { Do::Fso(i, !on) }); }
                    }
                }
                ui.add_space(4.0);
            }
            match act {
                Some(Do::Gpu(i, on)) => {
                    let name = app.games[i].name.clone();
                    app.status = match games::set_gpu(&mut app.games[i], on) {
                        Ok(()) => if on { format!("{name} will use the high-performance GPU from its next launch.") } else { format!("{name}: GPU choice handed back to Windows.") },
                        Err(e) => format!("Could not change {name}: {e}"),
                    };
                }
                Some(Do::Fso(i, on)) => {
                    let name = app.games[i].name.clone();
                    app.status = match games::set_fso(&mut app.games[i], on) {
                        Ok(()) => if on { format!("{name}: fullscreen optimizations off from its next launch. If it feels worse, switch it back.") } else { format!("{name}: fullscreen optimizations back to the Windows default.") },
                        Err(e) => format!("Could not change {name}: {e}"),
                    };
                }
                Some(Do::Remove(i)) => {
                    let mut g = app.games[i].clone();
                    if g.high_gpu { let _ = games::set_gpu(&mut g, false); }
                    if g.no_fso { let _ = games::set_fso(&mut g, false); }
                    games::remove_manual(&g.exe);
                    app.status = format!("{} removed from the list, its two settings cleared.", g.name);
                    app.games = games::read();
                }
                Some(Do::Show(i)) => sys::show_in_folder(&app.games[i].exe),
                None => {}
            }
        });
    }
}
