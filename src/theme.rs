//! Colours, fonts and the small set of widgets every page uses. One hue (218) for everything that is not a status
//! colour, as in the earlier versions: backgrounds, borders, text and the accent are shades of it.
use eframe::egui::{self, Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};
use std::sync::Arc;

pub const WINDOW: Color32 = Color32::from_rgb(8, 10, 13);
pub const SIDEBAR: Color32 = Color32::from_rgb(12, 14, 18);
pub const CARD: Color32 = Color32::from_rgb(18, 21, 27);
pub const CARD_HOT: Color32 = Color32::from_rgb(24, 28, 36);
pub const BORDER: Color32 = Color32::from_rgb(38, 44, 54);
pub const TEXT: Color32 = Color32::from_rgb(234, 238, 246);
pub const MUTED: Color32 = Color32::from_rgb(147, 156, 172);
pub const FAINT: Color32 = Color32::from_rgb(98, 106, 122);
pub const ACCENT: Color32 = Color32::from_rgb(206, 224, 255);
pub const ACCENT_HOT: Color32 = Color32::from_rgb(235, 242, 255);
pub const ACCENT_TEXT: Color32 = Color32::from_rgb(158, 194, 255);
pub const ACCENT_INK: Color32 = Color32::from_rgb(10, 17, 30);
pub const ACCENT_EDGE: Color32 = Color32::from_rgb(63, 87, 128);
pub const NAV_ON: Color32 = Color32::from_rgb(22, 31, 46);
pub const NAV_HOVER: Color32 = Color32::from_rgb(20, 24, 31);
pub const CONSOLE: Color32 = Color32::from_rgb(5, 6, 9);
pub const LOG_TEXT: Color32 = Color32::from_rgb(203, 207, 216);
pub const CHANGES: Color32 = Color32::from_rgb(170, 179, 194);
pub const DANGER: Color32 = Color32::from_rgb(244, 63, 94);
pub const GOOD: Color32 = Color32::from_rgb(52, 211, 153);
pub const WARN: Color32 = Color32::from_rgb(250, 204, 21);
pub const DRY: Color32 = Color32::from_rgb(190, 170, 255);

pub fn ui_font(size: f32) -> FontId { FontId::new(size, FontFamily::Proportional) }
pub fn semi(size: f32) -> FontId { FontId::new(size, FontFamily::Name("semi".into())) }
pub fn mono(size: f32) -> FontId { FontId::new(size, FontFamily::Monospace) }

/// Segoe UI on Windows (it ships with the OS, so nothing is bundled); Inter on the Linux test rig.
pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let win = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let sets: [(&str, Vec<String>); 3] = [
        ("eh-ui", vec![format!("{win}\\Fonts\\segoeui.ttf"), "/usr/share/fonts/opentype/inter/Inter-Regular.otf".into()]),
        ("eh-semi", vec![format!("{win}\\Fonts\\seguisb.ttf"), "/usr/share/fonts/opentype/inter/Inter-SemiBold.otf".into()]),
        ("eh-mono", vec![format!("{win}\\Fonts\\consola.ttf"), "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf".into()]),
    ];
    let mut have = [false; 3];
    for (i, (name, paths)) in sets.iter().enumerate() {
        for p in paths {
            if let Ok(bytes) = std::fs::read(p) {
                fonts.font_data.insert((*name).into(), Arc::new(egui::FontData::from_owned(bytes)));
                have[i] = true;
                break;
            }
        }
    }
    let default_prop = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    if have[0] { fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "eh-ui".into()); }
    let mut semi_family = default_prop.clone();
    if have[1] { semi_family.insert(0, "eh-semi".into()); } else if have[0] { semi_family.insert(0, "eh-ui".into()); }
    fonts.families.insert(FontFamily::Name("semi".into()), semi_family);
    if have[2] { fonts.families.entry(FontFamily::Monospace).or_default().insert(0, "eh-mono".into()); }
    ctx.set_fonts(fonts);

    let mut st = (*ctx.style()).clone();
    st.visuals = egui::Visuals::dark();
    st.visuals.panel_fill = WINDOW;
    st.visuals.window_fill = CARD;
    st.visuals.extreme_bg_color = CONSOLE;
    st.visuals.override_text_color = Some(TEXT);
    st.visuals.selection.bg_fill = ACCENT_EDGE;
    st.visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    st.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    st.visuals.widgets.inactive.bg_fill = CARD;
    st.visuals.widgets.inactive.weak_bg_fill = CARD;
    st.visuals.widgets.hovered.bg_fill = CARD_HOT;
    st.visuals.widgets.hovered.weak_bg_fill = CARD_HOT;
    st.visuals.widgets.active.bg_fill = CARD_HOT;
    st.visuals.window_stroke = Stroke::new(1.0_f32, ACCENT_EDGE);
    st.visuals.window_corner_radius = CornerRadius::same(12);
    st.visuals.popup_shadow = egui::Shadow::NONE;
    st.visuals.window_shadow = egui::Shadow::NONE;
    st.spacing.item_spacing = Vec2::new(8.0, 6.0);
    st.spacing.scroll = egui::style::ScrollStyle { bar_width: 8.0, floating: true, ..egui::style::ScrollStyle::solid() };
    st.interaction.selectable_labels = false;
    st.text_styles.insert(egui::TextStyle::Body, ui_font(12.5));
    st.text_styles.insert(egui::TextStyle::Button, ui_font(12.5));
    st.text_styles.insert(egui::TextStyle::Small, ui_font(11.0));
    st.text_styles.insert(egui::TextStyle::Monospace, mono(11.5));
    st.text_styles.insert(egui::TextStyle::Heading, semi(20.0));
    ctx.set_style(st);
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Primary, Plain, Quiet }

/// A button. Width follows the text unless `min_w` is larger.
pub fn button(ui: &mut Ui, text: &str, kind: Kind, enabled: bool, min_w: f32) -> Response {
    let font = if kind == Kind::Primary { semi(13.0) } else { ui_font(12.5) };
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, TEXT);
    let size = Vec2::new((galley.size().x + 34.0).max(min_w), 34.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    if ui.is_rect_visible(rect) {
        let hot = enabled && resp.hovered();
        let (fill, edge, ink) = match kind {
            Kind::Primary => (if hot { ACCENT_HOT } else { ACCENT }, Color32::TRANSPARENT, ACCENT_INK),
            Kind::Plain => (if hot { CARD_HOT } else { CARD }, if hot { ACCENT_EDGE } else { BORDER }, TEXT),
            Kind::Quiet => (if hot { NAV_HOVER } else { Color32::TRANSPARENT }, Color32::TRANSPARENT, MUTED),
        };
        let (fill, ink) = if enabled { (fill, ink) } else { (fade(fill, 0.45), fade(ink, 0.45)) };
        ui.painter().rect_filled(rect, 8.0, fill);
        if edge != Color32::TRANSPARENT { ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.0_f32, edge), StrokeKind::Inside); }
        let pos = Pos2::new(rect.center().x - galley.size().x / 2.0, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley_with_override_text_color(pos, galley, ink);
    }
    if enabled { resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand); }
    resp
}

/// The on/off switch on a tweak card.
pub fn toggle(ui: &mut Ui, on: &mut bool, danger: bool, enabled: bool) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(44.0, 24.0), if enabled { Sense::click() } else { Sense::hover() });
    if resp.clicked() { *on = !*on; resp.mark_changed(); }
    if ui.is_rect_visible(rect) {
        let t = ui.ctx().animate_bool_with_time(resp.id, *on, 0.12);
        let on_col = if danger { DANGER } else { ACCENT };
        let track = lerp_col(Color32::from_rgb(32, 37, 46), on_col, t);
        let track = if enabled { track } else { fade(track, 0.4) };
        ui.painter().rect_filled(rect, 12.0, track);
        if t < 0.5 { ui.painter().rect_stroke(rect, 12.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside); }
        let x = egui::lerp((rect.left() + 12.0)..=(rect.right() - 12.0), t);
        let knob = lerp_col(Color32::from_rgb(214, 220, 232), if danger { Color32::WHITE } else { ACCENT_INK }, t);
        ui.painter().circle_filled(Pos2::new(x, rect.center().y), 8.0, if enabled { knob } else { fade(knob, 0.5) });
    }
    if enabled { resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand); }
    resp
}

/// Small text link in the accent colour.
pub fn link(ui: &mut Ui, text: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), ui_font(11.5), ACCENT_TEXT);
    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::click());
    let col = if resp.hovered() { ACCENT_HOT } else { ACCENT_TEXT };
    ui.painter().galley_with_override_text_color(rect.min, galley, col);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Upper-case status word after a card title (COMPETITIVE, APPLIED, NEEDS RESTART...).
pub fn tag(ui: &mut Ui, text: &str, col: Color32) {
    ui.label(egui::RichText::new(text).font(semi(10.0)).color(col));
}

pub fn fade(c: Color32, k: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * k) as u8)
}
pub fn lerp_col(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

pub fn text_at(ui: &Ui, pos: Pos2, anchor: Align2, text: &str, font: FontId, col: Color32) -> Rect {
    ui.painter().text(pos, anchor, text, font, col)
}
