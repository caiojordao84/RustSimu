use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=packaging/windows/rustsimu.manifest");
    println!("cargo:rerun-if-changed=packaging/windows/rustsimu.rc");
    println!("cargo:rerun-if-changed=packaging/icons/rustsimu.ico");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    if target_os != "windows" || target_env != "msvc" {
        return;
    }

    let manifest_dir = match std::env::var("CARGO_MANIFEST_DIR") {
        Ok(val) if !val.is_empty() => PathBuf::from(val),
        _ => std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    };

    let win_manifest = manifest_dir.join("packaging/windows/rustsimu.manifest");
    if win_manifest.exists() {
        println!("cargo:rustc-link-arg-bin=cade-simu-rs=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg-bin=cade-simu-rs=/MANIFESTUAC:NO");
        println!(
            "cargo:rustc-link-arg-bin=cade-simu-rs=/MANIFESTINPUT:{}",
            win_manifest.display()
        );
    } else {
        println!(
            "cargo:warning=Manifesto Windows nao encontrado em {}",
            win_manifest.display()
        );
    }

    let rc_script = manifest_dir.join("packaging/windows/rustsimu.rc");
    let icons_dir = manifest_dir.join("packaging/icons");
    let out_dir = match std::env::var("OUT_DIR") {
        Ok(val) if !val.is_empty() => PathBuf::from(val),
        _ => return,
    };

    if !rc_script.exists() {
        println!(
            "cargo:warning=Script RC Windows nao encontrado em {}",
            rc_script.display()
        );
        return;
    }

    let Some(rc_exe) = find_rc_exe() else {
        println!("cargo:warning=rc.exe nao encontrado; icone e VERSIONINFO nao serao embutidos.");
        return;
    };

    let pkg_version = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.4.0".to_string());
    let (maj, min, pat) = parse_version_triple(&pkg_version);
    let out_res = out_dir.join("rustsimu.res");

    let status = Command::new(&rc_exe)
        .arg("/nologo")
        .arg("/I")
        .arg(&icons_dir)
        .arg(format!("/DVER_MAJOR={maj}"))
        .arg(format!("/DVER_MINOR={min}"))
        .arg(format!("/DVER_PATCH={pat}"))
        .arg(format!("/DVER_STR=\\\"{pkg_version}\\\""))
        .arg("/fo")
        .arg(&out_res)
        .arg(&rc_script)
        .status();

    match status {
        Ok(s) if s.success() && out_res.exists() => {
            println!(
                "cargo:rustc-link-arg-bin=cade-simu-rs={}",
                out_res.display()
            );
        }
        Ok(s) => {
            println!("cargo:warning=rc.exe falhou com codigo {s}; icone nao embutido.");
        }
        Err(err) => {
            println!("cargo:warning=Falha ao executar rc.exe ({err}); icone nao embutido.");
        }
    }
}

fn parse_version_triple(version: &str) -> (u32, u32, u32) {
    let base = version.split('-').next().unwrap_or(version);
    let mut parts = base.split('.');
    let maj = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let min = parts.next().and_then(|s| s.parse().ok()).unwrap_or(4);
    let pat = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (maj, min, pat)
}

fn find_rc_exe() -> Option<PathBuf> {
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    let mut kit_bases = Vec::new();
    if let Some(pf86) = std::env::var_os("ProgramFiles(x86)") {
        kit_bases.push(PathBuf::from(pf86).join("Windows Kits/10/bin"));
    }
    kit_bases.push(PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin"));

    let mut candidates = Vec::new();
    for base in kit_bases {
        collect_sdk_rc_candidates(&base, &mut candidates);
    }
    candidates.sort();
    candidates.pop()
}

fn collect_sdk_rc_candidates(kits_bin: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(kits_bin) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let rc_x64 = path.join("x64").join("rc.exe");
            if rc_x64.is_file() {
                out.push(rc_x64);
            }
        }
    }
}
