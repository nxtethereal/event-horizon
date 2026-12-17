//! Registry values, read and written the plain way: the two hives the app's own pages use (Startup, Games).
//! Everything the tweak engine changes goes through the engine and its undo journal, not through here.
//! On the test rig there is no registry, so a small in-memory stand-in with a few made-up entries takes its place.

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Hive { User, Machine }

pub fn value_names(h: Hive, key: &str) -> Vec<String> { imp::value_names(h, key) }
/// A text value, exactly as stored (environment variables are not expanded).
pub fn get_str(h: Hive, key: &str, name: &str) -> Option<String> { imp::get_str(h, key, name) }
pub fn get_bin(h: Hive, key: &str, name: &str) -> Option<Vec<u8>> { imp::get_bin(h, key, name) }
pub fn set_str(h: Hive, key: &str, name: &str, value: &str) -> Result<(), String> { imp::set_str(h, key, name, value) }
pub fn set_bin(h: Hive, key: &str, name: &str, value: &[u8]) -> Result<(), String> { imp::set_bin(h, key, name, value) }
/// Removing a value that is not there counts as done.
pub fn delete(h: Hive, key: &str, name: &str) -> Result<(), String> { imp::delete(h, key, name) }

#[cfg(windows)]
mod imp {
    use super::Hive;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::*;

    fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }
    fn root(h: Hive) -> HKEY { match h { Hive::User => HKEY_CURRENT_USER, Hive::Machine => HKEY_LOCAL_MACHINE } }
    fn why(code: u32) -> String { if code == 5 { "access denied".into() } else { format!("Windows error {code}") } }

    struct Key(HKEY);
    impl Drop for Key { fn drop(&mut self) { unsafe { RegCloseKey(self.0); } } }

    /// write: with the right to set values. create: make the key if it is not there (only ever together with write).
    fn open_as(h: Hive, key: &str, write: bool, create: bool) -> Result<Key, u32> {
        unsafe {
            let mut k: HKEY = null_mut();
            let path = wide(key);
            let access = if write { KEY_READ | KEY_SET_VALUE } else { KEY_READ };
            let r = if create { RegCreateKeyExW(root(h), path.as_ptr(), 0, null(), REG_OPTION_NON_VOLATILE, access, null(), &mut k, null_mut()) }
                    else { RegOpenKeyExW(root(h), path.as_ptr(), 0, access, &mut k) };
            if r == ERROR_SUCCESS { Ok(Key(k)) } else { Err(r) }
        }
    }
    fn open(h: Hive, key: &str, write: bool) -> Result<Key, u32> { open_as(h, key, write, write) }

    pub fn value_names(h: Hive, key: &str) -> Vec<String> {
        let mut out = Vec::new();
        let Ok(k) = open(h, key, false) else { return out };
        let mut name = vec![0u16; 16384];
        let mut i = 0;
        loop {
            let mut len = name.len() as u32;
            let r = unsafe { RegEnumValueW(k.0, i, name.as_mut_ptr(), &mut len, null_mut(), null_mut(), null_mut(), null_mut()) };
            if r != ERROR_SUCCESS { break; }
            out.push(String::from_utf16_lossy(&name[..len as usize]));
            i += 1;
        }
        out
    }

    fn raw(h: Hive, key: &str, name: &str) -> Option<(u32, Vec<u8>)> {
        let k = open(h, key, false).ok()?;
        let n = wide(name);
        unsafe {
            let (mut ty, mut size) = (0u32, 0u32);
            if RegQueryValueExW(k.0, n.as_ptr(), null_mut(), &mut ty, null_mut(), &mut size) != ERROR_SUCCESS { return None; }
            let mut buf = vec![0u8; size as usize + 2];
            let mut got = buf.len() as u32;
            if RegQueryValueExW(k.0, n.as_ptr(), null_mut(), &mut ty, buf.as_mut_ptr(), &mut got) != ERROR_SUCCESS { return None; }
            buf.truncate(got as usize);
            Some((ty, buf))
        }
    }

    pub fn get_str(h: Hive, key: &str, name: &str) -> Option<String> {
        let (ty, b) = raw(h, key, name)?;
        if ty != REG_SZ && ty != REG_EXPAND_SZ { return None; }
        let w: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&c| c != 0).collect();
        Some(String::from_utf16_lossy(&w))
    }

    pub fn get_bin(h: Hive, key: &str, name: &str) -> Option<Vec<u8>> {
        let (ty, b) = raw(h, key, name)?;
        if ty == REG_BINARY { Some(b) } else { None }
    }

    fn set(h: Hive, key: &str, name: &str, ty: u32, data: &[u8]) -> Result<(), String> {
        let k = open(h, key, true).map_err(why)?;
        let r = unsafe { RegSetValueExW(k.0, wide(name).as_ptr(), 0, ty, data.as_ptr(), data.len() as u32) };
        if r == ERROR_SUCCESS { Ok(()) } else { Err(why(r)) }
    }

    pub fn set_str(h: Hive, key: &str, name: &str, value: &str) -> Result<(), String> {
        let bytes: Vec<u8> = wide(value).iter().flat_map(|c| c.to_le_bytes()).collect();
        set(h, key, name, REG_SZ, &bytes)
    }

    pub fn set_bin(h: Hive, key: &str, name: &str, value: &[u8]) -> Result<(), String> { set(h, key, name, REG_BINARY, value) }

    pub fn delete(h: Hive, key: &str, name: &str) -> Result<(), String> {
        // an existing key only: removing a value must not leave a new empty key behind
        let k = match open_as(h, key, true, false) { Ok(k) => k, Err(ERROR_FILE_NOT_FOUND) => return Ok(()), Err(e) => return Err(why(e)) };
        let r = unsafe { RegDeleteValueW(k.0, wide(name).as_ptr()) };
        if r == ERROR_SUCCESS || r == ERROR_FILE_NOT_FOUND { Ok(()) } else { Err(why(r)) }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Hive;
    use std::collections::BTreeMap;
    use std::sync::{Mutex, OnceLock};

    #[derive(Clone)]
    enum Val { Text(String), Bytes(Vec<u8>) }
    type Store = BTreeMap<(Hive2, String), BTreeMap<String, Val>>;
    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    enum Hive2 { U, M }
    fn h2(h: Hive) -> Hive2 { if h == Hive::User { Hive2::U } else { Hive2::M } }

    fn store() -> &'static Mutex<Store> {
        static S: OnceLock<Mutex<Store>> = OnceLock::new();
        S.get_or_init(|| {
            let mut s = Store::new();
            let mut put = |h: Hive2, k: &str, n: &str, v: Val| { s.entry((h, k.to_lowercase())).or_default().insert(n.to_owned(), v); };
            let run = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
            put(Hive2::U, run, "Discord", Val::Text("C:\\Users\\you\\AppData\\Local\\Discord\\Update.exe --processStart Discord.exe".into()));
            put(Hive2::U, run, "Steam", Val::Text("\"C:\\Program Files (x86)\\Steam\\steam.exe\" -silent".into()));
            put(Hive2::U, run, "EpicGamesLauncher", Val::Text("\"C:\\Program Files (x86)\\Epic Games\\Launcher\\Portal\\Binaries\\Win64\\EpicGamesLauncher.exe\" -silent".into()));
            put(Hive2::U, run, "GalaxyClient", Val::Text(String::new()));
            put(Hive2::M, run, "SecurityHealth", Val::Text("%windir%\\system32\\SecurityHealthSystray.exe".into()));
            put(Hive2::M, run, "Riot Vanguard", Val::Text("\"C:\\Program Files\\Riot Vanguard\\vgtray.exe\"".into()));
            put(Hive2::U, "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run", "EpicGamesLauncher", Val::Bytes(vec![3, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 1]));
            put(Hive2::U, "Software\\Microsoft\\DirectX\\UserGpuPreferences", "D:\\Games\\Old\\old.exe", Val::Text("GpuPreference=2;".into()));
            Mutex::new(s)
        })
    }

    pub fn value_names(h: Hive, key: &str) -> Vec<String> { store().lock().unwrap().get(&(h2(h), key.to_lowercase())).map(|m| m.keys().cloned().collect()).unwrap_or_default() }
    fn find(h: Hive, key: &str, name: &str) -> Option<Val> {
        let s = store().lock().unwrap();
        let m = s.get(&(h2(h), key.to_lowercase()))?;
        m.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.clone())
    }
    pub fn get_str(h: Hive, key: &str, name: &str) -> Option<String> { match find(h, key, name)? { Val::Text(t) => Some(t), _ => None } }
    pub fn get_bin(h: Hive, key: &str, name: &str) -> Option<Vec<u8>> { match find(h, key, name)? { Val::Bytes(b) => Some(b), _ => None } }
    fn put(h: Hive, key: &str, name: &str, v: Val) -> Result<(), String> {
        let mut s = store().lock().unwrap();
        let m = s.entry((h2(h), key.to_lowercase())).or_default();
        let existing = m.keys().find(|k| k.eq_ignore_ascii_case(name)).cloned();
        m.insert(existing.unwrap_or_else(|| name.to_owned()), v);
        Ok(())
    }
    pub fn set_str(h: Hive, key: &str, name: &str, value: &str) -> Result<(), String> { put(h, key, name, Val::Text(value.to_owned())) }
    pub fn set_bin(h: Hive, key: &str, name: &str, value: &[u8]) -> Result<(), String> { put(h, key, name, Val::Bytes(value.to_vec())) }
    pub fn delete(h: Hive, key: &str, name: &str) -> Result<(), String> {
        if let Some(m) = store().lock().unwrap().get_mut(&(h2(h), key.to_lowercase())) { m.retain(|k, _| !k.eq_ignore_ascii_case(name)); }
        Ok(())
    }
}
