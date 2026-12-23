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
    pub fn is_part(&self) -> bool { self.sw.starts_with("Part_") }
    pub fn is_swap(&self) -> bool { self.sw.starts_with("Swap_") }
    pub fn is_reg(&self) -> bool { self.sw.starts_with("Reg_") }
    pub fn reg_id(&self) -> &'static str { &self.sw[4..] }
    pub fn short(&self) -> &'static str {
        let first = self.desc.split('\n').next().unwrap_or("");
        if self.is_part() || self.is_swap() { if let Some(at) = self.desc.find("\nCost:").or_else(|| self.desc.find("\nCareful:")) { let end = self.desc[at + 1..].find('\n').map(|e| at + 1 + e).unwrap_or(self.desc.len()); return &self.desc[..end]; } }
        first
    }
}

pub fn feature(sw: &str) -> Option<&'static Feature> { FEATURES.iter().find(|f| f.sw == sw) }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Overview, Check, MyPc, Restore, Tweaks, OpenMouse, Polling, Latency, Games, Startup, Processes, Services, Uninstaller, Cleanup, Lab, Bios }

pub struct Tab {
    pub name: &'static str,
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
        tweaks("Strip Windows", "Takes parts out of Windows itself, one by one, or swaps them for something better. Nothing here is switched on for you. Anything this PC uses stays, and each removal can be put back."),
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

pub fn locate(page: &str) -> Option<(usize, usize)> {
    for (s, sec) in SECTIONS.iter().enumerate() {
        for (t, tab) in sec.tabs.iter().enumerate() {
            if tab.kind == Kind::Tweaks && tab.page == page || tab.name == page { return Some((s, t)); }
        }
    }
    None
}

/// Done is done: what these take out has to be installed again.
pub const ONE_WAY: &[&str] = &["KeepApps", "KeepOneDrive", "KeepFeatures", "ReclaimDisk", "RemoveEdge", "X3dSteering", "XboxAchievements"];

pub const RESTART: &[&str] = &["HagsOn", "MsiMode", "MsiNic", "NoMPO", "NvPstate", "AmdUlps", "GroupServices", "KeepFeatures", "RemoveDefender",
    "Reg_powerthrottle", "Reg_prefetch", "Reg_pagingexec", "NoMitigations", "NoHVCI", "NoTeredo", "NoNagle", "NoSyncServices", "NoMemoryCompression", "NoNetDiscovery",
    "Part_xboxsvc", "Part_rdc", "Part_vbscript", "Part_iemode", "Part_smb1", "Part_smbdirect", "Part_pdfprinter", "Part_webprint", "Part_wcf", "Part_recall", "Part_wsl", "Part_hyperv", "Part_netfx3"];

pub const GROUPS: &[(&str, &str, &[&str])] = &[
    ("Strip Windows", "SWAP FOR SOMETHING BETTER", &["Swap_vlc", "Swap_qview", "Swap_sumatra"]),
    ("Strip Windows", "XBOX", &["Part_xboxapp", "Part_gamingservices", "Part_xboxid", "Part_xboxtcui", "Part_xboxsvc"]),
    ("Strip Windows", "APPS THAT COME WITH WINDOWS", &["RemoveEdge", "Part_photos", "Part_players", "Part_paint", "Part_notepad", "Part_snip", "Part_terminal", "Part_calc", "Part_codecs", "Part_hevc", "Part_promos", "Part_store", "Part_healthtools", "Part_rdc"]),
    ("Strip Windows", "OLD AND RARELY USED COMPONENTS", &["Part_openssh", "Part_printmgmt", "Part_vbscript", "Part_iemode", "Part_onesync", "Part_wordpad", "Part_wmic", "Part_xpsviewer"]),
    ("Strip Windows", "FACE, PEN, SPEECH AND READING", &["Part_helloface", "Part_handwriting", "Part_ocr", "Part_speech", "Part_tts"]),
    ("Strip Windows", "DRIVERS AND LANGUAGES FOR OTHER PCS", &["Part_wifidrivers", "Part_landrivers", "Part_otherlang"]),
    ("Strip Windows", "WINDOWS FEATURES", &["Part_smb1", "Part_smbdirect", "Part_pdfprinter", "Part_webprint", "Part_wcf", "Part_recall", "Part_wsl", "Part_hyperv", "Part_netfx3"]),
    ("Desktop", "LOOK AND FEEL", &["SnappyUI", "DarkMode", "Reg_menudelay", "Reg_transparency", "Reg_wallquality"]),
    ("Desktop", "TASKBAR AND START", &["CleanTaskbar", "Reg_taskbarclean", "TaskbarLeft", "Reg_nevercombine", "Reg_endtask", "ShowSeconds", "StartNoRecommended"]),
    ("Desktop", "RIGHT-CLICK MENU", &["Reg_ctxapps", "Reg_ctxshare"]),
    ("Desktop", "FILE EXPLORER", &["OpenToThisPC", "CompactExplorer", "HideHomeGallery", "ShowHiddenFiles", "NoRecentItems", "LongPaths"]),
    ("Desktop", "WINDOWS AND POP-UPS", &["Reg_snapbar", "Reg_aeroshake", "Reg_droptray", "Reg_lowdisknag", "Reg_settingshome"]),
    ("Desktop", "SIGNING IN AND SHUTTING DOWN", &["Reg_nolockscreen", "Reg_numlock", "Reg_verbosestatus"]),
    ("Services & memory", "SERVICES", &["KeepServices", "SvcTrim", "LeanServices", "KeepFeatures"]),
    ("Services & memory", "ONE THING AT A TIME", &["NoConnectedDevices", "NoSyncServices", "NoNetDiscovery", "NoTouchKeyboard", "NoPushNotifications"]),
    ("Services & memory", "MEMORY, STARTING AND SHUTTING DOWN", &["Reg_startupdelay", "Reg_fastshutdown", "Reg_prefetch", "Reg_pagingexec"]),
];
pub fn place(f: &Feature) -> (usize, usize) {
    for (i, g) in GROUPS.iter().enumerate() { if g.0 == f.page { if let Some(k) = g.2.iter().position(|s| *s == f.sw) { return (i, k); } } }
    (usize::MAX, 0)
}

pub const LOW_COUNT: &[&str] = &["SvcTrim", "LeanServices", "GroupServices", "NoSysMain", "NoIndexing", "NoBackgroundApps", "NoSyncServices",
    "NoNetDiscovery", "NoConnectedDevices", "NoUpdaterTasks", "NoVendorBloat", "NoGameBar", "NvLean", "KeepApps", "KeepAI", "KeepOneDrive", "KeepEdge", "KeepTelemetry", "KeepServices", "KeepFeatures"];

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
