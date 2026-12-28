use super::*;

fn view(s: &Deck, cx: &mut rune::Cx<Deck>) -> El {
    let (w, h) = cx.window_size();
    let widgets = s.layouts[0].iter().map(|r| {
        let [x, y, w, h] = r.pixels(w, h);
        // As much as the largest space around a widget leaves.
        let edge = w.min(h) * 0.18;
        el().absolute(x, y)
            .child(draw(s, *r, w - edge, h - edge, false))
    });
    el().size(w, h).children(widgets)
}

/// One widget of this size with these readings, and its number.
fn show(kind: usize, [w, h]: [i32; 2], e: Entry) -> (rune::Runtime<Deck>, u64) {
    let mut s = init();
    let item = layout::placed(kind, 0, 0, w, h);
    s.layouts[0] = vec![item];
    s.page = 0;
    s.work.entries.lock().unwrap().insert(item.id, e);
    let mut rt = rune::Runtime::new(s, view, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    (rt, item.id)
}

fn entry(rt: &rune::Runtime<Deck>, id: u64) -> Entry {
    rt.state.work.entries.lock().unwrap()[&id].clone()
}

/// Where something is, and how large.
fn place(rt: &rune::Runtime<Deck>, key: &str) -> [f32; 4] {
    let all = rt.elements().into_iter();
    let mut found = all.filter(|e| e.key.as_deref() == Some(key));
    found.next().unwrap().rect
}

fn news(error: Option<&'static str>) -> Entry {
    let row = |page: &str| {
        (
            "Orbit".to_owned(),
            "A long headline ".repeat(5),
            page.into(),
        )
    };
    Entry {
        source: "https://a.com/feed".into(),
        readings: vec![row("\nhttps://a.com/1"), row("")],
        got: Local::now().timestamp(),
        asked: 1000,
        error,
        ..Entry::default()
    }
}

/// So many appointments from tomorrow on.
fn plans(count: i64, error: Option<&'static str>) -> Entry {
    let now = Local::now().timestamp();
    let row = |i: i64| {
        let start = now + 86_400 + i * 7200;
        let more = format!("{}|0|https://meet.google.com/abc|", start + 1800);
        (format!("Meeting {i}"), start.to_string(), more)
    };
    Entry {
        source: "https://a.com/a.ics".into(),
        readings: (0..count).map(row).collect(),
        got: now - 90_000,
        asked: 1000,
        error,
        ..Entry::default()
    }
}

#[test]
fn a_page_opens_only_where_there_is_one() {
    let (mut rt, id) = show(kinds::RSS, [6, 4], news(None));
    let open = format!("feed-open-{id}");
    assert!(rt.find(&open).is_some());
    testing::tap(&mut rt, &format!("feed-{id}"));
    assert_eq!(entry(&rt, id).index, 1);
    assert!(rt.find(&open).is_none());
}

#[test]
fn a_touch_asks_again_after_an_error() {
    for readings in [news(None).readings, Vec::new()] {
        let e = Entry {
            readings,
            ..news(Some("No answer"))
        };
        let (mut rt, id) = show(kinds::RSS, [6, 4], e);
        testing::tap(&mut rt, &format!("feed-{id}"));
        assert!(entry(&rt, id).touched && entry(&rt, id).asked == 0);
    }
    // Nothing is wrong, so there is nothing to touch.
    let e = Entry {
        readings: Vec::new(),
        ..news(None)
    };
    let (rt, id) = show(kinds::RSS, [6, 4], e);
    assert!(rt.find(&format!("feed-{id}")).is_none());
}

#[test]
fn an_appointment_opens_and_leads_back() {
    for size in [[7, 5], [10, 6], [16, 12]] {
        let (mut rt, id) = show(calendar::KIND, size, plans(9, None));
        let row = entry(&rt, id).readings[0].clone();
        testing::tap(&mut rt, &format!("event-{id}-{}-{}", row.1, row.0));
        assert_eq!(entry(&rt, id).open, Some(row));
        assert!(rt.find(&format!("event-join-{id}")).is_some());
        testing::tap(&mut rt, &format!("sheet-back-{id}"));
        assert!(entry(&rt, id).open.is_none());
    }
}

#[test]
fn an_old_calendar_says_so() {
    let (mut rt, id) = show(calendar::KIND, [10, 6], plans(2, Some("No answer")));
    testing::tap(&mut rt, &format!("events-old-{id}"));
    assert!(entry(&rt, id).touched);
    let (rt, id) = show(calendar::KIND, [10, 6], plans(2, None));
    assert!(rt.find(&format!("events-old-{id}")).is_none());
}

#[test]
fn everything_to_touch_has_room_for_a_finger() {
    let least = layout::base_limits(calendar::KIND);
    let (rt, id) = show(calendar::KIND, [least[0], least[1]], plans(3, Some("No")));
    let row = &entry(&rt, id).readings[0];
    let line = format!("event-{id}-{}-{}", row.1, row.0);
    for key in [line, format!("events-old-{id}")] {
        let area = place(&rt, &key);
        assert!(area[3] >= sheet::TOUCH, "{key} {}", area[3]);
    }
    let least = layout::base_limits(kinds::RSS);
    let (rt, id) = show(kinds::RSS, [least[0], least[1]], news(None));
    let area = place(&rt, &format!("feed-open-{id}"));
    assert!(area[3] >= sheet::TOUCH, "{}", area[3]);
}
