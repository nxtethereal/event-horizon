//! What launches at sign-in. Switching an entry off writes the same "StartupApproved" flag Task Manager writes,
//! so nothing is deleted and it can be switched straight back on. Programs that start from a scheduled task are
//! listed and switched by the engine (-StartupTasks, -StartupTaskSet) and join this list when they arrive.
use crate::reg::{self, Hive};

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,            // value name, or shortcut file name
    pub command: String,         // what it runs
    pub source: &'static str,    // where it is registered, in plain words
    pub enabled: bool,
    pub machine: bool,           // the approved flag lives under HKLM
    pub approved: String,        // StartupApproved sub key holding the flag; empty for a scheduled task
    pub task: String,            // set for a scheduled task: its full path in Task Scheduler
}

impl Entry {
    pub fn display(&self) -> &str { let n = self.name.as_str(); if n.len() > 4 && n.to_lowercase().ends_with(".lnk") && n.is_char_boundary(n.len() - 4) { &n[..n.len() - 4] } else { n } }
}

const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN32: &str = "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run";
const APPROVED: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\";

/// No flag, or an even first byte (02 / 06) = enabled. Odd (03 / 07) = switched off.
pub fn flag_enabled(flag: Option<&[u8]>) -> bool { flag.and_then(|b| b.first()).map(|b| b & 1 == 0).unwrap_or(true) }

/// The 12 bytes Task Manager writes: 02 or 03, then (for off) the moment it was switched off as a Windows file time.
pub fn flag_bytes(enabled: bool, unix_secs: u64) -> [u8; 12] {
    let mut d = [0u8; 12];
    d[0] = if enabled { 2 } else { 3 };
    if !enabled { d[4..12].copy_from_slice(&((unix_secs + 11_644_473_600) * 10_000_000).to_le_bytes()); }
    d
}

fn is_enabled(machine: bool, approved: &str, name: &str) -> bool {
    flag_enabled(reg::get_bin(if machine { Hive::Machine } else { Hive::User }, approved, name).as_deref())
}

fn add_run(list: &mut Vec<Entry>, hive: Hive, run: &str, approved: &str, source: &'static str) {
    let machine = hive == Hive::Machine;
    for name in reg::value_names(hive, run) {
        if name.is_empty() { continue; }
        let approved = format!("{APPROVED}{approved}");
        list.push(Entry { command: reg::get_str(hive, run, &name).unwrap_or_default(), source, machine, enabled: is_enabled(machine, &approved, &name), approved, name, task: String::new() });
    }
}

fn add_folder(list: &mut Vec<Entry>, folder: Option<std::path::PathBuf>, machine: bool, source: &'static str) {
    let Some(folder) = folder else { return };
    let Ok(dir) = std::fs::read_dir(&folder) else { return };
    for f in dir.flatten() {
        if !f.file_type().map(|t| t.is_file()).unwrap_or(false) { continue; }
        let name = f.file_name().to_string_lossy().into_owned();
        if name.eq_ignore_ascii_case("desktop.ini") { continue; }
        let approved = format!("{APPROVED}StartupFolder");
        list.push(Entry { command: f.path().to_string_lossy().into_owned(), source, machine, enabled: is_enabled(machine, &approved, &name), approved, name, task: String::new() });
    }
}

pub fn read() -> Vec<Entry> {
    let mut list = Vec::new();
    add_run(&mut list, Hive::User, RUN, "Run", "This user");
    add_run(&mut list, Hive::Machine, RUN, "Run", "All users");
    add_run(&mut list, Hive::Machine, RUN32, "Run32", "All users (32-bit)");
    let menu = "Microsoft\\Windows\\Start Menu\\Programs\\Startup";
    add_folder(&mut list, std::env::var_os("APPDATA").map(|a| std::path::PathBuf::from(a).join(menu)), false, "Startup folder (this user)");
    add_folder(&mut list, std::env::var_os("ProgramData").map(|a| std::path::PathBuf::from(a).join(menu)), true, "Startup folder (all users)");
    list.sort_by_key(|e| e.display().to_lowercase());
    list
}

/// A row the engine sent for a scheduled task: full path | name | enabled | command.
pub fn from_task(f: &[String]) -> Option<Entry> {
    if f.len() < 3 || !f[0].starts_with('\\') { return None; }
    Some(Entry { name: f[1].clone(), command: f.get(3..).map(|r| r.join("|")).unwrap_or_default(), source: "Scheduled task at sign-in", enabled: f[2].trim() == "1", machine: true, approved: String::new(), task: f[0].clone() })
}

/// Registry and startup-folder entries only; a scheduled task goes through the engine.
pub fn set(e: &mut Entry, enabled: bool) -> Result<(), String> {
    if e.approved.is_empty() { return Err("this one is a scheduled task".into()); }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    reg::set_bin(if e.machine { Hive::Machine } else { Hive::User }, &e.approved, &e.name, &flag_bytes(enabled, now))?;
    e.enabled = enabled;
    Ok(())
}

pub fn self_test() -> String {
    let mut bad = Vec::new();
    let mut eq = |what: &str, ok: bool| if !ok { bad.push(what.to_owned()); };
    eq("no flag", flag_enabled(None));
    eq("02", flag_enabled(Some(&[2, 0, 0, 0])));
    eq("06", flag_enabled(Some(&[6])));
    eq("03", !flag_enabled(Some(&[3, 0, 0, 0])));
    eq("07", !flag_enabled(Some(&[7])));
    eq("empty", flag_enabled(Some(&[])));
    let off = flag_bytes(false, 1_700_000_000);
    eq("off bytes", off[0] == 3 && u64::from_le_bytes(off[4..12].try_into().unwrap()) == 133_444_736_000_000_000);
    eq("on bytes", flag_bytes(true, 1_700_000_000) == [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let e = Entry { name: "iCUE.lnk".into(), command: String::new(), source: "x", enabled: true, machine: false, approved: String::new(), task: String::new() };
    eq("display", e.display() == "iCUE");
    eq("task row", from_task(&["\\Overwolf\\Updater".into(), "Updater".into(), "0".into(), "a.exe /x".into()]).map(|t| !t.enabled && t.task == "\\Overwolf\\Updater").unwrap_or(false));
    eq("task row refused", from_task(&["Updater".into(), "Updater".into(), "1".into()]).is_none());
    if bad.is_empty() { "startup flags: 11 of 11 ok".into() } else { format!("startup flags FAILED: {}", bad.join("; ")) }
}
