// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! Puts the version and author into the Windows DLL (Properties > Details) with the Windows SDK's
//! rc.exe. Without rc.exe the DLL builds the same, only without that page.
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=res/version.rc");
    println!("cargo:rerun-if-env-changed=RC");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") || std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let Some(rc) = std::env::var_os("RC").map(PathBuf::from).or_else(find_rc) else {
        println!("cargo:warning=rc.exe not found (Windows SDK): the DLL has no version page");
        return;
    };
    let v = |k: &str| std::env::var(k).unwrap();
    let out = PathBuf::from(v("OUT_DIR")).join("version.res");
    let ok = Command::new(&rc)
        .args(["/nologo", &format!("/dVER_MAJOR={}", v("CARGO_PKG_VERSION_MAJOR")), &format!("/dVER_MINOR={}", v("CARGO_PKG_VERSION_MINOR"))])
        .arg(format!("/dVER_PATCH={}", v("CARGO_PKG_VERSION_PATCH")))
        .arg(format!("/dVER_TEXT=\"{}\"", v("CARGO_PKG_VERSION")))
        .arg("/fo")
        .arg(&out)
        .arg("res/version.rc")
        .status()
        .is_ok_and(|s| s.success());
    if ok {
        println!("cargo:rustc-link-arg-cdylib={}", out.display());
    } else {
        println!("cargo:warning=rc.exe failed: the DLL has no version page");
    }
}

/// The newest x64 rc.exe of the Windows 10/11 SDK.
fn find_rc() -> Option<PathBuf> {
    let bin = PathBuf::from(std::env::var_os("ProgramFiles(x86)")?).join(r"Windows Kits\10\bin");
    let mut found: Vec<PathBuf> = std::fs::read_dir(bin).ok()?.flatten().map(|e| e.path().join(r"x64\rc.exe")).filter(|p| p.is_file()).collect();
    found.sort();
    found.pop()
}
