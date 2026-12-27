//! When a profile starts by itself.
use super::*;

pub fn save_rule(s: &mut Deck) {
    let m = &s.profiles;
    let rule = m.draft_rule();
    if !rule.conditions().all(Condition::valid) {
        return;
    }
    let mut b = m.book.clone();
    if let Some(i) = m.edit {
        b.rules[i] = rule
    } else {
        b.rules.push(rule)
    }
    if commit(s, b) {
        reset_rule(&mut s.profiles)
    }
}

pub fn builder(s: &Deck, k: &Kit, w: f32, layer: &mut Vec<El>) -> El {
    let m = &s.profiles;
    let dest = controls::select("rule-profile", &m.dest, &options(m), |s: &mut Deck| {
        &mut s.profiles.dest
    })
    .label(t!("profiles-switch-to-profile"))
    .current(Some(&m.target.to_string()))
    .width(354.)
    .menu_width(400.)
    .on_choose(|s, id, _| {
        if let Ok(i) = id.parse() {
            s.profiles.target = i
        }
    })
    .build_select(s, k, layer);
    let mut line = row().w_full().h(46.).gap(8.).center_y();
    let trigger = TRIGGERS[m.kind];
    let title = trigger.title();
    let pattern = m.pattern.text.trim();
    let is_regex = title && m.mode == MatchMode::Regex;
    let check = m.mode.matcher(pattern);
    let field = controls::field(t!("profiles-match"), &m.pattern)
        .placeholder(if title {
            if is_regex {
                t!("profiles-regex-example")
            } else {
                t!("profiles-enter-title")
            }
        } else {
            t!("profiles-enter-app")
        })
        .on_edit(|s: &mut Deck| &mut s.profiles.pattern)
        .on_submit(|s: &mut Deck, _| save_rule(s))
        .build(k)
        .key(format!("pattern-{}", m.active_condition));
    line = line.child(el().grow(1.).min_w(0.).child(field));
    let sources = if title { &m.apps.titles } else { &m.apps.names };
    let mut items = sources.iter().collect::<Vec<_>>();
    items.sort();
    items.dedup();
    let choices = items
        .into_iter()
        .map(|n| OptionRow::new(n, n))
        .collect::<Vec<_>>();
    line = line.child(
        controls::select("rule-source", &m.picker, &choices, |s: &mut Deck| {
            &mut s.profiles.picker
        })
        .label(if title {
            t!("profiles-open-windows")
        } else {
            t!("profiles-running-apps")
        })
        .placeholder(if title {
            t!("profiles-choose-window")
        } else {
            t!("profiles-choose-app")
        })
        .search_placeholder(if title {
            t!("profiles-search-windows")
        } else {
            t!("profiles-search-apps")
        })
        .width(177.)
        .menu_width(if title { 490. } else { 320. })
        .on_choose(move |s, id, _| {
            s.profiles.pattern = rune::TextEdit::new(if is_regex {
                regex::escape(id)
            } else {
                id.to_owned()
            })
        })
        .build_select(s, k, layer),
    );
    let mut actions = row().w_full().gap(8.).center_y();
    if let Some(i) = m.edit {
        actions = actions.child(
            controls::button(t!("profiles-remove-rule"))
                .variant(ButtonVariant::Danger)
                .on_press(move |s: &mut Deck| s.profiles.delete_rule = Some(i))
                .build(k)
                .clickable(),
        )
    }
    actions = actions
        .child(el().grow(1.))
        .child(controls::action(k, t!("common-cancel"), |s| {
            reset_rule(&mut s.profiles)
        }));
    let draft = m.draft_rule();
    let disabled = !draft.conditions().all(Condition::valid);
    let position = m.edit.unwrap_or(m.book.rules.len());
    let duplicate = m
        .book
        .rules
        .iter()
        .enumerate()
        .find(|(i, r)| *i != position && r.same_conditions(&draft));
    actions = actions.child(controls::constrained(
        controls::button(if m.edit.is_some() {
            t!("profiles-save-rule")
        } else {
            t!("profiles-add-rule")
        })
        .variant(ButtonVariant::Contrast)
        .on_press(save_rule),
        k,
        disabled,
        t!("profiles-incomplete"),
    ));
    use rune_kit::MenuItem;

    let mut when = controls::menu(
        s,
        k,
        "rule-type",
        "When",
        Some(trigger.label()),
        m.trigger_open,
        |s| s.profiles.trigger_open = true,
    );
    for (i, t) in TRIGGERS.into_iter().enumerate() {
        when = when.item(MenuItem::new(t.label()).on_select(move |s: &mut Deck| {
            let m = &mut s.profiles;
            if t.title() != TRIGGERS[m.kind].title() {
                m.pattern = Default::default();
                m.mode = MatchMode::Contains;
                m.picker = Default::default()
            }
            m.kind = i;
            m.trigger_open = false;
            m.last = None;
            m.scan = None;
        }))
    }
    let mut rows = vec![setting(
        t!("common-when"),
        "",
        when.on_close(|s: &mut Deck| s.profiles.trigger_open = false)
            .build(k, layer),
    )];
    if title {
        let mut mode = controls::menu(
            s,
            k,
            "match-type",
            "Match",
            Some(m.mode.label()),
            m.mode_open,
            |s| s.profiles.mode_open = true,
        );
        for t in MODES {
            mode = mode.item(MenuItem::new(t.label()).on_select(move |s: &mut Deck| {
                s.profiles.mode = t;
                s.profiles.mode_open = false
            }))
        }
        rows.push(setting(
            t!("profiles-match"),
            "",
            mode.on_close(|s: &mut Deck| s.profiles.mode_open = false)
                .build(k, layer),
        ));
    }
    rows.push(line);
    if is_regex {
        rows.push(
            row()
                .h(56.)
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    col()
                        .gap(3.)
                        .child(body(t!("profiles-regex-help")))
                        .child(muted(t!("profiles-regex-ends"))),
                )
                .child(controls::action(k, t!("profiles-try-example"), |s| {
                    s.profiles.pattern = rune::TextEdit::new("Zoom|Teams")
                })),
        );
    }
    if title && !pattern.is_empty() {
        match check {
            Ok(matches) => {
                let count = m.apps.titles.iter().filter(|v| matches(v)).count();
                let summary = match count {
                    0 => t!("profiles-no-window").to_owned(),
                    count => t!("profiles-windows", count = count),
                };
                rows.push(row().h(38.).center_y().child(muted(summary)));
            }
            Err(msg) => rows.push(
                row().h(42.).center_y().child(
                    label(
                        t!("profiles-regex-invalid", msg = msg),
                        13.,
                        oklcha(if LIGHT.get() { 0.5 } else { 0.78 }, 0.16, 25., 1.),
                    )
                    .max_w(w - 38.)
                    .truncate_fade()
                    .help_when_truncated(msg),
                ),
            ),
        }
    }

    let hint = match trigger {
        Trigger::Running => t!("profiles-running-help"),
        Trigger::NotRunning => {
            t!("profiles-not-running-help")
        }
        Trigger::Focused => t!("profiles-focused-help"),
        Trigger::Title => t!("profiles-title-help"),
        Trigger::FocusedTitle => {
            t!("profiles-focused-title-help")
        }
    };
    let multi = !m.other_conditions.is_empty();
    let mut bar = row()
        .w_full()
        .h(32.)
        .center_y()
        .gap(10.)
        .child(label(
            if m.edit.is_some() {
                t!("profiles-edit-rule")
            } else {
                t!("profiles-new-rule")
            },
            15.,
            ui(0.96),
        ))
        .child(el().grow(1.));
    if multi {
        bar = bar.child(muted(t!("profiles-match-label"))).child(
            controls::segments(
                &[t!("profiles-all"), t!("profiles-any")],
                Some(m.any as usize),
            )
            .width(Some(132.))
            .on_pick(|s: &mut Deck, i: usize, _: &mut Tx| s.profiles.any = i == 1)
            .build(k)
            .clickable()
            .key("condition-mode"),
        )
    }
    bar = bar.child(
        controls::button(t!("profiles-add-condition"))
            .on_press(|s: &mut Deck, tx: &mut Tx| {
                s.profiles.add_condition();
                tx.scroll_into_view("active-condition")
            })
            .build(k)
            .key("add-condition")
            .cursor(rune::Cursor::Pointer),
    );
    let mut content = col().w(w).gap(9.);
    let mut active = Some(group(w, rows));
    for (i, c) in draft.conditions().enumerate() {
        if i == m.active_condition {
            if multi {
                content = content.child(
                    row()
                        .w_full()
                        .h(28.)
                        .center_y()
                        .justify_between()
                        .child(label(
                            t!("profiles-condition", number = i + 1),
                            13.,
                            ui(0.83),
                        ))
                        .child(
                            controls::icon_button(
                                t!("profiles-remove-condition"),
                                "trash",
                                ui(0.9),
                            )
                            .key("remove-condition")
                            .on_press(|s: &mut Deck| s.profiles.remove_condition()),
                        ),
                )
            }
            if let Some(editor) = active.take() {
                content = content
                    .child(editor.key("active-condition"))
                    .child(muted(hint).ml(6.));
            }
        } else {
            let caption = if c.valid() {
                c.label()
            } else {
                t!("profiles-needs-value").to_string()
            };
            let value = if c.pattern.is_empty() {
                t!("profiles-empty-condition")
            } else {
                &c.pattern
            };
            content = content.child(
                row()
                    .w_full()
                    .h(52.)
                    .gap(12.)
                    .px(12.)
                    .center_y()
                    .radius(8.)
                    .fill(ui(0.275))
                    .hover(controls::mark().alpha(0.05))
                    .press(controls::mark().alpha(0.1))
                    .role("button")
                    .label(t!("profiles-edit-condition", number = i + 1))
                    .focusable(true)
                    .cursor(rune::Cursor::Pointer)
                    .child(muted((i + 1).to_string()))
                    .child(
                        col()
                            .gap(2.)
                            .child(
                                body(value)
                                    .max_w(w - 110.)
                                    .truncate_fade()
                                    .help_when_truncated(value.to_owned()),
                            )
                            .child(muted(caption)),
                    )
                    .child(el().grow(1.))
                    .child(muted("›"))
                    .key(format!("condition-{i}"))
                    .on_press(move |s: &mut Deck, tx: &mut Tx| {
                        let m = &mut s.profiles;
                        m.show_condition(m.draft_conditions(), i);
                        tx.scroll_into_view("active-condition")
                    }),
            )
        }
    }
    let mut page = col().w(w).gap(12.).child(bar);
    if multi {
        page = page.child(muted(if m.any {
            t!("profiles-any-help")
        } else {
            t!("profiles-all-help")
        }))
    }
    page = page.child(content);
    if let Some((i, _)) = duplicate {
        let winner = if i < position {
            t!("profiles-other-first", number = i + 1)
        } else {
            t!("profiles-this-first").into()
        };
        page = page.child(muted(t!(
            "profiles-same-conditions",
            number = i + 1,
            winner = winner
        )))
    }
    page.child(group(w, vec![setting(t!("profiles-switch-to"), "", dest)]))
        .child(actions)
        .child(el().h(6.))
}

/// The name of a program without its ending, the way people say it.
pub fn app(file: &str) -> String {
    let lower = file.to_lowercase();
    let name = file[..lower.strip_suffix(".exe").map_or(file.len(), str::len)].trim();
    match lower.strip_suffix(".exe").unwrap_or(&lower) {
        "code" => "VS Code".into(),
        "devenv" => "Visual Studio".into(),
        "msedge" => "Edge".into(),
        "obs64" | "obs" => "OBS".into(),
        "windowsterminal" => "Terminal".into(),
        _ => {
            let mut letters = name.chars();
            let first = letters.next().into_iter().flat_map(char::to_uppercase);
            first.chain(letters).collect()
        }
    }
}

/// What a rule waits for, in words.
pub fn sentence(r: &Rule) -> String {
    let part = |c: &Condition| {
        let text = c.pattern.as_str();
        match c.trigger {
            Trigger::Running => t!("profiles-is-open", app = app(text)),
            Trigger::Focused => t!("profiles-is-in-front", app = app(text)),
            Trigger::NotRunning => t!("profiles-is-closed", app = app(text)),
            Trigger::Title => t!("profiles-window-has", text = text),
            Trigger::FocusedTitle => t!("profiles-front-window-has", text = text),
        }
    };
    let what = r.conditions().map(part).reduce(|a, b| {
        if r.any {
            t!("profiles-either", a = a, b = b)
        } else {
            t!("profiles-both", a = a, b = b)
        }
    });
    t!("profiles-when", what = what.unwrap_or_default())
}

pub fn editor_key(s: &mut Deck, ev: &rune::KeyEvent) -> bool {
    if !s.profiles.building || s.profiles.editing() {
        return false;
    }
    if ev.key == rune::Key::Escape {
        reset_rule(&mut s.profiles)
    }
    true
}
