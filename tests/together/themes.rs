use crate::*;
use margo_app::themes::*;

#[test]
fn a_theme_stays_with_its_screen() {
    let mut s = init();
    s.looks.insert(s.names[0], Theme::called("aurora"));
    screens::reorder(&mut s, 0, 2);
    assert_eq!(of(&s, 2), Some(Theme::called("aurora")));
    assert_eq!(of(&s, 0), None);
    s.remove = Some(2);
    remove_screen(&mut s);
    assert!(
        s.looks.is_empty(),
        "a new screen must not find an old theme"
    );
}

#[test]
fn apply_to_the_ticked_screens() {
    let mut rt = rune::Runtime::new(init(), view, (1280., 800.), rune::Env::new(true, 1.));
    rt.frame(0.);
    reach(&mut rt, "open-themes");
    assert_eq!(rt.state.panel, THEMES);
    reach(&mut rt, "theme-blocks");
    reach(&mut rt, "theme-screen-2");
    assert!(rt.state.looks.is_empty(), "nothing changes before Apply");
    reach(&mut rt, "theme-apply");
    assert_eq!(
        rt.state.looks,
        Looks::from([(0, Theme::called("blocks")), (2, Theme::called("blocks"))])
    );
    reach(&mut rt, "theme-original");
    reach(&mut rt, "theme-all");
    reach(&mut rt, "theme-apply");
    assert!(rt.state.looks.is_empty());
}

#[test]
fn every_widget_draws_in_every_theme() {
    for theme in testing::every_theme() {
        for &(name, kind) in kinds::ALL.iter().filter(|w| layout::exists(w.1)) {
            let mut s = init();
            let [_, item, _] = layout::sizes(kind, false);
            s.layouts = vec![vec![item], vec![], vec![]];
            s.looks.insert(s.names[0], theme);
            let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
            rt.frame(0.);
            let [x, y, w, h] = rt.presented("widget0").unwrap().0;
            assert!(w > 0. && h > 0. && x >= -1. && y >= -1., "{theme:?} {name}");
        }
    }
}

#[test]
fn sensors_fit_from_one_to_four() {
    for theme in testing::every_theme() {
        for (mode, w, h) in [
            (1, 6, 6),
            (3, 12, 6),
            (7, 16, 12),
            (15, 24, 6),
            (15, 12, 12),
        ] {
            let mut s = init();
            let mut item = layout::placed(kinds::SENSORS, 0, 0, w, h);
            item.mode = mode;
            s.layouts = vec![vec![item], vec![], vec![]];
            s.looks.insert(s.names[0], theme);
            let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
            rt.frame(0.);
            rt.frame(0.1);
            let [x, y, w, h] = rt.presented("widget0").unwrap().0;
            let shown = rt
                .elements()
                .into_iter()
                .filter(|e| e.path.contains("widget0/"));
            for e in shown.filter(|e| e.text.as_ref().is_some_and(|t| !t.is_empty())) {
                let [a, b, c, d] = e.rect;
                assert!(
                    a > x - 1.5 && b > y - 1.5 && a + c < x + w + 1.5 && b + d < y + h + 1.5,
                    "{theme:?} {mode}: {:?} at {:?} in {:?}",
                    e.text,
                    e.rect,
                    [x, y, w, h]
                );
            }
        }
    }
}
