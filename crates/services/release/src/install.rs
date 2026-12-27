use super::{Fault, Kind, file_component, file_name, settings, trial};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    fs::{self, File, OpenOptions},
    io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub const DIR: &str = "update";
/// Settings from a backup that wait in `DIR` for the restart.
pub const INCOMING: &str = "incoming";
const ORDER: &str = "order.json";
const OUTCOME: &str = "outcome.json";
const LOCK: &str = "lock";

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Order {
    pub file: Option<PathBuf>,
    pub installer: bool,
    pub version: String,
    pub restore: Option<String>,
    /// Swap in the settings of `INCOMING`.
    #[serde(default)]
    pub prepared: bool,
}

pub(crate) fn read<T: DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

pub(crate) fn write<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    let bytes = serde_json::to_vec(value)?;
    let mut file = File::create(&tmp)?;
    io::Write::write_all(&mut file, &bytes)?;
    file.sync_all()?;
    fs::rename(tmp, path)
}

pub fn order(settings: &Path, order: &Order) -> io::Result<()> {
    let dir = settings.join(DIR);
    fs::create_dir_all(&dir)?;
    let _lock = locked(&dir).ok_or_else(|| io::Error::other("update is busy"))?;
    write(&dir.join(ORDER), order)
}

pub fn waiting(settings: &Path) -> Option<Order> {
    read(&settings.join(DIR).join(ORDER))
}

/// Cancel only work that has not reached the guard.
pub fn cancel(settings: &Path) {
    let dir = settings.join(DIR);
    let Some(_lock) = locked(&dir) else { return };
    clear(&dir);
}

/// Closing the file is not enough on Linux and macOS: a program that starts at that moment
/// holds a copy of it for an instant, and the lock with it.
pub(crate) struct Lock(File);

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

pub(crate) fn locked(dir: &Path) -> Option<Lock> {
    let lock = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(LOCK))
        .ok()?;
    lock.try_lock().ok()?;
    Some(Lock(lock))
}

fn clear(dir: &Path) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name();
        if [LOCK, OUTCOME, trial::FILE, trial::PREVIOUS]
            .iter()
            .any(|keep| name == *keep)
        {
            continue;
        }
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            let _ = fs::remove_dir_all(entry.path());
        } else {
            let _ = fs::remove_file(entry.path());
        }
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Outcome {
    pub version: String,
    pub fault: Option<Fault>,
    pub restored_settings: bool,
    /// The settings came from a backup, and not from an automatic copy.
    #[serde(default)]
    pub replaced: bool,
    /// The automatic copy that was made just before.
    #[serde(default)]
    pub copy: Option<String>,
}

pub(crate) fn take_outcome(settings: &Path) -> Option<Outcome> {
    let path = settings.join(DIR).join(OUTCOME);
    let result = read(&path)?;
    fs::remove_file(path).ok()?;
    Some(result)
}

pub fn outcome(settings: &Path) -> Option<(String, bool)> {
    take_outcome(settings).map(|result| (result.version, result.fault.is_none()))
}

pub(crate) fn note(dir: &Path, version: &str, fault: Option<Fault>) {
    let result = Outcome {
        version: version.into(),
        fault,
        restored_settings: false,
        replaced: false,
        copy: None,
    };
    tell(dir, &result)
}

fn tell(dir: &Path, result: &Outcome) {
    if write(&dir.join(OUTCOME), result).is_err() {
        margo_log::warning("updates", "Could not save the update result");
    }
}

pub fn writable(folder: &Path) -> bool {
    let probe = folder.join(format!(".margo-update-{}", std::process::id()));
    let Ok(file) = OpenOptions::new().create_new(true).write(true).open(&probe) else {
        return false;
    };
    drop(file);
    fs::remove_file(probe).is_ok()
}

/// The lock spans the check, installation and the decision to keep the new version.
pub fn carry_out(settings: &Path, program: &Path) -> Option<Result<(), Fault>> {
    carry_out_with(settings, program, trial::works)
}

pub(crate) fn carry_out_with(
    settings: &Path,
    program: &Path,
    works: impl Fn(&Path, &Path) -> bool,
) -> Option<Result<(), Fault>> {
    let dir = settings.join(DIR);
    let _lock = locked(&dir)?;
    let ready = dir.join(ORDER);
    let order: Option<Order> = read(&ready);
    if ready.exists() && fs::remove_file(ready).is_err() {
        return Some(Err(Fault::ReadOnly));
    }
    let Some(order) = order else {
        clear(&dir);
        return None;
    };
    if order.file.is_none() {
        let result = change_settings(settings, &dir, &order);
        tell(
            &dir,
            &Outcome {
                version: order.version,
                fault: result.as_ref().err().map(|_| Fault::NotInstalled),
                restored_settings: true,
                replaced: order.prepared,
                copy: result.as_ref().ok().cloned(),
            },
        );
        clear(&dir);
        return Some(match result {
            Ok(_) => {
                margo_log::info("updates", "Changed the settings");
                Ok(())
            }
            Err(e) => {
                margo_log::error("updates", format!("Could not change the settings: {e}"));
                Err(Fault::NotInstalled)
            }
        });
    }
    let result = install(settings, program, &dir, &order, works);
    note(&dir, &order.version, result.err());
    clear(&dir);
    match result {
        Ok(()) => margo_log::info("updates", "Installed the requested update"),
        Err(fault) => margo_log::error(
            "updates",
            format!("Could not install the requested update: {fault:?}"),
        ),
    }
    Some(result)
}

/// Puts an automatic copy or a backup in place, and gives the name of the copy that was made
/// of the settings before. Without that copy nothing changes.
fn change_settings(settings: &Path, dir: &Path, order: &Order) -> io::Result<String> {
    let now = margo_version::current().to_string();
    if order.prepared {
        let incoming = dir.join(INCOMING);
        if !incoming.is_dir() {
            return Err(io::ErrorKind::NotFound.into());
        }
        let copy = settings::keep(settings, &now, false)?;
        margo_upgrade::replace(settings, &incoming, &settings.join("upgrade"))?;
        return Ok(copy.name);
    }
    let name = order.restore.as_deref().ok_or(io::ErrorKind::NotFound)?;
    let copy = settings::keep_before_restore(settings, &now, name)?;
    settings::restore(settings, name)?;
    Ok(copy.name)
}

fn install(
    settings: &Path,
    program: &Path,
    dir: &Path,
    order: &Order,
    works: impl Fn(&Path, &Path) -> bool,
) -> Result<(), Fault> {
    let folder = program.parent().ok_or(Fault::NotInstalled)?;
    let file = order.file.as_ref().ok_or(Fault::NotInstalled)?;
    let version = order
        .version
        .parse::<margo_version::Version>()
        .map_err(|()| Fault::Damaged)?;
    let kind = if order.installer {
        Kind::Installer
    } else {
        Kind::Folder
    };
    let name = file
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| file_component(n))
        .ok_or(Fault::Damaged)?;
    if file != &dir.join(name)
        || Some(name) != file_name(kind)
        || !fs::symlink_metadata(file).is_ok_and(|m| m.is_file())
        || !super::load::verified(file)
        || (order.installer && super::kind(program, true) != Kind::Installer)
    {
        return Err(Fault::Damaged);
    }
    if !writable(folder) || trial::running(settings) {
        return Err(Fault::ReadOnly);
    }
    let prepared = dir.join("new");
    let names = program_names(order.installer);
    if !order.installer {
        extract(file, &prepared, names, folder).map_err(|_| Fault::NotInstalled)?;
    }
    let mut pending = trial::prepare(settings, folder, version, order.installer)
        .map_err(|_| Fault::NotInstalled)?;
    let result = if order.installer {
        command(file)
            .arg("--quiet")
            .arg("--update-from")
            .arg(program)
            .status()
            .is_ok_and(|status| status.success())
    } else {
        replace(folder, &prepared, names).is_ok()
    };
    if !result
        || order
            .restore
            .as_ref()
            .is_some_and(|name| settings::restore(settings, name).is_err())
        || !works(program, settings)
    {
        return match trial::rollback(settings, program, &pending) {
            Ok(()) if result => Err(Fault::TakenBack),
            _ => Err(Fault::NotInstalled),
        };
    }
    pending.installing = false;
    if trial::save(settings, &pending).is_err() {
        let _ = trial::rollback(settings, program, &pending);
        return Err(Fault::NotInstalled);
    }
    Ok(())
}

pub(crate) fn command(file: &Path) -> Command {
    let mut cmd = Command::new(file);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

fn extract(archive: &Path, folder: &Path, names: &[&str], programs: &Path) -> io::Result<()> {
    fs::create_dir(folder)?;
    for name in names {
        let path = folder.join(name);
        let out = File::create(&path)?;
        let exit = margo_platform::telemetry::command("tar.exe")?
            .args(["-xOf"])
            .arg(archive)
            .args(["--", name])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .stdout(out)
            .status()?;
        if !exit.success() || fs::metadata(&path)?.len() == 0 {
            return Err(io::Error::other("archive is missing a program"));
        }
        fs::set_permissions(path, fs::metadata(programs.join(name))?.permissions())?;
    }
    Ok(())
}

pub(crate) fn program_names(installer: bool) -> &'static [&'static str] {
    if installer && cfg!(windows) {
        &["margo.exe", "margo-player.exe", "uninstall.exe"]
    } else if cfg!(windows) {
        &["margo.exe", "margo-player.exe"]
    } else {
        &["margo", "margo-player"]
    }
}

/// Stage each file on the destination volume before replacing any program.
pub(crate) fn replace(folder: &Path, source: &Path, names: &[&str]) -> io::Result<()> {
    let mut files = Vec::new();
    for name in names {
        let path = folder.join(name);
        let staged = path.with_extension("margo-new");
        let old = (0..100)
            .map(|i| path.with_extension(format!("old{i}")))
            .find(|f| !f.exists())
            .ok_or_else(|| io::Error::other("too many old programs"))?;
        files.push((path, staged, old));
    }
    let mut changed = 0;
    let result = (|| {
        for (path, staged, _) in &files {
            fs::copy(
                source.join(path.file_name().ok_or(io::ErrorKind::InvalidInput)?),
                staged,
            )?;
        }
        for (path, staged, old) in &files {
            if path.exists() {
                fs::rename(path, old)?;
            }
            changed += 1;
            fs::rename(staged, path)?;
        }
        Ok(())
    })();
    for (i, (path, staged, old)) in files.into_iter().enumerate() {
        let _ = fs::remove_file(staged);
        if result.is_err() && i < changed {
            let _ = fs::remove_file(&path);
            if old.exists() {
                fs::rename(old, path)?;
            }
        } else if result.is_ok() {
            let _ = fs::remove_file(old);
        }
    }
    result
}

pub fn clean_programs(program: &Path) {
    if let Some(folder) = program.parent() {
        for name in program_names(cfg!(windows)) {
            let path = folder.join(name);
            for i in 0..100 {
                let old = path.with_extension(format!("old{i}"));
                if old.exists() {
                    let _ = fs::remove_file(old);
                }
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::tests::Place;

    /// Settings with a checked download that waits, and the program it replaces.
    pub(crate) fn archive(place: &Path, names: &[&str]) -> (PathBuf, PathBuf) {
        let programs = place.join("programs");
        let settings = place.join("settings");
        let dir = settings.join(DIR);
        let source = place.join("source");
        fs::create_dir_all(&dir).unwrap();
        fs::create_dir(&programs).unwrap();
        fs::create_dir(&source).unwrap();
        for name in program_names(false) {
            fs::write(programs.join(name), "old").unwrap();
        }
        for name in names {
            fs::write(source.join(name), "new").unwrap();
        }
        let file = dir.join(file_name(Kind::Folder).unwrap());
        assert!(
            margo_platform::telemetry::command("tar.exe")
                .unwrap()
                .args(["-cf"])
                .arg(&file)
                .arg("-C")
                .arg(source)
                .args(names)
                .status()
                .unwrap()
                .success()
        );
        let digest = super::super::load::digest(File::open(&file).unwrap()).unwrap();
        write(&file.with_extension("verified"), &digest).unwrap();
        order(
            &settings,
            &Order {
                file: Some(file),
                installer: false,
                version: "0.2.0".into(),
                restore: None,
                prepared: false,
            },
        )
        .unwrap();
        (settings, programs.join(program_names(false)[0]))
    }

    #[test]
    fn a_copy_of_the_file_does_not_keep_the_lock() {
        let place = Place::new();
        let lock = locked(&place.0).unwrap();
        let copy = lock.0.try_clone().unwrap();
        assert!(locked(&place.0).is_none());
        drop(lock);
        assert!(locked(&place.0).is_some());
        drop(copy);
    }

    #[test]
    fn both_programs_are_replaced_or_none() {
        for complete in [true, false] {
            let place = Place::new();
            let names = program_names(false);
            let (settings, app) = archive(&place.0, if complete { names } else { &names[..1] });
            let expected = if complete {
                Ok(())
            } else {
                Err(Fault::NotInstalled)
            };
            assert_eq!(carry_out_with(&settings, &app, |_, _| true), Some(expected));
            for name in names {
                assert_eq!(
                    fs::read_to_string(app.with_file_name(name)).unwrap(),
                    if complete { "new" } else { "old" }
                );
            }
            assert_eq!(carry_out_with(&settings, &app, |_, _| true), None);
            assert_eq!(outcome(&settings), Some(("0.2.0".into(), complete)));
            assert_eq!(outcome(&settings), None);
        }
    }

    #[test]
    fn failed_probe_or_repeated_crash_takes_back_the_update() {
        for mut works in [false, true] {
            let place = Place::new();
            let (settings, app) = archive(&place.0, program_names(false));
            fs::write(settings.join("layout.bin"), "before").unwrap();
            let result = carry_out_with(&settings, &app, |_, _| works);
            if works {
                assert_eq!(result, Some(Ok(())));
                fs::write(settings.join("layout.bin"), "after").unwrap();
                assert!(!trial::crashed(&settings, &app));
                assert!(trial::crashed(&settings, &app));
                works = false;
            } else {
                assert_eq!(result, Some(Err(Fault::TakenBack)));
            }
            assert!(!works && !trial::crashed(&settings, &app));
            assert_eq!(fs::read_to_string(app).unwrap(), "old");
            assert_eq!(
                fs::read_to_string(settings.join("layout.bin")).unwrap(),
                "before"
            );
        }
    }

    fn settings_order(restore: Option<String>) -> Order {
        Order {
            file: None,
            installer: false,
            version: "0.1.0".into(),
            prepared: restore.is_none(),
            restore,
        }
    }

    fn layout(settings: &Path) -> String {
        fs::read_to_string(settings.join("layout.bin")).unwrap()
    }

    /// Settings with a backup that waits, and the program.
    fn incoming(place: &Place) -> (PathBuf, PathBuf) {
        let settings = place.0.join("settings");
        let folder = settings.join(DIR).join(INCOMING);
        fs::create_dir_all(&folder).unwrap();
        fs::write(settings.join("layout.bin"), "before").unwrap();
        fs::write(folder.join("layout.bin"), "from the file").unwrap();
        (settings, place.0.join("margo"))
    }

    #[test]
    fn a_backup_swaps_in_and_can_go_back() {
        let place = Place::new();
        let (settings, app) = incoming(&place);
        for _ in 0..2 {
            settings::keep(&settings, "0.1.0", false).unwrap();
        }
        order(&settings, &settings_order(None)).unwrap();
        assert_eq!(carry_out(&settings, &app), Some(Ok(())));
        assert_eq!(layout(&settings), "from the file");
        assert!(!settings.join(DIR).join(INCOMING).exists());
        assert_eq!(settings::copies(&settings).len(), 2, "one of two");
        let result = take_outcome(&settings).unwrap();
        assert!(result.replaced && result.restored_settings && result.fault.is_none());
        order(&settings, &settings_order(result.copy)).unwrap();
        assert_eq!(carry_out(&settings, &app), Some(Ok(())));
        assert_eq!(layout(&settings), "before");
        assert!(!take_outcome(&settings).unwrap().replaced);
    }

    #[test]
    fn no_copy_no_change() {
        let place = Place::new();
        let (settings, app) = incoming(&place);
        // A file where the folder of the copies should be.
        fs::write(settings.join("backups"), "").unwrap();
        order(&settings, &settings_order(None)).unwrap();
        assert!(carry_out(&settings, &app).unwrap().is_err());
        assert_eq!(layout(&settings), "before");
        let result = take_outcome(&settings).unwrap();
        assert!(result.replaced && result.fault.is_some() && result.copy.is_none());
    }

    /// Lies there with a stamp that fits, but in the wrong place or under the wrong name.
    fn put(order: &mut Order, to: PathBuf) {
        let from = order.file.replace(to.clone()).unwrap();
        let stamp = |file: &Path| file.with_extension("verified");
        fs::copy(&from, &to).unwrap();
        fs::copy(stamp(&from), stamp(&to)).unwrap();
    }

    #[test]
    fn only_the_checked_download_is_installed() {
        type Spoil = fn(&Path, &mut Order);
        let cases: [(&str, Spoil); 5] = [
            ("changed", |_, o| {
                let file = o.file.as_ref().unwrap();
                let mut bytes = fs::read(file).unwrap();
                bytes.push(0);
                fs::write(file, bytes).unwrap();
            }),
            ("never checked", |_, o| {
                fs::remove_file(o.file.as_ref().unwrap().with_extension("verified")).unwrap();
            }),
            ("in another folder", |settings, o| {
                put(o, settings.join(file_name(Kind::Folder).unwrap()));
            }),
            ("under another name", |settings, o| {
                put(o, settings.join(DIR).join("other.zip"));
            }),
            ("an installer for a copy without one", |settings, o| {
                let name = file_name(Kind::Installer).unwrap_or("Margo-Setup.exe");
                put(o, settings.join(DIR).join(name));
                o.installer = true;
            }),
        ];
        for (what, spoil) in cases {
            let place = Place::new();
            let names = program_names(false);
            let (settings, app) = archive(&place.0, names);
            let mut wanted = waiting(&settings).unwrap();
            spoil(&settings, &mut wanted);
            order(&settings, &wanted).unwrap();
            let result = carry_out_with(&settings, &app, |_, _| true);
            assert_eq!(result, Some(Err(Fault::Damaged)), "{what}");
            for name in names {
                let program = fs::read_to_string(app.with_file_name(name)).unwrap();
                assert_eq!(program, "old", "{what}");
            }
            assert!(!trial::running(&settings), "{what}");
        }
    }

    /// Two old programs, and a folder with the new ones.
    fn pair(place: &Path) -> (PathBuf, PathBuf) {
        let (folder, source) = (place.join("programs"), place.join("source"));
        for (folder, text) in [(&folder, "old"), (&source, "new")] {
            fs::create_dir(folder).unwrap();
            for name in program_names(false) {
                fs::write(folder.join(name), text).unwrap();
            }
        }
        (folder, source)
    }

    fn untouched(folder: &Path) {
        let names = program_names(false);
        for name in names {
            assert_eq!(fs::read_to_string(folder.join(name)).unwrap(), "old");
        }
        let left = fs::read_dir(folder).unwrap().count();
        assert_eq!(left, names.len(), "something was left behind");
    }

    #[test]
    fn a_missing_program_changes_nothing() {
        let place = Place::new();
        let (folder, source) = pair(&place.0);
        fs::remove_file(source.join(program_names(false)[1])).unwrap();
        assert!(replace(&folder, &source, program_names(false)).is_err());
        untouched(&folder);
    }

    #[cfg(windows)]
    #[test]
    fn a_program_in_the_way_brings_back_the_first() {
        use std::os::windows::fs::OpenOptionsExt;

        let place = Place::new();
        let (folder, source) = pair(&place.0);
        let second = folder.join(program_names(false)[1]);
        let held = OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&second)
            .unwrap();
        assert!(replace(&folder, &source, program_names(false)).is_err());
        drop(held);
        untouched(&folder);
        replace(&folder, &source, program_names(false)).unwrap();
        assert_eq!(fs::read_to_string(second).unwrap(), "new");
    }
}
