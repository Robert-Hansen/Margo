//! How busy the computer is.
use super::*;

pub fn threads(p: &Part) -> El {
    let Part {
        s,
        n,
        width,
        height,
        u,
        white,
        muted,
        ..
    } = *p;
    let cores = &s.activity.cores;
    let count = cores.len();
    if count == 0 {
        return p
            .card()
            .child(p.note(t!("sensors-reading-processors").into()));
    }
    let limit = [100., 50., 25.][n];
    // Group adjacent threads by peak when there are more than 40.
    let group = count.div_ceil(40);
    let cells = count.div_ceil(group);
    let cols = cells.div_ceil(cells.div_ceil(10));
    let rows = cells.div_ceil(cols);
    let mut matrix = col().gap(3. * u);
    let cell_h = (height - 110. * u) / rows as f32 - 3. * u;
    let cell_w = (width + 4. * u) / cols as f32 - 4. * u;
    let shade = charts::heat;
    let mut index = 0;
    for chunk in cores.chunks(cols * group) {
        let mut line = row().gap(4. * u);
        for threads in chunk.chunks(group) {
            let peak = threads.iter().copied().fold(0., f32::max);
            let intensity =
                charts::motion::glide(s, ("core", n, group, index), (peak / limit).clamp(0., 1.));
            index += 1;
            let cell = el()
                .size(cell_w, cell_h)
                .radius(4. * u)
                .center()
                .label(t!("charts-peak-percent", peak = decimal(peak, 0)));
            line = line.child(intensity.fill(cell, &|v| shade(v[0])));
        }
        matrix = matrix.child(line);
    }
    let mut legend = row()
        .center_y()
        .gap(3. * u)
        .child(label("0%", 16. * u, muted));
    for n in 0..5 {
        legend = legend.child(
            el().size(13. * u, 12. * u)
                .radius(2. * u)
                .fill(shade(n as f32 / 4.)),
        )
    }
    legend = legend.child(label(format!("{limit:.0}%"), 16. * u, muted));
    let title = if group == 1 {
        t!("sensors-cpu-threads", count = count)
    } else {
        t!("sensors-peak-per", group = group)
    };
    p.card()
        .child(
            row()
                .w(width)
                .center_y()
                .justify_between()
                .child(label(title, 21. * u, white))
                .child(label(format!("{:.0}%", s.history[23]), 31. * u, white)),
        )
        .child(matrix)
        .child(
            row()
                .w(width)
                .center_y()
                .justify_between()
                .child(legend)
                .child(p.note(t!(
                    "charts-peak-percent",
                    peak = decimal(cores.iter().copied().fold(0., f32::max), 0)
                ))),
        )
}

pub fn resources(p: &Part) -> El {
    let Part {
        s,
        id,
        n,
        width,
        height,
        u,
        white,
        muted,
        ..
    } = *p;
    let mut rows = col().gap((height - 164. * u) / 2.);
    for i in [[3, 2, 1], [2, 3, 1], [1, 3, 2]][n] {
        let v = dashboard::reading(s, i);
        let none = v.is_none() && s.data.looked.graphics;
        let name = ["", "GPU", "RAM", "CPU"][i];
        let meter = el()
            .size(width, 10. * u)
            .radius(5. * u)
            .fill(charts::paint(0x303443))
            .child(
                charts::motion::glide(s, ("resources", i), v.unwrap_or(0.).clamp(0., 100.))
                    .rect(el().radius(5. * u).fill(charts::accent(s)), move |v| {
                        [0., 0., v[0] * width / 100., 10. * u]
                    }),
            );
        rows = rows.child(
            col()
                .gap(6. * u)
                .child(
                    row()
                        .w(width)
                        .justify_between()
                        .center_y()
                        .child(label(name, 20. * u, muted))
                        .child(if none {
                            label(t!("sensors-no-graphics"), 17. * u, muted)
                        } else {
                            let value = v.map_or("—".into(), |x| format!("{x:.0}%"));
                            updates::value(s, id, i, value, 25. * u, white)
                        }),
                )
                .child(meter),
        )
    }
    rows
}
