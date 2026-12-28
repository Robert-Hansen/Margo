//! The computer, the router, the provider and the server, with the time that each takes.
use super::*;

const COUNT: usize = STOPS + 1;
/// Below this height each has its words beside it.
const TALL: f32 = 190.;

struct Stop {
    icon: &'static str,
    name: String,
    about: String,
    bad: bool,
}

impl View<'_> {
    /// How long a stop took, or why nobody knows.
    fn took(&self, stop: usize) -> String {
        let part = &self.parts[stop];
        match part.took {
            _ if !self.state.way().asked[stop] => t!("lag-hidden").into(),
            Some(_) if part.gone => t!("lag-gone").into(),
            Some(took) => time(took),
            None => t!("lag-mute").into(),
        }
    }

    fn stops(&self) -> [Stop; COUNT] {
        let way = self.state.way();
        let verdict = self.state.verdict();
        let link = match way.link {
            Some(Link::Wifi) => t!("lag-wifi"),
            Some(Link::Cable) => t!("lag-cable"),
            Some(Link::Unknown) => "",
            None if verdict == Verdict::Helpless => t!("lag-hidden"),
            None => t!("lag-offline"),
        };
        let named = !self.state.kept().server.is_empty();
        let stop = |icon, name: String, about: String, bad| Stop {
            icon,
            name,
            about,
            bad,
        };
        let outside = matches!(verdict, Verdict::Outside(_));
        [
            stop(
                "monitor",
                t!("lag-computer").into(),
                link.into(),
                verdict == Verdict::Offline,
            ),
            stop(
                "router",
                t!("lag-router").into(),
                self.took(ROUTER),
                matches!(verdict, Verdict::Home(_)),
            ),
            stop(
                if way.vpn { "lock" } else { "switch" },
                if way.vpn {
                    t!("lag-vpn-name").into()
                } else {
                    t!("lag-provider-name").into()
                },
                self.took(MIDDLE),
                outside || matches!(verdict, Verdict::Middle(_)),
            ),
            stop(
                if named { "server" } else { "globe" },
                self.server(),
                self.took(SERVER),
                outside
                    || matches!(
                        verdict,
                        Verdict::Server(_) | Verdict::Silent | Verdict::Unknown
                    ),
            ),
        ]
    }

    pub fn way(&self, p: &mut Pen, [x, y, w, h]: [f32; 4]) {
        let each = w / COUNT as f32;
        let words = 34. + 34.;
        let tall = h >= TALL;
        let d = if tall {
            (h - words - 12.).min(each * 0.62).clamp(60., 128.)
        } else {
            (h - words - 4.).clamp(36., 60.)
        };
        // In the middle of the room, and not far apart from its words.
        let top = y + ((h - d - words - 12.) / 2.).max(0.);
        let middle = top + d / 2.;
        let stops = self.stops();
        let center = |i: usize| x + (i as f32 + 0.5) * each;
        for i in 1..COUNT {
            let (from, to) = (center(i - 1) + d / 2. + 8., center(i) - d / 2. - 8.);
            let color = if stops[i].bad { red() } else { ink(0.55) };
            p.fill([from, middle - 3., to - from, 6.], 3., color)
        }
        for (i, stop) in stops.iter().enumerate() {
            let left = center(i) - d / 2.;
            let fill = if stop.bad { red() } else { ink(0.32) };
            let color = if stop.bad { pen::over(fill) } else { ink(1.) };
            let icon = d * 0.5;
            p.fill([left, top, d, d], d / 2., fill);
            let inset = (d - icon) / 2.;
            p.symbol([left + inset, top + inset], icon, stop.icon, color);
            let area = [center(i) - each / 2. + 6., top + d + 8., each - 12., 34.];
            // A long address stands in the words already.
            let size = fits(&stop.name, 27., area[2], 1, p.u);
            let long = i == COUNT - 1 && pen::width(&stop.name, size * p.u) > area[2] * p.u;
            let name = if long {
                t!("lag-setting-server")
            } else {
                &stop.name
            };
            p.middle(area, name, 27., ink(1.));
            let [ax, ay, aw, ah] = area;
            p.middle([ax, ay + 34., aw, ah], &stop.about, 27., dim())
        }
    }
}
