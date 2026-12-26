use super::*;

#[test]
fn small_pictures_take_turns() {
    let due = |t: u64| (0..6).filter(|p| turn(t, *p) != turn(t + 1, *p)).count();
    for page in 0..6 {
        assert_eq!(turn(40 + THUMB, page), turn(40, page) + 1);
    }
    assert!((0..THUMB).all(|t| due(t) <= 1));
}

#[test]
fn undo_goes_back_step_by_step() {
    let mut s = init();
    s.layouts[0].clear();
    let mut seen = vec![s.layouts[0].clone()];
    for kind in [kinds::CLOCK_FACE, kinds::WEATHER, kinds::COUNTER] {
        add(&mut s, kind);
        seen.push(s.layouts[0].clone());
    }
    assert_eq!(seen[3].len(), 3);
    for step in (0..3).rev() {
        assert!(s.edit.can_undo(0));
        undo(&mut s);
        assert_eq!(s.layouts[0], seen[step]);
    }
    assert!(!s.edit.can_undo(0));
    for want in &seen[1..] {
        redo(&mut s);
        assert_eq!(&s.layouts[0], want);
    }
    assert!(!s.edit.can_redo(0));
    // A new change leaves nothing to redo.
    undo(&mut s);
    add(&mut s, 16);
    assert!(!s.edit.can_redo(0));
}

#[test]
fn library_sizes_are_allowed_and_grow() {
    let kinds = (0..DETAILS.len()).filter(|&k| exists(k));
    for (kind, tall) in kinds.flat_map(|k| [(k, false), (k, true)]) {
        let area = sizes(kind, tall).map(|r| {
            assert!(r.legal(), "{kind} {r:?}");
            r.w * r.h
        });
        assert!(area[0] <= area[1] && area[1] <= area[2], "{kind} {area:?}");
    }
}

#[test]
fn wide_music_can_return_to_icon_and_reload() {
    let player = music_sample(0, 0, 24, 4);
    assert!(player.legal());
    let mut data = Vec::new();
    encode(&vec![vec![player]], &mut data);
    assert_eq!(decode(&data).unwrap()[0][0], player);
    let icon = fit_layout(&[player], 0, Widget { mode: 0, ..player }).unwrap()[0];
    assert!(icon.legal() && icon.w == 8);
}

#[test]
fn layout_switch_resizes_or_preserves_a_full_screen() {
    let mut s = init();
    s.layouts[0] = vec![rect(kinds::DRIVES, 0, 0, 12, 6)];
    let old = s.layouts[0].clone();
    change_face(&mut s, 0, 1);
    assert_eq!(s.layouts[0][0].w, 8);
    undo(&mut s);
    assert_eq!(s.layouts[0], old);
    let ring = Widget {
        face: 1,
        ..rect(kinds::DRIVES, 44, 8, 4, 4)
    };
    let bar = Widget { face: 0, ..ring };
    let moved = fit_layout(&[ring], 0, bar).unwrap();
    assert_eq!(moved[0].x, 41);
    assert!(moved[0].fits(&[], None));
    let full = vec![
        ring,
        rect(kinds::IMAGE, 0, 0, 44, 12),
        rect(kinds::IMAGE, 44, 0, 4, 8),
    ];
    s.layouts[0] = full.clone();
    change_face(&mut s, 0, 0);
    assert_eq!(s.layouts[0], full);
    assert!(s.status.contains("7 × 4"));
}

#[test]
fn move_reflows_multiple_neighbors_without_overlaps() {
    let list = [
        rect(kinds::IMAGE, 0, 0, 16, 12),
        rect(kinds::DICE, 16, 0, 8, 6),
        rect(kinds::MUTE, 16, 6, 8, 6),
        rect(kinds::MIXER, 32, 0, 16, 12),
    ];
    let dst = Widget { x: 16, ..list[0] };
    let next = placement(&list, 0, dst, 20., 2.).unwrap();
    assert_eq!(next[0], dst);
    assert_eq!(next[3], list[3]);
    assert!(next.iter().enumerate().all(|(i, r)| r.fits(&next, Some(i))));
    assert!(placement(&list, 0, dst, -1., 2.).is_none());
    let packed = [
        rect(kinds::IMAGE, 0, 0, 32, 12),
        rect(kinds::MIXER, 32, 0, 16, 12),
    ];
    assert!(placement(&packed, 0, Widget { x: 8, ..packed[0] }, 35., 3.).is_none());
}

#[test]
fn keyboard_layouts_persist() {
    let mut s = init();
    keyboard_scene(&mut s);
    for mode in 0..=4 {
        s.layouts[0][0].mode = mode;
        let mut bytes = Vec::new();
        encode(&s.layouts, &mut bytes);
        assert_eq!(decode(&bytes).unwrap(), s.layouts);
    }
}

#[test]
fn widgets_move_together_for_a_new_one() {
    let at = |y| Widget {
        tall: true,
        ..rect(kinds::CLOCK_FACE, 0, y, 12, 6)
    };
    // Room for one more, but not in one piece.
    let list: Vec<_> = [3, 12, 21, 30, 39].map(at).to_vec();
    let find = |list: &[Widget]| nearest_space(list, None, at(0));
    assert!(find(&list).is_none());
    let next = joined(&list, find).unwrap();
    assert_eq!(next.len(), 6);
    assert!((0..6).all(|i| next[i].fits(&next, Some(i))));
    assert!(next[..5].is_sorted_by_key(|r| r.y));
    // A full screen stays as it is.
    let full: Vec<_> = (0..8).map(|i| at(6 * i)).collect();
    assert!(joined(&full, find).is_none());
}

#[test]
fn the_search_stays_after_a_drop() {
    let mut s = init();
    s.layouts[0] = vec![rect(kinds::SENSORS, 0, 0, 16, 6)];
    s.panel = 2;
    s.search = rune::TextEdit::new("weather");
    s.edit.bounds = [0., 0., 1120., 315.];
    let draw = |s: &Deck, _: &mut rune::Cx<Deck>| {
        let cards = shelf(s, 1120., &controls::kit(false));
        el().size(1120., 720.)
            .child(el().absolute(0., 320.).size(1120., 400.).child(cards))
    };
    let mut rt = rune::Runtime::new(s, draw, (1120., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    let key = format!("shelf{}", kinds::WEATHER);
    let (x, y) = rt.find(&key).unwrap();
    rt.pointer_down(x, y);
    rt.frame(0.016);
    rt.pointer_move(800., 80.);
    rt.frame(0.016);
    rt.pointer_up(800., 80.);
    rt.frame(0.016);
    assert_eq!(rt.state.layouts[0].len(), 2);
    assert_eq!(rt.state.search.text, "weather");
    assert!(rt.find(&key).is_some());
}
