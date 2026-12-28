use super::*;

const RES: [&str; 3] = ["CPU", "RAM", "GPU"];

fn empty(title: &str, reason: &str, u: f32) -> El {
    col()
        .center()
        .gap(10. * u)
        .child(label(title, 24. * u, ink(0.98)))
        .child(label(reason, 18. * u, ink(0.8)))
}

fn percent(v: f32) -> String {
    format!("{v:.0}%")
}

fn resource(s: &Deck, n: usize) -> Vec<f32> {
    s.activity
        .samples
        .iter()
        .filter_map(|row| row[n])
        .filter(|v| v.is_finite())
        .collect()
}

pub fn bins(values: &[f32], count: usize) -> Vec<f32> {
    let mut bars = vec![0.; count];
    for v in values {
        let bucket = (v.clamp(0., 100.) * count as f32 / 100.) as usize;
        bars[bucket.min(count - 1)] += 1.;
    }
    bars
}

pub fn regression(points: &[[f32; 2]]) -> Option<(f32, f32)> {
    if points.len() < 3 {
        return None;
    }
    let mean = |i: usize| points.iter().map(|p| p[i]).sum::<f32>() / points.len() as f32;
    let (x, y) = (mean(0), mean(1));
    let variance = points.iter().map(|p| (p[0] - x).powi(2)).sum::<f32>();
    if variance < 0.001 {
        return None;
    }
    let slope = points.iter().map(|p| (p[0] - x) * (p[1] - y)).sum::<f32>() / variance;
    Some((slope, y - slope * x))
}

struct Plot<'a> {
    s: &'a Deck,
    kind: usize,
    n: usize,
    w: f32,
    h: f32,
    u: f32,
}

impl Plot<'_> {
    pub fn bars(&self, title: &str, detail: &str, rows: &[(String, f32, String)], max: f32) -> El {
        let Self { w, h, u, .. } = *self;
        let mut out = col().child(heading(title, detail, w, u));
        let height = (h - 34. * u) / rows.len().max(1) as f32;
        for (index, (name, value, number)) in rows.iter().enumerate() {
            let width = w * 0.37;
            let thick = (height * 0.32).min(15. * u);
            let part = motion::glide(
                self.s,
                ("rank", self.kind, self.n, index),
                (*value / max).clamp(0., 1.),
            );
            out = out.child(
                row()
                    .w(w)
                    .h(height)
                    .center_y()
                    .justify_between()
                    .child(
                        charts::whole(name, 17. * u, w * 0.38, |t, size| label(t, size, ink(0.94)))
                            .w(w * 0.39),
                    )
                    .child(
                        el().size(width, thick)
                            .radius(thick / 2.)
                            .fill(charts::paint(TRACK))
                            .child(part.rect(
                                el().radius(thick / 2.).fill(charts::paint(SKY)),
                                move |v| [0., 0., width * v[0], thick],
                            )),
                    )
                    .child(row().w(w * 0.22).child(el().grow(1.)).child(label(
                        number,
                        17. * u,
                        ink(0.97),
                    ))),
            );
        }
        out
    }

    pub fn columns(
        &self,
        title: &str,
        detail: &str,
        values: &[Option<f32>],
        left: &str,
        right: &str,
        counts: bool,
    ) -> El {
        let Self { w, h, u, .. } = *self;
        let peak = values
            .iter()
            .flatten()
            .copied()
            .fold(0., f32::max)
            .max(0.001);
        let step = w / values.len() as f32;
        let height = h - 63. * u;
        let mut bars = el().size(w, height);
        for (i, &sample) in values.iter().enumerate() {
            let Some(v) = sample else { continue };
            let part = motion::glide(self.s, ("column", self.kind, self.n, i), v / peak);
            let full = height - 23. * u;
            let x = step * i as f32;
            let bar = el()
                .radius(4. * u)
                .fill(charts::paint(if v >= peak { GOLD } else { SKY }));
            bars = bars.child(part.rect(bar, move |v| {
                let bar = (v[0] * full).max(1.);
                [x + step * 0.12, height - bar, step * 0.76, bar]
            }));
            if counts {
                let count = el()
                    .center()
                    .child(label(format!("{v:.0}"), 16. * u, ink(0.97)));
                bars = bars.child(part.rect(count, move |v| {
                    [x, height - v[0] * full - 22. * u, step, 21. * u]
                }));
            }
        }
        col()
            .child(heading(title, detail, w, u))
            .child(bars)
            .child(heading(left, right, w, 0.8 * u))
    }

    pub fn split(
        &self,
        title: &str,
        detail: &str,
        names: [&str; 2],
        values: [f32; 2],
        numbers: [String; 2],
    ) -> El {
        let Self { w, h, u, .. } = *self;
        let total = values[0] + values[1];
        let fraction = motion::glide(
            self.s,
            ("split", self.kind, self.n),
            if total > 0. { values[0] / total } else { 0. },
        );
        let mut legend = row().w(w).justify_between();
        for i in 0..2 {
            legend = legend.child(
                col()
                    .gap(4. * u)
                    .child(label(names[i], 18. * u, ink(0.82)))
                    .child(label(&numbers[i], 27. * u, ink(0.99))),
            );
        }
        let mut bar = row()
            .size(w, 24. * u)
            .radius(9. * u)
            .clip_rounded(9. * u)
            .fill(charts::paint(TRACK));
        if total > 0. {
            bar = bar
                .child(fraction.rect(el().fill(charts::paint(SKY)), move |v| {
                    [0., 0., w * v[0], 24. * u]
                }))
                .child(fraction.rect(el().fill(charts::paint(GOLD)), move |v| {
                    [w * v[0], 0., w * (1. - v[0]), 24. * u]
                }));
        }
        col()
            .size(w, h)
            .justify_between()
            .child(heading(title, detail, w, u))
            .child(legend)
            .child(bar)
    }

    pub fn scatter(&self, s: &Deck, n: usize) -> El {
        let Self { w, h, u, .. } = *self;
        let [a, b] = [[0, 1], [0, 2], [1, 2]][n];
        let points: Vec<_> = s
            .activity
            .samples
            .iter()
            .filter_map(|r| Some([r[a]?, r[b]?]))
            .collect();
        if points.len() < 2 {
            return empty(
                t!("widgets-load-correlation"),
                t!("charts-waiting-pairs"),
                u,
            );
        }
        let height = h - 65. * u;
        let plot = scatter_plot(s, ("resource", self.n), &points, w, height, u, [None, None]);
        col()
            .child(heading(
                &format!("↑ {}   0–100%", RES[b]),
                &t!("charts-samples", count = points.len()),
                w,
                u,
            ))
            .child(plot)
            .child(heading("0%", &format!("{}   100% →", RES[a]), w, u * 0.83))
    }
}

pub fn draw(s: &Deck, kind: usize, n: usize, w: f32, h: f32, u: f32) -> El {
    let p = Plot {
        s,
        kind,
        n,
        w,
        h,
        u,
    };
    let period = [60, 30, 15][n];
    let cores = &s.activity.cores;
    let title = layout::name(kind);
    let load = || resource(s, n);
    match kind {
        kinds::TOP_THREADS => {
            if cores.is_empty() {
                return empty(title, t!("charts-waiting-cpu"), u);
            }
            let mut rows: Vec<_> = cores
                .iter()
                .enumerate()
                .map(|(i, &v)| (t!("sensors-thread", number = i + 1), v, percent(v)))
                .collect();
            rows.sort_by(|a, b| b.1.total_cmp(&a.1));
            rows.truncate(n + 3);
            p.bars(title, &t!("charts-total", count = cores.len()), &rows, 100.)
        }
        kinds::THREAD_SPREAD | kinds::LOAD_HISTOGRAM => {
            let count = if kind == kinds::THREAD_SPREAD {
                [4, 5, 10][n]
            } else {
                5
            };
            let data = if kind == kinds::THREAD_SPREAD {
                cores.clone()
            } else {
                load()
            };
            if data.is_empty() {
                return empty(title, t!("charts-no-load"), u);
            }
            let caption = if kind == kinds::THREAD_SPREAD {
                t!("charts-thread-count").into()
            } else {
                t!("charts-samples-of", name = RES[n])
            };
            let bars = bins(&data, count).into_iter().map(Some).collect::<Vec<_>>();
            p.columns(
                &caption,
                &t!("charts-bands", percent = 100 / count),
                &bars,
                "0%",
                t!("charts-full-load"),
                true,
            )
        }
        kinds::LOAD_TIMELINE => {
            let samples = &s.activity.samples;
            if n == 2 && s.data.looked.graphics && samples.iter().all(|r| r[n].is_none()) {
                return empty(title, t!("sensors-no-graphics"), u);
            }
            let mut grid = row().gap(4. * u);
            let tile = (w - 20. * u) / 6.;
            let mut out = col().child(heading(
                &t!("charts-load-of", name = RES[n]),
                t!("charts-averages"),
                w,
                u,
            ));
            for i in 0..12 {
                let (sum, count) = samples
                    .iter()
                    .rev()
                    .skip((11 - i) * 5)
                    .take(5)
                    .filter_map(|r| r[n])
                    .fold((0., 0), |(sum, c), v| (sum + v, c + 1));
                let value = sum / count.max(1) as f32;
                let cell = el().size(tile, (h - 70. * u) / 2.).center().radius(5. * u);
                grid = grid.child(if count == 0 {
                    cell.fill(charts::paint(TRACK))
                        .child(label("—", 16. * u, ink(0.9)))
                } else {
                    let part = motion::glide(s, ("timeline", n, i), value.clamp(0., 100.));
                    let fill = |v: &[f32]| {
                        let part = v[0] / 100.;
                        themes::step(part)
                            .unwrap_or_else(|| oklcha(0.69 + part * 0.26, 0.09, 245., 1.))
                    };
                    let fg = themes::on_accent(fill(&[part.end()]));
                    let fg = fg.unwrap_or(Color::srgb(0x0d0f16));
                    part.fill(cell, &fill)
                        .child(label(percent(value), 16. * u, fg))
                });
                if i % 6 == 5 {
                    out = out.child(grid);
                    grid = row().gap(4. * u);
                    if i == 5 {
                        out = out.child(el().h(4. * u))
                    }
                }
            }
            out.child(heading(
                t!("charts-minute-ago"),
                t!("common-now"),
                w,
                0.83 * u,
            ))
        }
        kinds::LOAD_RANGE => {
            let data = load();
            if data.is_empty() {
                return empty(title, t!("charts-no-load"), u);
            }
            let values = [
                data.iter().copied().fold(0., f32::max),
                data.iter().sum::<f32>() / data.len() as f32,
                data.iter().copied().fold(100., f32::min),
            ];
            let rows = values
                .into_iter()
                .zip([t!("charts-peak"), t!("charts-average"), t!("charts-low")])
                .map(|(v, label)| (label.into(), v, percent(v)))
                .collect::<Vec<_>>();
            p.bars(
                &t!("charts-range-of", name = RES[n]),
                &t!("charts-samples", count = data.len()),
                &rows,
                100.,
            )
        }
        kinds::LOAD_CORRELATION => p.scatter(s, n),
        kinds::MEMORY_SPLIT => {
            let dashboard::Memory { used, total, .. } = dashboard::memory(s);
            if total == 0 {
                return empty(title, t!("charts-waiting-memory"), u);
            }
            let used = used.min(total);
            let format = |bytes: u64| match n {
                0 => format!("{} GiB", decimal(bytes as f64 / 1073741824., 1)),
                1 => format!("{} GB", decimal(bytes as f64 / 1e9, 1)),
                _ => percent(bytes as f32 * 100. / total as f32),
            };
            p.split(
                t!("common-memory"),
                &t!(
                    "charts-used",
                    amount = percent(used as f32 * 100. / total as f32)
                ),
                [t!("charts-used-label"), t!("charts-available")],
                [used as f32, (total - used) as f32],
                [format(used), format(total - used)],
            )
        }
        kinds::TRAFFIC_SPLIT => {
            let mut rates = [0., 0.];
            let mut count = 0;
            for r in s.activity.traffic.iter().rev().take(period).flatten() {
                rates[0] += r[0];
                rates[1] += r[1];
                count += 1;
            }
            if count == 0 {
                return empty(title, t!("charts-waiting-network"), u);
            }
            let avg = rates.map(|v| v / count as f32);
            p.split(
                t!("widgets-traffic-split"),
                &t!("charts-average-of", period = period),
                [t!("common-download"), t!("common-upload")],
                avg,
                avg.map(speed),
            )
        }
        kinds::SPEED_PEAKS => {
            let bars: Vec<_> = (0..12)
                .rev()
                .map(|bucket| {
                    s.activity
                        .traffic
                        .iter()
                        .rev()
                        .skip(bucket * 5)
                        .take(5)
                        .flatten()
                        .map(|r| if n == 2 { r[0] + r[1] } else { r[n] })
                        .reduce(f32::max)
                })
                .collect();
            let Some(peak) = bars.iter().flatten().copied().reduce(f32::max) else {
                return empty(title, t!("charts-waiting-network"), u);
            };
            p.columns(
                [
                    t!("common-download"),
                    t!("common-upload"),
                    t!("charts-combined"),
                ][n],
                &t!("charts-peak-of", value = speed(peak)),
                &bars,
                t!("charts-minute-ago"),
                t!("charts-peaks"),
                false,
            )
        }
        kinds::THERMAL => {
            let mut rows: Vec<_> = devices::catalogue(s)
                .into_iter()
                .filter(|v| v.unit == "°C")
                .filter_map(|v| {
                    let t = v.value?;
                    let text = if n == 1 {
                        format!("{:.0}°F", t * 1.8 + 32.)
                    } else {
                        format!("{t:.0}°C")
                    };
                    let name = if v.key == "gpu-temp" {
                        "GPU".to_owned()
                    } else if v.key.starts_with("hw:") {
                        v.short
                    } else {
                        v.name
                    };
                    Some((name, t, text))
                })
                .collect();
            if rows.is_empty() {
                return empty(title, t!("charts-no-temperature"), u);
            }
            rows.sort_by(|a, b| {
                if n == 2 {
                    a.1.total_cmp(&b.1)
                } else {
                    b.1.total_cmp(&a.1)
                }
            });
            rows.truncate(4);
            p.bars(
                t!("charts-temperatures"),
                if n == 2 {
                    t!("charts-coolest")
                } else {
                    t!("charts-hottest")
                },
                &rows,
                rows.iter().map(|r| r.1).fold(100., f32::max),
            )
        }
        kinds::MIXER_LEVELS => {
            let mut rows: Vec<_> = s
                .data
                .channels
                .iter()
                .filter(|ch| {
                    let device = ch.id.starts_with("Input:") || ch.id.starts_with("Output:");
                    n == 2 || device == (n == 1)
                })
                .map(|ch| {
                    let v = if ch.muted { 0. } else { ch.level * 100. };
                    (
                        if ch.id.starts_with("Input:") {
                            t!("mixer-input").into()
                        } else if ch.id.starts_with("Output:") {
                            t!("mixer-output").into()
                        } else {
                            ch.name.clone()
                        },
                        v,
                        if ch.muted {
                            t!("mixer-muted").into()
                        } else {
                            percent(v)
                        },
                    )
                })
                .collect();
            if rows.is_empty() && !s.data.looked.sound {
                return weather::waiting(w, u);
            }
            if rows.is_empty() {
                return empty(title, t!("mixer-no-sessions"), u);
            }
            rows.sort_by(|a, b| b.1.total_cmp(&a.1));
            rows.truncate(5);
            p.bars(
                t!("common-volume"),
                [t!("mixer-apps"), t!("mixer-devices"), t!("mixer-all")][n],
                &rows,
                100.,
            )
        }
        kinds::GPU_HEAT => {
            let data: Vec<_> = s
                .activity
                .temperatures
                .iter()
                .skip(s.activity.temperatures.len().saturating_sub(period))
                .copied()
                .collect();
            let Some(peak) = data.iter().flatten().copied().reduce(f32::max) else {
                return empty(title, t!("charts-no-gpu-temperature"), u);
            };
            let current = data
                .last()
                .copied()
                .flatten()
                .map_or("—".into(), |t| format!("{t:.0}°C"));
            col()
                .child(heading(
                    &format!("GPU   {current}"),
                    &t!("charts-peak-degrees", peak = decimal(peak, 0)),
                    w,
                    u,
                ))
                .child(trace(
                    s,
                    "temperature",
                    &data,
                    period,
                    peak.max(100.),
                    w,
                    h - 65. * u,
                    u,
                    false,
                    None,
                ))
                .child(heading(
                    &t!("charts-seconds-ago", period = period),
                    t!("common-now"),
                    w,
                    0.83 * u,
                ))
        }
        _ => el(),
    }
}

pub fn scatter_plot(
    s: &Deck,
    key: impl std::hash::Hash,
    points: &[[f32; 2]],
    w: f32,
    height: f32,
    u: f32,
    bands: [Option<&thresholds::Bands>; 2],
) -> El {
    // Fit the measured data so moving dots never introduce an artificial trend.
    let trend =
        regression(points).map(|(m, b)| motion::glides(s, ("fit", &key), &[Some(m), Some(b)]));
    let flat: Vec<_> = points.as_flattened().iter().copied().map(Some).collect();
    let all = motion::glides(s, ("scatter", key), &flat);
    let scale = move |x: f32, y: f32| {
        [
            5. * u + (w - 10. * u) * x / 100.,
            height - 5. * u - (height - 10. * u) * y / 100.,
        ]
    };
    let mut plot = el()
        .size(w, height)
        .fill(charts::paint(0x20232e))
        .radius(6. * u);
    if let Some(trend) = trend {
        let gold = charts::paint(GOLD);
        let line = trend.shape(w, height, move |v, shape| {
            let path: Vec<_> = (0..=100)
                .map(|i| i as f32)
                .filter_map(|x| {
                    let y = x * v[0] + v[1];
                    (0. ..=100.).contains(&y).then(|| scale(x, y))
                })
                .collect();
            if path.len() > 1 {
                shape.stroke_with(path, false, 2. * u, LineCap::Round, gold)
            } else {
                shape
            }
        });
        plot = plot.child(line.absolute(0., 0.))
    }
    let colors = |x: f32, y: f32| {
        [(0, x), (1, y)].map(|(i, v): (usize, f32)| bands[i].and_then(|b| b.at(v / 100.)))
    };
    for (i, &[x, y]) in points.iter().enumerate() {
        let mut dot = el().radius(4. * u);
        if let [Some(_), Some(edge)] = colors(x, y) {
            dot = dot.border(1.7 * u, edge)
        }
        plot = plot.child(all.part(2 * i..2 * i + 2).dot(
            dot,
            move |v| {
                let [x, y] = scale(v[0], v[1]);
                [x - 4. * u, y - 4. * u, 8. * u, 8. * u]
            },
            &|v| {
                let [xc, yc] = colors(v[0], v[1]);
                xc.or(yc).unwrap_or_else(|| charts::paint(SKY))
            },
        ))
    }
    plot
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn histogram_boundaries() {
        assert_eq!(bins(&[0., 24., 25., 50., 99., 100.], 4), [2., 1., 1., 2.]);
    }

    #[test]
    fn trend_requires_variation() {
        assert_eq!(regression(&[[2., 2.]; 3]), None);
        assert_eq!(regression(&[[0., 1.], [1., 3.], [2., 5.]]), Some((2., 1.)));
    }
}
