//! Optional time trials on the two-way cutter route. Both ends are
//! determined by the island survey. Neither the boat nor the player warps.
use super::*;

#[derive(Default, Clone, Copy)]
pub(super) struct Logbook {
    from_far: bool,
    seconds: f32,
    best: [f32; 2],
    arrivals: u32,
    heaviest: u32,
}
impl Logbook {
    pub(super) fn encode(self) -> Value {
        json!([
            self.from_far,
            self.seconds,
            self.best,
            self.arrivals,
            self.heaviest
        ])
    }
    pub(super) fn decode(v: &Value) -> Self {
        let Ok((from_far, seconds, best, arrivals, heaviest)) =
            serde_json::from_value::<(bool, f32, [f32; 2], u32, u32)>(v.clone())
        else {
            return Self::default();
        };
        if [seconds, best[0], best[1]]
            .iter()
            .any(|s| !s.is_finite() || *s < 0.)
        {
            return Self::default();
        }
        Self {
            from_far,
            seconds,
            best,
            arrivals,
            heaviest,
        }
    }
    fn clock(seconds: f32) -> String {
        if seconds <= 0. {
            return "—".into();
        }
        let tenths = (seconds * 10.).round() as u32;
        format!("{}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10)
    }
    fn summary(self) -> String {
        if self.arrivals == 0 {
            return "Sail between the marks to record your crossing time.".into();
        }
        format!(
            "Trips {}    Out {}    Back {}    Best load {}",
            self.arrivals,
            Self::clock(self.best[0]),
            Self::clock(self.best[1]),
            self.heaviest
        )
    }
    fn advance(&mut self, from: f32, to: f32, dt: f32, load: u32) -> Option<String> {
        let (start, finish) = if self.from_far {
            (to, from)
        } else {
            (from, to)
        };
        if start <= 9. {
            self.seconds = 0.;
            return None;
        }
        self.seconds += dt;
        if finish > 9. {
            return None;
        }
        let side = self.from_far as usize;
        let record = self.best[side] == 0. || self.seconds < self.best[side];
        if record {
            self.best[side] = self.seconds;
        }
        self.heaviest = self.heaviest.max(load);
        self.arrivals = self.arrivals.saturating_add(1);
        self.from_far = !self.from_far;
        let elapsed = Self::clock(self.seconds);
        self.seconds = 0.;
        let end = if self.from_far {
            "Far shore"
        } else {
            "Launch point"
        };
        let mark = if record { "    Personal best" } else { "" };
        Some(format!(
            "{end}    {elapsed}    Cargo {load}{mark}    /    Slow down to anchor"
        ))
    }
}
impl Sea {
    pub(in crate::island::pilot) fn log_summary(&self) -> String {
        self.log.summary()
    }
    pub(super) fn check_crossing(&mut self, b: voyage::Boat, dt: f32) -> Option<String> {
        if self.trial != Some(b.id) {
            return None;
        }
        let distance = |p: Vec3| (p - b.p).with_y(0.).length();
        let from = distance(self.origin?);
        let to = distance(self.outbound?);
        self.log.advance(from, to, dt, b.load())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn best_leg_survives_reload_and_lingering_in_port_is_not_a_crossing() {
        let mut l = Logbook::default();
        for _ in 0..8 {
            assert!(l.advance(1., 105., 0.5, 2).is_none());
        }
        assert!(l.advance(35., 71., 0.5, 2).is_none());
        let mut l: Logbook = Logbook::decode(&l.encode());
        assert!(l.advance(100., 6., 0.5, 2).is_some());
        assert!(l.advance(105., 1., 0.5, 2).is_none());
        assert!(l.advance(43., 63., 2., 54).is_none());
        assert!(l.advance(1., 105., 0.5, 54).is_some());
        assert_eq!(l.best, [1., 2.5]);
        assert_eq!(l.arrivals, 2);
        assert_eq!(l.heaviest, 54);
    }
}
