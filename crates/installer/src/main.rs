#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
//! The installer for Windows. Other systems get an archive instead.
#[cfg(windows)]
mod installer;

#[cfg(windows)]
fn main() {
    installer::run()
}

#[cfg(not(windows))]
fn main() {
    eprintln!("The installer is for Windows only.")
}
