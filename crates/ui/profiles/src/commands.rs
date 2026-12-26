pub use margo_ui_unpack::commands::*;

use super::*;
use rune::Key;

pub fn open(s: &mut Deck) {
    s.commands.show(Mode::Palette)
}

const NAV: usize = 15;
/// The group of what was used last, and how many it shows.
const RECENT: usize = 6;
const LAST: usize = 4;

#[derive(Clone, Copy)]
enum Action {
    Run(usize),
    Screen(usize),
    Profile(usize),
    Widget(usize),
    Place(usize),
    Select(usize, usize),
}

pub struct Item {
    label: String,
    action: Action,
    group: usize,
    hint: String,
    score: i32,
    marks: Vec<usize>,
}

fn go(s: &mut Deck, p: usize, tx: &mut Tx) {
    s.panel = 2 + p;
    select_page(s, p);
    tx.scroll_into_view(screens::row_key(s, p))
}

fn run(s: &mut Deck, action: Action, tx: &mut Tx) {
    let mode = s.commands.mode;
    s.commands.close();
    let n = s.layouts.len();
    match action {
        Action::Screen(p) => go(s, p, tx),
        Action::Profile(p) => profiles::shortcut(s, p),
        Action::Widget(kind) => {
            s.panel = s.page + 2;
            layout::add(s, kind)
        }
        Action::Select(p, i) => {
            go(s, p, tx);
            layout::select(s, i)
        }
        Action::Place(to) => match mode {
            Some(Mode::Screen(from)) => {
                screens::reorder(s, from, to);
                tx.scroll_into_view(screens::row_key(s, to))
            }
            Some(Mode::Widget(i)) => layout::move_to(s, i, to),
            _ => {}
        },
        Action::Run(i) => match i {
            0 => s.commands.show(Mode::Palette),
            1 => shortcuts::open(s),
            2 => create_screen(s, tx),
            3 => startup::toggle_output(s),
            4 => {
                if s.panel == WIDGETS && mode.is_none() {
                    prefs::close(s)
                } else {
                    prefs::library(s)
                }
            }
            5 => {
                save(s);
                if s.status.is_empty() {
                    s.status = notices::done(t!("commands-layout-saved"))
                }
            }
            6 => layout::undo(s),
            7 => {
                flair::spill(s);
                s.options.colors = u8::from(!LIGHT.get());
                save(s)
            }
            8 => pack::save(s, tx, pack::What::Everything),
            9 => pack::save(s, tx, pack::What::Screens(vec![(s.profile, s.page)])),
            10 => screens::begin(s, s.page),
            11 => screens::duplicate(s, s.page, tx),
            12 => identify::show(s, tx),
            13 => move_screen(s, s.page, tx),
            14 => {
                if !s.layouts[s.page].is_empty() {
                    s.panel = 2 + s.page;
                    move_widget(s, s.edit.selected, tx)
                }
            }
            15 => s.panel = 0,
            16 => s.panel = 1,
            17 => s.panel = PREFS,
            18 => s.panel = PROFILES,
            19 => s.panel = SETUP,
            20 => go(s, (s.page + n - 1) % n, tx),
            21 => go(s, (s.page + 1) % n, tx),
            22 => unpack::choose(s, tx),
            23 => confirm_remove(s, s.page),
            24 | 25 => {
                if s.edit.selected < s.layouts[s.page].len() {
                    s.panel = 2 + s.page;
                    if i == 24 {
                        layout::duplicate(s, s.edit.selected)
                    } else {
                        layout::select(s, s.edit.selected)
                    }
                }
            }
            26 => profiles::shortcut(s, 0),
            27 => connections::show(s),
            28 => themes::open(s),
            _ => {}
        },
    }
}

pub fn chord(ev: &rune::KeyEvent) -> Option<Binding> {
    let code = match ev.key {
        Key::Command(',') => 188,
        Key::Command('/') => 191,
        _ => return setup::chord(ev),
    };
    Some((2 + 4 * u32::from(ev.mods.shift), code))
}

pub fn dispatch(s: &mut Deck, ev: &rune::KeyEvent, tx: &mut Tx) -> bool {
    if s.edit.busy() || s.sidebar.dragging() {
        return false;
    }
    if !tx.text_focused() && matches!(&ev.key,Key::Text(t) if t=="?") {
        shortcuts::open(s);
        return true;
    }
    let Some(key) = chord(ev) else { return false };
    if key == (2, 90) && (tx.text_focused() || !(2..SETUP).contains(&s.panel)) {
        return false;
    }
    if key.0 == 0 || (tx.text_focused() && key.0 & 3 == 3) {
        return false;
    }
    if key == (2, 80) || key == (6, 80) {
        s.commands.show(Mode::Palette);
        return true;
    }
    if key.0 == 2 && (49..=57).contains(&key.1) && (key.1 - 49) < s.layouts.len() as u32 {
        go(s, (key.1 - 49) as usize, tx);
        return true;
    }
    if let Some(i) = (0..ACTIONS.len()).find(|i| s.commands.binding(*i) == key) {
        run(s, Action::Run(i), tx);
        return true;
    }
    false
}

/// Keeps new keys for all actions.
pub fn store(s: &mut Deck, next: Vec<Binding>) {
    if profiles::stored()
        && profiles::write(0, "bindings.json", &serde_json::to_vec(&next).unwrap()).is_err()
    {
        s.status = t!("commands-shortcut-not-saved").into();
        return;
    }
    s.commands.bindings = next
}

fn fuzzy(q: &str, text: &str) -> Option<(i32, Vec<usize>)> {
    if q.is_empty() {
        return Some((0, vec![]));
    }
    let lower = text.to_lowercase();
    let chars: Vec<_> = lower.chars().collect();
    if let Some(start) = lower.find(q) {
        let i = lower[..start].chars().count();
        return Some((
            if lower == q { 200 } else { 130 - i as i32 },
            (i..i + q.chars().count()).collect(),
        ));
    }
    let query: Vec<_> = q.chars().collect();
    let mut best = None;
    for skip in 0..=if query.len() >= 4 { query.len() } else { 0 } {
        let mut marks = vec![];
        let mut pos = 0;
        for (i, c) in query.iter().enumerate() {
            if skip == i + 1 {
                continue;
            }
            if let Some(j) = chars[pos..].iter().position(|v| v == c) {
                marks.push(pos + j);
                pos += j + 1
            } else {
                break;
            }
        }
        if marks.len() + usize::from(skip != 0) == query.len() {
            let score = 90 - pos as i32 - if skip > 0 { 40 } else { 0 };
            if best.as_ref().is_none_or(|(v, _)| score > *v) {
                best = Some((score, marks))
            }
        }
    }
    best
}

pub fn items(s: &Deck) -> Vec<Item> {
    let mut out = vec![];
    let mut q = s.commands.query.text.trim().to_lowercase();
    let scope = match q.chars().next() {
        Some('>') => Some(0),
        Some('/') => Some(1),
        Some('#') => Some(2),
        Some('@') => Some(3),
        Some('+') => Some(4),
        _ => None,
    };
    if scope.is_some() {
        q = q[1..].trim().into()
    }
    let mut push = |label: String, action: Action, group: usize, hint: String| {
        if scope.is_some_and(|v| v != group) {
            return;
        }
        if let Some((mut score, marks)) = fuzzy(&q, &label) {
            score += s
                .commands
                .history
                .iter()
                .rev()
                .enumerate()
                .filter(|(_, l)| **l == label)
                .map(|(i, _)| if i < 4 { 8 } else { 2 })
                .sum::<i32>()
                .min(26);
            out.push(Item {
                label,
                action,
                group,
                hint,
                score,
                marks,
            })
        }
    };
    match s.commands.mode {
        Some(Mode::Screen(_)) => {
            for p in 0..s.layouts.len() {
                push(
                    t!(
                        "commands-position",
                        number = p + 1,
                        screen = display_name(s, p)
                    ),
                    Action::Place(p),
                    2,
                    String::new(),
                )
            }
        }
        Some(Mode::Widget(_)) => {
            for (id, name) in &s.commands.positions {
                push(name.clone(), Action::Place(*id), 5, String::new())
            }
        }
        _ => {
            for i in 1..ACTIONS.len() {
                if (matches!(i, 14 | 24 | 25) && s.layouts[s.page].is_empty())
                    || (i == 23 && s.layouts.len() < 2)
                    || (i == 26 && s.profiles.automatic())
                    || (i == 12 && s.displays.is_empty())
                    || (i == 6 && !s.edit.can_undo(s.page))
                {
                    continue;
                }
                push(
                    name(i).into(),
                    Action::Run(i),
                    usize::from((NAV..=21).contains(&i)),
                    hint(s, i),
                )
            }
            for p in 0..s.layouts.len() {
                push(
                    display_name(s, p),
                    Action::Screen(p),
                    2,
                    if p < 9 {
                        format!("{} + {}", setup::MOD, p + 1)
                    } else {
                        String::new()
                    },
                );
                for (i, r) in s.layouts[p].iter().enumerate() {
                    push(
                        format!("{} · {}", layout::name(r.kind), display_name(s, p)),
                        Action::Select(p, i),
                        5,
                        String::new(),
                    )
                }
            }
            for (i, (_, name)) in s.profiles.choices().enumerate() {
                push(name.into(), Action::Profile(i + 1), 3, String::new())
            }
            for i in 0..layout::DETAILS.len() {
                if i != 11 && i != 9 {
                    push(
                        t!("commands-add-widget", widget = layout::name(i)),
                        Action::Widget(i),
                        4,
                        String::new(),
                    )
                }
            }
        }
    }
    if q.is_empty() && scope.is_none() && matches!(s.commands.mode, Some(Mode::Palette)) {
        return begin(s, out);
    }
    let mut top = [i32::MIN; 6];
    for item in &out {
        top[item.group] = top[item.group].max(item.score)
    }
    out.sort_by_key(|v| {
        (
            std::cmp::Reverse(top[v.group]),
            v.group,
            std::cmp::Reverse(v.score),
        )
    });
    out
}

/// Before anything is written: what was used last, the screens, and then the rest.
fn begin(s: &Deck, mut all: Vec<Item>) -> Vec<Item> {
    let mut last: Vec<&String> = Vec::new();
    for label in s.commands.history.iter().rev() {
        let screen = |v: &Item| v.group == 2 && v.label == *label;
        if last.len() < LAST && !last.contains(&label) && !all.iter().any(screen) {
            last.push(label)
        }
    }
    let place = |v: &Item| last.iter().position(|label| **label == v.label);
    for item in &mut all {
        if place(item).is_some() {
            item.group = RECENT
        }
    }
    let order = [2, 3, 1, 4, 6, 5, 0];
    all.sort_by_key(|v| (order[v.group], place(v)));
    all
}

fn execute(s: &mut Deck, tx: &mut Tx, index: usize) {
    if let Some(item) = items(s).get(index) {
        if !matches!(item.action, Action::Place(_)) {
            s.commands.history.push(item.label.clone());
        }
        if s.commands.history.len() > 32 {
            s.commands.history.remove(0);
        }
        run(s, item.action, tx);
    }
}

pub fn key(s: &mut Deck, ev: &rune::KeyEvent, tx: &mut Tx) -> bool {
    if ev.key == Key::Escape {
        s.commands.close();
        return true;
    }
    let pressed = chord(ev).filter(|k| k.1 != 0);
    if pressed == Some(s.commands.binding(0)) {
        s.commands.close();
        return true;
    }
    if pressed == Some(s.commands.binding(1)) {
        shortcuts::open(s);
        return true;
    }
    if matches!(ev.key, Key::Up | Key::Down) {
        let rows = items(s);
        if rows.is_empty() {
            return true;
        }
        if !tx.text_focused() {
            tx.focus("palette-search", true)
        }
        let len = rows.len();
        s.commands.index = (s.commands.index + if ev.key == Key::Up { len - 1 } else { 1 }) % len;
        tx.scroll_into_view(format!("result-{}", s.commands.index));
        if let Some(item) = rows.get(s.commands.index) {
            tx.announce(
                t!(
                    "commands-result",
                    name = item.label,
                    number = s.commands.index + 1,
                    count = len
                ),
                rune::LiveRegion::Polite,
            )
        }
        return true;
    }
    if ev.key == Key::Enter && tx.text_focused() {
        execute(s, tx, s.commands.index);
        return true;
    }
    false
}

pub fn dialog(s: &Deck, k: &Kit, layer: &mut Vec<El>) {
    let Some(mode) = s.commands.mode else { return };
    let title = match mode {
        Mode::Palette => t!("commands-quick-actions"),
        Mode::Screen(_) => t!("commands-move-screen"),
        Mode::Widget(_) => t!("commands-move-widget"),
    };
    let mut list =
        controls::search_panel(col().key(format!("quick-list-{}", s.commands.query.text)))
            .h(318.)
            .gap(2.)
            .scroll(rune::ScrollSpec::default());
    let rows = items(s);
    if rows.is_empty() {
        list = list.child(
            col()
                .w_full()
                .h(260.)
                .gap(10.)
                .center()
                .child(icons::symbol("search", 26., ui(0.78)))
                .child(body(t!("commands-no-results")))
                .child(muted(if matches!(mode, Mode::Palette) {
                    t!("commands-no-results-help")
                } else {
                    t!("commands-no-position-help")
                }))
                .child(
                    controls::button(t!("common-clear-search"))
                        .on_press(|s: &mut Deck, tx: &mut Tx| {
                            s.commands.query = Default::default();
                            s.commands.index = 0;
                            tx.focus("palette-search", true)
                        })
                        .build(k)
                        .clickable(),
                ),
        )
    }
    let mut group = 99;
    for (i, item) in rows.iter().enumerate() {
        let category = [
            id!("commands-actions"),
            id!("commands-navigation"),
            id!("common-screens"),
            id!("common-profiles"),
            id!("commands-library"),
            id!("common-widgets"),
            id!("commands-recent"),
        ][item.group];
        if group != item.group {
            group = item.group;
            list = list.child(controls::section(language::text(category)))
        }
        let active = i == s.commands.index;
        let mut title = row().center_y().min_w(0.).shrink().help(item.label.clone());
        let chars: Vec<_> = item.label.chars().collect();
        let mut start = 0;
        while start < chars.len() {
            let mark = item.marks.contains(&start);
            let mut end = start + 1;
            while end < chars.len() && item.marks.contains(&end) == mark {
                end += 1
            }
            title = title.child(label(
                chars[start..end].iter().collect::<String>(),
                13.5,
                if mark {
                    if active {
                        ink(1.)
                    } else {
                        studio::accent(studio::VIOLET)
                    }
                } else if active {
                    ink(0.9)
                } else {
                    ui(0.95)
                },
            ));
            start = end;
        }
        let mut r = controls::navigation(row().w_full().h(34.).px(10.).center_y().gap(10.), active)
            .key(format!("result-{i}"))
            .role("button")
            .label(&item.label)
            .child(title)
            .child(el().grow(1.));
        if (2..RECENT).contains(&group) {
            r = r.child(el().px(7.).radius(7.).fill(ui(0.32)).child(muted(
                [
                    "",
                    "",
                    t!("common-screen"),
                    t!("common-profile"),
                    t!("common-widget"),
                    t!("common-widget"),
                ][group],
            )))
        }
        list = list.child(
            r.child(if active {
                label(&item.hint, 12., ink(1.))
            } else {
                muted(&item.hint)
            })
            .on_press(move |s: &mut Deck, tx: &mut Tx| execute(s, tx, i)),
        )
    }
    let content = col()
        .gap(10.)
        .child(
            controls::field(t!("common-search"), &s.commands.query)
                .placeholder(if matches!(mode, Mode::Palette) {
                    t!("commands-search-help")
                } else {
                    t!("commands-search-positions")
                })
                .autofocus()
                .on_edit(|s: &mut Deck| &mut s.commands.query)
                .on_change(|s: &mut Deck, tx| {
                    s.commands.index = 0;
                    tx.scroll_into_view("result-0")
                })
                .animate_edit_layout()
                .on_submit(|s: &mut Deck, tx| execute(s, tx, s.commands.index))
                .build(k)
                .key("palette-search"),
        )
        .child(list)
        .child(muted(if matches!(mode, Mode::Palette) {
            t!("commands-signs")
        } else {
            t!("commands-keys")
        }));
    controls::dialog("quick", title, 570.)
        .close_button(true)
        .on_close(|s: &mut Deck| s.commands.close())
        .child(content)
        .build(k, layer);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scopes() {
        let mut s = init();
        open(&mut s);
        s.commands.query = rune::TextEdit::new("+clck");
        assert_eq!(items(&s)[0].label, "Add Clock");
        s.commands.query = rune::TextEdit::new("#");
        assert_eq!(items(&s).len(), s.layouts.len());
        assert!(reserved((2, 84)));
    }

    #[test]
    fn it_begins_with_the_screens_and_what_was_used_last() {
        let mut s = init();
        open(&mut s);
        let screens = s.layouts.len();
        assert!(items(&s)[..screens].iter().all(|v| v.group == 2));
        let used = [name(3), name(12), name(3), &display_name(&s, 1)].map(String::from);
        s.displays = vec![rune::Display {
            id: None,
            name: None,
            position: (0, 0),
            size: (2560, 720),
            primary: false,
            scale: 1.,
        }];
        s.commands.history = used.into();
        let list = items(&s);
        assert_eq!(list[0].label, name(3));
        assert_eq!(list[1].label, name(12));
        assert_eq!(list.iter().filter(|v| v.label == name(3)).count(), 1);
        // The screens keep their order.
        for p in 0..screens {
            assert_eq!(list[2 + p].label, display_name(&s, p))
        }
    }
}
