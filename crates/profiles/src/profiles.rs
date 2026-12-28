pub use margo_look::profiles::*;

use super::*;
use rune_kit::ComboboxState;
use serde::{Deserialize, Serialize};

pub type Key = (u32, u32);

#[derive(Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: u64,
    pub name: String,
    pub key: Key,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trigger {
    Running,
    Focused,
    Title,
    NotRunning,
    FocusedTitle,
}

impl Trigger {
    pub fn title(self) -> bool {
        matches!(self, Self::Title | Self::FocusedTitle)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Running => t!("profiles-app-running"),
            Self::Focused => t!("profiles-app-focused"),
            Self::Title => t!("profiles-window-title"),
            Self::NotRunning => t!("profiles-app-not-running"),
            Self::FocusedTitle => t!("profiles-focused-title"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MatchMode {
    #[default]
    Contains,
    Starts,
    Ends,
    Exact,
    Regex,
}

impl MatchMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Contains => t!("profiles-contains"),
            Self::Starts => t!("profiles-starts-with"),
            Self::Ends => t!("profiles-ends-with"),
            Self::Exact => t!("profiles-exact-title"),
            Self::Regex => t!("profiles-regex"),
        }
    }

    pub fn matcher(self, pattern: &str) -> Result<impl Fn(&str) -> bool, String> {
        let re = if self == Self::Regex {
            Some(compiled(pattern)?)
        } else {
            None
        };
        let pat = pattern.to_lowercase();
        Ok(move |title: &str| {
            if title.is_empty() {
                return false;
            }
            if let Some(re) = &re {
                return re.is_match(title);
            }
            let t = title.to_lowercase();
            match self {
                Self::Contains => t.contains(&pat),
                Self::Starts => t.starts_with(&pat),
                Self::Ends => t.ends_with(&pat),
                Self::Exact => t == pat,
                Self::Regex => false,
            }
        })
    }
}

pub use margo_services_support::compiled;

#[derive(Clone, Serialize, Deserialize)]
pub struct Condition {
    #[serde(default)]
    pub mode: MatchMode,
    pub trigger: Trigger,
    pub pattern: String,
}

impl Condition {
    pub fn valid(&self) -> bool {
        !self.pattern.trim().is_empty()
            && (!self.trigger.title() || self.mode.matcher(&self.pattern).is_ok())
    }

    pub fn label(&self) -> String {
        if self.trigger.title() {
            format!("{} · {}", self.trigger.label(), self.mode.label())
        } else {
            self.trigger.label().into()
        }
    }

    pub fn equivalent(&self, other: &Self) -> bool {
        self.trigger == other.trigger
            && (!self.trigger.title() || self.mode == other.mode)
            && if self.trigger.title() && self.mode == MatchMode::Regex {
                self.pattern == other.pattern
            } else {
                self.pattern.to_lowercase() == other.pattern.to_lowercase()
            }
    }
}

// Keep the first condition in the original fields so existing single-condition files load unchanged.
#[derive(Clone, Serialize, Deserialize)]
pub struct Rule {
    #[serde(flatten)]
    pub first: Condition,
    #[serde(default)]
    pub more: Vec<Condition>,
    #[serde(default)]
    pub any: bool,
    pub target: usize,
    /// Turned off for now.
    #[serde(default)]
    pub off: bool,
}

/// A line in the list of what happens by itself: an event of `scenes`, or a rule.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Line {
    Event(usize),
    Rule(usize),
}

/// What the list needs besides the rules.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Order {
    /// The place of each event. The rules fill the others.
    pub events: Vec<usize>,
    /// The profile while no rule fits.
    pub rest: usize,
}

impl Default for Order {
    fn default() -> Self {
        // Calls stand above games, as they often happen during one.
        Self {
            events: vec![1, 0],
            rest: 0,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Book {
    pub profiles: Vec<Profile>,
    pub rules: Vec<Rule>,
    pub manual: Option<usize>,
    pub delay: usize,
    pub auto_key: Key,
    #[serde(default)]
    pub order: Order,
}

impl Default for Book {
    fn default() -> Self {
        Self {
            profiles: vec![Profile {
                id: 0,
                name: t!("common-default").into(),
                key: (0, 0),
            }],
            rules: vec![],
            manual: None,
            delay: 1,
            auto_key: (0, 0),
            order: Order::default(),
        }
    }
}

pub const DELAYS: [u64; 5] = [0, 1, 2, 5, 10];

impl Rule {
    pub fn conditions(&self) -> impl Iterator<Item = &Condition> {
        std::iter::once(&self.first).chain(&self.more)
    }

    pub fn same_conditions(&self, other: &Self) -> bool {
        let subset = |a: &Self, b: &Self| {
            a.conditions()
                .all(|c| b.conditions().any(|d| c.equivalent(d)))
        };
        (self.any == other.any || self.more.is_empty() && other.more.is_empty())
            && subset(self, other)
            && subset(other, self)
    }
}

impl Book {
    pub fn valid(&self) -> bool {
        self.profiles.first().is_some_and(|p| p.id == 0)
            && self.delay < DELAYS.len()
            && self.manual.is_none_or(|i| i < self.profiles.len())
            && self.order.rest < self.profiles.len()
            && self.rules.iter().all(|r| {
                r.target < self.profiles.len()
                    && r.conditions().all(|c| !c.pattern.trim().is_empty())
            })
            && self.profiles.iter().enumerate().all(|(i, p)| {
                screens::valid(&p.name)
                    && !p.name.trim().is_empty()
                    && !self.profiles[..i].iter().any(|q| q.id == p.id)
            })
    }

    pub fn desired(&self, apps: &Apps) -> usize {
        self.manual.unwrap_or_else(|| {
            self.winner(apps)
                .map_or(self.order.rest, |i| self.rules[i].target)
        })
    }

    /// The highest rule that fits now.
    pub fn winner(&self, apps: &Apps) -> Option<usize> {
        self.rules.iter().position(|r| !r.off && apps.matches(r))
    }

    /// Events and rules, the highest first.
    pub fn lines(&self) -> Vec<Line> {
        let mut list: Vec<Option<Line>> = vec![None; self.rules.len() + self.order.events.len()];
        for (event, &at) in self.order.events.iter().enumerate() {
            let mut at = at.min(list.len() - 1);
            while list[at].is_some() {
                at = (at + 1) % list.len()
            }
            list[at] = Some(Line::Event(event))
        }
        let mut rules = (0..self.rules.len()).map(Line::Rule);
        list.into_iter()
            .filter_map(|line| line.or_else(|| rules.next()))
            .collect()
    }

    /// Puts the lines in this order. Rules that are not in it are gone.
    pub fn arrange(&mut self, list: &[Line]) {
        let old = self.rules.clone();
        self.rules.clear();
        for (at, line) in list.iter().enumerate() {
            match *line {
                Line::Event(i) => self.order.events[i] = at,
                Line::Rule(i) => self.rules.push(old[i].clone()),
            }
        }
    }

    /// Has a place for so many events, at the end for new ones.
    pub fn fit(&mut self, events: usize) {
        self.order.events.truncate(events);
        let mut lines = self.lines();
        for i in self.order.events.len()..events {
            lines.push(Line::Event(i));
            self.order.events.push(0)
        }
        self.arrange(&lines)
    }

    /// Takes one event out. The ones behind it move up by one number.
    pub fn drop_event(&mut self, event: usize) {
        let lines = self.lines().into_iter().filter_map(|line| match line {
            Line::Event(i) if i == event => None,
            Line::Event(i) => Some(Line::Event(i - usize::from(i > event))),
            rule @ Line::Rule(_) => Some(rule),
        });
        let lines: Vec<_> = lines.collect();
        self.order.events.remove(event);
        self.arrange(&lines)
    }

    /// Keeps the rules that `wanted` accepts.
    pub fn keep(&mut self, wanted: impl Fn(usize, &Rule) -> bool) {
        let mut list = self.lines();
        list.retain(|line| match *line {
            Line::Event(_) => true,
            Line::Rule(i) => wanted(i, &self.rules[i]),
        });
        self.arrange(&list)
    }

    /// Whether the rules choose the profile, and one that fits stands above this event.
    pub fn above(&self, event: usize, apps: &Apps) -> bool {
        let winner = self.manual.is_none().then(|| self.winner(apps)).flatten();
        let list = self.lines();
        let at = |line| list.iter().position(|v| *v == line);
        winner.is_some_and(|i| at(Line::Rule(i)) < at(Line::Event(event)))
    }
}

/// Whether the open apps are what a rule waits for.
pub trait Matches {
    fn matches(&self, r: &Rule) -> bool;
    fn matches_condition(&self, r: &Condition) -> bool;
}

impl Matches for Apps {
    fn matches(&self, r: &Rule) -> bool {
        if r.any {
            r.conditions().any(|c| self.matches_condition(c))
        } else {
            r.conditions().all(|c| self.matches_condition(c))
        }
    }

    fn matches_condition(&self, r: &Condition) -> bool {
        let pat = r.pattern.to_lowercase();
        match r.trigger {
            Trigger::Running => self.names.iter().any(|v| v.to_lowercase() == pat),
            Trigger::Focused => self.focused.to_lowercase() == pat,
            Trigger::NotRunning => {
                !self.names.is_empty() && !self.names.iter().any(|v| v.to_lowercase() == pat)
            }
            Trigger::Title | Trigger::FocusedTitle => {
                r.mode.matcher(&r.pattern).is_ok_and(|matches| {
                    if r.trigger == Trigger::FocusedTitle {
                        matches(&self.focused_title)
                    } else {
                        self.titles.iter().any(|t| matches(t))
                    }
                })
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum Action {
    New,
    Copy,
    Rename,
}

#[derive(Default)]
pub struct Manager {
    pub book: Book,
    pub current: usize,
    pub read_only: bool,
    pub menu: ComboboxState,
    pub picker: ComboboxState,
    pub dest: ComboboxState,
    pub draft: rune::TextEdit,
    pub pattern: rune::TextEdit,
    pub action: Option<Action>,
    pub delete_id: Option<u64>,
    pub delete_rule: Option<usize>,
    pub target: usize,
    pub kind: usize,
    // The active condition uses the text field above. Keep the others in display order.
    pub other_conditions: Vec<Condition>,
    pub active_condition: usize,
    pub any: bool,
    pub mode: MatchMode,
    pub trigger_open: bool,
    pub mode_open: bool,
    pub edit: Option<usize>,
    pub drag: Option<(usize, f32)>,
    pub actions: bool,
    pub building: bool,
    pub delay_open: bool,
    /// Whether the page shows what can be done with profiles.
    pub all: bool,
    pub hover: Option<usize>,
    pub apps: Apps,
    pub scan: Option<std::thread::JoinHandle<Option<Apps>>>,
    pub last: Option<Instant>,
    pub candidate: Option<(usize, Instant)>,
}

impl Manager {
    pub fn choices(&self) -> impl Iterator<Item = (u64, &str)> {
        self.book.profiles.iter().map(|p| (p.id, p.name.as_str()))
    }

    pub fn automatic(&self) -> bool {
        self.book.manual.is_none()
    }

    pub fn keys(&self) -> Vec<Key> {
        std::iter::once(self.book.auto_key)
            .chain(self.book.profiles.iter().map(|p| p.key))
            .collect()
    }

    pub fn editing(&self) -> bool {
        self.actions
            || self.trigger_open
            || self.mode_open
            || self.delay_open
            || self.menu.is_open()
            || self.picker.is_open()
            || self.dest.is_open()
            || self.action.is_some()
            || self.delete_id.is_some()
            || self.delete_rule.is_some()
    }

    /// `held` tells that an event above every rule that fits shows a screen of its own.
    pub fn ready(&mut self, now: Instant, held: bool) -> Option<usize> {
        let wanted = self.book.desired(&self.apps);
        if self.current == wanted || held {
            self.candidate = None;
            return None;
        }
        if self.candidate.is_none_or(|(i, _)| i != wanted) {
            self.candidate = Some((wanted, now))
        }
        let (_, since) = self.candidate?;
        (now.duration_since(since) >= Duration::from_secs(DELAYS[self.book.delay]))
            .then_some(wanted)
    }
}

impl Manager {
    pub fn ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.book.profiles.iter().map(|p| p.id)
    }

    pub fn has(&self, id: u64) -> bool {
        self.book.profiles.iter().any(|p| p.id == id)
    }
}

pub const TRIGGERS: [Trigger; 5] = [
    Trigger::Running,
    Trigger::Focused,
    Trigger::Title,
    Trigger::NotRunning,
    Trigger::FocusedTitle,
];

impl Manager {
    pub fn condition(&self) -> Condition {
        Condition {
            trigger: TRIGGERS[self.kind],
            mode: self.mode,
            pattern: self.pattern.text.trim().to_owned(),
        }
    }

    pub fn draft_conditions(&self) -> Vec<Condition> {
        let mut list = self.other_conditions.clone();
        list.insert(self.active_condition, self.condition());
        list
    }

    pub fn show_condition(&mut self, mut list: Vec<Condition>, i: usize) {
        let c = list.remove(i);
        self.active_condition = i;
        self.other_conditions = list;
        self.kind = c.trigger as usize;
        self.mode = c.mode;
        self.pattern = rune::TextEdit::new(c.pattern);
        self.trigger_open = false;
        self.mode_open = false;
        self.picker = Default::default();
        self.scan = None;
        self.last = None;
    }

    pub fn add_condition(&mut self) {
        let mut list = self.draft_conditions();
        let next = if list.iter().any(|c| c.trigger == Trigger::Focused) {
            Trigger::FocusedTitle
        } else {
            Trigger::Running
        };
        let i = list.len();
        list.push(Condition {
            trigger: next,
            mode: MatchMode::Contains,
            pattern: String::new(),
        });
        self.show_condition(list, i);
    }

    pub fn remove_condition(&mut self) {
        if self.other_conditions.is_empty() {
            return;
        }
        let list = std::mem::take(&mut self.other_conditions);
        let next = self.active_condition.min(list.len() - 1);
        self.show_condition(list, next)
    }

    pub fn draft_rule(&self) -> Rule {
        let mut list = self.draft_conditions();
        Rule {
            first: list.remove(0),
            any: self.any && !list.is_empty(),
            more: list,
            target: self.target,
            off: self.edit.is_some_and(|i| self.book.rules[i].off),
        }
    }

    pub fn edit_rule(&mut self, i: usize) {
        let r = &self.book.rules[i];
        self.target = r.target;
        self.edit = Some(i);
        self.any = r.any;
        self.show_condition(r.conditions().cloned().collect(), 0);
        self.building = true;
        self.hover = None;
    }
}
