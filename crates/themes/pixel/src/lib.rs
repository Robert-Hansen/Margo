//! A lander over a planet, in large dots.
use margo_themes_base::prelude::*;

pub struct Pixel;

impl Design for Pixel {
    fn name(&self) -> &'static str {
        "Pixel"
    }

    fn sign(&self) -> u32 {
        0xFF77A8
    }

    fn colors(&self) -> [u32; 3] {
        [0x17123A, 0xFFF1E8, 0xFF77A8]
    }

    fn second(&self, _scene: Scene) -> Color {
        hex(0x29ADFF)
    }

    fn fonts(&self) -> &'static [&'static str] {
        &["Cascadia Mono", "Consolas"]
    }

    fn backdrop(&self, base: El, w: f32, h: f32, areas: &[[f32; 4]]) -> El {
        landing(base, w, h, areas)
    }

    fn sensors(&self, v: Values, list: &[Reading], w: f32, h: f32, u: f32) -> El {
        let drawn = grid(list, w, h, 2.8, |i, r, w, h| blocks(v, i, r, w, h));
        card(w, h, u, drawn)
    }

    fn clock(&self, stamp: &Stamp, w: f32, h: f32) -> Option<El> {
        let Stamp { time, date, .. } = stamp;
        let accent = studio::local_accent();
        let white = studio::foreground(hex(0xFFF1E8));
        Some(
            col()
                .size(w, h)
                .center()
                .gap(h * 0.09)
                .child(dots(time, w * 0.84, h * 0.46, white)?)
                .child(dots(
                    date,
                    w * 0.8,
                    h * 0.11,
                    accent.unwrap_or(hex(0xFFEC27)),
                )?),
        )
    }

    fn slider(&self, rail: &Rail) -> Option<Shape> {
        let &Rail {
            w,
            bar,
            y,
            level,
            c,
            ..
        } = rail;
        Some(segments(
            Shape::new(),
            w,
            y - bar * 0.4,
            bar * 0.8,
            level,
            c,
            &[],
        ))
    }
}

/// A landing on a moon in few colours and big dots.
fn landing(base: El, w: f32, h: f32, areas: &[[f32; 4]]) -> El {
    let k = w.max(h) / 1280.;
    // The sky in dots. Upright it is narrow and high.
    let (wide, high) = if h > w {
        ((w / (4. * k)).ceil(), (h / (4. * k) * 0.9).floor())
    } else {
        (320., 80.)
    };
    let mut shape = Shape::new();
    let mut dice = Dice(3);
    let sky: Vec<_> = (0..56)
        .map(|_| {
            let x = (dice.next() * wide).floor();
            let y = (dice.next() * high).floor() * 4. * k;
            let c = [0xFFF1E8, 0x83769C, 0x29ADFF][(dice.next() * 2.99) as usize];
            (x, y, hex(c))
        })
        .collect();
    // In whole dots and few steps, as such machines did it.
    let sky = motion::layer(w, h, move |t, mut shape| {
        for (i, &(x, y, c)) in sky.iter().enumerate() {
            let speed = [0.5, 1., 2.][i % 3];
            let x = (x as f64 - (t * speed).floor()).rem_euclid(wide as f64) as f32 * 4. * k;
            let step = (t * 1.5 + 0.21 * i as f64) as usize % 8;
            let light = if i % 4 == 0 {
                [0.55, 0.8, 1., 0.8, 0.55, 0.4, 0.3, 0.4][step]
            } else {
                0.5
            };
            shape = shape.fill(quad(x, y, 4. * k, 4. * k), c.alpha(light));
        }
        shape
    });
    if let Some(Spot::Free(x)) = spot(areas, 0.42) {
        let (cx, cy, d) = ((x * w / (8. * k)).round() * 8. * k, 92. * k, 8. * k);
        let mut dot = |x: f32, y: f32, wide: f32, c: u32| {
            shape = std::mem::take(&mut shape)
                .fill(quad(cx + x * d, cy + y * d, wide * d, d + 0.5), hex(c))
        };
        for y in -8i32..=8 {
            let half = ((72 - y * y) as f32).max(0.).sqrt().floor();
            let c = match y {
                ..=-4 => 0xFF77A8,
                -3..=2 => 0xE8467C,
                _ => 0xA32459,
            };
            let night = (half / 3.).floor().max(1.);
            dot(-half, y as f32, 2. * half, c);
            dot(half - night, y as f32, night, 0x7E2553);
        }
        for i in 0..6 {
            dot(-18. + 6. * i as f32, 3. - i as f32, 7., 0xFFEC27);
        }
    }
    const HILLS: [i32; 18] = [3, 3, 4, 4, 4, 3, 3, 2, 2, 2, 3, 4, 5, 5, 5, 4, 3, 3];
    for i in 0..64 {
        let high = (1 + HILLS[(i / 2) % 18] / 2) as f32 * 4. * k;
        let x = i as f32 * 20. * k;
        shape = shape
            .fill(quad(x, h - high, 20.5 * k, high), hex(0xC2C3C7))
            .fill(quad(x, h - high, 20.5 * k, 3. * k), hex(0xFFF1E8));
    }
    // The lander comes down where two widgets meet, or where the lower half is empty.
    let mut places = seams(areas, 11.);
    places.extend((2..46).step_by(4).map(|x| x as f32).filter(|x| {
        areas
            .iter()
            .all(|[ax, ay, aw, ah]| ay + ah <= 9. || ax + aw <= x - 1.5 || *ax >= x + 1.5)
    }));
    let place = places
        .into_iter()
        .min_by(|a, b| (a - 14.).abs().total_cmp(&(b - 14.).abs()));
    let mut ship = None;
    if let Some(x) = place {
        const SHIP: [&str; 7] = [
            "..WWWW..", ".WBBBBW.", ".WBBBBW.", "WWWWWWWW", "YYWWWWYY", ".Y.RR.Y.", "YY.OO.YY",
        ];
        let d = 4. * k;
        let left = x / 48. * w - 4. * d;
        ship = Some(motion::layer(w, h, move |t, mut shape| {
            // It hovers, and its engine burns.
            let beat = (t * 8.) as usize;
            let up = [0., 1., 2., 1.][(t * 1.2) as usize % 4] * d / 2.;
            let top = h - 8. * k - 7. * d - up;
            for (j, line) in SHIP.iter().enumerate() {
                for (i, mark) in line.chars().enumerate() {
                    let c = match mark {
                        'W' => 0xFFF1E8,
                        'B' => 0x29ADFF,
                        'Y' => 0xFFA300,
                        'R' => 0xFF004D,
                        'O' if beat.is_multiple_of(2) => 0xFFEC27,
                        'O' => 0xFFA300,
                        _ => continue,
                    };
                    let (x, y) = (left + i as f32 * d, top + j as f32 * d);
                    shape = shape.fill(quad(x, y, d + 0.3, d + 0.3), hex(c));
                }
            }
            if up > 0. {
                let flame = quad(left + 3. * d, top + 7. * d, 2. * d, up.min(d));
                shape = shape.fill(
                    flame,
                    hex(if beat.is_multiple_of(2) {
                        0xFFA300
                    } else {
                        0xFF004D
                    }),
                );
            }
            shape
        }))
    }
    let all = base
        .fill(hex(0x17123A))
        .child(sky)
        .child(layer(shape, w, h));
    match ship {
        Some(ship) => all.child(ship),
        None => all,
    }
}

/// Letters of five by seven dots, as columns with the top dot first.
fn glyph(mark: char) -> Option<[u8; 5]> {
    Some(match mark {
        ' ' => [0; 5],
        '0' => [0x3E, 0x41, 0x41, 0x41, 0x3E],
        '1' => [0, 0x42, 0x7F, 0x40, 0],
        '2' => [0x42, 0x61, 0x51, 0x49, 0x46],
        '3' => [0x21, 0x41, 0x45, 0x4B, 0x31],
        '4' => [0x18, 0x14, 0x12, 0x7F, 0x10],
        '5' => [0x27, 0x45, 0x45, 0x45, 0x39],
        '6' => [0x3C, 0x4A, 0x49, 0x49, 0x30],
        '7' => [0x01, 0x71, 0x09, 0x05, 0x03],
        '8' => [0x36, 0x49, 0x49, 0x49, 0x36],
        '9' => [0x06, 0x49, 0x49, 0x29, 0x1E],
        ':' => [0, 0x36, 0x36, 0, 0],
        '.' => [0, 0x60, 0x60, 0, 0],
        '%' => [0x23, 0x13, 0x08, 0x64, 0x62],
        '/' => [0x20, 0x10, 0x08, 0x04, 0x02],
        '-' | '—' | '–' => [0x08; 5],
        '°' => [0, 0x06, 0x09, 0x09, 0x06],
        'A' => [0x7E, 0x11, 0x11, 0x11, 0x7E],
        'B' => [0x7F, 0x49, 0x49, 0x49, 0x36],
        'C' => [0x3E, 0x41, 0x41, 0x41, 0x22],
        'D' => [0x7F, 0x41, 0x41, 0x22, 0x1C],
        'E' => [0x7F, 0x49, 0x49, 0x49, 0x41],
        'F' => [0x7F, 0x09, 0x09, 0x09, 0x01],
        'G' => [0x3E, 0x41, 0x49, 0x49, 0x7A],
        'H' => [0x7F, 0x08, 0x08, 0x08, 0x7F],
        'I' => [0, 0x41, 0x7F, 0x41, 0],
        'J' => [0x20, 0x40, 0x41, 0x3F, 0x01],
        'K' => [0x7F, 0x08, 0x14, 0x22, 0x41],
        'L' => [0x7F, 0x40, 0x40, 0x40, 0x40],
        'M' => [0x7F, 0x02, 0x0C, 0x02, 0x7F],
        'N' => [0x7F, 0x04, 0x08, 0x10, 0x7F],
        'O' => [0x3E, 0x41, 0x41, 0x41, 0x3E],
        'P' => [0x7F, 0x09, 0x09, 0x09, 0x06],
        'Q' => [0x3E, 0x41, 0x51, 0x21, 0x5E],
        'R' => [0x7F, 0x09, 0x19, 0x29, 0x46],
        'S' => [0x46, 0x49, 0x49, 0x49, 0x31],
        'T' => [0x01, 0x01, 0x7F, 0x01, 0x01],
        'U' => [0x3F, 0x40, 0x40, 0x40, 0x3F],
        'V' => [0x1F, 0x20, 0x40, 0x20, 0x1F],
        'W' => [0x3F, 0x40, 0x38, 0x40, 0x3F],
        'X' => [0x63, 0x14, 0x08, 0x14, 0x63],
        'Y' => [0x07, 0x08, 0x70, 0x08, 0x07],
        'Æ' => [0x7E, 0x09, 0x7F, 0x49, 0x41],
        'Ø' => [0x5C, 0x32, 0x2A, 0x26, 0x1D],
        'Å' => [0x78, 0x14, 0x15, 0x14, 0x78],
        'Z' => [0x61, 0x51, 0x49, 0x45, 0x43],
        _ => return None,
    })
}

/// `words` in dots, at most `room` wide and `high` high. Nothing if a letter has no dots.
fn dots(words: &str, room: f32, high: f32, c: Color) -> Option<El> {
    let marks: Vec<[u8; 5]> = words
        .to_uppercase()
        .chars()
        .map(glyph)
        .collect::<Option<_>>()?;
    let wide = (marks.len() * 6).max(2) as f32 - 1.;
    let d = (room / wide).min(high / 7.);
    let mut shape = Shape::new();
    for (i, mark) in marks.iter().enumerate() {
        for (x, column) in mark.iter().enumerate() {
            // Dots below each other are one piece, so no seams show.
            let mut y = 0;
            while y < 7 {
                let from = y;
                while y < 7 && column & (1 << y) != 0 {
                    y += 1
                }
                if y > from {
                    let left = (i * 6 + x) as f32 * d;
                    shape = shape.fill(
                        quad(left, from as f32 * d, d * 1.03, (y - from) as f32 * d),
                        c,
                    );
                }
                y += 1
            }
        }
    }
    Some(canvas(shape).size(wide * d, 7. * d).label(words.to_owned()))
}

/// A row of blocks that light up.
fn blocks(v: Values, i: usize, r: &Reading, w: f32, h: f32) -> El {
    let room = w * 0.86;
    let palette = [0x00E436, 0x29ADFF, 0xFFA300, 0xFF77A8].map(hex);
    let c = own(r, i == 0, palette[i % 4]);
    let high = (h * 0.24).min(room * 0.11);
    let value = format!("{}{}", r.digits, r.unit);
    let [number, _, name] = studio::gauge_text();
    // Chosen sizes and weights need the real font.
    let own_font = number != Default::default() || name != Default::default();
    let number = dots(&value, room * 0.42, high, r.number.unwrap_or(c))
        .filter(|_| !own_font)
        .unwrap_or_else(|| r.number(v, high * 1.25, 700., room * 0.45));
    let title = dots(
        &r.name,
        room * 0.52,
        high * 0.72,
        studio::foreground(ink(0.99)),
    )
    .filter(|_| !own_font)
    .unwrap_or_else(|| r.caption(high * 0.9, room * 0.5));
    let mut all = col().w(room).gap(high * 0.5).child(
        row()
            .w(room)
            .items_end()
            .justify_between()
            .child(title)
            .child(number),
    );
    if let Some(part) = &r.part {
        let tall = high * 0.95 * line_scale().min(1.4);
        let guides = r.guides.clone();
        all = all.child(part.shape(room, tall, move |v, shape| {
            segments(shape, room, 0., tall, v[0], c, &guides)
        }))
    }
    all
}

fn segments(
    mut shape: Shape,
    w: f32,
    y: f32,
    h: f32,
    part: f32,
    c: Color,
    guides: &[(f32, Color)],
) -> Shape {
    let n = ((w / (h * 1.05)).round() as usize).clamp(6, 24);
    let step = w / n as f32;
    let lit = (part * n as f32).round() as usize;
    for j in 0..n {
        let guide = guides
            .iter()
            .find(|g| ((g.0 * n as f32) as usize).min(n - 1) == j);
        let on = j < lit;
        shape = shape.fill(
            quad(j as f32 * step, y, step * 0.76, h),
            if on { c } else { hex(0x3A3560) },
        );
        if let Some(&(_, c)) = guide {
            shape = shape.fill(
                quad(j as f32 * step, y + h * 0.75, step * 0.76, h * 0.25),
                c,
            )
        }
    }
    shape
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_date_can_be_written_in_dots() {
        let first = chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        for day in 0..366 {
            let date = first + chrono::Days::new(day);
            let words = date.format("%A %-d %B  %d / %m / %Y PM").to_string();
            assert!(dots(&words, 100., 10., hex(0)).is_some(), "{words}");
        }
        assert!(dots("▲ CPU", 100., 10., hex(0)).is_none());
    }
}
