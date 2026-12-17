use super::*;
impl Plot {
    pub(super) fn source(self) -> bool {
        matches!(self.k, 163..=166 | 184)
    }
    pub(super) fn inlet(self) -> Vec3 {
        self.p - self.side() * 0.85
    }
    pub(super) fn outlets(self) -> [Option<Vec3>; 2] {
        let port = |d: Vec3| Some(self.p + d * size(self.k).z);
        match self.k {
            168 => [port(self.right()), None],
            169 => [port(self.right()), port(-self.right())],
            167 | 170 => [port(self.side()), None],
            _ if self.source() => [port(self.side()), None],
            _ => [None, None],
        }
    }
    pub(super) fn flows_to(self, b: Self) -> bool {
        self.id != b.id
            && b.link()
            && (self.k != 170 || self.open)
            && (b.k != 170 || b.open)
            && self.joins(b)
            && b.p.y <= self.p.y + if self.source() { 0.26 } else { 0.045 }
            && self.p.y - b.p.y < 0.58
    }
    pub(super) fn joins(self, b: Self) -> bool {
        self.outlets().into_iter().flatten().any(|port| {
            flat(port - b.inlet()) < 0.16 && (port - self.p).normalize().dot(b.side()) > 0.98
        })
    }
    fn wants(self) -> (f32, f32) {
        // Preferred soil moisture and overhead shade.
        match self.k {
            152 | 160 => (0.86, 0.48),
            161 | 162 => (0.7, 0.68),
            154 | 155 => (0.68, 0.21),
            156 | 159 => (0.45, 0.02),
            _ => (0.45, 0.12),
        }
    }
    pub(super) fn status(self) -> &'static str {
        if self.growth >= 1. {
            "Harvest"
        } else if self.wet < self.wants().0 - 0.27 {
            "Dry soil"
        } else if self.salt > 0.52 && !matches!(self.k, 156 | 159) {
            "Salt spray"
        } else if self.shade + 0.36 < self.wants().1 {
            "Too bright"
        } else if self.shade > self.wants().1 + 0.35 {
            "Needs sun"
        } else if self.wet > self.wants().0 + 0.38 {
            "Waterlogged"
        } else if self.feed > 0. {
            "Composted"
        } else {
            "Growing"
        }
    }
}
impl Garden {
    // Process rain, evaporation and gravity every simulated second. Snapshot the
    // reservoir debit before distributing it so branches cannot multiply water.
    fn irrigate(&mut self, rain: f32) {
        for b in &mut self.beds {
            if b.source() {
                let intake = if b.k == 164 { 0.062 } else { 0.024 };
                b.wet = (b.wet + intake * rain - 0.00017).clamp(0., 1.)
            } else if b.link() {
                b.wet = (b.wet - 0.052).max(0.)
            }
        }
        for from in 0..self.beds.len() {
            let b = self.beds[from];
            if !b.source() || b.wet <= 0. {
                continue;
            }
            let mut found = Vec::new();
            let mut reached = [false; 160];
            let mut stack = vec![from];
            reached[from] = true;
            while let Some(j) = stack.pop() {
                let here = self.beds[j];
                for (i, next) in self.beds.iter().enumerate() {
                    if !reached[i] && here.flows_to(*next) {
                        stack.push(i);
                        reached[i] = true;
                    }
                }
            }
            for (i, bed) in self.beds.iter().enumerate() {
                if !bed.crop() || bed.wet >= bed.wants().0 + 0.07 {
                    continue;
                }
                let mut fed = b.k == 184 && b.p.distance(bed.p) < 1.95;
                for (j, q) in self.beds.iter().enumerate() {
                    if reached[j]
                        && q.k == 171
                        && q.p.distance(bed.p) <= 2.12
                        && bed.p.y <= q.p.y + 0.2
                    {
                        fed = true;
                        break;
                    }
                }
                if fed {
                    found.push(i)
                }
            }
            if found.is_empty() {
                continue;
            }
            let flow = b.wet.min(0.0045 * found.len() as f32).min(0.015);
            self.beds[from].wet = (b.wet - flow).max(0.);
            let share = flow / found.len() as f32;
            for i in found {
                self.beds[i].wet += share
            }
            for (j, q) in self.beds.iter_mut().enumerate() {
                if reached[j] && j != from {
                    q.wet = 1.
                }
            }
        }
    }
    fn grow(&mut self, rain: f32, hour: f32) {
        self.irrigate(rain);
        let sun = ((hour - 6.) * std::f32::consts::PI / 12.).sin().max(0.);
        for i in 0..self.beds.len() {
            let mut b = self.beds[i];
            if !b.crop() {
                continue;
            }
            let mut shade = 0.0_f32;
            let mut shelter = 1.;
            let mut stakes = 1.;
            for q in &self.beds {
                if b.id == q.id {
                    continue;
                }
                let dist = b.p.distance(q.p);
                if dist > 2.5 {
                    continue;
                }
                match q.k {
                    178 if dist < 0.8 => {
                        shelter = 0.20;
                        shade = shade.max(0.29)
                    }
                    179 if dist < 0.9 => shade = shade.max(0.72),
                    176 | 180 | 181 if dist < 2.05 => shelter = 0.28,
                    154..=156 if dist < 2.25 => shade = shade.max(0.55 * q.growth),
                    182 if matches!(b.k, 151 | 153 | 158) && dist < 1.92 => stakes = 1.24,
                    _ => {}
                }
            }
            b.shade = shade;
            let salt = if matches!(b.k, 156 | 159) {
                0.
            } else {
                b.salt * shelter
            };
            let (goal, like) = b.wants();
            let evap = (0.0008 + 0.0014 * sun) * (1. - 0.5 * shade) * (1. - 0.43 * b.feed);
            b.wet = (b.wet + rain * 0.011 * (1. - 0.6 * shade) - evap).clamp(0., 1.);
            let water = 1. - (b.wet - goal).abs().min(0.66) * 1.34;
            let stress = (1. - water) * 0.88 + salt * 0.56 + (like - shade).abs() * 0.66;
            let target = (1.08 - stress + b.feed * 0.23).clamp(0.09, 1.);
            b.health += (target - b.health) * 0.042;
            let dayspeed = if matches!(b.k, 154..=156) {
                214.
            } else if matches!(b.k, 152 | 153 | 160) {
                124.
            } else {
                94.
            };
            let light = 0.56 + sun * 0.54;
            b.growth = (b.growth
                + light * stakes * (0.32 + 0.68 * b.health) * (1. + 0.48 * b.feed) / dayspeed)
                .min(1.);
            b.feed = (b.feed - 0.0035).max(0.);
            self.beds[i] = b;
        }
    }
    pub fn advance(&mut self, dt: f32, rain: f32, hour: f32) {
        self.advance_scaled(dt, rain, hour, 50.)
    }
    pub fn advance_scaled(&mut self, dt: f32, rain: f32, hour: f32, hour_len: f32) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        self.fraction += dt.min(10800.) as f64;
        let whole = self.fraction.floor() as usize;
        if whole == 0 {
            return;
        }
        self.fraction -= whole as f64;
        self.elapsed = self.elapsed.saturating_add(whole as u64);
        if self.beds.is_empty() {
            return;
        }
        for t in 1..=whole {
            self.grow(
                rain.clamp(0., 1.),
                (hour - ((whole - t) as f32 + self.fraction as f32) / hour_len.max(1.))
                    .rem_euclid(24.),
            );
        }
        self.targets()
    }
}
