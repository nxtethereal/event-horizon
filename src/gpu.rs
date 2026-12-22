//! Tweaks > GPU: the two cards that act straight away, the display's refresh rate and the NVIDIA driver settings window.
use crate::app::{App, Dialog};
use crate::nvidia;
use crate::pages::action_card;
use crate::theme::*;
use crate::{native, theme};
use crate::theme::Kind as Btn;
use eframe::egui::{self, Align, Color32, Layout, Pos2, RichText, Sense, Ui, Vec2};
use std::time::{Duration, Instant};

impl App {
    /// The primary display, re-read every few seconds while something is looking at it.
    pub fn display(&mut self) -> &native::Display {
        if self.display.is_none() || self.display_read.elapsed() > Duration::from_secs(4) { self.display = Some(native::display()); self.display_read = Instant::now(); }
        self.display.as_ref().unwrap()
    }
    pub fn display_line(&mut self) -> String {
        let d = self.display();
        if !d.ok { return "Not readable".into(); }
        format!("{} \u{d7} {} at {} Hz{}", d.width, d.height, native::nominal(d.hz), if d.max_hz > d.hz + 1 { format!("   (supports {} Hz)", native::nominal(d.max_hz)) } else { String::new() })
    }

    pub fn gpu_cards(&mut self, ui: &mut Ui) {
        let (ok, w, h, hz, max) = { let d = self.display(); (d.ok, d.width, d.height, d.hz, d.max_hz) };
        if !ok {
            action_card(ui, "hz", "Refresh rate", "Could not read the display mode on this PC. Check it by hand: Settings > System > Display > Advanced display.", "Unavailable", false);
        } else if max > hz + 1 {
            let text = format!("Your main display is running below what it supports at {w} \u{d7} {h}. Every frame above {hz} FPS is being thrown away, and each one you do see is older than it needs to be. This is the single biggest latency fix on this tab. You get 12 seconds to confirm the picture is fine, otherwise it switches back by itself.");
            if action_card(ui, "hz", &format!("Refresh rate: {} Hz, but this display does {} Hz", native::nominal(hz), native::nominal(max)), &text, &format!("Switch to {} Hz", native::nominal(max)), self.dialog.is_none()) { self.switch_refresh(); }
        } else {
            action_card(ui, "hz", &format!("Refresh rate: {} Hz", native::nominal(hz)), &format!("Your main display is already running at the highest refresh rate it offers at {w} \u{d7} {h}. Other monitors: check Settings > System > Display > Advanced display."), "At maximum", false);
        }
        if self.gpu_vendor == "nvidia" && action_card(ui, "nvdrv", "NVIDIA driver settings", "Use it once after a driver install, which can reset these.\nReads the global settings from NVIDIA Control Panel (power management mode, Low Latency Mode, shader cache size, V-Sync, frame cap) and sets the four that matter in one go. The previous values are kept and can be put back.", "Open", true) {
            self.open_nvidia();
        }
    }

    pub fn open_nvidia(&mut self) {
        self.nv = None;
        self.dialog = Some(Dialog::Nvidia);
        self.nv_start("read", None, "Reading the driver settings...");
    }

    fn switch_refresh(&mut self) {
        let d = native::display();
        if !d.ok || d.max_hz <= d.hz + 1 { self.display = Some(d); return; }
        let (old, new) = (d.hz, d.max_hz);
        match native::set_refresh(new) {
            Err(e) => self.status = format!("Could not switch to {new} Hz: {e}."),
            Ok(()) => { self.dialog = Some(Dialog::KeepHz { hz: new, old, until: Instant::now() + Duration::from_secs(12) }); }
        }
        self.display = None;
    }

    /// The answer to "Keep 360 Hz?", or the 12 seconds running out.
    pub fn keep_hz(&mut self, keep: bool, hz: u32, old: u32) {
        if keep { self.status = format!("Display now runs at {} Hz. Set your in-game FPS cap and refresh rate to match.", native::nominal(hz)); }
        else {
            self.status = match native::set_refresh(old) { Ok(()) => format!("Switched back to {} Hz.", native::nominal(old)), Err(e) => format!("Could not switch back automatically ({e}). Use Settings > System > Display > Advanced display.") };
        }
        self.display = None;
    }

    // ---------------------------------------------------------------- NVIDIA driver settings

    pub fn nv_start(&mut self, verb: &'static str, argument: Option<String>, message: &str) {
        if self.nv_rx.is_some() { return; }
        self.nv_note = (message.to_owned(), MUTED);
        let (tx, rx) = std::sync::mpsc::channel();
        self.nv_rx = Some(rx);
        std::thread::spawn(move || { let st = nvidia::run(verb, argument.as_deref()); let _ = tx.send((verb, st)); });
    }

    /// A helper run has come back: show what the driver now says.
    pub fn nv_pump(&mut self) {
        let Some(rx) = &self.nv_rx else { return };
        let Ok((verb, st)) = rx.try_recv() else { return };
        self.nv_rx = None;
        self.nv_note = if let Some(e) = &st.error { (e.clone(), WARN) }
            else if !st.failures.is_empty() { (format!("Not everything was accepted: {}.", st.failures.join("; ")), WARN) }
            else {
                let all = st.all_ok();
                match verb {
                    "set" => if all { ("Written and read back from the driver. Restart any game that is running for it to take effect.".into(), GOOD) } else { ("Written, but the driver reports a different value for at least one setting.".into(), WARN) },
                    "undo" => ("The previous values are back.".into(), GOOD),
                    _ => (if all { "All four suggested settings are already in place." } else { "Read from the driver. Nothing has been changed." }.into(), MUTED),
                }
            };
        self.nv = Some(st);
    }
}

/// name on the left, current value on the right, suggestion and reason underneath
fn nv_row(ui: &mut Ui, name: &str, value: &str, good: Option<bool>, suggestion: &str, why: &str) {
    let width = ui.available_width();
    let p = ui.painter().clone();
    let body = p.layout(format!("{suggestion}. {why}"), ui_font(12.0), MUTED, width);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 36.0 + body.size().y + 12.0), Sense::hover());
    p.line_segment([rect.left_top(), rect.right_top()], egui::Stroke::new(1.0_f32, BORDER));
    p.text(Pos2::new(rect.left(), rect.top() + 21.0), egui::Align2::LEFT_CENTER, name, semi(13.0), TEXT);
    p.text(Pos2::new(rect.right(), rect.top() + 21.0), egui::Align2::RIGHT_CENTER, value, semi(13.0), match good { Some(true) => GOOD, Some(false) => WARN, None => TEXT });
    p.galley(Pos2::new(rect.left(), rect.top() + 36.0), body, MUTED);
}

/// What was pressed in the driver settings window.
pub enum NvAct { Apply(String), Undo, Close }

pub fn nvidia_dialog(ui: &mut Ui, state: Option<&nvidia::State>, busy: bool, note: &(String, Color32)) -> Option<NvAct> {
    ui.set_width(668.0);
    ui.label(RichText::new("NVIDIA driver settings").font(semi(18.0)).color(TEXT));
    ui.add(egui::Label::new(RichText::new("The global settings from NVIDIA Control Panel > Manage 3D settings. A game with its own profile there keeps its own values.").font(ui_font(12.5)).color(MUTED)).wrap());
    ui.add_space(10.0);
    let ok = state.map(|s| s.error.is_none()).unwrap_or(false);
    let s = state.cloned().unwrap_or_default();
    let v = |t: String| if ok { t } else { String::new() };
    nv_row(ui, "Power management mode", &v(s.power_text()), if ok { Some(s.power_ok()) } else { None }, "Suggested: Prefer maximum performance", "Stops the card dropping its clocks when a frame is light, which is where frame-time dips come from in CPU-bound games. The card draws more power at idle.");
    nv_row(ui, "Low Latency Mode", &v(s.latency_text().into()), if ok { Some(s.latency_ok()) } else { None }, "Suggested: On", "Limits the queue of frames waiting for the GPU to one. It matters in DirectX 9 and 11 games when the GPU is the limit; games with NVIDIA Reflex use that instead and ignore this.");
    nv_row(ui, "Shader cache size", &v(s.cache_text()), if ok { Some(s.cache_ok()) } else { None }, "Suggested: Unlimited", "Lets the driver keep every compiled shader instead of discarding the oldest, so games you return to do not compile them again. Uses more disk space over time.");
    nv_row(ui, "Vertical sync", &v(s.vsync_text().into()), if ok { Some(s.vsync_ok()) } else { None }, "Suggested: Off", "V-Sync holds the frame rate at the refresh rate and queues frames, which adds latency. Off lets every game run uncapped, whatever its own menu says. Expect tearing without G-SYNC or FreeSync.");
    nv_row(ui, "Max frame rate", &v(s.cap_text()), None, "Not changed here", "A driver-level frame cap. Shown so a forgotten cap is easy to spot.");
    ui.add_space(4.0);
    ui.add(egui::Label::new(RichText::new(note.0.as_str()).font(ui_font(12.0)).color(note.1)).wrap());
    ui.add_space(12.0);
    let mut act = None;
    let wanted = if ok { s.recommended_args() } else { String::new() };
    ui.horizontal(|ui| {
        if theme::button(ui, "Put back", Btn::Plain, ok && !busy && s.can_undo, 100.0).clicked() { act = Some(NvAct::Undo); }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::button(ui, "Close", Btn::Plain, true, 90.0).clicked() { act = Some(NvAct::Close); }
            if theme::button(ui, "Apply suggested", Btn::Primary, ok && !busy && !wanted.is_empty(), 150.0).clicked() { act = Some(NvAct::Apply(wanted.clone())); }
        });
    });
    act
}
