//! Screens that others made. They lie in the folder `screens` of the project on GitHub, so there
//! is no server and no account. Nothing is asked before somebody opens the page.
use margo_platform::telemetry;
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc::{self, Receiver, Sender, TryRecvError},
    },
    time::{Duration, Instant},
};

/// So many screens are read at the same time.
const AT_ONCE: usize = 4;
/// More would make the page slow, and the list is made by hand.
const MOST: usize = 200;
/// The page asks again after so long.
const FRESH: Duration = Duration::from_hours(1);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Group {
    Work,
    Gaming,
    Home,
    Streaming,
}

/// A text in some languages, English at least.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
pub struct Text(BTreeMap<String, String>);

impl Text {
    pub fn read(&self, language: &str) -> &str {
        let text = self.0.get(language).or_else(|| self.0.get("en-US"));
        text.map_or("", String::as_str)
    }

    fn fits(&self, most: usize) -> bool {
        let fits = |t: &String| !t.trim().is_empty() && t.chars().count() <= most;
        self.0.contains_key("en-US") && self.0.values().all(fits)
    }
}

/// A line of the list.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
pub struct Entry {
    /// The name of its file, without the end.
    pub file: String,
    pub group: Group,
    pub name: Text,
    pub about: Text,
}

impl Entry {
    fn fits(&self) -> bool {
        let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
        let file = !self.file.is_empty() && self.file.len() <= 40;
        file && self.file.bytes().all(plain) && self.name.fits(32) && self.about.fits(400)
    }
}

/// The lines that can be shown. A newer list may have some that this version does not know.
pub fn list(json: &str) -> Option<Vec<Entry>> {
    let lines: Vec<serde_json::Value> = serde_json::from_str(json).ok()?;
    let lines = lines.into_iter().take(MOST);
    let known = lines.filter_map(|line| serde_json::from_value::<Entry>(line).ok());
    Some(known.filter(Entry::fits).collect())
}

pub enum Answer {
    /// None when the list could not be read.
    List(Option<Vec<Entry>>),
    /// A screen by its place in the list.
    Screen(usize, Option<String>),
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Step {
    #[default]
    New,
    Asking,
    Failed,
    Here,
}

#[derive(Default)]
pub struct State {
    pub step: Step,
    answers: Option<Receiver<Answer>>,
    at: Option<Instant>,
}

impl State {
    /// Asks for the list and its screens, unless they are here and fresh. Says whether it asks.
    pub fn ask(&mut self) -> bool {
        let fresh = self.at.is_none_or(|at| at.elapsed() < FRESH);
        let done = self.step == Step::Here && fresh;
        if self.answers.is_some() || self.step == Step::Asking || done {
            return false;
        }
        let Some(folder) = margo_version::repository().and_then(folder) else {
            self.step = Step::Failed;
            return false;
        };
        self.step = Step::Asking;
        if cfg!(any(test, feature = "testing")) {
            return true;
        }
        let (send, receive) = mpsc::channel();
        let started = std::thread::Builder::new()
            .name("others".into())
            .spawn(move || read(&folder, &send));
        if started.is_ok() {
            self.answers = Some(receive);
            self.at = Some(Instant::now())
        } else {
            self.step = Step::Failed
        }
        true
    }

    /// Asks again for everything, although the list is here.
    pub fn again(&mut self) {
        if self.answers.is_none() {
            self.step = Step::New;
            self.ask();
        }
    }

    /// Whether something is still on its way.
    pub fn busy(&self) -> bool {
        self.answers.is_some()
    }

    /// The next answer, if there is one.
    pub fn poll(&mut self) -> Option<Answer> {
        match self.answers.as_ref()?.try_recv() {
            Ok(answer) => {
                if let Answer::List(list) = &answer {
                    self.step = if list.is_some() {
                        Step::Here
                    } else {
                        Step::Failed
                    }
                }
                Some(answer)
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.answers = None;
                if self.step == Step::Asking {
                    self.step = Step::Failed
                }
                None
            }
        }
    }
}

/// Where the files are, for a project on GitHub.
fn folder(repository: &str) -> Option<String> {
    let project = repository.strip_prefix("https://github.com/")?;
    let project = project.trim_end_matches('/');
    Some(format!(
        "https://raw.githubusercontent.com/{project}/HEAD/screens"
    ))
}

fn fetch(folder: &str, file: &str) -> Option<String> {
    let url = format!("{folder}/{file}.json");
    telemetry::fetch(&margo_version::agent(), &["-f"], &url)
}

fn read(folder: &str, send: &Sender<Answer>) {
    let entries = fetch(folder, "list").and_then(|json| list(&json));
    if entries.is_none() {
        margo_log::info("others", "Could not read the list of screens")
    }
    let files: Vec<_> = entries.iter().flatten().map(|e| e.file.clone()).collect();
    if send.send(Answer::List(entries)).is_err() {
        return;
    }
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..AT_ONCE.min(files.len()) {
            scope.spawn(|| {
                while let Some((i, file)) = {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    files.get(i).map(|file| (i, file))
                } {
                    // Nobody waits any more.
                    if send.send(Answer::Screen(i, fetch(folder, file))).is_err() {
                        return;
                    }
                }
            });
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(file: &str, group: &str) -> String {
        format!(
            r#"{{"file":"{file}","group":"{group}","name":{{"en-US":"Desk","da-DK":"Bord"}},"about":{{"en-US":"A desk."}}}}"#
        )
    }

    #[test]
    fn lines_that_do_not_fit_are_left_out() {
        let lines = [
            line("desk", "work"),
            line("../desk", "work"),
            line("Desk", "work"),
            line("", "work"),
            line("desk-2", "cooking"),
            line("desk-3", "home").replace("en-US", "xx-XX"),
            line("desk-4", "home").replace("A desk.", &"x".repeat(401)),
            "7".into(),
        ];
        let entries = list(&format!("[{}]", lines.join(","))).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].group, Group::Work);
        let name = &entries[0].name;
        assert_eq!([name.read("da-DK"), name.read("de-DE")], ["Bord", "Desk"]);
        assert_eq!(list("<html>Hotel sign-in</html>"), None);
    }

    #[test]
    fn only_a_project_on_github_has_screens() {
        assert_eq!(
            folder("https://github.com/one/two/").unwrap(),
            "https://raw.githubusercontent.com/one/two/HEAD/screens"
        );
        assert_eq!(folder("https://example.com/one/two"), None);
    }

    #[test]
    fn it_asks_once() {
        let mut state = State::default();
        assert!(state.ask());
        assert_eq!(state.step, Step::Asking);
        let (send, receive) = mpsc::channel();
        state.answers = Some(receive);
        assert!(!state.ask() && state.poll().is_none());
        send.send(Answer::List(None)).unwrap();
        assert!(matches!(state.poll(), Some(Answer::List(None))));
        drop(send);
        assert!(state.poll().is_none() && state.step == Step::Failed);
        // After an error it can be tried again.
        assert!(state.ask());
        // Also when only a screen is missing.
        state.step = Step::Here;
        assert!(!state.ask());
        state.again();
        assert_eq!(state.step, Step::Asking);
    }
}
