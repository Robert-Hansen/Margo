//! The whole home, as Home Assistant tells it. The helper program does the talking.
mod sample;

use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

/// So long something shows what was asked for, while the home does not say it yet.
const SOON: Duration = Duration::from_secs(8);
/// How long the question before a door opens stays.
pub const SURE: Duration = Duration::from_secs(4);
/// A second touch that comes sooner belongs to the first.
pub const CALM: Duration = Duration::from_millis(500);

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    Heat,
    Lock,
    Cover,
    Light,
    Plug,
    Fan,
    Vacuum,
    Sensor,
}

/// Something in the home.
#[derive(Deserialize, Clone, PartialEq, Debug)]
pub struct Thing {
    pub id: String,
    pub name: String,
    pub room: Option<String>,
    pub sort: Sort,
    /// What kind of door, blind or sensor it is.
    #[serde(default)]
    pub class: String,
    /// In the words of Home Assistant, or `gone` while it does not answer.
    pub state: String,
    /// What the heating does right now.
    pub doing: Option<String>,
    /// What it measures.
    pub now: Option<f32>,
    pub unit: Option<String>,
    /// The temperature that it should reach, and what can be chosen.
    pub goal: Option<f32>,
    pub low: Option<f32>,
    pub high: Option<f32>,
    pub step: Option<f32>,
    /// How far a blind is open, in percent.
    pub level: Option<f32>,
    /// It only opens with a code.
    #[serde(default)]
    pub code: bool,
    #[serde(default)]
    pub can: Vec<String>,
}

impl Thing {
    pub fn can(&self, act: &str) -> bool {
        self.can.iter().any(|c| c == act)
    }

    pub fn is(&self, state: &str) -> bool {
        self.state == state
    }

    /// Whether it is on, or does something.
    pub fn on(&self) -> bool {
        match self.sort {
            Sort::Heat => !self.is("off") && !self.is("gone"),
            Sort::Vacuum => self.is("cleaning"),
            _ => self.is("on"),
        }
    }

    /// Whether somebody could walk in, or something is wrong.
    pub fn alarms(&self) -> bool {
        match self.sort {
            Sort::Lock => !matches!(self.state.as_str(), "locked" | "locking" | "gone"),
            Sort::Sensor => {
                matches!(self.class.as_str(), "moisture" | "smoke" | "gas") && self.is("on")
            }
            Sort::Cover => self.guards() && !self.is("closed") && !self.is("gone"),
            Sort::Vacuum => self.is("error"),
            _ => false,
        }
    }

    /// Whether people get in through it.
    fn guards(&self) -> bool {
        self.sort == Sort::Lock || matches!(self.class.as_str(), "garage" | "gate" | "door")
    }

    /// Whether to ask before this is done.
    pub fn asks(&self, act: &str) -> bool {
        self.guards() && matches!(act, "unlock" | "open")
    }

    /// The next temperature, warmer or cooler.
    pub fn next(&self, warmer: bool) -> Option<f32> {
        let goal = self.goal?;
        let high = self.high.unwrap_or(35.);
        // Nobody heats a room to 50 degrees Celsius.
        let usual = if high > 50. { 1. } else { 0.5 };
        let step = self.step.filter(|s| *s > 0.).unwrap_or(usual);
        let next = if warmer { goal + step } else { goal - step };
        Some(next.min(high).max(self.low.unwrap_or(7.)))
    }

    /// The state to show from a touch until the home answers. A door is not called locked or
    /// open before it is.
    fn soon(&self, act: &str) -> Option<&'static str> {
        Some(match (self.sort, act) {
            (Sort::Lock, "lock") => "locking",
            (Sort::Lock, "unlock") => "unlocking",
            (Sort::Cover, "open") => "opening",
            (Sort::Cover, "close") => "closing",
            (Sort::Light | Sort::Plug | Sort::Fan, "on") => "on",
            (Sort::Light | Sort::Plug | Sort::Fan | Sort::Heat, "off") => "off",
            _ => return None,
        })
    }
}

#[derive(Deserialize, Clone, PartialEq, Debug)]
pub struct Scene {
    pub id: String,
    pub name: String,
}

/// What Home Assistant said last.
#[derive(Deserialize, Default)]
struct Told {
    rooms: Vec<String>,
    things: Vec<Thing>,
    scenes: Vec<Scene>,
}

/// What somebody asked for.
struct Wish {
    at: Instant,
    /// The state before, and the one to show.
    state: Option<(String, &'static str)>,
    goal: Option<f32>,
}

/// What a touch opened in a widget.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Open {
    /// The list of rooms.
    Rooms,
    /// One thing, by its id.
    Thing(String),
}

#[derive(Default)]
pub struct House {
    told: Option<Told>,
    wishes: HashMap<String, Wish>,
    /// What is open in each widget, and the room it shows.
    pub open: HashMap<u64, Open>,
    pub room: HashMap<u64, String>,
    /// The door that opens with another touch.
    sure: Option<(String, Instant)>,
    /// The scene that was just chosen, or what did not work.
    ran: Option<(String, Instant)>,
    failed: Option<(String, Instant)>,
}

fn recent(what: Option<&(String, Instant)>, id: &str) -> bool {
    what.is_some_and(|(it, at)| it == id && at.elapsed() < SURE)
}

impl House {
    /// Whether anything is known.
    pub fn known(&self) -> bool {
        self.told.is_some()
    }

    pub fn forget(&mut self) {
        self.told = None;
        self.wishes.clear();
        self.sure = None
    }

    pub fn receive(&mut self, v: &Value) {
        if let Ok(told) = serde_json::from_value::<Told>(v.clone()) {
            self.told = Some(told);
            self.settle();
        }
    }

    /// Home Assistant refused something, so it shows again what is true.
    pub fn refuse(&mut self, id: &str) {
        self.wishes.remove(id);
        self.ran = None;
        self.failed = Some((id.into(), Instant::now()))
    }

    /// Lets go of wishes that came true, or never will. Says whether there were any.
    fn settle(&mut self) -> bool {
        let things = self.told.iter().flat_map(|t| &t.things);
        let known: HashMap<_, _> = things.map(|t| (t.id.as_str(), t)).collect();
        let before = self.wishes.len();
        self.wishes.retain(|id, wish| {
            let Some(thing) = known.get(id.as_str()) else {
                return false;
            };
            let waits = wish.state.as_ref().is_some_and(|s| s.0 == thing.state)
                || wish.goal.is_some() && wish.goal != thing.goal;
            waits && wish.at.elapsed() < SOON
        });
        self.wishes.len() != before
    }

    /// Runs once a second. Says whether something changed.
    pub fn tick(&mut self) -> bool {
        let mut news = self.settle();
        for note in [&mut self.sure, &mut self.ran, &mut self.failed] {
            if note.as_ref().is_some_and(|n| n.1.elapsed() >= SURE) {
                *note = None;
                news = true
            }
        }
        news
    }

    /// Everything in the home, as it will be once the last touches are done.
    pub fn things(&self) -> Vec<Thing> {
        let all = self.told.iter().flat_map(|t| &t.things);
        all.map(|thing| {
            let mut thing = thing.clone();
            if let Some(wish) = self.wishes.get(&thing.id) {
                if let Some((_, state)) = &wish.state {
                    thing.state = (*state).into()
                }
                thing.goal = wish.goal.or(thing.goal)
            }
            thing
        })
        .collect()
    }

    pub fn scenes(&self) -> &[Scene] {
        self.told.as_ref().map_or(&[], |t| &t.scenes)
    }

    pub fn rooms(&self) -> &[String] {
        self.told.as_ref().map_or(&[], |t| &t.rooms)
    }

    /// Whether another touch opens this door.
    pub fn sure(&self, id: &str) -> bool {
        recent(self.sure.as_ref(), id)
    }

    pub fn ran(&self, id: &str) -> bool {
        recent(self.ran.as_ref(), id)
    }

    pub fn failed(&self, id: &str) -> bool {
        recent(self.failed.as_ref(), id)
    }

    /// Does something with a thing, and gives the order for it. A door only asks at first.
    pub fn act(&mut self, id: &str, act: &str) -> Option<Value> {
        let thing = self.things().into_iter().find(|t| t.id == id)?;
        if !thing.can(act) {
            return None;
        }
        if thing.asks(act) {
            match self.sure.take().filter(|(it, _)| it == id) {
                Some((_, at)) if (CALM..SURE).contains(&at.elapsed()) => {}
                Some((id, at)) if at.elapsed() < CALM => {
                    self.sure = Some((id, at));
                    return None;
                }
                _ => {
                    self.sure = Some((id.into(), Instant::now()));
                    return None;
                }
            }
        }
        let was = self.told.as_ref()?.things.iter().find(|t| t.id == id)?;
        let state = thing.soon(act).map(|new| (was.state.clone(), new));
        self.wish(id, state, None);
        Some(json!({"op":"do","id":id,"act":act}))
    }

    /// One step warmer or cooler.
    pub fn warm(&mut self, id: &str, warmer: bool) -> Option<Value> {
        let thing = self.things().into_iter().find(|t| t.id == id)?;
        let goal = thing.next(warmer).filter(|_| thing.can("warm"))?;
        self.wish(id, None, Some(goal));
        Some(json!({"op":"do","id":id,"act":"warm","value":goal}))
    }

    fn wish(&mut self, id: &str, state: Option<(String, &'static str)>, goal: Option<f32>) {
        self.failed = None;
        // It is on its way to what it is already.
        let state = state.filter(|(was, new)| was != new);
        if state.is_none() && goal.is_none() {
            self.wishes.remove(id);
            return;
        }
        let at = Instant::now();
        self.wishes.insert(id.into(), Wish { at, state, goal });
    }

    pub fn play(&mut self, scene: &str) -> Option<Value> {
        let known = self.scenes().iter().any(|s| s.id == scene);
        known.then(|| self.start(scene)).flatten()
    }

    /// Starts a scene, also while nobody looks at the house and it is not known. The name comes
    /// from a settings file, so it must not lead to a lock or another device.
    pub fn start(&mut self, scene: &str) -> Option<Value> {
        let name = scene.strip_prefix("scene.")?;
        let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_';
        if name.is_empty() || !name.bytes().all(plain) {
            return None;
        }
        self.failed = None;
        self.ran = Some((scene.into(), Instant::now()));
        Some(json!({"op":"do","id":scene,"act":"on"}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_scenes_start_by_themselves() {
        let mut home = House::default();
        for id in ["lock.front", "scene.", "scene.a/b", "scene.a.b", "movie"] {
            assert_eq!(home.start(id), None, "{id}")
        }
        assert_eq!(home.start("scene.movie_2").unwrap()["id"], "scene.movie_2");
    }

    fn thing(home: &House, id: &str) -> Thing {
        home.things().into_iter().find(|t| t.id == id).unwrap()
    }

    /// Home Assistant says that something has another state now.
    fn says(home: &mut House, id: &str, state: &str) {
        let told = home.told.as_mut().unwrap();
        let thing = told.things.iter_mut().find(|t| t.id == id).unwrap();
        thing.state = state.into();
        home.settle();
    }

    #[test]
    fn a_door_opens_only_with_a_second_touch() {
        let mut home = House::sample();
        let door = "lock.front";
        assert_eq!(home.act(door, "unlock"), None);
        assert!(home.sure(door));
        // The second half of a double tap.
        assert_eq!(home.act(door, "unlock"), None);
        std::thread::sleep(CALM);
        let order = json!({"op":"do","id":door,"act":"unlock"});
        assert_eq!(home.act(door, "unlock"), Some(order));
        assert!(!home.sure(door));
        // It is not open before the door says so.
        assert_eq!(thing(&home, door).state, "unlocking");
        says(&mut home, door, "unlocked");
        assert!(thing(&home, door).alarms());
        // Locking needs no question.
        assert!(home.act(door, "lock").is_some());
        assert_eq!(thing(&home, door).state, "locking");
    }

    #[test]
    fn a_question_belongs_to_one_door() {
        let mut home = House::sample();
        assert_eq!(home.act("lock.front", "unlock"), None);
        std::thread::sleep(CALM);
        assert_eq!(home.act("cover.garage", "open"), None);
        assert!(home.sure("cover.garage") && !home.sure("lock.front"));
        // Blinds let nobody in.
        assert!(home.act("cover.blinds", "open").is_some());
    }

    #[test]
    fn warmer_goes_up_step_by_step_and_ends() {
        let mut home = House::sample();
        let id = "climate.living";
        let first = home.warm(id, true).unwrap();
        assert_eq!(first["value"], 22.);
        assert_eq!(home.warm(id, true).unwrap()["value"], 22.5);
        assert_eq!(thing(&home, id).goal, Some(22.5));
        for _ in 0..40 {
            home.warm(id, true);
        }
        assert_eq!(thing(&home, id).goal, thing(&home, id).high);
        // What Home Assistant refuses was never true.
        home.refuse(id);
        assert_eq!(thing(&home, id).goal, Some(21.5));
        assert!(home.failed(id));
    }

    #[test]
    fn a_touch_shows_at_once_and_only_until_the_home_answers() {
        let mut home = House::sample();
        assert!(home.act("light.floor", "off").is_some());
        assert!(!thing(&home, "light.floor").on());
        says(&mut home, "light.floor", "on");
        // The home has not heard of it yet.
        assert!(!thing(&home, "light.floor").on());
        let wish = home.wishes.get_mut("light.floor").unwrap();
        wish.at = Instant::now().checked_sub(SOON).unwrap();
        assert!(home.tick());
        assert!(thing(&home, "light.floor").on());
        assert!(home.act("sensor.bath", "on").is_none());
        assert!(home.play("scene.movie").is_some() && home.ran("scene.movie"));
        assert!(home.play("scene.unknown").is_none());
    }

    #[test]
    fn what_is_wrong_stands_out() {
        let mut home = House::sample();
        assert!(!home.things().iter().any(Thing::alarms));
        says(&mut home, "cover.garage", "open");
        says(&mut home, "lock.front", "jammed");
        let alarms = home.things().iter().filter(|t| t.alarms()).count();
        assert_eq!(alarms, 2);
        // Something that does not answer is not called open.
        says(&mut home, "lock.front", "gone");
        assert!(!thing(&home, "lock.front").alarms());
    }
}
