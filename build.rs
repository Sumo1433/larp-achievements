// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! Builds two things into the DLL:
//! - the names, descriptions (pack/achievements) and icons, so the mod is one file. The icons are
//!   not in this repository: they come from `ACH_ICONS_DIR` (default `../achievements-icons/icons`,
//!   N.png); without them the DLL builds with names only and each theme draws its medal;
//! - the version and author for Windows' Properties > Details, with the Windows SDK's rc.exe.
use std::path::PathBuf;
use std::process::Command;

fn main() {
    embed();
    version_page();
}

fn embed() {
    println!("cargo:rerun-if-env-changed=ACH_ICONS_DIR");
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let icons = std::env::var_os("ACH_ICONS_DIR").map(PathBuf::from).unwrap_or_else(|| root.join("../achievements-icons/icons"));
    let pack = root.join("pack/achievements");
    println!("cargo:rerun-if-changed={}", icons.display());
    println!("cargo:rerun-if-changed={}", pack.display());
    let mut out = String::from("/// Icon `id` as PNG bytes.\npub fn icon(id: u32) -> Option<&'static [u8]> {\n    match id {\n");
    let mut found = 0;
    for id in 1..=200u32 {
        let p = icons.join(format!("{id}.png"));
        if p.is_file() {
            println!("cargo:rerun-if-changed={}", p.display());
            out += &format!("        {id} => Some(include_bytes!({:?})),\n", p.canonicalize().unwrap());
            found += 1;
        }
    }
    if found == 0 {
        println!("cargo:warning=no icons in {}: the DLL is built without them", icons.display());
    }
    out += "        _ => None,\n    }\n}\n\n/// A file of the pack: list.tsv, names.<lang>.tsv, pack.ini.\npub fn file(name: &str) -> Option<&'static str> {\n    match name {\n";
    let mut files: Vec<PathBuf> = std::fs::read_dir(&pack).expect("pack/achievements").flatten().map(|e| e.path()).collect();
    files.sort();
    for p in files {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if name.ends_with(".tsv") || name == "pack.ini" {
            out += &format!("        {name:?} => Some(include_str!({:?})),\n", p.canonicalize().unwrap());
        }
    }
    out += "        _ => None,\n    }\n}\n";
    std::fs::write(PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("embedded.rs"), out).unwrap();
}

fn version_page() {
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
