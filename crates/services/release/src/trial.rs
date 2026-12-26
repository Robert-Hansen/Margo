use super::{
    install::{self, DIR},
    settings,
};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::Path,
    thread,
    time::{Duration, Instant},
};

pub(crate) const FILE: &str = "trial.json";
pub(crate) const PREVIOUS: &str = "previous";

#[derive(Serialize, Deserialize)]
pub struct Trial {
    pub from: String,
    pub to: String,
    pub crashes: u8,
    pub(crate) installing: bool,
    installer: bool,
    copy: String,
}

fn path(settings: &Path) -> std::path::PathBuf {
    settings.join(DIR).join(FILE)
}

pub(crate) fn save(settings: &Path, trial: &Trial) -> io::Result<()> {
    install::write(&path(settings), trial)
}

pub fn running(settings: &Path) -> bool {
    path(settings).is_file()
}

pub(crate) fn prepare(
    settings: &Path,
    programs: &Path,
    version: margo_version::Version,
    installer: bool,
) -> io::Result<Trial> {
    let previous = settings.join(DIR).join(PREVIOUS);
    if previous.exists() {
        fs::remove_dir_all(&previous)?;
    }
    fs::create_dir(&previous)?;
    let result = (|| {
        for name in install::program_names(installer) {
            fs::copy(programs.join(name), previous.join(name))?;
        }
        let from = margo_version::current().to_string();
        let copy = settings::keep(settings, &from, false)?;
        let trial = Trial {
            from,
            to: version.to_string(),
            crashes: 0,
            installing: true,
            installer,
            copy: copy.name,
        };
        save(settings, &trial)?;
        Ok(trial)
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(previous);
    }
    result
}

pub fn works(program: &Path, settings: &Path) -> bool {
    let Ok(mut child) = install::command(program)
        .arg("--check-update")
        .arg(settings)
        .spawn()
    else {
        return false;
    };
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) if start.elapsed() < Duration::from_secs(30) => {
                thread::sleep(Duration::from_millis(60))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
        }
    }
}

pub(crate) fn rollback(settings: &Path, program: &Path, trial: &Trial) -> io::Result<()> {
    let dir = settings.join(DIR);
    let programs = program.parent().ok_or(io::ErrorKind::InvalidInput)?;
    install::replace(
        programs,
        &dir.join(PREVIOUS),
        install::program_names(trial.installer),
    )?;
    settings::restore(settings, &trial.copy)?;
    install::note(&dir, &trial.to, Some(super::Fault::TakenBack));
    finish(settings);
    Ok(())
}

/// At launch, pick up a rollback interrupted by a shutdown.
pub fn interrupted(settings: &Path, program: &Path) -> bool {
    let Some(_lock) = install::locked(&settings.join(DIR)) else {
        return false;
    };
    install::read::<Trial>(&path(settings)).is_some_and(|trial| {
        (trial.installing || trial.crashes >= 2) && take_back(settings, program, &trial)
    })
}

pub fn crashed(settings: &Path, program: &Path) -> bool {
    let Some(_lock) = install::locked(&settings.join(DIR)) else {
        return false;
    };
    let Some(mut trial) = install::read::<Trial>(&path(settings)) else {
        return false;
    };
    trial.crashes = trial.crashes.saturating_add(1);
    if save(settings, &trial).is_err() {
        return false;
    }
    trial.crashes >= 2 && take_back(settings, program, &trial)
}

fn take_back(settings: &Path, program: &Path, trial: &Trial) -> bool {
    if rollback(settings, program, trial).is_ok() {
        margo_log::warning(
            "updates",
            "The update failed its trial. Restored the previous version",
        );
        true
    } else {
        margo_log::error("updates", "Could not put back the previous version");
        false
    }
}

fn finish(settings: &Path) {
    if fs::remove_file(path(settings)).is_ok() {
        let _ = fs::remove_dir_all(settings.join(DIR).join(PREVIOUS));
    }
}

pub fn healthy(settings: &Path) {
    let Some(_lock) = install::locked(&settings.join(DIR)) else {
        return;
    };
    let Some(trial) = install::read::<Trial>(&path(settings)) else {
        return;
    };
    if trial.installing || trial.crashes >= 2 {
        return;
    }
    if trial
        .to
        .parse::<margo_version::Version>()
        .is_ok_and(|version| !version.is_nightly())
    {
        settings::clear_nightly(settings);
    }
    finish(settings);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Fault,
        install::{carry_out_with, program_names, take_outcome, tests::archive},
        tests::Place,
    };
    use std::path::PathBuf;

    /// Margo right after an update that works. Its settings have changed since.
    fn updated(place: &Place) -> (PathBuf, PathBuf) {
        let (settings, app) = archive(&place.0, program_names(false));
        fs::write(settings.join("layout.bin"), "before").unwrap();
        assert_eq!(carry_out_with(&settings, &app, |_, _| true), Some(Ok(())));
        fs::write(settings.join("layout.bin"), "after").unwrap();
        (settings, app)
    }

    fn change(settings: &Path, edit: impl Fn(&mut Trial)) {
        let mut trial = install::read(&path(settings)).unwrap();
        edit(&mut trial);
        save(settings, &trial).unwrap();
    }

    /// Both programs and the settings.
    fn state(settings: &Path, app: &Path) -> Vec<String> {
        let programs = program_names(false).iter().map(|n| app.with_file_name(n));
        programs
            .chain([settings.join("layout.bin")])
            .map(|file| fs::read_to_string(file).unwrap())
            .collect()
    }

    #[test]
    fn crashes_after_the_trial_take_nothing_back() {
        let place = Place::new();
        let (settings, app) = updated(&place);
        assert!(running(&settings));
        healthy(&settings);
        assert!(!running(&settings));
        assert!(!settings.join(DIR).join(PREVIOUS).exists());
        for _ in 0..3 {
            assert!(!crashed(&settings, &app));
        }
        assert_eq!(state(&settings, &app), ["new", "new", "after"]);
    }

    #[test]
    fn a_trial_that_failed_is_not_healthy() {
        for (installing, crashes) in [(true, 0), (false, 2)] {
            let place = Place::new();
            let (settings, app) = updated(&place);
            change(&settings, |trial| {
                (trial.installing, trial.crashes) = (installing, crashes);
            });
            healthy(&settings);
            // What is needed to go back is still there.
            assert!(interrupted(&settings, &app), "{installing} {crashes}");
            assert_eq!(state(&settings, &app), ["old", "old", "before"]);
        }
    }

    #[test]
    fn the_copy_from_before_nightly_stays_until_a_stable_version_works() {
        for (to, stays) in [("0.3.0-nightly.202612250300", true), ("0.2.0", false)] {
            let place = Place::new();
            let (settings, _) = updated(&place);
            settings::keep(&settings, "0.1.0", true).unwrap();
            change(&settings, |trial| trial.to = to.into());
            healthy(&settings);
            let kept = settings::copies(&settings).iter().any(|copy| copy.nightly);
            assert_eq!(kept, stays, "{to}");
        }
    }

    #[test]
    fn an_interrupted_install_is_taken_back_at_the_next_start() {
        let place = Place::new();
        let (settings, app) = archive(&place.0, program_names(false));
        fs::write(settings.join("layout.bin"), "before").unwrap();
        let programs = app.parent().unwrap();
        prepare(&settings, programs, "0.2.0".parse().unwrap(), false).unwrap();
        // The computer went off after the first of the two programs.
        fs::write(&app, "new").unwrap();
        fs::write(settings.join("layout.bin"), "after").unwrap();
        assert!(interrupted(&settings, &app));
        assert_eq!(state(&settings, &app), ["old", "old", "before"]);
        let outcome = take_outcome(&settings).unwrap();
        assert_eq!(outcome.fault, Some(Fault::TakenBack));
        assert_eq!(outcome.version, "0.2.0");
        assert!(!interrupted(&settings, &app), "it is done");
    }

    #[test]
    fn one_crash_does_not_end_the_trial() {
        let place = Place::new();
        let (settings, app) = updated(&place);
        assert!(!crashed(&settings, &app));
        assert!(!interrupted(&settings, &app));
        assert_eq!(state(&settings, &app), ["new", "new", "after"]);
        assert!(running(&settings));
    }
}
