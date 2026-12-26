//! One page for everything that needs an address, a password or a sign-in. Widgets that are
//! not set up yet lead here, so nothing has to be typed twice.
pub use margo_ui_calendar::connections::*;

use super::*;

/// The state of a service in a few words, and what to do next.
pub fn state(s: &Deck, kind: usize) -> (String, String) {
    match rest(s, kind) {
        Some(Rest::Unset) => return (t!("common-not-set-up").into(), String::new()),
        Some(Rest::Paused) => return (t!("connections-paused").into(), String::new()),
        None => {}
    }
    let far = matches!(kind, voice::KIND | ytm::KIND);
    if far && !s.active {
        return (
            t!("connections-overlay-off").into(),
            t!("connections-overlay-help").into(),
        );
    }
    let (a, b) = match kind {
        calendar::KIND => {
            let address = s.work.calendar();
            let host = address.split('/').nth(2).unwrap_or_default().to_owned();
            return if host.is_empty() {
                (t!("common-not-set-up").into(), String::new())
            } else {
                (t!("connections-saved").into(), host)
            };
        }
        voice::KIND => match s.links.lock().unwrap().discord {
            "ready" => (t!("common-connected"), ""),
            "closed" => (t!("common-not-found"), t!("calls-open-discord")),
            "stopped" => (t!("common-not-running"), t!("calls-open-discord-again")),
            "connect" => (t!("common-not-connected"), ""),
            "asking" => (t!("common-waiting"), t!("calls-authorize")),
            "broken" => (t!("calls-not-available"), t!("calls-part-missing")),
            _ => (t!("common-connecting"), ""),
        },
        ytm::KIND => match s.links.lock().unwrap().music {
            Some(true) => (t!("connections-signed-in"), ""),
            Some(false) => (
                t!("connections-not-signed-in"),
                t!("connections-music-help"),
            ),
            None => (t!("connections-not-open"), t!("connections-music-open")),
        },
        _ => return s.links.lock().unwrap().state(kind),
    };
    (a.into(), b.into())
}

/// The line in the settings of a widget that uses a connection.
pub fn line(s: &Deck, kind: usize, k: &Kit) -> El {
    let (state, help) = state(s, kind);
    setting(
        t!("connections-connection"),
        &help,
        row()
            .center_y()
            .gap(12.)
            .child(muted(state))
            .child(controls::action(k, t!("connections-open"), show).key("open-connections")),
    )
}
