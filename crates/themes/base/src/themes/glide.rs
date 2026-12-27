//! Values that glide from old to new. Only what shows them is drawn again on the way, so the
//! widgets around it cost nothing.
use super::*;
use motion::BEATS;
use rune::{Live, canvas_with_live};
use std::sync::Arc;
use std::time::Duration;

type Place = Box<dyn Fn(&[f32]) -> [f32; 4]>;

/// Values on their way. A gap has no value and jumps.
#[derive(Clone)]
pub struct Glide {
    pub from: Arc<[Option<f32>]>,
    pub to: Arc<[Option<f32>]>,
    pub start: Instant,
    pub span: Duration,
}

impl From<f32> for Glide {
    fn from(v: f32) -> Self {
        Self::rest(&[Some(v)])
    }
}

fn plain(list: &[Option<f32>]) -> Vec<f32> {
    list.iter().map(|v| v.unwrap_or_default()).collect()
}

impl Glide {
    /// Values that stay where they are.
    pub fn rest(values: &[Option<f32>]) -> Self {
        let to: Arc<[Option<f32>]> = values.into();
        Self {
            from: to.clone(),
            to,
            start: Instant::now(),
            span: Duration::ZERO,
        }
    }

    /// Some of the values.
    pub fn part(&self, places: std::ops::Range<usize>) -> Self {
        Self {
            from: self.from[places.clone()].into(),
            to: self.to[places].into(),
            ..*self
        }
    }

    /// How far it has come, from 0 to 1.
    fn way(&self, now: Instant) -> f32 {
        if self.span.is_zero() {
            return 1.;
        }
        let t = now.saturating_duration_since(self.start).as_secs_f32() / self.span.as_secs_f32();
        let t = t.min(1.);
        t * t * (3. - 2. * t)
    }

    pub fn at(&self, now: Instant) -> Vec<Option<f32>> {
        let way = self.way(now);
        let between = |(&a, &b): (&Option<f32>, &Option<f32>)| match (a, b) {
            (Some(a), Some(b)) if way < 1. => Some(a + (b - a) * way),
            _ => b,
        };
        self.from.iter().zip(&*self.to).map(between).collect()
    }

    fn values(&self) -> Vec<f32> {
        plain(&self.at(Instant::now()))
    }

    /// The first value, where it is now.
    pub fn value(&self) -> f32 {
        self.values().first().copied().unwrap_or_default()
    }

    /// The first value, where it will rest.
    pub fn end(&self) -> f32 {
        self.to.first().copied().flatten().unwrap_or_default()
    }

    pub fn going(&self) -> bool {
        self.from != self.to && self.start.elapsed() < self.span
    }

    /// Asks for the next picture until the values have arrived.
    fn keep(&self, beat: &motion::Beat) {
        if self.going() {
            beat.glide()
        }
    }

    /// A drawing of the values. Colours of the theme have to be looked up before.
    pub fn shape(&self, w: f32, h: f32, draw: impl Fn(&[f32], Shape) -> Shape + 'static) -> El {
        let me = self.clone();
        self.drawn(w, h, move |shape| draw(&me.values(), shape))
    }

    /// The same for values with gaps.
    pub fn gaps(
        &self,
        w: f32,
        h: f32,
        draw: impl Fn(&[Option<f32>], Shape) -> Shape + 'static,
    ) -> El {
        let me = self.clone();
        self.drawn(w, h, move |shape| draw(&me.at(Instant::now()), shape))
    }

    fn drawn(&self, w: f32, h: f32, draw: impl Fn(Shape) -> Shape + 'static) -> El {
        if !self.going() {
            return canvas(draw(Shape::new())).size(w, h);
        }
        let me = self.clone();
        let beat = &BEATS[motion::here()];
        beat.glide();
        canvas_with_live(&beat.glides, move |_, _, shape| {
            // First, so that the last picture is drawn after the values have arrived.
            me.keep(beat);
            draw(shape)
        })
        .size(w, h)
    }

    /// A [`motion::layer`] that also gets the first value.
    pub fn layer(&self, w: f32, h: f32, draw: impl Fn(f64, f32, Shape) -> Shape + 'static) -> El {
        if motion::on() {
            let me = self.clone();
            motion::layer(w, h, move |t, shape| draw(t, me.value(), shape))
        } else {
            self.shape(w, h, move |v, shape| draw(0., v[0], shape))
                .absolute(0., 0.)
        }
    }

    /// Puts `el` at x, y, width and height in its parent.
    pub fn rect(&self, el: El, place: impl Fn(&[f32]) -> [f32; 4] + 'static) -> El {
        self.dressed(el, Some(Box::new(place)), None)
    }

    /// Fills `el`. The colour goes straight from the first to the last.
    pub fn fill(&self, el: El, paint: &dyn Fn(&[f32]) -> Color) -> El {
        self.dressed(el, None, Some(paint))
    }

    /// Places and fills `el`.
    pub fn dot(
        &self,
        el: El,
        place: impl Fn(&[f32]) -> [f32; 4] + 'static,
        paint: &dyn Fn(&[f32]) -> Color,
    ) -> El {
        self.dressed(el, Some(Box::new(place)), Some(paint))
    }

    fn dressed(
        &self,
        mut el: El,
        place: Option<Place>,
        paint: Option<&dyn Fn(&[f32]) -> Color>,
    ) -> El {
        let to = plain(&self.to);
        if let Some(place) = &place {
            let [x, y, w, h] = place(&to);
            el = el.absolute(x, y).size(w, h)
        }
        if let Some(paint) = paint {
            el = el.fill(paint(&to))
        }
        if !self.going() {
            return el;
        }
        // What has no size is not drawn, and could not grow by itself on the way.
        let seen = |[x, y, w, h]: [f32; 4]| [x, y, w.max(0.1), h.max(0.1)];
        let place = place.map(|place| (Live::new(seen(place(&self.values()))), place));
        let paint = paint.map(|paint| {
            let (a, b) = (paint(&plain(&self.from)), paint(&to));
            (Live::new(mix(a, b, self.way(Instant::now()))), a, b)
        });
        if let Some((live, _)) = &place {
            el = el.live_rect(live)
        }
        if let Some((live, ..)) = &paint {
            el = el.live_fill(live)
        }
        let me = self.clone();
        let beat = &BEATS[motion::here()];
        beat.glide();
        el.shape_with_live(&beat.glides, move |_, _, shape| {
            me.keep(beat);
            if let Some((live, place)) = &place {
                let going = me.going();
                let to = place(&me.values());
                live.set(if going { seen(to) } else { to });
            }
            if let Some((live, a, b)) = &paint {
                live.set(mix(*a, *b, me.way(Instant::now())));
            }
            shape
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_arrive_and_gaps_jump() {
        let start = Instant::now();
        let glide = Glide {
            from: [Some(0.), None, Some(4.)].into(),
            to: [Some(100.), Some(2.), None].into(),
            start,
            span: Duration::from_millis(300),
        };
        let at = |ms| glide.at(start + Duration::from_millis(ms));
        assert_eq!(at(0), [Some(0.), Some(2.), None]);
        assert_eq!(at(150)[0].map(f32::round), Some(50.));
        assert_eq!(at(300), *glide.to);
        assert_eq!(at(900), *glide.to);
        assert!(!Glide::from(3.).going());
        assert_eq!(glide.part(1..2).end(), 2.);
    }
}
