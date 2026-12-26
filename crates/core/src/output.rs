use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const FILE: &str = "overlay.json";

// Native display handles are valid only for the current desktop session.
#[derive(Serialize, Deserialize)]
pub struct Preference {
    pub enabled: bool,
    pub device: Option<String>,
    pub name: Option<String>,
    pub size: (u32, u32),
    pub position: (i32, i32),
    pub primary: bool,
}

pub fn device<'a>(d: &rune::Display, paths: &'a BTreeMap<String, String>) -> Option<&'a String> {
    paths.get(&d.name.as_deref()?.trim().to_ascii_uppercase())
}

impl Preference {
    pub fn new(d: &rune::Display, enabled: bool, paths: &BTreeMap<String, String>) -> Self {
        Self {
            enabled,
            device: device(d, paths).cloned(),
            name: d.name.clone(),
            size: d.size,
            position: d.position,
            primary: d.primary,
        }
    }

    pub fn target(
        &self,
        displays: &[rune::Display],
        paths: &BTreeMap<String, String>,
    ) -> Option<usize> {
        let mut matches = displays.iter().enumerate().filter(|(_, d)| {
            if d.primary && !self.primary {
                return false;
            }
            match &self.device {
                Some(id) => device(d, paths) == Some(id),
                None => {
                    d.name == self.name
                        && d.size == self.size
                        && (self.name.is_some() || d.position == self.position)
                }
            }
        });
        let first = matches.next()?;
        if matches.clone().next().is_none() {
            return Some(first.0);
        }
        std::iter::once(first)
            .chain(matches)
            .find(|(_, d)| d.position == self.position)
            .map(|(i, _)| i)
    }
}

pub fn persistent() -> bool {
    profiles::stored()
        && !std::env::args()
            .any(|a| matches!(a.as_str(), "--snap" | "--check-output" | "--output-preview"))
}

pub fn load() -> Option<Preference> {
    if !persistent() {
        return None;
    }
    profiles::json(0, FILE)
}

pub fn remember(s: &mut Deck) {
    if s.access.viewer {
        return;
    }
    if !persistent() {
        return;
    }
    let preference = if !s.active
        && let Some(mut pending) = s.setup.pending_output.take()
    {
        pending.enabled = false;
        pending
    } else if let Some(d) = s.displays.get(s.selected) {
        s.setup.pending_output = None;
        Preference::new(d, s.active, &platform::display_paths())
    } else {
        return;
    };
    if !serde_json::to_vec(&preference).is_ok_and(|bytes| profiles::write(0, FILE, &bytes).is_ok())
    {
        s.status = t!("window-overlay-not-saved").into();
    }
}

pub fn restore(s: &mut Deck) {
    let Some(pref) = s.setup.pending_output.as_ref() else {
        return;
    };
    let Some(index) = pref.target(&s.displays, &platform::display_paths()) else {
        return;
    };
    let enabled = pref.enabled;
    s.selected = index;
    s.setup.pending_output = None;
    if enabled {
        start(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_follows_monitor_not_index_or_display_number() {
        let display = |n: &str, x| rune::Display {
            id: None,
            name: Some(n.into()),
            size: (2560, 720),
            position: (x, 0),
            scale: 1.,
            primary: false,
        };
        let d = display("A", 0);
        let first = BTreeMap::from([("A".into(), "device-1".into())]);
        let saved = Preference::new(&d, true, &first);
        let paths = BTreeMap::from([
            ("A".into(), "device-2".into()),
            ("B".into(), "device-1".into()),
        ]);
        let mut screens = [d, display("B", 2560)];
        assert_eq!(saved.target(&screens, &paths), Some(1));
        assert_eq!(saved.target(&screens[..1], &paths), None);
        screens[1].primary = true;
        assert_eq!(saved.target(&screens, &paths), None);
    }
}
