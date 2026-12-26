use super::Fault;
use margo_platform::telemetry;
use margo_version::Version;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Channel {
    #[default]
    Stable,
    Nightly,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Offer {
    pub version: Version,
    pub page: String,
    pub name: String,
    pub url: String,
    pub size: u64,
    pub sums: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Installer,
    Folder,
    Source,
}

pub fn kind(program: &Path, released: bool) -> Kind {
    if !released {
        Kind::Source
    } else if cfg!(windows) && program.with_file_name("uninstall.exe").is_file() {
        Kind::Installer
    } else {
        Kind::Folder
    }
}

/// The file of a release that updates this copy.
pub fn file_name(kind: Kind) -> Option<&'static str> {
    let arm = cfg!(target_arch = "aarch64");
    if !arm && !cfg!(target_arch = "x86_64") {
        return None;
    }
    match kind {
        Kind::Installer if cfg!(windows) => Some(if arm {
            "Margo-Setup-aarch64.exe"
        } else {
            "Margo-Setup.exe"
        }),
        Kind::Folder if cfg!(windows) => Some(if arm {
            "margo-windows-aarch64.zip"
        } else {
            "margo-windows-x86_64.zip"
        }),
        Kind::Folder if cfg!(target_os = "macos") => Some(if arm {
            "margo-macos-aarch64.tar.gz"
        } else {
            "margo-macos-x86_64.tar.gz"
        }),
        Kind::Folder if cfg!(target_os = "linux") && !arm => Some("margo-linux-x86_64.tar.gz"),
        _ => None,
    }
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    browser_download_url: String,
}

fn project(url: &str) -> Option<&str> {
    let path = url.strip_prefix("https://github.com/")?;
    let (owner, rest) = path.split_once('/')?;
    let name = rest.split('/').next()?;
    let valid = |part: &str| {
        !part.is_empty()
            && part != "."
            && part != ".."
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    };
    (valid(owner) && valid(name)).then(|| &path[..owner.len() + 1 + name.len()])
}

impl Release {
    fn offer(self, file: &str, channel: Channel, repository: Option<&str>) -> Option<Offer> {
        let version: Version = self.tag_name.parse().ok()?;
        if self.draft || (channel == Channel::Stable && (version.is_nightly() || self.prerelease)) {
            return None;
        }
        let repo = project(&self.html_url)?;
        let base = format!("https://github.com/{repo}");
        if repository.is_some_and(|r| r.trim_end_matches('/') != base)
            || self.html_url != format!("{base}/releases/tag/{}", self.tag_name)
        {
            return None;
        }
        let find = |name| {
            self.assets.iter().find(|a| {
                a.name == name
                    && a.size > 0
                    && a.browser_download_url
                        == format!("{base}/releases/download/{}/{name}", self.tag_name)
            })
        };
        let app = find(file)?;
        Some(Offer {
            version,
            page: self.html_url,
            name: app.name.clone(),
            url: app.browser_download_url.clone(),
            size: app.size,
            sums: find("SHA256SUMS.txt")?.browser_download_url.clone(),
        })
    }
}

pub fn newest(json: &str, channel: Channel, file: &str) -> Result<Option<Offer>, Fault> {
    select(json, channel, file, None)
}

pub(crate) fn select(
    json: &str,
    channel: Channel,
    file: &str,
    repository: Option<&str>,
) -> Result<Option<Offer>, Fault> {
    let releases: Vec<Release> = serde_json::from_str(json).map_err(|_| Fault::Unreachable)?;
    Ok(releases
        .into_iter()
        .filter_map(|release| release.offer(file, channel, repository))
        .max_by_key(|offer| offer.version))
}

pub const CURL: &[&str] = &[
    "-q",
    "-fsSL",
    "--proto",
    "=https",
    "--max-redirs",
    "3",
    "--globoff",
    "-A",
    "Margo",
];

pub fn ask(repository: &str) -> Result<String, Fault> {
    let name = project(repository).ok_or(Fault::Unreachable)?;
    let url = format!("https://api.github.com/repos/{name}/releases?per_page=30");
    let mut args = CURL.to_vec();
    args.extend(["--max-time", "15", "--max-filesize", "4194304", "--", &url]);
    telemetry::run("curl.exe", &args).ok_or(Fault::Unreachable)
}

#[cfg(test)]
mod tests {
    use super::*;
    const RELEASES: &str = include_str!("fixtures/releases.json");

    #[test]
    fn channels_only_offer_matching_published_assets() {
        let version = |channel, file| {
            newest(RELEASES, channel, file)
                .unwrap()
                .unwrap()
                .version
                .to_string()
        };
        assert_eq!(version(Channel::Stable, "Margo-Setup.exe"), "0.2.1");
        assert_eq!(
            version(Channel::Stable, "margo-linux-x86_64.tar.gz"),
            "0.2.0"
        );
        assert_eq!(
            version(Channel::Nightly, "Margo-Setup.exe"),
            "0.3.0-nightly.202612250300"
        );
    }

    #[test]
    fn bad_responses_and_foreign_assets_are_rejected() {
        let stable = |s| newest(s, Channel::Stable, "Margo-Setup.exe");
        for bad in [
            "",
            "<html>Hotel sign-in</html>",
            r#"{"message":"API rate limit exceeded"}"#,
        ] {
            assert_eq!(stable(bad), Err(Fault::Unreachable));
        }
        assert_eq!(stable("[]"), Ok(None));
        assert_eq!(
            stable(&RELEASES.replace("https://github.com/", "https://example.com/")),
            Ok(None)
        );
    }
}
