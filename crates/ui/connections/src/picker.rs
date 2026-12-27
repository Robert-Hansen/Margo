//! The list of all services, to add one.
use super::*;
use margo_connections_base::Group;

/// The services that fit every word of the search, in the chosen language or in English.
pub fn found(query: &str) -> Vec<Service> {
    let query = query.to_lowercase();
    let fits = |c: &&&'static dyn Connection| {
        let ids = [c.group().name(), c.about(), c.words()];
        let texts = ids.map(|id| format!("{} {}", language::text(id), language::english(id)));
        let all = format!("{} {}", c.name(), texts.join(" ")).to_lowercase();
        query.split_whitespace().all(|word| all.contains(word))
    };
    ALL.iter().filter(fits).map(|c| c.service()).collect()
}

fn choice(s: &Deck, c: &'static dyn Connection, w: f32) -> El {
    let service = c.service();
    let used = s.links.lock().unwrap().used.clone();
    let about = match setup::replaced(&used, service) {
        Some(other) => t!("connections-instead", name = other.name()),
        None => language::text(c.about()).to_owned(),
    };
    let title = col()
        .min_w(0.)
        .grow(1.)
        .shrink()
        .gap(1.)
        .child(body(c.name()))
        .child(muted(about).w_full().wrap());
    let added = used
        .has(service)
        .then(|| muted(t!("connections-added")).color(ui(0.86)));
    row()
        .key(format!("pick-{}", c.key()))
        .role("button")
        .label(c.name())
        .w(w)
        .min_h(60.)
        .px(12.)
        .py(8.)
        .center_y()
        .gap(12.)
        .radius(12.)
        .fill(ui(0.3))
        .hover(controls::mark().alpha(0.09))
        .press(controls::mark().alpha(0.18))
        .focusable(true)
        .clickable()
        .child(tile(c, 36.))
        .child(title)
        .children(added)
        .on_press(move |s: &mut Deck| set_up(s, service))
}

pub fn dialog(s: &Deck, k: &Kit, w: f32, h: f32, layer: &mut Vec<El>) {
    let close = |s: &mut Deck| s.link_form.picking = false;
    let width = 720_f32.min(w - 48.);
    let inner = width - 32.;
    let query = &s.link_form.query;
    let mut field = controls::field(t!("connections-search"), query)
        .placeholder(t!("connections-search-hint"))
        .leading(icons::symbol("search", 16., ui(0.76)))
        .height(42.)
        .on_edit(|s: &mut Deck| &mut s.link_form.query);
    if !query.text.is_empty() {
        field = controls::clearable(
            field,
            t!("common-clear-search"),
            "connections-search",
            |s| s.link_form.query = Default::default(),
        );
    }
    let search = field.build(k).key("connections-search");
    let found = found(&query.text);
    let columns = if inner < 520. { 1. } else { 2. };
    let wide = (inner - 12. - 8. * (columns - 1.)) / columns;
    // As high as all of them, so that nothing jumps while searching.
    let mut list = col()
        .w_full()
        .h(420_f32.min(h - 300.).max(140.))
        .gap(8.)
        .mt(10.)
        .key("connections-found")
        .scroll(rune::ScrollSpec::default());
    for kind in Group::ALL {
        let tiles: Vec<_> = ALL
            .iter()
            .filter(|c| c.group() == kind && found.contains(&c.service()))
            .map(|c| choice(s, *c, wide))
            .collect();
        if !tiles.is_empty() {
            list = list
                .child(muted(language::text(kind.name())).color(ui(0.86)).mt(4.))
                .child(row().w_full().flex_wrap().gap(8.).children(tiles))
        }
    }
    if found.is_empty() {
        list = list.child(
            col()
                .w_full()
                .pt(40.)
                .items_center()
                .gap(8.)
                .child(body(t!("connections-nothing", text = query.text.trim())).wrap())
                .child(muted(t!("connections-nothing-help")).wrap())
                .child(
                    button(k, "connections-clear", t!("common-clear-search"), false)
                        .on_press(|s: &mut Deck| s.link_form.query = Default::default()),
                ),
        )
    }
    let cancel = button(k, "connections-close", t!("common-cancel"), false).on_press(close);
    controls::dialog("connections-picker", t!("connections-pick"), width)
        .on_close(close)
        .child(search)
        .child(list)
        .child(controls::footer().child(cancel))
        .build(k, layer)
}

#[cfg(test)]
mod tests {
    use super::Service::*;
    use super::*;

    #[test]
    fn finds_by_purpose() {
        // The name of a group finds everything in it.
        assert_eq!(found("Lights"), [Hue, Unifi, Home]);
        assert_eq!(found("doorbell"), [Unifi]);
        assert_eq!(found("disc"), [Discord]);
        assert_eq!(found(" "), ALL.map(|c| c.service()));
        assert!(found("fridge").is_empty());
        // Danish finds its own words and the English ones.
        language::choose("da-DK");
        for query in ["LYS", "lights"] {
            assert_eq!(found(query), [Hue, Unifi, Home]);
        }
        language::choose("en-US")
    }
}
