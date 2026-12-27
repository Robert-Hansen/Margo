//! Where the game runs, and how its numbers are shown.
use super::*;
use controls::setting;
use margo_ui_kit::race::Kept;
use rune_kit::Kit;

/// A choice between two things.
fn two(k: &Kit, key: &str, names: [&str; 2], on: bool, f: fn(&mut Kept, bool)) -> El {
    controls::segments(&names, Some(on as usize))
        .width(None)
        .on_pick(move |s: &mut Deck, i: usize, _: &mut rune::Tx| {
            s.race.lock().unwrap().keep(|kept| f(kept, i == 1))
        })
        .build(k)
        .key(key.to_owned())
}

pub fn settings(s: &Deck, k: &Kit) -> Vec<El> {
    let kept = *s.race.lock().unwrap().kept();
    let setup = &s.race_setup;
    let place = two(
        k,
        "race-away",
        [t!("race-setting-here"), t!("race-setting-away")],
        kept.away,
        |kept, on| kept.away = on,
    );
    let port = controls::field(t!("race-setting-port"), &setup.port)
        .max_len(5)
        .invalid(Kept::default().typed_port(&setup.port.text).is_none())
        .on_edit(|s: &mut Deck| &mut s.race_setup.port)
        // Until it makes sense, the one before it stays.
        .on_change(|s: &mut Deck, _| {
            let text = &s.race_setup.port.text;
            s.race.lock().unwrap().keep(|kept| {
                kept.typed_port(text);
            })
        })
        .build(k)
        .key("race-port");
    let hot = controls::field(t!("race-setting-hot"), &setup.hot)
        .max_len(3)
        .invalid(Kept::default().typed_hot(&setup.hot.text).is_none())
        .on_edit(|s: &mut Deck| &mut s.race_setup.hot)
        .on_change(|s: &mut Deck, _| {
            let text = &s.race_setup.hot.text;
            s.race.lock().unwrap().keep(|kept| {
                kept.typed_hot(text);
            })
        })
        .build(k)
        .key("race-hot");
    let unit = two(
        k,
        "race-miles",
        [t!("weather-unit-kmh"), "mph"],
        kept.miles,
        |kept, on| kept.miles = on,
    );
    vec![
        setting(
            t!("race-setting-place"),
            t!("race-setting-place-help"),
            place,
        ),
        setting(
            t!("race-setting-port"),
            t!("race-setting-port-help"),
            el().w(150.).child(port),
        ),
        setting(
            t!("race-setting-hot"),
            t!("race-setting-hot-help"),
            el().w(150.).child(hot),
        ),
        setting(t!("race-setting-speed"), "", unit),
    ]
}
