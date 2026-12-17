// Windows builds carry the icon, the version block and the manifest (administrator rights, per-monitor DPI).
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/app.manifest");
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let dir = env::var("CARGO_MANIFEST_DIR").unwrap().replace('\\', "/");
    let v = env::var("CARGO_PKG_VERSION").unwrap();
    let n: Vec<&str> = v.split('.').collect();
    let rc = format!(r#"1 ICON "{dir}/assets/app.ico"
1 24 "{dir}/assets/app.manifest"
1 VERSIONINFO
FILEVERSION {a},{b},{c},0
PRODUCTVERSION {a},{b},{c},0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "CompanyName", "EtherealAim"
      VALUE "FileDescription", "Event Horizon"
      VALUE "FileVersion", "{v}"
      VALUE "InternalName", "EventHorizon"
      VALUE "LegalCopyright", "EtherealAim. AGPL-3.0-or-later."
      VALUE "OriginalFilename", "EventHorizon.exe"
      VALUE "ProductName", "Event Horizon"
      VALUE "ProductVersion", "{v}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#, a = n[0], b = n.get(1).unwrap_or(&"0"), c = n.get(2).unwrap_or(&"0"));
    let rc_path = out.join("app.rc");
    fs::write(&rc_path, rc).unwrap();
    let obj = out.join("app_res.o");
    let windres = if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") { "x86_64-w64-mingw32-windres" } else { "windres" };
    let ok = Command::new(windres).arg(&rc_path).arg("-O").arg("coff").arg("-o").arg(&obj).status().map(|s| s.success()).unwrap_or(false);
    if !ok { panic!("windres failed: the Windows build needs mingw-w64's windres"); }
    println!("cargo:rustc-link-arg-bins={}", obj.display());
}
