//! What the main window asks for these widgets: which switch, camera or WiFi they show, whose
//! phone is whose, and what is on a port.
use super::*;
use controls::{SelectField, setting};
use rune_kit::{ComboboxOption, Kit};

/// An id and what it is called.
type Choice = (String, String);

/// What follows the line about the connection.
pub fn settings(s: &Deck, r: layout::Widget, k: &Kit, layer: &mut Vec<El>) -> Vec<El> {
    match r.kind {
        kinds::UNIFI_GUEST => vec![wifi(s, k, layer)],
        kinds::UNIFI_PORTS => ports(s, r.id, k, layer),
        kinds::UNIFI_CAMERAS => vec![camera(s, r.id, k, layer)],
        kinds::UNIFI_HOME => people(s, k, layer),
        _ => Vec::new(),
    }
}

/// A list to choose from.
struct Select<'a> {
    /// Tells the two on one page apart.
    place: usize,
    name: &'a str,
    /// What it says while nothing is chosen.
    hint: &'a str,
    options: &'a [Choice],
    now: &'a str,
}

impl Select<'_> {
    fn build(
        &self,
        s: &Deck,
        k: &Kit,
        layer: &mut Vec<El>,
        choose: impl Fn(&mut Deck, &str) + 'static,
    ) -> El {
        let place = self.place;
        let options = self.options.iter();
        let all: Vec<_> = options
            .map(|(id, name)| ComboboxOption::new(id.clone(), name.clone()))
            .collect();
        let known = self.options.iter().any(|o| o.0 == self.now);
        controls::select(
            format!("unifi-select-{place}"),
            &s.home_menus[place],
            &all,
            move |s: &mut Deck| &mut s.home_menus[place],
        )
        .label(self.name)
        .placeholder(self.hint)
        .current(known.then_some(self.now))
        .width(controls::FIELD)
        .menu_width(controls::FIELD)
        .on_choose(move |s, id, _| choose(s, id))
        .build_select(s, k, layer)
    }
}

fn keep(s: &mut Deck, change: impl FnOnce(&mut Kept)) {
    s.status.clear();
    act(s, |hub| {
        hub.unifi.keep(change);
        hub.keep_unifi()
    })
}

/// Something to choose for this widget alone, kept with it.
fn own(s: &Deck, id: u64, k: &Kit, layer: &mut Vec<El>, name: &str, options: &[Choice]) -> El {
    let now = s.work.config(id).unwrap_or_default().0;
    // Without a choice it shows the first one.
    let first = || options.first().map(|o| o.0.clone()).unwrap_or_default();
    let known = options.iter().any(|o| o.0 == now);
    let now = if known { now } else { first() };
    let select = Select {
        place: 0,
        name,
        hint: t!("unifi-none-found"),
        options,
        now: &now,
    };
    let field = select.build(s, k, layer, move |s, chosen| {
        s.work.set(id, chosen.into(), 0);
        act(s, |hub| {
            hub.unifi.open.remove(&id);
        });
        save(s)
    });
    setting(name, "", field)
}

fn wifi(s: &Deck, k: &Kit, layer: &mut Vec<El>) -> El {
    let (names, now) = {
        let hub = s.links.lock().unwrap();
        let wifi = hub.unifi.wifi.as_ref();
        let names = wifi.map(|w| w.names.clone()).unwrap_or_default();
        (names, hub.unifi.kept.wifi.clone())
    };
    let mut options = vec![(String::new(), t!("unifi-find-guest").to_owned())];
    options.extend(names.into_iter().map(|name| (name.clone(), name)));
    let select = Select {
        place: 0,
        name: t!("unifi-which-wifi"),
        hint: "",
        options: &options,
        now: &now,
    };
    let field = select.build(s, k, layer, |s, chosen| {
        let chosen = chosen.to_owned();
        keep(s, |kept| kept.wifi = chosen)
    });
    setting(select.name, t!("unifi-which-wifi-help"), field)
}

fn camera(s: &Deck, id: u64, k: &Kit, layer: &mut Vec<El>) -> El {
    let options: Vec<_> = {
        let hub = s.links.lock().unwrap();
        let all = hub.unifi.cameras.iter().flatten();
        all.map(|c| (c.id.clone(), c.name.clone())).collect()
    };
    own(s, id, k, layer, t!("unifi-which-camera"), &options)
}

/// A field for a name, with a button that adds it.
fn named(s: &Deck, k: &Kit, title: &str, add: fn(&mut Deck)) -> El {
    let input = controls::field(title, &s.home.name)
        .on_edit(|s: &mut Deck| &mut s.home.name)
        .on_submit(move |s: &mut Deck, _| add(s))
        .build(k)
        .key("unifi-name");
    let button = controls::button(t!("common-add"))
        .on_press(add)
        .build(k)
        .clickable()
        .key("unifi-add");
    let action = row()
        .center_y()
        .gap(8.)
        .child(el().w(controls::FIELD).child(input))
        .child(button);
    setting(title, "", action)
}

/// What was chosen and written, once both are there.
fn written(s: &mut Deck) -> Option<Choice> {
    let name = s.home.name.text.trim().to_owned();
    if name.is_empty() || s.home.pick.is_empty() {
        s.status = notices::check(t!("unifi-check-both"));
        return None;
    }
    s.home.name = rune::TextEdit::default();
    Some((std::mem::take(&mut s.home.pick), name))
}

/// The devices that can stand for somebody.
fn phones(t: &Unifi) -> Vec<Choice> {
    let taken = |mac: &str| t.kept.people.iter().any(|p| p.mac == mac);
    let all = t.clients.iter().flatten();
    all.filter(|c| c.wifi && !taken(&c.mac))
        .map(|c| {
            let name = if c.name.is_empty() {
                format!("{}  {}", t!("unifi-unknown"), c.ip)
            } else {
                c.name.clone()
            };
            (c.mac.clone(), name)
        })
        .collect()
}

fn add_person(s: &mut Deck) {
    let known = phones(&s.links.lock().unwrap().unifi);
    if !known.iter().any(|(mac, _)| *mac == s.home.pick) {
        s.home.pick.clear()
    }
    if let Some((mac, name)) = written(s) {
        keep(s, |kept| {
            kept.people.push(Person {
                mac,
                name,
                // It is on the WiFi, or it could not be chosen.
                home: true,
                at: None,
            })
        })
    }
}

fn people(s: &Deck, k: &Kit, layer: &mut Vec<El>) -> Vec<El> {
    let (options, all) = {
        let hub = s.links.lock().unwrap();
        (phones(&hub.unifi), hub.unifi.kept.people.clone())
    };
    let select = Select {
        place: 1,
        name: t!("unifi-phone"),
        hint: t!("unifi-choose-phone"),
        options: &options,
        now: &s.home.pick,
    };
    let field = select.build(s, k, layer, |s, chosen| s.home.pick = chosen.into());
    let mut rows = vec![
        setting(select.name, t!("unifi-phone-help"), field),
        named(s, k, t!("unifi-whose"), add_person),
    ];
    if !all.is_empty() {
        let lines = all.into_iter().map(|who| {
            let key = format!("unifi-forget-{}", who.mac);
            controls::entry(&who.name, "", key, move |s| {
                keep(s, |kept| {
                    kept.people.retain(|p| p.mac != who.mac);
                    kept.tells.retain(|t| t.about != who.mac)
                })
            })
        });
        rows.push(controls::entries(lines.collect()))
    }
    rows
}

fn add_port(s: &mut Deck) {
    if let Some((port, name)) = written(s) {
        keep(s, |kept| {
            kept.ports.insert(port, name);
        })
    }
}

fn ports(s: &Deck, id: u64, k: &Kit, layer: &mut Vec<El>) -> Vec<El> {
    let chosen = s.work.config(id).unwrap_or_default().0;
    let (switches, numbers, names): (Vec<Choice>, Vec<Choice>, _) = {
        let hub = s.links.lock().unwrap();
        let t = &hub.unifi;
        let switches = t.switches().into_iter();
        let switches = switches.map(|g| (g.id.clone(), g.name.clone()));
        let device = t.switch_of(&chosen).map(|g| g.id.as_str());
        let device = device.unwrap_or_default();
        let ports = t.ports.get(device).into_iter().flatten();
        let numbers = ports.map(|p| {
            let title = t!("unifi-port", number = p.number);
            (port_key(device, p.number), title)
        });
        (switches.collect(), numbers.collect(), t.kept.ports.clone())
    };
    let select = Select {
        place: 1,
        name: t!("unifi-name-port"),
        hint: t!("unifi-choose-port"),
        options: &numbers,
        now: &s.home.pick,
    };
    let mut rows = vec![own(s, id, k, layer, t!("unifi-which-switch"), &switches)];
    let field = select.build(s, k, layer, |s, chosen| s.home.pick = chosen.into());
    rows.push(setting(select.name, t!("unifi-name-port-help"), field));
    rows.push(named(s, k, t!("unifi-on-port"), add_port));
    let lines = numbers.iter().filter_map(|(port, title)| {
        let name = names.get(port)?;
        let key = format!("unifi-forget-{port}");
        let port = port.clone();
        Some(controls::entry(name, title, key, move |s| {
            keep(s, |kept| {
                kept.ports.remove(&port);
            })
        }))
    });
    let lines: Vec<_> = lines.collect();
    if !lines.is_empty() {
        rows.push(controls::entries(lines))
    }
    rows
}
