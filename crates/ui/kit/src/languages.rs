//! The language of all texts. Everybody starts with English.
use super::*;

const FILE: &str = "language.txt";

/// Reads the choice. Before anything else shows or makes a text.
pub fn load() {
    if let Ok(tag) = fs::read_to_string(profiles::file(0, FILE)) {
        language::choose(tag.trim())
    }
}

pub fn setting(k: &Kit) -> El {
    let all = language::all();
    let names: Vec<_> = all.iter().map(|(_, name)| *name).collect();
    let now = all.iter().position(|(tag, _)| *tag == language::current());
    controls::setting(
        t!("prefs-language"),
        t!("prefs-language-help"),
        controls::choice(
            k,
            "language",
            &names,
            now.unwrap_or(0),
            move |s: &mut Deck, i| change(s, all[i].0),
        ),
    )
}

pub fn change(s: &mut Deck, tag: &str) {
    language::choose(tag);
    // What was typed and said is still in the language from before.
    s.finder.clear();
    s.status.clear();
    if profiles::stored() && profiles::write(0, FILE, tag.as_bytes()).is_err() {
        s.status = t!("prefs-language-not-saved").into()
    }
    startup::refresh_menu(s);
    tell(s);
    let shared = s.links.clone();
    let told = move |d: &mut Deck, _: &mut Tx| tell(d);
    if let Some(o) = &s.output {
        o.update(told);
        sync(s)
    }
    let mut links = shared.lock().unwrap();
    if links.engine.is_some() {
        links.send(message())
    }
}

fn message() -> serde_json::Value {
    serde_json::json!({"op": "language", "tag": language::current()})
}

/// The music and the calls have programs of their own, which write some of the texts.
fn tell(s: &mut Deck) {
    if s.ytm.engine.is_some() {
        s.ytm.send(message())
    }
    if s.voice.engine.is_some() {
        s.voice.send(message())
    }
}
