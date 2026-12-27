//! What the widgets show until the console told them the rest.
use super::parts::*;
use super::*;

impl View<'_> {
    /// Draws the shapes of what is on its way. Without a connection nothing is, so they rest.
    pub fn wait(&self, p: &mut Pen, draw: impl FnOnce(&mut Pen)) {
        p.waiting(self.t.ready() && !self.still, draw)
    }

    /// A list from `top` on.
    pub fn soon_lines(&self, p: &mut Pen, top: f32) {
        self.wait(p, |p| p.rows(top, &LINES))
    }

    /// The speeds, the graph and the numbers below it.
    pub fn soon_internet(&self, p: &mut Pen) {
        self.wait(p, |p| {
            if p.h < SMALL {
                let (size, top, end) = network::small(p.w, p.h);
                let half = p.w / 2. - 12.;
                p.bar([2., 56., half * 0.8, size * 1.2], size);
                p.bar([p.w - half * 0.8 - 2., 56., half * 0.8, size * 1.2], size);
                p.bone([2., top, p.w - 4., end - top - 8.], 24.);
                if end < p.h {
                    for i in 0..2 {
                        p.bar([4. + i as f32 * p.w / 2., end, p.w / 5., 46.], 40.)
                    }
                }
                return;
            }
            let half = p.w / 2. - 12.;
            p.bar([2., 72., half * 0.85, 110.], 92.);
            p.bar([p.w - half * 0.85 - 2., 72., half * 0.85, 110.], 92.);
            let bottom = p.h - 116.;
            p.bone([2., 204., p.w - 4., bottom - 226.], 24.);
            let w = (p.w - 24.) / 3.;
            for i in 0..3 {
                p.bone([i as f32 * (w + 12.), bottom, w, 116.], 28.)
            }
        })
    }

    /// The picture for guests, and the words beside or below it.
    pub fn soon_guest(&self, p: &mut Pen) {
        self.wait(p, |p| {
            if p.h < SMALL {
                let d = p.w.min(p.h);
                if p.w <= p.h * 1.5 {
                    return p.bone([(p.w - d) / 2., (p.h - d) / 2., d, d], 28.);
                }
                p.bone([0., 0., d, d], 28.);
                let (x, w) = (d + 24., p.w - d - 24.);
                p.bar([x, 4., w * 0.9, 48.], 38.);
                return p.bar([x, 54., w * 0.7, 36.], 26.);
            }
            let bottom = p.h - 116.;
            let d = (bottom - HEAD - 28.).min(p.w - 8.);
            let y = HEAD + (bottom - HEAD - d) / 2. - 4.;
            p.bone([(p.w - d) / 2., y, d, d], 28.);
            p.bar([p.w * 0.25, bottom + 14., p.w * 0.5, 48.], 40.);
            p.bar([p.w * 0.32, bottom + 64., p.w * 0.36, 38.], 27.)
        })
    }

    /// The ports of a switch. Most have eight.
    pub fn soon_ports(&self, p: &mut Pen) {
        self.wait(p, |p| {
            let room = p.h - HEAD;
            let most = ((p.w + 12.) / (76. + 12.)).floor().max(1.) as usize;
            let rows = 8usize.div_ceil(most);
            let across = 8usize.div_ceil(rows);
            let w = (p.w + 12.) / across as f32 - 12.;
            let h = ((room + 12.) / rows as f32 - 12.).clamp(TOUCH / 0.85, 240.);
            let all = (h + 12.) * rows as f32 - 12.;
            let first = ((room - all) / 2.).max(0.);
            for i in 0..8 {
                let x = (i % across) as f32 * (w + 12.);
                let y = HEAD + first + (i / across) as f32 * (h + 12.);
                // Nothing may lie below the widget.
                p.bone([x, y, w, h.min(p.h - y)], 22.)
            }
        })
    }

    /// The door, and who rang.
    pub fn soon_bell(&self, p: &mut Pen) {
        self.wait(p, |p| {
            if p.h < SMALL || p.w < 640. {
                let tall = p.h > p.w;
                let (area, [x, y, w]) = if tall {
                    let area = [0., 0., p.w, p.h - 150.];
                    (area, [4., p.h - 138., p.w - 8.])
                } else {
                    let wide = (p.w * 0.46).min(p.h * 1.4);
                    let words = [wide + 24., 8., p.w - wide - 28.];
                    ([0., 0., wide, p.h], words)
                };
                p.bone(area, 28.);
                p.bar([x, y, w * 0.7, 48.], 36.);
                return p.bar([x, y + 48., w * 0.9, 38.], 27.);
            }
            let side = (p.w * 0.36).clamp(320., 460.);
            p.bone([0., 0., p.w - side - 28., p.h], 32.);
            let mut part = Pen::part(p, side, p.h);
            part.bar([4., 0., side * 0.6, 52.], 36.);
            part.rows(HEAD, &LINES);
            p.add(part.done().absolute((p.w - side) * p.u, 0.))
        })
    }

    pub fn soon_cameras(&self, p: &mut Pen) {
        self.wait(p, |p| {
            let [across, down] = grid(p.w, p.h, 4);
            let w = (p.w + GAP) / across as f32 - GAP;
            let h = (p.h + GAP) / down as f32 - GAP;
            for i in 0..across * down {
                let x = (i % across) as f32 * (w + GAP);
                p.bone([x, (i / across) as f32 * (h + GAP), w, h], 28.)
            }
        })
    }
}
