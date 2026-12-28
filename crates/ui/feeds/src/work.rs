#[cfg(test)]
mod tests;

pub use margo_ui_calendar::work::*;

use super::*;

/// The side of the button that opens a page.
const OPEN: f32 = 93.;

/// Tells which widgets somebody can see. Only these ask for something new.
pub fn watch(s: &Deck, window: bool) {
    let shown = window || s.active && !s.strip.still();
    let page = s.layouts.get(s.page).filter(|_| shown);
    let seen = page.into_iter().flat_map(|page| layout::seen(page));
    *s.work.view.lock().unwrap() = seen.map(|r| r.id).collect()
}

pub fn valid_calendar(address: &str) -> bool {
    endpoint(calendar::KIND, address).is_ok() && address.len() <= 1500
}

fn stock_rows(s: &Deck, id: u64, w: f32, k: &Kit, layer: &mut Vec<El>) -> Vec<El> {
    let (list, mode) = s.work.watchlist(id);
    let picker = lookup::menu(s, k, layer, w, Some(id));
    let remove = controls::constrained(
        controls::button(t!("common-remove")).on_press(move |s: &mut Deck| pick_stock(s, id, "")),
        k,
        list.is_empty(),
        t!("feeds-watchlist-empty"),
    );
    let detail = if list.is_empty() {
        t!("feeds-watchlist-search").into()
    } else {
        t!("feeds-watchlist-count", count = list.len())
    };
    vec![
        setting(
            t!("feeds-watchlist"),
            &detail,
            row().center_y().gap(8.).child(picker).child(remove),
        ),
        setting(
            t!("feeds-rotate"),
            "",
            controls::choice(
                k,
                "rotate-quotes",
                &[
                    t!("common-off"),
                    &t!("common-seconds-medium", count = 5),
                    &t!("common-seconds-medium", count = 15),
                    &t!("common-minutes-short", count = 1),
                ],
                mode as usize,
                move |s, n| {
                    let mut entries = s.work.entries.lock().unwrap();
                    let e = entries.entry(id).or_default();
                    e.checked = n as u8;
                    e.rotated = Some(Instant::now())
                },
            ),
        ),
    ]
}

fn apply(s: &mut Deck, r: layout::Widget) {
    let source = s.work_input.text.trim().to_owned();
    let valid = match r.kind {
        calendar::KIND if source.is_empty() => true,
        k if fetches(k) => endpoint(r.kind, &source).is_ok(),
        kinds::CHECKLIST => {
            source.split('|').count() <= 3 && source.split('|').all(|t| !t.trim().is_empty())
        }
        kinds::NOTE => !source.is_empty() && source.chars().count() <= 90,
        _ => chrono::NaiveDate::parse_from_str(&source, "%Y-%m-%d").is_ok(),
    };
    if !valid || source.len() > 1500 {
        s.status = notices::check(t!("feeds-check", what = spec(r.kind).1));
        return;
    }
    let checked = s
        .work
        .config(r.id)
        .filter(|v| v.0 == source)
        .map_or(0, |v| v.1);
    s.work.set(r.id, source, checked);
    save(s);
    s.work.tick(&s.layouts, s.scenes.wants_meetings());
}

/// The tasks and their checks without the `i`th, if that still is `name`.
fn without(source: &str, checked: u8, i: usize, name: &str) -> (String, u8) {
    let mut tasks: Vec<_> = source.split('|').collect();
    if tasks.get(i) != Some(&name) {
        return (source.into(), checked);
    }
    tasks.remove(i);
    let low = checked & ((1 << i) - 1);
    (tasks.join("|"), low | (checked >> (i + 1)) << i)
}

#[cfg(any(test, feature = "testing"))]
#[test]
fn a_deleted_task_takes_its_check_along() {
    assert_eq!(without("a|b|c", 0b101, 0, "a"), ("b|c".into(), 0b10));
    assert_eq!(without("a|b|c", 0b101, 1, "b"), ("a|c".into(), 0b11));
    assert_eq!(without("a|b", 0b1, 1, "x"), ("a|b".into(), 0b1));
    assert_eq!(without("a", 0b1, 0, "a"), (String::new(), 0));
}

pub fn settings(s: &Deck, r: layout::Widget, w: f32, k: &Kit, layer: &mut Vec<El>) -> Vec<El> {
    let (_, title, example) = spec(r.kind);
    let input = controls::field(title, &s.work_input)
        .placeholder(example)
        .on_edit(|s: &mut Deck| &mut s.work_input)
        .on_submit(move |s: &mut Deck, _| apply(s, r))
        .build(k)
        .key("work-input");
    let own = r.kind == calendar::KIND;
    let mut rows = vec![setting(
        if own {
            t!("feeds-other-calendar")
        } else {
            title
        },
        if own {
            t!("feeds-other-calendar-help")
        } else {
            ""
        },
        row()
            .center_y()
            .gap(8.)
            .child(el().w(controls::FIELD).child(input))
            .child(
                controls::button(t!("common-apply"))
                    .on_press(move |s: &mut Deck| apply(s, r))
                    .build(k)
                    .clickable(),
            ),
    )];
    if r.kind == kinds::STOCK {
        rows = stock_rows(s, r.id, w, k, layer)
    }
    if own {
        rows.insert(0, connections::line(s, r.kind, k));
        rows.push(calendar::settings(s, r.id, k))
    }
    if fetches(r.kind) {
        let p = s.page;
        let i = s.edit.selected;
        let names = cadence(r.kind).map(|v| {
            if v >= 3600 {
                t!("common-hours-short", count = v / 3600)
            } else if v >= 60 {
                t!("common-minutes-short", count = v / 60)
            } else {
                t!("common-seconds-medium", count = v)
            }
        });
        let source = match r.kind {
            kinds::STOCK => t!("feeds-about-stocks"),
            kinds::CRYPTO => t!("feeds-about-crypto"),
            kinds::EXCHANGE => t!("feeds-about-exchange"),
            kinds::RSS => t!("feeds-about-rss"),
            kinds::NPM => t!("feeds-about-npm"),
            kinds::REPOSITORY => t!("feeds-about-repository"),
            calendar::KIND => {
                t!("connections-calendar-help")
            }
            _ => t!("feeds-about-github"),
        };
        rows.push(setting(
            t!("feeds-refresh"),
            source,
            controls::choice(
                k,
                "refresh",
                &names.each_ref().map(String::as_str),
                r.mode as usize,
                move |s, n| s.layouts[p][i].mode = n as u8,
            ),
        ));
    }
    rows
}

pub fn draw(s: &Deck, item: layout::Widget, w: f32, h: f32, preview: bool) -> El {
    let layout::Widget { kind, id, face, .. } = item;
    let (name, _, default) = spec(kind);
    let e = s
        .work
        .entries
        .lock()
        .unwrap()
        .get(&id)
        .cloned()
        .unwrap_or_else(|| Entry {
            source: default.into(),
            ..Default::default()
        });
    if kind == calendar::KIND {
        let own = !e.source.is_empty();
        if !preview
            && !own
            && let Some(rest) = connections::rest(s, kind)
        {
            let words = [
                "calendar",
                t!("widgets-calendar"),
                t!("calendar-connect-help"),
            ];
            return connections::asleep(s, rest, words, kind, w, h);
        }
        let unset = !own && s.work.calendar().is_empty();
        if unset && !preview {
            let text = t!("calendar-connect-help");
            return connections::notice(
                s,
                "calendar",
                t!("widgets-calendar"),
                text,
                Some(kind),
                w,
                h,
            );
        }
        let problem = if unset {
            Some(t!("calendar-set-up"))
        } else if e.got == 0 {
            let waits = t!("common-loading");
            Some(e.error.filter(|_| !e.touched).unwrap_or(waits))
        } else {
            None
        };
        return calendar::draw(s, item, &e, problem, w, h, preview);
    }
    let whole = w * 0.93;
    let u = (whole / 330.).min(h / 226.);
    let page = e.readings.get(e.index).and_then(|r| page(&r.2).1);
    // The page opens on the computer, so who only watches cannot do it.
    let page = page.filter(|_| !preview && !s.access.viewer);
    let width = whole - if page.is_some() { (OPEN + 10.) * u } else { 0. };
    let c = tint(s);
    let head = |t: &str| label(t, 23. * u, c).max_w(width).truncate_fade();
    let small = |t: &str| label(t, 18. * u, ink(0.78)).max_w(width).truncate_fade();
    let mut card = col().w(width).gap(7. * u);
    if kind == kinds::STOCK && e.source.is_empty() {
        return card
            .child(head(t!("feeds-stocks")))
            .child(small(t!("feeds-add-company")));
    }
    if kind == kinds::CHECKLIST && e.source.trim().is_empty() {
        return card
            .child(head(t!("counters-tasks")))
            .child(small(t!("counters-tasks-empty")));
    }
    if kind == kinds::CHECKLIST {
        let mut list = col();
        for (i, t) in e.source.split('|').take(3).enumerate() {
            let done = e.checked & (1 << i) != 0;
            let line = row()
                .w(width)
                .h(sheet::TOUCH * u)
                .center_y()
                .gap(10. * u)
                .radius(11. * u)
                .fill(ink(0.29))
                .child(el().w(4. * u))
                .child(flair::tick(
                    &format!("task-{id}-{i}"),
                    done,
                    29. * u,
                    c.alpha(0.6),
                    c,
                ))
                .child(
                    label(t.trim(), 23. * u, ink(if done { 0.65 } else { 0.98 }))
                        .max_w(width - 72. * u)
                        .truncate_fade(),
                );
            let name = t.trim();
            let gone = t.to_string();
            list = list.child(if preview {
                line.mb(7. * u)
            } else {
                let swipe = flair::Swipe {
                    key: format!("task-{id}-{i}"),
                    size: [width, sheet::TOUCH * u],
                    radius: 11. * u,
                    u,
                    fold: flair::Fold::Up,
                    gap: 7. * u,
                    screens: true,
                };
                let check = move |s: &mut Deck| {
                    s.work
                        .entries
                        .lock()
                        .unwrap()
                        .entry(id)
                        .or_insert_with(|| Entry {
                            source: default.into(),
                            ..Default::default()
                        })
                        .checked ^= 1 << i;
                    s.work.save();
                };
                swipe.row(line, Some(Box::new(check)), name, move |s| {
                    let old = s.work.config(id).unwrap_or((default.into(), 0));
                    let (source, checked) = without(&old.0, old.1, i, &gone);
                    s.work.set(id, source, checked);
                    s.work.save();
                })
            })
        }
        return card.child(list);
    }
    let (title, value, detail) = if kind == kinds::NOTE {
        (name.to_string(), e.source.clone(), String::new())
    } else if kind == kinds::DEADLINE {
        let left = chrono::NaiveDate::parse_from_str(&e.source, "%Y-%m-%d")
            .map(|d| (d - Local::now().date_naive()).num_days());
        (
            name.into(),
            match left {
                Ok(0) => t!("dates-today").into(),
                Ok(n) if n < 0 => t!("dates-days-ago", count = -n),
                Ok(n) => t!("dates-days", count = n),
                Err(_) => t!("dates-set").into(),
            },
            e.source.clone(),
        )
    } else if let Some((title, value, detail)) = e.readings.get(e.index) {
        // The reason matters more than what stands there otherwise.
        let words = e.error.unwrap_or(work::page(detail).0);
        (title.clone(), value.clone(), words.into())
    } else {
        (
            name.into(),
            e.source.clone(),
            e.error
                .filter(|_| !e.touched)
                .unwrap_or(if id == 0 {
                    t!("feeds-preview")
                } else {
                    t!("common-connecting")
                })
                .into(),
        )
    };
    if face != 0 && faces::names(kind).is_some() {
        let size = |area: f32, limit: f32| {
            (area / (value.chars().count().max(1) as f32 * 0.62)).min(limit * u)
        };
        if face == 1 {
            card = card.center().child(head(&title)).child(updates::value(
                s,
                id,
                0,
                value.clone(),
                size(width, 66.),
                ink(1.),
            ));
        } else {
            card = card.child(
                row()
                    .w(width)
                    .center_y()
                    .justify_between()
                    .child(head(&title).max_w(width * 0.42))
                    .child(updates::value(
                        s,
                        id,
                        0,
                        value.clone(),
                        size(width * 0.55, 36.),
                        ink(1.),
                    )),
            );
        }
    } else {
        card = card.child(head(&title));
        if matches!(kind, kinds::RSS | kinds::PULLS | kinds::NOTE) {
            // Beside the button the lines are shorter, so there are more of them.
            let (count, size) = match kind {
                kinds::NOTE => (4, 24.),
                _ if page.is_some() => (4 - usize::from(e.error.is_some()), 23.),
                _ => (3 - usize::from(e.error.is_some()), 27.),
            };
            for (i, line) in wrapped(&value, (width / (u * size * 0.59)) as usize, count)
                .into_iter()
                .enumerate()
            {
                card = card.child(
                    updates::value(s, id, i, line, size * u, ink(0.98))
                        .max_w(width)
                        .truncate_fade(),
                )
            }
        } else {
            let size = if matches!(kind, kinds::REPOSITORY..=kinds::RELEASES) {
                32. * u
            } else {
                46. * u
            };
            card = card.child(
                updates::value(s, id, 0, value, size, ink(0.99))
                    .max_w(width)
                    .truncate_fade(),
            )
        }
    }
    if !detail.is_empty() {
        card = card.child(small(&detail))
    }
    let count = e.readings.len();
    let failed = e.error.is_some();
    let touch = move |s: &mut Deck| {
        if let Some(e) = s.work.entries.lock().unwrap().get_mut(&id) {
            e.rotated = Some(Instant::now());
            e.index = (e.index + 1) % e.readings.len().max(1);
            if e.error.is_some() {
                e.again(Local::now().timestamp())
            }
        }
    };
    let touched = |card: El| {
        if preview || count < 2 && !failed {
            card
        } else {
            gesture(card.key(format!("feed-{id}")), u, touch)
        }
    };
    if count == 0 {
        return touched(card);
    }
    let status = if e.touched {
        t!("feeds-state-updating")
    } else if failed {
        t!("feeds-state-stale")
    } else if e.busy {
        t!("feeds-state-updating")
    } else {
        t!("feeds-state-fetched")
    };
    let suffix = if count > 1 {
        format!("{} / {}  ›", e.index + 1, count)
    } else {
        String::new()
    };
    card = card.child(
        row()
            .w(width)
            .justify_between()
            .child(small(&format!("{status} {}", calendar::moment(e.got))))
            .child(small(&suffix)),
    );
    let card = touched(card);
    let Some(page) = page.map(String::from) else {
        return card;
    };
    let face = col()
        .size(OPEN * u, OPEN * u)
        .center()
        .radius(20. * u)
        .fill(ink(0.29))
        .child(icons::symbol("out", 32. * u, ink(0.98)))
        .label(t!("common-open"));
    let open = gesture(face, u, move |_| platform::open_link(&page));
    row()
        .w(whole)
        .center_y()
        .justify_between()
        .child(card)
        .child(open.key(format!("feed-open-{id}")))
}
