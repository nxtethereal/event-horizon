//! Runs the tweak engine (the PowerShell script that does every read and every change) and streams its lines back.
//! The engine is the same tested script the earlier versions shipped; this app is its front end.
use eframe::egui;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver};

const ENGINE: &str = include_str!("../assets/engine.ps1");

pub enum Ev { Out(String), Err(String), Done }

pub struct Run {
    pub mode: String,
    pub rx: Receiver<Ev>,
}

/// Writes the embedded engine next to the logs and returns its path. The script runs as administrator, so the first call
/// of a session throws the old folder away and makes a new one: nothing another program left there is ever run.
fn extract() -> std::io::Result<PathBuf> {
    static FRESH: std::sync::Once = std::sync::Once::new();
    let dir = crate::sys::data_dir().join("engine");
    FRESH.call_once(|| { let _ = std::fs::remove_dir_all(&dir); });
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("EventHorizon-engine.ps1");
    let mut bytes = vec![0xEF, 0xBB, 0xBF];   // Windows PowerShell reads a script without a BOM as ANSI
    bytes.extend_from_slice(ENGINE.trim_start_matches('\u{feff}').as_bytes());
    if std::fs::read(&path).map(|old| old != bytes).unwrap_or(true) { std::fs::write(&path, &bytes)?; }
    Ok(path)
}

/// Always the 64-bit Windows PowerShell, by full path: found through PATH it can be the 32-bit one, which writes
/// system-wide tweaks into a registry view Windows never reads.
fn powershell() -> PathBuf {
    #[cfg(windows)]
    {
        crate::native::windows_dir().join("System32\\WindowsPowerShell\\v1.0\\powershell.exe")
    }
    #[cfg(not(windows))]
    PathBuf::from("powershell.exe")
}

/// A value as a PowerShell single-quoted string. PowerShell reads the typographic quotes as quote marks too, so every
/// kind is doubled; line breaks and NULs cannot be part of a name and are dropped.
pub fn q(value: &str) -> String {
    let mut o = String::with_capacity(value.len() + 2);
    o.push('\'');
    for c in value.chars() {
        if matches!(c, '\0' | '\r' | '\n') { continue; }
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') { o.push(c); }
        o.push(c);
    }
    o.push('\'');
    o
}

/// The script as one double-quoted command-line argument: a quote is escaped, and any backslashes in front of a
/// quote (or at the very end) are doubled so they stay backslashes.
pub fn as_argument(script: &str) -> String {
    let mut o = String::with_capacity(script.len() + 16);
    o.push('"');
    let mut slashes = 0usize;
    for c in script.chars() {
        match c {
            '\\' => { slashes += 1; o.push(c); }
            '"' => { for _ in 0..slashes { o.push('\\'); } slashes = 0; o.push('\\'); o.push('"'); }
            _ => { slashes = 0; o.push(c); }
        }
    }
    for _ in 0..slashes { o.push('\\'); }
    o.push('"');
    o
}

pub fn self_test() -> String {
    let mut bad: Vec<&str> = Vec::new();
    if q("Tom's") != "'Tom''s'" { bad.push("plain quote"); }
    if q("Assassin\u{2019}s") != "'Assassin\u{2019}\u{2019}s'" { bad.push("curly quote"); }
    if q("a\r\nb") != "'ab'" { bad.push("line break"); }
    if q("x; Remove-Item C:\\ -Recurse #") != "'x; Remove-Item C:\\ -Recurse #'" { bad.push("stays one string"); }
    if as_argument("a \"b\" c") != "\"a \\\"b\\\" c\"" { bad.push("inner quotes"); }
    if as_argument("dir\\\"x") != "\"dir\\\\\\\"x\"" { bad.push("backslash before a quote"); }
    if as_argument("ends\\") != "\"ends\\\\\"" { bad.push("backslash at the end"); }
    if as_argument("C:\\a\\b 'x'") != "\"C:\\a\\b 'x'\"" { bad.push("ordinary backslashes"); }
    if bad.is_empty() { "engine command quoting: 8 of 8 ok".into() } else { format!("engine command quoting FAILED: {}", bad.join(", ")) }
}

/// The PowerShell command line for one engine call.
fn command(args: &str) -> Result<Command, String> {
    let engine = extract().map_err(|e| format!("Could not prepare the engine: {e}"))?;
    #[cfg_attr(not(windows), allow(unused_variables))]
    let script = format!("$env:PSModulePath=[Environment]::SystemDirectory+'\\WindowsPowerShell\\v1.0\\Modules'; try{{[Console]::OutputEncoding=[Text.Encoding]::UTF8}}catch{{}}; & {} {}", q(&engine.display().to_string()), args.trim());
    let mut cmd = Command::new(powershell());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.raw_arg(format!("-NoProfile -ExecutionPolicy Bypass -Command {}", as_argument(&script)));
        cmd.creation_flags(0x0800_0000);   // CREATE_NO_WINDOW
        // A normal program can set variables for this user account that would send an administrator's PowerShell to other
        // folders, other modules or a "profiler" of its choosing. The ones that matter are set here instead of inherited.
        let win = crate::native::windows_dir();
        let sys32 = win.join("System32");
        let path = format!("{0};{1};{0}\\Wbem;{0}\\WindowsPowerShell\\v1.0;{2}", sys32.display(), win.display(), std::env::var("PATH").unwrap_or_default());
        cmd.env("SystemRoot", &win).env("windir", &win).env("ProgramData", crate::native::program_data()).env("ComSpec", sys32.join("cmd.exe")).env("PATH", path);
        for k in ["COR_ENABLE_PROFILING", "COR_PROFILER", "COR_PROFILER_PATH", "COR_PROFILER_PATH_32", "COR_PROFILER_PATH_64", "COMPlus_Version", "COMPLUS_ApplicationMigrationRuntimeActivationConfigPath"] { cmd.env_remove(k); }
    }
    #[cfg(not(windows))]
    {
        // the test rig's stand-in takes the same argument list the C# app passed
        let plain = format!("& '{}' {}", engine.display(), args.trim());
        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &plain]);
    }
    cmd.env("EVENTHORIZON_APP", "1").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    Ok(cmd)
}

/// Runs the engine and waits for it: for the self-check, which has no window to hand lines to.
/// Returns what it printed (standard output, then anything on the error stream) or why it could not run.
pub fn run_blocking(args: &str, secs: u64) -> Result<(Vec<String>, Vec<String>), String> {
    let mut child = command(args)?.spawn().map_err(|e| format!("Could not start PowerShell: {e}"))?;
    let (out, err) = (child.stdout.take(), child.stderr.take());
    let read = |s: Option<Box<dyn std::io::Read + Send>>| std::thread::spawn(move || {
        let mut v = Vec::new();
        if let Some(s) = s { for line in BufReader::new(s).split(b'\n').flatten() { let l = String::from_utf8_lossy(&line).trim_end().to_owned(); if !l.is_empty() { v.push(l); } } }
        v
    });
    let t_out = read(out.map(|o| Box::new(o) as Box<dyn std::io::Read + Send>));
    let t_err = read(err.map(|e| Box::new(e) as Box<dyn std::io::Read + Send>));
    let started = std::time::Instant::now();
    loop {
        match child.try_wait() { Ok(Some(_)) => break, Ok(None) => {}, Err(e) => return Err(format!("Lost track of PowerShell: {e}")) }
        if started.elapsed().as_secs() >= secs { let _ = child.kill(); let _ = child.wait(); return Err(format!("PowerShell did not finish within {secs} seconds")); }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    Ok((t_out.join().unwrap_or_default(), t_err.join().unwrap_or_default()))
}

pub fn start(ctx: &egui::Context, mode: &str, args: &str) -> Result<Run, String> {
    let mut cmd = command(args)?;
    let mut child = cmd.spawn().map_err(|e| format!("Could not start PowerShell: {e}"))?;
    let (tx, rx) = channel();
    let out = child.stdout.take();
    let err = child.stderr.take();
    let (tx2, ctx2) = (tx.clone(), ctx.clone());
    let t_err = std::thread::spawn(move || {
        if let Some(e) = err {
            for line in BufReader::new(e).split(b'\n').flatten() {
                let s = String::from_utf8_lossy(&line).trim_end().to_owned();
                if !s.trim().is_empty() { let _ = tx2.send(Ev::Err(s)); ctx2.request_repaint(); }
            }
        }
    });
    let ctx3 = ctx.clone();
    std::thread::spawn(move || {
        if let Some(o) = out {
            for line in BufReader::new(o).split(b'\n').flatten() {
                let s = String::from_utf8_lossy(&line).trim_end_matches(['\r', '\n']).trim_start_matches('\u{feff}').to_owned();
                let _ = tx.send(Ev::Out(s));
                ctx3.request_repaint();
            }
        }
        let _ = t_err.join();
        let _ = child.wait();
        let _ = tx.send(Ev::Done);
        ctx3.request_repaint();
    });
    Ok(Run { mode: mode.to_owned(), rx })
}

/// "@@LEVEL@@text" -> (LEVEL, text). Plain lines come back as ("", line).
pub fn split(line: &str) -> (&str, &str) {
    if let Some(rest) = line.strip_prefix("@@") {
        if let Some(i) = rest.find("@@") {
            let level = &rest[..i];
            if !level.is_empty() && level.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { return (level, &rest[i + 2..]); }
        }
    }
    ("", line)
}

/// Drops the engine's "[hh:mm:ss] " stamp.
pub fn unstamp(text: &str) -> &str {
    let t = text.trim_start();
    if t.starts_with('[') { if let Some(i) = t.find(']') { if i <= 9 { return t[i + 1..].trim_start(); } } }
    t
}
