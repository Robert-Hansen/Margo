fn main() {
    // Everything about the icons is said from the top folder.
    std::env::set_current_dir("../..").unwrap();
    println!("cargo:rerun-if-changed=../../assets/margo.ico");
    println!("cargo:rerun-if-changed=../../assets/margo-light.ico");
    println!("cargo:rerun-if-changed=../../assets/margo.rc");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("margo.res");
        let sdk = std::env::var_os("ProgramFiles(x86)")
            .map(std::path::PathBuf::from)
            .and_then(|root| std::fs::read_dir(root.join("Windows Kits/10/bin")).ok())
            .and_then(|dirs| {
                dirs.flatten()
                    .map(|d| d.path().join("x64/rc.exe"))
                    .filter(|p| p.is_file())
                    .max()
            });
        let rc = std::env::var_os("RC")
            .map(std::path::PathBuf::from)
            .or(sdk)
            .unwrap_or_else(|| "rc.exe".into());
        let status = std::process::Command::new(rc)
            .args(["/nologo", "/fo"])
            .arg(&out)
            .arg("assets/margo.rc")
            .status()
            .expect("Windows SDK resource compiler");
        assert!(status.success(), "Could not embed Margo icon");
        println!("cargo:rustc-link-arg-bin=margo={}", out.display());
    }
    // The Windows debug renderer builds the controller and overlay on the
    // same UI thread. Reserve enough stack for both unoptimized view trees.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
        && std::env::var("PROFILE").as_deref() == Ok("debug")
    {
        println!("cargo:rustc-link-arg-bin=margo=/STACK:16777216");
    }
}
