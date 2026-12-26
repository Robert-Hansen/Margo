//! Release discovery, verified downloads and installation.
mod find;
mod install;
mod load;
pub mod settings;
mod state;
pub mod trial;

pub use install::{
    DIR, Order, cancel, carry_out, clean_programs, order, outcome, waiting, writable,
};
pub use state::{Ask, Choice, Event, Installed, State, Step};

pub use find::{Channel, Kind, Offer, ask, file_name, kind, newest};
pub use load::Load;

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Fault {
    Unreachable,
    Damaged,
    ReadOnly,
    NotInstalled,
    TakenBack,
}

fn file_component(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    pub struct Place(pub PathBuf);

    impl Place {
        pub fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let name = format!(
                "margo-release-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            );
            let path = std::env::temp_dir().join(name);
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}
