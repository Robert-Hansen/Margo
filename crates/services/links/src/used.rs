//! Which services a person uses. Margo contacts no others.
use super::links::{remember, stored};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Service {
    Discord,
    Obs,
    Hue,
    Home,
    Calendar,
    Music,
    Twitch,
    Unifi,
}

impl Service {
    pub const ALL: [Self; 8] = [
        Self::Discord,
        Self::Obs,
        Self::Hue,
        Self::Home,
        Self::Calendar,
        Self::Music,
        Self::Twitch,
        Self::Unifi,
    ];

    pub fn lights(self) -> bool {
        matches!(self, Self::Hue | Self::Home)
    }

    /// Whether the helper program for connections talks to it.
    pub fn helped(self) -> bool {
        self.lights() || matches!(self, Self::Obs | Self::Twitch | Self::Unifi)
    }
}

/// The services that were added, oldest first, and whether each may connect.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Used {
    list: Vec<(Service, bool)>,
    /// Lights from before this list. Which ones they are is known when they answer.
    unsure_lights: bool,
}

const NAME: &str = "use";
const LIGHTS: &str = "lights";

impl Used {
    /// None when there is no list yet.
    pub fn load() -> Option<Self> {
        Self::read(&stored()?[NAME])
    }

    /// The list for somebody who had connections before there was one.
    pub fn first(needed: &[Service], lights: bool) -> Self {
        let mut used = Self {
            unsure_lights: lights,
            ..Default::default()
        };
        for s in needed {
            used.put(*s)
        }
        used
    }

    fn read(v: &Value) -> Option<Self> {
        let all = v.as_array()?;
        let mut used = Self::default();
        for entry in all {
            if entry[0] == LIGHTS {
                used.unsure_lights = true
            } else if let Ok((s, on)) = serde_json::from_value(entry.clone()) {
                used.put(s);
                used.set(s, on)
            }
        }
        Some(used)
    }

    fn json(&self) -> Value {
        let mut all: Vec<Value> = self.list.iter().map(|e| json!(e)).collect();
        if self.unsure_lights {
            all.push(json!([LIGHTS, true]))
        }
        all.into()
    }

    pub fn save(&self) -> bool {
        remember(NAME, self.json())
    }

    pub fn has(&self, s: Service) -> bool {
        self.list.iter().any(|e| e.0 == s)
    }

    pub fn on(&self, s: Service) -> bool {
        self.list.contains(&(s, true))
    }

    pub fn lights_on(&self) -> bool {
        self.unsure_lights || self.on(Service::Hue) || self.on(Service::Home)
    }

    pub fn all(&self) -> &[(Service, bool)] {
        &self.list
    }

    fn put(&mut self, s: Service) {
        if s.lights() {
            self.unsure_lights = false;
            self.list.retain(|e| e.0 == s || !e.0.lights())
        }
        if self.has(s) {
            self.set(s, true)
        } else {
            self.list.push((s, true))
        }
    }

    fn set(&mut self, s: Service, on: bool) {
        for e in &mut self.list {
            if e.0 == s {
                e.1 = on
            }
        }
    }

    /// Changes the list, unless it could not be saved.
    fn change(&mut self, edit: impl FnOnce(&mut Self), save: impl FnOnce(&Self) -> bool) -> bool {
        let mut new = self.clone();
        edit(&mut new);
        let saved = new == *self || save(&new);
        if saved {
            *self = new
        }
        saved
    }

    pub fn add(&mut self, s: Service) -> bool {
        self.change(|u| u.put(s), Self::save)
    }

    pub fn remove(&mut self, s: Service) -> bool {
        self.change(|u| u.list.retain(|e| e.0 != s), Self::save)
    }

    pub fn switch(&mut self, s: Service, on: bool) -> bool {
        self.change(|u| u.set(s, on), Self::save)
    }

    /// Lights from before the list said which ones they are, or that there are none.
    pub fn met_lights(&mut self, hue: Option<bool>) -> bool {
        if !self.unsure_lights {
            return true;
        }
        self.change(
            |u| match hue {
                Some(true) => u.put(Service::Hue),
                Some(false) => u.put(Service::Home),
                None => u.unsure_lights = false,
            },
            Self::save,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Service::*;
    use super::*;

    fn kept(used: &Used) -> Used {
        Used::read(&used.json()).unwrap()
    }

    #[test]
    fn adding_twice_keeps_one() {
        let mut used = Used::default();
        assert!(used.add(Obs) && used.add(Obs));
        assert_eq!(used.all(), [(Obs, true)]);
    }

    #[test]
    fn one_light_system() {
        let mut used = Used::default();
        used.add(Hue);
        used.add(Home);
        assert!(!used.has(Hue) && used.has(Home) && used.lights_on());
    }

    #[test]
    fn a_pause_is_kept() {
        let mut used = Used::default();
        used.add(Obs);
        used.switch(Obs, false);
        for used in [kept(&used), used] {
            assert!(used.has(Obs) && !used.on(Obs));
        }
    }

    #[test]
    fn the_first_list_holds_what_is_needed() {
        let mut used = Used::first(&[Obs, Calendar], true);
        assert!(used.on(Obs) && used.on(Calendar) && !used.has(Discord));
        // Which lights they are is known only when they answer, also after a restart.
        for used in [&used, &kept(&used)] {
            assert!(used.lights_on() && !used.has(Hue) && !used.has(Home));
        }
        used.met_lights(Some(true));
        assert!(used.has(Hue) && kept(&used).has(Hue));
        // Later answers do not add lights that somebody removed.
        used.remove(Hue);
        used.met_lights(Some(true));
        assert!(!used.has(Hue) && !used.lights_on());
    }

    #[test]
    fn lights_that_were_never_set_up_are_not_added() {
        let mut used = Used::first(&[], true);
        used.met_lights(None);
        assert_eq!(used, Used::default());
    }

    #[test]
    fn unknown_services_are_skipped() {
        let used = Used::read(&json!([["obs", true], ["later", true], 3])).unwrap();
        assert_eq!(used.all(), [(Obs, true)]);
        for bad in [Value::Null, json!("obs"), json!({"obs":true})] {
            assert_eq!(Used::read(&bad), None);
        }
    }

    #[test]
    fn a_failed_save_changes_nothing() {
        let mut used = Used::first(&[Calendar], false);
        assert!(!used.change(|u| u.list.push((Obs, true)), |_| false));
        assert!(!used.has(Obs) && used.has(Calendar));
    }
}
