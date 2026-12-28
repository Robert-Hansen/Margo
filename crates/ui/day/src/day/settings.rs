//! When somebody counts as away, how long times are kept, what is left out, and how to erase all.
use super::*;
use controls::{SelectField, setting};
use rune_kit::{ComboboxOption, Kit};

/// Minutes without a key or touch. Zero stands for never.
const AWAY: [u32; 5] = [2, 5, 15, 30, 0];
const KEEP: [u32; 4] = [2, 7, 30, 90];

/// Every program of which something is known, to choose one that is left out from now on.
fn leave_out(s: &Deck, time: &Time, w: f32, k: &Kit, layer: &mut Vec<El>) -> El {
    let names = time.kept().names();
    let options: Vec<_> = names.iter().map(|n| ComboboxOption::new(*n, *n)).collect();
    let menu = controls::select("day-without", &s.day_menu, &options, |s| &mut s.day_menu);
    let menu = menu
        .label(t!("day-without"))
        .placeholder(t!("day-without-choose"))
        .current(None)
        .width(w)
        .on_choose(|s, name, _| s.day.lock().unwrap().leave_out(name))
        .build_select(s, k, layer);
    setting(t!("day-without"), t!("day-without-help"), menu)
}

pub fn settings(s: &Deck, id: u64, w: f32, k: &Kit, layer: &mut Vec<El>) -> Vec<El> {
    let on = enabled(s, id);
    let toggle = controls::toggle(t!("day-count"), on)
        .on_toggle(move |s: &mut Deck| {
            enable(s, id, !on);
            save(s)
        })
        .build(k)
        .key("day-toggle");
    let time = s.day.lock().unwrap();
    let kept = time.kept();
    let mut rows = vec![setting(t!("day-count"), t!("day-help"), toggle)];

    let names = AWAY.map(|minutes| match minutes {
        0 => t!("day-away-never").into(),
        minutes => t!("common-minutes-short", count = minutes),
    });
    let names = names.each_ref().map(String::as_str);
    let index = AWAY.iter().position(|minutes| *minutes == kept.away);
    let index = index.unwrap_or(AWAY.len());
    let away = controls::choice_action(k, "day-away", &names, index, |s, i| {
        s.day.lock().unwrap().keep(|kept| kept.away = AWAY[i])
    });
    rows.push(setting(t!("day-away"), t!("day-away-help"), away));

    let names = KEEP.map(|days| t!("dates-days", count = days));
    let names = names.each_ref().map(String::as_str);
    let index = KEEP.iter().position(|days| *days == kept.keep);
    let index = index.unwrap_or(KEEP.len());
    let keep = controls::choice_action(k, "day-keep", &names, index, |s, i| {
        s.day.lock().unwrap().keep(|kept| kept.keep = KEEP[i])
    });
    rows.push(setting(t!("day-keep"), t!("day-keep-help"), keep));

    rows.push(leave_out(s, &time, w, k, layer));
    if !kept.without.is_empty() {
        let line = |(i, name): (usize, &String)| {
            let gone = name.clone();
            controls::entry(name, "", format!("day-without-{i}"), move |s| {
                let mut time = s.day.lock().unwrap();
                time.keep(|kept| kept.without.retain(|name| *name != gone))
            })
        };
        let lines = kept.without.iter().enumerate().map(line).collect();
        rows.push(controls::entries(lines))
    }
    if !kept.days().is_empty() {
        let erase = controls::hold(k, t!("day-erase-hold"), "day-erase", |s| {
            let gone = s.day.lock().unwrap().erase();
            if !gone {
                s.status = notices::check(t!("day-erase-failed"))
            }
        });
        rows.push(setting(t!("day-erase"), t!("day-erase-help"), erase))
    }
    rows
}
