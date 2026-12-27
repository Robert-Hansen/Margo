//! The Updates page, channel confirmation and automatic settings copies.
use controls::{Feedback, body, group, muted, setting};
use margo_ui_profiles::*;
use release::{Ask, Channel, Fault, Kind, Offer, Step};
use rune::{El, ScrollSpec, Tx, col, el, row};
use rune_kit::{ButtonVariant, Kit};

pub fn page(s: &Deck, w: f32, k: &Kit) -> El {
    let nightly = s.release.choice.channel == Channel::Nightly;
    let channel = if nightly {
        t!("support-nightly")
    } else {
        t!("support-stable")
    };
    let help = if nightly {
        t!("updates-nightly-help")
    } else {
        t!("updates-stable-help")
    };
    let list = col()
        .w(w)
        .h_full()
        .min_h(0.)
        .gap(12.)
        .scroll(ScrollSpec::default())
        .child(finder::findable(
            card(s, &s.release.step, k),
            t!("prefs-updates"),
            t!("prefs-updates-words"),
        ));
    let mut settings = if s.access.viewer {
        vec![setting(t!("updates-channel"), help, body(channel))]
    } else {
        let options = controls::choice_action(
            k,
            "update-channel",
            &[t!("support-stable"), t!("support-nightly")],
            nightly as usize,
            |s, i| ask(s, [Ask::Stable, Ask::Nightly][i]),
        );
        let toggle = controls::toggle(t!("updates-auto"), s.release.choice.auto)
            .on_toggle(|s| {
                if !s.access.viewer && !profiles::held() {
                    s.release.auto(!s.release.choice.auto);
                }
            })
            .build(k)
            .key("update-auto");
        vec![
            setting(t!("updates-channel"), help, options),
            setting(t!("updates-auto"), t!("updates-auto-help"), toggle),
        ]
    };
    if let Some(link) = release_link(s, k, "update-notes", false) {
        settings.push(setting(t!("updates-notes"), t!("updates-notes-help"), link));
    }
    list.child(group(w, settings)).child(el().h(16.))
}

fn card(s: &Deck, step: &Step, k: &Kit) -> El {
    let now = t!("updates-now");
    let retry = || {
        action(k, "update-again", t!("updates-again"), false)
            .on_press(|s: &mut Deck| check(s, true))
    };
    let go = |key, name, offer: &Offer, restart| {
        let offer = offer.clone();
        action(k, key, name, restart)
            .on_press(move |s: &mut Deck| load(s, offer.clone(), restart, None))
    };
    let links = |key| release_link(s, k, key, true);
    let current = margo_version::current().to_string();
    let see_log = || {
        action(k, "update-log", t!("updates-log"), false).on_press(|s: &mut Deck| {
            s.panel = LOG;
            s.finder.clear();
            support::poll(s);
        })
    };
    let about = |el: El| (!s.access.viewer).then_some(el);
    let (title, detail, actions, warning): (String, String, Vec<El>, bool) = match step {
        Step::Offered(offer) => (
            t!("updates-offered", version = offer.version.to_string()),
            t!("updates-offered-help", current = current.as_str()),
            [
                about(go("update-quit", t!("updates-quit"), offer, false)),
                about(go("update-now", t!("updates-restart"), offer, true)),
            ]
            .into_iter()
            .flatten()
            .collect(),
            false,
        ),
        Step::Loading(offer) => (
            t!("updates-loading", version = offer.version.to_string()),
            t!(
                "updates-loading-help",
                have = (s.release.progress * (offer.size as f32 / 1_000_000.)).round() as u32,
                total = offer.size.div_ceil(1_000_000)
            ),
            about(
                action(k, "update-cancel", t!("common-cancel"), false).on_press(|s: &mut Deck| {
                    if !s.access.viewer {
                        s.release.cancel();
                    }
                }),
            )
            .into_iter()
            .collect(),
            false,
        ),
        Step::Waiting(version) => (
            t!("updates-waiting", version = version.to_string()),
            t!("updates-waiting-help", current = current.as_str()),
            about(action(k, "update-now", now, false).on_press(restart))
                .into_iter()
                .collect(),
            false,
        ),
        Step::Failed(Fault::Unreachable) => (
            t!("updates-offline").into(),
            t!("updates-offline-help", checked = checked(s)),
            about(retry()).into_iter().collect(),
            true,
        ),
        Step::Failed(fault @ (Fault::Damaged | Fault::NotInstalled)) => (
            if *fault == Fault::Damaged {
                t!("updates-damaged")
            } else {
                t!("updates-not-installed")
            }
            .into(),
            t!("updates-damaged-help", current = current.as_str()),
            [Some(see_log()), about(retry())]
                .into_iter()
                .flatten()
                .collect(),
            true,
        ),
        Step::Failed(Fault::ReadOnly) => (
            s.release.blocked.as_ref().map_or_else(
                || t!("updates-readonly").into(),
                |offer| t!("updates-offered", version = offer.version.to_string()),
            ),
            // Without a version, the title already says why.
            if s.release.blocked.is_some() {
                t!("updates-readonly-help")
            } else {
                t!("updates-readonly-get")
            }
            .into(),
            links("update-github").into_iter().collect(),
            false,
        ),
        Step::Failed(Fault::TakenBack) => (
            t!("updates-taken-back").into(),
            t!(
                "updates-taken-back-help",
                version = s.release.failed_version.as_deref().unwrap_or_default(),
                current = margo_version::current().to_string()
            ),
            [
                Some(
                    action(k, "update-report", t!("support-report"), false)
                        .on_press(|s: &mut Deck| s.support.report = true),
                ),
                about(retry()),
            ]
            .into_iter()
            .flatten()
            .collect(),
            true,
        ),
        Step::Checking => (
            t!("updates-checking").into(),
            String::new(),
            Vec::new(),
            false,
        ),
        Step::Idle | Step::Current if s.release.kind == Kind::Source => (
            t!("updates-source").into(),
            t!("updates-source-help").into(),
            links("update-github").into_iter().collect(),
            false,
        ),
        Step::Idle | Step::Current => (
            if matches!(step, Step::Current) {
                t!("updates-current")
            } else {
                t!("updates-ready")
            }
            .into(),
            t!(
                "updates-current-help",
                current = current.as_str(),
                checked = checked(s)
            ),
            about(
                action(k, "update-check", t!("updates-check"), false)
                    .on_press(|s: &mut Deck| check(s, false)),
            )
            .into_iter()
            .collect(),
            false,
        ),
    };
    let icon = if warning {
        el().size(44., 44.)
            .center()
            .child(icons::symbol("caution", 26., brand()))
    } else {
        logo::mark_at(44.)
    };
    let mut pane = controls::card(col())
        .w_full()
        .gap(8.)
        .px(16.)
        .py(16.)
        .radius(12.);
    let message = row()
        .min_w(0.)
        .grow(1.)
        .center_y()
        .gap(12.)
        .child(icon)
        .child(
            col()
                .min_w(0.)
                .grow(1.)
                .gap(3.)
                .child(
                    rune::text(title)
                        .font(rune::TextStyle::new(16., 650.))
                        .color(ui(0.98))
                        .w_full()
                        .wrap(),
                )
                .children((!detail.is_empty()).then(|| muted(detail).w_full().wrap())),
        );
    let buttons = row().flex_wrap().gap(8.).children(actions);
    pane = pane.child(
        row()
            .w_full()
            .center_y()
            .flex_wrap()
            .gap(10.)
            .child(message)
            .child(buttons),
    );
    if matches!(step, Step::Loading(_)) {
        pane = pane.gap(14.).child(
            row()
                .w_full()
                .h(5.)
                .radius(3.)
                .fill(ui(0.20))
                .child(
                    el().grow(s.release.progress)
                        .h_full()
                        .radius(3.)
                        .fill(brand()),
                )
                .child(el().grow(1. - s.release.progress)),
        );
    }
    pane
}

/// When Margo last heard from GitHub.
fn checked(s: &Deck) -> String {
    let Some(at) = date(s.release.choice.checked).filter(|_| s.release.choice.checked != 0) else {
        return t!("updates-not-checked").into();
    };
    let time = at.format("%H:%M").to_string();
    match (chrono::Local::now().date_naive() - at.date_naive()).num_days() {
        0 => t!("updates-checked-today", time = time),
        1 => t!("updates-checked-yesterday", time = time),
        _ => t!(
            "updates-checked",
            day = at.written(t!("dates-day-month")),
            time = time
        ),
    }
}

/// From seconds since 1970.
pub fn date(seconds: i64) -> Option<chrono::DateTime<chrono::Local>> {
    chrono::DateTime::from_timestamp(seconds, 0).map(|d| d.with_timezone(&chrono::Local))
}

fn action(k: &Kit, key: &str, name: &str, primary: bool) -> El {
    let variant = if primary {
        ButtonVariant::Contrast
    } else {
        ButtonVariant::Neutral
    };
    controls::button(name)
        .variant(variant)
        .build(k)
        .clickable()
        .key(key.to_owned())
}

/// Where the versions are. The list of all of them has the nightly builds on top.
fn downloads(repo: &str, channel: Channel) -> String {
    match channel {
        Channel::Stable => format!("{repo}/releases/latest"),
        Channel::Nightly => format!("{repo}/releases"),
    }
}

fn release_link(s: &Deck, k: &Kit, key: &str, primary: bool) -> Option<El> {
    let address = s
        .release
        .blocked
        .as_ref()
        .filter(|o| !o.page.is_empty())
        .map(|o| o.page.clone())
        .or_else(|| {
            let repo = s.release.repository?;
            Some(downloads(repo, s.release.choice.channel))
        })?;
    Some(
        action(k, key, t!("updates-github"), primary)
            .on_press(move |_: &mut Deck| platform::open_link(&address)),
    )
}

fn ask(s: &mut Deck, ask: Ask) {
    let changed = (ask == Ask::Nightly) != (s.release.choice.channel == Channel::Nightly);
    if changed && !s.access.viewer && !profiles::held() {
        // Nothing has to go back when no nightly was installed yet.
        if ask == Ask::Stable && !margo_version::current().is_nightly() {
            return change(s, Channel::Stable);
        }
        s.release.ask = Some(ask);
        if ask == Ask::Stable && s.release.stable.is_none() {
            check(s, false);
        }
    }
}

fn check(s: &mut Deck, retry: bool) {
    if !s.access.viewer && !profiles::held() {
        s.release.check(chrono::Local::now().timestamp(), retry);
    }
}

fn load(s: &mut Deck, offer: Offer, restart: bool, restore: Option<String>) {
    if !s.access.viewer && !profiles::held() {
        access::audit(s, "request update", offer.version);
        s.release.load(offer, restart, restore);
    }
}

pub fn restart(s: &mut Deck, tx: &mut Tx) {
    if !s.access.viewer && !profiles::held() && s.release.restart_ready() && !again(tx) {
        s.release.fail(Fault::ReadOnly);
    }
}

/// Ends Margo, and starts it again when everything that waits is done.
pub fn again(tx: &mut Tx) -> bool {
    let wanted = guard::restart_when_done();
    if wanted {
        tx.quit()
    }
    wanted
}

/// Restarts with the settings of an automatic copy, or says why not.
pub fn bring_back(s: &mut Deck, tx: &mut Tx, name: String) -> Option<backup::Note> {
    if s.access.viewer || profiles::held() {
        return Some(backup::Note::CopyFailed);
    }
    if s.release.free().is_none() {
        return Some(backup::Note::Busy);
    }
    access::audit(s, "restore automatic settings copy", &name);
    let going = s.release.restore_copy(name) && again(tx);
    if !going {
        s.release.stay()
    }
    (!going).then_some(backup::Note::CopyFailed)
}

pub fn dialogs(s: &Deck, k: &Kit, layer: &mut Vec<El>) {
    if s.access.viewer {
        return;
    }
    if let Some(ask) = s.release.ask {
        let cancel = |s: &mut Deck| s.release.ask = None;
        let copy = s.release.nightly_copy().map(|copy| copy.name.clone());
        let stable = s.release.stable.clone();
        let detail = match (ask, copy.is_some()) {
            (Ask::Nightly, _) => t!("updates-nightly-detail"),
            (Ask::Stable, true) => t!("updates-stable-copy"),
            (Ask::Stable, false) => t!("updates-stable-detail"),
        };
        let title = if ask == Ask::Nightly {
            t!("updates-nightly-question")
        } else {
            t!("updates-stable-question")
        };
        let mut footer = controls::footer()
            .flex_wrap()
            .child(action(k, "update-channel-cancel", t!("common-cancel"), false).on_press(cancel));
        if ask == Ask::Nightly {
            footer = footer.child(
                action(k, "nightly-switch", t!("updates-nightly-switch"), true)
                    .on_press(|s: &mut Deck| change(s, Channel::Nightly)),
            );
        } else {
            footer = footer.child(
                action(k, "stable-wait", t!("updates-stable-wait"), false)
                    .on_press(|s: &mut Deck| change(s, Channel::Stable)),
            );
            if let Some(offer) = stable {
                footer = footer.child(
                    action(
                        k,
                        "stable-install",
                        &t!(
                            "updates-stable-install",
                            version = offer.version.to_string()
                        ),
                        true,
                    )
                    .on_press(move |s: &mut Deck| {
                        if !s.access.viewer
                            && !profiles::held()
                            && s.release.change(Channel::Stable)
                        {
                            access::audit(s, "change release channel", "stable");
                            load(s, offer.clone(), true, copy.clone());
                        }
                    }),
                );
            }
        }
        controls::dialog("update-channel-dialog", title, 620.)
            .on_close(cancel)
            .child(body(detail).w_full().wrap())
            .child(footer)
            .build(k, layer);
    }
    if let Some(copy) = &s.release.restore {
        let name = copy.clone();
        let close = |s: &mut Deck| s.release.restore = None;
        controls::dialog("update-restore", t!("updates-restore-question"), 520.)
            .on_close(close)
            .child(body(t!("updates-restore-help")).w_full().wrap())
            .child(
                controls::footer()
                    .child(action(k, "copy-cancel", t!("common-cancel"), false).on_press(close))
                    .child(
                        action(k, "copy-confirm", t!("updates-restore"), true).on_press(
                            move |s: &mut Deck, tx: &mut Tx| {
                                close(s);
                                s.backup.note = bring_back(s, tx, name.clone())
                            },
                        ),
                    ),
            )
            .build(k, layer);
    }
}

fn change(s: &mut Deck, channel: Channel) {
    if !s.access.viewer && !profiles::held() && s.release.change(channel) {
        access::audit(s, "change release channel", format!("{channel:?}"));
        check(s, false);
    }
}

pub fn copies(s: &Deck, w: f32, k: &Kit) -> Option<El> {
    if s.access.viewer {
        return None;
    }
    let rows = s
        .release
        .copies
        .iter()
        .enumerate()
        .map(|(i, copy)| {
            let name = copy.name.clone();
            let made = date(copy.time).map_or_else(String::new, |d| {
                t!(
                    "updates-copied",
                    day = d.written(t!("dates-day-month")),
                    time = d.format("%H:%M").to_string()
                )
            });
            setting(
                &format!("Margo {}", copy.version),
                &made,
                action(k, &format!("copy-restore{i}"), t!("updates-restore"), false).on_press(
                    move |s: &mut Deck| {
                        if !s.access.viewer {
                            s.release.restore = Some(name.clone());
                        }
                    },
                ),
            )
        })
        .collect::<Vec<_>>();
    let list = if rows.is_empty() {
        el().key("no-copies")
            .w_full()
            .px(14.)
            .py(12.)
            .radius(12.)
            .border(1., ui(0.4))
            .child(muted(t!("backup-no-copies")).w_full().wrap())
    } else {
        group(w, rows)
    };
    Some(
        col()
            .w_full()
            .gap(8.)
            .child(controls::section(t!("updates-copies")).mt(8.))
            .child(muted(t!("backup-copies-help")).w_full().wrap())
            .child(list),
    )
}
