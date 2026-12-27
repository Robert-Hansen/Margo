pub use margo_ui_kit::layout::*;

use super::*;

// Keep the top-left corner when possible. A larger minimum can require
// another position, especially for widgets against the right or bottom edge.
pub fn fit_layout(list: &[Widget], i: usize, mut r: Widget) -> Option<Vec<Widget>> {
    let [min_w, min_h, _, _] = r.bounds();
    r.w = r.w.max(min_w);
    r.h = r.h.max(min_h);
    r.constrain();
    let (cols, rows) = grid(r.tall);
    r.x = r.x.min(cols - r.w);
    r.y = r.y.min(rows - r.h);
    if !r.fits(list, Some(i)) {
        if let Some(slot) = nearest_space(list, Some(i), r) {
            r = slot
        } else if let Some(plan) = resize_plan(list, i, r) {
            return Some(plan);
        } else {
            let smallest = Widget {
                w: min_w,
                h: min_h,
                ..r
            };
            r = nearest_space(list, Some(i), smallest)?;
        }
    }
    let mut plan = list.to_vec();
    plan[i] = r;
    Some(plan)
}

pub fn try_change_layout(s: &mut Deck, i: usize, r: Widget) -> bool {
    let page = s.page;
    if r == s.layouts[page][i] {
        return true;
    }
    let list = &s.layouts[page];
    let next = fit_layout(list, i, r).filter(|next| agreed(list, next));
    let Some(mut next) = next else {
        let [w, h, _, _] = r.bounds();
        s.status = t!("editor-make-room", w = w, h = h).into();
        return false;
    };
    // Avoid reselecting the widget, which would discard unsaved field edits.
    settle(&mut next);
    let old = std::mem::replace(&mut s.layouts[page], next);
    remember(s, page, old);
    true
}

// Push contiguous rows or columns in the direction of growth. Fall back to
// nearest free cells when an edge blocks the chain or both axes change.
pub fn resize_plan(list: &[Widget], index: usize, dest: Widget) -> Option<Vec<Widget>> {
    if !dest.fits(&[], None) {
        return None;
    }
    let mut next = list.to_vec();
    let old = list[index];
    next[index] = dest;
    if dest.fits(list, Some(index)) {
        return Some(next);
    }
    let (cols, rows) = grid(dest.tall);
    for horizontal in [true, false] {
        let axis = |r: Widget| {
            if horizontal {
                (r.x, r.w, cols)
            } else {
                (r.y, r.h, rows)
            }
        };
        let (start, len, limit) = axis(dest);
        let (origin, previous, _) = axis(old);
        if len <= previous {
            continue;
        }
        let reverse = start < origin;
        let mut pushed = next.clone();
        let mut order: Vec<_> = (0..list.len()).filter(|&j| j != index).collect();
        order.sort_by_key(|&j| {
            let (p, l, _) = axis(list[j]);
            if reverse { limit - p - l } else { p }
        });
        let mut fixed = vec![dest];
        for j in order {
            let item = &mut pushed[j];
            for &block in &fixed {
                if item.overlaps(block) {
                    let (p, l, _) = axis(block);
                    let pos = if reverse { p - axis(*item).1 } else { p + l };
                    if horizontal {
                        item.x = pos
                    } else {
                        item.y = pos
                    }
                }
            }
            if !item.fits(&fixed, None) {
                break;
            }
            fixed.push(*item);
        }
        if fixed.len() == list.len() {
            return Some(pushed);
        }
    }
    reflow(list, index, dest, next)
}

// Existing widgets keep their dimensions. A library drop has no original slot to swap.
pub fn reflow(
    list: &[Widget],
    index: usize,
    dest: Widget,
    mut next: Vec<Widget>,
) -> Option<Vec<Widget>> {
    // Move only the covered widgets, largest first.
    let mut free = Vec::new();
    let mut fixed = vec![dest];
    for (j, &item) in list.iter().enumerate() {
        if j == index {
            continue;
        }
        if item.overlaps(dest) {
            free.push(j)
        } else {
            fixed.push(item)
        }
    }
    free.sort_by_key(|&j| -(list[j].w * list[j].h));
    for j in free {
        let item = list[j];
        let nearest = nearest_space(&fixed, None, item)?;
        next[j] = nearest;
        fixed.push(nearest);
    }
    Some(next)
}

const STEPS: usize = 40;

pub fn name(k: usize) -> &'static str {
    if k < 10 {
        language::text(TYPES[k])
    } else {
        [
            t!("widgets-sensors"),
            t!("widgets-sensors"),
            t!("widgets-clock-face"),
            t!("widgets-weather"),
            t!("widgets-mixer"),
            t!("widgets-sensor-list"),
            t!("widgets-chronograph"),
            t!("widgets-coin"),
            t!("widgets-air"),
            t!("widgets-touchpad"),
            t!("widgets-keyboard"),
            t!("widgets-image"),
            t!("widgets-slideshow"),
            t!("widgets-notifications"),
            t!("widgets-daylight"),
            t!("widgets-world-clock"),
            t!("widgets-progress"),
            t!("widgets-countdown"),
            t!("widgets-counter"),
            t!("widgets-dice"),
            t!("widgets-mute"),
            t!("widgets-switch-audio"),
            t!("common-wind"),
            t!("widgets-uptime"),
            t!("widgets-screen-jump"),
            t!("widgets-threads"),
            t!("widgets-resources"),
            t!("widgets-activity"),
            t!("common-temperature"),
            t!("widgets-week"),
            t!("widgets-binary-clock"),
            t!("widgets-scoreboard"),
            t!("widgets-water"),
            t!("widgets-tempo"),
            t!("widgets-rest"),
            t!("widgets-drives"),
            t!("widgets-network"),
            t!("common-battery"),
            t!("widgets-stock"),
            t!("widgets-crypto"),
            t!("widgets-exchange"),
            t!("widgets-rss"),
            t!("widgets-repository"),
            t!("widgets-ci"),
            t!("widgets-releases"),
            t!("widgets-pulls"),
            t!("widgets-npm"),
            t!("widgets-checklist"),
            t!("widgets-note"),
            t!("widgets-deadline"),
            t!("widgets-folder"),
            t!("widgets-resource-trends"),
            t!("widgets-traffic"),
            t!("widgets-drive-comparison"),
            t!("widgets-top-threads"),
            t!("widgets-thread-spread"),
            t!("widgets-load-timeline"),
            t!("widgets-load-range"),
            t!("widgets-load-histogram"),
            t!("widgets-load-correlation"),
            t!("widgets-memory-split"),
            t!("widgets-traffic-split"),
            t!("widgets-speed-peaks"),
            t!("widgets-thermal"),
            t!("widgets-mixer-levels"),
            t!("widgets-gpu-heat"),
            t!("widgets-custom-chart"),
            t!("widgets-now-playing"),
            "YouTube Music",
            t!("widgets-discord"),
            t!("widgets-macro"),
            t!("widgets-events"),
            t!("widgets-timers"),
            t!("widgets-clipboard"),
            t!("widgets-game"),
            t!("widgets-lyrics"),
            t!("widgets-obs"),
            t!("widgets-lights"),
            t!("widgets-batteries"),
            t!("widgets-open-apps"),
            t!("widgets-app-details"),
            t!("widgets-shares"),
            t!("widgets-memory-blocks"),
            t!("widgets-busiest"),
            t!("widgets-one-app"),
            t!("widgets-stuck"),
            t!("widgets-app-icons"),
            t!("widgets-twitch-live"),
            t!("widgets-twitch-chat"),
            t!("widgets-twitch-channel"),
            t!("widgets-twitch-stream"),
            t!("widgets-twitch-events"),
            t!("widgets-twitch-ask"),
            t!("widgets-twitch-ads"),
            t!("widgets-twitch-raid"),
            t!("widgets-unifi-internet"),
            t!("widgets-unifi-equipment"),
            t!("widgets-unifi-new"),
            t!("widgets-unifi-guest"),
            t!("widgets-unifi-ports"),
            t!("widgets-unifi-bell"),
            t!("widgets-unifi-cameras"),
            t!("widgets-unifi-home"),
            t!("widgets-unifi-rooms"),
            t!("widgets-unifi-devices"),
            t!("widgets-rain"),
            t!("widgets-agents"),
            t!("widgets-power"),
            t!("widgets-house"),
            t!("widgets-messages"),
            t!("widgets-lag"),
            t!("widgets-race"),
            t!("widgets-day"),
            t!("widgets-own"),
        ][k - 10]
    }
}

pub fn remember(s: &mut Deck, p: usize, old: Vec<Widget>) {
    s.edit.redo.remove(&p);
    let list = s.edit.undo.entry(p).or_default();
    list.push(old);
    if list.len() > STEPS {
        list.remove(0);
    }
}

pub fn sensors_scene(s: &mut Deck) {
    style_scene(s);
    s.layouts[0].truncate(1);
    s.layouts[0][0].mode = devices::ALL_SENSORS;
    s.layouts[0][0].w = 32;
    select(s, 0)
}

pub fn style_scene(s: &mut Deck) {
    s.panel = 2;
    s.data.gpu_metrics = vec![devices::Sensor {
        key: "gpu-temp".into(),
        name: "GPU temperature".into(),
        short: "GPU".into(),
        unit: "°C",
        value: Some(72.),
        max: 100.,
    }];
    s.options.sensors[0] = [0, 2];
    s.options.sensor_styles[0] = 0;
    s.options.seconds = false;
    s.options.twelve = false;
    s.options.numeric = false;
    s.history[23] = 72.;
    let mut sensors = rect(kinds::SENSORS, 0, 1, 20, 10);
    sensors.look.accent = Some([92, 235, 215]);
    sensors.look.marker = 1;
    sensors.look.gauge[0].weight = 6;
    sensors.look.gauge[1].size = 80;
    sensors.look.gauge[2].weight = 3;
    s.chart_settings.markers = false;
    let mut clock = rect(kinds::CLOCK_FACE, 21, 0, 9, 12);
    clock.style = 3;
    let mut heavy = rect(kinds::SENSORS, 31, 2, 17, 8);
    heavy.look.thickness = 3;
    s.layouts[0] = vec![sensors, clock, heavy];
    select(s, 0);
    s.edit.styling = true;
}

pub fn chart_scene(s: &mut Deck) {
    analytics_scene(s);
    s.layouts[0] = vec![
        rect(kinds::RESOURCE_TRENDS, 0, 0, 16, 6),
        rect(kinds::TRAFFIC, 16, 0, 16, 6),
        rect(kinds::DRIVE_COMPARISON, 32, 0, 16, 6),
        rect(kinds::THREADS, 0, 6, 12, 6),
        rect(kinds::RESOURCES, 12, 6, 12, 6),
        rect(kinds::ACTIVITY, 24, 6, 12, 6),
        rect(kinds::DRIVES, 36, 6, 12, 6),
    ];
    for (i, sample) in s.activity.samples.iter_mut().enumerate() {
        sample[1] = Some(47. + 4. * (i as f32 / 8.).cos());
        s.activity.traffic.push_back(Some([
            sample[0].unwrap() * 180000.,
            sample[2].unwrap() * 90000.,
        ]));
    }
    s.activity.cores = (0..32).map(|i| ((i * 37) % 101) as f32).collect();
    s.data.drives = vec![
        ("System".into(), 120_000_000_000, 500_000_000_000),
        ("Archive".into(), 800_000_000_000, 1_000_000_000_000),
        ("Media".into(), 360_000_000_000, 800_000_000_000),
    ];
}

pub fn analytics_scene(s: &mut Deck) {
    s.panel = 2;
    s.options.cards = options::STUDIO;
    s.theme = studio::VIOLET;
    s.layouts[0] = vec![
        rect(kinds::ACTIVITY, 0, 0, 12, 6),
        rect(kinds::SENSORS, 12, 0, 16, 6),
        rect(kinds::RESOURCES, 28, 0, 10, 6),
        rect(kinds::THREADS, 38, 0, 10, 6),
        rect(kinds::DRIVES, 0, 6, 12, 6),
        rect(kinds::TEMPERATURE, 12, 6, 12, 6),
        rect(kinds::WATER, 24, 6, 12, 6),
        rect(kinds::ACTIVITY, 36, 6, 12, 6),
    ];
    for item in &mut s.layouts[0] {
        item.id = fresh_id()
    }
    s.layouts[0][7].mode = 2;
    s.activity.samples = (0..60)
        .map(|i| {
            let x = i as f32;
            [
                Some(30. + x * 0.7 + 14. * (x / 6.).sin() + 6. * (x / 3.).cos()),
                None,
                Some(56. + 18. * (x / 4.).sin() + 10. * (x / 7.).cos()),
            ]
        })
        .collect();
    select(s, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resize_stops_at_full_grid_and_moves_rows() {
        let mut list = [
            rect(kinds::IMAGE, 0, 0, 48, 4),
            rect(kinds::IMAGE, 0, 4, 48, 4),
        ];
        let dest = Widget { h: 6, ..list[0] };
        assert_eq!(resize_plan(&list, 0, dest).unwrap()[1].y, 6);
        list[1].h = 8;
        assert!(resize_plan(&list, 0, dest).is_none());
    }
}
