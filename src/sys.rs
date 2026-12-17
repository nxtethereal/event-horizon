//! What the app reads about this PC by itself (no WMI, no helper process). The engine fills in the rest on a scan.
use std::path::PathBuf;

pub fn data_dir() -> PathBuf {
    if let Ok(d) = std::env::var("EVENTHORIZON_DATA") { return PathBuf::from(d); }
    #[cfg(windows)]
    { PathBuf::from(std::env::var("ProgramData").unwrap_or_else(|_| "C:\\ProgramData".into())).join("EventHorizon") }
    #[cfg(not(windows))]
    { PathBuf::from("/usr/share/EventHorizon") }
}

pub fn cpu_name() -> String {
    if let Ok(f) = std::env::var("EVENTHORIZON_FAKE_CPU") { if !f.is_empty() { return f; } }
    imp::reg_string("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0", "ProcessorNameString").map(|s| s.trim().to_owned()).unwrap_or_else(|| "CPU".into())
}

/// "AMD Ryzen 7 7800X3D 8-Core Processor" -> "AMD Ryzen 7 7800X3D"
pub fn short_cpu(name: &str) -> String {
    let mut s = name.replace("(R)", "").replace("(TM)", "").replace("  ", " ");
    for cut in [" CPU @", " @ ", "-Core Processor", " Processor"] {
        if let Some(i) = s.find(cut) { s.truncate(i); }
    }
    // "... 8" left over from "8-Core Processor"
    let t = s.trim_end();
    let t = t.strip_suffix(|c: char| c.is_ascii_digit()).map(|x| x.trim_end_matches(|c: char| c.is_ascii_digit())).filter(|x| x.ends_with(' ')).unwrap_or(t);
    t.trim().to_owned()
}

pub fn windows_name() -> String {
    let k = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
    let build = imp::reg_string(k, "CurrentBuild").unwrap_or_default();
    if build.is_empty() { return "Windows".into(); }
    let ver = imp::reg_string(k, "DisplayVersion").unwrap_or_default();
    let ed = match imp::reg_string(k, "EditionID").unwrap_or_default().as_str() { "Professional" => "Pro".to_owned(), "Core" => "Home".to_owned(), x => x.to_owned() };
    let name = if build.parse::<u32>().unwrap_or(0) >= 22000 { "Windows 11" } else { "Windows 10" };
    format!("{} ({build})", format!("{name} {ed} {ver}").trim())
}

/// Now, as "2026-12-17T08:00:00Z": the form the engine writes dates in, so the two compare as text.
pub fn utc_now_iso() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
    let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    // civil date from days since 1970-01-01
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

/// Civil date for a count of days since 1970-01-01.
pub fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m as u32, d as u32)
}

pub const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// Now as the count of 100 ns ticks since year 1, the stamp the earlier versions wrote into their files.
pub fn dotnet_ticks_now() -> u64 {
    let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    (d.as_secs() + 62_135_596_800) * 10_000_000 + (d.subsec_nanos() / 100) as u64
}
/// "17 Dec" for such a stamp.
pub fn ticks_day(ticks: u64) -> String {
    let (_, m, d) = civil_from_days((ticks / 864_000_000_000) as i64 - 719_162);
    format!("{d} {}", MONTHS[(m as usize).clamp(1, 12) - 1])
}

/// Starts a Windows program (Explorer on a folder, the restore wizard). On the test rig it only notes what was asked.
pub fn launch(program: &str, args: &[&str]) {
    #[cfg(windows)]
    { let _ = std::process::Command::new(program).args(args).spawn(); }
    #[cfg(not(windows))]
    { let _ = std::fs::write("/tmp/eh-last-launch.txt", format!("{program} {}", args.join(" "))); }
}

/// Opens File Explorer with this file selected. Explorer reads its command line its own way, so the argument is
/// passed exactly as written rather than re-quoted.
pub fn show_in_folder(path: &str) {
    if path.contains('"') { return; }
    #[cfg(windows)]
    { use std::os::windows::process::CommandExt; let _ = std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{path}\"")).spawn(); }
    #[cfg(not(windows))]
    { let _ = std::fs::write("/tmp/eh-last-launch.txt", format!("explorer.exe /select,\"{path}\"")); }
}

/// The main display's refresh rate, as the standard figure (359 -> 360). 0 when it cannot be read.
pub fn refresh_hz() -> u32 {
    if let Ok(v) = std::env::var("EVENTHORIZON_FAKE_DISPLAY") { if let Some(hz) = v.split('@').nth(1).and_then(|h| h.split('/').next()).and_then(|h| h.parse::<u32>().ok()) { return hz; } }
    let hz = imp::refresh_hz();
    // Windows reports 59, 119, 143, 239, 359...: the fractional rates rounded down
    for std in [60, 75, 100, 120, 144, 165, 170, 180, 200, 240, 280, 300, 360, 390, 480, 500, 540, 600] { if hz + 1 == std { return std; } }
    hz
}

/// (total GB rounded, percent in use)
pub fn ram() -> (u32, u32) { imp::ram() }

/// "nvidia", "amd", "intel" or "unknown", from the display-adapter class keys.
pub fn gpu_vendor() -> &'static str {
    if std::env::var("EVENTHORIZON_FAKE_GPU").is_ok() { return "nvidia"; }
    let ids = imp::display_adapter_ids();
    if ids.iter().any(|i| i.contains("VEN_10DE")) { return "nvidia"; }
    if ids.iter().any(|i| i.contains("VEN_1002")) { return "amd"; }
    if ids.iter().any(|i| i.contains("VEN_8086")) { return "intel"; }
    "unknown"
}

#[cfg(windows)]
mod imp {
    use std::ptr::null_mut;
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::*;
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }

    pub fn reg_string(key: &str, value: &str) -> Option<String> {
        unsafe {
            let (k, v) = (wide(key), wide(value));
            let mut size: u32 = 0;
            if RegGetValueW(HKEY_LOCAL_MACHINE, k.as_ptr(), v.as_ptr(), RRF_RT_REG_SZ, null_mut(), null_mut(), &mut size) != ERROR_SUCCESS || size == 0 { return None; }
            let mut buf = vec![0u16; (size as usize + 1) / 2 + 1];
            let mut size = (buf.len() * 2) as u32;
            if RegGetValueW(HKEY_LOCAL_MACHINE, k.as_ptr(), v.as_ptr(), RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr() as *mut _, &mut size) != ERROR_SUCCESS { return None; }
            let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            Some(String::from_utf16_lossy(&buf[..end]))
        }
    }

    pub fn display_adapter_ids() -> Vec<String> {
        let class = "SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}";
        let mut out = Vec::new();
        unsafe {
            let mut h: HKEY = null_mut();
            if RegOpenKeyExW(HKEY_LOCAL_MACHINE, wide(class).as_ptr(), 0, KEY_READ, &mut h) != ERROR_SUCCESS { return out; }
            let mut i = 0;
            loop {
                let mut name = [0u16; 64];
                let mut len = name.len() as u32;
                if RegEnumKeyExW(h, i, name.as_mut_ptr(), &mut len, null_mut(), null_mut(), null_mut(), null_mut()) != ERROR_SUCCESS { break; }
                i += 1;
                let sub = String::from_utf16_lossy(&name[..len as usize]);
                if sub.len() != 4 { continue; }
                if let Some(id) = reg_string(&format!("{class}\\{sub}"), "MatchingDeviceId") { out.push(id.to_uppercase()); }
            }
            RegCloseKey(h);
        }
        out
    }

    pub fn refresh_hz() -> u32 {
        use windows_sys::Win32::Graphics::Gdi::{EnumDisplaySettingsW, DEVMODEW, ENUM_CURRENT_SETTINGS};
        unsafe {
            let mut dm: DEVMODEW = std::mem::zeroed();
            dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
            if EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut dm) == 0 { return 0; }
            dm.dmDisplayFrequency
        }
    }

    pub fn ram() -> (u32, u32) {
        unsafe {
            let mut m: MEMORYSTATUSEX = std::mem::zeroed();
            m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
            if GlobalMemoryStatusEx(&mut m) == 0 { return (0, 0); }
            ((m.ullTotalPhys as f64 / 1073741824.0).round() as u32, m.dwMemoryLoad)
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn reg_string(_key: &str, _value: &str) -> Option<String> { None }
    pub fn display_adapter_ids() -> Vec<String> { Vec::new() }
    pub fn refresh_hz() -> u32 { 0 }
    pub fn ram() -> (u32, u32) {
        let total = std::fs::read_to_string("/proc/meminfo").ok().and_then(|s| s.lines().next().and_then(|l| l.split_whitespace().nth(1).and_then(|n| n.parse::<f64>().ok()))).unwrap_or(0.0);
        ((total / 1048576.0).round() as u32, 37)
    }
}
