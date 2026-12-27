//! Three steps to a widget: the address, the value in its answer, and how it looks.
use super::*;
use controls::{Feedback, action, body, muted, setting};
use margo_ui_kit::own::{Row, address, keep, rows, split};
use rune_kit::Kit;
use std::path::Path;

/// The list of values does not get higher than this.
const LIST: f32 = 300.;
/// A file with a widget is much smaller.
const LARGE: u64 = 64 << 10;

/// Takes over the address that somebody typed, if it makes sense, and asks it. A key in it goes
/// to the password store.
pub fn apply(s: &mut Deck, id: u64) {
    let Some(typed) = address(&s.own_setup.address.text) else {
        return;
    };
    let (address, inside) = split(&typed);
    let key = s.own_setup.key.text.trim().to_owned();
    let key = if key.is_empty() { inside } else { Some(key) };
    s.own_setup.address = rune::TextEdit::new(address.clone());
    s.own_setup.key = rune::TextEdit::new("");
    s.own.lock().unwrap().renew(&address, key);
    keep(s, id, |kept| {
        kept.address = address;
        kept.offered.clear()
    })
}

/// Shows this value. Its name is a good start for the name of the widget.
pub fn choose(s: &mut Deck, id: u64, row: &Row) {
    let named = !read(s, id).name.is_empty();
    keep(s, id, |kept| {
        kept.value = Some(row.at.clone());
        if !named {
            let mut letters = row.name.chars();
            let first = letters.next().into_iter().flat_map(char::to_uppercase);
            let name: String = first.chain(letters).collect();
            kept.name = name.replace('_', " ").chars().take(Kept::NAME).collect()
        }
    });
    if !named {
        s.own_setup.name = rune::TextEdit::new(read(s, id).name)
    }
}

fn source(s: &Deck, id: u64, kept: &Kept, k: &Kit) -> Vec<El> {
    let setup = &s.own_setup;
    let state = s.own.lock().unwrap();
    let wrong = !setup.address.text.trim().is_empty() && address(&setup.address.text).is_none();
    let field = controls::field(t!("common-address"), &setup.address)
        .max_len(1500)
        .placeholder("https://api.example.com/now.json")
        .invalid(wrong)
        .on_edit(|s: &mut Deck| &mut s.own_setup.address)
        .on_submit(move |s: &mut Deck, _| apply(s, id))
        .build(k)
        .key("own-address");
    let busy = state.busy(&kept.address);
    let name = if busy {
        t!("common-loading")
    } else {
        t!("own-get")
    };
    let mut list = col().w_full().gap(8.).child(field);
    if let Some(fault) = state.fault(&kept.address) {
        let [title, help] = why(fault);
        list = list.child(notices::critical(&format!("{title}. {help}")))
    }
    let list = list.child(action(k, name, move |s| apply(s, id)).key("own-get"));
    let key = controls::field(t!("own-key"), &setup.key)
        .max_len(1000)
        .secure()
        .on_edit(|s: &mut Deck| &mut s.own_setup.key)
        .on_submit(move |s: &mut Deck, _| apply(s, id))
        .build(k)
        .key("own-key");
    let mut keys = col().w_full().gap(8.).child(key);
    if state.has_key(&kept.address) {
        let address = kept.address.clone();
        let remove = move |s: &mut Deck| {
            let none = Some(String::new());
            s.own.lock().unwrap().renew(&address, none)
        };
        let line = row().w_full().center_y().justify_between().gap(10.);
        keys = keys.child(
            line.child(muted(t!("own-key-saved")))
                .child(action(k, t!("common-remove"), remove).key("own-key-remove")),
        )
    }
    vec![
        setting(t!("own-source"), t!("own-source-help"), list),
        setting(t!("own-key"), t!("own-key-help"), keys),
    ]
}

/// The whole answer, to choose a value from.
fn values(s: &Deck, id: u64, kept: &Kept) -> Option<El> {
    let state = s.own.lock().unwrap();
    let all = rows(state.answer(&kept.address)?);
    let mut list = col().w_full().px(4.).py(4.).gap(2.);
    for (i, line) in all.into_iter().enumerate() {
        let name = body(line.name.clone()).min_w(0.).shrink().wrap();
        let base = row()
            .w_full()
            .min_h(34.)
            .pl(10. + 16. * line.depth as f32)
            .pr(10.)
            .py(5.)
            .gap(12.)
            .center_y()
            .justify_between();
        let Some(value) = line.value.clone() else {
            list = list.child(base.child(name.color(ui(0.74))));
            continue;
        };
        let on = kept.value.as_ref() == Some(&line.at);
        let shown = body(value).min_w(0.).shrink().wrap();
        let label = format!("{} {}", line.name, line.value.clone().unwrap_or_default());
        list = list.child(
            controls::navigation(base.child(name).child(shown), on)
                .role("radio")
                .label(label)
                .on_press(move |s: &mut Deck| choose(s, id, &line))
                .key(format!("own-value-{i}")),
        )
    }
    let list = list.scroll(rune::ScrollSpec::default()).max_h(LIST);
    let list = list.radius(10.).fill(ui(0.24)).key("own-values");
    Some(setting(t!("own-value"), t!("own-value-help"), list))
}

fn looks(s: &Deck, id: u64, kept: &Kept, k: &Kit) -> Vec<El> {
    let setup = &s.own_setup;
    let all = [Look::Number, Look::Graph, Look::Ring, Look::Text];
    let names = [
        t!("own-look-number"),
        t!("own-look-graph"),
        t!("own-look-ring"),
        t!("own-look-text"),
    ];
    let look = controls::segments(&names, all.iter().position(|l| *l == kept.look))
        .width(None)
        .on_pick(move |s: &mut Deck, i: usize, _: &mut rune::Tx| {
            keep(s, id, |kept| kept.look = all[i])
        })
        .build(k)
        .key("own-look");
    let name = controls::field(t!("common-name"), &setup.name)
        .max_len(Kept::NAME)
        .on_edit(|s: &mut Deck| &mut s.own_setup.name)
        .on_change(move |s: &mut Deck, _| {
            let name = s.own_setup.name.text.trim().to_owned();
            keep(s, id, |kept| kept.name = name)
        })
        .build(k)
        .key("own-name");
    let unit = controls::field(t!("own-unit"), &setup.unit)
        .max_len(Kept::UNIT)
        .on_edit(|s: &mut Deck| &mut s.own_setup.unit)
        .on_change(move |s: &mut Deck, _| {
            let unit = s.own_setup.unit.text.trim().to_owned();
            keep(s, id, |kept| kept.unit = unit)
        })
        .build(k)
        .key("own-unit");
    let every = controls::field(t!("own-every"), &setup.every)
        .max_len(4)
        .invalid(Kept::typed_every(&setup.every.text).is_none())
        .on_edit(|s: &mut Deck| &mut s.own_setup.every)
        // Until it makes sense, the one before it stays.
        .on_change(move |s: &mut Deck, _| {
            if let Some(every) = Kept::typed_every(&s.own_setup.every.text) {
                keep(s, id, |kept| kept.every = every)
            }
        })
        .build(k)
        .key("own-every");
    let short = |field: El| el().w(150.).child(field);
    let mut all = vec![
        setting(t!("own-look"), "", look),
        setting(t!("common-name"), "", name),
        setting(t!("own-unit"), t!("own-unit-help"), short(unit)),
        setting(t!("own-every"), t!("own-every-help"), short(every)),
    ];
    if kept.look == Look::Ring {
        all.insert(
            1,
            setting(t!("own-ends"), t!("own-ends-help"), ends(s, id, k)),
        )
    }
    all
}

/// Where the ring is empty, and where it is full.
fn ends(s: &Deck, id: u64, k: &Kit) -> El {
    let setup = &s.own_setup;
    let wrong = Kept::typed_ends(&setup.low.text, &setup.high.text).is_none();
    let one = |name: &str, edit: &rune::TextEdit, high: bool| {
        let field = controls::field(name, edit)
            .max_len(12)
            .invalid(wrong)
            .on_edit(move |s: &mut Deck| {
                if high {
                    &mut s.own_setup.high
                } else {
                    &mut s.own_setup.low
                }
            })
            .on_change(move |s: &mut Deck, _| {
                let ends = Kept::typed_ends(&s.own_setup.low.text, &s.own_setup.high.text);
                if let Some(ends) = ends {
                    keep(s, id, |kept| (kept.low, kept.high) = ends)
                }
            });
        let key = if high { "own-high" } else { "own-low" };
        el().w(110.).child(field.build(k).key(key))
    };
    row()
        .gap(10.)
        .center_y()
        .child(one(t!("own-low"), &setup.low, false))
        .child(muted("–"))
        .child(one(t!("own-high"), &setup.high, true))
}

fn dialog(title: &str) -> rune::FileDialogOptions {
    rune::FileDialogOptions {
        title: title.into(),
        filters: vec![("Margo".into(), vec!["json".into()])],
        ..Default::default()
    }
}

/// Takes over a widget that somebody else made. Its address is only offered, so that the person
/// here sees where it leads before anything is asked.
pub fn opened(s: &mut Deck, id: u64, path: &Path) {
    let small = std::fs::metadata(path).is_ok_and(|m| m.len() <= LARGE);
    let text = std::fs::read_to_string(path).ok().filter(|_| small);
    let Some(mut kept) = text.and_then(|text| Kept::from_file(&text)) else {
        s.status = t!("own-file-wrong").into();
        return;
    };
    kept.offer();
    s.own_setup = Setup::new(&kept);
    keep(s, id, |old| *old = kept);
    s.status = notices::done(t!("own-file-opened"))
}

fn files(id: u64, kept: &Kept, k: &Kit) -> El {
    let open = controls::button(t!("own-file-open"))
        .on_press(move |_: &mut Deck, tx: &mut rune::Tx| {
            tx.open_file(
                dialog(t!("own-file-open")),
                move |s: &mut Deck, answer, _| match answer {
                    Ok(Some(path)) => opened(s, id, &path),
                    Ok(None) => {}
                    Err(_) => s.status = t!("backup-no-dialog").into(),
                },
            )
        })
        .build(k)
        .clickable()
        .key("own-open");
    let mut both = row().gap(8.).child(open);
    if !kept.address.is_empty() {
        let file = kept.file();
        let save = controls::button(t!("own-file-save"))
            .on_press(move |_: &mut Deck, tx: &mut rune::Tx| {
                let file = file.clone();
                let mut options = dialog(t!("own-file-save"));
                options.file_name = Some("margo-widget.json".into());
                tx.save_file(options, move |s: &mut Deck, answer, _| match answer {
                    Ok(Some(path)) => {
                        s.status = if std::fs::write(path, &file).is_ok() {
                            notices::done(t!("own-file-saved"))
                        } else {
                            t!("common-save-failed").into()
                        }
                    }
                    Ok(None) => {}
                    Err(_) => s.status = t!("backup-no-dialog").into(),
                })
            })
            .build(k)
            .clickable()
            .key("own-save");
        both = both.child(save)
    }
    setting(t!("own-file"), t!("own-file-help"), both)
}

pub fn settings(s: &Deck, id: u64, k: &Kit) -> Vec<El> {
    let kept = read(s, id);
    let mut all = source(s, id, &kept, k);
    if let Some(values) = values(s, id, &kept) {
        all.push(values);
        all.extend(looks(s, id, &kept, k))
    }
    all.push(files(id, &kept, k));
    all
}
