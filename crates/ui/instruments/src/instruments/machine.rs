//! Drives, the network and the battery.
use super::*;

pub fn drives(p: &Part) -> El {
    let Part {
        s,
        id,
        face,
        n,
        width,
        height,
        u,
        white,
        muted,
        ..
    } = *p;
    let Some((drive, free, total)) = devices::drive(s, id, n) else {
        if !s.data.looked.drives {
            return weather::waiting(width, u);
        }
        let chosen = s.work.config(id).filter(|(path, _)| !path.is_empty());
        let gone = chosen.map(|(path, _)| t!("sensors-drive-gone", drive = path));
        return p
            .card()
            .child(p.head(t!("widgets-drives")))
            .child(p.note(gone.unwrap_or_else(|| t!("sensors-no-drive").into())));
    };
    let used = 1. - *free as f32 / (*total).max(1) as f32;
    if face == 1 {
        let d = height.min(width) * 0.78;
        return col()
            .center()
            .gap(6. * u)
            .child(faces::ring(
                s,
                d,
                &p.progress(used),
                col()
                    .center()
                    .child(updates::value(
                        s,
                        id,
                        1,
                        format!("{:.0}%", used * 100.),
                        d * 0.2,
                        white,
                    ))
                    .child(label(t!("charts-used-label"), d * 0.09, muted)),
            ))
            .child(
                p.note(t!(
                    "sensors-free-on",
                    drive = drive,
                    free = devices::space(*free)
                ))
                .max_w(width)
                .truncate_fade(),
            );
    }
    p.card()
        .child(p.head(&t!(
            "sensors-used-on",
            drive = drive,
            percent = decimal(used * 100., 0)
        )))
        .child(p.main(devices::space(*free)))
        .child(p.meter(used))
        .child(p.note(t!("sensors-free-of", total = devices::space(*total))))
}

pub fn network(p: &Part) -> El {
    let Part {
        s,
        id,
        face,
        n,
        width,
        height,
        c,
        white,
        muted,
        ..
    } = *p;
    let Some(rates) = s.data.rates else {
        return p
            .card()
            .child(p.head(t!("charts-network")))
            .child(p.note(t!("sensors-measuring").into()));
    };
    let scale = (width / 186.).min(height / 192.);
    let mut lines = if face == 1 {
        row().gap(width * 0.04)
    } else {
        col().gap(14. * scale)
    };
    for (slot, (rate, name)) in rates
        .into_iter()
        .zip([t!("common-download"), t!("common-upload")])
        .enumerate()
    {
        let (num, unit) = match n {
            2 => (rate / 125000., "Mb/s"),
            0 if rate < 1e6 => (rate / 1000., "kB/s"),
            _ => (rate / 1e6, "MB/s"),
        };
        let value = if num >= 1000. {
            format!("{num:.0}")
        } else if num >= 100. {
            decimal(num, 1)
        } else {
            decimal(num, 2)
        };
        if face == 1 {
            let a = (width / 380.).min(height / 164.);
            lines = lines.child(
                col()
                    .size(width * 0.48, height)
                    .center()
                    .gap(8. * a)
                    .radius(15. * a)
                    .fill(ink(0.16))
                    .child(label(name, 22. * a, c))
                    .child(updates::value(
                        s,
                        id,
                        slot,
                        value.clone(),
                        (235. / value.len() as f32).min(46.) * a,
                        white,
                    ))
                    .child(label(unit, 20. * a, muted)),
            );
            continue;
        }
        if face == 2 {
            let data: Vec<_> = s
                .activity
                .traffic
                .iter()
                .map(|r| r.map(|a| a[slot]))
                .collect();
            let max = data.iter().flatten().copied().fold(1., f32::max);
            let a = (width / 350.).min(height / 200.);
            lines = lines.child(
                col()
                    .gap(5. * a)
                    .child(
                        row()
                            .w(width)
                            .center_y()
                            .justify_between()
                            .child(label(name, 22. * a, c))
                            .child(updates::value(
                                s,
                                id,
                                slot + 2,
                                format!("{value} {unit}"),
                                23. * a,
                                white,
                            )),
                    )
                    .child(charts::trace(
                        s,
                        "rates",
                        &data,
                        60,
                        max,
                        width,
                        height * 0.22,
                        a,
                        slot == 1,
                        None,
                    )),
            );
            continue;
        }
        let size = (122. * scale / (0.6 * value.len() as f32)).min(40. * scale);
        lines = lines.child(
            col()
                .gap(2. * scale)
                .child(label(name, 20. * scale, c))
                .child(
                    row()
                        .center_y()
                        .gap(7. * scale)
                        .child(
                            el().w(122. * scale)
                                .h(50. * scale)
                                .center_y()
                                .child(updates::value(s, id, slot, value, size, white)),
                        )
                        .child(label(unit, 17. * scale, muted).w(54. * scale)),
                ),
        )
    }
    lines
}

pub fn battery(p: &Part) -> El {
    let Part {
        s,
        id,
        face,
        n,
        width,
        height,
        u,
        white,
        muted,
        ..
    } = *p;
    let Some((ac, charge, left)) = s.data.power else {
        return p
            .card()
            .child(p.head(t!("sensors-power")))
            .child(p.note(t!("common-unavailable").into()));
    };
    let source = match ac {
        1 => t!("battery-plugged-in"),
        0 => t!("battery-on-battery"),
        _ => t!("sensors-power"),
    };
    if charge > 100 {
        return p
            .card()
            .child(p.head(source))
            .child(p.note(t!("battery-none").into()));
    }
    let detail = if n == 0 {
        source.to_string()
    } else if left == u32::MAX {
        t!("battery-no-estimate").into()
    } else {
        t!(
            "battery-left",
            hours = left / 3600,
            minutes = left / 60 % 60
        )
    };
    if face == 1 {
        let d = height.min(width) * 0.78;
        return col()
            .center()
            .gap(6. * u)
            .child(faces::ring(
                s,
                d,
                &p.progress(charge as f32 / 100.),
                col()
                    .center()
                    .child(label(t!("common-battery"), d * 0.09, muted))
                    .child(updates::value(
                        s,
                        id,
                        0,
                        format!("{charge}%"),
                        d * 0.21,
                        white,
                    )),
            ))
            .child(p.note(detail));
    }
    p.card()
        .child(p.head(t!("common-battery")))
        .child(p.main(format!("{charge}%")))
        .child(p.meter(charge as f32 / 100.))
        .child(p.note(detail))
}
