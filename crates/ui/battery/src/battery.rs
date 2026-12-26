//! Battery levels of wireless devices, as far as the system knows them: most Bluetooth
//! devices, Xbox controllers and the battery of this computer.
pub use margo_ui_kit::battery::*;

use super::*;

/// Look once a minute while the widget is on a screen. Runs on the controller.
pub fn watch(s: &Deck) {
    if cfg!(any(test, feature = "testing"))
        || shows::on()
        || !s.layouts.iter().flatten().any(|r| r.kind == KIND)
    {
        return;
    }
    let mut f = FOUND.lock().unwrap();
    if f.looked.is_some_and(|at| at.elapsed() < EVERY) {
        return;
    }
    f.looked = Some(Instant::now());
    std::thread::spawn(|| {
        let list = look();
        FOUND.lock().unwrap().list = Some(list)
    });
}

/// Made up devices, for films.
#[cfg(debug_assertions)]
pub fn show() {
    *FOUND.lock().unwrap() = Found {
        list: Some(sample()),
        looked: Some(Instant::now()),
    }
}

pub fn draw(s: &Deck, w: f32, h: f32, preview: bool) -> El {
    let mut list = if preview || cfg!(any(test, feature = "testing")) {
        Some(sample())
    } else {
        FOUND.lock().unwrap().list.clone()
    };
    if let (Some(list), Some((_, level @ 0..=100, _))) = (&mut list, s.data.power) {
        list.push(Device {
            name: t!("battery-this-pc").into(),
            charge: Charge::Percent(level),
        })
    }
    let u = (w / 320.).min(h / 240.).min(1.5);
    let inner = w - 34. * u;
    let title = label(t!("battery-title"), 22. * u, tint(s));
    let list = match list {
        Some(l) if !l.is_empty() => l,
        found => {
            let text = if found.is_some() {
                t!("battery-no-devices")
            } else {
                t!("battery-looking")
            };
            let mut page = col().size(w, h).center().gap(9. * u).child(title);
            for line in work::wrapped(text, 30, 3) {
                page = page.child(label(line, 18. * u, ink(0.84)))
            }
            return page;
        }
    };
    let line = 50. * u;
    let across = ((inner / (270. * u)).floor().clamp(1., 3.) as usize).min(list.len());
    let down = ((h - 56. * u) / line).floor().max(1.) as usize;
    let wide = (inner - 24. * u * (across - 1) as f32) / across as f32;
    let mut rows = col();
    for chunk in list[..list.len().min(across * down)].chunks(across) {
        let mut r = row().gap(24. * u);
        for d in chunk {
            let (part, value) = match d.charge {
                Charge::Percent(n) => (f32::from(n) / 100., format!("{n}%")),
                Charge::Rough(n) => (
                    [0.04, 0.25, 0.6, 1.][n as usize],
                    [
                        t!("widgets-empty"),
                        t!("charts-low"),
                        t!("battery-medium"),
                        t!("battery-full"),
                    ][n as usize]
                        .into(),
                ),
                Charge::Wired => (1., t!("battery-wired").into()),
            };
            let color = if part <= 0.25 {
                oklcha(0.62, 0.21, 25., 1.)
            } else {
                charts::accent(s)
            };
            r = r.child(
                col()
                    .size(wide, line)
                    .gap(6. * u)
                    .justify_center()
                    .label(format!("{}, {value}", d.name))
                    .child(
                        row()
                            .w(wide)
                            .justify_between()
                            .child(
                                label(&d.name, 19. * u, ink(1.))
                                    .max_w(wide - 74. * u)
                                    .truncate_fade(),
                            )
                            .child(label(value, 19. * u, ink(0.9))),
                    )
                    .child(
                        el().size(wide, 8. * u)
                            .clip_rounded(4. * u)
                            .fill(ink(0.32))
                            .child(el().absolute(0., 0.).size(wide * part, 8. * u).fill(color)),
                    ),
            )
        }
        rows = rows.child(r)
    }
    col()
        .size(w, h)
        .center()
        .child(col().w(inner).gap(3. * u).child(title).child(rows))
}
