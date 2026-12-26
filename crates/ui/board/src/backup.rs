pub use margo_ui_tasks::backup::*;

use super::*;
use serde_json::{Value, json};

/// The screens and the look of a profile. With `pages`, only these screens to share, without
/// paths, links and shortcuts.
pub fn archive(s: &Deck, pages: Option<&[usize]>) -> Value {
    let shared = pages.is_some();
    let pages = pages.map_or_else(|| (0..s.layouts.len()).collect(), <[usize]>::to_vec);
    let layouts: layout::Layouts = pages.iter().map(|&p| s.layouts[p].clone()).collect();
    let names: Vec<_> = pages.iter().map(|&p| s.names[p]).collect();
    let titles: Vec<_> = pages
        .iter()
        .map(|&p| {
            if shared {
                display_name(s, p)
            } else {
                s.sidebar.titles[p].clone()
            }
        })
        .collect();
    let looks = themes::to_list(s);
    let looks: Vec<_> = pages.iter().map(|&p| looks[p]).collect();
    let mut grid = Vec::new();
    layout::encode(&layouts, &mut grid);
    let media: Vec<_> = layouts
        .iter()
        .flatten()
        .filter(|r| kinds::is_picture(r.kind))
        .map(|r| {
            let paths = if shared { &[] } else { s.tools.paths(r.id) };
            let cut = s.tools.cut(r.id);
            json!([r.id, paths, cut.as_ref().map(playback::settings_data)])
        })
        .collect();
    let background = s.tools.paths(extras::WALLPAPER).first().filter(|_| !shared);
    let open = |kind| kinds::is_sensors(kind) || kinds::is_chart(kind) || kind == kinds::DRIVES;
    let left: Vec<_> = layouts
        .iter()
        .flatten()
        .filter(|r| shared && !folder::holds(r.kind))
        .filter(|r| {
            let own = |(source, _): (String, u8)| {
                let first = work::fetches(r.kind) && source == work::spec(r.kind).2;
                !open(r.kind) && !first
            };
            !s.tools.paths(r.id).is_empty() || s.work.config(r.id).is_some_and(own)
        })
        .map(|r| r.id)
        .collect();
    let configs = layouts
        .iter()
        .flatten()
        .filter_map(|r| {
            let config = s.work.config(r.id)?;
            if folder::holds(r.kind) {
                return Some((r.id, (folder::portable(&config.0), 0)));
            }
            (!shared || open(r.kind)).then_some((r.id, config))
        })
        .collect::<std::collections::HashMap<_, _>>();
    json!({
        "format": OLD, "screen": shared, "layout": grid, "names": names, "titles": titles,
        "themes": looks, "accent": s.theme, "custom_accent": s.custom.rgb,
        "widget_font": s.widget_font, "chart_settings": s.chart_settings, "options": s.options,
        "background": background, "media": media, "configs": configs,
        "left": left,
    })
}

pub fn options(title: &str) -> rune::FileDialogOptions {
    rune::FileDialogOptions {
        title: title.into(),
        filters: vec![("Margo".into(), vec!["json".into()])],
        ..Default::default()
    }
}
