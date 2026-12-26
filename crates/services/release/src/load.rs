use super::{Fault, Offer, find::CURL};
use margo_platform::telemetry;
use sha2::{Digest, Sha256};
use std::{
    fmt::Write as _,
    fs::{self, File, OpenOptions},
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Child, Stdio},
    sync::mpsc::{self, Receiver, TryRecvError},
};

pub struct Load {
    child: Option<Child>,
    check: Option<Receiver<Result<String, Fault>>>,
    offer: Offer,
    part: PathBuf,
    file: PathBuf,
    done: bool,
}

impl Load {
    pub fn start(offer: &Offer, folder: &Path) -> Result<Self, Fault> {
        if offer.size == 0 || offer.size > 419_430_400 || !super::file_component(&offer.name) {
            return Err(Fault::Damaged);
        }
        fs::create_dir_all(folder).map_err(|_| Fault::ReadOnly)?;
        let file = folder.join(&offer.name);
        let part = folder.join(format!("{}.part", offer.name));
        let out = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&part)
            .map_err(|_| Fault::ReadOnly)?;
        let mut args = CURL.to_vec();
        args.extend([
            "--speed-limit",
            "1024",
            "--speed-time",
            "30",
            "--max-filesize",
            "419430400",
            "--",
            &offer.url,
        ]);
        let child = telemetry::command("curl.exe").and_then(|mut cmd| {
            cmd.args(args)
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .stdout(out)
                .spawn()
        });
        let Ok(child) = child else {
            let _ = fs::remove_file(&part);
            return Err(Fault::Unreachable);
        };
        margo_log::info("updates", "Started downloading an update");
        Ok(Self {
            child: Some(child),
            check: None,
            offer: offer.clone(),
            part,
            file,
            done: false,
        })
    }

    pub fn progress(&self) -> f32 {
        let size = fs::metadata(&self.part).map_or(0, |m| m.len());
        (size as f32 / self.offer.size as f32).min(1.)
    }

    pub fn poll(&mut self) -> Option<Result<PathBuf, Fault>> {
        if self.done {
            return None;
        }
        let result = self.work()?;
        self.done = true;
        Some(result.and_then(|sum| {
            let stamp = self.file.with_extension("verified");
            super::install::write(&stamp, &sum).map_err(|_| Fault::ReadOnly)?;
            fs::rename(&self.part, &self.file).map_err(|_| Fault::ReadOnly)?;
            margo_log::info("updates", "Finished checking the download");
            Ok(self.file.clone())
        }))
    }

    fn work(&mut self) -> Option<Result<String, Fault>> {
        if let Some(check) = &self.check {
            return match check.try_recv() {
                Ok(result) => Some(result),
                Err(TryRecvError::Disconnected) => Some(Err(Fault::Damaged)),
                Err(TryRecvError::Empty) => None,
            };
        }
        let successful = match self.child.as_mut()?.try_wait() {
            Ok(Some(status)) => status.success(),
            Ok(None) => return None,
            Err(_) => return Some(Err(Fault::Unreachable)),
        };
        self.child = None;
        if !successful {
            return Some(Err(Fault::Unreachable));
        }
        let Ok(file) = File::open(&self.part) else {
            return Some(Err(Fault::Damaged));
        };
        if file.metadata().map_or(0, |m| m.len()) != self.offer.size {
            return Some(Err(Fault::Damaged));
        }
        let (send, receive) = mpsc::channel();
        let offer = self.offer.clone();
        std::thread::spawn(move || {
            let mut args = CURL.to_vec();
            args.extend([
                "--max-time",
                "15",
                "--max-filesize",
                "65536",
                "--",
                &offer.sums,
            ]);
            let result = telemetry::run("curl.exe", &args)
                .ok_or(Fault::Unreachable)
                .and_then(|sums| verify(&sums, &offer.name, file).ok_or(Fault::Damaged));
            let _ = send.send(result);
        });
        self.check = Some(receive);
        None
    }
}

impl Drop for Load {
    fn drop(&mut self) {
        if let Some(child) = &mut self.child {
            let _ = child.kill();
            let _ = child.wait();
        }
        let _ = fs::remove_file(&self.part);
    }
}

#[cfg(test)]
fn matches(sums: &str, name: &str, file: &Path) -> bool {
    File::open(file).is_ok_and(|file| verify(sums, name, file).is_some())
}

pub(crate) fn digest(mut file: File) -> io::Result<String> {
    let mut hash = Sha256::new();
    let mut part = vec![0; 64 * 1024];
    loop {
        let size = file.read(&mut part)?;
        if size == 0 {
            break;
        }
        hash.update(&part[..size]);
    }
    let mut sum = String::new();
    for byte in hash.finalize() {
        let _ = write!(sum, "{byte:02x}");
    }
    Ok(sum)
}

fn verify(sums: &str, name: &str, file: File) -> Option<String> {
    let sum = sums.lines().find_map(|line| {
        let (sum, asset) = line.split_once(' ')?;
        (asset.trim_start().trim_start_matches('*') == name && sum.len() == 64).then_some(sum)
    })?;
    digest(file)
        .ok()
        .filter(|actual| actual.eq_ignore_ascii_case(sum))
}

pub(crate) fn verified(path: &Path) -> bool {
    let Some(sum) = super::install::read::<String>(&path.with_extension("verified")) else {
        return false;
    };
    File::open(path)
        .and_then(digest)
        .is_ok_and(|actual| actual == sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum_has_to_name_and_match_the_asset() {
        let folder = crate::tests::Place::new();
        let file = folder.0.join("asset");
        fs::write(&file, "abc").unwrap();
        let sum = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(matches(&format!("{sum}  asset\n"), "asset", &file));
        assert!(matches(&format!("{sum} *asset\r\n"), "asset", &file));
        assert!(!matches(&format!("{sum}  other\n"), "asset", &file));
        fs::write(&file, "abd").unwrap();
        assert!(!matches(&format!("{sum}  asset\n"), "asset", &file));
    }
}
