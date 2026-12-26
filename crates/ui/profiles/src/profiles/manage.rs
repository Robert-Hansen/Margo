//! Making, copying, renaming and removing.
use super::*;

pub fn begin(s: &mut Deck, action: Action) {
    let m = &mut s.profiles;
    let name = &m.book.profiles[m.current].name;
    let draft = match action {
        Action::New => String::new(),
        Action::Copy => t!(
            "profiles-copy",
            name = name.chars().take(27).collect::<String>()
        ),
        Action::Rename => name.clone(),
    };
    m.draft = rune::TextEdit::new(draft);
    m.action = Some(action);
    s.status.clear()
}

pub fn valid_name(m: &Manager) -> bool {
    let name = m.draft.text.trim();
    !name.is_empty()
        && screens::valid(name)
        && !m.book.profiles.iter().enumerate().any(|(i, p)| {
            (i != m.current || !matches!(m.action, Some(Action::Rename)))
                && p.name.to_lowercase() == name.to_lowercase()
        })
}

pub fn make(s: &mut Deck, action: Action, id: u64) -> io::Result<()> {
    fs::create_dir_all(file(0, "profiles"))?;
    fs::create_dir(file(id, ""))?;
    if matches!(action, Action::Copy) {
        let mut files: Vec<_> = backup::FILES.map(String::from).into();
        for item in s
            .layouts
            .iter()
            .flatten()
            .filter(|r| r.kind == kinds::IMAGE)
        {
            files.push(format!("playback-{}.json", item.id))
        }
        files.push(format!("playback-{}.json", extras::WALLPAPER));
        for name in files {
            let from = file(s.profile, &name);
            if from.try_exists()? {
                fs::copy(from, file(id, &name))?;
            }
        }
    } else {
        let mut fresh = init_profile(id);
        fresh.layouts = vec![vec![]];
        fresh.names = vec![0];
        fresh.sidebar = screens::Sidebar::new(vec![String::new()]);
        save(&mut fresh);
        if !fresh.status.is_empty() {
            return Err(io::Error::other(fresh.status.text));
        }
    }
    let data = fs::read(file(id, "layout.bin"))?;
    if data.get(29..).and_then(layout::decode).is_none() {
        return Err(io::Error::other(t!("profiles-invalid-saved")));
    }
    Ok(())
}

pub fn finish(s: &mut Deck) {
    if !valid_name(&s.profiles) {
        return;
    }
    let Some(action) = s.profiles.action else {
        return;
    };
    if s.profiles.read_only {
        return;
    }
    let name = s.profiles.draft.text.trim().to_owned();
    let mut b = s.profiles.book.clone();
    if matches!(action, Action::Rename) {
        b.profiles[s.profiles.current].name = name;
        if commit(s, b) {
            access::audit(s, "rename profile", s.profile);
            s.profiles.action = None
        }
        return;
    }
    if stored() && !file(s.profile, "layout.bin").exists() {
        save(s);
        if !s.status.is_empty() {
            return;
        }
    }
    let id = layout::fresh_id();
    if stored() && make(s, action, id).is_err() {
        s.status = t!("profiles-not-created").into();
        s.profiles.action = None;
        return;
    }
    let i = b.profiles.len();
    b.profiles.push(Profile {
        id,
        name,
        key: (0, 0),
    });
    b.manual = Some(i);
    if commit(s, b) {
        s.profiles.action = None;
        access::audit(s, "create profile", id);
        switch(s, i, false);
        setup::refresh_keys(s)
    }
}

pub fn options(m: &Manager) -> Vec<OptionRow> {
    m.book
        .profiles
        .iter()
        .enumerate()
        .map(|(i, p)| OptionRow::new(i.to_string(), &p.name))
        .collect()
}

pub fn can_delete(s: &Deck) -> bool {
    let m = &s.profiles;
    m.current != 0
        && s.profile != 0
        && !m.read_only
        && m.book
            .profiles
            .get(m.current)
            .is_some_and(|p| p.id == s.profile)
}

pub fn request_delete(s: &mut Deck) {
    s.profiles.actions = false;
    if can_delete(s) {
        s.profiles.delete_id = Some(s.profile);
    }
}

pub fn confirm_delete(s: &mut Deck) {
    if s.access.viewer {
        return;
    }
    // Bind the confirmation to the original profile even if the selection changes.
    if s.profiles.delete_id.take() != Some(s.profile) || !can_delete(s) {
        return;
    }
    if !available(0) {
        s.status = t!("profiles-no-default").into();
        return;
    }
    let mut b = s.profiles.book.clone();
    let index = s.profiles.current;
    let removed = b.profiles.remove(index);
    b.keep(|_, r| r.target != index);
    for target in b.rules.iter_mut().map(|r| &mut r.target) {
        if *target > index {
            *target -= 1
        }
    }
    b.order.rest = match b.order.rest {
        rest if rest == index => 0,
        rest if rest > index => rest - 1,
        rest => rest,
    };
    b.manual = b.manual.map(|_| 0);
    if !commit(s, b) {
        return;
    }
    access::audit(s, "delete profile", removed.id);
    activate(s, 0);
    setup::refresh_keys(s);
    s.status = notices::done(t!("profiles-deleted"));
    // Media paths point outside this directory. Only remove the app-owned profile files.
    if stored()
        && let Err(e) = fs::remove_dir_all(file(removed.id, ""))
        && e.kind() != io::ErrorKind::NotFound
    {
        s.status = notices::check(t!("profiles-files-remain"))
    }
}

pub fn dialog(s: &Deck, k: &Kit, layer: &mut Vec<El>) {
    if let Some(i) = s.profiles.delete_rule {
        let cancel = |s: &mut Deck| s.profiles.delete_rule = None;
        controls::alert("delete-rule", t!("profiles-remove-rule-question"), 406.)
            .on_close(cancel)
            .child(notices::critical(t!("common-no-undo")))
            .child(
                controls::footer()
                    .child(controls::action(k, t!("common-cancel"), cancel))
                    .child(
                        controls::button(t!("profiles-remove-rule"))
                            .variant(ButtonVariant::Danger)
                            .on_press(move |s: &mut Deck| {
                                if s.profiles.delete_rule.take() != Some(i)
                                    || s.profiles.edit != Some(i)
                                    || i >= s.profiles.book.rules.len()
                                {
                                    return;
                                }
                                let mut b = s.profiles.book.clone();
                                b.keep(|n, _| n != i);
                                if commit(s, b) {
                                    reset_rule(&mut s.profiles);
                                    access::audit(s, "remove rule", i + 1);
                                    s.status = notices::done(t!("profiles-rule-removed"))
                                }
                            })
                            .build(k)
                            .clickable(),
                    ),
            )
            .build(k, layer);
        return;
    }
    if s.profiles.delete_id == Some(s.profile) && can_delete(s) {
        let name = &s.profiles.book.profiles[s.profiles.current].name;
        let cancel = |s: &mut Deck| s.profiles.delete_id = None;
        controls::alert("delete-profile", t!("profiles-delete-question"), 406.)
            .on_close(cancel)
            .child(
                col()
                    .gap(6.)
                    .child(
                        body(name)
                            .max_w(358.)
                            .truncate_fade()
                            .help_when_truncated(name.clone()),
                    )
                    .child(muted(t!("profiles-delete-help")))
                    .child(notices::critical(t!("common-no-undo"))),
            )
            .child(
                controls::footer()
                    .child(
                        controls::action(k, t!("common-cancel"), cancel)
                            .key("cancel-delete-profile"),
                    )
                    .child(
                        controls::button(t!("profiles-delete"))
                            .variant(ButtonVariant::Danger)
                            .on_press(confirm_delete)
                            .build(k)
                            .key("confirm-delete-profile")
                            .cursor(rune::Cursor::Pointer),
                    ),
            )
            .build(k, layer);
        return;
    }

    let m = &s.profiles;
    let Some(action) = m.action else { return };
    let title = match action {
        Action::New => t!("profiles-new"),
        Action::Copy => t!("profiles-duplicate"),
        Action::Rename => t!("profiles-rename"),
    };
    let cancel = |s: &mut Deck| s.profiles.action = None;
    controls::dialog("profile-name", title, 390.)
        .on_close(cancel)
        .child(
            controls::field(t!("profiles-name"), &m.draft)
                .placeholder(t!("profiles-name"))
                .autofocus()
                .select_all_on_focus(true)
                .on_edit(|s: &mut Deck| &mut s.profiles.draft)
                .on_submit(|s: &mut Deck, _| finish(s))
                .build(k),
        )
        .child(
            muted(if !m.draft.text.trim().is_empty() && !valid_name(m) {
                t!("profiles-name-unique")
            } else {
                t!("profiles-name-help")
            })
            .mt(8.),
        )
        .child(
            controls::footer()
                .child(controls::action(k, t!("common-cancel"), cancel))
                .child(controls::constrained(
                    controls::button(if matches!(action, Action::Rename) {
                        t!("common-rename")
                    } else {
                        t!("profiles-create")
                    })
                    .variant(ButtonVariant::Contrast)
                    .on_press(finish),
                    k,
                    !valid_name(m),
                    t!("profiles-name-needed"),
                )),
        )
        .build(k, layer);
}
