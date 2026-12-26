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
