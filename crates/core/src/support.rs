//! What the page Log shows of the log, and what is wrong right now.
mod facts;
pub use facts::facts;
pub use margo_log::report::{Facts, LINK_LIMIT, errors, link, paste};
pub use margo_services_support::{
    COPIED, Mode, Page, Show, Span, State, Timeline, Told, What, marks, timeline,
};

use super::*;

/// Where the log is, in the settings folder.
pub const FOLDER: &str = "log";

/// How the page was left.
const PAGE: &str = "log-page.json";

pub fn load() -> State {
    let page = profiles::stored().then(|| profiles::json(0, PAGE));
    State::new(page.flatten().unwrap_or_default())
}

/// Changes how the page looks. It stays so after a restart.
pub fn arrange(s: &mut Deck, change: impl FnOnce(&mut Page)) {
    change(&mut s.support.page);
    if profiles::stored()
        && let Ok(data) = serde_json::to_vec(&s.support.page)
        && let Err(e) = profiles::write(0, PAGE, &data)
    {
        margo_log::error("app", format!("Cannot save how the log was left: {e}"))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Problem {
    Music,
    Sound,
    Crash,
}

/// What is wrong right now.
pub fn problems(s: &Deck) -> Vec<Problem> {
    let music = !s.ytm.playback_error.is_empty() || s.links.lock().unwrap().music_failed;
    let all = [
        (music, Problem::Music),
        (s.data.audio_error.is_some(), Problem::Sound),
        (guard::recovered(), Problem::Crash),
    ];
    all.into_iter().filter(|p| p.0).map(|p| p.1).collect()
}

/// Reads the log again while its page is open. Says whether there is something new to draw.
pub fn poll(s: &mut Deck) -> bool {
    s.support.read(s.panel == LOG)
}

#[cfg(test)]
mod tests {
    use super::*;
    use margo_log::{Level, Line};

    fn made(texts: &[&str]) -> Vec<Line> {
        let line = |(i, text): (usize, &&str)| Line {
            number: i as u64,
            time: chrono::Local::now(),
            level: Level::Info,
            part: "app".into(),
            text: (*text).into(),
            times: 1,
        };
        texts.iter().enumerate().map(line).collect()
    }

    #[test]
    fn problems_that_exist_now() {
        let mut s = init();
        assert_eq!(problems(&s), []);
        s.ytm.playback_error = "Track unavailable".into();
        assert_eq!(problems(&s), [Problem::Music]);
        s.ytm.playback_error.clear();
        // The display plays the music, and tells the window through this.
        s.links.lock().unwrap().music_failed = true;
        assert_eq!(problems(&s), [Problem::Music]);
        s.data.audio_error = Some("No sound");
        assert_eq!(problems(&s), [Problem::Music, Problem::Sound]);
    }

    #[test]
    fn the_log_is_read_while_its_page_is_open() {
        let mut s = init();
        s.support.made = Some(made(&["One"]));
        assert!(!poll(&mut s) && s.support.shown.is_empty());
        s.panel = LOG;
        assert!(poll(&mut s));
        assert!(!poll(&mut s), "nothing changed");
        s.support.made = Some(made(&["One", "Two"]));
        assert!(poll(&mut s));
        assert_eq!(s.support.shown.len(), 2);
        s.support.show = Show::Problems;
        assert!(poll(&mut s) && s.support.shown.is_empty());
        s.support.show = Show::Info;
        poll(&mut s);
        s.panel = PREFS;
        assert!(!poll(&mut s));
        assert!(s.support.shown.is_empty(), "a closed page keeps nothing");
    }
}
