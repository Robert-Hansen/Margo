//! Which build this is, and where the project lives.
use std::{fmt, str::FromStr};

/// What a finished version has where a nightly has its date, so that it sorts after them.
const FINISHED: u64 = u64::MAX;

/// Such as `0.2.0` or `0.2.0-nightly.202612250300`. The order of the fields is the order of
/// versions.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Version {
    major: u32,
    minor: u32,
    patch: u32,
    build: u64,
}

impl Version {
    pub fn is_nightly(&self) -> bool {
        self.build != FINISHED
    }
}

impl FromStr for Version {
    type Err = ();

    /// With or without a leading `v`, as in the names of tags.
    fn from_str(text: &str) -> Result<Self, ()> {
        let text = text.strip_prefix('v').unwrap_or(text);
        let (numbers, build) = match text.split_once("-nightly.") {
            Some((numbers, build)) => (numbers, build.parse().map_err(drop)?),
            None => (text, FINISHED),
        };
        let mut parts = numbers.split('.').map(|n| n.parse().map_err(drop));
        let mut next = || parts.next().unwrap_or(Err(()));
        let version = Self {
            major: next()?,
            minor: next()?,
            patch: next()?,
            build,
        };
        parts.next().is_none().then_some(version).ok_or(())
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if self.is_nightly() {
            write!(f, "-nightly.{}", self.build)?;
        }
        Ok(())
    }
}

/// The tag that `release.yml` built from. Builds by hand have none.
fn tag() -> Option<&'static str> {
    option_env!("MARGO_RELEASE").filter(|t| !t.is_empty())
}

pub fn current() -> Version {
    // A tag that is not a version of ours falls back to the version in `Cargo.toml`.
    tag()
        .and_then(|t| t.parse().ok())
        .or_else(|| env!("CARGO_PKG_VERSION").parse().ok())
        .expect("the version in Cargo.toml is one of ours")
}

/// Whether `release.yml` built this from a tag.
pub fn released() -> bool {
    tag().is_some()
}

/// The first 7 characters of the commit, if the build was told.
pub fn commit() -> Option<&'static str> {
    let commit = option_env!("MARGO_COMMIT").filter(|c| !c.is_empty())?;
    Some(commit.get(..7).unwrap_or(commit))
}

/// Such as `https://github.com/owner/name`. None until there is a repository.
pub fn repository() -> Option<&'static str> {
    Some(env!("CARGO_PKG_REPOSITORY")).filter(|r| !r.is_empty())
}

/// How Margo names itself to services: which program asks, and where its makers can be found.
/// Nothing about the person who runs it.
pub fn agent() -> String {
    let home = repository().unwrap_or_default();
    format!("Margo/{} {home}", current())
}

/// The licenses of everything built into Margo. Only a release has them, see `build.rs`.
#[cfg(notices)]
pub const NOTICES: Option<&str> = Some(include_str!(env!("MARGO_NOTICES_FILE")));

#[cfg(not(notices))]
pub const NOTICES: Option<&str> = None;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_program_says_who_it_is_and_nothing_about_the_person() {
        let agent = agent();
        assert!(agent.starts_with("Margo/") && agent.contains(" https://github.com/"));
        assert!(!agent.contains('@'));
    }

    #[test]
    fn a_nightly_comes_before_the_version_it_leads_to() {
        let v = |t: &str| t.parse::<Version>().unwrap();
        assert!(v("0.1.0") < v("0.2.0-nightly.202612240300"));
        assert!(v("0.2.0-nightly.202612240300") < v("v0.2.0-nightly.202612250300"));
        assert!(v("0.2.0-nightly.202612250300") < v("0.2.0"));
        assert!(v("0.9.0") < v("0.10.0"));
    }

    #[test]
    fn reads_only_our_versions() {
        for bad in ["", "v", "1.2", "0.2.0-beta.1", "0.2.0-nightly.", "0.2.0.1"] {
            assert!(bad.parse::<Version>().is_err(), "{bad}");
        }
        let text = "0.2.0-nightly.202612250300";
        assert_eq!(text.parse::<Version>().unwrap().to_string(), text);
    }

    #[test]
    fn knows_this_build() {
        let tag = option_env!("MARGO_RELEASE").filter(|t| !t.is_empty());
        let text = tag.unwrap_or(env!("CARGO_PKG_VERSION"));
        assert_eq!(current().to_string(), text.trim_start_matches('v'));
        assert_eq!(current().is_nightly(), text.contains("-nightly."));
        assert_eq!(released(), tag.is_some());
        assert!(commit().is_none_or(|c| !c.is_empty() && c.len() <= 7));
        let address = env!("CARGO_PKG_REPOSITORY");
        assert_eq!(repository(), (!address.is_empty()).then_some(address));
    }
}
