pub mod metrics;
pub mod motion;

pub use margo_ui_kit::charts::accent;
pub use margo_ui_kit::charts::*;

use super::*;
use rune::LineCap;

pub const BACK: u32 = 0x14161f;
pub const TRACK: u32 = 0x303443;
pub const SKY: u32 = 0x56b4e9;
pub const GOLD: u32 = 0xe69f00;

/// A fixed chart colour, or what the theme of the screen has in its place.
pub fn paint(rgb: u32) -> Color {
    match (themes::now(), rgb) {
        (None, _) => Color::srgb(rgb),
        (_, BACK) => Color::srgb(rgb).alpha(0.),
        (_, SKY) => themes::accent().unwrap_or_else(|| Color::srgb(SKY)),
        (Some(scene), GOLD) => scene.second(),
        (_, TRACK) => ink(0.34),
        (_, 0x20232e) => ink(0.26),
        _ => Color::srgb(rgb),
    }
}

/// The steps of a heat map, from quiet to busy.
pub fn heat(v: f32) -> Color {
    themes::accent().map_or_else(
        || oklcha(0.59 + 0.32 * v, 0.10, 245., 1.),
        |c| c.alpha(0.3 + 0.7 * v),
    )
}

pub fn trace(
    s: &Deck,
    key: impl std::hash::Hash,
    data: &[Option<f32>],
    period: usize,
    max: f32,
    width: f32,
    height: f32,
    u: f32,
    dashed: bool,
    bands: Option<&thresholds::Bands>,
) -> El {
    let data: Vec<_> = data
        .iter()
        .map(|v| v.map(|x| (x / max).clamp(0., 1.)))
        .collect();
    let line = motion::glides(s, ("trace", key, period, dashed), &data);
    let c = paint(if dashed { GOLD } else { SKY });
    let r = (4. * u).max(1.);
    let dx = (width - 2. * r) / (period - 1) as f32;
    let place =
        move |i: usize, v: f32| [width - r - i as f32 * dx, r + (height - 2. * r) * (1. - v)];
    let bands = bands.cloned().unwrap_or_default();
    let inside = bands.clone();
    let mut plot =
        el().size(width, height)
            .child(line.gaps(width, height, move |data, mut path| {
                let mut previous: Option<([f32; 2], f32)> = None;
                let mut distance = 0.;
                for (i, v) in data.iter().rev().take(period).enumerate() {
                    let Some(v) = v else {
                        previous = None;
                        continue;
                    };
                    let pt = place(i, *v);
                    if let Some((p, prev)) = previous {
                        let len = (pt[0] - p[0]).hypot(pt[1] - p[1]);
                        let at = |d: f32| {
                            [
                                p[0] + (pt[0] - p[0]) * d / len,
                                p[1] + (pt[1] - p[1]) * d / len,
                            ]
                        };
                        for (a, b, stroke) in inside.spans(prev, *v, c) {
                            let mut start = a * len;
                            let end = b * len;
                            while start < end {
                                let phase = distance % (15. * u);
                                let on = phase < 9. * u;
                                let step = if dashed {
                                    ((if on { 9. } else { 15. }) * u - phase)
                                        .max(0.01)
                                        .min(end - start)
                                } else {
                                    end - start
                                };
                                if on || !dashed {
                                    path = path.stroke_with(
                                        vec![at(start), at(start + step)],
                                        false,
                                        (3. * u).max(1.),
                                        LineCap::Round,
                                        stroke,
                                    );
                                }
                                distance += step;
                                start += step;
                            }
                        }
                    }
                    previous = Some((pt, *v));
                }
                path
            }));
    if s.chart_settings.markers && data.last().is_some_and(Option::is_some) {
        plot = plot.child(line.part(data.len() - 1..data.len()).dot(
            el().radius(if dashed { 0. } else { r }),
            move |v| {
                let [x, y] = place(0, v[0]);
                [x - r, y - r, 2. * r, 2. * r]
            },
            &|v| bands.at(v[0]).unwrap_or(c),
        ))
    }
    plot
}

fn speed(v: f32) -> String {
    if v >= 1e9 {
        format!("{} GB/s", decimal(v / 1e9, 1))
    } else if v >= 1e6 {
        format!("{} MB/s", decimal(v / 1e6, 1))
    } else {
        format!("{:.0} kB/s", v / 1000.)
    }
}

pub fn heading(title: &str, detail: &str, w: f32, u: f32) -> El {
    row()
        .w(w)
        .h(34. * u)
        .center_y()
        .justify_between()
        .child(label(title, 22. * u, ink(0.98)))
        .child(label(detail, 17. * u, ink(0.81)))
}

fn trends(s: &Deck, network: bool, n: usize, w: f32, h: f32, u: f32) -> El {
    let period = if network { [60, 30, 15][n] } else { 60 };
    let pair = [[0, 1], [0, 2], [1, 2]][n];
    let series: [Vec<Option<f32>>; 2] = std::array::from_fn(|i| {
        if network {
            s.activity
                .traffic
                .iter()
                .skip(s.activity.traffic.len().saturating_sub(period))
                .map(|r| r.map(|v| v[i]))
                .collect()
        } else {
            s.activity.samples.iter().map(|r| r[pair[i]]).collect()
        }
    });
    let peak = if network {
        series
            .iter()
            .flatten()
            .flatten()
            .copied()
            .fold(0., f32::max)
    } else {
        100.
    };
    let title = if network {
        t!("charts-network")
    } else {
        t!("widgets-resources")
    };
    let ceiling = if network {
        speed(peak)
    } else {
        "100%".to_string()
    };
    let mut result = col().child(heading(
        title,
        &format!("0 – {ceiling}   ·   {period} s"),
        w,
        u,
    ));
    let lane = (h - 34. * u) / 2.;
    for (i, data) in series.iter().enumerate() {
        let name = if network {
            [t!("common-download"), t!("common-upload")][i]
        } else {
            ["CPU", "RAM", "GPU"][pair[i]]
        };
        let value = data.last().copied().flatten().map_or_else(
            || {
                if data.is_empty() {
                    t!("common-waiting").to_string()
                } else {
                    t!("charts-no-data").to_string()
                }
            },
            |v| {
                if network {
                    speed(v)
                } else {
                    format!("{v:.0}%")
                }
            },
        );
        let left = if network { 150. } else { 103. } * u;
        let size = (left / (0.61 * value.len() as f32)).min(32. * u);
        result = result.child(
            row()
                .w(w)
                .h(lane)
                .center_y()
                .child(
                    col()
                        .w(left)
                        .gap(3. * u)
                        .child(label(name, 18. * u, ink(0.81)))
                        .child(label(value, size, ink(0.99))),
                )
                .child(trace(
                    s,
                    ("trend", network, n, i),
                    data,
                    period,
                    peak.max(1.),
                    w - left,
                    lane * 0.76,
                    u,
                    i == 1,
                    None,
                )),
        );
    }
    result
}

pub fn ranked(s: &Deck, mode: usize) -> Vec<(&str, f64)> {
    let mut rows: Vec<_> = s
        .data
        .drives
        .iter()
        .filter(|(_, _, total)| *total > 0)
        .map(|(name, free, total)| {
            let fraction = (*free).min(*total) as f64 / *total as f64;
            (
                name.as_str(),
                match mode {
                    0 => 1. - fraction,
                    1 => fraction,
                    _ => *total as f64,
                },
            )
        })
        .collect();
    rows.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
    rows
}

/// A name that can always be read: smaller where it is too wide, and then on two lines.
pub fn whole(name: &str, size: f32, room: f32, draw: impl Fn(String, f32) -> El) -> El {
    const LEAST: f32 = 0.78;
    let wide = pen::width(name, size);
    if wide * LEAST <= room {
        return draw(name.into(), size * (room / wide.max(1.)).min(1.));
    }
    let mut small = size * LEAST;
    let mut lines = pen::wrap_all(name, small, room);
    while lines.len() > 2 && small > size * 0.5 {
        small *= 0.92;
        lines = pen::wrap_all(name, small, room)
    }
    let lines = lines.into_iter().map(|line| draw(line, small));
    lines.fold(col(), El::child)
}

fn drives(s: &Deck, n: usize, w: f32, h: f32, u: f32) -> El {
    let rows = ranked(s, n);
    let count = rows
        .len()
        .min(((h / u - 34.) / 40.).floor() as usize)
        .min(6);
    if rows.is_empty() && !s.data.looked.drives {
        return weather::waiting(w, u);
    }
    let title = [
        t!("charts-space-used"),
        t!("charts-space-free"),
        t!("charts-capacity"),
    ][n];
    let detail = if count < rows.len() {
        t!("charts-top-of", count = count, all = rows.len())
    } else {
        t!("charts-drives", count = rows.len())
    };
    let mut panel = col().child(heading(title, &detail, w, u));
    if count == 0 {
        return panel.child(label(t!("charts-no-drives"), 22. * u, ink(0.85)));
    }
    let max = if n == 2 { rows[0].1 } else { 1. };
    let rh = (h - 34. * u) / count as f32;
    let track = 12. * u;
    for (name, value) in rows.into_iter().take(count) {
        let number = if n == 2 {
            devices::space(value as u64)
        } else {
            format!("{:.0}%", value * 100.)
        };
        let bar = w * 0.44;
        panel = panel.child(
            row()
                .w(w)
                .h(rh)
                .center_y()
                .justify_between()
                .child(
                    whole(name, 19. * u, w * 0.27, |t, size| label(t, size, ink(0.95))).w(w * 0.28),
                )
                .child(
                    el().size(bar, track)
                        .radius(track / 2.)
                        .fill(paint(TRACK))
                        .child(
                            motion::glide(s, ("drive", n, name), (value / max) as f32)
                                .rect(el().radius(track / 2.).fill(accent(s)), move |v| {
                                    [0., 0., bar * v[0], track]
                                }),
                        ),
                )
                .child(row().w(w * 0.25).child(el().grow(1.)).child(label(
                    number,
                    17. * u,
                    ink(0.96),
                ))),
        );
    }
    panel
}

pub fn draw(s: &Deck, kind: usize, w: f32, h: f32, mode: u8) -> El {
    if w < 2. || h < 2. {
        return el();
    }
    let u = (w / 405.).min(h / 206.);
    let width = w - 28. * u;
    let height = h - 20. * u;
    let n = (mode % 3) as usize;
    let content = if kind >= kinds::TOP_THREADS {
        metrics::draw(s, kind, n, width, height, u)
    } else if kind == kinds::DRIVE_COMPARISON {
        drives(s, n, width, height, u)
    } else {
        trends(s, kind == kinds::TRAFFIC, n, width, height, u)
    };
    el().size(w, h)
        .center()
        .radius(15. * u)
        .fill(paint(BACK))
        .child(content)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Machado et al. (2009), severity 100 matrices, linear sRGB.
    // https://github.com/njsmith/colorspacious/blob/master/colorspacious/cvd.py
    const VISION: [[[f32; 3]; 3]; 4] = [
        [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
        [
            [0.152286, 1.052583, -0.204868],
            [0.114503, 0.786281, 0.099216],
            [-0.003882, -0.048116, 1.051998],
        ],
        [
            [0.367322, 0.860646, -0.227968],
            [0.280085, 0.672501, 0.047413],
            [-0.011820, 0.042940, 0.968881],
        ],
        [
            [1.255528, -0.076749, -0.178779],
            [-0.078411, 0.930809, 0.147602],
            [0.004733, 0.691367, 0.303900],
        ],
    ];

    #[test]
    fn contrast() {
        let mut s = init();
        for matrix in VISION {
            let lum = |c: Color| {
                let [r, g, b] = matrix.map(|[a, b, d]| (a * c.r + b * c.g + d * c.b).clamp(0., 1.));
                0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
            };
            let bg = lum(Color::srgb(BACK));
            let track = lum(Color::srgb(TRACK));
            for c in [SKY, GOLD] {
                assert!(lum(Color::srgb(c)) / bg >= 3.)
            }
            for theme in 0..HUES.len() {
                s.theme = theme;
                assert!(lum(accent(&s)) / track >= 3., "theme {theme}");
            }
            assert!(lum(ink(0.81)) / bg >= 4.5);
            assert!(lum(oklcha(0.59, 0.10, 245., 1.)) / lum(ink(0.16)) >= 3.);
        }
    }

    #[test]
    fn drive_order_and_missing_totals() {
        let mut s = init();
        s.data.drives = vec![
            ("Low".into(), 10, 100),
            ("High".into(), 190, 200),
            ("Empty".into(), 0, 0),
        ];
        assert_eq!(ranked(&s, 0).len(), 2);
        assert_eq!(ranked(&s, 0)[0].0, "Low");
        assert_eq!(ranked(&s, 1)[0].0, "High");
        assert_eq!(ranked(&s, 2)[0].0, "High");
    }
}
