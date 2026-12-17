//! The Mouse section: OpenMouse's control panel, the polling test, and the latency budget.
use crate::app::App;
use crate::pages::action_card;
use crate::theme::{self, *};
use crate::theme::Kind as Btn;
use crate::{panel, sys};
use eframe::egui::{self, Align2, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};
use std::sync::mpsc::{channel, Receiver};

#[derive(Clone, Default)]
pub struct PollStats { pub reports: usize, pub rate: f64, pub nominal: f64, pub median_ms: f64, pub p99_ms: f64, pub late: usize, pub moving_secs: f64, pub coarse: bool, pub verdict: String }

/// Kept apart from the capture so it can be checked with made-up time stamps. `ticks` are seconds.
pub fn analyse(ticks: &[f64]) -> PollStats {
    let mut s = PollStats { reports: ticks.len(), ..Default::default() };
    if ticks.len() < 200 { s.verdict = "Not enough movement. Keep the mouse moving in circles for the whole test.".into(); return s; }
    let gaps: Vec<f64> = ticks.windows(2).map(|w| (w[1] - w[0]) * 1000.0).collect();
    // a gap over 20 ms is the hand stopping, not a late report
    let moving: Vec<f64> = gaps.iter().copied().filter(|g| *g <= 20.0).collect();
    if moving.len() < 150 { s.verdict = "Not enough continuous movement.".into(); return s; }
    let total: f64 = moving.iter().sum();
    s.moving_secs = total / 1000.0;
    s.rate = moving.len() as f64 / s.moving_secs;
    let mut sorted = moving.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    s.median_ms = sorted[sorted.len() / 2];
    s.p99_ms = sorted[(sorted.len() as f64 * 0.99) as usize];
    // the nominal rate is the standard one nearest the average
    let mut best = f64::MAX;
    for r in [125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0] { let d = (s.rate / r).ln().abs(); if d < best { best = d; s.nominal = r; } }
    s.coarse = s.nominal > 2000.0;
    let step = 1000.0 / s.nominal;
    s.late = moving.iter().filter(|g| **g > step * 1.8).count();
    let late_pct = 100.0 * s.late as f64 / moving.len() as f64;
    s.verdict = if s.rate < s.nominal * 0.9 { format!("Averaging {:.0} reports a second against a nominal {:.0}: reports are being dropped or merged.", s.rate, s.nominal) }
        else if !s.coarse && late_pct > 1.0 { format!("{late_pct:.1}% of reports arrived a full interval late or more: polling is unsteady.") }
        else { format!("Steady at about {:.0} Hz.", s.nominal) };
    s
}

/// Counts raw mouse reports for `secs` seconds on a thread of its own and sends back the time stamps.
pub fn capture(ctx: &egui::Context, secs: f32) -> Receiver<Result<Vec<f64>, String>> {
    let (tx, rx) = channel();
    let ctx = ctx.clone();
    std::thread::spawn(move || { let _ = tx.send(raw::capture(secs)); ctx.request_repaint(); });
    rx
}

#[cfg(windows)]
mod raw {
    use std::ptr::{null, null_mut};
    use std::time::{Duration, Instant};
    use windows_sys::Win32::UI::Input::{GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RIDEV_INPUTSINK, RIDEV_REMOVE, RID_INPUT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, DispatchMessageW, MsgWaitForMultipleObjects, PeekMessageW, HWND_MESSAGE, MSG, PM_REMOVE, QS_ALLINPUT, WM_INPUT};

    pub fn capture(secs: f32) -> Result<Vec<f64>, String> {
        unsafe {
            // a message-only window: raw input needs somewhere to be delivered, and this keeps it off the app's own window
            let class: Vec<u16> = "Static\0".encode_utf16().collect();
            let hwnd = CreateWindowExW(0, class.as_ptr(), null(), 0, 0, 0, 0, 0, HWND_MESSAGE, null_mut(), null_mut(), null());
            if hwnd.is_null() { return Err("Windows would not create the listening window.".into()); }
            let dev = RAWINPUTDEVICE { usUsagePage: 1, usUsage: 2, dwFlags: RIDEV_INPUTSINK, hwndTarget: hwnd };
            if RegisterRawInputDevices(&dev, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32) == 0 { DestroyWindow(hwnd); return Err("Windows refused the raw-input registration, so the mouse could not be counted.".into()); }
            let start = Instant::now();
            let end = start + Duration::from_secs_f32(secs);
            let mut ticks: Vec<f64> = Vec::with_capacity(1 << 16);
            let mut msg: MSG = std::mem::zeroed();
            while Instant::now() < end {
                while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    if msg.message == WM_INPUT {
                        let mut ri: RAWINPUT = std::mem::zeroed();
                        let mut size = std::mem::size_of::<RAWINPUT>() as u32;
                        let got = GetRawInputData(msg.lParam as HRAWINPUT, RID_INPUT, &mut ri as *mut _ as *mut _, &mut size, std::mem::size_of::<RAWINPUTHEADER>() as u32);
                        if got != u32::MAX && ri.header.dwType == 0 && (ri.data.mouse.lLastX != 0 || ri.data.mouse.lLastY != 0) { ticks.push(start.elapsed().as_secs_f64()); }
                    }
                    DispatchMessageW(&msg);
                }
                let left = end.saturating_duration_since(Instant::now()).as_millis().min(20) as u32;
                MsgWaitForMultipleObjects(0, null(), 0, left, QS_ALLINPUT);
            }
            let off = RAWINPUTDEVICE { usUsagePage: 1, usUsage: 2, dwFlags: RIDEV_REMOVE, hwndTarget: null_mut() };
            RegisterRawInputDevices(&off, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32);
            DestroyWindow(hwnd);
            Ok(ticks)
        }
    }
}

#[cfg(not(windows))]
mod raw {
    /// The test rig has no raw input: a made-up 1000 Hz stream with two late reports, so the page can be exercised.
    pub fn capture(secs: f32) -> Result<Vec<f64>, String> {
        std::thread::sleep(std::time::Duration::from_secs_f32(secs.min(1.5)));
        if std::env::var("EVENTHORIZON_FAKE_POLL").is_err() { return Err("Raw mouse input is only available on Windows.".into()); }
        let mut t = 0.0; let mut v = Vec::new();
        for i in 0..4000 { t += if i == 900 || i == 2500 { 0.0031 } else { 0.001 }; v.push(t); }
        Ok(v)
    }
}

pub struct BudgetRow { pub stage: &'static str, pub ms: f64, pub known: bool, pub detail: String }

/// Averages from the standard model of the input-to-photon chain. Not a measurement.
pub fn budget(polling: f64, fps: f64, refresh: f64) -> Vec<BudgetRow> {
    let frame = if fps > 0.0 { 1000.0 / fps } else { 0.0 };
    let scan = if refresh > 0.0 { 1000.0 / refresh } else { 0.0 };
    vec![
        BudgetRow { stage: "Mouse report", ms: 500.0 / polling, known: true, detail: format!("on average half of one {polling:.0} Hz interval") },
        BudgetRow { stage: "Waiting for the game to read input", ms: frame / 2.0, known: true, detail: format!("half a frame at {fps:.0} fps") },
        BudgetRow { stage: "Simulating and drawing the frame", ms: frame, known: true, detail: "about one frame, with Reflex or a frame cap keeping the queue empty".into() },
        BudgetRow { stage: "Screen drawing down to the middle", ms: scan / 2.0, known: refresh > 0.0, detail: if refresh > 0.0 { format!("half a refresh at {refresh:.0} Hz") } else { "refresh rate unknown".into() } },
        BudgetRow { stage: "The panel itself", ms: 0.0, known: false, detail: "processing and pixel response: depends on the monitor".into() },
    ]
}

const FPS: [f64; 7] = [144.0, 240.0, 360.0, 400.0, 500.0, 600.0, 800.0];
const RATES: [f64; 5] = [500.0, 1000.0, 2000.0, 4000.0, 8000.0];

impl App {
    // ---------------------------------------------------------------- Mouse > OpenMouse

    pub fn mouse_start(&mut self) {
        match omlink::start(panel::ASSETS) {
            Ok(()) => { self.mouse_on = true; self.mouse_err.clear(); self.status = "OpenMouse is running. It stops when you leave this tab.".into(); }
            Err(e) => { self.mouse_on = false; self.mouse_err = e.clone(); self.status = e; }
        }
    }
    pub fn mouse_stop(&mut self) {
        self.web = None;
        omlink::stop();
        self.mouse_on = false;
    }

    pub fn openmouse_page(&mut self, ui: &mut Ui) {
        let area = ui.max_rect();
        self.web_rect = None;
        if !self.mouse_on {
            self.page_scroll(ui, "openmouse", |app, ui| {
                ui.add(egui::Label::new(RichText::new("DPI, polling rate, lift-off distance, debounce, motion sync and the rest of what lives inside the mouse. These move input delay more than any Windows setting.").font(ui_font(12.5)).color(MUTED)).wrap());
                ui.add_space(10.0);
                if action_card(ui, "om", "OpenMouse",
                    "Use it to set up the mouse without the vendor's software running in the background.\nThis is OpenMouse's own control panel, running inside Event Horizon. The link to the mouse starts when you press the button and stops when you leave this tab: nothing sits in the tray and nothing starts with Windows. Close the vendor's software first (Razer Synapse, G HUB...), or the two fight over the mouse.",
                    "Open OpenMouse", true) { app.mouse_start(); }
                if !app.mouse_err.is_empty() { ui.add_space(4.0); ui.add(egui::Label::new(RichText::new(app.mouse_err.as_str()).font(ui_font(12.0)).color(WARN)).wrap()); }
                ui.add_space(12.0);
                ui.label(RichText::new("CREDIT").font(semi(10.0)).color(FAINT));
                ui.add(egui::Label::new(RichText::new(format!("OpenMouse {} ({}) is free software by the OpenMouse Project, licensed AGPL-3.0-or-later. Event Horizon carries its control panel unmodified and is open source under the same licence because of it. The link to the mouse is the HID code of OpenMouse Bridge {} (MIT).", panel::VERSION, panel::COMMIT, omlink::BRIDGE_VERSION)).font(ui_font(12.0)).color(MUTED)).wrap());
                if theme::link(ui, "github.com/OpenMouse-Project/openmouse").clicked() { crate::native::open_url("https://github.com/OpenMouse-Project/openmouse"); }
            });
            return;
        }
        // running: a slim strip, and the panel fills the rest
        let p = ui.painter().clone();
        let strip = Rect::from_min_size(area.min, Vec2::new(area.width(), 44.0));
        p.rect_filled(strip, 0.0, WINDOW);
        p.circle_filled(Pos2::new(strip.left() + 34.0, strip.center().y), 3.5, GOOD);
        let n = omlink::open_devices();
        let state = if !omlink::panel_connected() { "waiting for the panel".to_owned() } else if n == 0 { "connected, no mouse open yet".to_owned() } else { format!("{n} device{} open", if n == 1 { "" } else { "s" }) };
        p.text(Pos2::new(strip.left() + 46.0, strip.center().y), Align2::LEFT_CENTER, format!("OpenMouse is running  \u{b7}  {state}"), ui_font(12.5), MUTED);
        let mut row = ui.new_child(egui::UiBuilder::new().max_rect(strip.shrink2(Vec2::new(24.0, 5.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
        if theme::button(&mut row, "Close", Btn::Plain, true, 80.0).clicked() { self.mouse_stop(); self.status = "OpenMouse closed. The link to the mouse is off.".into(); return; }
        if theme::button(&mut row, "Open in browser", Btn::Plain, true, 0.0).on_hover_text("The same panel in your default browser. The link stays on while this tab is open.").clicked() { crate::native::open_url(&omlink::url()); }
        if theme::button(&mut row, "Reload", Btn::Quiet, true, 0.0).clicked() { if let Some(w) = &self.web { w.reload(&omlink::url()); } }
        let body = Rect::from_min_max(Pos2::new(area.left(), strip.bottom()), area.max);
        self.web_rect = Some(body);
        if self.web.is_none() {
            // not embedded (yet, or not possible here): say where the panel is
            p.rect_filled(body, 0.0, WINDOW);
            let c = body.center();
            let msg = if self.web_err.is_empty() { "Opening the panel...".to_owned() } else { format!("The panel could not be shown inside the window ({}).", self.web_err) };
            p.text(Pos2::new(c.x, c.y - 30.0), Align2::CENTER_CENTER, msg, ui_font(12.5), if self.web_err.is_empty() { MUTED } else { WARN });
            if !self.web_err.is_empty() {
                p.text(Pos2::new(c.x, c.y - 8.0), Align2::CENTER_CENTER, format!("It is running at {} and works in any browser: press Open in browser.", omlink::url()), ui_font(12.5), MUTED);
            }
        }
    }

    /// Creates, moves and hides the embedded panel. Called once per frame, after the page has been laid out.
    pub fn sync_web(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        let here = self.tab().kind == crate::catalog::Kind::OpenMouse;
        if self.mouse_on && !here { self.mouse_stop(); self.status = "OpenMouse closed: the link to the mouse only runs while its tab is open.".into(); return; }
        if !self.mouse_on { return; }
        let scale = ctx.pixels_per_point();
        // the page was not drawn this frame (search results are showing instead): nothing to sit over
        let Some(rect) = self.web_rect.take() else { if let Some(w) = &mut self.web { w.show(false); } return };
        // a native view sits above everything egui draws, so it steps aside for dialogs, open menus and the opening
        let visible = self.dialog.is_none() && !self.intro && !ctx.memory(|m| m.any_popup_open());
        if self.web.is_none() && self.web_err.is_empty() {
            match crate::webpanel::WebPanel::new(frame, &omlink::url(), rect, scale) {
                Ok(w) => self.web = Some(w),
                Err(e) => self.web_err = e,
            }
        }
        if let Some(w) = &mut self.web { w.place(rect, scale, visible); }
    }

    // ---------------------------------------------------------------- Mouse > Polling

    pub fn polling_page(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        // a finished capture?
        if let Some(rx) = &self.poll_rx {
            if let Ok(result) = rx.try_recv() {
                self.poll_rx = None;
                match result {
                    Ok(ticks) => {
                        let s = analyse(&ticks);
                        let mut text = s.verdict.clone();
                        if s.rate > 0.0 {
                            self.poll_hz = s.nominal;
                            text.push_str(&format!("\n{:.0} reports a second on average over {:.1} s of movement{}", s.rate, s.moving_secs,
                                if s.coarse { ". Above 2000 Hz single gaps cannot be timed from here, so only the average is shown.".to_owned() } else { format!(", typical gap {:.2} ms, slowest 1% {:.2} ms.", s.median_ms, s.p99_ms) }));
                            if s.nominal >= 4000.0 { text.push_str("\nAt this rate, switch on Raw Input Buffer in games that offer it (VALORANT does)."); }
                        }
                        self.poll_text = text;
                    }
                    Err(e) => self.poll_text = e,
                }
            }
        }
        self.page_scroll(ui, "polling", |app, ui| {
            ui.add(egui::Label::new(RichText::new("What the mouse really delivers, and what it is plugged into. The mouse's own settings are on the OpenMouse tab; the Windows-side options are under Tweaks > Input & latency.").font(ui_font(12.5)).color(MUTED)).wrap());
            ui.add_space(10.0);
            let running = app.poll_rx.is_some();
            let text = if running { "Counting... move the mouse in fast circles for five seconds.".to_owned() } else if app.poll_text.is_empty() {
                "Use it to confirm the mouse delivers the rate it is set to, and to catch a receiver that drops reports.\nPress Test, then move the mouse in fast circles for five seconds. It counts the reports that really arrive and shows the average rate and whether any come late or go missing. The result also feeds the Latency tab.".to_owned() } else { app.poll_text.clone() };
            if action_card(ui, "poll", "Polling test", &text, if running { "Testing" } else { "Test" }, !running) { app.poll_rx = Some(capture(&ctx, 5.0)); }
            for tool in crate::pages::LAB.iter().filter(|t| t.page == "mouse") { app.tool_card(ui, &ctx, tool); }
        });
    }

    // ---------------------------------------------------------------- Mouse > Latency

    pub fn latency_page(&mut self, ui: &mut Ui) {
        self.page_scroll(ui, "latency", |app, ui| {
            ui.add(egui::Label::new(RichText::new("Where the time goes between moving the mouse and the middle of the screen changing. These are averages from the standard model, not measurements: use them to see which part is worth changing.").font(ui_font(12.5)).color(MUTED)).wrap());
            ui.add_space(10.0);
            let refresh = sys::refresh_hz() as f64;
            let measured = app.poll_hz > 0.0;
            let polling = if measured { app.poll_hz } else { app.budget_rate };
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 34.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.label(RichText::new("Frame rate").font(ui_font(11.5)).color(FAINT));
                let mut i = FPS.iter().position(|f| *f == app.budget_fps).unwrap_or(3);
                crate::ui::segmented_id(ui, "fps", &mut i, &["144", "240", "360", "400", "500", "600", "800"]);
                app.budget_fps = FPS[i];
                ui.add_space(14.0);
                ui.label(RichText::new("Polling").font(ui_font(11.5)).color(FAINT));
                if measured { ui.label(RichText::new(format!("{:.0} Hz, measured", app.poll_hz)).font(ui_font(12.0)).color(ACCENT_TEXT)); }
                else {
                    let mut r = RATES.iter().position(|f| *f == app.budget_rate).unwrap_or(1);
                    crate::ui::segmented_id(ui, "rate", &mut r, &["500", "1000", "2000", "4000", "8000"]);
                    app.budget_rate = RATES[r];
                }
            });
            ui.add_space(8.0);
            let rows = budget(polling, app.budget_fps, refresh);
            let total: f64 = rows.iter().filter(|r| r.known).map(|r| r.ms).sum();
            let longest = rows.iter().filter(|r| r.known).map(|r| r.ms).fold(0.0, f64::max).max(0.001);
            for r in &rows {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::hover());
                let p = ui.painter().clone();
                p.rect_filled(rect, 8.0, CARD);
                p.rect_stroke(rect, 8.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
                p.text(Pos2::new(rect.left() + 16.0, rect.top() + 15.0), Align2::LEFT_CENTER, r.stage, semi(12.5), TEXT);
                p.text(Pos2::new(rect.left() + 16.0, rect.top() + 32.0), Align2::LEFT_CENTER, &r.detail, ui_font(11.5), MUTED);
                let value = if r.known { format!("{:.2} ms", r.ms) } else { "not known".to_owned() };
                p.text(Pos2::new(rect.right() - 16.0, rect.center().y), Align2::RIGHT_CENTER, value, semi(13.0), if r.known { ACCENT_TEXT } else { FAINT });
                if r.known {
                    // a bar for its share, so the biggest part is obvious
                    let track = Rect::from_min_size(Pos2::new(rect.right() - 330.0, rect.center().y - 2.0), Vec2::new(210.0, 4.0));
                    p.rect_filled(track, 2.0, BORDER);
                    p.rect_filled(Rect::from_min_size(track.min, Vec2::new(210.0 * (r.ms / longest) as f32, 4.0)), 2.0, ACCENT);
                }
                ui.add_space(0.0);
            }
            ui.add_space(8.0);
            ui.label(RichText::new(format!("About {total:.1} ms before the panel.")).font(semi(15.0)).color(TEXT));
            ui.add(egui::Label::new(RichText::new(format!("{}A game that Windows composites instead of flipping straight to the screen adds one more refresh{}.",
                if measured { "" } else { "Polling is your pick above until you run the test on the Polling tab. " },
                if refresh > 0.0 { format!(" ({:.1} ms)", 1000.0 / refresh) } else { String::new() })).font(ui_font(12.0)).color(MUTED)).wrap());
        });
    }
}
