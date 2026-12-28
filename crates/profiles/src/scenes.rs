//! What happens by itself, and when: another screen, another volume, a dark display, the lights
//! at home, another theme, a message.
use super::*;
use margo_look::themes::Theme;
use rune_kit::ComboboxState;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const FILE: &str = "scenes.json";
/// The minutes of a day.
pub const DAY: u16 = 24 * 60;
/// Seconds a change has to last. Calls and games blink out for a moment now and then.
const SETTLE: u8 = 3;

/// What a line waits for. It lasts from a beginning to an end, so that everything can go back.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum When {
    #[default]
    Game,
    Call,
    /// From one minute of the day to another, which may be after midnight.
    Time(u16, u16),
    /// From sunset to sunrise.
    Night,
    /// From sunrise to sunset.
    Day,
    /// Somebody is home.
    Home,
    /// Nobody is home.
    Away,
    /// A program is open.
    App(String),
    Sensor {
        key: String,
        above: bool,
        level: f32,
    },
    /// From so many minutes before a meeting to its end.
    Meeting(u16),
}

/// Everything that decides whether something lasts. None is what nobody knows now.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    pub game: bool,
    pub call: bool,
    /// The minute of the day.
    pub minute: u16,
    /// Zero is Monday.
    pub weekday: u8,
    /// Sunrise and sunset, in minutes of the day.
    pub sun: Option<[u16; 2]>,
    pub home: Option<bool>,
    pub apps: Option<Vec<String>>,
    pub sensors: Vec<(String, f32)>,
    /// Minutes to the beginning and the end of each meeting.
    pub meetings: Option<Vec<[f32; 2]>>,
}

impl When {
    /// Whether it lasts. `now` says whether it did before, as sensors move around their level.
    fn lasts(&self, now: bool, f: &Facts) -> Option<bool> {
        Some(match self {
            Self::Game => f.game,
            Self::Call => f.call,
            Self::Time(from, to) => between(*from, *to, f.minute),
            Self::Night => f.sun.map(|[rise, set]| between(set, rise, f.minute))?,
            Self::Day => f.sun.map(|[rise, set]| between(rise, set, f.minute))?,
            Self::Home => f.home?,
            Self::Away => !f.home?,
            Self::App(name) => {
                let apps = f.apps.as_ref()?;
                !name.is_empty() && apps.iter().any(|app| app.eq_ignore_ascii_case(name))
            }
            Self::Sensor { key, above, level } => {
                let value = f.sensors.iter().find(|s| s.0 == *key)?.1;
                let slack = if now { level.abs() * 0.05 } else { 0. };
                if *above {
                    value > level - slack
                } else {
                    value < level + slack
                }
            }
            Self::Meeting(early) => {
                let early = f32::from(*early);
                let mut all = f.meetings.as_ref()?.iter();
                all.any(|[start, end]| *start <= early && *end > 0.)
            }
        })
    }

    /// Whether it began yesterday, if it lasts now.
    fn since_yesterday(&self, f: &Facts) -> bool {
        match (self, f.sun) {
            (Self::Time(from, to), _) => from > to && f.minute < *to,
            (Self::Night, Some([rise, _])) => f.minute < rise,
            _ => false,
        }
    }

    /// Whether its beginning is what counts. When Margo starts later, it leaves things alone.
    fn begins(&self) -> bool {
        !matches!(
            self,
            Self::Game | Self::Call | Self::App(_) | Self::Sensor { .. }
        )
    }
}

fn between(from: u16, to: u16, minute: u16) -> bool {
    if from <= to {
        (from..to).contains(&minute)
    } else {
        minute >= from || minute < to
    }
}

/// How bright lights are in percent, where zero is off.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(from = "Lit")]
pub struct Lights {
    pub level: u8,
    /// The one that changes. None is all of them.
    pub lamp: Option<String>,
}

/// How they are written. Files had only the level before.
#[derive(Deserialize)]
#[serde(untagged)]
enum Lit {
    All(u8),
    One { level: u8, lamp: Option<String> },
}

impl Lights {
    pub fn all(level: u8) -> Self {
        Self { level, lamp: None }
    }
}

impl From<Lit> for Lights {
    fn from(lit: Lit) -> Self {
        match lit {
            Lit::All(level) => Self::all(level),
            Lit::One { level, lamp } => Self { level, lamp },
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Scene {
    pub on: bool,
    pub when: When,
    /// Only while somebody is home.
    pub home: bool,
    /// Only from Monday to Friday.
    pub weekdays: bool,
    /// Only while no game runs.
    pub calm: bool,
    pub screen: Option<usize>,
    /// The profile that the screen was chosen in. Older files do not say.
    pub profile: Option<u64>,
    pub volume: Option<u8>,
    pub dim: bool,
    pub lights: Option<Lights>,
    /// The short name of a theme, for every screen.
    pub theme: Option<String>,
    /// Shows a message.
    pub tell: bool,
    /// The id of a Macro button that runs.
    pub button: Option<u64>,
    /// The id of a scene in Home Assistant.
    pub house: Option<String>,
    pub back: bool,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            on: false,
            when: When::Game,
            home: false,
            weekdays: false,
            calm: false,
            screen: None,
            profile: None,
            volume: None,
            dim: false,
            lights: None,
            theme: None,
            tell: false,
            button: None,
            house: None,
            back: true,
        }
    }
}

impl Scene {
    fn lasts(&self, now: bool, f: &Facts) -> Option<bool> {
        if !self.when.lasts(now, f)? {
            return Some(false);
        }
        let yesterday = u8::from(self.when.since_yesterday(f)) * 6;
        let day = (f.weekday + yesterday) % 7;
        if self.weekdays && day > 4 || self.calm && f.game {
            return Some(false);
        }
        if self.home { f.home } else { Some(true) }
    }
}

/// The lines of a file. The first two had no words for what they wait for.
pub fn read(mut file: Value) -> Option<Vec<Scene>> {
    for (i, scene) in file.as_array_mut()?.iter_mut().enumerate() {
        if i == 1
            && let Some(line) = scene.as_object_mut()
        {
            line.entry("when").or_insert("Call".into());
        }
    }
    serde_json::from_value(file).ok()
}

/// The lines of a file from somewhere else. What starts a macro, a scene or a device at home would
/// do so with nobody there, so these lines wait until the person here turns them on. The macros of the
/// file have new numbers, so the line cannot name its own any more.
pub fn received(file: Value) -> Option<Vec<Scene>> {
    let mut scenes = read(file)?;
    for scene in &mut scenes {
        // Profiles have other numbers here.
        scene.profile = None;
        // One light can also be a switch with something else behind it.
        let device = scene.lights.as_ref().is_some_and(|l| l.lamp.is_some());
        if scene.button.take().is_some() || scene.house.is_some() || device {
            scene.on = false
        }
    }
    Some(scenes)
}

/// How things were before anything changed them.
#[derive(Default)]
pub struct Before {
    pub page: Option<(u64, usize)>,
    pub volume: Option<(String, f32)>,
    /// Whether the lights were on, and how bright.
    pub lights: Option<(bool, Option<f32>)>,
}

/// What the lines of now want, each thing from the highest one that has a wish for it. The
/// second part of each says whether to put it back afterwards.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Wish {
    pub screen: Option<(usize, bool)>,
    pub volume: Option<(u8, bool)>,
    pub lights: Option<(Lights, bool)>,
    pub dim: bool,
    /// Stands in for the theme of every screen.
    pub theme: Option<Theme>,
}

/// How a line is doing.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Now {
    pub active: bool,
    /// For how many seconds it has been different.
    changing: u8,
    /// Whether anybody could tell so far.
    known: bool,
    /// It lasted already when Margo started, so only what is on the display follows it.
    pub late: bool,
}

/// A message of a line that waits to be seen.
#[derive(Clone, PartialEq, Debug)]
pub struct Told {
    pub line: usize,
    pub title: String,
    pub about: String,
}

/// The lists in the settings of a line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Menu {
    From,
    To,
    App,
    Sensor,
    Screen,
    Lamp,
    Theme,
    Button,
    House,
}

pub struct State {
    pub scenes: Vec<Scene>,
    pub now: Vec<Now>,
    pub wish: Wish,
    pub before: Before,
    pub told: Vec<Told>,
    /// When the sun rose and set last, and in which place.
    sun: Option<(String, [u16; 2])>,
    /// The one whose settings are open, and how high they are.
    pub open: Option<usize>,
    pub height: f32,
    pub menus: [ComboboxState; 9],
}

impl Default for State {
    fn default() -> Self {
        let call = Scene {
            when: When::Call,
            ..Scene::default()
        };
        Self::of(vec![Scene::default(), call])
    }
}

impl State {
    pub fn of(scenes: Vec<Scene>) -> Self {
        Self {
            now: vec![Now::default(); scenes.len()],
            scenes,
            wish: Wish::default(),
            before: Before::default(),
            told: Vec::new(),
            sun: None,
            open: None,
            height: 0.,
            menus: Default::default(),
        }
    }

    /// Remembers the sun for as long as nobody knows more about this place.
    pub fn keep_sun(&mut self, place: &str, sun: Option<[u16; 2]>) {
        if let Some(sun) = sun.filter(|sun| self.last_sun(place) != Some(*sun)) {
            self.sun = Some((place.into(), sun))
        }
    }

    pub fn last_sun(&self, place: &str) -> Option<[u16; 2]> {
        let (there, sun) = self.sun.as_ref()?;
        (there == place).then_some(*sun)
    }

    pub fn load() -> Self {
        let saved = profiles::stored().then(|| profiles::json(0, FILE));
        saved
            .flatten()
            .and_then(read)
            .map_or_else(Self::default, Self::of)
    }

    /// Whether a line that is on needs this.
    pub fn wants(&self, what: impl Fn(&Scene) -> bool) -> bool {
        self.scenes.iter().any(|v| v.on && what(v))
    }

    pub fn wants_games(&self) -> bool {
        self.wants(|v| v.when == When::Game || v.calm)
    }

    pub fn wants_calls(&self) -> bool {
        self.wants(|v| v.when == When::Call)
    }

    pub fn wants_people(&self) -> bool {
        self.wants(|v| v.home || matches!(v.when, When::Home | When::Away))
    }

    pub fn wants_apps(&self) -> bool {
        self.wants(|v| matches!(v.when, When::App(_))) || self.opened(|w| matches!(w, When::App(_)))
    }

    pub fn wants_meetings(&self) -> bool {
        self.wants(|v| matches!(v.when, When::Meeting(_)))
    }

    /// The sensors that lines look at.
    pub fn sensors(&self) -> impl Iterator<Item = &str> {
        let on = self.scenes.iter().filter(|v| v.on);
        on.filter_map(|v| match &v.when {
            When::Sensor { key, .. } => Some(key.as_str()),
            _ => None,
        })
    }

    /// Whether the open line waits for this.
    pub fn opened(&self, what: impl Fn(&When) -> bool) -> bool {
        let open = self.open.and_then(|i| self.scenes.get(i));
        open.is_some_and(|v| what(&v.when))
    }

    pub fn choosing(&self) -> bool {
        self.menus.iter().any(ComboboxState::is_open)
    }

    /// Looks at all lines once a second. Gives the ones that begin.
    pub fn follow(&mut self, facts: &Facts) -> Vec<usize> {
        let mut begun = Vec::new();
        for (i, (scene, now)) in self.scenes.iter().zip(&mut self.now).enumerate() {
            let on = if scene.on {
                scene.lasts(now.active, facts)
            } else {
                now.known = false;
                Some(false)
            };
            // While nobody can tell, it stays as it is.
            let Some(on) = on else {
                now.changing = 0;
                continue;
            };
            if on == now.active {
                now.changing = 0;
                now.known |= scene.on;
                continue;
            }
            now.changing += 1;
            if now.changing < SETTLE {
                continue;
            }
            now.changing = 0;
            now.active = on;
            now.late = on && !now.known && scene.when.begins();
            now.known = scene.on;
            if on && !now.late {
                begun.push(i)
            }
        }
        begun
    }

    /// Screens of `profile` have another place now. `to` gives the new one, or nothing for a
    /// screen that is gone. `only` says that there is no other profile. Says whether a line changed.
    pub fn screens_moved(
        &mut self,
        profile: u64,
        only: bool,
        to: impl Fn(usize) -> Option<usize>,
    ) -> bool {
        let mut changed = false;
        for scene in &mut self.scenes {
            let here = scene.profile.map_or(only, |id| id == profile);
            if here && let Some(page) = scene.screen {
                scene.screen = to(page);
                changed |= scene.screen != Some(page)
            }
        }
        // What lasts now goes on, and goes back to the same screen.
        if changed {
            self.wish.screen = self
                .wish
                .screen
                .and_then(|(page, back)| Some((to(page)?, back)))
        }
        self.before.page = match self.before.page {
            Some((id, page)) if id == profile => to(page).map(|page| (id, page)),
            other => other,
        };
        changed
    }

    /// Starts to look at a line from the beginning, as it waits for something else now.
    pub fn restart(&mut self, i: usize) {
        self.now[i] = Now::default()
    }

    pub fn remove(&mut self, i: usize) {
        self.scenes.remove(i);
        self.now.remove(i);
        self.told.clear();
        self.open = None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn lasts(when: When, facts: &Facts) -> Option<bool> {
        when.lasts(false, facts)
    }

    fn at(hour: u16) -> Facts {
        Facts {
            minute: hour * 60,
            sun: Some([7 * 60, 16 * 60]),
            ..Facts::default()
        }
    }

    #[test]
    fn a_file_cannot_start_something_by_itself() {
        let all = serde_json::json!([
            {"on":true,"when":"Home","button":7},
            {"on":true,"when":"Night","house":"scene.movie"},
            {"on":true,"when":"Night","lights":{"level":100,"lamp":"switch.heater"}},
            {"on":true,"when":"Night","volume":20,"lights":30},
        ]);
        let scenes = received(all).unwrap();
        let on: Vec<_> = scenes.iter().map(|v| v.on).collect();
        assert_eq!(on, [false, false, false, true]);
        assert_eq!(scenes[0].button, None);
        assert_eq!(scenes[1].house.as_deref(), Some("scene.movie"));
    }

    #[test]
    fn the_last_sun_counts_for_its_place() {
        let mut s = State::default();
        let sun = [7 * 60, 16 * 60];
        s.keep_sun("Aarhus", Some(sun));
        s.keep_sun("Aarhus", None);
        assert_eq!(s.last_sun("Aarhus"), Some(sun));
        assert_eq!(s.last_sun("Lima"), None);
    }

    #[test]
    fn lines_follow_their_screen() {
        let line = |screen, profile| Scene {
            screen: Some(screen),
            profile,
            ..Scene::default()
        };
        let mut s = State::of(vec![line(0, Some(7)), line(2, Some(7)), line(2, Some(8))]);
        s.scenes.push(line(2, None));
        s.before.page = Some((7, 2));
        // The first screen goes, so the others move up.
        let gone = |page: usize| page.checked_sub(1);
        let screens = |s: &State| s.scenes.iter().map(|v| v.screen).collect::<Vec<_>>();
        assert!(s.screens_moved(7, false, gone));
        assert_eq!(screens(&s), [None, Some(1), Some(2), Some(2)]);
        assert_eq!(s.before.page, Some((7, 1)));
        assert!(!s.screens_moved(9, false, gone));
        // Without another profile, a line from an older file belongs to this one.
        assert!(s.screens_moved(9, true, gone));
        assert_eq!(screens(&s), [None, Some(1), Some(2), Some(1)]);
    }

    #[test]
    fn a_damaged_file_has_no_lines() {
        for file in [json!([{}, 5]), json!([1, "x"]), json!(3)] {
            assert_eq!(read(file.clone()), None, "{file}");
            assert_eq!(received(file), None);
        }
        assert_eq!(read(json!([{}, {}])).unwrap()[1].when, When::Call);
        // Nothing instead of a line is nothing to go by either.
        assert_eq!(read(json!([{}, null])), None);
    }

    #[test]
    fn a_night_goes_past_midnight() {
        for (hour, night) in [(6, true), (7, false), (15, false), (16, true), (23, true)] {
            assert_eq!(lasts(When::Night, &at(hour)), Some(night), "{hour}");
            assert_eq!(lasts(When::Day, &at(hour)), Some(!night), "{hour}");
            let time = When::Time(16 * 60, 7 * 60);
            assert_eq!(lasts(time, &at(hour)), Some(night), "{hour}");
        }
        assert_eq!(lasts(When::Night, &Facts::default()), None);
    }

    #[test]
    fn friday_night_ends_on_saturday() {
        let scene = Scene {
            when: When::Night,
            weekdays: true,
            ..Scene::default()
        };
        let on = |weekday, hour| {
            let facts = Facts {
                weekday,
                ..at(hour)
            };
            scene.lasts(false, &facts)
        };
        assert_eq!(
            [on(4, 22), on(5, 3), on(5, 22), on(6, 3)],
            [Some(true), Some(true), Some(false), Some(false)]
        );
        // Sunday night belongs to Sunday.
        assert_eq!([on(0, 3), on(0, 22)], [Some(false), Some(true)]);
    }

    #[test]
    fn a_sensor_has_to_cool_down_first() {
        let hot = When::Sensor {
            key: "gpu".into(),
            above: true,
            level: 80.,
        };
        let is = |value| Facts {
            sensors: vec![("gpu".into(), value)],
            ..Facts::default()
        };
        assert_eq!(hot.lasts(false, &is(79.)), Some(false));
        assert_eq!(hot.lasts(false, &is(81.)), Some(true));
        assert_eq!(hot.lasts(true, &is(77.)), Some(true));
        assert_eq!(hot.lasts(true, &is(75.)), Some(false));
        assert_eq!(hot.lasts(true, &Facts::default()), None);
    }

    #[test]
    fn a_meeting_lasts_from_before_it_to_its_end() {
        let on = |start, end| {
            let facts = Facts {
                meetings: Some(vec![[start, end]]),
                ..Facts::default()
            };
            lasts(When::Meeting(5), &facts).unwrap()
        };
        assert_eq!(
            [on(6., 36.), on(5., 35.), on(-29., 1.), on(-30., 0.)],
            [false, true, true, false]
        );
    }

    fn state(scene: Scene) -> State {
        State::of(vec![Scene { on: true, ..scene }])
    }

    fn seconds(s: &mut State, facts: &Facts, n: usize) -> usize {
        (0..n).map(|_| s.follow(facts).len()).sum()
    }

    #[test]
    fn what_began_before_margo_is_left_alone() {
        let mut s = state(Scene {
            when: When::Night,
            ..Scene::default()
        });
        assert_eq!(seconds(&mut s, &at(20), 5), 0);
        assert!(s.now[0].active && s.now[0].late);
        assert_eq!(seconds(&mut s, &at(10), 5), 0);
        assert!(!s.now[0].active);
        assert_eq!(seconds(&mut s, &at(16), 5), 1);
        assert!(!s.now[0].late);
        // A game that runs already counts.
        let mut s = state(Scene::default());
        let game = Facts {
            game: true,
            ..Facts::default()
        };
        assert_eq!(seconds(&mut s, &game, 5), 1);
    }

    #[test]
    fn a_lost_connection_changes_nothing() {
        let mut s = state(Scene {
            when: When::Home,
            ..Scene::default()
        });
        let home = |home| Facts {
            home,
            ..Facts::default()
        };
        assert_eq!(seconds(&mut s, &home(None), 9), 0);
        seconds(&mut s, &home(Some(false)), 3);
        assert_eq!(seconds(&mut s, &home(Some(true)), 3), 1);
        seconds(&mut s, &home(None), 9);
        assert!(s.now[0].active);
    }

    #[test]
    fn a_line_waits_for_somebody_at_home() {
        let mut s = state(Scene {
            when: When::Night,
            home: true,
            ..Scene::default()
        });
        let night = |home| Facts { home, ..at(20) };
        seconds(&mut s, &night(Some(false)), 3);
        assert!(!s.now[0].active);
        assert_eq!(seconds(&mut s, &night(Some(true)), 3), 1);
        seconds(&mut s, &night(Some(false)), 3);
        assert!(!s.now[0].active);
    }

    #[test]
    fn files_of_two_lines_still_open() {
        let old = serde_json::json!([
            {"on": true, "screen": 1, "volume": null, "dim": false, "lights": 30, "back": true},
            {"on": false, "screen": null, "volume": 25, "dim": true, "lights": null, "back": false}
        ]);
        let scenes = read(old).unwrap();
        assert_eq!(
            [&scenes[0].when, &scenes[1].when],
            [&When::Game, &When::Call]
        );
        let all = Lights {
            level: 30,
            lamp: None,
        };
        assert_eq!(scenes[0].lights, Some(all));
        let again = serde_json::to_value(&scenes).unwrap();
        assert_eq!(read(again), Some(scenes));
    }
}
