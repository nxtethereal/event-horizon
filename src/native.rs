//! The handful of Windows calls the app makes itself: file dialogs, clipboard, display mode, counts, window corners.
use std::path::PathBuf;

pub struct Display { pub ok: bool, pub width: u32, pub height: u32, pub hz: u32, pub max_hz: u32 }

/// Windows reports a mode's refresh rate rounded down, so a 359.97 Hz mode reads as 359. For display only: the rate
/// it is sold as.
pub fn nominal(hz: u32) -> u32 {
    const SOLD: [u32; 23] = [24, 30, 50, 60, 75, 90, 100, 120, 144, 165, 170, 175, 180, 200, 240, 280, 300, 360, 390, 480, 500, 540, 600];
    if SOLD.contains(&(hz + 1)) { hz + 1 } else { hz }
}

fn fake_display() -> Option<Display> {
    let v = std::env::var("EVENTHORIZON_FAKE_DISPLAY").ok()?;   // 2560x1440@144/240
    let n: Vec<u32> = v.split(['x', '@', '/']).filter_map(|p| p.trim().parse().ok()).collect();
    if n.len() < 4 { return None; }
    Some(Display { ok: true, width: n[0], height: n[1], hz: n[2], max_hz: n[3] })
}

pub fn display() -> Display { fake_display().unwrap_or_else(imp::display) }
pub fn set_refresh(hz: u32) -> Result<(), String> { if fake_display().is_some() { return Ok(()); } imp::set_refresh(hz) }

pub fn fixed_drives() -> Vec<String> { imp::fixed_drives() }
/// (free, total) bytes of a drive ("C:\\"). None when it cannot be read.
pub fn drive_space(root: &str) -> Option<(u64, u64)> { imp::drive_space(root) }
pub fn pick_file(owner: isize, title: &str, label: &str, pattern: &str) -> Option<String> { imp::file_dialog(owner, title, label, pattern, "", false) }
pub fn save_file(owner: isize, title: &str, label: &str, pattern: &str, name: &str) -> Option<String> { imp::file_dialog(owner, title, label, pattern, name, true) }
pub fn clipboard_text() -> Option<String> { if let Ok(f) = std::env::var("EVENTHORIZON_FAKE_CLIPBOARD") { return Some(f); } imp::clipboard_text() }
pub fn desktop_dir() -> PathBuf { imp::desktop_dir() }
/// C:\Windows, asked of Windows itself. The WINDIR variable can be changed by any program the user runs, and this app
/// starts things as administrator from there.
pub fn windows_dir() -> PathBuf { static D: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new(); D.get_or_init(imp::windows_dir).clone() }
pub fn local_data() -> PathBuf { static D: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new(); D.get_or_init(imp::local_data).clone() }
/// Removes what a web view left in the window. One that fails to start keeps its empty window on top of the page.
pub fn clear_panel_windows(parent: isize) -> u32 { imp::clear_panel_windows(parent) }
pub fn program_data() -> PathBuf { static D: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new(); D.get_or_init(imp::program_data).clone() }
/// Makes a folder writable by administrators only (everyone may still read it). The app keeps the engine script, the
/// undo journals and downloaded updates in one, and all three are used with administrator rights.
pub fn lock_down(dir: &std::path::Path) -> Result<bool, String> { imp::lock_down(dir) }
pub fn process_count() -> u32 { imp::process_count() }
pub fn services_running() -> u32 { imp::services_running() }
pub fn round_corners(hwnd: isize) { imp::round_corners(hwnd) }
/// A fault Windows itself raises (bad memory access, stack overflow) leaves a crash note like a Rust panic does: the
/// exception code and where in the program it happened.
pub fn note_faults() { imp::note_faults() }
pub fn watch_this_thread(beat: std::sync::Arc<std::sync::atomic::AtomicU64>, started: std::time::Instant) { imp::watch_this_thread(beat, started) }
pub fn flash(hwnd: isize) { imp::flash(hwnd) }
/// Explorer keeps what opens what in memory until it is told to look again.
pub fn file_types_changed() { imp::file_types_changed() }
/// Windows' own answer to whether double-clicking such a file opens it. Print starts the same viewer as Open does for a
/// picture; only its drop target tells them apart.
pub fn file_opens(ext: &str) -> bool { imp::file_opens(ext) }
/// The program a command line starts, if it names one by its full path.
pub fn command_program(cmd: &str) -> Option<&str> {
    let c = cmd.trim_start();
    let exe = match c.strip_prefix('"') { Some(rest) => rest.split('"').next()?, None => &c[..c.to_ascii_lowercase().find(".exe")? + 4] };
    (exe.as_bytes().get(1) == Some(&b':')).then_some(exe)
}
#[cfg_attr(not(windows), allow(dead_code))]
fn command_exists(cmd: &str) -> bool { command_program(cmd).is_none_or(|exe| std::path::Path::new(exe).exists()) }
/// 2 when every core runs two threads (SMT / Hyper-Threading with no efficiency cores in the mix), otherwise 1.
pub fn threads_per_core() -> u32 { imp::threads_per_core() }
pub fn pin_thread(cpu: u32) -> bool { imp::pin_thread(cpu) }
pub fn open_url(url: &str) -> bool { imp::open_url(url) }
pub fn download(url: &str, to: &std::path::Path) -> Result<(), String> { imp::download(url, to) }
pub fn restart_windows() { imp::restart_windows() }
pub fn single_instance(wait: bool) -> bool { imp::single_instance(wait) }
pub fn message(title: &str, text: &str) { imp::message(title, text) }
pub fn uptime_ms() -> u64 { if std::env::var("EVENTHORIZON_FAKE_RESTARTED").is_ok() { return 60_000; } imp::uptime_ms() }
pub fn local_now() -> (u32, u32, u32, u32, u32, u32) { imp::local_now() }

#[cfg(windows)]
mod imp {
    use super::Display;
    use std::path::PathBuf;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::{GetLastError, ERROR_MORE_DATA, HWND};

    fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }
    unsafe fn from_wide(p: *const u16) -> String {
        if p.is_null() { return String::new(); }
        let mut n = 0usize;
        while *p.add(n) != 0 { n += 1; }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
    }

    use windows_sys::Win32::Graphics::Gdi::{ChangeDisplaySettingsExW, EnumDisplaySettingsW, DEVMODEW, ENUM_CURRENT_SETTINGS};
    fn blank() -> DEVMODEW { let mut d: DEVMODEW = unsafe { std::mem::zeroed() }; d.dmSize = std::mem::size_of::<DEVMODEW>() as u16; d }
    fn interlaced(m: &DEVMODEW) -> bool { unsafe { m.Anonymous2.dmDisplayFlags & 2 != 0 } }
    fn same_mode(m: &DEVMODEW, cur: &DEVMODEW) -> bool { m.dmPelsWidth == cur.dmPelsWidth && m.dmPelsHeight == cur.dmPelsHeight && m.dmBitsPerPel == cur.dmBitsPerPel && !interlaced(m) }

    pub fn display() -> Display {
        let mut out = Display { ok: false, width: 0, height: 0, hz: 0, max_hz: 0 };
        unsafe {
            let mut cur = blank();
            if EnumDisplaySettingsW(null(), ENUM_CURRENT_SETTINGS, &mut cur) == 0 { return out; }
            let mut max = cur.dmDisplayFrequency;
            for i in 0..4000u32 {
                let mut m = blank();
                if EnumDisplaySettingsW(null(), i, &mut m) == 0 { break; }
                if same_mode(&m, &cur) && m.dmDisplayFrequency > max { max = m.dmDisplayFrequency; }
            }
            out = Display { ok: cur.dmDisplayFrequency > 1, width: cur.dmPelsWidth, height: cur.dmPelsHeight, hz: cur.dmDisplayFrequency, max_hz: max };
        }
        out
    }

    pub fn set_refresh(hz: u32) -> Result<(), String> {
        unsafe {
            let mut cur = blank();
            if EnumDisplaySettingsW(null(), ENUM_CURRENT_SETTINGS, &mut cur) == 0 { return Err("could not read the current display mode".into()); }
            for i in 0..4000u32 {
                let mut m = blank();
                if EnumDisplaySettingsW(null(), i, &mut m) == 0 { break; }
                if !same_mode(&m, &cur) || m.dmDisplayFrequency != hz { continue; }
                m.dmFields = 0x0004_0000 | 0x0008_0000 | 0x0010_0000 | 0x0040_0000;
                let r = ChangeDisplaySettingsExW(null(), &m, null_mut(), 2, null());      // CDS_TEST
                if r != 0 { return Err(format!("the graphics driver refused that mode (code {r})")); }
                let r = ChangeDisplaySettingsExW(null(), &m, null_mut(), 1, null());      // CDS_UPDATEREGISTRY
                return if r == 0 { Ok(()) } else { Err(format!("the mode change failed (code {r})")) };
            }
        }
        Err("that refresh rate is not offered at this resolution".into())
    }

    pub fn fixed_drives() -> Vec<String> {
        use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
        let mut out = Vec::new();
        let mask = unsafe { GetLogicalDrives() };
        for i in 0..26u32 {
            if mask & (1 << i) == 0 { continue; }
            let root = format!("{}:\\", (b'A' + i as u8) as char);
            if unsafe { GetDriveTypeW(wide(&root).as_ptr()) } == 3 { out.push(root); }   // DRIVE_FIXED
        }
        out
    }

    pub fn drive_space(root: &str) -> Option<(u64, u64)> {
        use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
        let (mut free, mut total) = (0u64, 0u64);
        if unsafe { GetDiskFreeSpaceExW(wide(root).as_ptr(), &mut free, &mut total, null_mut()) } != 0 && total > 0 { Some((free, total)) } else { None }
    }

    pub fn file_dialog(owner: isize, title: &str, label: &str, pattern: &str, name: &str, save: bool) -> Option<String> {
        use windows_sys::Win32::UI::Controls::Dialogs::{GetOpenFileNameW, GetSaveFileNameW, OPENFILENAMEW};
        let mut filter: Vec<u16> = Vec::new();
        for part in [label, pattern] { filter.extend(part.encode_utf16()); filter.push(0); }
        filter.push(0);
        let mut file = vec![0u16; 2048];
        for (i, c) in name.encode_utf16().take(2000).enumerate() { file[i] = c; }
        let title = wide(title);
        let ext = wide(pattern.rsplit('.').next().unwrap_or(""));
        unsafe {
            let mut o: OPENFILENAMEW = std::mem::zeroed();
            o.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
            o.hwndOwner = owner as HWND;
            o.lpstrFilter = filter.as_ptr();
            o.lpstrFile = file.as_mut_ptr();
            o.nMaxFile = file.len() as u32;
            o.lpstrTitle = title.as_ptr();
            o.lpstrDefExt = ext.as_ptr();
            // explorer style, keep the working directory, paths must exist; open: the file must exist; save: ask
            // before overwriting
            o.Flags = 0x0008_0000 | 0x0000_0008 | 0x0000_0800 | 0x0000_0004 | if save { 0x0000_0002 } else { 0x0000_1000 };
            let ok = if save { GetSaveFileNameW(&mut o) } else { GetOpenFileNameW(&mut o) };
            if ok == 0 { return None; }
        }
        let end = file.iter().position(|&c| c == 0).unwrap_or(0);
        if end == 0 { None } else { Some(String::from_utf16_lossy(&file[..end])) }
    }

    pub fn clipboard_text() -> Option<String> {
        use windows_sys::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
        use windows_sys::Win32::System::Memory::{GlobalLock, GlobalUnlock};
        unsafe {
            if OpenClipboard(null_mut()) == 0 { return None; }
            let h = GetClipboardData(13);   // CF_UNICODETEXT
            let mut out = None;
            if !h.is_null() {
                let p = GlobalLock(h as _) as *const u16;
                if !p.is_null() { out = Some(from_wide(p)); GlobalUnlock(h as _); }
            }
            CloseClipboard();
            out
        }
    }

    pub fn desktop_dir() -> PathBuf {
        use windows_sys::Win32::System::Com::CoTaskMemFree;
        use windows_sys::Win32::UI::Shell::{FOLDERID_Desktop, SHGetKnownFolderPath};
        unsafe {
            let mut p: *mut u16 = null_mut();
            if SHGetKnownFolderPath(&FOLDERID_Desktop, 0, null_mut(), &mut p) == 0 && !p.is_null() {
                let s = from_wide(p);
                CoTaskMemFree(p as _);
                if !s.is_empty() { return PathBuf::from(s); }
            }
        }
        PathBuf::from(std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\".into())).join("Desktop")
    }

    pub fn windows_dir() -> PathBuf {
        use windows_sys::Win32::System::SystemInformation::GetSystemWindowsDirectoryW;
        let mut b = [0u16; 300];
        let n = unsafe { GetSystemWindowsDirectoryW(b.as_mut_ptr(), b.len() as u32) } as usize;
        if n > 0 && n < b.len() { PathBuf::from(String::from_utf16_lossy(&b[..n])) } else { PathBuf::from("C:\\Windows") }
    }
    fn known_folder(id: &windows_sys::core::GUID) -> Option<PathBuf> {
        use windows_sys::Win32::System::Com::CoTaskMemFree;
        use windows_sys::Win32::UI::Shell::SHGetKnownFolderPath;
        unsafe {
            let mut p: *mut u16 = null_mut();
            let ok = SHGetKnownFolderPath(id, 0, null_mut(), &mut p) == 0;
            let s = if ok { from_wide(p) } else { String::new() };
            if !p.is_null() { CoTaskMemFree(p as _); }
            if s.is_empty() { None } else { Some(PathBuf::from(s)) }
        }
    }
    pub fn program_data() -> PathBuf { known_folder(&windows_sys::Win32::UI::Shell::FOLDERID_ProgramData).unwrap_or_else(|| PathBuf::from("C:\\ProgramData")) }
    pub fn local_data() -> PathBuf { known_folder(&windows_sys::Win32::UI::Shell::FOLDERID_LocalAppData).unwrap_or_else(std::env::temp_dir) }

    pub fn clear_panel_windows(parent: isize) -> u32 {
        use windows_sys::Win32::Graphics::Gdi::InvalidateRect;
        use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyWindow, FindWindowExW};
        if parent == 0 { return 0; }
        let class = wide("WRY_WEBVIEW");
        let mut n = 0;
        unsafe {
            while n < 16 {
                let w = FindWindowExW(parent as HWND, null_mut(), class.as_ptr(), null());
                if w.is_null() || DestroyWindow(w) == 0 { break; }
                n += 1;
            }
            if n > 0 { InvalidateRect(parent as HWND, null(), 0); }
        }
        n
    }

    const ADMIN_ONLY: &str = "O:BAD:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;0x1200a9;;;BU)";

    unsafe fn sddl(dir: &std::path::Path) -> Option<String> {
        use windows_sys::Win32::Foundation::LocalFree;
        use windows_sys::Win32::Security::Authorization::{ConvertSecurityDescriptorToStringSecurityDescriptorW, GetNamedSecurityInfoW, SE_FILE_OBJECT};
        use windows_sys::Win32::Security::{DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION};
        let mut sd = null_mut();
        let what = OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION;
        if GetNamedSecurityInfoW(wide(&dir.to_string_lossy()).as_ptr(), SE_FILE_OBJECT, what, null_mut(), null_mut(), null_mut(), null_mut(), &mut sd) != 0 { return None; }
        let mut text: *mut u16 = null_mut();
        let ok = ConvertSecurityDescriptorToStringSecurityDescriptorW(sd, 1, what, &mut text, null_mut()) != 0;
        let out = if ok { Some(from_wide(text)) } else { None };
        if !text.is_null() { LocalFree(text as _); }
        LocalFree(sd as _);
        out
    }

    unsafe fn may_take_ownership() {
        use windows_sys::Win32::Security::{AdjustTokenPrivileges, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES};
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
        let mut token = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &mut token) == 0 { return; }
        for name in ["SeTakeOwnershipPrivilege", "SeRestorePrivilege"] {
            let mut tp: TOKEN_PRIVILEGES = std::mem::zeroed();
            tp.PrivilegeCount = 1;
            tp.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;
            if LookupPrivilegeValueW(null(), wide(name).as_ptr(), &mut tp.Privileges[0].Luid) != 0 { AdjustTokenPrivileges(token, 0, &tp, 0, null_mut(), null_mut()); }
        }
        windows_sys::Win32::Foundation::CloseHandle(token);
    }

    pub fn lock_down(dir: &std::path::Path) -> Result<bool, String> {
        use windows_sys::Win32::Foundation::LocalFree;
        use windows_sys::Win32::Security::Authorization::{ConvertStringSecurityDescriptorToSecurityDescriptorW, SetNamedSecurityInfoW, SE_FILE_OBJECT};
        use windows_sys::Win32::Security::{GetSecurityDescriptorDacl, GetSecurityDescriptorOwner, DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION, PROTECTED_DACL_SECURITY_INFORMATION};
        // a link planted where the folder should be would send everything somewhere else: remove the link, never what
        // it points to
        if let Ok(m) = std::fs::symlink_metadata(dir) { use std::os::windows::fs::MetadataExt; if m.file_attributes() & 0x400 != 0 { std::fs::remove_dir(dir).map_err(|e| format!("a link is in the way of {}: {e}", dir.display()))?; } }
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        unsafe {
            if let Some(now) = sddl(dir) { if now.starts_with("O:BA") && now.contains("D:P") { return Ok(false); } }
            let mut sd = null_mut();
            if ConvertStringSecurityDescriptorToSecurityDescriptorW(wide(ADMIN_ONLY).as_ptr(), 1, &mut sd, null_mut()) == 0 { return Err(format!("code {}", GetLastError())); }
            let (mut owner, mut dacl, mut present, mut defaulted) = (null_mut(), null_mut(), 0, 0);
            let read = GetSecurityDescriptorOwner(sd, &mut owner, &mut defaulted) != 0 && GetSecurityDescriptorDacl(sd, &mut present, &mut dacl, &mut defaulted) != 0;
            may_take_ownership();
            let name = wide(&dir.to_string_lossy());
            let mut r = if read { SetNamedSecurityInfoW(name.as_ptr(), SE_FILE_OBJECT, OWNER_SECURITY_INFORMATION, owner, null_mut(), null(), null()) } else { GetLastError() };
            if r == 0 { r = SetNamedSecurityInfoW(name.as_ptr(), SE_FILE_OBJECT, DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION, null_mut(), null_mut(), dacl, null()); }
            LocalFree(sd as _);
            if r == 0 { Ok(true) } else { Err(format!("code {r}")) }
        }
    }

    pub fn process_count() -> u32 {
        use windows_sys::Win32::System::ProcessStatus::K32EnumProcesses;
        let mut ids = vec![0u32; 16384];
        let mut bytes = 0u32;
        if unsafe { K32EnumProcesses(ids.as_mut_ptr(), (ids.len() * 4) as u32, &mut bytes) } == 0 { return 0; }
        bytes / 4
    }

    pub fn services_running() -> u32 {
        use windows_sys::Win32::System::Services::{CloseServiceHandle, EnumServicesStatusExW, OpenSCManagerW};
        unsafe {
            let scm = OpenSCManagerW(null(), null(), 0x0004);   // SC_MANAGER_ENUMERATE_SERVICE
            if scm.is_null() { return 0; }
            let mut buf = vec![0u8; 256 * 1024];
            let (mut total, mut resume) = (0u32, 0u32);
            loop {
                let (mut needed, mut got) = (0u32, 0u32);
                // SC_ENUM_PROCESS_INFO, SERVICE_WIN32, SERVICE_ACTIVE
                let ok = EnumServicesStatusExW(scm, 0, 0x30, 1, buf.as_mut_ptr(), buf.len() as u32, &mut needed, &mut got, &mut resume, null());
                total += got;
                if ok != 0 || GetLastError() != ERROR_MORE_DATA { break; }
            }
            CloseServiceHandle(scm);
            total
        }
    }

    pub fn round_corners(hwnd: isize) {
        use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
        if hwnd == 0 { return; }
        let round: u32 = 2;   // DWMWCP_ROUND
        unsafe { DwmSetWindowAttribute(hwnd as HWND, 33, &round as *const u32 as _, 4); }   // DWMWA_WINDOW_CORNER_PREFERENCE
    }

    fn base() -> usize { unsafe { windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null()) as usize } }

    unsafe extern "system" fn on_fault(info: *const windows_sys::Win32::System::Diagnostics::Debug::EXCEPTION_POINTERS) -> i32 {
        if !info.is_null() && !(*info).ExceptionRecord.is_null() {
            let rec = &*(*info).ExceptionRecord;
            let (code, at, base) = (rec.ExceptionCode as u32, rec.ExceptionAddress as usize, base());
            let what = match code { 0xC0000005 => "a bad memory access", 0xC00000FD => "the stack ran out", 0xC000001D => "an instruction this processor does not have", 0xC0000094 => "a division by zero", _ => "a fault" };
            crate::crash_note(&format!("Windows stopped the program: {what} (exception {code:#010x}) at {at:#x}. Program loaded at {base:#x}, so offset {:#x}.", at.wrapping_sub(base)));
        }
        0   // EXCEPTION_CONTINUE_SEARCH: Windows carries on and ends the program as it would have
    }
    pub fn note_faults() { unsafe { windows_sys::Win32::System::Diagnostics::Debug::SetUnhandledExceptionFilter(Some(on_fault)); } }

    #[repr(C, align(16))]
    struct Ctx(windows_sys::Win32::System::Diagnostics::Debug::CONTEXT);

    pub fn watch_this_thread(beat: std::sync::Arc<std::sync::atomic::AtomicU64>, started: std::time::Instant) {
        use windows_sys::Win32::System::Diagnostics::Debug::GetThreadContext;
        use windows_sys::Win32::System::Threading::{GetCurrentThreadId, OpenThread, ResumeThread, SuspendThread};
        let tid = unsafe { GetCurrentThreadId() };
        std::thread::spawn(move || unsafe {
            // THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_QUERY_INFORMATION
            let h = OpenThread(0x0002 | 0x0008 | 0x0040, 0, tid);
            if h.is_null() { return; }
            let mut told = false;
            loop {
                std::thread::sleep(std::time::Duration::from_millis(1000));
                let age = (started.elapsed().as_millis() as u64).saturating_sub(beat.load(std::sync::atomic::Ordering::Relaxed));
                if age < 3000 { told = false; continue; }
                if age < 8000 || told { continue; }
                told = true;
                let mut at = Vec::new();
                for _ in 0..6 {
                    if SuspendThread(h) != u32::MAX {
                        let mut c: Ctx = std::mem::zeroed();
                        c.0.ContextFlags = 0x0010_0001;   // CONTEXT_CONTROL on x64: instruction and stack pointers
                        if GetThreadContext(h, &mut c.0) != 0 { at.push(format!("{:#x}", (c.0.Rip as usize).wrapping_sub(base()))); }
                        ResumeThread(h);
                    }
                    std::thread::sleep(std::time::Duration::from_millis(150));
                }
                let _ = std::fs::write(crate::sys::data_dir().join("tour-hang.txt"), format!("The window stopped answering for {} seconds. Six samples of where its thread was (offsets into the program, or far outside it when Windows or a driver had it): {}\r\n", age / 1000, at.join(" ")));
            }
        });
    }

    pub fn file_opens(ext: &str) -> bool {
        use windows_sys::Win32::UI::Shell::{AssocQueryStringW, ASSOCF_INIT_IGNOREUNKNOWN, ASSOCSTR_COMMAND, ASSOCSTR_DELEGATEEXECUTE, ASSOCSTR_DROPTARGET};
        let ask = |what, verb: Option<&str>| -> Option<String> {
            let (e, v) = (wide(ext), verb.map(wide));
            let mut buf = [0u16; 2048];
            let mut len = buf.len() as u32;
            let hr = unsafe { AssocQueryStringW(ASSOCF_INIT_IGNOREUNKNOWN, what, e.as_ptr(), v.as_ref().map_or(std::ptr::null(), |v| v.as_ptr()), buf.as_mut_ptr(), &mut len) };
            (hr == 0).then(|| String::from_utf16_lossy(&buf[..buf.iter().position(|c| *c == 0).unwrap_or(buf.len())]))
        };
        if ask(ASSOCSTR_DROPTARGET, None).is_some_and(|s| s.to_ascii_lowercase().contains("60fd46de")) { return false; }
        if let Some(cmd) = ask(ASSOCSTR_COMMAND, Some("open")) { return super::command_exists(&cmd); }
        [ASSOCSTR_DROPTARGET, ASSOCSTR_DELEGATEEXECUTE].iter().any(|w| ask(*w, Some("open")).is_some())
    }
    pub fn file_types_changed() {
        use windows_sys::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, std::ptr::null(), std::ptr::null()) }
    }
    pub fn flash(hwnd: isize) {
        use windows_sys::Win32::UI::WindowsAndMessaging::{FlashWindowEx, FLASHWINFO};
        if hwnd == 0 { return; }
        // FLASHW_TRAY | FLASHW_TIMERNOFG: the taskbar button only, until the window comes to the front
        let info = FLASHWINFO { cbSize: std::mem::size_of::<FLASHWINFO>() as u32, hwnd: hwnd as HWND, dwFlags: 0x2 | 0xC, uCount: 0, dwTimeout: 0 };
        unsafe { FlashWindowEx(&info); }
    }

    pub fn threads_per_core() -> u32 {
        use windows_sys::Win32::System::SystemInformation::{GetLogicalProcessorInformationEx, SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX};
        unsafe {
            let mut len = 0u32;
            GetLogicalProcessorInformationEx(0, null_mut(), &mut len);   // RelationProcessorCore
            if len == 0 { return 1; }
            let mut buf = vec![0u8; len as usize];
            if GetLogicalProcessorInformationEx(0, buf.as_mut_ptr() as *mut SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX, &mut len) == 0 { return 1; }
            let (mut cores, mut at) = (0u32, 0usize);
            while at + 8 <= len as usize {
                let size = u32::from_le_bytes([buf[at + 4], buf[at + 5], buf[at + 6], buf[at + 7]]) as usize;
                if size == 0 { break; }
                cores += 1; at += size;
            }
            let logical = std::thread::available_parallelism().map(|n| n.get() as u32).unwrap_or(1);
            if cores > 0 && logical == cores * 2 { 2 } else { 1 }
        }
    }

    pub fn pin_thread(cpu: u32) -> bool {
        use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadAffinityMask};
        if cpu >= 64 { return false; }
        unsafe { SetThreadAffinityMask(GetCurrentThread(), 1usize << cpu) != 0 }
    }

    pub fn open_url(url: &str) -> bool {
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        if !(url.starts_with("https://") || url.starts_with("http://") || url.starts_with("ms-settings:")) { return false; }
        // This app runs as administrator. Handing the address to Explorer starts the browser the normal way instead
        // of as an administrator's program; only if Explorer cannot be started is the address opened directly.
        if !url.contains(['"', ' ']) {
            use std::os::windows::process::CommandExt;
            if std::process::Command::new(super::windows_dir().join("explorer.exe")).raw_arg(format!("\"{url}\"")).spawn().is_ok() { return true; }
        }
        unsafe { ShellExecuteW(null_mut(), wide("open").as_ptr(), wide(url).as_ptr(), null(), null(), 1) as isize > 32 }
    }

    pub fn download(url: &str, to: &std::path::Path) -> Result<(), String> {
        use windows_sys::Win32::System::Com::Urlmon::URLDownloadToFileW;
        if !url.starts_with("https://") { return Err("only https addresses are fetched".into()); }
        let hr = unsafe {
            use windows_sys::Win32::System::Com::{CoInitializeEx, CoUninitialize};
            let com = CoInitializeEx(null(), 2);   // COINIT_APARTMENTTHREADED
            let hr = URLDownloadToFileW(null_mut(), wide(url).as_ptr(), wide(&to.to_string_lossy()).as_ptr(), 0, null_mut());
            if com >= 0 { CoUninitialize(); }
            hr
        };
        if hr == 0 { Ok(()) } else { Err(format!("the download did not complete (code 0x{:08X})", hr as u32)) }
    }

    pub fn restart_windows() { let _ = std::process::Command::new("shutdown.exe").args(["/r", "/t", "5"]).spawn(); }
    pub fn single_instance(wait: bool) -> bool {
        use windows_sys::Win32::Foundation::ERROR_ALREADY_EXISTS;
        use windows_sys::Win32::System::Threading::{CreateMutexW, WaitForSingleObject};
        unsafe {
            // the same name 1.x uses, so the two never run side by side on one settings file
            let h = CreateMutexW(null(), 1, wide("Global\\EventHorizon.App").as_ptr());
            if h.is_null() { return true; }
            if GetLastError() != ERROR_ALREADY_EXISTS { return true; }
            if !wait { return false; }
            let r = WaitForSingleObject(h, 15000);
            r == 0 || r == 0x80   // WAIT_OBJECT_0 or WAIT_ABANDONED
        }
    }
    pub fn message(title: &str, text: &str) {
        use windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW;
        unsafe { MessageBoxW(null_mut(), wide(text).as_ptr(), wide(title).as_ptr(), 0x40); }   // MB_ICONINFORMATION
    }
    pub fn uptime_ms() -> u64 { unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() } }
    pub fn local_now() -> (u32, u32, u32, u32, u32, u32) {
        unsafe {
            let mut t: windows_sys::Win32::Foundation::SYSTEMTIME = std::mem::zeroed();
            windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t);
            (t.wYear as u32, t.wMonth as u32, t.wDay as u32, t.wHour as u32, t.wMinute as u32, t.wSecond as u32)
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Display;
    use std::path::PathBuf;
    pub fn display() -> Display { Display { ok: false, width: 0, height: 0, hz: 0, max_hz: 0 } }
    pub fn set_refresh(_hz: u32) -> Result<(), String> { Err("not on Windows".into()) }
    pub fn fixed_drives() -> Vec<String> { vec!["C:\\".into(), "D:\\".into()] }
    pub fn drive_space(root: &str) -> Option<(u64, u64)> {
        static CALLS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let more = if std::env::var("EVENTHORIZON_FAKE_FREE").is_ok() { CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) * 3_650_000_000 } else { 0 };
        Some(if root.starts_with('C') { ((38 << 30) + more, 931 << 30) } else { (612 << 30, 1863 << 30) }) }
    pub fn file_dialog(_o: isize, _t: &str, _l: &str, _p: &str, name: &str, save: bool) -> Option<String> {
        std::env::var(if save { "EVENTHORIZON_FAKE_SAVE" } else { "EVENTHORIZON_FAKE_PICK" }).ok().map(|d| if save && !name.is_empty() && d.ends_with('/') { format!("{d}{name}") } else { d })
    }
    pub fn clipboard_text() -> Option<String> { None }
    pub fn desktop_dir() -> PathBuf { PathBuf::from(std::env::var("EVENTHORIZON_FAKE_DESKTOP").unwrap_or_else(|_| "/tmp".into())) }
    pub fn windows_dir() -> PathBuf { PathBuf::from("/tmp/fake-windows") }
    pub fn program_data() -> PathBuf { PathBuf::from("/usr/share") }
    pub fn local_data() -> PathBuf { PathBuf::from("/tmp/eh-local") }
    pub fn clear_panel_windows(_parent: isize) -> u32 { 0 }
    pub fn lock_down(dir: &std::path::Path) -> Result<bool, String> { std::fs::create_dir_all(dir).map_err(|e| e.to_string())?; Ok(false) }
    pub fn process_count() -> u32 { std::env::var("EVENTHORIZON_FAKE_COUNTS").ok().and_then(|v| v.split(',').next().and_then(|n| n.parse().ok())).unwrap_or(0) }
    pub fn services_running() -> u32 { std::env::var("EVENTHORIZON_FAKE_COUNTS").ok().and_then(|v| v.split(',').nth(1).and_then(|n| n.parse().ok())).unwrap_or(0) }
    pub fn round_corners(_hwnd: isize) {}
    pub fn note_faults() {}
    pub fn watch_this_thread(_beat: std::sync::Arc<std::sync::atomic::AtomicU64>, _started: std::time::Instant) {}
    pub fn file_types_changed() {}
    pub fn file_opens(ext: &str) -> bool { std::env::var("EVENTHORIZON_FAKE_OPENS").map(|v| v.split(',').any(|e| e == ext)).unwrap_or(false) }
    pub fn flash(_hwnd: isize) { let _ = std::fs::write("/tmp/eh-flashed.txt", "1"); }
    pub fn threads_per_core() -> u32 { 2 }
    pub fn pin_thread(_cpu: u32) -> bool { true }
    pub fn open_url(url: &str) -> bool { let _ = std::fs::write("/tmp/eh-last-url.txt", url); true }
    pub fn download(url: &str, to: &std::path::Path) -> Result<(), String> {
        let Ok(dir) = std::env::var("EVENTHORIZON_FAKE_WEB") else { return Err("no connection on the test rig".into()) };
        let name = url.split('?').next().unwrap_or(url).rsplit('/').next().unwrap_or("");
        std::fs::copy(std::path::Path::new(&dir).join(name), to).map(|_| ()).map_err(|e| e.to_string())
    }
    pub fn restart_windows() { let _ = std::fs::write("/tmp/eh-restart-asked.txt", "1"); }
    pub fn single_instance(_wait: bool) -> bool { true }
    pub fn message(title: &str, text: &str) { println!("{title}: {text}"); }
    pub fn uptime_ms() -> u64 { 86_400_000 * 3 }
    pub fn local_now() -> (u32, u32, u32, u32, u32, u32) {
        let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
        let (y, m, d) = crate::sys::civil_from_days(s.div_euclid(86400));
        let r = s.rem_euclid(86400) as u32;
        (y as u32, m, d, r / 3600, r % 3600 / 60, r % 60)
    }
}
