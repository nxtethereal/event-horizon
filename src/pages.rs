//! Pages that are tools rather than lists of switches: actions on the tweak tabs, Restore, PC check, My PC,
//! Processes with match mode, and the Lab.
use crate::app::{App, Dialog, Pending};
use crate::catalog;
use crate::theme::{self, *};
use crate::theme::Kind as Btn;
use crate::{engine, sys};
use eframe::egui::{self, Align2, Color32, CursorIcon, Id, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2};

/// A tool: what it is for, what the button does, and the button. Returns true when the button is pressed.
pub fn action_card(ui: &mut Ui, id: &str, title: &str, desc: &str, button: &str, enabled: bool) -> bool { action_card2(ui, id, title, desc, button, enabled, "") == 1 }

/// The same with an optional quieter second button under the first. 0 = nothing pressed, 1 = the first, 2 = the second.
pub fn action_card2(ui: &mut Ui, id: &str, title: &str, desc: &str, button: &str, enabled: bool, second: &str) -> u8 {
    let p = ui.painter().clone();
    let width = ui.available_width();
    let bg = p.layout_no_wrap(button.to_owned(), ui_font(12.5), TEXT);
    let btn_w = (bg.size().x + 34.0).max(120.0);
    let text_w = (width - 36.0 - btn_w - 22.0).max(160.0);
    let tg = p.layout_no_wrap(title.to_owned(), semi(14.0), TEXT);
    let dg = p.layout(desc.to_owned(), ui_font(12.0), MUTED, text_w);
    let h = (14.0 + tg.size().y + 4.0 + dg.size().y + 14.0).max(if second.is_empty() { 62.0 } else { 96.0 });
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let mut pressed = 0;
    if ui.is_rect_visible(rect) {
        p.rect_filled(rect, 10.0, if ui.rect_contains_pointer(rect) { CARD_HOT } else { CARD });
        p.rect_stroke(rect, 10.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
        p.rect_filled(Rect::from_min_size(Pos2::new(rect.left(), rect.top() + 12.0), Vec2::new(2.0, h - 24.0)), 1.0, ACCENT);
        p.galley(Pos2::new(rect.left() + 18.0, rect.top() + 14.0), tg.clone(), TEXT);
        p.galley(Pos2::new(rect.left() + 18.0, rect.top() + 14.0 + tg.size().y + 4.0), dg, MUTED);
        let at = |dy: f32| Rect::from_center_size(Pos2::new(rect.right() - 18.0 - btn_w / 2.0, rect.center().y + dy), Vec2::new(btn_w, 34.0));
        let mut child = ui.new_child(UiBuilder::new().max_rect(at(if second.is_empty() { 0.0 } else { -20.0 })).id_salt(("act", id)));
        if theme::button(&mut child, button, Btn::Plain, enabled, btn_w).clicked() { pressed = 1; }
        if !second.is_empty() {
            let mut child = ui.new_child(UiBuilder::new().max_rect(at(20.0)).id_salt(("act2", id)));
            if theme::button(&mut child, second, Btn::Quiet, true, btn_w).clicked() { pressed = 2; }
        }
    }
    ui.add_space(2.0);
    pressed
}

fn section_head(ui: &mut Ui, text: &str) {
    ui.add_space(8.0);
    ui.label(RichText::new(text).font(semi(10.0)).color(FAINT));
    ui.add_space(1.0);
}

fn blurb(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).font(ui_font(12.5)).color(MUTED)).wrap());
    ui.add_space(10.0);
}

/// One line of a read-out: a coloured state, a name, the detail, and optionally a link on the right.
pub fn state_row(ui: &mut Ui, id: Id, state: &str, name: &str, detail: &str, link: Option<&str>) -> bool {
    let p = ui.painter().clone();
    let width = ui.available_width();
    let lg = link.map(|l| p.layout_no_wrap(l.to_owned(), ui_font(11.5), ACCENT_TEXT));
    let link_w = lg.as_ref().map(|g| g.size().x + 18.0).unwrap_or(0.0);
    let dg = p.layout(detail.to_owned(), ui_font(12.0), MUTED, (width - 246.0 - link_w - 16.0).max(120.0));
    let h = (dg.size().y + 20.0).max(38.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let mut clicked = false;
    if ui.is_rect_visible(rect) {
        p.rect_filled(rect, 8.0, CARD);
        let col = match state { "PASS" => GOOD, "WARN" => WARN, "FAIL" => DANGER, _ => FAINT };
        p.circle_filled(Pos2::new(rect.left() + 18.0, rect.top() + 19.0), 3.5, col);
        p.text(Pos2::new(rect.left() + 32.0, rect.top() + 19.0), Align2::LEFT_CENTER, name, semi(12.5), TEXT);
        p.galley(Pos2::new(rect.left() + 246.0, rect.top() + 10.0), dg, MUTED);
        if let Some(g) = lg {
            let r = Rect::from_min_size(Pos2::new(rect.right() - g.size().x - 16.0, rect.top() + 11.0), g.size());
            let resp = ui.interact(r.expand(4.0), id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            p.galley_with_override_text_color(r.min, g, if resp.hovered() { ACCENT_HOT } else { ACCENT_TEXT });
            clicked = resp.clicked();
        }
    }
    ui.add_space(-2.0);
    clicked
}

fn pretty_bytes(b: f64) -> String {
    if b >= 1073741824.0 { format!("{:.1} GB", b / 1073741824.0) } else { format!("{:.0} MB", b / 1048576.0) }
}

pub struct LabTool { pub page: &'static str, pub key: &'static str, pub section: &'static str, pub title: &'static str, pub blurb: &'static str, pub button: &'static str, pub args: &'static str }

pub const LAB: &[LabTool] = &[
    LabTool { page: "lab", key: "tweaks", section: "FIND WHAT IS HOLDING THIS PC BACK", title: "Left behind by other tweak tools", button: "Scan", args: "-Tweaks",
        blurb: "Use it if this PC has ever had a tweak pack, an \"optimizer\" or a custom Windows on it.\nLooks for the settings those leave behind that cost performance or do nothing: boot clock flags, timer tools, shrunken input queues, CPU idle states switched off, a missing paging file and a dozen more. The scan changes nothing. You then choose, one by one, what goes back to the Windows default and what you keep." },
    LabTool { page: "lab", key: "busy", section: "", title: "What is busy right now", button: "Watch", args: "-BusyNow 10",
        blurb: "Use it when the PC feels off or a game has just stuttered.\nWatches for ten seconds and lists what is using the CPU and the disk in the background, with the usual culprits named: Windows Update, Defender, indexing, sensor and lighting tools. Changes nothing." },
    LabTool { page: "lab", key: "ram", section: "", title: "Memory", button: "Check", args: "-RamCheck",
        blurb: "Use it to check that the speed you paid for is the speed you are running.\nCompares what the memory runs at with what the kit is sold as (read from its part number), and checks the modules sit in the usual pair of slots. Changes nothing." },
    LabTool { page: "lab", key: "irq", section: "", title: "Interrupts", button: "Check", args: "-IrqAudit",
        blurb: "Use it to find a device that shares an interrupt line, a classic cause of stutter that is hard to trace.\nShows whether the graphics card, USB, network, audio and storage controllers each have an interrupt of their own (MSI) or share one with another device. Changes nothing." },
    LabTool { page: "lab", key: "corecheck", section: "", title: "Core check", button: "Run", args: "",
        blurb: "Use it after changing Curve Optimizer, PBO or an undervolt, or when games crash for no clear reason.\nLoads one core at a time with sums whose answers are known, in short bursts so the core keeps ramping to full boost. A wrong answer means that core is unstable. About ten seconds a core. A quick screen: passing is not proof of stability." },
    LabTool { page: "lab", key: "cores", section: "CPU AND DRIVE SLEEP", title: "CPU sleep and driver work", button: "Measure", args: "-CoreProbe 10",
        blurb: "Use it to see how deeply this CPU sleeps between frames and which cores do the driver work.\nReads the CPU's own counters for ten seconds: time in light and in deep sleep, the cores the BIOS ranks fastest, and how interrupts and driver work are spread over the cores. Changes nothing." },
    LabTool { page: "lab", key: "idle", section: "", title: "Shallow CPU sleep, tested on this PC", button: "Test", args: "",
        blurb: "Use it for steadier frame times and input: a core in deep sleep takes longer to wake for the next frame or mouse report.\nMeasures deep-sleep time, applies the power setting that should keep cores in light sleep, and measures again. It is kept only if deep-sleep time at least halves; otherwise it is put back and the card says so. Costs a little idle power." },
    LabTool { page: "lab", key: "wake", section: "", title: "Drive wake test", button: "Test", args: "",
        blurb: "Use it to find out whether your system drive dozes off, which shows up as a hitch when a game loads something after a quiet moment.\nTimes a read after three idle seconds against reads done back to back, six times each. About 20 seconds, using a 32 MB temporary file that is removed afterwards." },
    LabTool { page: "lab", key: "nvme", section: "", title: "NVMe drives stay awake", button: "Apply", args: "",
        blurb: "Use it if the drive wake test shows a slow first read, or the power plan has to stay Balanced (dual-CCD Ryzen).\nOn Balanced, Windows lets an NVMe drive drop into power states that take up to 100 ms to wake from after two idle seconds. This gives the plan you are on the High performance plan's values for that (0 ms). A plan that already has them is left alone." },
    LabTool { page: "lab", key: "devices", section: "HARDWARE YOU ARE NOT USING", title: "Unused hardware", button: "Check", args: "",
        blurb: "Use it for fewer drivers and helper processes: integrated graphics with no screen on it, a Wi-Fi card on a wired PC, a Bluetooth radio with nothing paired.\nCheck lists them and changes nothing. A second press switches them off the way Device Manager does, and this card switches them back on. Desktops only." },
    LabTool { page: "lab", key: "offload", section: "", title: "Background programs on the integrated graphics", button: "Check", args: "",
        blurb: "Use it if the CPU's integrated graphics is switched on next to the graphics card: the card is then left to the game.\nSets browsers, Discord and launchers to draw on the integrated graphics, the same per-app choice as Settings > Display > Graphics. Your earlier choices are kept and put back. Check first, then move them." },
    LabTool { page: "mouse", key: "usb", section: "", title: "How the mouse is wired", button: "Check", args: "-UsbMap",
        blurb: "Use it to pick the best USB port: one where the mouse does not share a controller with audio, a webcam or a drive.\nShows which USB controller each input device hangs off and whether a hub sits in between. Changes nothing." },
    LabTool { page: "mouse", key: "mirq", section: "", title: "Which CPU takes the mouse", button: "Test", args: "-MouseIrq 5",
        blurb: "Use it to see what a high polling rate costs the CPU, and where that cost lands.\nFive seconds with the mouse still, five with it moving, and the difference in interrupts per core: how many the mouse adds and whether they land on one of the CPU's fastest cores. Changes nothing." },
];

fn quote(items: &[String]) -> String { crate::engine::q(&items.join(";")) }

impl App {
    pub fn rows(&self, level: &str) -> &[Vec<String>] { self.rows.get(level).map(|v| v.as_slice()).unwrap_or(&[]) }

    fn ask(&mut self, title: &str, text: &str, yes: &str, danger: bool, mode: &str, args: &str) {
        self.dialog = Some(Dialog::Confirm { title: title.into(), text: text.into(), yes: yes.into(), no: "Cancel".into(), danger, then: Pending::Engine(mode.into(), args.into()) });
    }

    // ---------------------------------------------------------------- tools above and below the switches on a tweak tab

    pub fn top_actions(&mut self, ui: &mut Ui, page: &str) {
        let ctx = ui.ctx().clone();
        let free = !self.busy();
        match page {
            "GPU & display" => {
                let (title, text, button) = match self.gpu_vendor.as_str() {
                    "nvidia" => ("Graphics card: NVIDIA", "Only this vendor's tweaks and tips are shown; the other vendor's are hidden and never applied. If detection got it wrong (two GPUs, a fresh driver install), switch it here.", "Switch to AMD"),
                    "amd" => ("Graphics card: AMD", "Only this vendor's tweaks and tips are shown; the other vendor's are hidden and never applied. If detection got it wrong (two GPUs, a fresh driver install), switch it here.", "Switch to NVIDIA"),
                    _ => ("Graphics card: not detected", "Vendor-specific tweaks are hidden. If this PC has an NVIDIA or AMD card, pick it here.", "Switch to NVIDIA"),
                };
                if action_card(ui, "vendor", title, text, button, free) {
                    self.gpu_vendor = if self.gpu_vendor == "nvidia" { "amd".into() } else { "nvidia".into() };
                    self.gpu_picked = if self.gpu_vendor == crate::sys::gpu_vendor() { String::new() } else { self.gpu_vendor.clone() };
                    for f in catalog::FEATURES { if self.hidden(f) { self.sel.insert(f.sw, false); } }
                    self.save_settings();
                    self.status = format!("Showing the {} options.{}", if self.gpu_vendor == "nvidia" { "NVIDIA" } else { "AMD" }, if self.gpu_picked.is_empty() { "" } else { " This is remembered until you switch back." });
                }
                self.gpu_cards(ui);
            }
            "Updates & drivers" => {
                let until = self.hw_text("updpause").to_owned();
                let paused = !until.is_empty() && until.as_str() > sys::utc_now_iso().as_str();
                if paused {
                    let day = until.split('T').next().unwrap_or("").to_owned();
                    if action_card(ui, "pause", &format!("Windows updates are paused until {day}"), "Nothing downloads or installs before then, so no update or restart lands in the middle of a match day. Windows allows 35 days at most; after that it installs what is waiting before it can be paused again.", "Resume updates", free) { self.run_engine(&ctx, "Update pause", "-ResumeUpdates", false, false); }
                } else if action_card(ui, "pause", "Pause Windows updates", "The same switch as Settings > Windows Update > Pause updates, set to its 35-day maximum. Useful before a tournament or a LAN: no update downloads and no restart prompt until then. The update service itself is not touched, and Resume puts it straight back.", "Pause for 5 weeks", free) { self.run_engine(&ctx, "Update pause", "-PauseUpdates 35", false, false); }

                let what = "Use it when games start stuttering straight after a Windows update.\nTakes the newest quality update off again and pauses updates for two weeks so it does not come straight back. It removes that update's security fixes too, so use it for a real regression and let the update back in once it is fixed.";
                let upd: Option<Vec<String>> = self.rows("UPD").last().cloned();
                if self.hw_text("updremoved") == "1" {
                    if action_card(ui, "kit", "An update broke my games", "The newest quality update has been removed and updates are paused. Restart to finish.", "Check again", free) { self.hw.remove("updremoved"); self.run_engine(&ctx, "Update info", "-UpdateInfo", true, true); }
                } else if let Some(u) = upd.filter(|u| u.len() >= 3 && !u[2].is_empty()) {
                    let kb = if u[0].is_empty() { "The newest quality update".to_owned() } else { u[0].clone() };
                    let text = format!("{kb}{}{}.\n{what}", if u[1].is_empty() { String::new() } else { format!(", installed {}", u[1]) }, if u.len() > 3 && !u[3].is_empty() { format!(" (build .{})", u[3]) } else { String::new() });
                    if action_card(ui, "kit", "An update broke my games", &text, "Remove it and pause", free) {
                        self.ask("An update broke my games", &format!("Remove {kb} and pause Windows updates for 14 days?\n\nIts security fixes go with it until Windows installs it again. This can take a few minutes and needs a restart to finish."), "Remove and pause", true, "Update rollback", "-UpdateRollback");
                    }
                } else if action_card(ui, "kit", "An update broke my games", what, "Check the last update", free) { self.run_engine(&ctx, "Update info", "-UpdateInfo", true, true); }
            }
            "Advanced" => {
                if action_card(ui, "vgc", "Vanguard check", "Use it after ticking anything on this tab.\nRead-only. Confirms Secure Boot, TPM 2.0, the Vanguard services and the other things Riot's anti-cheat checks are still in place.", "Run check", free) { self.run_engine(&ctx, "Vanguard check", "-VanguardCheck", false, false); }
            }
            _ => {}
        }
    }

    pub fn bottom_actions(&mut self, ui: &mut Ui, page: &str) {
        let ctx = ui.ctx().clone();
        let free = !self.busy();
        match page {
            "GPU & display" => {
                if action_card(ui, "shader", "Clear shader caches", "Use it after a GPU driver update, or when a game starts stuttering in places it did not.\nDeletes the DirectX, NVIDIA, AMD and Intel shader caches. Each game rebuilds its cache on the next launch, so the first match loads slower. Nothing else is touched.", "Clear caches", free) {
                    self.ask("Clear shader caches", "Clear the GPU shader caches?\n\nClose your games first. Each one rebuilds its shaders the next time it starts.", "Clear", false, "Shader caches", "-ShaderCache");
                }
            }
            "Network" => {
                if action_card(ui, "dns", "Flush the DNS cache", "Use it after switching DNS provider, or when a game or site cannot connect but everything else can.\nThrows away the addresses Windows has remembered, so the next connection looks everything up fresh. Instant, nothing to undo.", "Flush DNS", free) { self.run_engine(&ctx, "Flush DNS", "-FlushDns", false, false); }
                if action_card(ui, "ping", "Test my connection", "Use it to find out whether lag is your Wi-Fi or cable, your provider, or neither.\n25 pings each to your router, Cloudflare and Google: average, worst, jitter and packet loss, then a plain verdict. About ten seconds. Read-only.", "Run test", free) { self.run_engine(&ctx, "Connection test", "-PingTest", false, false); }
                if action_card(ui, "dnstest", "Test DNS speed", "Use it before picking a DNS option above.\nTimes five lookups against Cloudflare, Google, Quad9, AdGuard and the DNS you use now, and ranks them from where you are. Read-only. DNS speed is how quickly things connect, not your in-game ping.", "Run test", free) { self.run_engine(&ctx, "DNS test", "-DnsTest", false, false); }
                if action_card(ui, "netreset", "Reset the network stack", "Use it only when the connection is actually broken, for example after a VPN, an antivirus or a bad driver.\nResets Winsock and TCP/IP to Windows defaults and flushes DNS. Needs a restart. It also wipes a manually set IP address or DNS server and this tab's tweaks.", "Reset network", free) {
                    self.ask("Reset the network stack", "Reset Winsock and TCP/IP to Windows defaults?\n\nA manually set IP address or DNS server is cleared, the Network tweaks are undone, and the PC needs a restart afterwards.\n\nThis is a repair for a broken connection, not a tweak.", "Reset", true, "Network reset", "-NetReset");
                }
            }
            "Desktop" => {
                if action_card(ui, "explorer", "Restart Explorer", "Use it to see taskbar, Start menu and File Explorer changes without signing out.\nThe taskbar disappears for a second and comes back. Open folder windows close.", "Restart Explorer", free) { self.run_engine(&ctx, "Restart Explorer", "-RestartExplorer", false, false); }
            }
            "Hardware & storage" => {
                if action_card(ui, "trim", "Optimise SSDs (TRIM)", "Use it now and then if you switched Automatic Maintenance off, which is what normally does this weekly.\nTells each SSD which blocks are free so it stays fast when writing. Takes a few seconds and does not touch your files.", "Run TRIM", free) { self.run_engine(&ctx, "TRIM", "-Trim", false, false); }
            }
            _ => {}
        }
    }

    // ---------------------------------------------------------------- Home > Restore

    pub fn restore_page(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.page_scroll(ui, "restore", |app, ui| {
            blurb(ui, "Ways back, from smallest to biggest. Every Apply and every Revert writes its own undo journal.");
            let free = !app.busy();
            section_head(ui, "UNDO");
            if action_card(ui, "r1", "Revert selected to Windows defaults", "Use it to take back individual tweaks, whenever they were applied.\nResets only the tweaks you have ticked and leaves everything else alone. The same button sits in the bar at the bottom. Removed apps and features cannot be reset this way and are listed in the output instead.", "Revert selected", free) { app.ask_revert_selected(); }
            if action_card(ui, "r2", "Revert everything that is applied", "Use it to go back to stock Windows settings in one go.\nTakes every tweak the scan marks APPLIED that can be reset individually and puts it back to what Windows ships. Bundles that removed apps or changed whole sets of services are not included; Undo and System Restore cover those. This is undoable.", "Revert all", free) {
                app.dialog = Some(Dialog::Confirm { title: "Revert everything that is applied".into(), text: "Put every tweak marked APPLIED back to the Windows default?\n\nThis is undoable with Undo last run.".into(), yes: "Revert all".into(), no: "Cancel".into(), danger: false, then: Pending::RevertAll });
            }
            if action_card(ui, "r3", "Undo last run", "Use it straight after an Apply or a Revert you regret.\nReplays the most recent undo journal backwards: registry values, services, power plan, network adapter, DNS and device power settings go back to what they were before that run. Removed apps and optional features are not reinstalled.", "Undo last run", free) {
                app.ask("Undo last run", "Undo the registry, service, power plan, network and device changes from the last run?\n\nRemoved apps and features are not reinstalled.", "Undo", false, "Undo", "-Undo");
            }
            ui.add_space(4.0);
            app.runs_list(ui);
            section_head(ui, "WINDOWS RESTORE");
            if action_card(ui, "r4", "Create a restore point now", "Use it before you start experimenting.\nMakes a Windows restore point on the spot, named \u{201c}Event Horizon (manual)\u{201d}. Windows normally refuses a second one within 24 hours; this gets round that for this one request.", "Create restore point", free) { app.run_engine(&ctx, "Restore point", "-RestorePoint", false, false); }
            if action_card(ui, "r5", "Windows System Restore", "Use it for anything the undo journal does not cover.\nA restore point named \u{201c}Before Event Horizon\u{201d} is created before every Apply. This opens Windows' own restore wizard.", "Open System Restore", true) { sys::launch("rstrui.exe", &[]); }
            if action_card(ui, "r6", "Repair Windows system files", "Use it for crashes, a broken Start menu or updates that will not install. Not a performance tweak.\nRuns Microsoft's own two repair tools back to back: DISM /RestoreHealth, then SFC /scannow. Takes 10 to 20 minutes and needs internet.", "Run repair", free) {
                app.ask("Repair Windows system files", "Run DISM and System File Checker now?\n\nIt takes 10 to 20 minutes. Keep the app open until it finishes; you can carry on using the PC.", "Run repair", false, "Repair", "-Repair");
            }
            section_head(ui, "THIS APP");
            let dir = sys::data_dir().display().to_string();
            if action_card(ui, "r7", "Logs and undo journals", &format!("Use them to see exactly what a run changed.\nEvery run writes a plain-text log and a JSON journal.  {dir}"), "Open folder", true) { sys::launch("explorer.exe", &[&dir]); }
            if action_card(ui, "r9", "Check for updates", "Use it to see whether a newer version is out and what changed.\nLooks at this app's page on GitHub. Nothing installs unless you say so, and a download is only run if it matches the SHA-256 published with it. The only thing sent is an ordinary web request to github.com.", "Check for updates", app.update_rx.is_none()) { app.check_updates(true); }
            let auto = app.updates_at_start;
            if action_card(ui, "r10", "Look for updates when the app starts", "One quiet check each time you open the app. If a newer version exists, the bottom-left corner says so; nothing downloads on its own. Switch it off and the app never goes online unless you press Check for updates.", if auto { "Turn off" } else { "Turn on" }, true) {
                app.updates_at_start = !auto; app.save_settings();
                app.status = if app.updates_at_start { "The app checks for updates when it starts.".into() } else { "The app no longer checks for updates on its own.".into() };
            }
            if action_card(ui, "r14", "Check this install", "Use it when something in the app itself does not work: a blank Mouse panel, a scan that never ends, an update that will not download.\nTests the engine, the graphics driver interface, the mouse link, the update server and the program's own files, and shows what passed. Read-only: nothing is changed.", if app.diag_rx.is_some() { "Checking..." } else { "Run check" }, app.diag_rx.is_none()) { app.start_self_check(&ctx); }
            if action_card(ui, "r11", "Save a support report", "Use it when something needs looking into.\nPuts the recent logs, this app's settings, the scan result and the hardware read-out into one zip file on your desktop, ready to attach. Nothing from your documents or other folders is included.", "Save report", true) { app.save_support_report(); }
            if action_card(ui, "r12", "Keyboard shortcuts", "Search, sections, scan and apply from the keyboard.", "Show", true) { app.dialog = Some(Dialog::List { title: "Keyboard".into(), items: crate::home::SHORTCUTS }); }
            if action_card(ui, "r13", "Licence and credits", "Event Horizon is open source under the AGPL-3.0 and carries OpenMouse's control panel. This lists whose work is inside it.", "Show", true) { app.dialog = Some(Dialog::List { title: "Licence and credits".into(), items: crate::home::CREDITS }); }
            let intro = app.intro_setting;
            if action_card(ui, "r8", "Opening animation", "The black hole when the app starts. A click or any key skips it.", if intro { "Turn off" } else { "Turn on" }, true) {
                app.intro_setting = !intro; app.save_settings();
                app.status = if app.intro_setting { "The opening plays when the app starts.".into() } else { "The app opens straight to the window.".into() };
            }
        });
    }

    // ---------------------------------------------------------------- Home > PC check

    pub fn check_page(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.page_scroll(ui, "check", |app, ui| {
            blurb(ui, "Read-only assessment of this PC, with a link to the setting behind each finding. Nothing here changes anything.");
            ui.horizontal(|ui| {
                let free = !app.busy();
                if theme::button(ui, "Run check", Btn::Primary, free, 120.0).clicked() { app.checks.clear(); app.run_engine(&ctx, "System check", "-Report", false, true); }
                if theme::button(ui, "Crashes and hardware errors", Btn::Plain, free, 0.0).on_hover_text("What the crash and hardware-error logs of the last 30 days say.").clicked() { app.checks.clear(); app.run_engine(&ctx, "System check", "-Stability", false, true); }
                if theme::button(ui, "Background load", Btn::Plain, free, 0.0).on_hover_text("A 10-second measurement of what uses the CPU while the PC idles.").clicked() { app.checks.clear(); app.run_engine(&ctx, "System check", "-LoadSample", false, true); }
                if theme::button(ui, "Copy results", Btn::Quiet, !app.checks.is_empty(), 0.0).clicked() {
                    ctx.copy_text(app.checks.iter().map(|(s, n, d)| format!("[{s}] {n}: {d}")).collect::<Vec<_>>().join("\r\n"));
                    app.status = "Check results copied.".into();
                }
            });
            ui.add_space(8.0);
            if app.checks.is_empty() {
                ui.label(RichText::new(if app.busy() && app.mode == "System check" { "Checking..." } else { "Not run yet. Press Run check. The result is kept until the next one." }).font(ui_font(12.5)).color(FAINT));
                return;
            }
            let (warn, fail) = (app.checks.iter().filter(|c| c.0 == "WARN").count(), app.checks.iter().filter(|c| c.0 == "FAIL").count());
            let summary = if app.busy() && app.mode == "System check" { "Checking...".to_owned() } else if warn + fail == 0 { "Nothing needs attention.".to_owned() } else { format!("{} thing{} to look at.", warn + fail, if warn + fail == 1 { "" } else { "s" }) };
            ui.horizontal(|ui| {
                ui.label(RichText::new(summary).font(semi(13.0)).color(if fail > 0 { DANGER } else if warn > 0 { WARN } else { GOOD }));
                if !app.busy() && !app.checks_when.is_empty() { ui.label(RichText::new(format!("Checked {}", app.checks_when)).font(ui_font(12.0)).color(FAINT)); }
            });
            ui.add_space(6.0);
            let mut go: Option<&'static str> = None;
            let mut crashes = false;
            for (i, (state, name, detail)) in app.checks.clone().iter().enumerate() {
                let stability = state != "PASS" && name == "Stability";
                let target = if state == "PASS" { None } else { check_fix(name) };
                let label = if stability { Some("Show what crashed".to_owned()) } else { target.map(|t| format!("Open {t}")) };
                if state_row(ui, Id::new(("chk", i)), state, name, detail, label.as_deref()) { if stability { crashes = true; } else { go = target; } }
                ui.add_space(6.0);
            }
            if crashes && !app.busy() { app.checks.clear(); app.run_engine(&ctx, "System check", "-Stability", false, true); }
            if let Some(t) = go { if let Some((s, tab)) = catalog::locate(t) { app.go(s, tab); } }
        });
    }

    // ---------------------------------------------------------------- Home > My PC

    pub fn mypc_page(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if self.rows("SPEC").is_empty() && !self.busy() && !self.specs_asked { self.specs_asked = true; self.run_engine(&ctx, "Hardware read-out", "-Specs", true, true); }
        self.page_scroll(ui, "mypc", |app, ui| {
            blurb(ui, "This PC's hardware in detail, read from Windows and the firmware tables. Nothing here changes anything.");
            ui.horizontal(|ui| {
                if theme::button(ui, "Refresh", Btn::Plain, !app.busy(), 100.0).clicked() { app.run_engine(&ctx, "Hardware read-out", "-Specs", true, true); }
                if theme::button(ui, "Copy specs", Btn::Plain, !app.rows("SPEC").is_empty(), 0.0).clicked() {
                    let mut out = String::new(); let mut last = String::new();
                    for r in app.rows("SPEC") { if r.len() < 3 { continue; } if r[0] != last { if !out.is_empty() { out.push_str("\r\n"); } out.push_str(&format!("{}\r\n", r[0])); last = r[0].clone(); } out.push_str(&format!("  {}: {}\r\n", r[1], r[2])); }
                    ctx.copy_text(out); app.status = "Specs copied.".into();
                }
            });
            ui.add_space(8.0);
            let rows: Vec<Vec<String>> = app.rows("SPEC").to_vec();
            if rows.is_empty() { ui.label(RichText::new(if app.busy() { "Reading..." } else { "Nothing read yet. Press Refresh." }).font(ui_font(12.5)).color(FAINT)); return; }
            let mut last = String::new();
            for r in rows.iter().filter(|r| r.len() >= 3) {
                if r[0] != last { section_head(ui, &r[0].to_uppercase()); last = r[0].clone(); }
                let p = ui.painter().clone();
                let vg = p.layout(r[2].clone(), ui_font(12.5), TEXT, (ui.available_width() - 250.0).max(160.0));
                let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), (vg.size().y + 12.0).max(28.0)), Sense::hover());
                p.text(Pos2::new(rect.left() + 4.0, rect.top() + 14.0), Align2::LEFT_CENTER, &r[1], ui_font(12.5), MUTED);
                p.galley(Pos2::new(rect.left() + 230.0, rect.top() + 6.0), vg, TEXT);
                p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, Color32::from_rgb(18, 21, 27)));
            }
        });
    }

    // ---------------------------------------------------------------- Tools > Processes, with match mode

    pub fn processes_page(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if !self.proc_listed && !self.busy() { self.proc_listed = true; self.run_engine(&ctx, "Process list", "-ProcList", true, true); }
        self.page_scroll(ui, "procs", |app, ui| {
            blurb(ui, "Where the process count comes from. Windows' own processes and service hosts are counted but not listed: those go down on the Services tab. Each program below can be closed for this session, with its helper processes counted in. Anti-cheat, security software and services have no button.");
            let free = !app.busy();
            let stopped: u32 = app.hw_text("session").parse().unwrap_or(0);
            if stopped > 0 {
                if action_card(ui, "match", "Match mode is on", &format!("{stopped} service{} stopped until the next restart. Bring them back now with the button, or just restart when you are done.\nPrograms that were closed come back when you open them.", if stopped == 1 { " is" } else { "s are" }), "Bring services back", free) {
                    app.rows.remove("REC"); app.run_engine(&ctx, "Match restore", "-SessionRestore", false, false);
                }
            } else if action_card(ui, "match", "Match mode", "Use it right before you queue, for the lowest counts for one session.\nCloses the background programs you tick and stops the services a match does not need (printing, search indexing, sharing, diagnostics and the like). Nothing is switched off for good: a restart puts every service back.", "Set up", free) {
                app.rows.remove("SES"); app.rows.remove("SES3"); app.run_engine(&ctx, "Match plan", "-SessionPlan", true, true);
            }
            ui.add_space(6.0);
            let sum: Vec<String> = app.rows("PROCSUM").last().cloned().unwrap_or_default();
            ui.horizontal(|ui| {
                if theme::button(ui, "Refresh", Btn::Plain, free, 96.0).clicked() { app.run_engine(&ctx, "Process list", "-ProcList", true, true); }
                if sum.len() >= 5 { ui.label(RichText::new(format!("{} processes  \u{b7}  {} Windows  \u{b7}  {} service hosts  \u{b7}  {} from {} programs", sum[0], sum[1], sum[2], sum[3], sum[4])).font(ui_font(12.5)).color(ACCENT_TEXT)); }
            });
            ui.add_space(6.0);
            let rows: Vec<Vec<String>> = app.rows("PROC").to_vec();
            if rows.is_empty() { ui.label(RichText::new(if app.busy() { "Reading..." } else { "No programs listed. Press Refresh." }).font(ui_font(12.5)).color(FAINT)); }
            for (i, f) in rows.iter().enumerate().filter(|(_, f)| f.len() >= 6) {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 52.0), Sense::hover());
                let p = ui.painter().clone();
                p.rect_filled(rect, 8.0, if ui.rect_contains_pointer(rect) { CARD_HOT } else { CARD });
                p.rect_stroke(rect, 8.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
                let name = if f[1].is_empty() { &f[0] } else { &f[1] };
                p.text(Pos2::new(rect.left() + 16.0, rect.top() + 17.0), Align2::LEFT_CENTER, name, semi(13.0), TEXT);
                let n: u32 = f[2].parse().unwrap_or(0);
                let mut note = f[5].clone();
                let role = f.get(7).map(|s| s.as_str()).unwrap_or("");
                if !role.is_empty() { if !note.is_empty() { note.push_str("; "); } note.push_str(match role { "overlay" => "draws overlays in games", "sensors" => "polls hardware sensors", _ => "drives lighting or peripherals" }); }
                p.text(Pos2::new(rect.left() + 16.0, rect.top() + 36.0), Align2::LEFT_CENTER, format!("{n} process{}{}", if n == 1 { "" } else { "es" }, if note.is_empty() { String::new() } else { format!("  \u{b7}  {note}") }), ui_font(11.5), MUTED);
                let closable = f[4] == "1";
                p.text(Pos2::new(rect.right() - 124.0, rect.center().y), Align2::RIGHT_CENTER, pretty_bytes(f[3].parse().unwrap_or(0.0)), ui_font(12.5), ACCENT_TEXT);
                if closable {
                    let br = Rect::from_center_size(Pos2::new(rect.right() - 16.0 - 42.0, rect.center().y), Vec2::new(84.0, 32.0));
                    let mut child = ui.new_child(UiBuilder::new().max_rect(br).id_salt(("close", i)));
                    if theme::button(&mut child, "Close", Btn::Plain, free, 84.0).clicked() {
                        app.ask(&format!("Close {name}"), &format!("Close {name} and its {n} process{}?\n\nIt is asked to close first and ended after three seconds if it has not. Unsaved work in it is lost if it does not stop to ask.", if n == 1 { "" } else { "es" }), "Close", false, "Process close", &format!("-ProcClose {}", crate::engine::q(&f[0])));
                    }
                }
                ui.add_space(-2.0);
            }
        });
    }

    /// The plan has arrived: let the user pick what match mode closes and stops.
    pub fn open_match_dialog(&mut self) {
        self.dialog = Some(Dialog::Match { close: self.match_close.clone(), stop: true, extra: self.match_extra.clone(), rec: self.match_rec });
    }

    /// Starts match mode with what was ticked in the dialog.
    pub fn start_match(&mut self, ctx: &egui::Context, close: Vec<String>, stop: bool, extra: Vec<String>, rec: bool) {
        self.match_close = close.iter().cloned().collect(); self.match_extra = extra.iter().cloned().collect(); self.match_rec = rec;
        self.save_settings();
        let ok = |k: &&String| !k.contains(['\'', '"', '`', ';']);
        let mut args = String::new();
        if stop { args.push_str("-SessionStop"); }
        let extra: Vec<String> = extra.iter().filter(ok).cloned().collect();
        if stop && !extra.is_empty() { args.push_str(&format!(" -SessionExtra {}", crate::engine::q(&extra.join(";")))); }
        if stop && rec { args.push_str(" -SessionRec"); }
        let close: Vec<String> = close.iter().filter(ok).cloned().collect();
        if !close.is_empty() { args.push_str(&format!(" -ProcClose {}", crate::engine::q(&close.join(";")))); }
        if args.trim().is_empty() { self.status = "Nothing was ticked, so match mode did nothing.".into(); return; }
        self.run_engine(ctx, "Match mode", args.trim(), false, false);
    }

    // ---------------------------------------------------------------- Diagnose > Lab

    fn lab_button(&self, key: &str, default: &'static str) -> String {
        match key {
            "idle" => if self.hw_text("labidle").is_empty() { "Test".into() } else { "Put back".into() },
            "nvme" => if self.hw_text("labnvme") == "1" { "Put back".into() } else { "Apply".into() },
            "offload" => {
                let moved: u32 = self.hw_text("laboffload").parse().unwrap_or(0);
                let found = self.rows("OFF").iter().filter(|r| r.len() >= 3 && r[2] == "0").count();
                if moved > 0 { "Put back".into() } else if found > 0 && self.rows("OFFSTATE").last().map(|r| r[0].trim() == "ok").unwrap_or(false) { format!("Move {found}") } else { "Check".into() }
            }
            "devices" => {
                let found = self.rows("DEV").iter().filter(|r| r.len() >= 5 && r[4] == "0").count();
                if !self.hw_text("labdevices").is_empty() { "Switch back on".into() } else if found > 0 { format!("Switch off {found}") } else { "Check".into() }
            }
            _ => default.into(),
        }
    }

    /// The two tools that run inside the app: started on a thread of their own, shown from what they report.
    fn local_press(&mut self, tool: &'static LabTool) {
        if let Some((_, stop)) = self.local.get(tool.key) { stop.store(true, std::sync::atomic::Ordering::Relaxed); return; }   // running: the button says Stop
        let shared: crate::labtools::Shared = Default::default();
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        match tool.key {
            "corecheck" => { shared.lock().unwrap().text = "Starting...".into(); crate::labtools::core_check(shared.clone(), stop.clone(), std::env::var("EVENTHORIZON_CORE_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(10.0)); }
            _ => { shared.lock().unwrap().text = "Testing... six reads after a three-second pause each, then six back to back. About 20 seconds.".into(); crate::labtools::drive_wake(shared.clone(), sys::data_dir()); }
        }
        self.local.insert(tool.key, (shared, stop));
    }

    fn lab_press(&mut self, ctx: &egui::Context, tool: &'static LabTool) {
        if tool.key == "corecheck" || tool.key == "wake" { self.local_press(tool); return; }
        let (args, confirm): (String, Option<String>) = match tool.key {
            "idle" => (if self.hw_text("labidle").is_empty() { "-TryShallowIdle 8".into() } else { "-ShallowIdleOff".into() }, None),
            "nvme" => (if self.hw_text("labnvme") == "1" { "-NvmeAwakeOff".into() } else { "-NvmeAwake".into() }, None),
            "offload" => {
                let moved: u32 = self.hw_text("laboffload").parse().unwrap_or(0);
                let names: Vec<String> = self.rows("OFF").iter().filter(|r| r.len() >= 3 && r[2] == "0").map(|r| r[0].clone()).collect();
                if moved > 0 { ("-OffloadOff".into(), None) }
                else if !names.is_empty() && self.rows("OFFSTATE").last().map(|r| r[0].trim() == "ok").unwrap_or(false) { (format!("-Offload {}", quote(&names)), Some(format!("Set {} to draw on the integrated graphics?\n\nIt applies the next time each program starts, and this card puts it back.", names.join(", ")))) }
                else { self.rows.remove("OFF"); self.rows.remove("OFFSTATE"); ("-OffloadPlan".into(), None) }
            }
            "devices" => {
                let ids: Vec<String> = self.rows("DEV").iter().filter(|r| r.len() >= 5 && r[4] == "0").map(|r| r[0].clone()).collect();
                let off = self.hw_text("labdevices").to_owned();
                if !off.is_empty() { (format!("-DeviceOn {}", quote(&off.split(';').map(String::from).collect::<Vec<_>>())), None) }
                else if !ids.is_empty() { (format!("-DeviceOff {}", quote(&ids)), Some(format!("Switch off {} unused device(s)?\n\nSame as Disable device in Device Manager. They can be switched back on from this card.", ids.len()))) }
                else { self.rows.remove("DEV"); ("-DevicePlan".into(), None) }
            }
            "tweaks" => { self.rows.remove("TWK"); self.lab_pick.clear(); (tool.args.into(), None) }
            _ => (tool.args.into(), None),
        };
        let mode = format!("Lab: {}", tool.title);
        match confirm {
            Some(text) => self.ask(tool.title, &text, "Yes", false, &mode, &args),
            None => self.run_lab(ctx, &mode, &args),
        }
    }

    pub fn run_lab(&mut self, ctx: &egui::Context, mode: &str, args: &str) {
        if self.busy() { self.status = "Busy: wait for the current run to finish.".into(); return; }
        self.lab_lines.clear();
        self.lab_args = args.to_owned();
        self.run_engine(ctx, mode, args, true, true);
    }

    /// A lab run ended: keep what it said on its card, and re-read which lab settings are applied if it changed one.
    pub fn lab_finished(&mut self, ctx: &egui::Context) {
        let title = self.mode.trim_start_matches("Lab: ").to_owned();
        if let Some(tool) = LAB.iter().find(|t| t.title == title) {
            let text = if self.lab_lines.is_empty() { "No result came back. Press Show at the bottom for the details.".to_owned() } else { self.lab_lines.join("\n") };
            self.lab_results.insert(tool.key, text);
        }
        self.status = format!("{title}: done.");
        let a = self.lab_args.clone();
        if a.starts_with("-TweakFix") { self.rows.remove("TWK"); self.lab_pick.clear(); }
        if a.starts_with("-Offload ") || a == "-OffloadOff" { self.rows.remove("OFF"); self.rows.remove("OFFSTATE"); }
        if a.starts_with("-DeviceO") { self.rows.remove("DEV"); }
        let changed = ["-TryShallowIdle", "-ShallowIdleOff", "-NvmeAwake", "-Offload ", "-OffloadOff", "-DeviceOff", "-DeviceOn", "-TweakFix"].iter().any(|p| a.starts_with(p));
        if changed { self.run_engine(ctx, "Lab state", "-LabState", true, true); }
    }

    /// One engine-driven tool: its card shows what it is for until it has run, then what it found.
    pub fn tool_card(&mut self, ui: &mut Ui, ctx: &egui::Context, tool: &'static LabTool) {
        if tool.key == "corecheck" || tool.key == "wake" {
            let mut finished: Option<String> = None;
            let live = self.local.get(tool.key).map(|(s, _)| { let p = s.lock().unwrap(); if p.done { finished = Some(p.text.clone()); } p.text.clone() });
            if let Some(text) = finished { self.local.remove(tool.key); self.lab_results.insert(tool.key, text); self.status = format!("{}: done.", tool.title); }
            let running = self.local.contains_key(tool.key);
            let text = if running { live.unwrap_or_default() } else { self.lab_results.get(tool.key).cloned().unwrap_or_else(|| tool.blurb.to_owned()) };
            let (button, enabled) = if running { if tool.key == "corecheck" { ("Stop", true) } else { ("Testing", false) } } else { (tool.button, true) };
            if action_card(ui, tool.key, tool.title, &text, button, enabled) { self.lab_press(ctx, tool); }
            return;
        }
        let running = self.busy() && self.mode == format!("Lab: {}", tool.title);
        let mut text = if running { "Working...".to_owned() } else { self.lab_results.get(tool.key).cloned().unwrap_or_else(|| tool.blurb.to_owned()) };
        // the findings are listed one by one under the card, so the card itself only carries the summary
        if tool.key == "tweaks" && !running && !self.rows("TWK").is_empty() { text = text.lines().last().unwrap_or("").to_owned(); }
        let button = self.lab_button(tool.key, tool.button);
        if action_card(ui, tool.key, tool.title, &text, &button, !self.busy()) { self.lab_press(ctx, tool); }
    }

    pub fn lab_page(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if !self.lab_state_read && !self.busy() && self.boot_scan { self.lab_state_read = true; self.run_engine(&ctx, "Lab state", "-LabState", true, true); }
        self.page_scroll(ui, "lab", |app, ui| {
            blurb(ui, "Measurements and checks, plus a few settings that are only kept when a before-and-after measurement on this PC shows them working. Everything here runs in user mode: no driver, nothing that touches a game.");
            for tool in LAB.iter().filter(|t| t.page == "lab") {
                if !tool.section.is_empty() { section_head(ui, tool.section); }
                app.tool_card(ui, &ctx, tool);
                if tool.key == "tweaks" { app.lab_findings(ui, &ctx); }
            }
        });
    }

    /// What the leftover scan found, one row each: tick what goes back to the Windows default, keep the rest.
    fn lab_findings(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let rows: Vec<Vec<String>> = self.rows("TWK").iter().filter(|r| r.len() >= 6).cloned().collect();
        if rows.is_empty() { return; }
        let mut picked: Vec<String> = Vec::new();
        for r in &rows {
            let (id, sev, title, found, why, fix) = (&r[0], r[1].as_str(), &r[2], &r[3], &r[4], r[5].as_str());
            let fixable = fix != "manual";
            let kept = self.lab_keep.contains(id);
            let p = ui.painter().clone();
            let width = ui.available_width() - 28.0;
            let dg = p.layout(format!("{found}. {why}"), ui_font(12.0), MUTED, (width - 250.0).max(200.0));
            let h = (dg.size().y + 40.0).max(58.0);
            let (outer, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
            let rect = Rect::from_min_max(Pos2::new(outer.left() + 28.0, outer.top()), outer.max);
            p.line_segment([Pos2::new(outer.left() + 12.0, rect.top() + 4.0), Pos2::new(outer.left() + 12.0, rect.bottom() - 4.0)], Stroke::new(1.0_f32, BORDER));
            p.rect_filled(rect, 8.0, CARD);
            p.rect_stroke(rect, 8.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
            let col = match sev { "harm" => WARN, "note" => FAINT, _ => MUTED };
            p.circle_filled(Pos2::new(rect.left() + 18.0, rect.top() + 20.0), 3.5, col);
            let tr = p.text(Pos2::new(rect.left() + 32.0, rect.top() + 20.0), Align2::LEFT_CENTER, title, semi(13.0), TEXT);
            let word = if kept { "KEPT BY YOU" } else { match sev { "harm" => "COSTS PERFORMANCE", "note" => "FOR YOUR INFORMATION", _ => "DOES NOTHING" } };
            p.text(Pos2::new(tr.right() + 10.0, rect.top() + 20.5), Align2::LEFT_CENTER, word, semi(10.0), if kept { ACCENT_TEXT } else { col });
            p.galley(Pos2::new(rect.left() + 32.0, rect.top() + 32.0), dg, MUTED);
            // right-hand side: put back (ticked) or keep
            let rx = rect.right() - 16.0;
            if !fixable {
                p.text(Pos2::new(rx, rect.center().y), Align2::RIGHT_CENTER, "not changed from here", ui_font(11.5), FAINT);
            } else if kept {
                let g = p.layout_no_wrap("Stop keeping".to_owned(), ui_font(11.5), ACCENT_TEXT);
                let lr = Rect::from_min_size(Pos2::new(rx - g.size().x, rect.center().y - 8.0), g.size());
                let resp = ui.interact(lr.expand(4.0), Id::new(("unkeep", id)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                p.galley_with_override_text_color(lr.min, g, if resp.hovered() { ACCENT_HOT } else { ACCENT_TEXT });
                if resp.clicked() { self.lab_keep.remove(id); self.save_settings(); }
            } else {
                let on = *self.lab_pick.entry(id.clone()).or_insert(sev == "harm");
                if on { picked.push(id.clone()); }
                let g = p.layout_no_wrap("Keep mine".to_owned(), ui_font(11.5), ACCENT_TEXT);
                let lr = Rect::from_min_size(Pos2::new(rx - g.size().x, rect.center().y - 8.0), g.size());
                let resp = ui.interact(lr.expand(4.0), Id::new(("keep", id)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand).on_hover_text("Leaves this setting as it is and stops offering to change it.");
                p.galley_with_override_text_color(lr.min, g, if resp.hovered() { ACCENT_HOT } else { ACCENT_TEXT });
                if resp.clicked() { self.lab_keep.insert(id.clone()); self.lab_pick.insert(id.clone(), false); self.save_settings(); }
                let tr = Rect::from_center_size(Pos2::new(lr.left() - 44.0, rect.center().y), Vec2::new(44.0, 24.0));
                let mut v = on;
                let mut child = ui.new_child(UiBuilder::new().max_rect(tr).id_salt(("pick", id)));
                if theme::toggle(&mut child, &mut v, false, true).on_hover_text("Ticked: goes back to the Windows default.").changed() { self.lab_pick.insert(id.clone(), v); }
                p.text(Pos2::new(tr.left() - 10.0, rect.center().y), Align2::RIGHT_CENTER, "Put back", ui_font(11.5), if on { TEXT } else { FAINT });
            }
            ui.add_space(-2.0);
        }
        ui.horizontal(|ui| {
            ui.add_space(28.0);
            let n = picked.len();
            if theme::button(ui, &format!("Put back {n} selected"), Btn::Primary, n > 0 && !self.busy(), 0.0).clicked() {
                self.ask("Left behind by other tweak tools", &format!("Put {n} setting(s) back to the Windows default?\n\nOnly the ones you ticked. Undo last run reverses the registry and power ones. Boot clock flags are removed for good (they are debugging options)."), "Put back", false,
                    "Lab: Left behind by other tweak tools", &format!("-TweakFix {}", quote(&picked)));
            }
            ui.label(RichText::new("Nothing changes until you press this. \"Keep mine\" leaves a setting alone for good.").font(ui_font(11.5)).color(FAINT));
        });
        ui.add_space(4.0);
        let _ = ctx;
    }
}

/// Which tab holds the setting behind a PC-check finding.
fn check_fix(name: &str) -> Option<&'static str> {
    let map: &[(&str, &str)] = &[("Game Mode", "Performance"), ("Fast Startup", "Performance"), ("Mouse acceleration", "Performance"), ("GPU scheduling (HAGS)", "GPU & display"),
        ("Display refresh", "GPU & display"), ("GPU driver", "GPU & display"), ("X3D power plan", "CPU & X3D"), ("CPU type", "CPU & X3D"), ("RAM", "BIOS"), ("Resizable BAR", "BIOS"),
        ("Above 4G Decoding", "BIOS"), ("Power plan", "Performance"), ("Game Bar", "Performance"), ("Startup apps", "Startup"), ("Sign-in tasks", "Startup"), ("Last boot", "Startup"),
        ("Background tools", "Startup"), ("Free space", "Cleanup"), ("Drive encryption", "Hardware & storage"), ("Page file", "Hardware & storage"), ("Memory compression", "Services & memory"),
        ("Network link", "Network"), ("Memory Integrity (HVCI)", "Advanced")];
    map.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| *v)
}

/// "[hh:mm:ss]   [WARN] Name (28 wide)  detail" -> (state, name, detail)
pub fn parse_check(text: &str) -> Option<(String, String, String)> {
    for state in ["PASS", "WARN", "INFO", "FAIL"] {
        let tag = format!("[{state}] ");
        if let Some(i) = text.find(&tag) {
            let rest = &text[i + tag.len()..];
            let chars: Vec<char> = rest.chars().collect();
            let (name, detail) = if chars.len() > 29 { (chars[..28].iter().collect::<String>(), chars[28..].iter().collect::<String>()) } else { (rest.to_owned(), String::new()) };
            return Some((state.to_owned(), name.trim().to_owned(), detail.trim().to_owned()));
        }
    }
    None
}

/// Lines a lab card shows: the readable ones, without the log's time stamp and category column.
pub fn lab_line(level: &str, text: &str) -> Option<String> {
    if !matches!(level, "OK" | "WARN" | "INFO" | "ERR" | "ERROR") { return None; }
    let s = engine::unstamp(text);
    if s.starts_with("Shell:") || s.starts_with("Undo journal") || s.starts_with("OS:") || s.starts_with("CPU:") || s.starts_with("RAM:") { return None; }
    let mut s = s.to_owned();
    for cat in ["REG  ", "GPU  ", "DEV  ", "SES  ", "SVC  ", "CMD  ", "NET  ", "USB  ", "IRQ  ", "BOOT ", "PROC ", "TASK ", "FILE ", "POWER "] {
        if let Some(rest) = s.strip_prefix(cat) {
            let mut c = rest.chars();
            if let Some(first) = c.next() { s = format!("{}{}", first.to_uppercase(), c.as_str()); }
            break;
        }
    }
    Some(format!("{}{s}", if level == "WARN" || level.starts_with("ERR") { "!  " } else { "" }))
}
