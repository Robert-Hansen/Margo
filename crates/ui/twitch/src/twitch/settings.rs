//! What the main window asks for these widgets: a channel, or questions for the chat.
use super::*;
use controls::{muted, setting};
use rune_kit::Kit;

/// How long a question of one's own may take, in minutes.
const MINUTES: [u64; 4] = [1, 2, 5, 10];

/// What follows the line about the connection.
pub fn settings(s: &Deck, r: layout::Widget, k: &Kit) -> Vec<El> {
    match r.kind {
        kinds::TWITCH_CHAT => vec![channel(s, r, k, t!("twitch-ask-chat-help"))],
        kinds::TWITCH_CHANNEL => vec![channel(s, r, k, "")],
        kinds::TWITCH_ASK => questions_of(s, r, k),
        _ => Vec::new(),
    }
}

fn choose(s: &mut Deck, r: layout::Widget) {
    let typed = s.work_input.text.trim().to_owned();
    let name = login(&typed);
    let own = typed.is_empty() && r.kind == kinds::TWITCH_CHAT;
    if name.is_none() && !own {
        s.status = notices::check(t!("feeds-check", what = t!("twitch-ask-channel")));
        return;
    }
    s.work.set(r.id, name.unwrap_or_default(), 0);
    s.status.clear();
    save(s)
}

fn channel(s: &Deck, r: layout::Widget, k: &Kit, help: &str) -> El {
    let title = t!("twitch-ask-channel");
    let input = controls::field(title, &s.work_input)
        .placeholder("twitch.tv/…")
        .on_edit(|s: &mut Deck| &mut s.work_input)
        .on_submit(move |s: &mut Deck, _| choose(s, r))
        .build(k)
        .key("work-input");
    setting(
        title,
        help,
        row()
            .center_y()
            .gap(8.)
            .child(el().w(controls::FIELD).child(input))
            .child(
                controls::button(t!("common-apply"))
                    .on_press(move |s: &mut Deck| choose(s, r))
                    .build(k)
                    .clickable()
                    .key("twitch-apply"),
            ),
    )
}

fn kept(s: &Deck, id: u64) -> Vec<Question> {
    questions(&s.work.config(id).unwrap_or_default().0)
}

fn keep(s: &mut Deck, id: u64, all: &[Question]) {
    s.work.set(id, saved(all), 0);
    s.status.clear();
    save(s)
}

fn add(s: &mut Deck, id: u64) {
    let q = s.question.read();
    let mut all = kept(s, id);
    if !q.fits() || all.len() >= SAVED {
        s.status = notices::check(t!("twitch-question-check"));
        return;
    }
    all.push(q);
    keep(s, id, &all);
    s.question = Default::default()
}

fn questions_of(s: &Deck, r: layout::Widget, k: &Kit) -> Vec<El> {
    let id = r.id;
    let all = kept(s, id);
    let full = all.len() >= SAVED;
    let mut rows: Vec<_> = all
        .iter()
        .enumerate()
        .map(|(i, q)| {
            let about = format!("{} · {}", ask::kind(q), q.answers.join(", "));
            let remove = controls::action(k, t!("common-remove"), move |s: &mut Deck| {
                let mut all = kept(s, id);
                if i < all.len() {
                    all.remove(i);
                    keep(s, id, &all)
                }
            });
            setting(&q.title, &about, remove.key(format!("twitch-remove-{i}")))
        })
        .collect();
    if full {
        rows.push(muted(t!("twitch-questions-full")).px(12.).py(12.));
        return rows;
    }
    let field = |title: &'static str, edit: &rune::TextEdit, key: &'static str| {
        controls::field(title, edit)
            .on_edit(move |s: &mut Deck| {
                if key == "twitch-title" {
                    &mut s.question.title
                } else {
                    &mut s.question.answers
                }
            })
            .on_submit(move |s: &mut Deck, _| add(s, id))
            .build(k)
            .key(key)
    };
    let form = &s.question;
    let title = t!("twitch-question");
    let input = field(title, &form.title, "twitch-title");
    rows.push(setting(
        title,
        t!("twitch-question-help"),
        el().w(controls::FIELD).child(input),
    ));
    let title = t!("twitch-answers");
    let input = field(title, &form.answers, "twitch-answers");
    rows.push(setting(
        title,
        t!("twitch-answers-help"),
        el().w(controls::FIELD).child(input),
    ));
    rows.push(setting(
        t!("twitch-kind"),
        t!("twitch-kind-help"),
        controls::choice(
            k,
            "twitch-kind",
            &[t!("twitch-poll"), t!("twitch-prediction")],
            usize::from(form.predict),
            |s, n| s.question.predict = n == 1,
        ),
    ));
    let lengths = MINUTES.map(|n| t!("common-minutes-short", count = n));
    let now = MINUTES.iter().position(|n| *n == form.minutes);
    rows.push(setting(
        t!("twitch-length"),
        "",
        controls::choice(
            k,
            "twitch-length",
            &lengths.each_ref().map(String::as_str),
            now.unwrap_or(1),
            |s, n| s.question.minutes = MINUTES[n],
        ),
    ));
    let button = controls::action(k, t!("twitch-add-question"), move |s: &mut Deck| add(s, id));
    rows.push(setting(
        t!("twitch-new-question"),
        "",
        button.key("twitch-add"),
    ));
    rows
}
