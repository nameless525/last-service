use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo::rerun-if-changed=src/build.rs");
    if !env::var("TARGET").unwrap().ends_with("-windows-msvc") {
        return;
    }
    // Match Sapphire's desktop main thread stack for large scenes.
    println!("cargo::rustc-link-arg=/STACK:8388608");
    println!("cargo::rerun-if-changed=packaging/windows/LastService.ico");
    println!("cargo::rerun-if-env-changed=RC");
    let compiler = env::var_os("RC")
        .map(PathBuf::from)
        .or_else(|| {
            find_msvc_tools::find_windows_sdk(&env::var("CARGO_CFG_TARGET_ARCH").unwrap())?
                .path()
                .map(|dir| dir.join("rc.exe"))
                .find(|file| file.is_file())
        })
        .unwrap_or_else(|| "rc.exe".into());
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let res = out.join("LastService.res");
    fs::copy(
        "packaging/windows/LastService.ico",
        out.join("LastService.ico"),
    )
    .unwrap();
    fs::write(out.join("LastService.rc"), "1 ICON \"LastService.ico\"\n").unwrap();
    let status = Command::new(compiler)
        .current_dir(&out)
        .arg(if cfg!(windows) { "/fo" } else { "-fo" })
        .args(["LastService.res", "LastService.rc"])
        .status()
        .expect("Windows SDK resource compiler (rc.exe)");
    assert!(status.success(), "Failed to compile Last Service icon");
    println!("cargo::rustc-link-arg-bin=last-service={}", res.display());
}
