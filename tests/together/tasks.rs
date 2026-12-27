use crate::*;
use margo_app::tasks::reader::MEMORY;
use margo_app::tasks::*;

#[test]
fn every_shape_can_be_drawn() {
    let s = init();
    for kind in LIST..=ICONS {
        for (w, h) in [(0., 0.), (40., 300.), (900., 30.), (300., 170.)] {
            // Neither with cells of its own nor without them.
            for item in [layout::sized(kind, 0, 0), layout::sized(kind, 7, 6)] {
                draw(&s, item, w, h, true);
            }
        }
    }
}

fn screen(kind: usize, w: i32, h: i32) -> rune::Runtime<Deck> {
    let mut s = init();
    s.layouts = vec![vec![layout::placed(kind, 0, 0, w, h)], vec![], vec![]];
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt
}

fn id(rt: &rune::Runtime<Deck>) -> u64 {
    rt.state.layouts[0][0].id
}

#[test]
fn a_row_opens_the_app_and_back_again() {
    let mut rt = screen(LIST, 24, 10);
    let n = id(&rt);
    tap(&mut rt, &format!("tasks-row-blender-{n}"));
    assert_eq!(choice(n).app.as_deref(), Some("blender"));
    rt.frame(0.016);
    assert!(rt.find(&format!("tasks-close-blender-{n}")).is_some());
    // A short tap only tells what to do.
    tap(&mut rt, &format!("tasks-close-blender-{n}"));
    assert_eq!(choice(n).note.unwrap().1, "Keep holding to close it");
    tap(&mut rt, &format!("tasks-back-{n}"));
    assert_eq!(choice(n).app, None);
}

#[test]
fn the_list_can_follow_another_column() {
    let mut rt = screen(LIST, 40, 12);
    let n = id(&rt);
    tap(&mut rt, &format!("tasks-sort-{MEMORY}-{n}"));
    assert_ne!(number(&rt.state, n), 0);
    rt.frame(0.016);
    // The two rows trade places on the way there, not at once.
    let row = |app: &str| format!("tasks-row-{app}-{n}");
    let (chrome, edge) = (row("chrome"), row("edge"));
    assert!(rt.find(&edge).unwrap().1 < rt.find(&chrome).unwrap().1);
    for _ in 0..90 {
        rt.frame(0.016);
    }
    assert!(rt.find(&chrome).unwrap().1 < rt.find(&edge).unwrap().1);
    tap(&mut rt, &format!("tasks-row-chrome-{n}"));
    assert_eq!(choice(n).app.as_deref(), Some("chrome"));
}

#[test]
fn long_lists_have_pages() {
    let mut rt = screen(LIST, 16, 5);
    let n = id(&rt);
    tap(&mut rt, &format!("tasks-page-1-{n}"));
    assert_eq!(choice(n).page, 1);
}

#[test]
fn one_app_is_picked_and_kept() {
    let mut rt = screen(ONE, 9, 8);
    let n = id(&rt);
    // The names are in order.
    tap(&mut rt, &format!("tasks-pick-0-{n}"));
    let saved = rt.state.work.config(n).unwrap().0;
    assert_eq!(saved, "blender\nBlender");
    rt.frame(0.016);
    tap(&mut rt, &format!("tasks-other-{n}"));
    assert!(choice(n).choosing);
}

#[test]
fn the_busiest_app_by_another_measure() {
    let mut rt = screen(BUSIEST, 8, 7);
    let n = id(&rt);
    tap(&mut rt, &format!("tasks-lane-1-{n}"));
    assert_eq!(number(&rt.state, n), 1);
}

#[test]
fn an_app_that_hangs_can_wait() {
    if !reader::hangs() {
        return;
    }
    let mut rt = screen(HELP, 8, 7);
    let n = id(&rt);
    assert!(rt.find(&format!("tasks-close-edge-{n}")).is_some());
    tap(&mut rt, &format!("tasks-wait-{n}"));
    rt.frame(0.016);
    assert!(rt.find(&format!("tasks-close-edge-{n}")).is_none());
    WAITING.lock().unwrap().clear();
}

#[test]
fn a_viewer_cannot_close_apps() {
    let mut rt = screen(DETAILS, 24, 8);
    let n = id(&rt);
    assert!(rt.find(&format!("tasks-close-blender-{n}")).is_some());
    // Holding acts on what is there at the end, so another app has another button.
    tap(&mut rt, &format!("tasks-row-chrome-{n}"));
    assert!(rt.find(&format!("tasks-close-blender-{n}")).is_none());
    assert!(rt.find(&format!("tasks-close-chrome-{n}")).is_some());
    rt.update(|s, _| s.access.viewer = true);
    rt.frame(0.016);
    assert!(rt.find(&format!("tasks-close-chrome-{n}")).is_none());
}

/// Two of the same widget that share an id also share their choices and move each other's parts.
#[test]
fn each_widget_has_an_id_of_its_own() {
    for kind in LIST..=ICONS {
        let mut s = init();
        let mut item = layout::rect(kind, 0, 0, 0, 0);
        [item.w, item.h, _, _] = item.bounds();
        s.layouts = vec![vec![], vec![], vec![]];
        s.page = 0;
        layout::commit(&mut s, vec![item], 0);
        layout::duplicate(&mut s, 0);
        assert_eq!(s.layouts[0].len(), 2, "{kind}");
        screens::copy_screen(&mut s, 0);
        let ids: Vec<u64> = s.layouts.iter().flatten().map(|r| r.id).collect();
        let different: std::collections::HashSet<_> = ids.iter().collect();
        assert!(!ids.contains(&0), "{kind}: {ids:?}");
        assert_eq!((ids.len(), different.len()), (4, 4), "{kind}: {ids:?}");
    }
}
