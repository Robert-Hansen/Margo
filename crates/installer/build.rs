use std::{env, path::PathBuf, process::Command};

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let files = root.join("target/Margo-release");
    println!("cargo:rustc-check-cfg=cfg(packed)");
    println!("cargo:rerun-if-env-changed=MARGO_PACK");
    println!("cargo:rerun-if-changed={}", files.display());
    // The files are inside the installer. `scripts/bundle.sh` builds them first and asks for it.
    if env::var_os("MARGO_PACK").is_some() {
        for name in ["margo.exe", "THIRD_PARTY_NOTICES.txt"] {
            assert!(files.join(name).is_file(), "Run scripts/bundle.sh --setup");
        }
        println!("cargo:rustc-cfg=packed");
    }
    println!("cargo:rustc-env=MARGO_FILES={}", files.display());
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let kits = env::var_os("ProgramFiles(x86)")
        .map(|p| PathBuf::from(p).join("Windows Kits/10/bin"))
        .and_then(|p| std::fs::read_dir(p).ok());
    let rc = kits
        .into_iter()
        .flatten()
        .flatten()
        .map(|d| d.path().join("x64/rc.exe"))
        .filter(|p| p.is_file())
        .max()
        .unwrap_or_else(|| "rc.exe".into());
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("icon.res");
    let done = Command::new(rc)
        .current_dir(&root)
        .args(["/nologo", "/fo"])
        .arg(&out)
        .arg("assets/margo.rc")
        .status()
        .expect("Windows SDK resource compiler");
    assert!(done.success(), "Could not embed the icon");
    println!("cargo:rustc-link-arg-bins={}", out.display());
}
