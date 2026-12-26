pub use margo_ui_instruments::lookup::*;

use super::*;

pub fn menu(s: &Deck, k: &Kit, layer: &mut Vec<El>, w: f32, stock: Option<u64>) -> El {
    let city = stock.is_none();
    let l = &s.lookup;
    let (symbols, _) = stock.map_or_default(|id| s.work.watchlist(id));
    let prompt = if city {
        t!("weather-search-city")
    } else {
        t!("feeds-search-company")
    };
    let mut opts = vec![];
    if l.query.is_empty() {
        for sym in &symbols {
            opts.push(rune_kit::ComboboxOption::new(
                sym.as_str(),
                format!("★  {sym}"),
            ))
        }
    } else {
        for (id, name) in &l.results {
            opts.push(rune_kit::ComboboxOption::new(
                id.as_str(),
                if symbols.contains(id) {
                    format!("★  {name}")
                } else {
                    name.clone()
                },
            ))
        }
        let typed = l.query.to_ascii_uppercase();
        if !city
            && l.pending.is_none()
            && l.changed.is_none()
            && work::valid_symbol(&typed)
            && !l.results.iter().any(|(t, _)| t == &typed)
        {
            opts.push(rune_kit::ComboboxOption::new(
                typed.as_str(),
                t!("feeds-use-ticker", typed = typed),
            ))
        }
    }
    let empty = if l.query.is_empty() {
        prompt
    } else if l.failed {
        t!("feeds-search-unavailable")
    } else if l.pending.is_some() || l.changed.is_some() {
        t!("common-searching")
    } else {
        t!("common-no-matches")
    };
    let current = stock.map_or_else(|| s.data.city.clone(), |id| s.work.current(id));
    let width = if city { w } else { w - 92. };
    controls::select("source-lookup", &l.menu, &opts, |s: &mut Deck| {
        &mut s.lookup.menu
    })
    .label(prompt)
    .placeholder(prompt)
    .current(Some(&current))
    .current_label((!current.is_empty()).then_some(current.as_str()))
    .width(width)
    .menu_width(w)
    .external_filter(true)
    .search_label(prompt)
    .search_placeholder(prompt)
    .empty_message(empty)
    .on_search_change(move |s, q, tx| {
        s.lookup.change(q, city);
        tx.wake_after(Duration::from_millis(50))
    })
    .on_choose(move |s, key, _| {
        if let Some(id) = stock {
            work::pick_stock(s, id, key)
        } else if let Ok(location) = serde_json::from_str::<telemetry::Location>(key)
            && !telemetry::set_location(location)
        {
            s.status = t!("weather-city-not-saved").into()
        }
    })
    .build_select(s, k, layer)
}
