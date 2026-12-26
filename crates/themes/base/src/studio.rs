use super::*;
use rune::Family;
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Look {
    pub targets: [thresholds::Target; devices::MAX_SENSORS],
    pub hidden_arrows: u8,
    pub guides: u8,
    pub family: Option<Family>,
    pub accent: Option<[u8; 3]>,
    pub text: Option<[u8; 3]>,
    pub thickness: u8,
    pub marker: u8,
    pub gauge: [GaugeText; 3],
}

impl Look {
    pub fn show_guides(self, slot: usize) -> bool {
        self.guides & (1 << slot) != 0
    }

    pub fn show_arrows(self, slot: usize) -> bool {
        self.hidden_arrows & (1 << slot) == 0
    }

    pub fn name(self) -> &'static str {
        match self.family {
            Some(Family::Named(name)) => name,
            _ => "",
        }
    }

    pub fn encode(self, out: &mut Vec<u8>) {
        let name = self.name().as_bytes();
        out.extend((name.len() as u16).to_le_bytes());
        out.extend(name);
        // Each sensor uses two bits. No valid target uses 0b11, so 0xff marks extended settings.
        let targets = self
            .targets
            .iter()
            .enumerate()
            .fold(0u8, |bits, (slot, t)| bits | ((*t as u8) << (2 * slot)));
        // Four sensor slots per widget, one nibble per option.
        let options = self.hidden_arrows | (self.guides << 4);
        let extended = options != 0;
        let typography = self.gauge != [GaugeText::default(); 3];
        out.push(
            (((extended || targets != 0) as u8) << 7)
                | ((typography as u8) << 6)
                | self.thickness
                | ((self.accent.is_some() as u8) << 2)
                | ((self.text.is_some() as u8) << 3)
                | (self.marker << 4),
        );
        if extended {
            out.extend([0xff, targets, options]);
        } else if targets != 0 {
            out.push(targets)
        }
        out.extend(self.accent.into_iter().flatten());
        out.extend(self.text.into_iter().flatten());
        if typography {
            for t in self.gauge {
                out.extend([t.size, t.weight]);
            }
        }
    }

    pub fn decode(data: &mut impl Iterator<Item = u8>) -> Option<Self> {
        let len = u16::from_le_bytes([data.next()?, data.next()?]) as usize;
        let name = data.take(len).collect::<Vec<_>>();
        let name = resolve(std::str::from_utf8(&name).ok()?);
        let flags = data.next()?;
        let bits = if flags & 128 != 0 { data.next()? } else { 0 };
        let (bits, options) = if bits == 0xff {
            (data.next()?, data.next()?)
        } else {
            (bits, 0)
        };
        let targets = std::array::from_fn(|slot| {
            thresholds::Target::from_index(((bits >> (slot * 2)) & 3) as usize)
        });
        let mut color = |bit| {
            if flags & bit != 0 {
                Some(Some([data.next()?, data.next()?, data.next()?]))
            } else {
                Some(None)
            }
        };
        let accent = color(4u8)?;
        let text = color(8u8)?;
        let mut gauge = [GaugeText::default(); 3];
        if flags & 64 != 0 {
            for t in &mut gauge {
                t.size = data.next()?;
                t.weight = data.next()?;
                if !SIZES.contains(&t.size) || t.weight as usize >= WEIGHTS.len() {
                    return None;
                }
            }
        }
        Some(Self {
            targets,
            hidden_arrows: options & 15,
            guides: options >> 4,
            gauge,
            family: (!name.is_empty()).then(|| Family::intern(&name)),
            accent,
            text,
            thickness: flags & 3,
            marker: ((flags >> 4) & 3).min(2),
        })
    }
}

thread_local! { pub static LOCAL:Cell<Look>=Cell::new(Look::default()); }

pub fn local_accent() -> Option<Color> {
    LOCAL
        .get()
        .accent
        .map(|rgb| rune_kit::Hsv::from_srgb8(rgb).to_color())
        .filter(|c| themes::shows(*c))
}

pub fn foreground(c: Color) -> Color {
    if let Some(rgb) = LOCAL.get().text
        && themes::shows(rune_kit::Hsv::from_srgb8(rgb).to_color())
    {
        let [l, a, b, alpha] = c.to_oklab();
        if themes::is_text(c) == Some(true) {
            return rune_kit::Hsv::from_srgb8(rgb).to_color();
        }
        if l >= 0.72 && a.abs() + b.abs() < 0.025 {
            return rune_kit::Hsv::from_srgb8(rgb).to_color().alpha(alpha * l);
        }
    }
    c
}

pub fn show_guides(slot: usize) -> bool {
    LOCAL.get().show_guides(slot)
}

pub fn show_arrows(slot: usize) -> bool {
    LOCAL.get().show_arrows(slot)
}

pub fn threshold_target(slot: usize) -> thresholds::Target {
    LOCAL.get().targets[slot]
}

pub fn thickness() -> usize {
    LOCAL.get().thickness as usize
}

pub const SIZES: [u8; 11] = [60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160];
pub const WEIGHTS: [&str; 8] = [
    id!("common-theme"),
    id!("style-weight-light"),
    id!("style-weight-regular"),
    id!("style-weight-medium"),
    id!("style-weight-semibold"),
    id!("style-weight-bold"),
    id!("style-weight-extra-bold"),
    id!("style-weight-black"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GaugeText {
    pub size: u8,
    pub weight: u8,
}

impl Default for GaugeText {
    fn default() -> Self {
        Self {
            size: 100,
            weight: 0,
        }
    }
}

impl GaugeText {
    pub fn scaled(self, base: f32) -> f32 {
        base * self.size as f32 / 100.
    }

    pub fn font(self, size: f32) -> TextStyle {
        if self.weight == 0 {
            return font(size, 600.);
        }
        TextStyle::new(size, 200. + 100. * self.weight as f32)
            .features("'tnum' 1")
            .family(TYPE.get().0)
    }
}

pub fn gauge_text() -> [GaugeText; 3] {
    LOCAL.get().gauge
}

pub const VIOLET: usize = 7;

pub fn accent(i: usize) -> Color {
    if i == VIOLET {
        oklcha(0.638, 0.210, 280., 1.)
    } else {
        oklcha(0.79, 0.154, HUES[i], 1.)
    }
}

thread_local! {
    pub static TYPE:Cell<(Family,bool)>=const {Cell::new((Family::Sans,false))};
}

pub fn font(size: f32, weight: f32) -> TextStyle {
    let (family, studio) = TYPE.get();
    let weight = if Some(family) == themes::family() {
        themes::weight(weight)
    } else {
        weight
    };
    let weight = if studio {
        (weight - 125.).max(380.)
    } else {
        weight
    };
    let style = TextStyle::new(size, weight)
        .features("'tnum' 1")
        .family(family);
    if Some(family) == themes::family() && themes::slanted() {
        style.italic()
    } else {
        style
    }
}

pub const FILE: &str = "widget-font.txt";

pub fn resolve(name: &str) -> String {
    if name.is_empty() {
        return String::new();
    }
    rune_text::installed_families()
        .iter()
        .find(|f| f.name() == name)
        .map_or_else(String::new, |f| f.name().to_owned())
}

pub fn load(profile: u64) -> String {
    if !profiles::stored() {
        return String::new();
    }
    resolve(&fs::read_to_string(profiles::file(profile, FILE)).unwrap_or_default())
}

pub fn path(samples: &[f32], w: f32, h: f32, min: f32, max: f32) -> Vec<[f32; 2]> {
    let n = samples.len();
    let dx = w / (n - 1).max(1) as f32;
    let y = |v: f32| {
        if max <= min {
            h * 0.5
        } else {
            h * (0.90 - 0.8 * ((v - min) / (max - min)).clamp(0., 1.))
        }
    };
    let mut out = vec![];
    for (i, pair) in samples.windows(2).enumerate() {
        let a = y(pair[0]);
        let b = y(pair[1]);
        // Horizontal tangents prevent overshoot at local extrema.
        for j in 0..10 {
            let t = j as f32 / 10.;
            out.push([(i as f32 + t) * dx, a + (b - a) * t * t * (3. - 2. * t)]);
        }
    }
    if let Some(&v) = samples.last() {
        out.push([w, y(v)])
    }
    out
}

#[cfg(test)]
mod tests {

    #[test]
    fn bounded_sparks() {
        for values in [&[1.][..], &[3., 3.], &[0., 100., 1., 15.]] {
            let points = super::path(values, 200., 100., 0., 100.);
            assert!(
                points
                    .iter()
                    .all(|[x, y]| (0.0..=200.).contains(x) && (0.0..=100.).contains(y))
            );
            assert_eq!(points.last().unwrap()[0], 200.);
        }
    }
}
