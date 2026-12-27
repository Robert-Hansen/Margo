//! Which server to measure, and from when on it is slow.
use super::*;
use controls::setting;
use margo_ui_kit::lag::host;
use rune_kit::Kit;

/// Takes over the server that somebody typed, if it makes sense.
fn apply(s: &mut Deck) {
    let Some(server) = host(&s.lag_setup.server.text) else {
        return;
    };
    s.lag_setup.server = rune::TextEdit::new(server.clone());
    s.lag.lock().unwrap().keep(|kept| kept.server = server)
}

pub fn settings(s: &Deck, k: &Kit) -> Vec<El> {
    let state = s.lag.lock().unwrap();
    let kept = state.kept();
    let typed = host(&s.lag_setup.server.text);
    let new = typed.as_ref().is_some_and(|t| *t != kept.server);
    let server = controls::field(t!("lag-setting-server"), &s.lag_setup.server)
        .max_len(253)
        .placeholder("play.example.com")
        .invalid(typed.is_none())
        .on_edit(|s: &mut Deck| &mut s.lag_setup.server)
        // Not while somebody types: every letter would be looked up on the internet.
        .on_submit(|s: &mut Deck, _| apply(s))
        .build(k)
        .key("lag-server");
    let mut server = col().w_full().gap(8.).child(server);
    if new {
        server = server.child(controls::action(k, t!("lag-measure"), apply))
    }
    let slow = controls::field(t!("lag-setting-slow"), &s.lag_setup.slow)
        .max_len(4)
        .invalid(kept.clone().limit(&s.lag_setup.slow.text).is_none())
        .on_edit(|s: &mut Deck| &mut s.lag_setup.slow)
        .on_change(|s: &mut Deck, _| {
            let text = s.lag_setup.slow.text.clone();
            // Until it makes sense, the value before it stays.
            s.lag.lock().unwrap().keep(|kept| {
                kept.limit(&text);
            })
        })
        .build(k)
        .key("lag-slow");
    vec![
        setting(
            t!("lag-setting-server"),
            t!("lag-setting-server-help"),
            server,
        ),
        setting(
            t!("lag-setting-slow"),
            t!("lag-setting-slow-help"),
            el().w(150.).child(slow),
        ),
    ]
}
