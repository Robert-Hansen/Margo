//! The settings files that move together when a version changes.
use std::{ffi::OsString, fs, io, path::Path};

pub type Step = fn(&Path) -> io::Result<()>;
/// Each step changes the previous numbered format into the next.
pub const STEPS: &[Step] = &[];
pub const FORMAT: usize = STEPS.len() + 1;
const FORMAT_FILE: &str = "format.txt";

const PRIVATE: &[&str] = &[
    "music-login",
    "music-stats.json",
    "game-history.json",
    "activity.jsonl",
    "activity.old.jsonl",
    "deck-online-session.json",
    "updates.json",
    "recovery.json",
    "recovery-music.json",
    "restart",
    "running",
    "show",
    "log",
    "update",
    "upgrade",
    "backups",
    "copy.json",
];

#[derive(Debug, PartialEq, Eq)]
pub enum Found {
    Fresh,
    Current,
    Upgraded(usize),
    Newer(usize),
}

pub fn upgrade(settings: &Path) -> io::Result<Found> {
    run(settings, STEPS)
}

fn run(settings: &Path, steps: &[Step]) -> io::Result<Found> {
    let format = steps.len() + 1;
    let marker = settings.join(FORMAT_FILE);
    let work = settings.join("upgrade");
    recover(settings, &work)?;
    let from = match fs::read_to_string(&marker) {
        Ok(text) => text
            .trim()
            .parse::<usize>()
            .ok()
            .filter(|n| *n > 0)
            .ok_or_else(|| io::Error::other("invalid settings format"))?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            if format == 1 {
                let fresh = names(settings)?.is_empty();
                mark(settings, format)?;
                return Ok(if fresh { Found::Fresh } else { Found::Current });
            }
            1
        }
        Err(e) => return Err(e),
    };
    if from >= format {
        return Ok(if from == format {
            Found::Current
        } else {
            Found::Newer(from)
        });
    }
    let next = work.join("new");
    let result = (|| {
        snapshot(settings, &next)?;
        for step in &steps[from - 1..] {
            step(&next)?;
        }
        mark(&next, format)?;
        swap(settings, &work)
    })();
    if result.is_err() {
        recover(settings, &work)?;
    }
    result.map(|()| Found::Upgraded(from))
}

fn mark(folder: &Path, format: usize) -> io::Result<()> {
    let pending = folder.join("format.txt.tmp");
    fs::write(&pending, format.to_string())?;
    fs::rename(pending, folder.join(FORMAT_FILE))
}

fn names(folder: &Path) -> io::Result<Vec<OsString>> {
    fs::read_dir(folder)?
        .filter_map(|entry| match entry {
            Ok(entry) => {
                let name = entry.file_name();
                let text = name.to_string_lossy();
                (!PRIVATE.contains(&text.as_ref()) && !text.ends_with(".tmp")).then_some(Ok(name))
            }
            Err(e) => Some(Err(e)),
        })
        .collect()
}

fn copy(from: &Path, to: &Path) -> io::Result<()> {
    let kind = fs::symlink_metadata(from)?.file_type();
    if kind.is_file() {
        return fs::copy(from, to).map(|_| ());
    }
    if !kind.is_dir() {
        return Err(io::Error::other(
            "settings contain a link or a special file",
        ));
    }
    fs::create_dir(to)?;
    for item in names(from)? {
        copy(&from.join(&item), &to.join(&item))?;
    }
    Ok(())
}

pub fn snapshot(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for item in names(from)? {
        copy(&from.join(&item), &to.join(&item))?;
    }
    Ok(())
}

/// Prepare a complete replacement on the same volume before moving any live data.
pub fn replace(settings: &Path, snapshot_from: &Path, work: &Path) -> io::Result<()> {
    recover(settings, work)?;
    let result = snapshot(snapshot_from, &work.join("new")).and_then(|()| swap(settings, work));
    if result.is_err() {
        recover(settings, work)?;
    }
    result
}

fn swap(settings: &Path, work: &Path) -> io::Result<()> {
    let old = work.join("old");
    let next = work.join("new");
    fs::create_dir(&old)?;
    for item in names(settings)? {
        fs::rename(settings.join(&item), old.join(item))?;
    }
    fs::write(work.join("installing"), [])?;
    for item in names(&next)? {
        fs::rename(next.join(&item), settings.join(item))?;
    }
    fs::rename(work.join("installing"), work.join("committed"))?;
    let _ = clean(work);
    Ok(())
}

/// The old settings go first. Without the mark beside them they would come back.
fn clean(work: &Path) -> io::Result<()> {
    let old = work.join("old");
    if old.exists() {
        fs::remove_dir_all(old)?
    }
    fs::remove_dir_all(work)
}

/// An interrupted swap is reversed before settings are read again.
pub fn recover(settings: &Path, work: &Path) -> io::Result<()> {
    if !work.exists() {
        return Ok(());
    }
    let old = work.join("old");
    let next = work.join("new");
    if !work.join("committed").exists() && old.is_dir() {
        if work.join("installing").exists() {
            for item in names(settings)? {
                fs::rename(settings.join(&item), next.join(item))?;
            }
            fs::remove_file(work.join("installing"))?;
        }
        for item in names(&old)? {
            fs::rename(old.join(&item), settings.join(item))?;
        }
    }
    clean(work)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn test(f: impl FnOnce(&Path)) {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "margo-upgrade-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        f(&path);
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn migrations_do_not_repeat() {
        test(|p| {
            fs::write(p.join("layout.bin"), "a").unwrap();
            let steps: &[Step] = &[
                |p| fs::write(p.join("layout.bin"), "ab"),
                |p| fs::write(p.join("layout.bin"), "abc"),
            ];
            assert_eq!(run(p, steps).unwrap(), Found::Upgraded(1));
            assert_eq!(fs::read_to_string(p.join("layout.bin")).unwrap(), "abc");
            assert_eq!(run(p, steps).unwrap(), Found::Current);
        });
    }

    #[test]
    fn a_failed_step_keeps_the_old_settings() {
        test(|p| {
            fs::write(p.join("layout.bin"), "a").unwrap();
            let steps: &[Step] = &[
                |p| fs::write(p.join("layout.bin"), "ab"),
                |_| Err(io::Error::other("failed")),
            ];
            assert!(run(p, steps).is_err());
            assert_eq!(fs::read_to_string(p.join("layout.bin")).unwrap(), "a");
        });
    }

    #[test]
    fn first_and_newer_formats() {
        test(|p| {
            assert_eq!(upgrade(p).unwrap(), Found::Fresh);
            assert_eq!(upgrade(p).unwrap(), Found::Current);
            fs::write(p.join(FORMAT_FILE), "9").unwrap();
            assert_eq!(upgrade(p).unwrap(), Found::Newer(9));
            assert_eq!(fs::read_to_string(p.join(FORMAT_FILE)).unwrap(), "9");
        });
    }

    #[test]
    fn a_crash_leaves_old_or_new() {
        // What is on disk after each move of a swap of three files.
        for stop in 0..8 {
            test(|p| {
                let work = p.join("upgrade");
                let (old, new) = (work.join("old"), work.join("new"));
                fs::create_dir_all(&new).unwrap();
                fs::create_dir(&old).unwrap();
                for name in ["a", "b", "c"] {
                    fs::write(p.join(name), "before").unwrap();
                    fs::write(new.join(name), "after").unwrap();
                }
                let mut steps: Vec<Box<dyn Fn()>> = Vec::new();
                for name in ["a", "b", "c"] {
                    let (from, to) = (p.join(name), old.join(name));
                    steps.push(Box::new(move || fs::rename(&from, &to).unwrap()))
                }
                let mark = work.join("installing");
                steps.push(Box::new(move || fs::write(&mark, []).unwrap()));
                for name in ["a", "b", "c"] {
                    let (from, to) = (new.join(name), p.join(name));
                    steps.push(Box::new(move || fs::rename(&from, &to).unwrap()))
                }
                let (mark, done) = (work.join("installing"), work.join("committed"));
                steps.push(Box::new(move || fs::rename(&mark, &done).unwrap()));
                steps.iter().take(stop + 1).for_each(|step| step());
                recover(p, &work).unwrap();
                let expected = if stop == 7 { "after" } else { "before" };
                for name in ["a", "b", "c"] {
                    let text = fs::read_to_string(p.join(name)).unwrap();
                    assert_eq!(text, expected, "{stop} {name}");
                }
                assert!(!work.exists());
            })
        }
    }

    /// A file that another program holds stops the cleaning in the middle, like a crash does.
    #[cfg(windows)]
    #[test]
    fn half_cleaned_is_still_new() {
        use std::os::windows::fs::OpenOptionsExt;

        test(|p| {
            let work = p.join("upgrade");
            let held = work.join("old/layout.bin");
            fs::create_dir_all(held.parent().unwrap()).unwrap();
            fs::write(&held, "old").unwrap();
            fs::write(work.join("committed"), []).unwrap();
            fs::write(p.join("layout.bin"), "new").unwrap();
            let file = fs::OpenOptions::new().read(true).share_mode(0).open(&held);
            let _ = recover(p, &work);
            drop(file.unwrap());
            recover(p, &work).unwrap();
            assert_eq!(fs::read(p.join("layout.bin")).unwrap(), b"new");
            assert!(!work.exists());
        });
    }
}
