//! Screens for pictures and tests.
use super::*;

pub fn menu_scene(s: &mut Deck) {
    s.edit.menu = Some((Target::Placed(0), rune::PointerPress { x: 408., y: 180. }))
}

/// A clock, sensors, music and the mixer, which show what a theme does.
pub fn sample_widgets(theme: Option<themes::Theme>) -> Vec<Widget> {
    let places = theme.map_or(
        [
            [0, 0, 15, 12],
            [15, 0, 18, 12],
            [33, 0, 15, 6],
            [33, 6, 15, 6],
        ],
        |theme| theme.design().sample(),
    );
    let mut list: Vec<_> = [
        kinds::CLOCK_FACE,
        kinds::SENSORS,
        kinds::NOW_PLAYING,
        kinds::MIXER,
    ]
    .into_iter()
    .zip(places)
    .map(|(kind, [x, y, w, h])| rect(kind, x, y, w, h))
    .collect();
    list[1].mode = 7;
    list[3].mode = 2;
    list
}

/// Those widgets in the theme that is tried.
pub fn sample(s: &Deck, w: f32, h: f32) -> El {
    themes::on_screen(s, 0, || arranged(s, sample_widgets(themes::of(s, 0)), w, h))
}

/// Widgets with made up contents, in the theme around them. They answer to nothing.
pub fn arranged(s: &Deck, list: Vec<Widget>, w: f32, h: f32) -> El {
    let mut stage = dashboard::backdrop(s, w, h);
    let places: Vec<_> = list.iter().map(|item| item.cells()).collect();
    if let Some(back) = themes::backdrop(w, h, &places) {
        stage = stage.child(back)
    }
    for (i, item) in list.into_iter().enumerate() {
        let [x, y, width, height] = item.pixels(w, h);
        let gap = widget_gap(s, 0, w.max(h));
        let (width, height) = (width - 2. * gap, height - 2. * gap);
        let content = themes::on_widget(item, i, || {
            widget_face(s, item, 200 + i, width, height, w.max(h), true).0
        });
        stage = stage.child(
            el().absolute(x + gap, y + gap)
                .size(width, height)
                .center()
                .child(nameless(content)),
        )
    }
    stage
}

pub fn audio_scene(s: &mut Deck) {
    s.panel = 2;
    s.layouts[0] = vec![
        rect(kinds::MIXER, 0, 0, 16, 12),
        rect(kinds::MIXER, 16, 0, 16, 6),
        rect(kinds::MIXER, 16, 6, 16, 6),
        rect(kinds::COIN, 32, 0, 12, 12),
    ];
    s.layouts[0][1].mode = 1;
    s.layouts[0][2].mode = 2;
    s.options.cards = options::CARD;
    select(s, 1)
}

pub fn keyboard_scene(s: &mut Deck) {
    s.panel = 2;
    s.layouts[0] = vec![rect(kinds::KEYBOARD, 0, 0, 30, 12)];
    s.layouts[0][0].mode = 2;
    select(s, 0)
}

pub fn folder_scene(s: &mut Deck) {
    s.panel = 2;
    s.layouts[0] = vec![
        Widget {
            id: fresh_id(),
            ..rect(kinds::FOLDER, 2, 2, 8, 8)
        },
        rect(kinds::CLOCK_FACE, 12, 2, 16, 8),
        rect(kinds::ACTIVITY, 30, 2, 12, 8),
    ];
    select(s, 0)
}

pub fn wide_folder_scene(s: &mut Deck) {
    folder_scene(s);
    s.layouts[0][0] = Widget {
        id: s.layouts[0][0].id,
        ..rect(kinds::FOLDER, 1, 3, 12, 6)
    };
    s.layouts[0][1].x = 14;
    s.layouts[0][1].w = 14;
    folder::sample(s)
}

pub fn dice_scene(s: &mut Deck) {
    s.panel = 2;
    s.layouts[0] = (0..6)
        .map(|i| Widget {
            id: fresh_id(),
            mode: dice::MODES[i as usize],
            ..rect(kinds::DICE, i * 8, 0, 8, 7)
        })
        .collect();
    select(s, 1)
}

/// Dice, coins and water in each of their styles.
pub fn touch_scene(s: &mut Deck) {
    s.panel = 2;
    s.layouts[0] = (0..12)
        .map(|i| Widget {
            id: fresh_id(),
            face: (i % 4) as u8,
            ..rect(
                [kinds::DICE, kinds::COIN, kinds::WATER][i / 4],
                [0, 6, 12, 18, 24, 31, 38, 0, 8, 18, 27, 37][i],
                i as i32 / 7 * 6,
                [6, 6, 6, 6, 7, 7, 7, 8, 10, 9, 10, 9][i],
                6,
            )
        })
        .collect();
    select(s, 0)
}

/// Soda and wine in each style.
pub fn drinks_scene(s: &mut Deck) {
    s.panel = 2;
    s.layouts[0] = (0..8)
        .map(|i| Widget {
            id: fresh_id(),
            face: (i % 4) as u8,
            mode: drinks::mode(1, false, drinks::SODA + i as u8 / 4),
            ..rect(kinds::WATER, i % 4 * 11, i / 4 * 6, 10, 6)
        })
        .collect();
    let mut sessions = s.sessions.0.lock().unwrap();
    for r in &s.layouts[0] {
        sessions.entry(r.id).or_default().glasses = 3
    }
    drop(sessions);
    select(s, 7)
}

pub fn extra_scene(s: &mut Deck, start: usize) {
    chart_scene(s);
    s.layouts[0] = (0..6)
        .map(|i| rect(start + i, (i % 3) as i32 * 16, (i / 3) as i32 * 6, 16, 6))
        .collect();
    s.activity.temperatures = (0..60)
        .map(|i| Some(50. + 8. * (i as f32 / 7.).sin()))
        .collect();
    s.layouts[0][4].mode = if start == 70 { 2 } else { 0 };
}

pub fn gauge_sizes_scene(s: &mut Deck) {
    style_scene(s);
    s.data.gpu_metrics[0].unit = "MHz";
    s.data.gpu_metrics[0].value = Some(4275.);
    s.data.gpu_metrics[0].max = 6000.;
    let mut small = rect(kinds::SENSORS, 0, 0, 8, 4);
    small.look.gauge = [studio::GaugeText {
        size: 160,
        weight: 7,
    }; 3];
    let regular = rect(kinds::SENSORS, 9, 0, 16, 8);
    let mut large = rect(kinds::SENSORS, 26, 0, 22, 12);
    large.look = small.look;
    s.layouts[0] = vec![small, regular, large];
}

pub fn faces_scene(s: &mut Deck) {
    chart_scene(s);
    s.data.power = Some((0, 72, 5400));
    s.data.rates = Some([12345678., 3456789.]);
    s.layouts[0] = [
        kinds::DRIVES,
        kinds::NETWORK,
        kinds::WORLD_CLOCK,
        kinds::PROGRESS,
        kinds::COUNTDOWN,
        kinds::WATER,
        kinds::BATTERY,
        kinds::UPTIME,
    ]
    .into_iter()
    .enumerate()
    .map(|(i, kind)| Widget {
        id: fresh_id(),
        face: 1 + (i % 2) as u8,
        ..rect(
            kind,
            [0, 8, 23, 36, 0, 12, 23, 31][i],
            i as i32 / 4 * 6,
            [8, 15, 13, 12, 12, 11, 8, 9][i],
            6,
        )
    })
    .collect();
    select(s, 0)
}

pub fn drive_scene(s: &mut Deck) {
    s.panel = 2;
    s.layouts[0] = vec![Widget {
        id: fresh_id(),
        ..rect(kinds::DRIVES, 0, 0, 11, 6)
    }];
    select(s, 0)
}

pub fn work_scene(s: &mut Deck) {
    s.panel = 2;
    s.layouts[0] = [
        kinds::STOCK,
        kinds::CRYPTO,
        kinds::RSS,
        kinds::CI,
        kinds::CHECKLIST,
        kinds::NOTE,
        kinds::EXCHANGE,
        kinds::NPM,
    ]
    .into_iter()
    .enumerate()
    .map(|(i, k)| Widget {
        id: fresh_id(),
        ..rect(k, (i % 4) as i32 * 12, (i / 4) as i32 * 6, 12, 6)
    })
    .collect();
    select(s, 2)
}

pub fn network_scene(s: &mut Deck) {
    s.panel = 2;
    s.data.rates = Some([21440000., 340920.]);
    s.layouts[0] = vec![
        rect(kinds::NETWORK, 0, 0, 4, 6),
        rect(kinds::NETWORK, 4, 0, 6, 6),
        rect(kinds::NETWORK, 10, 0, 8, 6),
        rect(kinds::NETWORK, 18, 0, 4, 3),
    ];
    select(s, 0)
}

pub fn instruments_scene(s: &mut Deck) {
    s.panel = 2;
    s.layouts[0] = vec![
        rect(kinds::THREADS, 0, 0, 12, 6),
        rect(kinds::ACTIVITY, 12, 0, 12, 6),
        rect(kinds::RESOURCES, 24, 0, 12, 6),
        rect(kinds::TEMPERATURE, 36, 0, 12, 6),
        rect(kinds::SCOREBOARD, 0, 6, 12, 6),
        rect(kinds::WATER, 12, 6, 12, 6),
        rect(kinds::WEEK, 24, 6, 12, 6),
        rect(kinds::TEMPO, 36, 6, 12, 6),
    ];
    for (i, r) in s.layouts[0].iter_mut().enumerate() {
        r.id = 900 + i as u64
    }
    s.options.cards = options::CARD;
    select(s, 0)
}

pub fn sample_scene(s: &mut Deck) {
    s.panel = 2;
    s.layouts[0] = vec![
        rect(kinds::WEATHER, 0, 0, 20, 6),
        rect(kinds::DAYLIGHT, 0, 6, 10, 6),
        rect(kinds::CALENDAR, 10, 6, 10, 6),
        rect(kinds::CLOCK_FACE, 20, 0, 12, 12),
        rect(kinds::MIXER, 32, 0, 16, 12),
    ];
    s.layouts[0][0].mode = 1;
    s.layouts[0][2].mode = 1;
    s.options.cards = options::CARD;
    select(s, 0)
}
