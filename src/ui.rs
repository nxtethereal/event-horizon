//! The window: sidebar with the six sections, top bar, tab strip, the page, the output line and the action bar.
use crate::app::{App, Dialog, Pending, APP_NAME, VERSION};
use crate::catalog::{self, Feature, FEATURES, SECTIONS};
use crate::catalog::Kind as K;
use crate::theme::{self, *};
use crate::theme::Kind as Btn;
use crate::{blackhole, opening, sys};
use eframe::egui::{self, Align, Align2, Color32, CursorIcon, Frame, Id, Layout, Margin, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2};

const RAIL_W: f32 = 212.0;
const BANNER_H: f32 = 88.0;

const REST_AFTER_SECS: u64 = 30;

impl eframe::App for App {
    /// Ctrl shortcuts, read from the key press itself: by the time a frame is drawn Ctrl may be up again. Ctrl+Tab goes no
    /// further, or the plain Tab in it would also move the cursor into the search box.
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.chords.clear();
        for e in &raw.events { if let egui::Event::Key { key, pressed: true, modifiers, .. } = e { if modifiers.command { self.chords.push((*key, modifiers.shift)); } } }
        raw.events.retain(|e| !matches!(e, egui::Event::Key { key: egui::Key::Tab, modifiers, .. } if modifiers.command));
    }
    fn clear_color(&self, _v: &egui::Visuals) -> [f32; 4] { [8.0 / 255.0, 10.0 / 255.0, 13.0 / 255.0, 1.0] }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(tr) = &self.tour { tr.save(&format!("STOPPED: the window was closed before the tour finished, on {} > {}", catalog::SECTIONS[tr.s].name, catalog::SECTIONS[tr.s].tabs[tr.t].name)); }
        self.save_settings();
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.pump(ctx);
        self.nv_pump();
        self.update_pump(ctx);
        self.tour_step(ctx);
        let vp = ctx.input(|i| i.viewport().clone());
        let (maxed, mini) = (vp.maximized.unwrap_or(false), vp.minimized.unwrap_or(false));
        if let (Some(o), Some(inner)) = (vp.outer_rect, vp.inner_rect) { if !maxed && !mini && inner.width() >= 900.0 { self.win_rect = Some([o.left(), o.top(), inner.width(), inner.height()]); } }
        if !mini { self.win_max = maxed; }
        if !self.intro {
            self.record_counts();
            if self.whats_new_due && self.dialog.is_none() { self.whats_new_due = false; self.dialog = Some(Dialog::List { title: format!("What's new in {VERSION}"), items: crate::home::WHATS_NEW }); self.save_settings(); }
            if self.updates_at_start && !self.update_asked { self.update_asked = true; self.check_updates(false); }
            self.shortcuts(ctx);
        }
        if self.hwnd == 0 { self.hwnd = crate::webpanel::hwnd_of(frame); crate::native::round_corners(self.hwnd); }
        // The clock the disc and the stars turn on. It advances by drawn time only (a long gap counts as a quarter
        // second), and after half a minute without input, with nothing running, the window rests: nothing moves and
        // nothing is redrawn until the pointer or a key wakes it.
        let now = std::time::Instant::now();
        if ctx.input(|i| !i.events.is_empty() || i.pointer.any_down()) { self.last_input = now; }
        let waiting = self.busy() || self.intro || self.diag_rx.is_some() || self.update_rx.is_some() || self.poll_rx.is_some() || !self.local.is_empty() || self.tour.is_some() || self.dialog.is_some();
        self.resting = !waiting && now.duration_since(self.last_input).as_secs() >= REST_AFTER_SECS;
        let dt = now.duration_since(self.anim_last).as_secs_f32();
        self.anim_last = now;
        if !self.resting { self.anim_t += dt.min(0.25); }
        let t = self.anim_t;
        if self.ram_read.elapsed().as_secs() >= 3 { let (g, p) = sys::ram(); self.ram_gb = g.max(self.ram_gb); self.ram_pct = p; self.ram_read = std::time::Instant::now(); }

        let intro_t = self.intro_time(t);
        let ray = self.intro && self.opening.works();
        if !self.boot_scan && (!self.intro || intro_t > if ray { opening::DARK } else { 2.6 }) { self.boot_scan = true; self.startup_new = crate::startup::check_new(); self.check_since(); self.start_scan(ctx, false, true); }

        // nothing of the app shows until the fall is over
        if !(ray && intro_t < opening::DARK) {
            self.banner(ctx, t);
            self.rail(ctx, t);
            self.action_bar(ctx);
            self.output(ctx);
            egui::CentralPanel::default().frame(Frame::new().fill(WINDOW)).show(ctx, |ui| self.page(ui, t));
            self.dialogs(ctx);
        }
        self.sync_web(ctx, frame);
        resize_edges(ctx);

        let full = ctx.screen_rect();
        let top = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::new("frame")));
        top.rect_stroke(full, 0.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);

        if self.intro {
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Debug, Id::new("intro")));
            let done = if ray { self.opening.frame(&p, full, intro_t, ctx.pixels_per_point()) } else { blackhole::intro(&p, full, intro_t) >= 1.0 };
            let skip = ctx.input(|i| i.pointer.any_pressed() || i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space));
            if skip && self.intro_skip_at.is_none() && intro_t < self.skip_to() && self.intro_frozen.is_none() { self.intro_skip_at = Some(t); }
            if done && self.intro_frozen.is_none() { self.intro = false; }
            ctx.request_repaint();
        } else if self.busy() || (ctx.input(|i| i.focused) && !self.resting) {
            // in front: every frame, paced by the display, so the disc turns smoothly (a timer here is what made it
            // stutter)
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(2000));
        }
    }
}

impl App {
    fn chord(&self, key: egui::Key) -> bool { self.chords.iter().any(|c| c.0 == key) }
    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.dialog.is_some() { return; }
        const DIGITS: [egui::Key; 6] = [egui::Key::Num1, egui::Key::Num2, egui::Key::Num3, egui::Key::Num4, egui::Key::Num5, egui::Key::Num6];
        let (f5, esc) = ctx.input(|i| (i.key_pressed(egui::Key::F5), i.key_pressed(egui::Key::Escape)));
        let apply = self.chord(egui::Key::Enter);
        let digit = DIGITS.iter().position(|k| self.chord(*k));
        let steps: i32 = self.chords.iter().filter(|c| c.0 == egui::Key::Tab).map(|c| if c.1 { -1 } else { 1 }).sum();
        if ctx.input(|i| i.key_pressed(egui::Key::F1)) { self.dialog = Some(Dialog::List { title: "Keyboard shortcuts".into(), items: crate::home::SHORTCUTS }); }
        if f5 && !self.busy() { self.start_scan(ctx, false, false); }
        if apply && !self.busy() { self.ask_apply(); }
        if esc && !self.search.is_empty() { self.search.clear(); }
        if let Some(s) = digit { let t = self.tabs[s]; self.go(s, t); }
        if steps != 0 {
            let all: Vec<(usize, usize)> = SECTIONS.iter().enumerate().flat_map(|(s, sec)| (0..sec.tabs.len()).map(move |t| (s, t))).collect();
            let at = all.iter().position(|x| *x == (self.section, self.tabs[self.section])).unwrap_or(0);
            let next = all[(at as i32 + steps).rem_euclid(all.len() as i32) as usize];
            self.go(next.0, next.1);
        }
    }

    fn intro_time(&self, t: f32) -> f32 {
        if let Some(f) = self.intro_frozen { return f; }
        match self.intro_skip_at { Some(at) => self.skip_to() + (t - at), None => t }
    }
    fn skip_to(&self) -> f32 { if self.opening.works() { opening::DARK } else { 2.15 } }


    fn rail(&mut self, ctx: &egui::Context, t: f32) {
        egui::SidePanel::left("rail").exact_width(RAIL_W).resizable(false).show_separator_line(false).frame(Frame::new().fill(SIDEBAR)).show(ctx, |ui| {
            let rect = ui.max_rect();
            let p = ui.painter().clone();
            blackhole::stars(&p.with_clip_rect(rect), rect, 44, 3, t, 0.42);
            let mut y = rect.top() + 16.0;
            for (i, sec) in SECTIONS.iter().enumerate() {
                let r = Rect::from_min_size(Pos2::new(rect.left() + 14.0, y), Vec2::new(RAIL_W - 28.0, 40.0));
                let resp = ui.interact(r, Id::new(("sec", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                let active = self.section == i && !self.searching();
                if active { p.rect_filled(r, 10.0, NAV_ON); } else if resp.hovered() { p.rect_filled(r, 10.0, NAV_HOVER); }
                let dot = Pos2::new(r.left() + 20.0, r.center().y);
                if active {
                    p.circle_stroke(dot, 5.5, Stroke::new(1.5_f32, ACCENT));
                    p.circle_filled(dot, 1.8, ACCENT);
                } else { p.circle_filled(dot, 2.0, if resp.hovered() { MUTED } else { FAINT }); }
                p.text(Pos2::new(r.left() + 40.0, r.center().y), Align2::LEFT_CENTER, sec.name, if active { semi(13.5) } else { ui_font(13.5) }, if active { TEXT } else { MUTED });
                let n: usize = sec.tabs.iter().filter(|tb| tb.kind == K::Tweaks).map(|tb| self.page_count(tb.page).0).sum();
                if n > 0 { p.text(Pos2::new(r.right() - 14.0, r.center().y), Align2::RIGHT_CENTER, n.to_string(), ui_font(11.0), if active { ACCENT_TEXT } else { FAINT }); }
                if resp.clicked() { let tab = self.tabs[i]; self.go(i, tab); }
                y += 44.0;
            }
            let (foot, col) = match &self.update { Some(u) => (format!("Update {} available", u.version), ACCENT_TEXT), None => (format!("{APP_NAME}  \u{b7}  v{VERSION}{}", if crate::app::PREVIEW { " preview" } else { "" }), FAINT) };
            let fr = Rect::from_min_size(Pos2::new(rect.left() + 14.0, rect.bottom() - 36.0), Vec2::new(RAIL_W - 28.0, 28.0));
            let fresp = ui.interact(fr, Id::new("foot"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            p.text(Pos2::new(rect.left() + 26.0, rect.bottom() - 22.0), Align2::LEFT_CENTER, foot, ui_font(11.0), if fresp.hovered() { ACCENT_HOT } else { col });
            if fresp.clicked() && self.dialog.is_none() { self.dialog = Some(if self.update.is_some() { Dialog::Update } else { Dialog::List { title: format!("What's new in {VERSION}"), items: crate::home::WHATS_NEW } }); }
        });
    }


    fn banner(&mut self, ctx: &egui::Context, t: f32) {
        egui::TopBottomPanel::top("banner").exact_height(BANNER_H).show_separator_line(false).frame(Frame::new().fill(Color32::from_rgb(5, 6, 9))).show(ctx, |ui| {
            let rect = ui.max_rect();
            drag_area(ui, rect, "top-drag");
            let p = ui.painter().with_clip_rect(rect);
            blackhole::stars(&p, rect, 110, 17, t, 0.7);
            p.rect_filled(Rect::from_min_max(Pos2::new(rect.left() + 118.0, rect.center().y - 24.0), Pos2::new(rect.left() + 262.0, rect.center().y + 24.0)), 0.0, Color32::from_rgb(5, 6, 9));
            let c = Pos2::new(rect.left() + 60.0, rect.center().y);
            blackhole::draw(&p, c, 15.0, if self.busy() { t * 5.0 } else { t * 0.6 }, if self.busy() { 1.0 } else { 0.92 }, 0.6);
            p.text(Pos2::new(rect.left() + 126.0, rect.center().y - 11.0), Align2::LEFT_CENTER, "Event Horizon", semi(17.0), TEXT);
            p.text(Pos2::new(rect.left() + 126.0, rect.center().y + 14.0), Align2::LEFT_CENTER, "by EtherealAim", ui_font(11.0), FAINT);
            p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, Color32::from_rgb(20, 24, 31)));
            let rect = Rect::from_min_max(Pos2::new(rect.left() + 276.0, rect.center().y - 27.0), Pos2::new(rect.right(), rect.center().y + 27.0));

            let box_r = Rect::from_min_size(Pos2::new(rect.left() + 24.0, rect.top() + 11.0), Vec2::new(250.0, 32.0));
            p.rect_filled(box_r, 8.0, Color32::from_rgba_unmultiplied(18, 21, 27, 220));
            p.rect_stroke(box_r, 8.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
            let mut inner = ui.new_child(UiBuilder::new().max_rect(box_r.shrink2(Vec2::new(12.0, 6.0))).layout(Layout::left_to_right(Align::Center)));
            let resp = inner.add(egui::TextEdit::singleline(&mut self.search).hint_text(RichText::new("Search tweaks and tools").color(FAINT)).frame(false).desired_width(226.0).font(ui_font(12.5)));
            if self.chord(egui::Key::F) { resp.request_focus(); }

            let mut x = rect.right() - 8.0;
            let maxed = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            for (i, kind) in ["close", "max", "min"].iter().enumerate() {
                let r = Rect::from_min_size(Pos2::new(x - 40.0, rect.top() + 9.0), Vec2::new(40.0, 34.0));
                let resp = ui.interact(r, Id::new(("win", i)), Sense::click());
                if resp.hovered() { p.rect_filled(r, 8.0, if *kind == "close" { Color32::from_rgb(196, 43, 62) } else { NAV_HOVER }); }
                let c = r.center();
                let s = Stroke::new(1.1_f32, if resp.hovered() { TEXT } else { MUTED });
                match *kind {
                    "close" => { p.line_segment([c + Vec2::new(-5.0, -5.0), c + Vec2::new(5.0, 5.0)], s); p.line_segment([c + Vec2::new(-5.0, 5.0), c + Vec2::new(5.0, -5.0)], s); }
                    "max" => { p.rect_stroke(Rect::from_center_size(c, Vec2::splat(10.0)), if maxed { 3.0 } else { 1.0 }, s, StrokeKind::Middle); }
                    _ => { p.line_segment([c + Vec2::new(-5.0, 0.0), c + Vec2::new(5.0, 0.0)], s); }
                }
                if resp.clicked() {
                    match *kind {
                        "close" => { self.save_settings(); ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
                        "max" => ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maxed)),
                        _ => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                    }
                }
                x -= 42.0;
            }

            x -= 10.0;
            let gpu = self.gpu_chip();
            let chips = [format!("RAM {}% of {} GB", self.ram_pct, self.ram_gb), gpu, sys::short_cpu(&self.cpu)];
            for (i, text) in chips.iter().enumerate() {
                if text.is_empty() { continue; }
                let g = p.layout_no_wrap(text.clone(), ui_font(11.5), MUTED);
                let w = g.size().x + 32.0;
                if x - w < box_r.right() + 16.0 { break; }
                let r = Rect::from_min_size(Pos2::new(x - w, rect.top() + 13.0), Vec2::new(w, 28.0));
                p.rect_filled(r, 14.0, Color32::from_rgba_unmultiplied(18, 21, 27, 215));
                p.rect_stroke(r, 14.0, Stroke::new(1.0_f32, Color32::from_rgb(34, 40, 50)), StrokeKind::Inside);
                p.circle_filled(Pos2::new(r.left() + 13.0, r.center().y), 3.0, if i == 0 { GOOD } else { ACCENT });
                p.galley(Pos2::new(r.left() + 22.0, r.center().y - g.size().y / 2.0), g, MUTED);
                x -= w + 8.0;
            }
        });
    }

    pub fn gpu_short(&self) -> String { self.hw_text("gpuname").replace("NVIDIA GeForce ", "").replace("AMD Radeon ", "Radeon ").replace("(TM)", "").replace("Intel(R) ", "Intel ").trim().to_owned() }
    fn gpu_chip(&self) -> String {
        let short = self.gpu_short();
        if short.is_empty() { return short; }
        match self.hw_text("gpuvram").parse::<f64>() {
            Ok(b) if b > 0.0 => format!("{short}  \u{b7}  {:.0} GB", b / 1073741824.0),
            _ => short,
        }
    }


    fn action_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("bar").exact_height(66.0).show_separator_line(false).frame(Frame::new().fill(WINDOW)).show(ctx, |ui| {
            let rect = ui.max_rect();
            ui.painter().line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0_f32, Color32::from_rgb(20, 24, 31)));
            let mut row = ui.new_child(UiBuilder::new().max_rect(rect.shrink2(Vec2::new(24.0, 16.0))).layout(Layout::left_to_right(Align::Center)));
            let ui = &mut row;
            let busy = self.busy();
            let prof = theme::button(ui, "Profile     ", Btn::Plain, !busy, 110.0);
            {
                let c = Pos2::new(prof.rect.right() - 24.0, prof.rect.center().y + 1.0);
                ui.painter().add(egui::Shape::convex_polygon(vec![c + Vec2::new(-4.0, -2.5), c + Vec2::new(4.0, -2.5), c + Vec2::new(0.0, 3.0)], MUTED, Stroke::NONE));
            }
            let pid = Id::new("profile-menu");
            if prof.clicked() { ui.memory_mut(|m| m.toggle_popup(pid)); }
            egui::popup::popup_above_or_below_widget(ui, pid, &prof, egui::AboveOrBelow::Above, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                ui.set_min_width(320.0);
                for (name, what) in [("Competitive", "The recommended setup for competitive play"), ("Lowest process count", "Competitive plus everything that lowers the counts"),
                                     ("Lightest Windows", "Lowest count, minus Edge and Windows parts"),
                                     ("Light touch", "Privacy and clutter only, nothing that changes behaviour"), ("Everything safe", "Every option without a warning or a hardware effect")] {
                    if menu_item(ui, name, what) { self.apply_profile(name, None); }
                }
                ui.add_space(2.0);
                if menu_item(ui, "Drop my changes", "Forget everything you flipped and haven't applied") { self.discard(); }
                ui.separator();
                if menu_item(ui, "My setups...", "Save what you have switched on under a name, or load one") { self.dialog = Some(Dialog::Setups { name: String::new() }); }
                if menu_item(ui, "Copy share code", "What you have switched on, as one line of text for a chat") { self.copy_share_code(ctx); }
                if menu_item(ui, "Paste share code", "Switch on what a code on the clipboard lists") { self.paste_share_code(); }
                if menu_item(ui, "Export my setup...", "Save what you have switched on to a small file") { self.export_selection(); }
                if menu_item(ui, "Import a setup...", "Switch on what such a file lists") { self.import_selection(); }
            });
            ui.add_space(10.0);
            let (n, off) = (self.ticked().len(), self.going().len());
            let r = self.restart_count();
            let text = if n + off == 0 { "No changes".to_owned() } else {
                let mut t = Vec::new();
                if n > 0 { t.push(format!("{n} to switch on")); }
                if off > 0 { t.push(format!("{off} to switch off")); }
                if r > 0 { t.push(format!("{r} need{} a restart", if r == 1 { "s" } else { "" })); }
                t.join("  \u{b7}  ")
            };
            ui.label(RichText::new(text).font(ui_font(12.5)).color(MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if theme::button(ui, "Apply", Btn::Primary, !busy, 132.0).clicked() { self.ask_apply(); }
                if theme::button(ui, "Preview", Btn::Plain, !busy, 110.0).on_hover_text("Lists exactly what Apply would change. Nothing is changed.").clicked() { self.preview(ctx); }
                if n + off > 0 && theme::button(ui, "Drop changes", Btn::Plain, !busy, 0.0).on_hover_text("Forgets what you flipped. Nothing on the PC changes.").clicked() { self.discard(); }
            });
        });
    }


    fn output(&mut self, ctx: &egui::Context) {
        let h = if self.console_open { 250.0 } else { 38.0 };
        egui::TopBottomPanel::bottom("out").exact_height(h).show_separator_line(false).frame(Frame::new().fill(WINDOW)).show(ctx, |ui| {
            let rect = ui.max_rect();
            let p = ui.painter().clone();
            p.line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0_f32, Color32::from_rgb(20, 24, 31)));
            let line = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 38.0));
            p.text(Pos2::new(line.left() + 24.0, line.center().y), Align2::LEFT_CENTER, "OUTPUT", semi(10.0), FAINT);
            if self.busy() {
                let c = Pos2::new(line.left() + 86.0, line.center().y);
                let a = ctx.input(|i| i.time) as f32 * 5.0;
                p.circle_stroke(c, 5.5, Stroke::new(1.2_f32, BORDER));
                let pts: Vec<Pos2> = (0..9).map(|k| { let b = a + k as f32 * 0.2; Pos2::new(c.x + b.cos() * 5.5, c.y + b.sin() * 5.5) }).collect();
                p.add(egui::Shape::line(pts, Stroke::new(1.6_f32, ACCENT)));
            }
            let mut right = line.right() - 24.0;
            for (label, id) in [(if self.console_open { "Hide" } else { "Show" }, "show"), ("Copy", "copy")] {
                let g = p.layout_no_wrap(label.to_owned(), ui_font(11.5), ACCENT_TEXT);
                let r = Rect::from_min_size(Pos2::new(right - g.size().x, line.center().y - 9.0), Vec2::new(g.size().x, 18.0));
                let resp = ui.interact(r.expand(4.0), Id::new(("out", id)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                p.galley_with_override_text_color(Pos2::new(r.left(), line.center().y - g.size().y / 2.0), g, if resp.hovered() { ACCENT_HOT } else { ACCENT_TEXT });
                if resp.clicked() {
                    if id == "show" { self.console_open = !self.console_open; }
                    else { ctx.copy_text(self.log.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>().join("\r\n")); self.status = "Output copied.".into(); }
                }
                right = r.left() - 18.0;
            }
            let x0 = line.left() + if self.busy() { 102.0 } else { 86.0 };
            let g = p.layout_no_wrap(self.status.clone(), ui_font(12.0), MUTED);
            let clip = Rect::from_min_max(Pos2::new(x0, line.top()), Pos2::new(right, line.bottom()));
            p.with_clip_rect(clip).galley(Pos2::new(x0, line.center().y - g.size().y / 2.0), g, MUTED);

            if self.console_open {
                let body = Rect::from_min_max(Pos2::new(rect.left(), line.bottom()), rect.max);
                p.rect_filled(body, 0.0, CONSOLE);
                let mut inner = ui.new_child(UiBuilder::new().max_rect(body.shrink2(Vec2::new(24.0, 8.0))));
                let rows = self.log.len();
                egui::ScrollArea::vertical().id_salt("log").auto_shrink([false, false]).stick_to_bottom(true).show_rows(&mut inner, 15.0, rows, |ui, range| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (text, col) in &self.log[range] {
                        ui.add(egui::Label::new(RichText::new(if text.is_empty() { " " } else { text.as_str() }).font(mono(11.5)).color(*col)).extend());
                    }
                });
            }
        });
    }


    fn page(&mut self, ui: &mut Ui, t: f32) {
        let rect = ui.max_rect();
        let p = ui.painter().clone();
        blackhole::stars(&p.with_clip_rect(rect), rect, 130, 29, t, 0.4);
        let strip = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 48.0));
        let mut x = strip.left() + 28.0;
        let sec = &SECTIONS[self.section];
        let (gap, short) = {
            let room = strip.width() - 28.0 - 16.0;
            let width = |short: bool| -> f32 { sec.tabs.iter().enumerate().map(|(i, tab)| {
                let active = self.tabs[self.section] == i && !self.searching();
                let c = tab_count(tab.kind == K::Tweaks, self.page_count(tab.page), self.narrowed(), short && !active);
                p.layout_no_wrap(tab_name(tab.name, short), if active { semi(13.0) } else { ui_font(13.0) }, TEXT).size().x + if c.is_empty() { 0.0 } else { p.layout_no_wrap(c, ui_font(10.5), FAINT).size().x + 7.0 }
            }).sum() };
            let gaps = sec.tabs.len().saturating_sub(1).max(1) as f32;
            let short = (room - width(false)) / gaps < 17.0;
            (((room - width(short)) / gaps).clamp(12.0, 30.0), short)
        };
        for (i, tab) in sec.tabs.iter().enumerate() {
            let active = self.tabs[self.section] == i && !self.searching();
            let g = p.layout_no_wrap(tab_name(tab.name, short), if active { semi(13.0) } else { ui_font(13.0) }, TEXT);
            let count = tab_count(tab.kind == K::Tweaks, self.page_count(tab.page), self.narrowed(), short && !active);
            let cg = p.layout_no_wrap(count.clone(), ui_font(10.5), FAINT);
            let w = g.size().x + if count.is_empty() { 0.0 } else { cg.size().x + 7.0 };
            let r = Rect::from_min_size(Pos2::new(x - gap.min(16.0) / 2.0, strip.top() + 6.0), Vec2::new(w + gap.min(16.0), 36.0));
            let resp = ui.interact(r, Id::new(("tab", self.section, i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let col = if active { TEXT } else if resp.hovered() { ACCENT_HOT } else { MUTED };
            p.galley_with_override_text_color(Pos2::new(x, r.center().y - g.size().y / 2.0), g.clone(), col);
            if !count.is_empty() { p.galley_with_override_text_color(Pos2::new(x + g.size().x + 7.0, r.center().y - cg.size().y / 2.0 + 1.0), cg, if active { ACCENT_TEXT } else { FAINT }); }
            if active { p.rect_filled(Rect::from_min_size(Pos2::new(x, strip.bottom() - 2.0), Vec2::new(w, 2.0)), 1.0, ACCENT); }
            if resp.clicked() { self.go(self.section, i); }
            x += w + gap;
        }
        p.line_segment([strip.left_bottom(), strip.right_bottom()], Stroke::new(1.0_f32, Color32::from_rgb(20, 24, 31)));

        let body = Rect::from_min_max(Pos2::new(rect.left(), strip.bottom()), rect.max);
        let mut inner = ui.new_child(UiBuilder::new().max_rect(body));
        if self.searching() { self.results_page(&mut inner); return; }
        let tab = self.tab();
        match tab.kind {
            K::Tweaks => self.tweaks_page(&mut inner, tab),
            K::Overview => self.overview(&mut inner, t),
            K::Restore => self.restore_page(&mut inner),
            K::Check => self.check_page(&mut inner),
            K::MyPc => self.mypc_page(&mut inner),
            K::Processes => self.processes_page(&mut inner),
            K::Lab => self.lab_page(&mut inner),
            K::Services => self.services_page(&mut inner),
            K::Startup => self.startup_page(&mut inner),
            K::Bios => self.bios_page(&mut inner),
            K::Games => self.games_page(&mut inner),
            K::Cleanup => self.cleanup_page(&mut inner),
            K::Uninstaller => self.uninstaller_page(&mut inner),
            K::OpenMouse => self.openmouse_page(&mut inner),
            K::Polling => self.polling_page(&mut inner),
            K::Latency => self.latency_page(&mut inner),
        }
    }

    pub fn page_scroll<R>(&mut self, ui: &mut Ui, id: &str, add: impl FnOnce(&mut Self, &mut Ui) -> R) -> R {
        egui::ScrollArea::vertical().id_salt(id).auto_shrink([false, false]).show(ui, |ui| {
            Frame::new().inner_margin(Margin { left: 28, right: 28, top: 18, bottom: 24 }).show(ui, |ui| {
                ui.set_width(ui.available_width());
                add(self, ui)
            }).inner
        }).inner
    }


    fn overview(&mut self, ui: &mut Ui, t: f32) {
        let area = ui.max_rect();
        let p = ui.painter().with_clip_rect(area);
        let c = Pos2::new(area.right() - (area.width() * 0.26).max(190.0), area.top() + 230.0);
        blackhole::stars(&p, area, 90, 5, t, 0.5);
        blackhole::draw(&p, c, (area.width() * 0.062).clamp(38.0, 64.0), if self.busy() { t * 2.2 } else { t * 0.5 }, 1.0, 1.0);
        let ctx = ui.ctx().clone();
        self.page_scroll(ui, "overview", |app, ui| {
            let col_w = (ui.available_width() * 0.5).clamp(380.0, 560.0);
            ui.allocate_ui_with_layout(Vec2::new(col_w, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.add_space(26.0);
                let applied = FEATURES.iter().filter(|f| !f.is_part() && !f.is_swap() && !app.hidden(f) && app.detected.get(f.sw).map(|d| d == "1").unwrap_or(false)).count();
                let checkable = FEATURES.iter().filter(|f| !f.is_part() && !f.is_swap() && !app.hidden(f) && app.detected.get(f.sw).map(|d| d != "?").unwrap_or(false)).count();
                let head = if app.busy() && app.mode == "Scan" { "Reading this PC".to_owned() } else if !app.ever_scanned { "Not scanned yet".to_owned() } else { format!("{applied} of {checkable} tweaks applied") };
                ui.label(RichText::new(head).font(semi(28.0)).color(TEXT));
                ui.add_space(4.0);
                let gpu = app.gpu_chip();
                let pc = [sys::short_cpu(&app.cpu), gpu, format!("{} GB RAM", app.ram_gb), sys::windows_name()].into_iter().filter(|s| !s.is_empty() && s != "Windows").collect::<Vec<_>>().join("  \u{b7}  ");
                ui.add(egui::Label::new(RichText::new(pc).font(ui_font(12.5)).color(MUTED)).wrap());
                ui.add_space(18.0);
                ui.add(egui::Label::new(RichText::new("Scan reads what is already set on this PC and changes nothing. Recommend ticks what the competitive setup still needs here, and shows the list before anything is applied.").font(ui_font(12.5)).color(MUTED)).wrap());
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    let busy = app.busy();
                    if theme::button(ui, "Recommend for my PC", Btn::Primary, !busy && app.ever_scanned, 0.0).clicked() { app.recommend(); }
                    if theme::button(ui, "Scan this PC", Btn::Plain, !busy, 0.0).clicked() { app.start_scan(&ctx, false, false); }
                });
                ui.add_space(18.0);
                app.overview_cards(ui);
                ui.add_space(10.0);
                let n = app.ticked().len() + app.going().len();
                let r = app.restart_count();
                let display = app.display_line();
                for (k, v) in [("Not applied yet", format!("{n} change{}", if n == 1 { "" } else { "s" })), ("Need a restart", r.to_string()), ("Windows parts", { let (all, gone) = FEATURES.iter().filter(|f| f.is_part()).fold((0, 0), |a, f| match app.detected.get(f.sw).map(|d| d.as_str()) { Some("1") => (a.0 + 1, a.1 + 1), Some("0") => (a.0 + 1, a.1), _ => a }); if all == 0 { "not scanned yet".to_owned() } else { format!("{gone} of {all} removed or not installed") } }), ("Display", display), ("Last applied", app.runs.first().map(|r| r.when.clone()).unwrap_or_else(|| "Never".into())), ("PC check", match &app.check_short { None => "not run yet".to_owned(), Some((0, when)) => format!("nothing to look at  \u{b7}  {when}"), Some((n, when)) => format!("{n} thing{} to look at  \u{b7}  {when}", if *n == 1 { "" } else { "s" }) }), ("Before first Apply", app.baseline_text()),
                               ("This PC", if app.hw_is("handheld") { format!("{}: Game Bar, hibernate and the maker's app are kept", app.hw.get("handheldname").map(|s| s.as_str()).unwrap_or("handheld")) }
                                           else if app.hw_is("laptop") { "laptop: power plan and hibernate are kept".to_owned() } else if app.ever_scanned { "desktop".to_owned() } else { "not scanned yet".to_owned() }),
                               ("Graphics", { let v = match app.gpu_vendor.as_str() { "nvidia" => "NVIDIA options shown", "amd" => "AMD options shown", "intel" => "Intel: no vendor-specific options", _ => "no vendor-specific options" };
                                              if app.hw_is("igpu") { format!("integrated, shares the PC's memory \u{b7} {v}") } else { v.to_owned() } }),
                               ("Processor", match app.cpu_class { "x3d-single" => "single-CCD X3D: nothing to steer".to_owned(), "x3d-dual" | "x3d-dualcache" => "dual-CCD X3D: stays on Balanced, Game Bar kept".to_owned(), "ryzen-park" => "dual-CCD Ryzen: stays on Balanced".to_owned(), _ => "no special handling".to_owned() })] {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
                    ui.painter().text(Pos2::new(r.left(), r.center().y), Align2::LEFT_CENTER, k, ui_font(12.0), FAINT);
                    ui.painter().text(Pos2::new(r.left() + 130.0, r.center().y), Align2::LEFT_CENTER, v, ui_font(12.0), TEXT);
                }
                ui.add_space(16.0);
                app.trend_panel(ui);
                ui.add_space(16.0);
                ui.label(RichText::new("NEVER TOUCHED  \u{b7}  unless you opt in on Debloat > Advanced or Strip Windows").font(semi(10.0)).color(FAINT));
                ui.add_space(2.0);
                for line in ["Secure Boot, TPM and IOMMU", "Exploit Protection and boot settings (bcdedit)", "Riot Vanguard and other anti-cheat", "Microsoft Store and Xbox stay unless you tick them on the Strip Windows tab",
                             "Windows Update stays on unless you switch it off on the Advanced tab, which also stops Store and Xbox installs", "Your files, drivers and installed programs",
                             "Memory Integrity and CPU mitigations stay on unless you tick them on the Advanced tab", "Timer resolution: not changed, because forcing it can do more harm than good"] {
                    ui.add(egui::Label::new(RichText::new(format!("\u{b7}  {line}")).font(ui_font(12.0)).color(MUTED)).wrap());
                }
                ui.add_space(12.0);
            });
        });
    }


    fn tweaks_page(&mut self, ui: &mut Ui, tab: &'static catalog::Tab) {
        self.page_scroll(ui, tab.page, |app, ui| {
            ui.label(RichText::new(tab.blurb).font(ui_font(12.5)).color(MUTED));
            ui.add_space(8.0);
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 34.0), Layout::left_to_right(Align::Center), |ui| {
                ui.label(RichText::new("This tab:").font(ui_font(11.5)).color(FAINT));
                if theme::button(ui, "Switch all on", Btn::Plain, true, 0.0).clicked() { app.apply_profile("Select all", Some(tab.page)); }
                if FEATURES.iter().any(|f| f.page == tab.page && !app.hidden(f) && app.pending(f)) && theme::button(ui, "Clear tab", Btn::Plain, true, 0.0).on_hover_text("Forgets what you flipped on this tab.").clicked() { app.apply_profile("None", Some(tab.page)); }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    segmented(ui, &mut app.filter, &["All", "Off", "On", "Changed"]);
                    ui.label(RichText::new("Show:").font(ui_font(11.5)).color(FAINT));
                });
            });
            app.top_actions(ui, tab.page);
            ui.add_space(4.0);
            let mut on_page: Vec<&'static Feature> = FEATURES.iter().filter(|f| f.page == tab.page).collect();
            on_page.sort_by_key(|f| catalog::place(f));
            let mut any = false;
            let mut last = usize::MAX;
            for f in on_page.iter().filter(|f| f.parent.is_empty() || !on_page.iter().any(|p| p.sw == f.parent)) {
                let children = on_page.iter().filter(|c| c.parent == f.sw).any(|c| app.shown(c));
                let group = catalog::place(f).0;
                if group != last && group < catalog::GROUPS.len() && (app.shown(f) || children) {
                    last = group;
                    ui.add_space(6.0);
                    ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 18.0), Layout::left_to_right(Align::Center), |ui| {
                        ui.label(RichText::new(catalog::GROUPS[group].1).font(semi(10.0)).color(FAINT));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.add_space(4.0);
                            let some = catalog::GROUPS[group].2.iter().any(|s| catalog::feature(s).map(|f| app.pending(f)).unwrap_or(false));
                            let l = ui.add(egui::Label::new(RichText::new(if some { "Drop changes" } else { "Switch group on" }).font(ui_font(11.5)).color(ACCENT_TEXT)).sense(Sense::click()).selectable(false)).on_hover_cursor(CursorIcon::PointingHand);
                            if l.clicked() { app.tick_group(group, !some); }
                        });
                    });
                }
                if app.shown(f) {
                    any = true;
                    app.feature_card(ui, f, 0.0);
                }
                for child in on_page.iter().filter(|c| c.parent == f.sw) {
                    if app.shown(child) { any = true; app.feature_card(ui, child, 28.0); }
                }
            }
            if !app.narrowed() { app.bottom_actions(ui, tab.page); }
            if !any {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| ui.label(RichText::new(if app.search.trim().is_empty() { "Nothing on this tab matches the Show filter." } else { "Nothing on this tab matches the search." }).font(ui_font(12.5)).color(FAINT)));
            }
        });
    }

    pub fn feature_card(&mut self, ui: &mut Ui, f: &'static Feature, indent: f32) {
        let on = self.lit(f);
        let pending = self.pending(f);
        let enabled = self.enabled(f);
        let locked = on && !pending && self.applied(f.sw) && !self.can_go(f);
        let detected = self.detected.get(f.sw).cloned().unwrap_or_default();
        let open = self.expanded.contains(f.sw);
        let changes = self.changes.get(&f.sw.to_lowercase()).or_else(|| if f.is_reg() { self.changes.get(&f.reg_id().to_lowercase()) } else { None });
        let n_changes = changes.map(|c| c.len()).unwrap_or(0);
        let has_more = f.desc.contains('\n') || n_changes > 0;

        let width = ui.available_width() - indent;
        let (pad_x, pad_y) = (18.0, 14.0);
        const ONE_W: f32 = 78.0;
        let text_w = (width - pad_x * 2.0 - 44.0 - 18.0 - ONE_W - 14.0).max(160.0);
        let p = ui.painter().clone();
        let dim = |c: Color32| if enabled { c } else { fade(c, 0.45) };
        let title_g = p.layout_no_wrap(f.title.to_owned(), semi(14.0), TEXT);
        let desc_g = p.layout(if open { f.desc.to_owned() } else { f.short().to_owned() }, ui_font(12.0), MUTED, text_w);
        let changes_g = if open && n_changes > 0 { Some(p.layout(changes.unwrap().join("\n"), mono(11.0), CHANGES, text_w)) } else { None };
        let more_text = if open { "Hide details".to_owned() } else if n_changes > 0 { format!("Details and changes ({n_changes})") } else { "Details".to_owned() };
        let links = has_more;
        let mut h = pad_y + title_g.size().y + 4.0 + desc_g.size().y;
        if links { h += 8.0 + 16.0; }
        if let Some(g) = &changes_g { h += 8.0 + g.size().y; }
        h += pad_y;

        let (outer, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
        let rect = Rect::from_min_max(Pos2::new(outer.left() + indent, outer.top()), outer.max);
        if !ui.is_rect_visible(rect) { ui.add_space(2.0); return; }
        let hot = ui.rect_contains_pointer(rect);
        p.rect_filled(rect, 10.0, if hot { CARD_HOT } else { CARD });
        p.rect_stroke(rect, 10.0, Stroke::new(1.0_f32, if pending { ACCENT_EDGE } else { BORDER }), StrokeKind::Inside);
        if indent > 0.0 { p.line_segment([Pos2::new(outer.left() + 12.0, rect.top() + 4.0), Pos2::new(outer.left() + 12.0, rect.bottom() - 4.0)], Stroke::new(1.0_f32, BORDER)); }

        let (x, mut y) = (rect.left() + pad_x, rect.top() + pad_y);
        let title_r = Rect::from_min_size(Pos2::new(x, y), title_g.size());
        let title_resp = ui.interact(title_r, Id::new((f.sw, "title")), if enabled { Sense::click() } else { Sense::hover() });
        p.galley_with_override_text_color(title_r.min, title_g.clone(), dim(if f.danger { DANGER } else { TEXT }));
        let mut tx = title_r.right() + 10.0;
        let ty = title_r.center().y + 0.5;
        let mut word = |text: &str, col: Color32| { let r = p.text(Pos2::new(tx, ty), Align2::LEFT_CENTER, text, semi(10.0), col); tx = r.right() + 9.0; };
        if f.danger { word(if f.anticheat { "ANTI-CHEAT RISK" } else { "RISK" }, DANGER); } else if f.rec { word("COMPETITIVE", dim(ACCENT_TEXT)); }
        if let Some((note, col)) = self.notes.get(f.sw) { word(note, *col); }
        match detected.as_str() { "1" if pending => word(if f.is_part() { "GOES BACK IN" } else { "SWITCHES OFF" }, WARN), "1" if f.is_part() => word("NOT INSTALLED", GOOD), "1" => word("APPLIED", GOOD), _ if pending => word(if f.is_part() { "WILL BE REMOVED" } else { "SWITCHES ON" }, ACCENT_TEXT), "?" => word("CAN'T TELL", FAINT), _ => {} }
        if pending && catalog::RESTART.contains(&f.sw) { word("NEEDS RESTART", FAINT); }
        if self.searching() && !enabled { if let Some(p) = catalog::feature(f.parent) { word(&format!("PART OF \u{201c}{}\u{201d}: SWITCH THAT ON FIRST", p.title.to_uppercase()), FAINT); } }
        if !f.used_for.is_empty() {
            let first = f.used_for.chars().next().unwrap();
            let lower = if f.used_for.starts_with("DLSS") || f.used_for.starts_with("PC ") { f.used_for.to_owned() } else { format!("{}{}", first.to_lowercase(), &f.used_for[first.len_utf8()..]) };
            let g = p.layout_no_wrap(format!("Used for: {lower}"), ui_font(11.5), FAINT);
            let ux = x + text_w - g.size().x;
            if ux > tx + 8.0 { p.galley(Pos2::new(ux, ty - g.size().y / 2.0), g, FAINT); }
        }
        y = title_r.bottom() + 4.0;
        p.galley_with_override_text_color(Pos2::new(x, y), desc_g.clone(), dim(MUTED));
        y += desc_g.size().y;
        if links {
            y += 8.0;
            let mut lx = x;
            if has_more {
                let g = p.layout_no_wrap(more_text, ui_font(11.5), ACCENT_TEXT);
                let r = Rect::from_min_size(Pos2::new(lx, y), Vec2::new(g.size().x, 16.0));
                let resp = ui.interact(r.expand(3.0), Id::new((f.sw, "more")), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                p.galley_with_override_text_color(r.min, g, if resp.hovered() { ACCENT_HOT } else { ACCENT_TEXT });
                if resp.clicked() { if open { self.expanded.remove(f.sw); } else { self.expanded.insert(f.sw); } }
                lx = r.right() + 20.0;
            }
            if f.sw == "KeepApps" {
                let kept = self.keep_apps.len();
                let g = p.layout_no_wrap(if kept == 0 { "Choose apps".to_owned() } else { format!("Choose apps ({kept} kept)") }, ui_font(11.5), ACCENT_TEXT);
                let r = Rect::from_min_size(Pos2::new(lx, y), Vec2::new(g.size().x, 16.0));
                let resp = ui.interact(r.expand(3.0), Id::new((f.sw, "apps")), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                p.galley_with_override_text_color(r.min, g, if resp.hovered() { ACCENT_HOT } else { ACCENT_TEXT });
                if resp.clicked() { self.dialog = Some(Dialog::Apps { keep: self.keep_apps.clone() }); }
                lx = r.right() + 20.0;
            }
            y += 16.0;
        }
        if let Some(g) = changes_g { p.galley(Pos2::new(x, y + 8.0), g, CHANGES); }

        let tr = Rect::from_center_size(Pos2::new(rect.right() - pad_x - 22.0, rect.center().y), Vec2::new(44.0, 24.0));
        let mut v = on;
        let mut child = ui.new_child(UiBuilder::new().max_rect(tr).id_salt((f.sw, "sw")));
        let changed = theme::toggle(&mut child, &mut v, f.danger, enabled && !locked).changed();
        if locked { child.interact(tr, Id::new((f.sw, "done")), Sense::hover()).on_hover_text("Done. This one can't be switched off from here."); }
        let or = Rect::from_center_size(Pos2::new(tr.left() - 14.0 - ONE_W / 2.0, rect.center().y), Vec2::new(ONE_W, 28.0));
        self.one_button(ui, f, or, hot);
        if changed { self.user_toggle(f, v); }
        else if title_resp.on_hover_cursor(CursorIcon::PointingHand).clicked() { self.user_toggle(f, !on); }
        ui.add_space(2.0);
    }

    /// Runs this one option, or takes it back, without touching what else is flipped.
    fn one_button(&mut self, ui: &mut Ui, f: &'static Feature, r: Rect, row_hot: bool) {
        let running = self.one.contains(&f.sw) && self.busy();
        let waiting = self.queue.iter().any(|q| q.0 == f.sw);
        let Some(word) = self.one_word(f) else { return };
        let why = if running || waiting { None } else { self.one_blocked(f) };
        let live = !running && why.is_none();
        let resp = ui.interact(r, Id::new((f.sw, "one")), if live { Sense::click() } else { Sense::hover() });
        let hot = live && resp.hovered();
        let undo = self.applied(f.sw);
        let (edge, ink) = if undo { (BORDER, MUTED) } else if f.danger { (BORDER, DANGER) } else { (ACCENT_EDGE, ACCENT_TEXT) };
        let k = if live || running { if row_hot || running || waiting { 1.0 } else { 0.8 } } else { 0.35 };
        let p = ui.painter();
        p.rect_filled(r, 7.0, if hot { NAV_HOVER } else { Color32::TRANSPARENT });
        p.rect_stroke(r, 7.0, Stroke::new(1.0_f32, if hot { ACCENT } else { fade(edge, k) }), StrokeKind::Inside);
        let g = p.layout_no_wrap(if running { "Working..." } else if waiting { "Waiting" } else { word }.to_owned(), ui_font(12.0), TEXT);
        p.galley_with_override_text_color(r.center() - g.size() / 2.0, g, if hot { TEXT } else { fade(ink, k) });
        if running { return; }
        let tip = match why {
            Some(w) => w,
            None if waiting => "Runs next. Press again to take it out of the queue.".into(),
            None if undo && f.is_part() => "Puts this one back now. It is downloaded from Microsoft.".into(),
            None if undo => "Puts back what was there before. Only this one, right now.".into(),
            None => match catalog::feature(f.parent).filter(|p| !self.applied(p.sw)) { Some(p) => format!("Only this one, right now, together with \u{201c}{}\u{201d}, which it is part of.", p.title), None => "Only this one, right now. Everything else stays as it is.".into() },
        };
        let resp = resp.on_hover_text(tip);
        if live && resp.on_hover_cursor(CursorIcon::PointingHand).clicked() { let ctx = ui.ctx().clone(); self.press_one(&ctx, f); }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.dialog.take() else { self.dialog_key = 0; return };
        // every window that opens gets an id of its own; otherwise it inherits the size of whichever one was open
        // before it
        let key = { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); std::mem::discriminant(&dialog).hash(&mut h); if let Dialog::Confirm { title, text, .. } = &dialog { title.hash(&mut h); text.len().hash(&mut h); } h.finish() | 1 };
        if key != self.dialog_key { self.dialog_key = key; self.dialog_gen += 1; }
        let mut start_match: Option<(Vec<String>, bool, Vec<String>, bool)> = None;
        let mut leftovers: Option<Vec<String>> = None;
        let mut nv_act: Option<crate::gpu::NvAct> = None;
        let mut hz_act: Option<(bool, u32, u32)> = None;
        let (nv, nv_busy, nv_note) = (self.nv.clone(), self.nv_rx.is_some(), self.nv_note.clone());
        let update = self.update.clone();
        let (share, copied) = (self.share_text.clone(), self.share_copied);
        let mut copy = false;
        let mut after: Option<&'static str> = None;
        let programs: Vec<Vec<String>> = self.rows("PROC").iter().filter(|f| f.len() >= 6 && f[4] == "1").cloned().collect();
        let services: Vec<Vec<String>> = self.rows("SES").iter().filter(|f| f.len() >= 2).cloned().collect();
        let helpers: Vec<Vec<String>> = self.rows("SES3").iter().filter(|f| f.len() >= 2).take(8).cloned().collect();
        let frame = Frame::new().fill(CARD).stroke(Stroke::new(1.0_f32, ACCENT_EDGE)).corner_radius(14).inner_margin(Margin::same(26));
        let mut keep = true;
        let mut act: Option<(bool, Pending)> = None;
        let mut preview = false;
        let changed_run = self.runs.iter().position(|r| !self.last_journal.is_empty() && r.file == self.last_journal);
        let mut flips: Vec<(&'static str, bool)> = Vec::new();
        let ticks: std::collections::HashMap<&'static str, bool> = self.sel.clone();
        let mut apps: Option<std::collections::HashSet<String>> = None;
        let mut setup: Option<(char, String)> = None;
        let saveable = if matches!(dialog, Dialog::Setups { .. }) { self.shareable().len() } else { 0 };
        let setups = if matches!(dialog, Dialog::Setups { .. }) { crate::home::read_setups() } else { Vec::new() };
        let here: std::collections::HashSet<String> = if matches!(dialog, Dialog::Apps { .. }) { self.rows("BLOAT").iter().filter_map(|r| r.first().cloned()).collect() } else { Default::default() };
        let modal = egui::Modal::new(Id::new(("dialog", self.dialog_gen))).backdrop_color(Color32::from_black_alpha(150)).frame(frame).show(ctx, |ui| {
            match &mut dialog {
                Dialog::Confirm { title, text, yes, no, danger, then } => {
                    ui.set_width(460.0);
                    ui.label(RichText::new(title.as_str()).font(semi(18.0)).color(if *danger { DANGER } else { TEXT }));
                    ui.add_space(8.0);
                    long_text(ui, text);
                    ui.add_space(18.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::button(ui, no, Btn::Plain, true, 96.0).clicked() { act = Some((false, then.clone())); }
                        if theme::button(ui, yes, Btn::Primary, true, 110.0).clicked() { act = Some((true, then.clone())); }
                    });
                }
                Dialog::Recommend { hw, apply, already, held } => {
                    ui.set_width(600.0);
                    ui.label(RichText::new("Recommended for this PC").font(semi(18.0)).color(TEXT));
                    ui.label(RichText::new(hw.as_str()).font(ui_font(12.0)).color(MUTED));
                    ui.add_space(10.0);
                    egui::ScrollArea::vertical().max_height(380.0).auto_shrink([false, true]).show(ui, |ui| {
                        let title = |sw: &str| catalog::feature(sw).map(|f| (f.title, f.page)).unwrap_or(("", ""));
                        let left = apply.iter().filter(|s| ticks.get(**s).copied().unwrap_or(false)).count();
                        ui.label(RichText::new(if left == apply.len() { format!("WILL BE APPLIED  \u{b7}  {left}  \u{b7}  switch off what you do not want") } else { format!("WILL BE APPLIED  \u{b7}  {left} of {}", apply.len()) }).font(semi(10.0)).color(ACCENT_TEXT));
                        for sw in apply.iter() {
                            let (t, pg) = title(sw);
                            let mut on = ticks.get(*sw).copied().unwrap_or(false);
                            if check_row(ui, &mut on, t, pg) { flips.push((*sw, on)); }
                        }
                        if apply.is_empty() { ui.label(RichText::new("Nothing: the recommended setup is already in place.").font(ui_font(12.0)).color(MUTED)); }
                        ui.add_space(8.0);
                        ui.label(RichText::new(format!("ALREADY APPLIED, LEFT ALONE  \u{b7}  {}", already.len())).font(semi(10.0)).color(GOOD));
                        for sw in already.iter() { let (t, pg) = title(sw); row(ui, t, pg, MUTED); }
                        if !held.is_empty() {
                            ui.add_space(8.0);
                            ui.label(RichText::new(format!("HELD BACK ON THIS PC  \u{b7}  {}", held.len())).font(semi(10.0)).color(WARN));
                            for (sw, why) in held.iter() { let (t, _) = title(sw); row(ui, t, why, MUTED); }
                        }
                    });
                    ui.add_space(16.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::button(ui, "Close", Btn::Plain, true, 90.0).clicked() { keep = false; }
                        let any = apply.iter().any(|s| ticks.get(*s).copied().unwrap_or(false));
                        if theme::button(ui, "Preview", Btn::Plain, any, 96.0).clicked() { preview = true; }
                        if theme::button(ui, "Apply now", Btn::Primary, any, 120.0).clicked() { act = Some((true, Pending::Apply)); }
                    });
                }
                Dialog::Leftovers { name, items, ticks } => {
                    ui.set_width(680.0);
                    ui.label(RichText::new(format!("{name} left these behind")).font(semi(18.0)).color(TEXT));
                    ui.add(egui::Label::new(RichText::new("Ticked items are moved to quarantine, not deleted, and can be put back from the Uninstaller tab. Your own settings and saves (AppData and your part of the registry) start unticked: tick them if you want every trace gone.").font(ui_font(12.5)).color(MUTED)).wrap());
                    ui.add_space(8.0);
                    egui::ScrollArea::vertical().max_height(380.0).auto_shrink([false, true]).show(ui, |ui| {
                        for (i, f) in items.iter().enumerate() { check_row(ui, &mut ticks[i], &crate::tools::leftover_label(f), &f[4]); }
                    });
                    ui.add_space(12.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::button(ui, "Move ticked to quarantine", Btn::Primary, ticks.iter().any(|t| *t), 200.0).clicked() { leftovers = Some(items.iter().zip(ticks.iter()).filter(|(_, t)| **t).map(|(f, _)| f[0].clone()).collect()); }
                        if theme::button(ui, "Leave them", Btn::Plain, true, 110.0).clicked() { leftovers = Some(Vec::new()); }
                        if theme::button(ui, "Tick all", Btn::Quiet, true, 0.0).clicked() { for t in ticks.iter_mut() { *t = true; } }
                    });
                }
                Dialog::Nvidia => { nv_act = crate::gpu::nvidia_dialog(ui, nv.as_ref(), nv_busy, &nv_note); }
                Dialog::Finish { mode, errors, notes, delta, note, restart } => {
                    ui.set_width(720.0);
                    ui.label(RichText::new(format!("{mode} finished")).font(semi(18.0)).color(TEXT));
                    ui.add_space(6.0);
                    let result = if *errors > 0 { format!("{errors} error(s). Open the output at the bottom (Show) or the log to see which step failed.") } else if *notes > 0 { format!("Completed with {notes} note(s); they are listed in the output.") } else { "Everything completed cleanly.".to_owned() };
                    ui.label(RichText::new(result).font(ui_font(12.5)).color(if *errors > 0 { DANGER } else { MUTED }));
                    ui.add_space(10.0);
                    for (k, v) in delta.iter() {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
                        ui.painter().text(Pos2::new(r.left(), r.center().y), Align2::LEFT_CENTER, k, ui_font(13.0), MUTED);
                        ui.painter().text(Pos2::new(r.left() + 162.0, r.center().y), Align2::LEFT_CENTER, v, semi(13.5), ACCENT_TEXT);
                    }
                    if !delta.is_empty() { ui.add(egui::Label::new(RichText::new(note.as_str()).font(ui_font(11.5)).color(FAINT)).wrap()); ui.add_space(10.0); }
                    ui.label(RichText::new(if *restart { "Some of what changed only takes effect after a restart.".to_owned() } else { format!("No restart needed. You can close {APP_NAME} now.") }).font(ui_font(13.0)).color(TEXT));
                    ui.label(RichText::new(format!("{APP_NAME} leaves nothing running once it's closed: no service, no tray icon, no startup entry.")).font(ui_font(11.5)).color(FAINT));
                    ui.add_space(16.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if *restart && theme::button(ui, "Restart now", Btn::Primary, true, 130.0).clicked() { after = Some("restart"); }
                        if theme::button(ui, &format!("Close {APP_NAME}"), if *restart { Btn::Plain } else { Btn::Primary }, true, 180.0).clicked() { after = Some("close"); }
                        if theme::button(ui, "Keep it open", Btn::Plain, true, 120.0).clicked() { after = Some("keep"); }
                        if changed_run.is_some() && theme::button(ui, "What changed", Btn::Quiet, true, 0.0).clicked() { after = Some("changed"); }
                        if !share.is_empty() && theme::button(ui, if copied { "Copied" } else { "Copy result" }, Btn::Quiet, true, 0.0).on_hover_text(share.as_str()).clicked() { copy = true; }
                    });
                }
                Dialog::Update => {
                    ui.set_width(600.0);
                    let u = update.clone().unwrap_or_default();
                    ui.label(RichText::new(format!("Version {} is available", u.version)).font(semi(18.0)).color(TEXT));
                    ui.label(RichText::new(format!("You have {VERSION}.")).font(ui_font(12.5)).color(MUTED));
                    ui.add_space(8.0);
                    egui::ScrollArea::vertical().max_height(320.0).auto_shrink([false, true]).show(ui, |ui| {
                        ui.add(egui::Label::new(RichText::new(if u.notes.is_empty() { "No notes were published with this version." } else { u.notes.as_str() }).font(ui_font(12.5)).color(TEXT)).wrap());
                    });
                    ui.add_space(8.0);
                    ui.add(egui::Label::new(RichText::new("Install downloads the installer from this app's GitHub page, checks it against the SHA-256 published with it, and runs it. Nothing is installed if the check fails.").font(ui_font(11.5)).color(FAINT)).wrap());
                    ui.add_space(14.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::button(ui, "Install", Btn::Primary, !u.url.is_empty() && !u.sha256.is_empty(), 120.0).clicked() { after = Some("install"); }
                        if theme::button(ui, "Open the GitHub page", Btn::Plain, true, 0.0).clicked() { after = Some("page"); }
                        if theme::button(ui, "Later", Btn::Plain, true, 90.0).clicked() { after = Some("keep"); }
                    });
                }
                Dialog::List { title, items } => {
                    ui.set_width(620.0);
                    ui.label(RichText::new(title.as_str()).font(semi(18.0)).color(TEXT));
                    ui.add_space(10.0);
                    egui::ScrollArea::vertical().max_height(440.0).auto_shrink([false, true]).show(ui, |ui| {
                        for (head, body) in items.iter() {
                            ui.label(RichText::new(*head).font(semi(13.0)).color(ACCENT_TEXT));
                            ui.add(egui::Label::new(RichText::new(*body).font(ui_font(12.5)).color(MUTED)).wrap());
                            ui.add_space(10.0);
                        }
                    });
                    ui.add_space(8.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| { if theme::button(ui, "Close", Btn::Primary, true, 100.0).clicked() { keep = false; } });
                }
                Dialog::Apps { keep: kept } => {
                    ui.set_width(560.0);
                    ui.label(RichText::new("Which apps go").font(semi(18.0)).color(TEXT));
                    ui.add(egui::Label::new(RichText::new("Ticked apps are uninstalled when Remove bloat apps is applied. Untick the ones you use. Your choice is remembered and the scan goes by it.").font(ui_font(12.0)).color(MUTED)).wrap());
                    ui.add_space(8.0);
                    let known = !here.is_empty();
                    let installed = |a: &(&str, &[&str])| a.1.iter().any(|p| here.contains(*p));
                    egui::ScrollArea::vertical().max_height((ui.ctx().screen_rect().height() - 320.0).clamp(200.0, 460.0)).auto_shrink([false, true]).show(ui, |ui| {
                        let mut list: Vec<&(&str, &[&str])> = crate::home::BLOAT_APPS.iter().collect();
                        list.sort_by_key(|a| !installed(a));
                        for a in list {
                            let mut go = !kept.contains(a.0);
                            if check_row(ui, &mut go, a.0, if !known { "" } else if installed(a) { "on this PC" } else { "not installed" }) { if go { kept.remove(a.0); } else { kept.insert(a.0.to_owned()); } }
                        }
                    });
                    ui.add_space(12.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::button(ui, "Save", Btn::Primary, true, 100.0).clicked() { apps = Some(kept.clone()); }
                        if theme::button(ui, "Cancel", Btn::Plain, true, 96.0).clicked() { keep = false; }
                        if theme::button(ui, if kept.is_empty() { "Untick all" } else { "Tick all" }, Btn::Quiet, true, 0.0).clicked() { if kept.is_empty() { *kept = crate::home::BLOAT_APPS.iter().map(|a| a.0.to_owned()).collect(); } else { kept.clear(); } }
                    });
                }
                Dialog::Setups { name } => {
                    ui.set_width(560.0);
                    ui.label(RichText::new("My setups").font(semi(18.0)).color(TEXT));
                    ui.add(egui::Label::new(RichText::new("Keep what you have switched on under a name and bring it back later. Loading one changes nothing on the PC until you press Apply.").font(ui_font(12.0)).color(MUTED)).wrap());
                    ui.add_space(10.0);
                    let n = saveable;
                    ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 36.0), Layout::left_to_right(Align::Center), |ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width() - 150.0, 34.0), Sense::hover());
                        ui.painter().rect_filled(r, 8.0, Color32::from_rgb(12, 14, 19));
                        ui.painter().rect_stroke(r, 8.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
                        let mut inner = ui.new_child(UiBuilder::new().max_rect(r.shrink2(Vec2::new(12.0, 7.0))).layout(Layout::left_to_right(Align::Center)));
                        let e = inner.add(egui::TextEdit::singleline(name).char_limit(40).hint_text(RichText::new("Name, for example Tournament").color(FAINT)).frame(false).desired_width(r.width() - 26.0).font(ui_font(12.5)));
                        let enter = e.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        let ok = n > 0 && !name.trim().is_empty();
                        let have = setups.iter().any(|s| s.0.eq_ignore_ascii_case(name.trim()));
                        if (theme::button(ui, if have { "Replace" } else { "Save" }, Btn::Primary, ok, 130.0).clicked() || enter) && ok { setup = Some(('s', name.trim().to_owned())); }
                    });
                    ui.label(RichText::new(if n == 0 { "Nothing is switched on yet, so there is nothing to save.".to_owned() } else { format!("{n} option{} switched on.", if n == 1 { "" } else { "s" }) }).font(ui_font(11.5)).color(FAINT));
                    ui.add_space(8.0);
                    egui::ScrollArea::vertical().max_height(300.0).auto_shrink([false, true]).show(ui, |ui| {
                        if setups.is_empty() { ui.label(RichText::new("No setups saved yet.").font(ui_font(12.5)).color(MUTED)); }
                        for (label, list) in &setups {
                            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 38.0), Layout::right_to_left(Align::Center), |ui| {
                                if theme::button(ui, "Delete", Btn::Quiet, true, 0.0).clicked() { setup = Some(('d', label.clone())); }
                                if theme::button(ui, "Load", Btn::Plain, true, 84.0).clicked() { setup = Some(('l', label.clone())); }
                                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                    ui.label(RichText::new(label.as_str()).font(semi(13.0)).color(TEXT));
                                    ui.label(RichText::new(format!("{} options", list.len())).font(ui_font(11.5)).color(FAINT));
                                });
                            });
                        }
                    });
                    ui.add_space(8.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| { if theme::button(ui, "Close", Btn::Plain, true, 100.0).clicked() { keep = false; } });
                }
                Dialog::KeepHz { hz, old, until } => {
                    ui.set_width(420.0);
                    let left = until.saturating_duration_since(std::time::Instant::now()).as_secs_f32();
                    ui.label(RichText::new(format!("Keep {} Hz?", crate::native::nominal(*hz))).font(semi(18.0)).color(TEXT));
                    ui.add_space(8.0);
                    ui.add(egui::Label::new(RichText::new(format!("The display is now running at {} Hz. If the picture looks right, keep it.", crate::native::nominal(*hz))).font(ui_font(12.5)).color(MUTED)).wrap());
                    ui.add_space(6.0);
                    ui.label(RichText::new(format!("Switching back in {} s", left.ceil() as u32)).font(ui_font(12.0)).color(WARN));
                    ui.add_space(16.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::button(ui, "Switch back", Btn::Plain, true, 110.0).clicked() { hz_act = Some((false, *hz, *old)); }
                        if theme::button(ui, "Keep", Btn::Primary, true, 110.0).clicked() { hz_act = Some((true, *hz, *old)); }
                    });
                    if left <= 0.0 && hz_act.is_none() { hz_act = Some((false, *hz, *old)); }
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
                }
                Dialog::Info { title, text } => {
                    ui.set_width(520.0);
                    ui.label(RichText::new(title.as_str()).font(semi(18.0)).color(TEXT));
                    ui.add_space(8.0);
                    long_text(ui, text);
                    ui.add_space(18.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| { if theme::button(ui, "OK", Btn::Primary, true, 100.0).clicked() { keep = false; } });
                }
                Dialog::Match { close, stop, extra, rec } => {
                    ui.set_width(600.0);
                    ui.label(RichText::new("Match mode").font(semi(18.0)).color(TEXT));
                    ui.add(egui::Label::new(RichText::new("The lowest counts until the next restart. Tick the programs to close; your choice is remembered for next time. Leave your game and voice chat unticked.").font(ui_font(12.5)).color(MUTED)).wrap());
                    ui.add_space(8.0);
                    egui::ScrollArea::vertical().max_height(430.0).auto_shrink([false, true]).show(ui, |ui| {
                        ui.label(RichText::new("CLOSE THESE PROGRAMS").font(semi(10.0)).color(FAINT));
                        if programs.is_empty() { ui.label(RichText::new("No background program is running that can be closed.").font(ui_font(12.0)).color(MUTED)); }
                        for f in &programs {
                            let n: u32 = f[2].parse().unwrap_or(0);
                            let role = match f.get(7).map(|s| s.as_str()).unwrap_or("") { "overlay" => "draws overlays  \u{b7}  ", "sensors" => "polls sensors  \u{b7}  ", "" => "", _ => "lighting  \u{b7}  " };
                            let right = format!("{role}{n} process{}  \u{b7}  {:.0} MB", if n == 1 { "" } else { "es" }, f[3].parse::<f64>().unwrap_or(0.0) / 1048576.0);
                            let mut on = close.contains(&f[0]);
                            if check_row(ui, &mut on, if f[1].is_empty() { &f[0] } else { &f[1] }, &right) { if on { close.insert(f[0].clone()); } else { close.remove(&f[0]); } }
                        }
                        ui.add_space(8.0);
                        ui.label(RichText::new("AND UNTIL THE NEXT RESTART").font(semi(10.0)).color(FAINT));
                        if services.is_empty() {
                            *stop = false;
                            ui.label(RichText::new("No service is left to stop: everything a match does not need is already off.").font(ui_font(12.0)).color(MUTED));
                        } else {
                            check_row(ui, stop, &format!("Stop {} service{} a match does not need", services.len(), if services.len() == 1 { "" } else { "s" }), "");
                            let names: Vec<&str> = services.iter().map(|s| if s[1].is_empty() { s[0].as_str() } else { s[1].as_str() }).collect();
                            ui.horizontal(|ui| { ui.add_space(30.0); ui.add(egui::Label::new(RichText::new(format!("{}.", names.join(", "))).font(ui_font(11.5)).color(FAINT)).wrap()); });
                            for h in &helpers {
                                let mut on = extra.contains(&h[0]);
                                if check_row(ui, &mut on, &format!("Also stop {}", if h[1].is_empty() { &h[0] } else { &h[1] }), "helper service") { if on { extra.insert(h[0].clone()); } else { extra.remove(&h[0]); } }
                            }
                            check_row(ui, rec, "Note what happens in the background while I play", "shown afterwards");
                        }
                    });
                    ui.add_space(6.0);
                    ui.add(egui::Label::new(RichText::new("A program is asked to close first and ended after three seconds if it has not. Unsaved work in it is lost if it does not stop to ask.").font(ui_font(11.5)).color(WARN)).wrap());
                    ui.add_space(12.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::button(ui, "Cancel", Btn::Plain, true, 90.0).clicked() { keep = false; }
                        if theme::button(ui, "Start match mode", Btn::Primary, true, 150.0).clicked() {
                            let shown: Vec<&String> = programs.iter().map(|f| &f[0]).collect();
                            start_match = Some((close.iter().filter(|k| shown.contains(k)).cloned().collect(), *stop, if *stop { extra.iter().filter(|k| helpers.iter().any(|h| &h[0] == *k)).cloned().collect() } else { Vec::new() }, *rec));
                        }
                    });
                }
            }
        });
        if modal.should_close() && start_match.is_none() && leftovers.is_none() && !matches!(dialog, Dialog::Leftovers { .. } | Dialog::KeepHz { .. }) { if let Dialog::Confirm { then, .. } = &dialog { if act.is_none() { act = Some((false, then.clone())); } } else { keep = false; } }
        for (sw, on) in flips {
            self.set(sw, on);
            if on { if let Some(p) = catalog::feature(sw).and_then(|f| catalog::feature(f.parent)) { self.set(p.sw, true); } }
            else { for c in FEATURES.iter().filter(|c| c.parent == sw) { self.sel.insert(c.sw, false); } }
            self.save_settings();
        }
        if let Some(list) = apps { self.set_keep_apps(ctx, list); return; }
        if let Some((what, name)) = setup {
            match what { 's' => self.save_setup(&name), 'd' => self.delete_setup(&name), _ => { self.load_setup(&name); return; } }
            self.dialog = Some(Dialog::Setups { name: String::new() });
            return;
        }
        if let Some((keep_it, hz, old)) = hz_act { self.keep_hz(keep_it, hz, old); return; }
        if copy { ctx.copy_text(self.share_text.clone()); self.share_copied = true; }
        match after {
            Some("restart") => { self.confirmed(ctx, Pending::RestartWindows); return; }
            Some("close") => { self.save_settings(); ctx.send_viewport_cmd(egui::ViewportCommand::Close); return; }
            Some("install") => { self.install_update(); return; }
            Some("changed") => { if let Some(i) = changed_run { self.show_run(i); } return; }
            Some("page") => { crate::native::open_url(&crate::updater::page()); return; }
            Some(_) => return,
            None => {}
        }
        match nv_act {
            Some(crate::gpu::NvAct::Close) => return,
            Some(crate::gpu::NvAct::Apply(a)) => self.nv_start("set", Some(a), "Writing the driver settings..."),
            Some(crate::gpu::NvAct::Undo) => self.nv_start("undo", None, "Putting the previous values back..."),
            None => {}
        }
        if let Some(picked) = leftovers { self.leftovers_answer(ctx, picked); }
        else if let Some((close, stop, extra, rec)) = start_match { self.start_match(ctx, close, stop, extra, rec); }
        else if let Some((yes, then)) = act { if yes { self.confirmed(ctx, then); } else { self.declined(then); } }
        else if preview { self.preview(ctx); }
        else if keep { self.dialog = Some(dialog); }
    }
}

fn long_text(ui: &mut Ui, text: &str) {
    let max = (ui.ctx().screen_rect().height() - 260.0).max(180.0);
    egui::ScrollArea::vertical().id_salt("dialog-text").max_height(max).auto_shrink([false, true]).show(ui, |ui| {
        ui.add(egui::Label::new(RichText::new(text).font(ui_font(12.5)).color(MUTED)).wrap());
    });
}

fn row(ui: &mut Ui, left: &str, right: &str, col: Color32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(left).font(ui_font(12.5)).color(col));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| { ui.add_space(10.0); ui.label(RichText::new(right).font(ui_font(11.5)).color(FAINT)); });
    });
}

fn check_row(ui: &mut Ui, on: &mut bool, label: &str, right: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
    let p = ui.painter().clone();
    if resp.hovered() { p.rect_filled(rect, 6.0, NAV_HOVER); }
    let b = Rect::from_center_size(Pos2::new(rect.left() + 13.0, rect.center().y), Vec2::splat(16.0));
    if *on {
        p.rect_filled(b, 4.0, ACCENT);
        p.add(egui::Shape::line(vec![b.min + Vec2::new(3.5, 8.5), b.min + Vec2::new(6.8, 11.5), b.min + Vec2::new(12.5, 4.8)], Stroke::new(1.8_f32, ACCENT_INK)));
    } else { p.rect_stroke(b, 4.0, Stroke::new(1.2_f32, MUTED), StrokeKind::Inside); }
    p.text(Pos2::new(rect.left() + 30.0, rect.center().y), Align2::LEFT_CENTER, label, ui_font(12.5), TEXT);
    if !right.is_empty() { p.text(Pos2::new(rect.right() - 8.0, rect.center().y), Align2::RIGHT_CENTER, right, ui_font(11.5), FAINT); }
    let clicked = resp.on_hover_cursor(CursorIcon::PointingHand).clicked();
    if clicked { *on = !*on; }
    clicked
}

fn tab_name(name: &str, short: bool) -> String { if short { name.split(" & ").next().unwrap_or(name).to_owned() } else { name.to_owned() } }

fn tab_count(tweaks: bool, (n, all): (usize, usize), narrowed: bool, short: bool) -> String {
    if !tweaks || n == 0 && !narrowed { String::new() } else if short { n.to_string() } else { format!("{n}/{all}") }
}

fn menu_item(ui: &mut Ui, name: &str, what: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width().max(320.0), 42.0), Sense::click());
    if resp.hovered() { ui.painter().rect_filled(rect, 8.0, NAV_ON); }
    ui.painter().text(Pos2::new(rect.left() + 12.0, rect.top() + 13.0), Align2::LEFT_CENTER, name, semi(12.5), TEXT);
    ui.painter().text(Pos2::new(rect.left() + 12.0, rect.top() + 29.0), Align2::LEFT_CENTER, what, ui_font(11.0), FAINT);
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn segmented(ui: &mut Ui, value: &mut usize, labels: &[&str]) { segmented_id(ui, "seg", value, labels) }

pub fn segmented_id(ui: &mut Ui, id: &str, value: &mut usize, labels: &[&str]) {
    let widths: Vec<f32> = labels.iter().map(|l| ui.painter().layout_no_wrap((*l).to_owned(), ui_font(12.0), TEXT).size().x + 26.0).collect();
    let total: f32 = widths.iter().sum::<f32>() + 6.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total, 32.0), Sense::hover());
    let p = ui.painter().clone();
    p.rect_filled(rect, 9.0, CARD);
    p.rect_stroke(rect, 9.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
    let mut x = rect.left() + 3.0;
    for (i, l) in labels.iter().enumerate() {
        let r = Rect::from_min_size(Pos2::new(x, rect.top() + 3.0), Vec2::new(widths[i], 26.0));
        let resp = ui.interact(r, Id::new((id, i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let active = *value == i;
        if active { p.rect_filled(r, 7.0, ACCENT); }
        p.text(r.center(), Align2::CENTER_CENTER, *l, if active { semi(12.0) } else { ui_font(12.0) }, if active { ACCENT_INK } else if resp.hovered() { TEXT } else { MUTED });
        if resp.clicked() { *value = i; }
        x += widths[i];
    }
}

fn drag_area(ui: &mut Ui, rect: Rect, id: &str) {
    let resp = ui.interact(rect, Id::new(id), Sense::click_and_drag());
    if resp.double_clicked() {
        let maxed = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!maxed));
    } else if resp.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
}

fn resize_edges(ctx: &egui::Context) {
    use egui::viewport::ResizeDirection as D;
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) { return; }
    let full = ctx.screen_rect();
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else { return };
    let m = 5.0;
    let (l, r, t, b) = (pos.x < full.left() + m, pos.x > full.right() - m, pos.y < full.top() + m, pos.y > full.bottom() - m);
    let dir = match (l, r, t, b) {
        (true, _, true, _) => Some((D::NorthWest, CursorIcon::ResizeNwSe)), (_, true, true, _) => Some((D::NorthEast, CursorIcon::ResizeNeSw)),
        (true, _, _, true) => Some((D::SouthWest, CursorIcon::ResizeNeSw)), (_, true, _, true) => Some((D::SouthEast, CursorIcon::ResizeNwSe)),
        (true, ..) => Some((D::West, CursorIcon::ResizeHorizontal)), (_, true, ..) => Some((D::East, CursorIcon::ResizeHorizontal)),
        (_, _, true, _) => Some((D::North, CursorIcon::ResizeVertical)), (_, _, _, true) => Some((D::South, CursorIcon::ResizeVertical)),
        _ => None,
    };
    if let Some((d, cursor)) = dir {
        ctx.set_cursor_icon(cursor);
        if ctx.input(|i| i.pointer.primary_pressed()) { ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(d)); }
    }
}
