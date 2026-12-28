//! What Margo writes into the settings of the agents. Everything else in them stays as it is.
use super::*;
use serde_json::{Map, json};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Claude,
    Codex,
}

impl Tool {
    pub const ALL: [Self; 2] = [Self::Claude, Self::Codex];

    /// The names of products are the same in every language.
    pub fn name(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Codex => "Codex",
        }
    }

    fn path(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
        }
    }

    fn events(self) -> &'static [&'static str] {
        match self {
            Self::Claude => &[
                "SessionStart",
                "UserPromptSubmit",
                "PreToolUse",
                "PostToolUse",
                "PostToolUseFailure",
                ASKS,
                "Notification",
                "Stop",
                "StopFailure",
                "SessionEnd",
            ],
            Self::Codex => &[
                "SessionStart",
                "UserPromptSubmit",
                "PreToolUse",
                "PostToolUse",
                ASKS,
                "Stop",
                "SessionEnd",
            ],
        }
    }

    /// The folder with its settings. It is there once the tool was used.
    fn folder(self) -> Option<PathBuf> {
        let (own, usual) = match self {
            Self::Claude => ("CLAUDE_CONFIG_DIR", ".claude"),
            Self::Codex => ("CODEX_HOME", ".codex"),
        };
        if cfg!(any(test, feature = "testing")) {
            return None;
        }
        let own = std::env::var_os(own).filter(|v| !v.is_empty());
        own.map(PathBuf::from)
            .or_else(|| Some(std::env::home_dir()?.join(usual)))
            .filter(|folder| folder.is_dir())
    }

    fn file(self) -> Option<PathBuf> {
        let name = match self {
            Self::Claude => "settings.json",
            Self::Codex => "hooks.json",
        };
        Some(self.folder()?.join(name))
    }
}

/// The event that waits for an answer.
const ASKS: &str = "PermissionRequest";
/// What tells the commands of Margo apart from others.
const MARK: &str = ".margo/agents.sock";
/// How many seconds news may take.
const SOON: u64 = 5;

/// Why the settings of an agent were not changed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fault {
    /// The tool was never used here.
    Missing,
    /// The file is not what it should be, so it was left alone.
    Broken,
    Save,
    /// Somebody has a status line already.
    Taken,
}

/// Where Margo listens. Not in the folder with its settings: Windows shows programs from its
/// store, such as the app of Claude, a copy of that one, where nobody listens.
pub fn socket() -> Option<PathBuf> {
    if cfg!(any(test, feature = "testing")) {
        return None;
    }
    Some(std::env::home_dir()?.join(MARK))
}

/// How a command names it. Letters that a shell would change are not worth the risk.
fn address() -> Option<String> {
    let path = socket()?.into_os_string().into_string().ok()?;
    let path = if cfg!(windows) {
        path.replace('\\', "/")
    } else {
        path
    };
    let plain = |c: char| !c.is_control() && !"\"$`%!\\".contains(c);
    path.chars().all(plain).then_some(path)
}

/// The curl of the system with its whole path. Commands run in the folder that an agent works in,
/// and the command prompt of Windows would take a `curl.exe` from there. Not every shell can start
/// a program in quotation marks, so the path has to do without.
fn curl() -> Option<String> {
    let found = if cfg!(windows) {
        let root = std::env::var("SystemRoot").ok()?.replace('\\', "/");
        vec![format!("{root}/System32/curl.exe")]
    } else {
        let folders = [
            "/usr/bin",
            "/usr/local/bin",
            "/opt/homebrew/bin",
            "/run/current-system/sw/bin",
        ];
        folders.map(|f| format!("{f}/curl")).into()
    };
    let plain = |c: char| c.is_ascii_alphanumeric() || "/:._-".contains(c);
    let good = |path: &String| path.chars().all(plain) && Path::new(path).is_file();
    found.into_iter().find(good)
}

/// The command that sends to Margo what the agent tells. It is written so that Bash, `PowerShell`
/// and the command prompt all understand it.
fn command(path: &str, socket: &str, seconds: u64) -> Option<String> {
    let curl = curl()?;
    Some(format!(
        "{curl} -s --noproxy \"*\" --connect-timeout 1 -m {seconds} --unix-socket \"{socket}\" -H \"Content-Type: application/json\" --data-binary \"@-\" http://localhost/{path}"
    ))
}

fn ours(v: &Value) -> bool {
    let command = v["command"].as_str().unwrap_or_default();
    command.contains(MARK) && command.contains("--unix-socket")
}

/// Takes every command of Margo out.
fn without(all: &mut Map<String, Value>) {
    let Some(events) = all.get_mut("hooks").and_then(Value::as_object_mut) else {
        return;
    };
    events.retain(|_, groups| {
        let Some(groups) = groups.as_array_mut() else {
            return true;
        };
        let before = groups.len();
        groups.retain_mut(|group| {
            let Some(hooks) = group.get_mut("hooks").and_then(Value::as_array_mut) else {
                return true;
            };
            let count = hooks.len();
            hooks.retain(|h| !ours(h));
            !(hooks.is_empty() && count > 0)
        });
        !(groups.is_empty() && before > 0)
    });
    if events.is_empty() {
        all.remove("hooks");
    }
}

/// Adds them, after those that are there.
fn with(all: &mut Map<String, Value>, tool: Tool, socket: &str) -> Option<()> {
    without(all);
    let hooks = all.entry("hooks").or_insert_with(|| json!({}));
    let hooks = hooks.as_object_mut()?;
    for event in tool.events() {
        let waits = *event == ASKS;
        let mut hook = json!({
            "type": "command",
            "command": command(tool.path(), socket, if waits { 595 } else { SOON })?,
            "timeout": if waits { 600 } else { 15 },
        });
        // Nothing but a question holds the agent up.
        if tool == Tool::Claude && !waits {
            hook["async"] = true.into()
        }
        let groups = hooks.entry(*event).or_insert_with(|| json!([]));
        groups.as_array_mut()?.push(json!({ "hooks": [hook] }))
    }
    Some(())
}

fn has(all: &Map<String, Value>, socket: &str) -> bool {
    let events = all.get("hooks").and_then(Value::as_object);
    let groups = events.into_iter().flat_map(|e| e.values());
    let mut hooks = groups
        .filter_map(Value::as_array)
        .flatten()
        .filter_map(|g| g["hooks"].as_array())
        .flatten();
    hooks.any(|h| ours(h) && h["command"].as_str().is_some_and(|c| c.contains(socket)))
}

fn read(path: &Path) -> Result<Map<String, Value>, Fault> {
    match std::fs::read(path) {
        Ok(bytes) => {
            // Some editors put a mark in front.
            let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
            if bytes.trim_ascii().is_empty() {
                return Ok(Map::new());
            }
            serde_json::from_slice(bytes).map_err(|_| Fault::Broken)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Map::new()),
        Err(_) => Err(Fault::Broken),
    }
}

fn change(
    path: &Path,
    edit: impl FnOnce(&mut Map<String, Value>) -> Result<(), Fault>,
) -> Result<(), Fault> {
    let old = read(path)?;
    let mut new = old.clone();
    edit(&mut new)?;
    if new == old {
        return Ok(());
    }
    let mut bytes = serde_json::to_vec_pretty(&new).map_err(|_| Fault::Save)?;
    bytes.push(b'\n');
    // The file may be a link to a folder with the settings of many programs.
    let path = std::fs::canonicalize(path).unwrap_or_else(|_| path.into());
    profiles::replace(&path, &bytes).map_err(|_| Fault::Save)
}

pub fn install(tool: Tool) -> Result<(), Fault> {
    let (socket, _) = address().zip(curl()).ok_or(Fault::Save)?;
    let file = tool.file().ok_or(Fault::Missing)?;
    change(&file, |all| with(all, tool, &socket).ok_or(Fault::Broken))
}

pub fn remove(tool: Tool) -> Result<(), Fault> {
    let Some(file) = tool.file() else {
        return Ok(());
    };
    change(&file, |all| {
        without(all);
        Ok(())
    })
}

/// Whether the agents of this tool tell this Margo what they do.
pub fn installed(tool: Tool) -> bool {
    let all = tool.file().and_then(|file| read(&file).ok());
    all.zip(address()).is_some_and(|(all, s)| has(&all, &s))
}

/// The status line of Claude Code is the only one that hears about the limits.
const LINE: &str = "statusLine";

pub fn limits() -> bool {
    let all = Tool::Claude.file().and_then(|file| read(&file).ok());
    let line = all.as_ref().and_then(|all| all.get(LINE));
    let command = line.and_then(|line| line["command"].as_str());
    // Somebody may have put it into a status line of their own.
    command.zip(address()).is_some_and(|(c, s)| c.contains(&s))
}

fn line(all: &mut Map<String, Value>, socket: Option<&str>) -> Result<(), Fault> {
    let own = all.get(LINE).is_some_and(ours);
    match socket {
        Some(_) if all.contains_key(LINE) && !own => return Err(Fault::Taken),
        Some(socket) => {
            let command = command("limits", socket, SOON).ok_or(Fault::Save)?;
            let line = json!({"type": "command", "command": command});
            all.insert(LINE.into(), line);
        }
        None if own => {
            all.remove(LINE);
        }
        None => {}
    }
    Ok(())
}

/// Sends the limits to Margo, unless there is a status line already, or stops that.
pub fn measure(on: bool) -> Result<(), Fault> {
    let file = Tool::Claude.file().ok_or(Fault::Missing)?;
    let socket = address().ok_or(Fault::Save)?;
    change(&file, |all| line(all, on.then_some(&socket)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: &str = "/home/sam/.margo/agents.sock";

    fn object(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    #[test]
    fn odd_groups_stay_as_they_are() {
        let odd = object(json!({"hooks":{"Stop":[5, "x", {"hooks":7}]}}));
        let mut all = odd.clone();
        without(&mut all);
        assert_eq!(all, odd);
    }

    fn theirs() -> Map<String, Value> {
        object(json!({
            "zebra": 1,
            "hooks": {
                "Stop": [{"hooks": [{"type": "command", "command": "ding"}]}],
                "PreToolUse": [{"matcher": "Bash", "hooks": []}]
            },
            "apple": {"b": 1, "a": 2}
        }))
    }

    #[test]
    fn what_others_wrote_stays_as_it_was() {
        for tool in Tool::ALL {
            let mut all = theirs();
            with(&mut all, tool, HERE).unwrap();
            assert!(has(&all, HERE) && !has(&all, "/other/.margo/agents.sock"));
            assert_eq!(all["hooks"]["Stop"][0]["hooks"][0]["command"], "ding");
            // Twice is the same as once.
            let once = all.clone();
            with(&mut all, tool, HERE).unwrap();
            assert_eq!(all, once);
            without(&mut all);
            let same = |all| serde_json::to_string(all).unwrap();
            assert_eq!(same(&all), same(&theirs()));
        }
        let mut none = Map::new();
        with(&mut none, Tool::Claude, HERE).unwrap();
        without(&mut none);
        assert!(none.is_empty());
    }

    #[test]
    fn only_a_question_holds_the_agent_up() {
        let mut all = Map::new();
        with(&mut all, Tool::Claude, HERE).unwrap();
        for (event, groups) in all["hooks"].as_object().unwrap() {
            let waits = groups[0]["hooks"][0]["async"] != true;
            assert_eq!(waits, event == ASKS, "{event}");
        }
    }

    #[test]
    fn a_command_goes_through_the_socket_only() {
        let all = command("claude", HERE, SOON).unwrap();
        // Not one that lies in the folder of a project.
        assert!(Path::new(all.split(' ').next().unwrap()).is_absolute());
        assert!(ours(&json!({ "command": all })));
        // A proxy would send it elsewhere.
        assert!(all.contains("--noproxy") && all.contains(&format!("--unix-socket \"{HERE}\"")));
    }

    #[test]
    fn a_status_line_of_somebody_is_left_alone() {
        let mut all = object(json!({"statusLine": {"command": "mine"}}));
        assert_eq!(line(&mut all, Some(HERE)), Err(Fault::Taken));
        line(&mut all, None).unwrap();
        assert_eq!(all["statusLine"]["command"], "mine");
        let mut all = Map::new();
        line(&mut all, Some(HERE)).unwrap();
        assert!(ours(&all["statusLine"]));
        line(&mut all, None).unwrap();
        assert!(all.is_empty());
    }

    #[test]
    fn a_file_that_cannot_be_read_is_not_written() {
        let folder = std::env::temp_dir().join(format!("margo-agents-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("settings.json");
        for bad in ["{ // comment\n}", "[1]"] {
            std::fs::write(&path, bad).unwrap();
            let done = change(&path, |all| {
                with(all, Tool::Claude, "k").ok_or(Fault::Broken)
            });
            assert_eq!(done, Err(Fault::Broken));
            assert_eq!(std::fs::read_to_string(&path).unwrap(), bad);
        }
        std::fs::remove_dir_all(&folder).unwrap()
    }
}
