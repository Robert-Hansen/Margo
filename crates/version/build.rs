use std::path::PathBuf;

/// `scripts/bundle.sh` asks for the licenses of a release. Other builds do without, so that
/// nobody needs `cargo about` to work on Margo.
fn main() {
    println!("cargo:rustc-check-cfg=cfg(notices)");
    println!("cargo:rerun-if-env-changed=MARGO_NOTICES");
    if std::env::var_os("MARGO_NOTICES").is_none() {
        return;
    }
    let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let file = root.join("THIRD_PARTY_NOTICES.txt");
    assert!(file.is_file(), "Run scripts/notices.sh");
    println!("cargo:rustc-cfg=notices");
    println!("cargo:rustc-env=MARGO_NOTICES_FILE={}", file.display());
    println!("cargo:rerun-if-changed={}", file.display());
}
