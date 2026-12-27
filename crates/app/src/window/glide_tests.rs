//! Charts glide to a new reading by themselves, without another build of the screen.
use super::*;
use crate::themes::motion::{BEATS, Place};
use rune::{Env, Runtime};

/// New readings, `n` apart from the last ones.
fn measure(s: &mut Deck, n: f32) {
    let next = |v: f32| (v + n).rem_euclid(97.);
    s.history = s.history.map(next);
    for v in &mut s.activity.cores {
        *v = next(*v)
    }
    for v in s.activity.samples.iter_mut().flatten().flatten() {
        *v = next(*v)
    }
    for v in s.activity.temperatures.iter_mut().flatten() {
        *v = next(*v)
    }
    for look in &mut s.activity.sensors.0 {
        let new = look.iter().map(|(key, v)| (key.clone(), next(*v)));
        *look = std::sync::Arc::new(new.collect())
    }
    for (_, free, total) in &mut s.data.drives {
        *free = (*free + *total / 3) % *total
    }
    for sensor in s.data.gpu_metrics.iter_mut().chain(&mut s.data.hardware) {
        sensor.value = sensor.value.map(next)
    }
}

/// Everything on the display. Marks that nobody can see do not count.
fn picture(rt: &Runtime<Deck>) -> Vec<[f32; 4]> {
    let all = rt.instances().iter().map(|i| i.rect);
    all.filter(|r| r[2] > 0.01 && r[3] > 0.01).collect()
}

fn same(a: &[[f32; 4]], b: &[[f32; 4]]) -> bool {
    let near = |(a, b): (&f32, &f32)| (a - b).abs() < 0.05;
    a.len() == b.len() && a.iter().flatten().zip(b.iter().flatten()).all(near)
}

/// These follow the time as well.
const CLOCKS: [usize; 4] = [
    kinds::WORLD_CLOCK,
    kinds::PROGRESS,
    kinds::COUNTDOWN,
    kinds::UPTIME,
];

/// A new reading builds the screen once. The charts then arrive by themselves, exactly where
/// another build would put them.
fn arrives(name: &str, theme: Option<themes::Theme>, make: impl Fn(&mut Deck)) {
    let mut s = init();
    make(&mut s);
    s.chart_settings.still = true;
    match theme {
        Some(theme) => s.looks.insert(s.names[s.page], theme),
        None => s.looks.remove(&s.names[s.page]),
    };
    let mut rt = Runtime::new(s, overlay, (2560., 720.), Env::new(true, 1.));
    for list in &mut rt.state.layouts {
        // Clocks go on in the meantime, and numbers change at once here.
        let clock = |kind| kinds::is_clock(kind) || CLOCKS.contains(&kind);
        list.retain(|item| !clock(item.kind));
        for item in list {
            item.animation = 3
        }
    }
    rt.state.chart_settings.speed = charts::motion::Speed::Fast;
    rt.invalidate();
    for _ in 0..120 {
        rt.frame(1. / 60.);
    }
    measure(&mut rt.state, 30.7);
    rt.invalidate();
    rt.frame(1. / 60.);
    let first = picture(&rt);
    assert!(
        moving(&mut rt.state).is_none(),
        "{name}: a chart must not build the screen again"
    );
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(230) {
        BEATS[Place::Display as usize].go();
        rt.frame(1. / 60.);
        std::thread::sleep(Duration::from_millis(8));
    }
    // Two more, in case the computer was busy.
    for _ in 0..2 {
        BEATS[Place::Display as usize].go();
        rt.frame(1. / 60.);
    }
    // Texts beside a number move over when it gets wider. The app does that at once.
    for _ in 0..120 {
        rt.frame(1. / 60.);
    }
    let arrived = picture(&rt);
    assert!(!same(&first, &arrived), "{name}: nothing moved");
    rt.invalidate();
    for _ in 0..60 {
        rt.frame(1. / 60.);
    }
    assert!(
        same(&arrived, &picture(&rt)),
        "{name}: it stopped somewhere else"
    );
}

#[test]
fn charts_arrive_without_building_the_screen() {
    for theme in testing::every_theme().map(Some).chain([None]) {
        arrives(themes::title(theme), theme, |s| guide::ready_scene(s, 0));
    }
    let scenes: [(&str, fn(&mut Deck)); 6] = [
        ("analytics", layout::analytics_scene),
        ("instruments", layout::instruments_scene),
        ("faces", layout::faces_scene),
        ("chart guides", thresholds::chart_guides_scene),
        ("chart target", thresholds::chart_target_scene),
        ("ring", thresholds::ring_scene),
    ];
    for (name, make) in scenes {
        arrives(name, None, make);
    }
}
