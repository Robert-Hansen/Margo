//! What coding agents on this computer do and ask. Claude Code and Codex run a small command
//! when something happens, which tells Margo on this computer only. A request for permission
//! waits until somebody answers it here or in the terminal.
mod door;
mod sample;
mod setup;

use door::Door;
pub use door::Shut;
pub use setup::{Fault, Tool};

use margo_platform::*;
use serde_json::Value;
use std::{
    collections::HashMap,
    path::Path,
    sync::{Arc, Mutex, mpsc},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub type Shared = Arc<Mutex<Agents>>;

/// So many steps of one agent are kept.
const STEPS: usize = 30;
/// An agent that said nothing for this long was closed without a word.
const GONE: i64 = 12 * 60 * 60;
/// Nobody reads more than this on a display, so the terminal asks.
const LONG: usize = 60_000;
/// A finger that was on its way already must not answer a question that just came up.
pub const CALM: Duration = Duration::from_millis(600);

/// Seconds since 1970, as all times here are.
pub fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.unwrap_or_default().as_secs() as i64
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum State {
    /// It was started and waits for its first task.
    #[default]
    Ready,
    Working,
    /// It waits for somebody at the computer.
    Waiting,
    Done,
    Failed,
}

/// What an agent does with a tool.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Run,
    Read,
    Write,
    Search,
    Web,
    Other,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Step {
    pub act: Act,
    /// A file, a command or a name.
    pub what: String,
    pub at: i64,
    /// When it ended, and whether it worked.
    pub end: Option<(i64, bool)>,
    /// Tells its end apart from that of others which run at the same time.
    call: String,
}

/// One agent in one folder.
#[derive(Clone, PartialEq, Debug)]
pub struct Session {
    pub id: String,
    pub tool: Tool,
    /// The name of its folder.
    pub name: String,
    pub state: State,
    /// Since when it is like that.
    pub since: i64,
    pub steps: Vec<Step>,
    seen: i64,
}

/// A request for permission. The agent waits for the answer.
#[derive(Clone)]
pub struct Ask {
    pub id: u64,
    pub session: String,
    pub act: Act,
    /// All of it. Nobody should allow what they cannot read.
    pub what: String,
    pub folder: String,
    pub at: i64,
    answer: mpsc::Sender<bool>,
}

/// How much of a limit is used, in percent, and when it starts again.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Limit {
    pub used: f32,
    pub again: i64,
}

/// The card at the side of the display, among the widgets that show a question.
pub const CARD: u64 = u64::MAX;

/// What hides the widgets on the display.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Cover {
    #[default]
    Nothing,
    /// Something that goes away with a touch, or by itself.
    Over,
    /// Another page.
    Page,
}

/// A question that a widget shows.
struct Shown {
    ask: u64,
    /// Whether all of it was on the screen.
    whole: bool,
    /// Since when it is like that.
    since: Instant,
}

#[derive(Default)]
pub struct Agents {
    pub sessions: Vec<Session>,
    pub asks: Vec<Ask>,
    /// The limits for five hours and for a week.
    pub limits: [Option<Limit>; 2],
    /// The agent that is open in a widget. Without a name it is the list, although one asks.
    pub open: HashMap<u64, String>,
    /// Which agents tell Margo what they do, and whether the limits are told too.
    pub told: [bool; 2],
    pub measured: bool,
    /// Why the last change of their settings failed.
    pub fault: Option<Fault>,
    pub loaded: bool,
    /// Why the door did not open.
    pub shut: Option<Shut>,
    door: Option<Door>,
    /// Whether somebody can see and answer a question now.
    seen: bool,
    /// Questions come up on any screen, on a card that nothing hides.
    cards: bool,
    serial: u64,
    /// The question that each widget shows.
    shown: HashMap<u64, Shown>,
    cover: Cover,
}

/// The text at one of these places.
fn text(v: &Value, names: &[&str]) -> String {
    let found = names.iter().find_map(|n| v[*n].as_str());
    found.unwrap_or_default().trim().to_owned()
}

/// The last part of a path from any system.
fn last(path: &str) -> &str {
    let path = path.trim_end_matches(['/', '\\']);
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// What a tool does, and all of what it does it with.
fn describe(tool: &str, input: &Value) -> (Act, String) {
    let file = || text(input, &["file_path", "notebook_path", "path"]);
    match tool {
        "Bash" | "PowerShell" | "shell" => (Act::Run, text(input, &["command"])),
        "Read" => (Act::Read, file()),
        "Edit" | "Write" | "MultiEdit" | "NotebookEdit" => (Act::Write, file()),
        "apply_patch" => (Act::Write, text(input, &["command", "patch", "input"])),
        "Grep" | "Glob" => (Act::Search, text(input, &["pattern"])),
        "WebFetch" | "WebSearch" => (Act::Web, text(input, &["url", "query"])),
        "Agent" | "Task" => (Act::Other, text(input, &["description"])),
        _ => {
            // Tools of others are called `mcp__server__tool`.
            let name = tool.rsplit("__").next().unwrap_or(tool);
            (Act::Other, name.replace('_', " "))
        }
    }
}

/// The same in few words, for a list.
fn brief(act: Act, input: &Value, what: &str) -> String {
    let what = match act {
        Act::Run => {
            let about = text(input, &["description"]);
            if about.is_empty() { what.into() } else { about }
        }
        Act::Read | Act::Write => {
            let first = what.lines().next().unwrap_or_default();
            last(first).into()
        }
        _ => what.to_owned(),
    };
    let line = what.split_whitespace().collect::<Vec<_>>().join(" ");
    line.chars().take(160).collect()
}

/// Questions and plans need more than a yes, so they are answered in the terminal.
fn needs_words(tool: &str) -> bool {
    matches!(tool, "AskUserQuestion" | "ExitPlanMode")
}

impl Agents {
    /// Reads from the settings of the agents what they tell.
    pub fn load(&mut self) {
        self.loaded = true;
        self.told = Tool::ALL.map(setup::installed);
        self.measured = setup::limits()
    }

    /// Lets the agents of a tool tell Margo what they do, or not any more.
    pub fn tell(&mut self, tool: Tool, on: bool) {
        self.fault = if on {
            setup::install(tool).err()
        } else {
            setup::remove(tool).err()
        };
        self.load();
    }

    /// The same for the limits, which only the status line of Claude Code knows.
    pub fn measure(&mut self, on: bool) {
        self.fault = setup::measure(on).err();
        if !on {
            self.limits = [None; 2]
        }
        self.load();
    }

    /// Whether any agent tells something.
    pub fn used(&self) -> bool {
        self.told != [false; 2] || self.measured
    }

    pub fn session(&self, id: &str) -> Option<&Session> {
        self.sessions.iter().find(|s| s.id == id)
    }

    /// What this agent asks, the oldest first.
    pub fn ask(&self, session: &str) -> Option<&Ask> {
        self.asks.iter().find(|a| a.session == session)
    }

    /// Those that wait first, then those that work, then what is over.
    pub fn sorted(&self) -> Vec<&Session> {
        let mut all: Vec<_> = self.sessions.iter().collect();
        let place = |s: &Session| match s.state {
            _ if self.ask(&s.id).is_some() => 0,
            State::Waiting => 1,
            State::Working => 2,
            _ => 3,
        };
        all.sort_by_key(|s| (place(s), -s.since));
        all
    }

    /// Remembers which question a widget shows now, and whether all of it is on the screen.
    pub fn show(&mut self, widget: u64, now: Option<(u64, bool)>) {
        let Some((ask, whole)) = now else {
            self.shown.remove(&widget);
            return;
        };
        let old = self.shown.get(&widget).filter(|s| s.ask == ask);
        // What was read stays read.
        if old.is_none_or(|old| whole && !old.whole) {
            let since = Instant::now();
            self.shown.insert(widget, Shown { ask, whole, since });
        }
    }

    /// Says what hides the widgets now. The touch that takes it away must not answer what comes up
    /// below, and what waits below another page is better asked in the terminal.
    pub fn cover(&mut self, cover: Cover) {
        if self.cover != cover {
            self.cover = cover;
            for shown in self.shown.values_mut() {
                shown.since = Instant::now()
            }
        }
        if cover == Cover::Page {
            self.shown.retain(|widget, _| *widget == CARD);
            if !self.cards {
                self.asks.clear()
            }
        }
    }

    /// Whether all of this question was on the screen.
    pub fn read(&self, widget: u64, ask: u64) -> bool {
        let shown = self.shown.get(&widget);
        shown.is_some_and(|s| s.ask == ask && s.whole)
    }

    /// Answers a question that this widget shows for a while. Only one that was there to read as a
    /// whole can be allowed.
    pub fn answer(&mut self, widget: u64, ask: u64, yes: bool) {
        let shown = self.shown.get(&widget).filter(|s| s.ask == ask);
        let shown = shown.filter(|_| widget == CARD || self.cover == Cover::Nothing);
        if !shown.is_some_and(|s| (s.whole || !yes) && s.since.elapsed() >= CALM) {
            return;
        }
        let Some(i) = self.asks.iter().position(|a| a.id == ask) else {
            return;
        };
        let ask = self.asks.remove(i);
        // Nobody listens any more when it was answered in the terminal just now.
        let _ = ask.answer.send(yes);
        if let Some(s) = self.sessions.iter_mut().find(|s| s.id == ask.session) {
            s.turn(State::Working)
        }
    }

    /// Forgets a request that is not answered here. If it still waits, the terminal asks.
    pub fn leave(&mut self, id: u64) {
        self.asks.retain(|a| a.id != id)
    }

    /// Forgets the agents that were closed without a word.
    fn tidy(&mut self) {
        let old = now() - GONE;
        self.sessions.retain(|s| s.seen > old)
    }

    /// The place of a session, which begins with the first word from it.
    fn place(&mut self, id: &str, tool: Tool, folder: &str) -> usize {
        if let Some(i) = self.sessions.iter().position(|s| s.id == id) {
            return i;
        }
        self.sessions.push(Session {
            id: id.into(),
            tool,
            name: last(folder).into(),
            state: State::Ready,
            since: now(),
            steps: Vec::new(),
            seen: 0,
        });
        self.sessions.len() - 1
    }

    /// Takes in what an agent told. With a request for permission it returns where the answer
    /// will come from.
    fn hear(&mut self, tool: Tool, v: &Value) -> Option<(u64, mpsc::Receiver<bool>)> {
        let id = text(v, &["session_id"]);
        let event = text(v, &["hook_event_name"]);
        if id.is_empty() {
            return None;
        }
        if event == "SessionEnd" {
            self.sessions.retain(|s| s.id != id);
            self.asks.retain(|a| a.session != id);
            self.open.retain(|_, open| *open != id);
            return None;
        }
        let i = self.place(&id, tool, &text(v, &["cwd"]));
        let s = &mut self.sessions[i];
        s.seen = now();
        let (name, input) = (text(v, &["tool_name"]), &v["tool_input"]);
        let call = text(v, &["tool_use_id"]);
        match event.as_str() {
            "UserPromptSubmit" => {
                s.steps.clear();
                s.turn(State::Working)
            }
            "PreToolUse" => {
                let (act, what) = describe(&name, input);
                s.begin(act, brief(act, input, &what), call);
                s.turn(if needs_words(&name) {
                    State::Waiting
                } else {
                    State::Working
                })
            }
            "PostToolUse" | "PostToolUseFailure" => {
                s.finish(&call, event == "PostToolUse");
                s.turn(State::Working);
                // It ran, so somebody allowed it in the terminal.
                let what = request(&name, input).1;
                self.asks.retain(|a| a.session != id || a.what != what)
            }
            "PermissionRequest" if !needs_words(&name) => {
                s.turn(State::Waiting);
                let (act, what) = request(&name, input);
                let hidden = self.cover == Cover::Page && !self.cards;
                if !self.seen || hidden || what.len() > LONG {
                    return None;
                }
                // Whoever looks at the list sees the question again.
                self.open.retain(|_, open| !open.is_empty());
                let (answer, wait) = mpsc::channel();
                self.serial += 1;
                self.asks.push(Ask {
                    id: self.serial,
                    session: id,
                    act,
                    what,
                    folder: text(v, &["cwd"]),
                    at: now(),
                    answer,
                });
                return Some((self.serial, wait));
            }
            "PermissionRequest" => s.turn(State::Waiting),
            "Notification" if text(v, &["notification_type"]) == "permission_prompt" => {
                s.turn(State::Waiting)
            }
            // It waits for the next words, even if nobody heard its end.
            "Notification" if text(v, &["notification_type"]) == "idle_prompt" => {
                if matches!(s.state, State::Working | State::Waiting) {
                    s.turn(State::Done)
                }
            }
            "Stop" | "StopFailure" => {
                let good = event == "Stop";
                s.turn(if good { State::Done } else { State::Failed });
                for step in s.steps.iter_mut().filter(|s| s.end.is_none()) {
                    step.end = Some((now(), good))
                }
                self.asks.retain(|a| a.session != id)
            }
            _ => {}
        }
        None
    }

    /// Takes in what the status line knows about the limits.
    fn hear_limits(&mut self, v: &Value) {
        let read = |name: &str| {
            let v = &v["rate_limits"][name];
            let limit = Limit {
                used: v["used_percentage"].as_f64()? as f32,
                again: v["resets_at"].as_i64()?,
            };
            limit.used.is_finite().then_some(limit)
        };
        for (old, name) in self.limits.iter_mut().zip(["five_hour", "seven_day"]) {
            // Before its first answer an agent does not know them.
            if let Some(new) = read(name).filter(|new| *old != Some(*new)) {
                *old = Some(new);
            }
        }
    }
}

/// What somebody is asked to allow: first what matters most, then everything else that the
/// tool was given. Only what stands there already is left out.
fn request(name: &str, input: &Value) -> (Act, String) {
    let (act, what) = describe(name, input);
    // A tool of others is only known by its whole name.
    let first = if act == Act::Other || what.is_empty() {
        name
    } else {
        &what
    };
    let mut all = first.to_owned();
    let edits = act == Act::Write && name != "apply_patch";
    for (key, value) in input.as_object().into_iter().flatten() {
        match value {
            Value::Array(list) if edits && key == "edits" => {
                for edit in list {
                    match edit.as_object() {
                        Some(edit) => edit.iter().for_each(|(k, v)| add(&mut all, k, v, true)),
                        None => add(&mut all, key, edit, false),
                    }
                }
            }
            Value::String(text) if !text.is_empty() && text.trim() == first => {}
            _ => add(&mut all, key, value, edits),
        }
    }
    (act, all)
}

/// Adds one thing that a tool was given. Lines that go and those that come stand there as in a
/// comparison.
fn add(all: &mut String, key: &str, value: &Value, edits: bool) {
    let mark = match key {
        "old_string" | "old_source" if edits => '-',
        "new_string" | "new_source" | "content" if edits => '+',
        _ => ' ',
    };
    match value.as_str() {
        // Nothing at all is a change too: it empties the file.
        Some("") => all.push_str(&format!("\n{key}: \"\"")),
        Some(text) if mark != ' ' => {
            for line in text.lines() {
                all.push_str(&format!("\n{mark} {line}"))
            }
        }
        Some(text) => all.push_str(&format!("\n{key}: {text}")),
        None => all.push_str(&format!("\n{key}: {value}")),
    }
}

impl Session {
    fn turn(&mut self, state: State) {
        if self.state != state {
            self.state = state;
            self.since = now()
        }
    }

    fn begin(&mut self, act: Act, what: String, call: String) {
        // It may be told twice.
        if !call.is_empty() && self.steps.iter().any(|s| s.call == call) {
            return;
        }
        if self.steps.len() == STEPS {
            self.steps.remove(0);
        }
        self.steps.push(Step {
            act,
            what,
            at: now(),
            end: None,
            call,
        })
    }

    fn finish(&mut self, call: &str, good: bool) {
        let mut steps = self.steps.iter_mut().rev();
        if let Some(step) = steps.find(|s| s.call == call && s.end.is_none()) {
            step.end = Some((now(), good))
        }
    }
}

/// Opens the door while there is a widget for it, and closes it otherwise. A question comes here
/// only while that widget is in view, or with `cards` on any screen. All others are left to the
/// terminal.
pub fn follow(shared: &Shared, wanted: bool, seen: bool, cards: bool) {
    let mut a = shared.lock().unwrap();
    let seen = seen || wanted && cards;
    a.cards = cards;
    if !a.loaded && wanted {
        a.load()
    }
    a.tidy();
    a.seen = seen;
    if !seen {
        a.asks.clear();
        a.shown.clear()
    }
    let wanted = wanted && a.used();
    if wanted == a.door.is_some() {
        return;
    }
    if wanted {
        let path = setup::socket().ok_or(std::io::ErrorKind::NotFound.into());
        match path.and_then(|path| Door::open(path, shared.clone())) {
            Ok(door) => (a.door, a.shut) = (Some(door), None),
            Err(e) => a.shut = Some(Shut::why(&e)),
        }
    } else {
        a.door = None;
        // Without a widget nobody could answer, so the terminal asks as always.
        a.asks.clear();
        a.sessions.clear();
        a.open.clear();
    }
}

#[cfg(test)]
mod tests;
