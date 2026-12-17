//! NVIDIA driver settings: the global profile behind NVIDIA Control Panel > Manage 3D settings, read and written through
//! NVAPI, the driver's own documented interface. nvapi64.dll ships with the graphics driver, so nothing is added to the PC
//! and no kernel driver is involved. Function and setting IDs are from NVIDIA's nvapi_interface.h and NvApiDriverSettings.h.
//!
//! The native calls run in a short-lived copy of this program (EventHorizon.exe --nv ...), so a driver that misbehaves
//! can only end that helper, never the window.
use crate::sys;
use std::collections::BTreeMap;

pub const POWER_MODE: u32 = 0x1057_EB71;    // PREFERRED_PSTATE: 0 normal, 1 prefer maximum performance, 5 optimal power
pub const PRE_RENDER: u32 = 0x007B_A09E;    // PRERENDERLIMIT: frames queued ahead of the GPU, 0 = the application decides
pub const LOW_LATENCY: u32 = 0x0005_F543;   // what the control panel shows for Low Latency Mode: 0 off, 1 on, 2 ultra
pub const SHADER_CACHE: u32 = 0x00AC_8497;  // PS_SHADERDISKCACHE_MAX_SIZE in MB, 0xFFFFFFFF = unlimited
pub const VSYNC: u32 = 0x00A8_79CF;         // VSYNCMODE
pub const FRAME_CAP: u32 = 0x1083_5002;     // FRL_FPS: 0 = off
pub const ALL: [u32; 6] = [POWER_MODE, LOW_LATENCY, PRE_RENDER, SHADER_CACHE, VSYNC, FRAME_CAP];
const VSYNC_OFF: u32 = 0x0841_6747;
const NOT_FOUND: i32 = -160;                // NVAPI_SETTING_NOT_FOUND: the profile does not override it, so the driver default applies

fn before_file() -> std::path::PathBuf { sys::data_dir().join("nvidia-before.txt") }
fn hex(v: u32) -> String { format!("0x{v:08X}") }
fn parse_hex(s: &str) -> Option<u32> { let s = s.trim(); u32::from_str_radix(s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")).unwrap_or(s), 16).ok() }

fn read_before() -> BTreeMap<u32, String> {
    let mut d = BTreeMap::new();
    if let Ok(t) = std::fs::read_to_string(before_file()) { for line in t.lines() { if let Some((k, v)) = line.split_once('=') { if let Some(id) = parse_hex(k) { d.insert(id, v.trim().to_owned()); } } } }
    d
}

/// What the driver side has to offer. The real one talks to nvapi64.dll; the rig's keeps values in a file.
trait Driver {
    /// Ok(Some(v)) = read, Ok(None) = not overridden in the profile, Err(code) = an NVAPI error
    fn get(&mut self, id: u32) -> Result<Option<u32>, i32>;
    fn set(&mut self, id: u32, value: u32) -> i32;
    fn restore(&mut self, id: u32) -> i32;
    fn save(&mut self) -> Result<(), String>;
}

/// Helper entry point: EventHorizon.exe --nv <result file> read | set id=value,... | undo
/// Every verb ends by writing the current state of all settings, read back from the driver.
pub fn helper(args: &[String]) {
    let Some(out_file) = args.first() else { return };
    let verb = args.get(1).map(|s| s.as_str()).unwrap_or("read");
    let mut lines: Vec<String> = Vec::new();
    match imp::open() {
        Err(e) => lines.push(format!("status={}", e.replace(['\r', '\n'], " "))),
        Ok(mut s) => {
            let mut status = "ok".to_owned();
            if verb == "set" && args.len() > 2 {
                let mut before = read_before();
                let mut grew = false;
                for pair in args[2].split(',') {
                    let Some((k, v)) = pair.split_once('=') else { continue };
                    let (Some(id), Some(value)) = (parse_hex(k), parse_hex(v)) else { continue };
                    if !ALL.contains(&id) { continue; }   // only the settings this window owns
                    if !before.contains_key(&id) {
                        match s.get(id) {
                            Ok(Some(old)) => { before.insert(id, hex(old)); grew = true; }
                            Ok(None) => { before.insert(id, "default".into()); grew = true; }
                            Err(r) => { lines.push(format!("fail={} could not be read first (NVAPI {r}), so it was left alone", hex(id))); continue; }
                        }
                    }
                    let w = s.set(id, value);
                    if w != 0 { lines.push(format!("fail={} was refused by the driver (NVAPI {w})", hex(id))); }
                }
                if grew { let _ = std::fs::write(before_file(), before.iter().map(|(k, v)| format!("{}={v}", hex(*k))).collect::<Vec<_>>().join("\r\n") + "\r\n"); }
                if let Err(e) = s.save() { status = e; }
            } else if verb == "undo" {
                for (id, v) in read_before() {
                    let r = if v == "default" { s.restore(id) } else if let Some(value) = parse_hex(&v) { s.set(id, value) } else { 0 };
                    if r != 0 && r != NOT_FOUND { lines.push(format!("fail={} could not be put back (NVAPI {r})", hex(id))); }
                }
                if let Err(e) = s.save() { status = e; }
                if !lines.iter().any(|l| l.starts_with("fail=")) { let _ = std::fs::remove_file(before_file()); }
            }
            for id in ALL {
                lines.push(format!("{}={}", hex(id), match s.get(id) { Ok(Some(v)) => hex(v), Ok(None) => "default".into(), Err(r) => format!("error {r}") }));
            }
            lines.insert(0, format!("status={status}"));
        }
    }
    let _ = std::fs::write(out_file, lines.join("\r\n") + "\r\n");
    // a plain record of what was asked and what the driver answered, for the support report
    let log = sys::data_dir().join("nvidia.log");
    if std::fs::metadata(&log).map(|m| m.len() > 64 * 1024).unwrap_or(false) { let _ = std::fs::remove_file(&log); }
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&log) {
        let _ = write!(f, "{}  {verb}{}\r\n    {}\r\n", sys::utc_now_iso(), args.get(2).map(|a| format!(" {a}")).unwrap_or_default(), lines.join("\r\n    "));
    }
}

// ---------------------------------------------------------------- window side

#[derive(Default, Clone, Debug)]
pub struct State {
    pub error: Option<String>,            // None when the read worked
    pub values: BTreeMap<u32, String>,    // "0x........", "default" or "error n"
    pub failures: Vec<String>,
    pub can_undo: bool,
}

impl State {
    pub fn has(&self, id: u32) -> Option<u32> { self.values.get(&id).filter(|s| s.starts_with("0x")).and_then(|s| parse_hex(s)) }
    pub fn is_default(&self, id: u32) -> bool { self.values.get(&id).map(|s| s == "default").unwrap_or(false) }

    pub fn parse(text: &str) -> State {
        let mut st = State::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            if k == "status" { if v != "ok" { st.error = Some(v.to_owned()); } }
            else if k == "fail" { st.failures.push(v.to_owned()); }
            else if let Some(id) = parse_hex(k) { st.values.insert(id, v.trim().to_owned()); }
        }
        if st.error.is_none() && st.values.is_empty() { st.error = Some("The NVIDIA driver returned no settings.".into()); }
        st
    }

    // ---- what each value means, in the control panel's own words
    pub fn power_text(&self) -> String {
        match self.has(POWER_MODE) { None => if self.is_default(POWER_MODE) { "Driver default".into() } else { "Not readable".into() },
            Some(1) => "Prefer maximum performance".into(), Some(0) => "Normal".into(), Some(5) => "Optimal power".into(), Some(3) => "Prefer consistent performance".into(), Some(2) => "Driver controlled".into(), Some(v) => format!("Custom ({v})") }
    }
    pub fn power_ok(&self) -> bool { self.has(POWER_MODE) == Some(1) }
    pub fn latency_text(&self) -> &'static str {
        if let Some(v) = self.has(LOW_LATENCY) { return if v == 2 { "Ultra" } else if v == 1 { "On" } else { "Off" }; }
        if self.has(PRE_RENDER) == Some(1) { return "On"; }
        if self.is_default(LOW_LATENCY) || self.values.contains_key(&PRE_RENDER) { "Off" } else { "Not readable" }
    }
    pub fn latency_ok(&self) -> bool { matches!(self.latency_text(), "On" | "Ultra") }
    pub fn cache_text(&self) -> String {
        match self.has(SHADER_CACHE) { None => if self.is_default(SHADER_CACHE) { "Driver default".into() } else { "Not readable".into() },
            Some(0xFFFF_FFFF) => "Unlimited".into(), Some(0) => "Off".into(), Some(v) if v >= 1024 => { let g = v as f64 / 1024.0; if (g - g.round()).abs() < 0.05 { format!("{g:.0} GB") } else { format!("{g:.1} GB") } }, Some(v) => format!("{v} MB") }
    }
    pub fn cache_ok(&self) -> bool { self.has(SHADER_CACHE) == Some(0xFFFF_FFFF) }
    pub fn vsync_text(&self) -> &'static str {
        match self.has(VSYNC) { None => if self.is_default(VSYNC) { "Decided by each game" } else { "Not readable" },
            Some(0x6092_5292) => "Decided by each game", Some(VSYNC_OFF) => "Off", Some(0x4781_4940) => "On", Some(0x1888_8888) => "Fast", Some(_) => "Custom" }
    }
    pub fn vsync_ok(&self) -> bool { self.has(VSYNC) == Some(VSYNC_OFF) }
    pub fn cap_text(&self) -> String {
        match self.has(FRAME_CAP) { None => if self.is_default(FRAME_CAP) { "Off".into() } else { "Not readable".into() }, Some(0) => "Off".into(), Some(v) => format!("{v} fps") }
    }
    pub fn all_ok(&self) -> bool { self.power_ok() && self.latency_ok() && self.cache_ok() && self.vsync_ok() }

    pub fn recommended_args(&self) -> String {
        let mut set: Vec<String> = Vec::new();
        if !self.power_ok() { set.push(format!("{}={}", hex(POWER_MODE), hex(1))); }
        if !self.latency_ok() { set.push(format!("{}={}", hex(LOW_LATENCY), hex(1))); set.push(format!("{}={}", hex(PRE_RENDER), hex(1))); }
        if !self.cache_ok() { set.push(format!("{}={}", hex(SHADER_CACHE), hex(0xFFFF_FFFF))); }
        if !self.vsync_ok() { set.push(format!("{}={}", hex(VSYNC), hex(VSYNC_OFF))); }
        set.join(",")
    }
}

/// Runs the helper and reads what it wrote. Blocking: call it off the UI thread.
pub fn run(verb: &str, argument: Option<&str>) -> State {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let out = std::env::temp_dir().join(format!("eh-nv-{}-{stamp}.txt", std::process::id()));
    let mut st = match std::env::current_exe() {
        Err(e) => State { error: Some(format!("The NVIDIA settings helper could not start ({e}).")), ..Default::default() },
        Ok(exe) => {
            let mut cmd = std::process::Command::new(exe);
            cmd.arg("--nv").arg(&out).arg(verb);
            if let Some(a) = argument { cmd.arg(a); }
            #[cfg(windows)]
            { use std::os::windows::process::CommandExt; cmd.creation_flags(0x0800_0000); }   // no console window
            match cmd.spawn() {
                Err(e) => State { error: Some(format!("The NVIDIA settings helper could not start ({e}).")), ..Default::default() },
                Ok(mut child) => {
                    let started = std::time::Instant::now();
                    let mut timed_out = false;
                    loop {
                        match child.try_wait() { Ok(Some(_)) => break, Ok(None) => {}, Err(_) => break }
                        if started.elapsed().as_secs() >= 20 { let _ = child.kill(); timed_out = true; break; }
                        std::thread::sleep(std::time::Duration::from_millis(40));
                    }
                    if timed_out { State { error: Some("The NVIDIA driver did not answer within 20 seconds.".into()), ..Default::default() } }
                    else { match std::fs::read_to_string(&out) { Ok(t) => State::parse(&t), Err(_) => State { error: Some("The NVIDIA driver interface stopped unexpectedly. Nothing was changed by this app.".into()), ..Default::default() } } }
                }
            }
        }
    };
    let _ = std::fs::remove_file(&out);
    st.can_undo = before_file().exists();
    st
}

pub fn self_test() -> String {
    let mut bad: Vec<&str> = Vec::new();
    let s = State::parse("status=ok\r\n0x1057EB71=0x00000000\r\n0x0005F543=default\r\n0x007BA09E=0x00000001\r\n0x00AC8497=0x00002800\r\n0x00A879CF=0x60925292\r\n0x10835002=0x000000F0\r\n");
    if s.power_text() != "Normal" || s.power_ok() { bad.push("power"); }
    if s.latency_text() != "On" || !s.latency_ok() { bad.push("latency via pre-render"); }
    if s.cache_text() != "10 GB" || s.cache_ok() { bad.push("cache"); }
    if s.vsync_text() != "Decided by each game" || s.vsync_ok() { bad.push("vsync"); }
    if s.cap_text() != "240 fps" { bad.push("cap"); }
    if s.recommended_args() != "0x1057EB71=0x00000001,0x00AC8497=0xFFFFFFFF,0x00A879CF=0x08416747" { bad.push("recommended"); }
    let done = State::parse("status=ok\n0x1057EB71=0x00000001\n0x0005F543=0x00000002\n0x007BA09E=0x00000001\n0x00AC8497=0xFFFFFFFF\n0x00A879CF=0x08416747\n0x10835002=default\n");
    if !done.all_ok() || !done.recommended_args().is_empty() || done.latency_text() != "Ultra" || done.cap_text() != "Off" { bad.push("all set"); }
    let err = State::parse("status=The NVIDIA driver's nvapi64.dll was not found. Install the NVIDIA graphics driver first.\n");
    if err.error.is_none() { bad.push("error"); }
    if State::parse("").error.is_none() { bad.push("empty"); }
    let f = State::parse("status=ok\nfail=0x00A879CF was refused by the driver (NVAPI -1)\n0x00A879CF=default\n");
    if f.failures.len() != 1 { bad.push("failure line"); }
    if bad.is_empty() { "nvidia value reading: 10 of 10 ok".into() } else { format!("nvidia value reading FAILED: {}", bad.join(", ")) }
}

#[cfg(windows)]
mod imp {
    use super::{Driver, NOT_FOUND};
    use std::ffi::c_void;
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    // NVDRS_SETTING (version 1, packed to 4): version, name[2048 x u16], id, type, location, two flags, predefined value, current value
    const STRUCT_SIZE: usize = 12320;
    const OFF_ID: usize = 4100;
    const OFF_TYPE: usize = 4104;
    const OFF_CURRENT: usize = 8220;
    const STRUCT_VERSION: u32 = 0x10000 | STRUCT_SIZE as u32;

    type Query = unsafe extern "C" fn(u32) -> *mut c_void;
    type FnVoid = unsafe extern "C" fn() -> i32;
    type FnOut = unsafe extern "C" fn(*mut *mut c_void) -> i32;
    type FnHandle = unsafe extern "C" fn(*mut c_void) -> i32;
    type FnHandleOut = unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> i32;
    type FnGet = unsafe extern "C" fn(*mut c_void, *mut c_void, u32, *mut u8) -> i32;
    type FnSet = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut u8) -> i32;
    type FnId = unsafe extern "C" fn(*mut c_void, *mut c_void, u32) -> i32;

    pub struct Session { query: Query, session: *mut c_void, profile: *mut c_void, get: FnGet, set: FnSet, restore: FnId }

    unsafe fn func(query: Query, id: u32) -> Result<*mut c_void, String> {
        let p = query(id);
        if p.is_null() { Err(format!("this driver does not offer function 0x{id:08X}")) } else { Ok(p) }
    }
    fn check(code: i32, what: &str) -> Result<(), String> { if code == 0 { Ok(()) } else { Err(format!("could not {what} (NVAPI {code})")) } }
    fn new_setting() -> Vec<u8> { let mut b = vec![0u8; STRUCT_SIZE]; b[0..4].copy_from_slice(&STRUCT_VERSION.to_le_bytes()); b }

    pub fn open() -> Result<Session, String> {
        unsafe {
            let name: Vec<u16> = "nvapi64.dll".encode_utf16().chain(std::iter::once(0)).collect();
            let lib = LoadLibraryW(name.as_ptr());
            if lib.is_null() { return Err("The NVIDIA driver's nvapi64.dll was not found. Install the NVIDIA graphics driver first.".into()); }
            let Some(q) = GetProcAddress(lib, b"nvapi_QueryInterface\0".as_ptr()) else { return Err("The NVIDIA driver's nvapi64.dll has no query interface.".into()) };
            let query: Query = std::mem::transmute(q);
            check(std::mem::transmute::<_, FnVoid>(func(query, 0x0150_E828)?)(), "start NVAPI")?;
            let mut session: *mut c_void = std::ptr::null_mut();
            check(std::mem::transmute::<_, FnOut>(func(query, 0x0694_D52E)?)(&mut session), "open a settings session")?;
            check(std::mem::transmute::<_, FnHandle>(func(query, 0x375D_BD6B)?)(session), "load the driver settings")?;
            let mut profile: *mut c_void = std::ptr::null_mut();
            check(std::mem::transmute::<_, FnHandleOut>(func(query, 0xDA84_66A0)?)(session, &mut profile), "open the global profile")?;
            Ok(Session { query, session, profile,
                get: std::mem::transmute::<_, FnGet>(func(query, 0x73BF_8338)?),
                set: std::mem::transmute::<_, FnSet>(func(query, 0x577D_D202)?),
                restore: std::mem::transmute::<_, FnId>(func(query, 0x53F0_381E)?) })
        }
    }

    impl Driver for Session {
        fn get(&mut self, id: u32) -> Result<Option<u32>, i32> {
            let mut b = new_setting();
            let r = unsafe { (self.get)(self.session, self.profile, id, b.as_mut_ptr()) };
            if r == 0 { Ok(Some(u32::from_le_bytes([b[OFF_CURRENT], b[OFF_CURRENT + 1], b[OFF_CURRENT + 2], b[OFF_CURRENT + 3]]))) } else if r == NOT_FOUND { Ok(None) } else { Err(r) }
        }
        fn set(&mut self, id: u32, value: u32) -> i32 {
            let mut b = new_setting();
            b[OFF_ID..OFF_ID + 4].copy_from_slice(&id.to_le_bytes());
            b[OFF_TYPE..OFF_TYPE + 4].copy_from_slice(&0u32.to_le_bytes());   // NVDRS_DWORD_TYPE
            b[OFF_CURRENT..OFF_CURRENT + 4].copy_from_slice(&value.to_le_bytes());
            unsafe { (self.set)(self.session, self.profile, b.as_mut_ptr()) }
        }
        fn restore(&mut self, id: u32) -> i32 { unsafe { (self.restore)(self.session, self.profile, id) } }
        fn save(&mut self) -> Result<(), String> { unsafe { check(std::mem::transmute::<_, FnHandle>(func(self.query, 0xFCBC_7E14)?)(self.session), "save the driver settings") } }
    }

    impl Drop for Session {
        fn drop(&mut self) {
            unsafe {
                if !self.session.is_null() { if let Ok(f) = func(self.query, 0xDAD9_CFF8) { std::mem::transmute::<_, FnHandle>(f)(self.session); } }
                if let Ok(f) = func(self.query, 0xD22B_DD7E) { std::mem::transmute::<_, FnVoid>(f)(); }
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    //! The rig's stand-in driver: values live in a file, so set / undo / read can be exercised end to end.
    use super::{Driver, NOT_FOUND};
    use std::collections::BTreeMap;
    pub struct Session { v: BTreeMap<u32, u32>, path: std::path::PathBuf }
    pub fn open() -> Result<Session, String> {
        if std::env::var("EVENTHORIZON_FAKE_NV").as_deref() == Ok("none") { return Err("The NVIDIA driver's nvapi64.dll was not found. Install the NVIDIA graphics driver first.".into()); }
        let path = std::path::PathBuf::from("/tmp/fake-nv.txt");
        let mut v = BTreeMap::new();
        match std::fs::read_to_string(&path) {
            Ok(t) => for l in t.lines() { if let Some((k, x)) = l.split_once('=') { if let (Ok(k), Ok(x)) = (k.parse(), x.parse()) { v.insert(k, x); } } },
            Err(_) => { v.insert(super::POWER_MODE, 0); v.insert(super::SHADER_CACHE, 4096); v.insert(super::FRAME_CAP, 237); }
        }
        Ok(Session { v, path })
    }
    impl Driver for Session {
        fn get(&mut self, id: u32) -> Result<Option<u32>, i32> { Ok(self.v.get(&id).copied()) }
        fn set(&mut self, id: u32, value: u32) -> i32 { self.v.insert(id, value); 0 }
        fn restore(&mut self, id: u32) -> i32 { if self.v.remove(&id).is_some() { 0 } else { NOT_FOUND } }
        fn save(&mut self) -> Result<(), String> { std::fs::write(&self.path, self.v.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("\n")).map_err(|e| e.to_string()) }
    }
}
