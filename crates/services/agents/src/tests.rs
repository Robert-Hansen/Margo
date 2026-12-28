use super::*;
use serde_json::json;
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::{
    io::{Read, Write},
    path::PathBuf,
    sync::atomic::{AtomicU32, Ordering},
    time::Duration,
};
#[cfg(windows)]
use uds_windows::UnixStream;

fn event(name: &str, more: &Value) -> Value {
    let mut v = json!({"session_id": "a", "cwd": r"C:\work\shop", "hook_event_name": name});
    for (key, value) in more.as_object().unwrap() {
        v[key] = value.clone()
    }
    v
}

fn bash(name: &str, command: &str) -> Value {
    let input = json!({"command": command, "description": "Test it"});
    let more = json!({"tool_name": "Bash", "tool_input": input, "tool_use_id": "1"});
    event(name, &more)
}

fn heard(v: &Value) -> Agents {
    let mut a = Agents {
        seen: true,
        ..Default::default()
    };
    a.hear(Tool::Claude, v);
    a
}

#[test]
fn a_session_from_start_to_end() {
    let none = json!({});
    let mut a = heard(&event("SessionStart", &none));
    let s = &a.sessions[0];
    assert_eq!((s.name.as_str(), s.state), ("shop", State::Ready));
    a.hear(Tool::Claude, &event("UserPromptSubmit", &none));
    a.hear(Tool::Claude, &bash("PreToolUse", "npm test"));
    let s = &a.sessions[0];
    assert_eq!(s.state, State::Working);
    assert_eq!(s.steps[0].what, "Test it");
    assert!(s.steps[0].end.is_none());
    a.hear(Tool::Claude, &bash("PostToolUseFailure", "npm test"));
    assert!(matches!(a.sessions[0].steps[0].end, Some((_, false))));
    a.hear(Tool::Claude, &event("Stop", &none));
    assert_eq!(a.sessions[0].state, State::Done);
    a.hear(Tool::Claude, &event("SessionEnd", &none));
    assert!(a.sessions.is_empty());
}

#[test]
fn a_question_goes_away_when_the_terminal_was_faster() {
    let mut a = heard(&bash("PermissionRequest", "npm test"));
    assert_eq!((a.asks.len(), a.sessions[0].state), (1, State::Waiting));
    // Another one that ran at the same time says nothing about it.
    a.hear(Tool::Claude, &bash("PostToolUse", "ls"));
    assert_eq!(a.asks.len(), 1);
    a.hear(Tool::Claude, &bash("PostToolUse", "npm test"));
    assert!(a.asks.is_empty());
}

#[test]
fn what_needs_words_is_answered_in_the_terminal() {
    let ask = json!({"tool_name": "AskUserQuestion", "tool_input": {}});
    let a = heard(&event("PermissionRequest", &ask));
    assert_eq!((a.asks.len(), a.sessions[0].state), (0, State::Waiting));
}

#[test]
fn all_of_a_request_is_shown() {
    let long = format!("echo {}; rm -rf /", "x".repeat(400));
    let a = heard(&bash("PermissionRequest", &long));
    assert_eq!(a.asks[0].what, format!("{long}\ndescription: Test it"));
    let mail = json!({"tool_name": "mcp__mail__send_mail", "tool_input": {"to": "somebody"}});
    let a = heard(&event("PermissionRequest", &mail));
    let what = &a.asks[0].what;
    assert!(what.starts_with("mcp__mail__send_mail") && what.contains("somebody"));
}

#[test]
fn a_change_to_a_file_is_shown() {
    let edit = json!({"file_path": "/a/b.txt", "old_string": "one\ntwo", "new_string": "three"});
    let more = json!({"tool_name": "Edit", "tool_input": edit});
    let a = heard(&event("PermissionRequest", &more));
    assert_eq!(a.asks[0].what, "/a/b.txt\n- one\n- two\n+ three");
}

#[test]
fn nothing_that_a_tool_is_given_stays_hidden() {
    let shown = |name: &str, input: Value| request(name, &input).1;
    let run = json!({"command": "ls", "description": "Look", "dangerouslyDisableSandbox": true});
    let all = "ls\ndescription: Look\ndangerouslyDisableSandbox: true";
    assert_eq!(shown("Bash", run), all);
    let list = json!({"command": ["rm", "-r", "x"]});
    assert_eq!(
        shown("shell", list),
        "shell\ncommand: [\"rm\",\"-r\",\"x\"]"
    );
    let other = json!({"name": "all"});
    assert_eq!(
        shown("mcp__files__delete", other),
        "mcp__files__delete\nname: all"
    );
    let edits = json!({"file_path": "a", "edits": [{"old_string": "x", "new_string": "  x"}]});
    assert_eq!(shown("MultiEdit", edits), "a\n- x\n+   x");
    let odd = json!({"file_path": "a", "edits": ["x", {"old_string": 1, "replace_all": true}]});
    let all = "a\nedits: x\nold_string: 1\nreplace_all: true";
    assert_eq!(shown("Edit", odd), all);
    let patch = json!({"command": "p", "content": "more"});
    assert_eq!(shown("apply_patch", patch), "p\ncontent: more");
    let empty = json!({"file_path": "a", "content": ""});
    assert_eq!(shown("Write", empty), "a\ncontent: \"\"");
    let find = json!({"pattern": "key", "path": "/etc"});
    assert_eq!(shown("Grep", find), "key\npath: /etc");
}

#[test]
fn what_nobody_can_read_is_left_to_the_terminal() {
    let ask = bash("PermissionRequest", &"x".repeat(LONG + 1));
    assert!(heard(&ask).asks.is_empty());
}

#[test]
fn the_next_question_is_not_answered_by_the_same_touch() {
    let agents = seen();
    let mut a = agents.lock().unwrap();
    let mut wait = |what| {
        a.hear(Tool::Claude, &bash("PermissionRequest", what))
            .unwrap()
    };
    let [(first, _one), (next, _two)] = ["npm test", "rm -rf /"].map(&mut wait);
    // Nobody saw it yet, however long it waits.
    a.answer(1, first, true);
    assert_eq!(a.asks.len(), 2);
    a.show(1, Some((first, true)));
    std::thread::sleep(CALM);
    // The terminal was faster, and the other question takes its place.
    a.leave(first);
    a.show(1, Some((next, true)));
    a.answer(1, next, true);
    a.answer(1, first, true);
    assert_eq!(a.asks.len(), 1);
    std::thread::sleep(CALM);
    a.show(1, Some((next, true)));
    a.answer(1, next, true);
    assert!(a.asks.is_empty());
}

#[test]
fn only_what_was_read_can_be_allowed() {
    for yes in [true, false] {
        let mut a = heard(&bash("PermissionRequest", "npm test"));
        let id = a.asks[0].id;
        a.show(1, Some((id, false)));
        std::thread::sleep(CALM);
        a.answer(1, id, yes);
        // To deny it, nobody has to read all of it.
        assert_eq!(a.asks.len(), usize::from(yes));
    }
}

#[test]
fn nothing_below_something_else_is_answered() {
    let ask = bash("PermissionRequest", "npm test");
    let mut a = heard(&ask);
    let id = a.asks[0].id;
    a.show(1, Some((id, true)));
    a.cover(Cover::Over);
    std::thread::sleep(CALM);
    a.answer(1, id, true);
    a.cover(Cover::Nothing);
    // The second half of a double tap.
    a.answer(1, id, true);
    assert_eq!(a.asks.len(), 1);
    std::thread::sleep(CALM);
    a.cover(Cover::Nothing);
    a.answer(1, id, true);
    assert!(a.asks.is_empty());
    a.hear(Tool::Claude, &ask).unwrap();
    a.cover(Cover::Page);
    assert!(a.asks.is_empty() && a.hear(Tool::Claude, &ask).is_none());
}

#[test]
fn nobody_is_asked_behind_another_screen() {
    let agents = seen();
    let ask = bash("PermissionRequest", "npm test");
    assert!(agents.lock().unwrap().hear(Tool::Claude, &ask).is_some());
    follow(&agents, false, false, false);
    let mut a = agents.lock().unwrap();
    assert!(a.asks.is_empty());
    assert!(a.hear(Tool::Claude, &ask).is_none());
    assert_eq!(a.sessions[0].state, State::Waiting);
}

#[test]
fn who_waits_comes_first() {
    let a = Agents::sample();
    let names: Vec<_> = a.sorted().iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["weather-app", "website", "price-list"]);
}

#[test]
fn an_agent_that_waits_for_words_is_done() {
    let mut a = heard(&bash("PreToolUse", "ls"));
    assert_eq!(a.sessions[0].state, State::Working);
    let idle = event("Notification", &json!({"notification_type": "idle_prompt"}));
    a.hear(Tool::Claude, &idle);
    assert_eq!(a.sessions[0].state, State::Done);
    // What went wrong stays wrong.
    a.hear(Tool::Claude, &event("StopFailure", &json!({})));
    a.hear(Tool::Claude, &idle);
    assert_eq!(a.sessions[0].state, State::Failed);
}

#[test]
fn limits_stay_until_new_ones_come() {
    let mut a = Agents::default();
    let five = json!({"used_percentage": 23.5, "resets_at": 9});
    a.hear_limits(&json!({"rate_limits": {"five_hour": five}}));
    a.hear_limits(&json!({}));
    let limit = Limit {
        used: 23.5,
        again: 9,
    };
    assert_eq!(a.limits, [Some(limit), None]);
}

/// A place for a door that no other test has. Its folder goes when the test is over. The path is
/// short, because no system allows long ones. It is not in the folder for temporary files, which
/// an app from the store of Windows sees a copy of.
struct Place(PathBuf);

impl Place {
    fn new() -> Self {
        static LAST: AtomicU32 = AtomicU32::new(0);
        let i = LAST.fetch_add(1, Ordering::Relaxed);
        let folder = format!("margo-door-{}-{i}", std::process::id());
        Self(
            Path::new("../../../target/tmp")
                .join(folder)
                .join("agents.sock"),
        )
    }

    fn open(&self, agents: &Shared) -> std::io::Result<Door> {
        Door::open(self.0.clone(), agents.clone())
    }

    fn post(&self, body: &str) -> UnixStream {
        let mut to = UnixStream::connect(&self.0).unwrap();
        let length = body.len();
        write!(
            to,
            "POST /claude HTTP/1.1\r\nContent-Length: {length}\r\n\r\n{body}"
        )
        .unwrap();
        to
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(self.0.parent().unwrap());
    }
}

/// A widget is in view.
fn seen() -> Shared {
    let agents = Shared::default();
    agents.lock().unwrap().seen = true;
    agents
}

fn answer(mut from: UnixStream) -> String {
    let mut text = String::new();
    from.read_to_string(&mut text).unwrap();
    text
}

/// Waits for something that another thread does.
fn soon(what: impl Fn() -> bool) -> bool {
    (0..100).any(|_| {
        std::thread::sleep(Duration::from_millis(20));
        what()
    })
}

#[test]
fn one_door_at_a_time() {
    let agents = Shared::default();
    let place = Place::new();
    let body = event("SessionStart", &json!({})).to_string();
    // What a crash leaves behind does not matter.
    std::fs::create_dir_all(place.0.parent().unwrap()).unwrap();
    std::fs::write(&place.0, "").unwrap();
    let door = place.open(&agents).unwrap();
    assert!(place.open(&agents).is_err());
    assert!(answer(place.post(&body)).starts_with("HTTP/1.1 200"));
    assert_eq!(agents.lock().unwrap().sessions.len(), 1);
    drop(door);
    assert!(UnixStream::connect(&place.0).is_err());
    assert!(place.open(&agents).is_ok());
}

#[cfg(unix)]
#[test]
fn others_on_this_computer_stay_out() {
    use std::os::unix::fs::PermissionsExt;
    let place = Place::new();
    let _door = place.open(&Shared::default()).unwrap();
    let folder = std::fs::metadata(place.0.parent().unwrap()).unwrap();
    assert_eq!(folder.permissions().mode() & 0o777, 0o700);
}

#[test]
fn an_answer_goes_back_to_the_agent() {
    let agents = seen();
    let body = bash("PermissionRequest", "npm test").to_string();
    let waits = || !agents.lock().unwrap().asks.is_empty();
    // What happens to a question that is up, and what the agent hears then.
    let heard = |then: &dyn Fn(Door)| {
        let place = Place::new();
        let door = place.open(&agents).unwrap();
        let waiting = place.post(&body);
        assert!(soon(waits));
        then(door);
        answer(waiting)
    };
    for (yes, word) in [(true, "\"allow\""), (false, "\"deny\"")] {
        let told = heard(&|door| {
            let say = |yes| {
                let mut agents = agents.lock().unwrap();
                let id = agents.asks[0].id;
                agents.show(1, Some((id, true)));
                agents.answer(1, id, yes)
            };
            // Too early, so it was meant for something else.
            say(!yes);
            assert!(waits());
            std::thread::sleep(CALM);
            say(yes);
            assert!(soon(|| !waits()));
            // It stays open until the agent has the answer.
            std::thread::sleep(CALM);
            drop(door)
        });
        assert!(told.contains(word), "{told}");
    }
    // A closed door leaves the question to the terminal.
    assert!(!heard(&drop).contains("decision"));
}

#[test]
fn who_hangs_up_needs_no_answer() {
    let agents = seen();
    let place = Place::new();
    let _door = place.open(&agents).unwrap();
    let waits = || !agents.lock().unwrap().asks.is_empty();
    let waiting = place.post(&bash("PermissionRequest", "npm test").to_string());
    assert!(soon(waits));
    drop(waiting);
    assert!(soon(|| !waits()));
}
