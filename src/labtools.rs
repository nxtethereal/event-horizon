//! Lab tools that run inside the app rather than the engine: the core check and the drive wake test.
//! Each is a small self-contained piece so it can be exercised without the window.
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// What a running tool shows on its card, and whether it has finished.
#[derive(Default)]
pub struct Progress { pub text: String, pub done: bool }
pub type Shared = Arc<Mutex<Progress>>;

// ---------------------------------------------------------------- core check
// Load one logical CPU at a time with work whose answer is known, in short bursts so the core keeps ramping between
// idle and full boost (where a too-aggressive Curve Optimizer or undervolt shows first). A wrong answer is a
// calculation error. It is a quick screen, not a full stress test: passing proves little, failing proves the core is unstable.

#[derive(Default, Debug)]
pub struct CoreResult { pub rounds: u64, pub errors: u32, pub pinned: bool, pub first_error: String }

/// A small deterministic generator: the same bytes every run, so the reference answers never change.
fn fill(buf: &mut [u8], mut seed: u64) {
    for b in buf.iter_mut() { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; *b = (seed >> 24) as u8; }
}

/// Plain radix-2 FFT; the point is deterministic floating-point work, not speed.
fn fft(re: &mut [f64], im: &mut [f64], inverse: bool) {
    let n = re.len();
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 { j ^= bit; bit >>= 1; }
        j ^= bit;
        if i < j { re.swap(i, j); im.swap(i, j); }
    }
    let mut len = 2;
    while len <= n {
        let ang = 2.0 * std::f64::consts::PI / len as f64 * if inverse { -1.0 } else { 1.0 };
        let (wr, wi) = (ang.cos(), ang.sin());
        let mut i = 0;
        while i < n {
            let (mut cr, mut ci) = (1.0f64, 0.0f64);
            for k in 0..len / 2 {
                let (a, b) = (i + k, i + k + len / 2);
                let (xr, xi) = (re[b] * cr - im[b] * ci, re[b] * ci + im[b] * cr);
                re[b] = re[a] - xr; im[b] = im[a] - xi; re[a] += xr; im[a] += xi;
                let nr = cr * wr - ci * wi; ci = cr * wi + ci * wr; cr = nr;
            }
            i += len;
        }
        len <<= 1;
    }
    if inverse { let k = n as f64; for i in 0..n { re[i] /= k; im[i] /= k; } }
}

// big integers as little-endian 32-bit limbs: just enough to check (x + 1)^2 = x^2 + 2x + 1
fn big_mul(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = vec![0u32; a.len() + b.len()];
    for (i, &x) in a.iter().enumerate() {
        let mut carry = 0u64;
        for (j, &y) in b.iter().enumerate() { let t = out[i + j] as u64 + x as u64 * y as u64 + carry; out[i + j] = t as u32; carry = t >> 32; }
        out[i + b.len()] = carry as u32;
    }
    out
}
fn big_add(a: &[u32], b: &[u32]) -> Vec<u32> {
    let n = a.len().max(b.len()) + 1;
    let mut out = vec![0u32; n];
    let mut carry = 0u64;
    for i in 0..n { let t = *a.get(i).unwrap_or(&0) as u64 + *b.get(i).unwrap_or(&0) as u64 + carry; out[i] = t as u32; carry = t >> 32; }
    out
}
fn big_trim(mut a: Vec<u32>) -> Vec<u32> { while a.len() > 1 && a.last() == Some(&0) { a.pop(); } a }
fn big_identity(x: &[u32]) -> bool {
    let x1 = big_add(x, &[1]);
    let left = big_trim(big_mul(&x1, &x1));
    let right = big_trim(big_add(&big_add(&big_mul(x, x), &big_add(x, x)), &[1]));
    left == right
}

pub fn core_run(cpu: u32, seconds: f64, stop: &AtomicBool, fault_for_test: bool) -> CoreResult {
    let mut res = CoreResult { pinned: crate::native::pin_thread(cpu), ..Default::default() };
    let start = Instant::now();
    // reference answers, computed once
    let mut buf = vec![0u8; 256 * 1024];
    fill(&mut buf, 12345);
    let ref_hash = Sha256::digest(&buf);
    const N: usize = 1 << 12;
    let re0: Vec<f64> = (0..N).map(|i| (i as f64 * 0.37).sin() + (i as f64 * 0.011).cos() * 3.0).collect();
    let mut big = vec![0u32; 170];
    { let mut raw = vec![0u8; 170 * 4]; fill(&mut raw, 987654321); for (i, c) in raw.chunks_exact(4).enumerate() { big[i] = u32::from_le_bytes([c[0], c[1], c[2], c[3]]); } }
    let (mut re, mut im) = (vec![0f64; N], vec![0f64; N]);
    let fail = |res: &mut CoreResult, what: String| { res.errors += 1; if res.first_error.is_empty() { res.first_error = what; } };
    let mut burst_end: Option<Instant> = None;
    while start.elapsed().as_secs_f64() < seconds && !stop.load(Ordering::Relaxed) {
        // 1. integer: SHA-256 of a fixed buffer must give the fixed digest
        let mut h = Sha256::digest(&buf);
        if fault_for_test && res.rounds == 3 { h[5] ^= 0x10; }
        if h != ref_hash { fail(&mut res, "SHA-256 digest differed".into()); }
        // 2. floating point: a transform and its inverse must return the input
        re.copy_from_slice(&re0); im.iter_mut().for_each(|v| *v = 0.0);
        fft(&mut re, &mut im, false); fft(&mut re, &mut im, true);
        let worst = re.iter().zip(&re0).map(|(a, b)| (a - b).abs()).fold(0.0f64, |m, d| if d > m || d.is_nan() { d } else { m });
        if worst > 1e-9 || worst.is_nan() { fail(&mut res, format!("transform round trip off by {worst:.3e}")); }
        // 3. big integers: (x + 1)^2 must equal x^2 + 2x + 1
        big[0] = big[0].wrapping_add(1);
        if !big_identity(&big) { fail(&mut res, "big-integer identity failed".into()); }
        res.rounds += 1;
        // short pause every ~200 ms so the core drops out of boost and ramps again
        let now = Instant::now();
        match burst_end { None => burst_end = Some(now + Duration::from_millis(200)), Some(e) if now >= e => { std::thread::sleep(Duration::from_millis(40)); burst_end = Some(Instant::now() + Duration::from_millis(200)); } _ => {} }
    }
    res
}

/// Every core in turn, with the card kept up to date. `seconds` is per core.
pub fn core_check(shared: Shared, stop: Arc<AtomicBool>, seconds: f64) {
    std::thread::spawn(move || {
        let logical = std::thread::available_parallelism().map(|n| n.get() as u32).unwrap_or(1).min(64);
        // with two threads a core, one of each pair is enough: both share the core's voltage and cache
        let pairs = crate::native::threads_per_core() == 2;
        let cpus: Vec<u32> = (0..logical).step_by(if pairs { 2 } else { 1 }).collect();
        let mut lines: Vec<String> = Vec::new();
        let mut bad = 0;
        for (k, &cpu) in cpus.iter().enumerate() {
            if stop.load(Ordering::Relaxed) { break; }
            let label = format!("Core {}", if pairs { cpu / 2 } else { cpu });
            if let Ok(mut s) = shared.lock() { s.text = format!("{}{label}: testing ({} of {})...", if lines.is_empty() { String::new() } else { lines.join("\n") + "\n" }, k + 1, cpus.len()); }
            let r = core_run(cpu, seconds, &stop, false);
            if r.errors > 0 { bad += 1; lines.push(format!("!  {label}: {} wrong answer{} in {} rounds ({})", r.errors, if r.errors == 1 { "" } else { "s" }, r.rounds, r.first_error)); }
            else if !stop.load(Ordering::Relaxed) { lines.push(format!("{label}: {} rounds, no wrong answers{}", r.rounds, if r.pinned { "" } else { " (could not be held on that core)" })); }
        }
        lines.push(if stop.load(Ordering::Relaxed) { "Stopped.".to_owned() }
            else if bad > 0 { format!("!  {bad} core(s) gave wrong answers. Make that core's Curve Optimizer value less negative (or remove the undervolt) and run this again.") }
            else { "No core gave a wrong answer. This is a quick screen: after it, look at PC check for hardware errors logged in the meantime.".to_owned() });
        if let Ok(mut s) = shared.lock() { s.text = lines.join("\n"); s.done = true; }
    });
}

// ---------------------------------------------------------------- drive wake test
// How long the first read takes after the drive has had nothing to do for a few seconds, against reads done back to
// back. A drive that drops into a low-power state shows up as a slow first read. Reads go round the Windows file cache
// (FILE_FLAG_NO_BUFFERING), otherwise the drive would not be asked at all.

#[derive(Debug)]
pub struct WakeResult { pub idle_median_ms: f64, pub busy_median_ms: f64, pub idle_worst_ms: f64, pub sleeps: bool, pub verdict: String }

pub fn wake_analyse(idle: &[f64], busy: &[f64], idle_ms: u64) -> WakeResult {
    let (mut a, mut b) = (idle.to_vec(), busy.to_vec());
    a.sort_by(|x, y| x.total_cmp(y)); b.sort_by(|x, y| x.total_cmp(y));
    let (im, bm, worst) = (a[a.len() / 2], b[b.len() / 2], a[a.len() - 1]);
    let sleeps = im > 5.0 && im > bm * 10.0;
    let verdict = if sleeps { format!("The drive goes to sleep: after {} s with nothing to do, the next read takes {im:.0} ms instead of {bm:.2} ms.", idle_ms as f64 / 1000.0) }
        else if worst > 20.0 && worst > bm * 20.0 { format!("Mostly awake, but one read after a pause took {worst:.0} ms.") }
        else { format!("The drive stays awake: a read after a pause takes {im:.2} ms, about the same as back to back ({bm:.2} ms).") };
    WakeResult { idle_median_ms: im, busy_median_ms: bm, idle_worst_ms: worst, sleeps, verdict }
}

const FILE_MB: usize = 32;
const BLOCK: usize = 4096;

pub fn wake_run(dir: &std::path::Path, idle_ms: u64, rounds: usize) -> Result<WakeResult, String> {
    use std::io::Write;
    let path = dir.join("eh-wake-test.bin");
    let result = (|| {
        let mut block = vec![0u8; 1 << 20];
        fill(&mut block, 1);
        {
            let mut f = std::fs::File::create(&path).map_err(|e| e.to_string())?;
            for _ in 0..FILE_MB { f.write_all(&block).map_err(|e| e.to_string())?; }
            f.sync_all().map_err(|e| e.to_string())?;
        }
        let mut reader = imp::Reader::open(&path)?;
        let mut seed = Instant::now().elapsed().as_nanos() as u64 ^ 0x9E37_79B9_7F4A_7C15;
        let mut next = || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed % (FILE_MB as u64 * 256)) * BLOCK as u64 };
        let mut idle = Vec::with_capacity(rounds);
        let mut busy = Vec::with_capacity(rounds);
        for _ in 0..rounds { std::thread::sleep(Duration::from_millis(idle_ms)); idle.push(reader.timed_read(next())); }
        for _ in 0..rounds { busy.push(reader.timed_read(next())); }
        Ok(wake_analyse(&idle, &busy, idle_ms))
    })();
    let _ = std::fs::remove_file(&path);
    result
}

pub fn drive_wake(shared: Shared, dir: std::path::PathBuf) {
    std::thread::spawn(move || {
        let idle_ms = std::env::var("EVENTHORIZON_WAKE_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(3000);
        let text = match wake_run(&dir, idle_ms, 6) {
            Ok(r) => format!("{}{}", r.verdict, if r.sleeps { "\nNVMe drives stay awake, below, is the setting for this. Run this test again after applying it." } else { "" }),
            Err(e) => format!("The test could not run: {e}"),
        };
        if let Ok(mut s) = shared.lock() { s.text = text; s.done = true; }
    });
}

#[cfg(windows)]
mod imp {
    use super::BLOCK;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{CreateFileW, ReadFile};
    use windows_sys::Win32::System::Memory::{VirtualAlloc, VirtualFree};
    use windows_sys::Win32::System::IO::OVERLAPPED;

    pub struct Reader { h: HANDLE, buf: *mut u8 }
    impl Reader {
        pub fn open(path: &std::path::Path) -> Result<Reader, String> {
            let w: Vec<u16> = path.to_string_lossy().encode_utf16().chain(std::iter::once(0)).collect();
            unsafe {
                // GENERIC_READ, share read/write, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING
                let h = CreateFileW(w.as_ptr(), 0x8000_0000, 3, null(), 3, 0x2000_0000, null_mut());
                if h == INVALID_HANDLE_VALUE || h.is_null() { return Err("the test file could not be opened for unbuffered reads".into()); }
                let buf = VirtualAlloc(null(), BLOCK, 0x3000, 0x04) as *mut u8;   // page-aligned, as unbuffered reads require
                if buf.is_null() { CloseHandle(h); return Err("no memory for the read buffer".into()); }
                Ok(Reader { h, buf })
            }
        }
        /// One timed 4 KB read at an aligned offset, in milliseconds.
        pub fn timed_read(&mut self, offset: u64) -> f64 {
            unsafe {
                let mut ov: OVERLAPPED = std::mem::zeroed();
                ov.Anonymous.Anonymous.Offset = offset as u32;
                ov.Anonymous.Anonymous.OffsetHigh = (offset >> 32) as u32;
                let mut got = 0u32;
                let t = std::time::Instant::now();
                ReadFile(self.h, self.buf, BLOCK as u32, &mut got, &mut ov);
                t.elapsed().as_secs_f64() * 1000.0
            }
        }
    }
    impl Drop for Reader { fn drop(&mut self) { unsafe { CloseHandle(self.h); VirtualFree(self.buf as _, 0, 0x8000); } } }
}

#[cfg(not(windows))]
mod imp {
    use super::BLOCK;
    use std::io::{Read, Seek, SeekFrom};
    pub struct Reader { f: std::fs::File, buf: Vec<u8> }
    impl Reader {
        pub fn open(path: &std::path::Path) -> Result<Reader, String> { Ok(Reader { f: std::fs::File::open(path).map_err(|e| e.to_string())?, buf: vec![0u8; BLOCK] }) }
        pub fn timed_read(&mut self, offset: u64) -> f64 {
            let t = std::time::Instant::now();
            let _ = self.f.seek(SeekFrom::Start(offset));
            let _ = self.f.read(&mut self.buf);
            t.elapsed().as_secs_f64() * 1000.0
        }
    }
}

pub fn self_test() -> String {
    let mut bad: Vec<String> = Vec::new();
    let stop = AtomicBool::new(false);
    let clean = core_run(0, 0.6, &stop, false);
    if clean.errors != 0 || clean.rounds < 2 { bad.push(format!("clean run: {} errors in {} rounds ({})", clean.errors, clean.rounds, clean.first_error)); }
    let faulty = core_run(0, 0.6, &stop, true);
    if clean.rounds > 4 && faulty.errors != 1 { bad.push(format!("a planted wrong answer was counted {} times", faulty.errors)); }
    if !big_identity(&[0xFFFF_FFFF, 0xFFFF_FFFF, 7]) || big_trim(big_mul(&[0xFFFF_FFFF], &[0xFFFF_FFFF])) != vec![1, 0xFFFF_FFFE] { bad.push("big integers".into()); }
    let sleepy = wake_analyse(&[38.0, 41.0, 40.0, 39.5, 44.0, 37.0], &[0.11, 0.09, 0.1, 0.12, 0.1, 0.1], 3000);
    if !sleepy.sleeps || !sleepy.verdict.starts_with("The drive goes to sleep: after 3 s") { bad.push(format!("sleepy drive: {}", sleepy.verdict)); }
    let awake = wake_analyse(&[0.12, 0.1, 0.11, 0.13, 0.1, 0.12], &[0.1, 0.09, 0.1, 0.11, 0.1, 0.1], 3000);
    if awake.sleeps || !awake.verdict.starts_with("The drive stays awake") { bad.push(format!("awake drive: {}", awake.verdict)); }
    let once = wake_analyse(&[0.12, 0.1, 35.0, 0.13, 0.1, 0.12], &[0.1, 0.09, 0.1, 0.11, 0.1, 0.1], 3000);
    if once.sleeps || !once.verdict.starts_with("Mostly awake") { bad.push(format!("one slow read: {}", once.verdict)); }
    if bad.is_empty() { format!("lab tools: 6 of 6 ok ({} core rounds in 0.6 s)", clean.rounds) } else { format!("lab tools FAILED: {}", bad.join("; ")) }
}
