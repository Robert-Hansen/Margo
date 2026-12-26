//! The licenses of everything built into Margo. They are inside the program, so that they are
//! there even when somebody passes on nothing but that.
use super::*;
use rune::{GrowthSpec, ScrollSpec};

/// One line of text. Longer ones are measured when they come into view.
const ROW: f32 = 19.;

/// `text` is what `scripts/notices.sh` wrote.
pub fn show(s: &mut Deck, text: &'static str) {
    s.support.licenses = text.lines().collect()
}

fn close(s: &mut Deck) {
    s.support.licenses = Vec::new()
}

pub fn licenses_dialog(s: &Deck, k: &Kit, w: f32, h: f32, layer: &mut Vec<El>) {
    if s.support.licenses.is_empty() {
        return;
    }
    let list = col()
        .key("licenses-rows")
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows(
            s.support.licenses.len(),
            ROW,
            |_: &Deck, i| format!("license{i}").into(),
            |s: &Deck, i| {
                text(s.support.licenses[i])
                    .font(TextStyle::new(12.5, 400.).mono())
                    .color(ui(0.9))
                    .min_h(ROW)
                    .w_full()
                    .wrap()
            },
        );
    let area = col()
        .key("licenses-text")
        .role("document")
        .label(t!("support-about-licenses"))
        .w_full()
        .h((h - 170.).clamp(160., 620.))
        .px(18.)
        .py(12.)
        .radius(12.)
        .fill(ui(0.2))
        .focusable(true)
        .scroll(ScrollSpec::default())
        .child(list);
    controls::dialog(
        "licenses",
        t!("support-about-licenses"),
        (w - 48.).min(760.),
    )
    .close_button(true)
    .on_close(close)
    .child(area)
    .build(k, layer);
}

/// Some lines, for pictures and tests.
pub const SAMPLE: &str = "\
Margo contains the work of other projects. Thank you!

================================================================================
MIT License

- example 1.0.0, https://example.com/example
--------------------------------------------------------------------------------

Permission is hereby granted, free of charge, to any person obtaining a copy of this software \
and associated documentation files (the \"Software\"), to deal in the Software without restriction.

";

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    #[test]
    fn long_texts_draw_only_what_is_seen() {
        let long: &'static str = SAMPLE.repeat(1000).leak();
        let mut s = init();
        show(&mut s, long);
        let view = |s: &Deck, cx: &mut Cx<Deck>| {
            let (w, h) = cx.window_size();
            let mut layer = Vec::new();
            licenses_dialog(s, &Kit::neutral(true), w, h, &mut layer);
            el().size(w, h).children(layer)
        };
        let mut rt = Runtime::new(s, view, (900., 600.), Env::new(true, 1.));
        for _ in 0..20 {
            rt.frame(0.016);
        }
        assert!(rt.find("license0").is_some());
        assert!(rt.find("license5000").is_none());
        rt.update(|s, _| close(s));
        assert!(rt.state.support.licenses.is_empty());
    }
}
