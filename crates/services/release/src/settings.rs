use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Copy {
    pub name: String,
    pub version: String,
    pub time: i64,
    pub nightly: bool,
}

pub fn keep(settings: &Path, version: &str, nightly: bool) -> io::Result<Copy> {
    keep_inner(settings, version, nightly, None)
}

pub(crate) fn keep_before_restore(
    settings: &Path,
    version: &str,
    restore: &str,
) -> io::Result<Copy> {
    if !copies(settings).iter().any(|copy| copy.name == restore) {
        return Err(io::Error::new(io::ErrorKind::NotFound, "settings copy"));
    }
    keep_inner(settings, version, false, Some(restore))
}

fn keep_inner(
    settings: &Path,
    version: &str,
    nightly: bool,
    keep: Option<&str>,
) -> io::Result<Copy> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?;
    let parent = settings.join("backups");
    fs::create_dir_all(&parent)?;
    let name = format!("{}-{}", now.as_nanos(), std::process::id());
    let copy = Copy {
        name,
        version: version.into(),
        time: now.as_secs().cast_signed(),
        nightly,
    };
    let folder = parent.join(&copy.name);
    fs::create_dir(&folder)?;
    let result = margo_upgrade::snapshot(settings, &folder).and_then(|()| {
        let bytes = serde_json::to_vec(&copy)?;
        fs::write(folder.join("copy.json.tmp"), bytes)?;
        fs::rename(folder.join("copy.json.tmp"), folder.join("copy.json"))
    });
    if let Err(e) = result {
        let _ = fs::remove_dir_all(folder);
        return Err(e);
    }
    prune(settings, &copy, keep);
    Ok(copy)
}

fn prune(settings: &Path, new: &Copy, keep: Option<&str>) {
    let (nightly, usual) = copies(settings).into_iter().partition(|c| c.nightly);
    for (mut list, most) in [(usual, 2), (nightly, 1)] as [(Vec<Copy>, usize); 2] {
        // Older copies look newer when the clock was ahead, so these two go first by name.
        list.sort_by_key(|c| c.name != new.name && keep != Some(&c.name));
        for old in list.into_iter().skip(most) {
            let _ = fs::remove_dir_all(settings.join("backups").join(old.name));
        }
    }
}

pub fn copies(settings: &Path) -> Vec<Copy> {
    let mut list: Vec<_> = fs::read_dir(settings.join("backups"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            if !entry.file_type().ok()?.is_dir() {
                return None;
            }
            let copy: Copy =
                serde_json::from_slice(&fs::read(entry.path().join("copy.json")).ok()?).ok()?;
            (super::file_component(&copy.name) && entry.file_name() == copy.name.as_str())
                .then_some(copy)
        })
        .collect();
    list.sort_unstable_by(|a, b| b.time.cmp(&a.time).then_with(|| b.name.cmp(&a.name)));
    list
}

pub fn restore(settings: &Path, name: &str) -> io::Result<()> {
    if !copies(settings).iter().any(|copy| copy.name == name) {
        return Err(io::Error::new(io::ErrorKind::NotFound, "settings copy"));
    }
    margo_upgrade::replace(
        settings,
        &settings.join("backups").join(name),
        &settings.join("upgrade"),
    )
}

pub(crate) fn clear_nightly(settings: &Path) {
    for copy in copies(settings).into_iter().filter(|c| c.nightly) {
        let _ = fs::remove_dir_all(settings.join("backups").join(copy.name));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Place;

    #[test]
    fn restores_settings_and_preserves_history_and_credentials() {
        let place = Place::new();
        let p = &place.0;
        fs::write(p.join("layout.bin"), "before").unwrap();
        fs::create_dir(p.join("music-login")).unwrap();
        fs::write(p.join("music-login/session"), "private").unwrap();
        fs::write(p.join("music-stats.json"), "old").unwrap();
        let copy = keep(p, "0.1.0", false).unwrap();
        assert!(
            !p.join("backups")
                .join(&copy.name)
                .join("music-login")
                .exists()
        );
        fs::write(p.join("layout.bin"), "after").unwrap();
        fs::write(p.join("music-stats.json"), "new").unwrap();
        restore(p, &copy.name).unwrap();
        assert_eq!(fs::read_to_string(p.join("layout.bin")).unwrap(), "before");
        assert_eq!(
            fs::read_to_string(p.join("music-stats.json")).unwrap(),
            "new"
        );
        assert!(restore(p, "../backups").is_err());
    }

    /// Windows lets nobody read a locked file, and one that moves away locks nothing.
    #[test]
    fn copies_and_restores_beside_the_lock() {
        use margo_platform::instance;

        let place = Place::new();
        let p = &place.0;
        fs::write(p.join("layout.bin"), "before").unwrap();
        let _turn = instance::take(p, std::time::Duration::ZERO).unwrap();
        let copy = keep(p, "0.1.0", false).unwrap();
        fs::write(p.join("layout.bin"), "after").unwrap();
        restore(p, &copy.name).unwrap();
        assert_eq!(fs::read_to_string(p.join("layout.bin")).unwrap(), "before");
        assert!(instance::take(p, std::time::Duration::ZERO).is_none());
    }

    #[test]
    fn keeps_two_copies_and_the_one_from_before_nightly() {
        let place = Place::new();
        keep(&place.0, "0.1.0", true).unwrap();
        for v in ["0.2.0", "0.3.0", "0.4.0"] {
            keep(&place.0, v, false).unwrap();
        }
        assert_eq!(
            copies(&place.0)
                .into_iter()
                .map(|c| c.version)
                .collect::<Vec<_>>(),
            ["0.4.0", "0.3.0", "0.1.0"]
        );
    }

    #[test]
    fn a_new_copy_stays_when_the_clock_was_ahead_before() {
        let place = Place::new();
        for nightly in [false, true] {
            for v in ["0.1.0", "0.2.0"] {
                let mut copy = keep(&place.0, v, nightly).unwrap();
                copy.time += 86_400;
                let file = place.0.join("backups").join(&copy.name).join("copy.json");
                fs::write(file, serde_json::to_vec(&copy).unwrap()).unwrap();
            }
            let new = keep(&place.0, "0.3.0", nightly).unwrap();
            let left = copies(&place.0);
            assert!(left.iter().any(|c| c.name == new.name), "{nightly}");
            let most = if nightly { 1 } else { 2 };
            assert_eq!(left.iter().filter(|c| c.nightly == nightly).count(), most);
        }
    }
}
