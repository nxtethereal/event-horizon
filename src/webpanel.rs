//! The OpenMouse panel shown inside the app's own window: a WebView2 view placed over the page area.
//! Windows only. Elsewhere (the Linux test rig) there is nothing to embed and the panel opens in a browser.
use eframe::egui;

#[cfg(windows)]
pub struct WebPanel {
    view: wry::WebView,
    _ctx: Box<wry::WebContext>,
    last: Option<(i32, i32, u32, u32)>,
    visible: bool,
}

#[cfg(windows)]
impl WebPanel {
    pub fn new(frame: &eframe::Frame, url: &str, rect: egui::Rect, scale: f32) -> Result<Self, String> {
        // WebView2 keeps its profile here instead of next to the exe
        let data = crate::sys::data_dir().join("webview");
        let _ = std::fs::create_dir_all(&data);
        let mut ctx = Box::new(wry::WebContext::new(Some(data)));
        let view = wry::WebViewBuilder::new_with_web_context(&mut ctx)
            .with_url(url)
            .with_bounds(to_bounds(rect, scale))
            .with_background_color((8, 10, 13, 255))
            .with_devtools(false)
            .build_as_child(frame)
            .map_err(|e| e.to_string())?;
        Ok(Self { view, _ctx: ctx, last: None, visible: true })
    }
    /// Keeps the view over `rect` (in egui points) and shows or hides it.
    pub fn place(&mut self, rect: egui::Rect, scale: f32, visible: bool) {
        let b = to_tuple(rect, scale);
        if self.last != Some(b) { let _ = self.view.set_bounds(to_bounds(rect, scale)); self.last = Some(b); }
        if self.visible != visible { let _ = self.view.set_visible(visible); self.visible = visible; }
    }
    pub fn show(&mut self, visible: bool) { if self.visible != visible { let _ = self.view.set_visible(visible); self.visible = visible; } }
    pub fn reload(&self, url: &str) { let _ = self.view.load_url(url); }
}

#[cfg(windows)]
fn to_tuple(rect: egui::Rect, scale: f32) -> (i32, i32, u32, u32) {
    ((rect.left() * scale).round() as i32, (rect.top() * scale).round() as i32, (rect.width() * scale).round().max(1.0) as u32, (rect.height() * scale).round().max(1.0) as u32)
}
#[cfg(windows)]
fn to_bounds(rect: egui::Rect, scale: f32) -> wry::Rect {
    let (x, y, w, h) = to_tuple(rect, scale);
    wry::Rect { position: wry::dpi::PhysicalPosition::new(x, y).into(), size: wry::dpi::PhysicalSize::new(w, h).into() }
}

#[cfg(not(windows))]
pub struct WebPanel;

#[cfg(not(windows))]
impl WebPanel {
    pub fn new(_frame: &eframe::Frame, _url: &str, _rect: egui::Rect, _scale: f32) -> Result<Self, String> { Err("the panel can only be shown inside the window on Windows".into()) }
    pub fn place(&mut self, _rect: egui::Rect, _scale: f32, _visible: bool) {}
    pub fn show(&mut self, _visible: bool) {}
    pub fn reload(&self, _url: &str) {}
}

/// The window's own handle, for the few Windows calls that want an owner (file dialogs, rounded corners). 0 elsewhere.
#[cfg(windows)]
pub fn hwnd_of(frame: &eframe::Frame) -> isize {
    use wry::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match frame.window_handle().map(|h| h.as_raw()) { Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(), _ => 0 }
}
#[cfg(not(windows))]
pub fn hwnd_of(_frame: &eframe::Frame) -> isize { -1 }
