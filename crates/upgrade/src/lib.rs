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
    "day.json",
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
            let fresh = names(settings)?.is_empty();
            // Without settings there is nothing that a step could change.
            if fresh || format == 1 {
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
    swap_with(settings, work, || Ok(()))
}

/// Calls `step` after each change on disk, so that a test can stop there like a crash does.
fn swap_with(
    settings: &Path,
    work: &Path,
    mut step: impl FnMut() -> io::Result<()>,
) -> io::Result<()> {
    let old = work.join("old");
    let next = work.join("new");
    fs::create_dir(&old)?;
    for item in names(settings)? {
        fs::rename(settings.join(&item), old.join(item))?;
        step()?;
    }
    fs::write(work.join("installing"), [])?;
    step()?;
    for item in names(&next)? {
        fs::rename(next.join(&item), settings.join(item))?;
        step()?;
    }
    fs::rename(work.join("installing"), work.join("committed"))?;
    step()?;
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
        // Three files move away, a mark, three move in, and another mark.
        for stop in 1..=8 {
            test(|p| {
                let work = p.join("upgrade");
                let new = work.join("new");
                fs::create_dir_all(&new).unwrap();
                for name in ["a", "b", "c"] {
                    fs::write(p.join(name), "before").unwrap();
                    fs::write(new.join(name), "after").unwrap();
                }
                let mut done = 0;
                let crash = swap_with(p, &work, || {
                    done += 1;
                    if done == stop {
                        return Err(io::Error::other("crash"));
                    }
                    Ok(())
                });
                assert!(crash.is_err(), "there are fewer than {stop} steps");
                recover(p, &work).unwrap();
                let expected = if stop == 8 { "after" } else { "before" };
                for name in ["a", "b", "c"] {
                    let text = fs::read_to_string(p.join(name)).unwrap();
                    assert_eq!(text, expected, "{stop} {name}");
                }
                assert!(!work.exists());
            })
        }
    }

    /// New users have no settings that a step could read.
    #[test]
    fn an_empty_folder_needs_no_steps() {
        test(|p| {
            let steps: &[Step] = &[|p| fs::read(p.join("layout.bin")).map(|_| ())];
            // The log is there before the settings.
            fs::create_dir(p.join("log")).unwrap();
            assert_eq!(run(p, steps).unwrap(), Found::Fresh);
            assert_eq!(fs::read_to_string(p.join(FORMAT_FILE)).unwrap(), "2");
            assert_eq!(run(p, steps).unwrap(), Found::Current);
        });
    }

    #[cfg(windows)]
    #[test]
    fn a_file_in_use_keeps_all_old_settings() {
        use std::os::windows::fs::OpenOptionsExt;

        test(|p| {
            let (settings, from) = (p.join("settings"), p.join("from"));
            for (folder, text) in [(&settings, "before"), (&from, "after")] {
                fs::create_dir(folder).unwrap();
                for name in ["a", "b", "c"] {
                    fs::write(folder.join(name), text).unwrap();
                }
            }
            let work = settings.join("upgrade");
            let mut held = fs::OpenOptions::new();
            let held = held.read(true).share_mode(0).open(settings.join("b"));
            assert!(replace(&settings, &from, &work).is_err());
            drop(held.unwrap());
            for name in ["a", "b", "c"] {
                let text = fs::read_to_string(settings.join(name)).unwrap();
                assert_eq!(text, "before", "{name}");
            }
            replace(&settings, &from, &work).unwrap();
            assert_eq!(fs::read_to_string(settings.join("b")).unwrap(), "after");
        });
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
