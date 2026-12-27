//! The page Shortcuts of Preferences, and the popup that asks for new keys.
use super::*;
use crate::commands::{ACTIONS, Binding, Edit, Slot, reserved};
use rune::Key;

/// Actions with the same keys for everybody, as in other programs.
const SAVE: usize = 5;
const UNDO: usize = 6;
/// The other actions, in the order of the page.
const ORDER: [usize; 27] = [
    0, 2, 20, 21, 11, 4, 3, 7, 17, 15, 16, 1, 10, 13, 23, 24, 14, 25, 28, 18, 19, 27, 12, 26, 8, 9,
    22,
];
/// The tabs of the page.
const MARGO: usize = 0;
const EVERYWHERE: usize = 1;
const SAME: usize = 2;
/// The line that shows the actions without keys.
const MORE: &str = "shortcuts-more";

pub fn open(s: &mut Deck) {
    s.commands.close();
    s.finder.clear();
    begin(s);
    s.panel = SHORTCUTS
}

/// The page as it is when somebody comes to it.
pub fn begin(s: &mut Deck) {
    s.commands.edit = None;
    s.commands.tab = MARGO;
    s.commands.unfolded = false;
    s.commands.search = Default::default()
}

/// Shows the part of the page with this line.
pub fn reveal(s: &mut Deck, key: &str) {
    let number = |start: &str| key.strip_prefix(start).and_then(|n| n.parse().ok());
    if number("keys-global-").is_some_and(|_: usize| true) {
        s.commands.tab = EVERYWHERE
    } else if key.starts_with("keys-same-") {
        s.commands.tab = SAME
    } else {
        s.commands.tab = MARGO;
        if let Some(i) = number("keys-action-") {
            s.commands.unfolded = s.commands.binding(i).1 == 0
        }
    }
}

fn globals(s: &Deck) -> impl Iterator<Item = Slot> + use<> {
    (0..setup::NAMES.len() + s.profiles.keys().len()).map(Slot::Global)
}

fn keys(s: &Deck, slot: Slot) -> Binding {
    match slot {
        Slot::Action(i) => s.commands.binding(i),
        Slot::Global(i) => {
            let own = s.setup.keys.into_iter();
            own.chain(s.profiles.keys()).nth(i).unwrap_or_default()
        }
    }
}

fn name(s: &Deck, slot: Slot) -> String {
    let own = setup::NAMES.len();
    match slot {
        Slot::Action(i) => commands::name(i).into(),
        Slot::Global(i) if i < own => language::text(setup::NAMES[i]).into(),
        Slot::Global(i) => match i.checked_sub(own + 1) {
            None => t!("profiles-resume").into(),
            Some(p) => {
                let name = s.profiles.choices().nth(p).map_or("", |p| p.1);
                t!("shortcuts-profile", name = name)
            }
        },
    }
}

/// What has these keys now, other than `slot`.
fn owner(s: &Deck, slot: Slot, key: Binding) -> Option<Slot> {
    let mut all = (0..ACTIONS.len()).map(Slot::Action).chain(globals(s));
    all.find(|&other| other != slot && key.1 != 0 && keys(s, other) == key)
}

/// What the popup says about the keys in it.
#[derive(Debug, PartialEq)]
enum Verdict {
    /// Nothing was pressed yet.
    Waiting,
    Free,
    Current,
    Bound(Slot),
    /// Always does the same, which has a name if it is something in Margo.
    Same(Option<&'static str>),
    Unfit,
}

fn verdict(s: &Deck, edit: Edit) -> Verdict {
    let Some(key) = edit.keys else {
        return if edit.unfit {
            Verdict::Unfit
        } else {
            Verdict::Waiting
        };
    };
    if reserved(key) {
        return Verdict::Same(match key {
            (2, 83) => Some(commands::name(SAVE)),
            (2, 90) => Some(commands::name(UNDO)),
            (_, 80) => Some(commands::name(0)),
            (2, 49..=57) => Some(t!("commands-go-screen")),
            _ => None,
        });
    }
    if key == keys(s, edit.slot) {
        return Verdict::Current;
    }
    owner(s, edit.slot, key).map_or(Verdict::Free, Verdict::Bound)
}

fn write(s: &mut Deck, slot: Slot, key: Binding) {
    match slot {
        Slot::Action(i) => {
            let mut next = s.commands.bindings.clone();
            next[i] = key;
            commands::store(s, next)
        }
        Slot::Global(i) => match i.checked_sub(setup::NAMES.len()) {
            None => {
                s.setup.keys[i] = key;
                setup::store(s)
            }
            Some(i) => profiles::set_key(s, i, key),
        },
    }
}

/// Gives the keys to a line, and takes them from the one that had them.
fn assign(s: &mut Deck, slot: Slot, key: Binding) {
    s.commands.edit = None;
    if let Some(other) = owner(s, slot, key) {
        write(s, other, (0, 0))
    }
    write(s, slot, key);
    let name = match slot {
        Slot::Action(i) => ACTIONS[i].0,
        Slot::Global(_) => "global",
    };
    access::audit(s, "remap shortcut", name)
}

/// Keeps what was pressed, if that is allowed.
fn save(s: &mut Deck) {
    if let Some(edit) = s.commands.edit
        && let Some(key) = edit.keys
        && matches!(verdict(s, edit), Verdict::Free | Verdict::Bound(_))
    {
        assign(s, edit.slot, key)
    }
}

fn restore(s: &mut Deck) {
    commands::store(s, ACTIONS.iter().map(|a| a.1).collect());
    for slot in globals(s) {
        if keys(s, slot).1 != 0 {
            write(s, slot, (0, 0))
        }
    }
    access::audit(s, "restore shortcuts", "")
}

fn changed(s: &Deck) -> bool {
    ACTIONS
        .iter()
        .enumerate()
        .any(|(i, a)| s.commands.binding(i) != a.1)
        || globals(s).any(|slot| keys(s, slot).1 != 0)
}

/// The keyboard belongs to the popup while it is open.
pub fn key(s: &mut Deck, ev: &rune::KeyEvent) -> bool {
    let Some(edit) = s.commands.edit else {
        return false;
    };
    let plain = !ev.mods.cmd && !ev.mods.alt;
    match &ev.key {
        Key::Escape => {
            s.commands.edit = None;
            return true;
        }
        // These move between the buttons and press them.
        Key::Tab | Key::Enter => return false,
        Key::Text(text) if text == " " && plain => return false,
        _ => {}
    }
    let pressed = match edit.slot {
        Slot::Action(_) => commands::chord(ev),
        Slot::Global(_) => setup::chord(ev),
    };
    let pressed = pressed.filter(|k| k.0 & 3 != 0);
    s.commands.edit = Some(Edit {
        slot: edit.slot,
        keys: pressed,
        unfit: pressed.is_none(),
    });
    true
}

/// The system keeps global shortcuts to itself, so they arrive by their number.
pub fn heard(s: &mut Deck, i: usize) {
    let heard = keys(s, Slot::Global(i));
    if let Some(edit) = &mut s.commands.edit {
        edit.keys = Some(heard);
        edit.unfit = false
    }
}

/// Keys as they look on a keyboard. `text` has a plus sign between them.
fn caps(text: &str, big: bool) -> El {
    let (side, size, pad) = if big {
        (44., 17., 13.)
    } else {
        (26., 12.5, 8.)
    };
    let mut all = row().center_y().gap(if big { 8. } else { 4. });
    for part in text.split(" + ") {
        all = all.child(
            row()
                .min_w(side)
                .h(side)
                .px(pad)
                .center()
                .radius(side / 4.)
                .fill(ui(0.36))
                .child(label(part, size, ui(0.96))),
        )
    }
    all
}

fn line(name: &str, key: String, end: El) -> El {
    row()
        .key(key)
        .w_full()
        .min_h(46.)
        .py(6.)
        .gap(12.)
        .center_y()
        .child(body(name).min_w(0.).grow(1.).shrink().wrap())
        .child(end)
}

/// A line that opens the popup. All of it can be pressed.
fn slot_line(s: &Deck, slot: Slot) -> El {
    let (name, now) = (name(s, slot), keys(s, slot));
    let (key, words) = match slot {
        Slot::Action(i) => (format!("keys-action-{i}"), ""),
        Slot::Global(i) => (format!("keys-global-{i}"), t!("shortcuts-global-words")),
    };
    let (end, said) = if now.1 == 0 {
        (muted(t!("shortcuts-add")), t!("common-add").into())
    } else {
        let text = setup::describe(now);
        (caps(&text, false), text)
    };
    let line = line(&name, key, end)
        .role("button")
        .label(format!("{name}, {said}"))
        .focusable(true)
        .clickable()
        .hover(controls::mark().alpha(0.05))
        .press(controls::mark().alpha(0.1))
        .on_press(move |s: &mut Deck| {
            s.commands.edit = Some(Edit {
                slot,
                keys: None,
                unfit: false,
            })
        });
    findable(line, &name, words)
}

/// The lines for what cannot be changed. The keys are not translated.
fn same_lines(wanted: impl Fn(&str, &str) -> bool) -> Vec<El> {
    let key = setup::MOD;
    [
        (t!("commands-go-screen"), format!("{key} + 1 – 9")),
        (commands::name(UNDO), format!("{key} + Z")),
        (commands::name(SAVE), format!("{key} + S")),
        (t!("commands-search-commands"), format!("{key} + P")),
        (t!("prefs-search"), format!("{key} + F")),
        (t!("shortcuts-show"), "?".into()),
        (t!("commands-context-menu"), "Shift + F10".into()),
    ]
    .into_iter()
    .enumerate()
    .filter(|(_, (name, keys))| wanted(name, keys))
    .map(|(i, (name, keys))| {
        let line = line(name, format!("keys-same-{i}"), caps(&keys, false));
        findable(line, name, "")
    })
    .collect()
}

fn margo_lines(s: &Deck, all: bool) -> Vec<El> {
    let (used, free): (Vec<_>, Vec<_>) = ORDER
        .into_iter()
        .map(Slot::Action)
        .partition(|&slot| keys(s, slot).1 != 0);
    let mut lines: Vec<_> = used.into_iter().map(|slot| slot_line(s, slot)).collect();
    if free.is_empty() {
        return lines;
    }
    let open = s.commands.unfolded;
    let name = t!("shortcuts-more", count = free.len());
    let arrow = icons::symbol("disclosure", 16., ui(0.82)).rotate(if open {
        std::f32::consts::PI
    } else {
        0.
    });
    let more = line(&name, MORE.into(), arrow)
        .role("button")
        .label(&name)
        .expanded(open)
        .focusable(true)
        .clickable()
        .hover(controls::mark().alpha(0.05))
        .press(controls::mark().alpha(0.1))
        .on_press(|s: &mut Deck| s.commands.unfolded = !s.commands.unfolded);
    lines.push(findable(more, &name, ""));
    if open || all {
        lines.extend(free.into_iter().map(|slot| slot_line(s, slot)))
    }
    lines
}

/// Whether a line is what somebody looks for: its name has all the words, or its keys do.
fn fits(query: &str, name: &str, keys: &str) -> bool {
    let (query, name, keys) = (
        query.to_lowercase(),
        name.to_lowercase(),
        keys.to_lowercase(),
    );
    let words = || {
        let all = query.split(|c: char| c.is_whitespace() || c == '+');
        all.filter(|word| !word.is_empty())
    };
    words().all(|word| name.contains(word))
        || words().all(|word| keys.split(" + ").any(|key| key.starts_with(word)))
}

/// What was found in all tabs, under the names of these tabs.
fn found(s: &Deck, query: &str, w: f32) -> Vec<El> {
    let slots = |all: &mut dyn Iterator<Item = Slot>| {
        all.filter(|&slot| fits(query, &name(s, slot), &setup::describe(keys(s, slot))))
            .map(|slot| slot_line(s, slot))
            .collect()
    };
    let parts: [(_, Vec<El>); 3] = [
        (
            t!("shortcuts-in-margo"),
            slots(&mut ORDER.into_iter().map(Slot::Action)),
        ),
        (t!("shortcuts-everywhere"), slots(&mut globals(s))),
        (
            t!("shortcuts-same"),
            same_lines(|name, keys| fits(query, name, keys)),
        ),
    ];
    let mut out = Vec::new();
    for (i, (title, lines)) in parts.into_iter().enumerate() {
        if !lines.is_empty() {
            out.push(
                controls::section(title)
                    .key(format!("shortcuts-title-{i}"))
                    .mt(6.),
            );
            out.push(controls::selectable_group(w, lines).key(format!("shortcuts-found-{i}")))
        }
    }
    if out.is_empty() {
        let keys = format!("{} + K", setup::MOD);
        out.push(
            body(t!("shortcuts-search-nothing", text = query))
                .key("shortcuts-nothing")
                .mt(6.)
                .w_full()
                .wrap(),
        );
        out.push(
            muted(t!("shortcuts-search-help", keys = keys))
                .key("shortcuts-nothing-help")
                .w_full()
                .wrap(),
        )
    }
    out
}

fn search(s: &Deck, k: &Kit) -> El {
    let mut input = controls::field(t!("shortcuts-search"), &s.commands.search)
        .placeholder(t!("shortcuts-search"))
        .leading(icons::symbol("search", 16., ui(0.76)))
        .height(36.)
        .on_edit(|s: &mut Deck| &mut s.commands.search)
        .on_key_preview(|s: &mut Deck, ev, _| {
            let clear = ev.key == Key::Escape && !s.commands.search.text.is_empty();
            if clear {
                s.commands.search = Default::default()
            }
            clear
        });
    if !s.commands.search.text.is_empty() {
        input = controls::clearable(input, t!("common-clear-search"), "shortcuts-search", |s| {
            s.commands.search = Default::default()
        });
    }
    input.build(k).key("shortcuts-search")
}

pub fn page(s: &Deck, w: f32, k: &Kit) -> El {
    // The search of Preferences reads all tabs, also those that are not open.
    let all = finder::reading();
    let query = s.commands.search.text.trim();
    let searching = !query.is_empty() && !all;
    let tab = s.commands.tab;
    let tabs = controls::segments(
        &[
            t!("shortcuts-in-margo"),
            t!("shortcuts-everywhere"),
            t!("shortcuts-same"),
        ],
        (!searching).then_some(tab),
    )
    .width(Some(390.))
    .on_pick(|s: &mut Deck, i: usize, _: &mut Tx| {
        s.commands.tab = i;
        s.commands.unfolded = false;
        s.commands.search = Default::default()
    })
    .build(k)
    .clickable()
    .key("shortcuts-tabs");
    let bar = row()
        .key("shortcuts-bar")
        .w_full()
        .center_y()
        .gap(16.)
        .child(tabs)
        .child(row().min_w(0.).grow(1.).shrink().child(search(s, k)));
    let page = col()
        .w(w)
        .h_full()
        .min_h(0.)
        .gap(10.)
        .scroll(rune::ScrollSpec::default())
        .child(findable(
            bar,
            t!("commands-keyboard-shortcuts"),
            t!("shortcuts-words"),
        ));
    if searching {
        return page
            .children(found(s, query, w))
            .child(el().key("shortcuts-end").h(16.));
    }
    let about = match tab {
        MARGO => None,
        SAME => Some(t!("shortcuts-same-help")),
        _ if setup::global() => Some(t!("shortcuts-everywhere-help")),
        _ => Some(t!("shortcuts-in-margo-help")),
    };
    let mut lines = Vec::new();
    if all || tab == MARGO {
        lines.extend(margo_lines(s, all))
    }
    if all || tab == EVERYWHERE {
        lines.extend(globals(s).map(|slot| slot_line(s, slot)))
    }
    if all || tab == SAME {
        lines.extend(same_lines(|_, _| true))
    }
    let restore = (tab != SAME && changed(s)).then(|| {
        let name = t!("shortcuts-restore");
        let hold = controls::hold(k, name, "shortcuts-restore", restore);
        findable(row().key("shortcuts-foot").child(hold), name, "")
    });
    page.children(about.map(|text| muted(text).key("shortcuts-about").w_full().wrap()))
        .child(controls::selectable_group(w, lines).key("shortcuts-lines"))
        .children(restore)
        .child(el().key("shortcuts-end").h(16.))
}

/// The popup that asks for new keys.
pub fn dialog(s: &Deck, k: &Kit, layer: &mut Vec<El>) {
    let Some(edit) = s.commands.edit else { return };
    let now = keys(s, edit.slot);
    let verdict = verdict(s, edit);
    let hint = || t!("shortcuts-hint", key = setup::MOD, alt = setup::ALT);
    let (says, more) = match &verdict {
        Verdict::Waiting if now.1 == 0 => (t!("shortcuts-none").into(), hint()),
        Verdict::Waiting => (t!("shortcuts-change").into(), hint()),
        Verdict::Free => (t!("shortcuts-free").into(), String::new()),
        Verdict::Current => (t!("shortcuts-current").into(), String::new()),
        Verdict::Bound(other) => (
            t!("shortcuts-bound", name = name(s, *other)),
            t!("shortcuts-or-replace").into(),
        ),
        Verdict::Same(Some(name)) => (
            t!("shortcuts-always", name = *name),
            t!("shortcuts-other-keys").into(),
        ),
        Verdict::Same(None) => (
            t!("shortcuts-reserved").into(),
            t!("shortcuts-other-keys").into(),
        ),
        Verdict::Unfit => (t!("shortcuts-unfit").into(), hint()),
    };
    let bad = matches!(
        verdict,
        Verdict::Bound(_) | Verdict::Same(_) | Verdict::Unfit
    );
    let shown = edit.keys.or((!edit.unfit && now.1 != 0).then_some(now));
    let inside = match shown {
        Some(key) => caps(&setup::describe(key), true),
        None => label(t!("shortcuts-press"), 15., ui(0.76)),
    };
    let field = row()
        .key("shortcut-keys")
        .w_full()
        .h(96.)
        .center()
        .radius(12.)
        .fill(ui(0.23))
        .border(1.5, if bad { brand() } else { ui(0.38) })
        .label(shown.map_or_else(|| t!("shortcuts-press").into(), setup::describe))
        .focusable(true)
        .autofocus()
        .no_focus_ring()
        .on_key(|s: &mut Deck, ev, _| {
            let enter = ev.key == Key::Enter;
            if enter {
                save(s)
            }
            enter
        })
        .child(inside);
    let status = col()
        .key("shortcut-status")
        .w_full()
        .min_h(42.)
        .mt(12.)
        .gap(3.)
        .role("status")
        .child(body(says).w_full().wrap())
        .child(muted(more).w_full().wrap());
    let mut foot = row().w_full().mt(16.).center_y().gap(8.);
    if now.1 != 0 {
        let slot = edit.slot;
        foot = foot.child(
            controls::action(k, t!("shortcuts-remove"), move |s| assign(s, slot, (0, 0)))
                .key("shortcut-remove"),
        )
    }
    foot = foot.child(el().grow(1.)).child(
        controls::action(k, t!("common-cancel"), |s| s.commands.edit = None).key("shortcut-cancel"),
    );
    let go = match verdict {
        Verdict::Free => Some(t!("common-save")),
        Verdict::Bound(_) => Some(t!("commands-replace")),
        _ => None,
    };
    foot = foot.children(go.map(|name| {
        controls::button(name)
            .variant(ButtonVariant::Contrast)
            .on_press(save)
            .build(k)
            .clickable()
            .key("shortcut-save")
    }));
    controls::dialog("shortcut", name(s, edit.slot), 420.)
        .on_close(|s: &mut Deck| s.commands.edit = None)
        .child(field)
        .child(status)
        .child(foot)
        .build(k, layer)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(s: &mut Deck, key: Key, cmd: bool) {
        let mut ev = rune::KeyEvent {
            key,
            mods: Default::default(),
        };
        ev.mods.cmd = cmd;
        assert!(super::key(s, &ev))
    }

    fn ask(s: &mut Deck, slot: Slot) {
        s.commands.edit = Some(Edit {
            slot,
            keys: None,
            unfit: false,
        })
    }

    fn says(s: &Deck) -> Verdict {
        verdict(s, s.commands.edit.unwrap())
    }

    #[test]
    fn every_action_has_one_line() {
        let mut all = ORDER.to_vec();
        all.extend([SAVE, UNDO]);
        all.sort_unstable();
        assert!(all.into_iter().eq(0..ACTIONS.len()))
    }

    #[test]
    fn free_keys_are_saved() {
        let mut s = init();
        ask(&mut s, Slot::Action(2));
        assert_eq!(says(&s), Verdict::Waiting);
        press(&mut s, Key::Command('j'), true);
        assert_eq!(says(&s), Verdict::Free);
        assert_eq!(s.commands.binding(2), (2, 78), "not before it is saved");
        save(&mut s);
        assert_eq!(s.commands.binding(2), (2, 74));
        assert!(s.commands.edit.is_none() && changed(&s));
        restore(&mut s);
        assert!(s.commands.binding(2) == (2, 78) && !changed(&s));
    }

    #[test]
    fn bound_keys_name_their_action_and_can_be_taken() {
        let mut s = init();
        ask(&mut s, Slot::Action(2));
        press(&mut s, Key::Command('d'), true);
        assert_eq!(says(&s), Verdict::Bound(Slot::Action(15)));
        save(&mut s);
        assert_eq!(s.commands.binding(2), (2, 68));
        assert_eq!(s.commands.binding(15), (0, 0));
        // Global shortcuts and those inside Margo share the same keys.
        ask(&mut s, Slot::Global(1));
        press(&mut s, Key::Command('d'), true);
        assert_eq!(says(&s), Verdict::Bound(Slot::Action(2)));
        save(&mut s);
        assert_eq!(s.commands.binding(2), (0, 0));
        assert_eq!(s.setup.keys[1], (2, 68));
        // The system reports these instead of the keyboard.
        ask(&mut s, Slot::Action(2));
        heard(&mut s, 1);
        assert_eq!(says(&s), Verdict::Bound(Slot::Global(1)));
    }

    #[test]
    fn some_keys_stay_as_they_are() {
        let mut s = init();
        ask(&mut s, Slot::Action(2));
        for (key, name) in [
            ('s', Some(commands::name(SAVE))),
            ('3', Some(t!("commands-go-screen"))),
            ('c', None),
        ] {
            press(&mut s, Key::Command(key), true);
            assert_eq!(says(&s), Verdict::Same(name));
            save(&mut s);
            assert!(s.commands.edit.is_some(), "{key} was saved")
        }
        press(&mut s, Key::Text("j".into()), false);
        assert_eq!(says(&s), Verdict::Unfit);
        press(&mut s, Key::Command('n'), true);
        assert_eq!(says(&s), Verdict::Current);
        press(&mut s, Key::Escape, false);
        assert!(s.commands.edit.is_none() && !changed(&s));
    }

    #[test]
    fn the_search_knows_names_and_keys() {
        let line = ("Duplicate screen", "Ctrl + Shift + D");
        for query in [
            "dup",
            "screen dup",
            "ctrl d",
            "Ctrl+Shift+D",
            "shift",
            "ctrl +",
        ] {
            assert!(fits(query, line.0, line.1), "{query}")
        }
        // Not one word from the name and the other from the keys.
        for query in ["ctrl k", "ctrl screen", "dice"] {
            assert!(!fits(query, line.0, line.1), "{query}")
        }
        assert!(!fits("ctrl", "Next page", ""), "without keys")
    }

    #[test]
    fn profiles_have_shortcuts_too() {
        let mut s = init();
        profiles::scene(&mut s);
        let last = globals(&s).last().unwrap();
        ask(&mut s, last);
        press(&mut s, Key::Command('j'), true);
        save(&mut s);
        assert_eq!(s.profiles.keys().last(), Some(&(2, 74)));
        assert!(name(&s, last).contains(s.profiles.choices().last().unwrap().1));
    }
}
