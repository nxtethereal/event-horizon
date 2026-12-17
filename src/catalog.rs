//! What the app offers and where it lives: six sections, each with tabs.
pub use crate::catalog_data::FEATURES;

pub struct Feature {
    pub page: &'static str,
    pub sw: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub rec: bool,
    pub inverted: bool,
    pub parent: &'static str,
    pub danger: bool,
    pub light: bool,
    pub hardware: bool,
    pub confirm: &'static str,
    pub vendor: &'static str,
    pub anticheat: bool,
    pub group: &'static str,
    pub cpu: &'static str,
    pub used_for: &'static str,
}

impl Feature {
    pub fn is_reg(&self) -> bool { self.sw.starts_with("Reg_") }
    pub fn reg_id(&self) -> &'static str { &self.sw[4..] }
    /// First paragraph: what the card shows before "Details" is opened.
    pub fn short(&self) -> &'static str { self.desc.split('\n').next().unwrap_or("") }
}

pub fn feature(sw: &str) -> Option<&'static Feature> { FEATURES.iter().find(|f| f.sw == sw) }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Overview, Check, MyPc, Restore, Tweaks, OpenMouse, Polling, Latency, Games, Startup, Processes, Services, Uninstaller, Cleanup, Lab, Bios }

pub struct Tab {
    pub name: &'static str,
    /// For `Kind::Tweaks`: the catalog page whose features this tab lists.
    pub page: &'static str,
    pub blurb: &'static str,
    pub kind: Kind,
}

pub struct Section { pub name: &'static str, pub tabs: &'static [Tab] }

const fn tweaks(name: &'static str, blurb: &'static str) -> Tab { Tab { name, page: name, blurb, kind: Kind::Tweaks } }
const fn tool(name: &'static str, kind: Kind, blurb: &'static str) -> Tab { Tab { name, page: "", blurb, kind } }

pub const SECTIONS: &[Section] = &[
    Section { name: "Home", tabs: &[
        tool("Overview", Kind::Overview, "Scan this PC, see what is applied, and take the recommended setup."),
        tool("PC check", Kind::Check, "Read-only assessment of this PC, with a link to the setting behind each finding."),
        tool("My PC", Kind::MyPc, "This PC's hardware in detail, with a live CPU clock."),
        tool("Restore", Kind::Restore, "Undo, revert, updates and logs."),
    ] },
    Section { name: "Tweaks", tabs: &[
        tweaks("Performance", "Core settings that affect frame pacing. None of them touch anything anti-cheat inspects."),
        tweaks("GPU & display", "Graphics driver and display pipeline. Only options for the detected GPU vendor are shown."),
        tweaks("CPU & X3D", "Scheduling and power behaviour. X3D options are shown only on the processors they apply to."),
        tweaks("Input & latency", "Mouse, keyboard and the USB input path."),
        tweaks("Network", "Packet handling and DNS. These reduce jitter; they do not lower ping to the game server."),
    ] },
    Section { name: "Debloat", tabs: &[
        tweaks("Privacy & apps", "Telemetry, advertising, Windows AI, preinstalled apps, OneDrive and Edge."),
        tweaks("Services & memory", "Background services, start-up behaviour and memory management."),
        tweaks("Desktop", "Appearance and shell behaviour. No effect on frame rate."),
        tweaks("Updates & drivers", "What Windows Update installs, and when."),
        tweaks("Hardware & storage", "Device, power and drive features that can be switched off when unused."),
        tweaks("Advanced", "Security trade-offs with a real cost or risk. Off by default and reversible. Read each warning."),
    ] },
    Section { name: "Mouse", tabs: &[
        tool("OpenMouse", Kind::OpenMouse, "DPI, polling rate, lift-off, debounce and the rest of what lives inside the mouse."),
        tool("Polling", Kind::Polling, "What the mouse really delivers, and what it is plugged into."),
        tool("Latency", Kind::Latency, "Where the milliseconds go between hand and screen."),
    ] },
    Section { name: "Tools", tabs: &[
        tool("Games", Kind::Games, "Per-game Windows settings for the games detected on this PC."),
        tool("Startup", Kind::Startup, "Programs that start with Windows."),
        tool("Processes", Kind::Processes, "Where the process count comes from, and a way to close a background program."),
        tool("Services", Kind::Services, "Running services, what each is for, and which can be turned off."),
        tool("Uninstaller", Kind::Uninstaller, "Uninstall a program and remove what it leaves behind."),
        tool("Cleanup", Kind::Cleanup, "Temporary files, caches and leftovers."),
        Tab { name: "Browsers", page: "Browsers", blurb: "Install an alternative browser from the vendor's own winget package, or trim the one you use.", kind: Kind::Tweaks },
    ] },
    Section { name: "Diagnose", tabs: &[
        tool("Lab", Kind::Lab, "Measurements, checks, and settings that are kept only when a test on this PC shows them working."),
        tool("BIOS", Kind::Bios, "Firmware read-out and recommended settings for this CPU and motherboard."),
    ] },
];

/// Where a catalog page lives: (section index, tab index).
pub fn locate(page: &str) -> Option<(usize, usize)> {
    for (s, sec) in SECTIONS.iter().enumerate() {
        for (t, tab) in sec.tabs.iter().enumerate() {
            if tab.kind == Kind::Tweaks && tab.page == page || tab.name == page { return Some((s, t)); }
        }
    }
    None
}

/// Only these take effect after a restart; everything else is live straight away.
pub const RESTART: &[&str] = &["HagsOn", "MsiMode", "MsiNic", "NoMPO", "NvPstate", "AmdUlps", "GroupServices", "KeepFeatures", "RemoveDefender",
    "Reg_powerthrottle", "Reg_prefetch", "Reg_pagingexec", "NoMitigations", "NoHVCI", "NoTeredo", "NoNagle", "NoSyncServices", "NoMemoryCompression", "NoNetDiscovery"];

/// Added to the Competitive profile by "Lowest process count".
pub const LOW_COUNT: &[&str] = &["SvcTrim", "LeanServices", "GroupServices", "NoSysMain", "NoIndexing", "NoBackgroundApps", "NoSyncServices",
    "NoNetDiscovery", "NoConnectedDevices", "NoUpdaterTasks", "NoVendorBloat", "NoGameBar", "NvLean", "KeepApps", "KeepAI", "KeepOneDrive", "KeepEdge", "KeepTelemetry", "KeepServices", "KeepFeatures"];

pub const PROFILES: &[&str] = &["Competitive", "Lowest process count", "Light touch", "Everything safe"];

/// Same classes as the engine's Get-CpuInfo.
pub fn cpu_class(name: &str) -> &'static str {
    let has = |list: &[&str]| list.iter().any(|x| name.contains(x));
    if name.contains("9950X3D2") { return "x3d-dualcache"; }
    if has(&["7900X3D", "7950X3D", "9900X3D", "9950X3D", "9965X3D", "HX3D"]) { return "x3d-dual"; }
    if name.contains("X3D") { return "x3d-single"; }
    if has(&["9900X", "9950X"]) { return "ryzen-park"; }
    if name.contains("AMD") || name.contains("Ryzen") { return "amd"; }
    if name.contains("Intel") { return "intel"; }
    "other"
}
pub fn steers(class: &str) -> bool { matches!(class, "x3d-dual" | "x3d-dualcache" | "ryzen-park") }
