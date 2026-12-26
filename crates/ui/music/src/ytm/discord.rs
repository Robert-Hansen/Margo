pub use margo_ui_kit::ytm::discord::*;

use super::*;

const LINES: &[(&str, &str)] = &[
    ("title", id!("music-song-title")),
    ("artist", id!("music-artist")),
    ("album", id!("music-album")),
    ("nothing", id!("common-none")),
];
const BUTTONS: &[(&str, &str)] = &[
    ("song", id!("music-song")),
    ("artist", id!("music-artist")),
    ("album", id!("music-album")),
    ("none", id!("common-none")),
];
// Use the same dimensions for the text field, Apply button and menu targets.
const CONTROL_H: f32 = TOUCH;
const FIELD_W: f32 = 360.;
const FIELD_TEXT: f32 = 21.;

/// The title and choices of one list setting.
pub fn setting(i: usize) -> (&'static str, &'static [(&'static str, &'static str)]) {
    match i {
        0 => (
            id!("music-member-list"),
            &[
                ("name", id!("music-app-name")),
                ("line1", id!("music-line", 1)),
                ("line2", id!("music-line", 2)),
                ("both", id!("music-both-lines")),
            ],
        ),
        1 => (id!("music-line", 1), LINES),
        2 => (id!("music-line", 2), LINES),
        3 => (id!("music-line", 3), LINES),
        4 => (
            id!("music-badge"),
            &[
                ("nothing", id!("common-none")),
                ("app_icon", id!("editor-app-icon")),
            ],
        ),
        5 => (id!("music-first-button"), BUTTONS),
        _ => (id!("music-second-button"), BUTTONS),
    }
}

pub fn value(card: &Card, i: usize) -> &str {
    match i {
        0 => &card.status,
        1..=3 => &card.lines[i - 1],
        4 => &card.badge,
        _ => &card.buttons[i - 5],
    }
}

pub fn value_mut(card: &mut Card, i: usize) -> &mut String {
    match i {
        0 => &mut card.status,
        1..=3 => &mut card.lines[i - 1],
        4 => &mut card.badge,
        _ => &mut card.buttons[i - 5],
    }
}

fn option(s: &Deck, i: usize, w: f32, u: f32) -> El {
    let (title, items) = setting(i);
    let title = &language::named(title);
    let current = value(&s.ytm.prefs.discord.card, i);
    let selected = items.iter().find(|(id, _)| *id == current).map_or_else(
        || t!("music-choose").into(),
        |(_, text)| language::named(text),
    );
    let selected = label(selected, FIELD_TEXT * u, ink(0.97));
    row()
        .size(w, 76. * u)
        .center_y()
        .radius(15. * u)
        .fill(ink(0.19))
        .child(el().w(20. * u))
        .child(label(title, 23. * u, ink(0.95)))
        .child(el().grow(1.))
        .child(
            touch::trigger(title, selected, FIELD_W * u, u, Picker::Discord(i))
                .key(format!("discord-{i}-trigger")),
        )
        .child(el().w(20. * u))
}

pub fn preview(s: &Deck, w: f32, u: f32, stacked: bool) -> El {
    let m = &s.ytm;
    let d = &m.prefs.discord;
    let c = &d.card;
    let name = if d.app_name.trim().is_empty() {
        NAME
    } else {
        d.app_name.trim()
    };
    let art = !d.hide_details
        && c.art
        && m.now()
            .is_some_and(|t| !t.art.is_empty() && t.art.len() <= 256);
    let mut body = col().gap(5. * u);
    let mut lines = [""; 3];
    if let Some(t) = m.now().filter(|_| !d.hide_details) {
        for (i, key) in c.lines.iter().enumerate() {
            let line = match key.as_str() {
                "title" => &t.title,
                "artist" => &t.artist,
                "album" => &t.album_title,
                _ => "",
            };
            if !line.is_empty() && (i != 2 || art) {
                lines[i] = line;
            }
        }
    }
    let status = if !d.enabled {
        t!("music-sharing-off")
    } else if m.playback == Playback::Paused && !d.when_paused {
        t!("music-hidden-paused")
    } else if m.presence_key().is_none() {
        t!("music-nothing-playing")
    } else if m.playback == Playback::Paused {
        t!("common-paused")
    } else {
        t!("music-playing")
    };
    let member = match c.status.as_str() {
        "line1" if !lines[0].is_empty() => lines[0].to_owned(),
        "line2" if !lines[1].is_empty() => lines[1].to_owned(),
        "both" if !lines[0].is_empty() || !lines[1].is_empty() => lines[..2]
            .iter()
            .copied()
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
            .join(" - "),
        _ => name.to_owned(),
    };
    let panel_width = if stacked { w } else { w * 0.56 };
    let member_width = if stacked {
        w
    } else {
        w - panel_width - 16. * u
    };
    let width = panel_width - if art { 168. * u } else { 48. * u };
    body = body.child(music::scrolling_label(
        &t!("music-listening-to", name = name),
        22. * u,
        width,
        ink(0.86),
    ));
    if m.now().is_none() {
        body = body.child(label(t!("music-preview-empty"), 20. * u, ink(0.75)));
    }
    for (i, line) in lines.iter().filter(|l| !l.is_empty()).enumerate() {
        body = body.child(music::scrolling_label(
            line,
            if i == 0 { 25. * u } else { 20. * u },
            width,
            ink(if i == 0 { 1. } else { 0.8 }),
        ));
    }
    if c.progress
        && !d.hide_details
        && m.playback == Playback::Playing
        && m.now().is_some_and(|t| t.len > 0)
    {
        body = body.child(
            el().size(width, 5. * u)
                .radius(3. * u)
                .fill(ink(0.35))
                .child(
                    el().size(width * m.fraction(), 5. * u)
                        .radius(3. * u)
                        .fill(ink(0.95)),
                ),
        );
    }
    let mut card = row()
        .size(panel_width, 174. * u)
        .radius(16. * u)
        .fill(ink(0.23))
        .center_y()
        .gap(18. * u)
        .child(el().w(2. * u));
    if let Some(t) = m.now().filter(|_| art) {
        card = card.child(cover(s, t, 112. * u, false));
    }
    col()
        .gap(10. * u)
        .child(
            row()
                .w(w)
                .center_y()
                .child(label(t!("music-preview"), 26. * u, ink(1.)))
                .child(el().grow(1.))
                .child(label(status, 19. * u, ink(0.78))),
        )
        .child(
            (if stacked { col() } else { row() })
                .gap(16. * u)
                .child(card.child(body))
                .child(
                    col()
                        .size(member_width, if stacked { 128. * u } else { 174. * u })
                        .center()
                        .gap(14. * u)
                        .radius(16. * u)
                        .fill(ink(0.20))
                        .child(label(t!("music-member-list"), 20. * u, ink(0.75)))
                        .child(music::scrolling_label(
                            &member,
                            24. * u,
                            member_width - 48. * u,
                            ink(0.98),
                        )),
                ),
        )
}

pub fn panel(s: &Deck, mut p: El, w: f32, u: f32, stacked: bool) -> El {
    let m = &s.ytm;
    let d = &m.prefs.discord;
    let c = &d.card;
    macro_rules! toggle {
        ($name:expr,$($field:tt)+)=>{music_switch($name,d.$($field)+,w,u,|m|{let d=&mut m.prefs.discord;d.$($field)+ = !d.$($field)+;})};
    }
    p = p
        .child(toggle!(t!("music-share"), enabled).key("discord-enabled"))
        .child(label(link_text(m), 19. * u, ink(0.76)))
        .child(toggle!(t!("music-share-paused"), when_paused))
        .child(toggle!(t!("music-hide-details"), hide_details).key("discord-private"))
        .child(label(t!("music-hide-details-help"), 19. * u, ink(0.76)))
        .child(el().h(12. * u));
    if !stacked {
        p = p.child(preview(s, w, u, false)).child(el().h(12. * u));
    }
    let name = touch::field(t!("music-app-name"), &m.discord_name, u, |f| {
        f.placeholder(NAME)
            .on_edit(|s: &mut Deck| &mut s.ytm.discord_name)
            .on_submit(|s: &mut Deck, _| apply_name(&mut s.ytm))
    })
    .key("discord-name");
    p = p.child(
        row()
            .size(w, 76. * u)
            .center_y()
            .radius(15. * u)
            .fill(ink(0.19))
            .child(el().w(20. * u))
            .child(label(t!("music-app-name"), 23. * u, ink(0.95)))
            .child(el().grow(1.))
            .child(el().w(FIELD_W * u).child(name))
            .child(el().w(12. * u))
            .child(
                key(
                    t!("common-apply"),
                    118. * u,
                    CONTROL_H * u,
                    true,
                    apply_name,
                )
                .key("discord-apply"),
            )
            .child(el().w(20. * u)),
    );
    if d.hide_details {
        return p;
    }
    let links = [1, 2].map(|line| t!("music-link", line = line));
    p = p
        .child(option(s, 0, w, u))
        .child(label(t!("music-profile-card"), 26. * u, ink(1.)))
        .child(option(s, 1, w, u))
        .child(toggle!(&links[0], card.links[0]))
        .child(option(s, 2, w, u))
        .child(toggle!(&links[1], card.links[1]))
        .child(toggle!(t!("music-album-art"), card.art));
    if c.art {
        p = p
            .child(toggle!(t!("music-link-artwork"), card.art_link))
            .child(option(s, 3, w, u))
            .child(option(s, 4, w, u));
    }
    p = p
        .child(toggle!(t!("music-playback-time"), card.progress))
        .child(toggle!(t!("music-show-buttons"), card.show_buttons));
    if c.show_buttons {
        p = p
            .child(label(t!("music-links-help"), 19. * u, ink(0.78)))
            .child(option(s, 5, w, u))
            .child(option(s, 6, w, u));
    }
    p
}

/// Whether sharing works, and what to do when it does not.
pub fn link_text(m: &State) -> &'static str {
    let d = &m.prefs.discord;
    if d.enabled {
        match m.discord_link.as_str() {
            "connected" => t!("music-discord-connected"),
            "closed" => t!("music-discord-closed"),
            "stopped" => t!("music-discord-stopped"),
            "unknown" => t!("music-discord-unknown"),
            "refused" => t!("music-discord-refused"),
            _ => t!("music-discord-start"),
        }
    } else {
        t!("music-discord-help")
    }
}

fn apply_name(m: &mut State) {
    m.prefs.discord.app_name = m.discord_name.text.trim().chars().take(64).collect();
    m.discord_name = rune::TextEdit::new(m.prefs.discord.app_name.clone());
    m.save()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connection_state_is_shown() {
        let mut s = init();
        scene(&mut s);
        let m = &mut s.ytm;
        m.prefs.discord.enabled = true;
        assert_eq!(m.presence_event()["app"], APP_ID);
        assert_eq!(m.presence_event()["prefs"]["app_name"], "Music");
        m.prefs.discord.app_name = "Mine".into();
        assert_eq!(m.presence_event()["prefs"]["app_name"], "Mine");
        assert_eq!(link_text(m), "Play a song to start sharing.");
        m.receive(json!({"discord":"connected"}));
        assert_eq!(link_text(m), "Connected to Discord.");
    }

    #[test]
    fn presence_requires_opt_in_and_respects_privacy() {
        let mut s = init();
        scene(&mut s);
        let m = &mut s.ytm;
        assert!(m.presence_event()["prefs"].is_null());
        m.prefs.discord.enabled = true;
        assert_eq!(m.presence_event()["track"]["id"], "0");
        m.playback = Playback::Paused;
        assert!(m.presence_event()["prefs"].is_null());
        m.prefs.discord.when_paused = true;
        assert_eq!(m.presence_event()["paused"], true);
        m.prefs.discord.hide_details = true;
        assert!(m.presence_event()["track"].is_null() && m.presence_event()["ms"].is_null());
        let saved = serde_json::to_value(&m.prefs).unwrap();
        let prefs: Preferences = serde_json::from_value(saved).unwrap();
        assert!(prefs.discord.enabled && prefs.discord.hide_details);
        m.playback = Playback::Idle;
        assert!(m.presence_event()["prefs"].is_null());
    }
}
