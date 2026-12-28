//! The load of the last minute.
use super::*;

pub fn activity(p: &Part) -> El {
    let Part {
        s,
        n,
        u,
        width,
        height,
        ..
    } = *p;
    let c = tint(s);
    // Only the graphics card may have nothing to tell.
    let nothing = if n == 2 && s.data.looked.graphics {
        t!("sensors-no-graphics")
    } else {
        t!("common-waiting")
    };
    let plot = height - 156. * u;
    if studio::enabled(s) {
        let samples = s
            .activity
            .samples
            .iter()
            .filter_map(|v| v[n])
            .collect::<Vec<_>>();
        let peak = samples
            .iter()
            .copied()
            .reduce(f32::max)
            .map_or(nothing.into(), |v| {
                t!("charts-peak-percent", peak = decimal(v, 0))
            });
        let value = s
            .activity
            .samples
            .back()
            .and_then(|v| v[n])
            .map_or("—".into(), |v| format!("{v:.0}%"));
        let trace = samples
            .chunks(3)
            .map(|a| Some(a.iter().sum::<f32>() / a.len() as f32))
            .collect::<Vec<_>>();
        return col()
            .gap(6. * u)
            .child(
                row()
                    .w(width)
                    .center_y()
                    .justify_between()
                    .child(label(
                        [
                            t!("sensors-cpu-load"),
                            t!("common-memory"),
                            t!("sensors-gpu-load"),
                        ][n],
                        25. * u,
                        ink(0.94),
                    ))
                    .child(studio::badge(s, &peak, u)),
            )
            .child(label(value, 51. * u, ink(0.99)))
            .child({
                let trace = charts::motion::glides(s, ("activity", n), &trace);
                studio::line(s, &trace, width, height - 141. * u, u)
            })
            .child(
                row()
                    .w(width)
                    .justify_between()
                    .child(label(
                        t!("common-seconds-short", count = samples.len()),
                        16. * u,
                        ink(0.72),
                    ))
                    .child(label(t!("common-now"), 16. * u, ink(0.72))),
            );
    }
    let h = &s.activity.samples;
    let step = width / 12.;
    let mut bars = el().size(width, plot);
    for bucket in 0..12 {
        let mut points = h
            .iter()
            .rev()
            .skip(bucket * 5)
            .take(5)
            .filter_map(|sample| sample[n])
            .peekable();
        if points.peek().is_none() {
            continue;
        }
        let (sum, count) = points.fold((0., 0.), |(sum, count), v| (sum + v, count + 1.));
        let load = charts::motion::glide(
            s,
            ("activity-bars", n, bucket),
            (sum / count).clamp(0., 100.),
        );
        let bar = el().radius(3. * u).fill(charts::accent(s));
        bars = bars.child(load.rect(bar, move |v| {
            let height = (v[0] * plot / 100.).max(2. * u);
            let x = width - (bucket + 1) as f32 * step;
            [x, plot - height, step * 0.76, height]
        }));
    }
    let value = h
        .back()
        .and_then(|v| v[n])
        .map_or("—".to_owned(), |v| format!("{v:.0}%"));
    let peak = h
        .iter()
        .filter_map(|v| v[n])
        .reduce(f32::max)
        .map_or(nothing.to_owned(), |v| {
            t!("charts-peak-percent", peak = decimal(v, 0))
        });
    col()
        .gap(10. * u)
        .child(label(
            [
                t!("sensors-cpu-load"),
                t!("common-memory"),
                t!("sensors-gpu-load"),
            ][n],
            22. * u,
            ink(0.77),
        ))
        .child(
            row()
                .w(width)
                .center_y()
                .justify_between()
                .child(label(value, 51. * u, ink(0.99)))
                .child(label(peak, 19. * u, c)),
        )
        .child(bars)
        .child(
            row()
                .w(width)
                .justify_between()
                .child(label(t!("charts-averages"), 16. * u, ink(0.8)))
                .child(label(t!("common-now"), 16. * u, ink(0.66))),
        )
}
