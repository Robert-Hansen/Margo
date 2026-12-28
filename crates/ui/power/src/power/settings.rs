//! Where the prices come from, what is added to them, and what the things to start need.
use super::*;
use controls::{SelectField, body, muted, setting};
use margo_ui_kit::power::{AREAS, Area, Choice, Field, Kept, MONEY, Money, Source};
use rune_kit::{ComboboxOption, Kit};

/// The choices that are no area.
const AUTO: &str = "auto";
const OWN: &str = "own";

fn keep(s: &mut Deck, change: impl FnOnce(&mut Kept)) {
    s.power.lock().unwrap().keep(change);
    // Another area can have another currency.
    service::follow(s)
}

/// What stands below the choice: who publishes the prices, or that nobody does.
pub fn help(state: &State) -> String {
    let choice = &state.kept().choice;
    if let Some(area) = state.area() {
        let (name, source) = (area.name(), area.source.name());
        return if area.source == (Source::EnergyCharts { free: false }) {
            t!("power-source-private", area = name, source = source)
        } else {
            t!("power-source-now", area = name, source = source)
        };
    }
    match state.city() {
        Some(city) if *choice == Choice::Auto && state.why() == Why::Outside => {
            t!("power-source-outside", city = city)
        }
        _ => t!("power-source-where").into(),
    }
}

/// Chooses who says what power costs.
fn source(s: &Deck, state: &State, w: f32, k: &Kit, layer: &mut Vec<El>) -> El {
    let mut options = vec![
        ComboboxOption::new(AUTO, t!("common-automatic")),
        ComboboxOption::new(OWN, t!("power-source-own")),
    ];
    let mut areas: Vec<(String, &Area)> = AREAS.iter().map(|a| (a.name(), a)).collect();
    areas.sort_by(|a, b| a.0.cmp(&b.0));
    let areas = areas.into_iter();
    options.extend(areas.map(|(name, a)| ComboboxOption::new(a.id, name)));
    let current = match &state.kept().choice {
        Choice::Auto => AUTO,
        Choice::Own => OWN,
        Choice::Area(id) => id,
    };
    let menu = controls::select("power-source", &s.power_setup.source, &options, |s| {
        &mut s.power_setup.source
    });
    let menu = menu
        .label(t!("power-source"))
        .current(Some(current))
        .width(w)
        .search_placeholder(t!("power-source-search"))
        .search_label(t!("power-source-search"))
        .on_choose(|s, id, _| {
            let choice = match id {
                AUTO => Choice::Auto,
                OWN => Choice::Own,
                id => Choice::Area(id.to_owned()),
            };
            keep(s, |kept| kept.choice = choice)
        })
        .build_select(s, k, layer);
    setting(t!("power-source"), &help(state), menu)
}

fn currency(s: &Deck, money: &Money, w: f32, k: &Kit, layer: &mut Vec<El>) -> El {
    let name = |m: &Money| {
        if m.sign == m.code {
            m.code.to_owned()
        } else {
            format!("{}  ·  {}", m.code, m.sign)
        }
    };
    let options: Vec<_> = MONEY
        .iter()
        .map(|m| ComboboxOption::new(m.code, name(m)))
        .collect();
    let menu = controls::select("power-currency", &s.power_setup.currency, &options, |s| {
        &mut s.power_setup.currency
    });
    let menu = menu
        .label(t!("power-currency"))
        .placeholder(t!("power-currency"))
        .current((!money.code.is_empty()).then_some(money.code))
        .width(w)
        .search_placeholder(t!("power-currency-search"))
        .search_label(t!("power-currency-search"))
        .on_choose(|s, code, _| {
            let code = Some(code.to_owned());
            keep(s, |kept| kept.own.currency = code)
        })
        .build_select(s, k, layer);
    setting(t!("power-currency"), "", menu)
}

/// The name of a field, for its key.
pub fn key(field: Field) -> String {
    let name = match field {
        Field::Add => "add",
        Field::Tax => "tax",
        Field::Usual => "usual",
        Field::Cheap => "cheap",
        Field::From => "from",
        Field::To => "to",
        Field::Hours(i) => return format!("power-hours-{i}"),
        Field::Energy(i) => return format!("power-energy-{i}"),
    };
    format!("power-{name}")
}

/// A field that takes over what somebody types at once, as long as it makes sense.
fn input(s: &Deck, state: &State, k: &Kit, name: &str, field: Field) -> El {
    let edit = s.power_setup.form.field(field);
    let mut trial = state.kept().clone();
    let wrong = field.write(&edit.text, &mut trial, state.money()).is_none();
    controls::field(name, edit)
        .max_len(12)
        .invalid(wrong)
        .on_edit(move |s: &mut Deck| s.power_setup.form.field_mut(field))
        .on_change(move |s: &mut Deck, _| {
            let text = s.power_setup.form.field(field).text.clone();
            let mut state = s.power.lock().unwrap();
            let money = state.money();
            state.keep(|kept| {
                // Until it makes sense, the value before it stays.
                field.write(&text, kept, money);
            })
        })
        .build(k)
        .key(key(field))
}

pub fn settings(s: &Deck, w: f32, k: &Kit, layer: &mut Vec<El>) -> Vec<El> {
    let state = s.power.lock().unwrap();
    let state = &*state;
    let money = state.money();
    let unit = if money.unit().is_empty() {
        t!("power-currency")
    } else {
        money.unit()
    };
    let line = |name: &str, help: &str, field: Field| {
        let input = input(s, state, k, name, field);
        setting(name, help, el().w(150.).child(input))
    };
    let mut rows = vec![source(s, state, w, k, layer)];
    if state.kept().choice == Choice::Own {
        let usual = t!("power-usual-help", unit = unit);
        rows.push(currency(s, money, w, k, layer));
        rows.push(line(t!("power-usual"), &usual, Field::Usual));
        rows.push(line(
            t!("power-cheap"),
            t!("power-cheap-help"),
            Field::Cheap,
        ));
        rows.push(line(t!("power-cheap-from"), "", Field::From));
        rows.push(line(t!("power-cheap-until"), "", Field::To))
    } else if let Some(area) = state.area() {
        if area.source == Source::Octopus {
            rows.push(body(t!("power-has-all")).w_full().wrap().py(12.))
        } else {
            let help = t!("power-add-help", unit = unit);
            rows.push(line(t!("power-add"), &help, Field::Add));
            rows.push(line(t!("power-tax"), t!("power-tax-help"), Field::Tax))
        }
    }
    for (i, name) in NAMES.iter().enumerate() {
        let one = |name: &str, field: Field| {
            let input = input(s, state, k, name, field);
            col()
                .w(92.)
                .gap(4.)
                .child(muted(name))
                .child(el().w_full().child(input))
        };
        let both = row()
            .gap(10.)
            .child(one(t!("power-job-hours"), Field::Hours(i)))
            .child(one(t!("power-job-energy"), Field::Energy(i)));
        let name = t!("power-job", job = *name);
        rows.push(setting(&name, "", both))
    }
    rows
}
