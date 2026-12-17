use super::*;

// A chain of overlapping spheres below the chine covers forward/reverse
// movement and the sweep of the stern. The float on the canoe sits higher.
fn hull_clear(b: Boat, draft: f32, surface: f32, clear: impl Fn(Vec3, f32) -> bool) -> bool {
    if b.p.abs().max_element() > world::bound() - b.length() {
        return false;
    }
    let f = b.forward();
    let r = rig(b.k);
    let radius = r.beam * 0.45;
    let probe = |q: Vec3, rad: f32, d: f32| clear(q.with_y(surface + rad - d), rad);
    for u in [-0.435f32, -0.29, -0.145, 0., 0.145, 0.29, 0.435] {
        let rad = radius * (1. - 0.38 * (u / 0.435).powi(4));
        let q = b.p + f * (r.length * u);
        if !probe(q, rad, draft * (1. - 0.26 * (u / 0.435).powi(4))) {
            return false;
        }
    }
    if b.k == 261 {
        for u in [-1., 0., 1.] {
            if !probe(b.p + f * u - b.right() * 1.23, 0.19, 0.11) {
                return false;
            }
        }
    }
    true
}

pub(super) fn navigable(b: Boat, draft: f32, surface: f32) -> bool {
    hull_clear(b, draft, surface, |hull, rad| {
        !harbor::solid(hull.with_y(b.p.y), rad)
            && terrain::sphere_clear(hull, rad)
            && clearance::swimmable(hull, rad)
            && routes::room(hull, rad)
    })
}

// The street survey runs before the vegetation and player structures load.
// Use the passage review's loaded hull at low tide against terrain alone.
pub(in crate::island) fn landing_clear(p: Vec3, axis: Vec3) -> bool {
    hull_clear(
        Boat::new(265, p, yaw(axis)),
        0.68,
        -0.115,
        terrain::sphere_clear,
    )
}

fn blend(dt: f32, rate: f32) -> f32 {
    1. - (-dt * rate).exp()
}
pub(super) fn steer(b: &mut Boat, c: Camera, dt: f32, throttle: f32, steer: f32, boost: bool) {
    let r = rig(b.k);
    let mass = b.load() as f32 / r.capacity as f32;
    let current = b.forward().dot(wind(c));
    let lift = (1. - current * current).max(0.).sqrt();
    // A reach fills the lateen most efficiently. Carry a sculling oar
    // through the dead zone so narrow channels remain navigable.
    let sail = if r.mast > 0. {
        let trim = (0.52 + 0.49 * current + 0.54 * lift).clamp(0., 1.);
        0.37 + trim * (0.30 + 0.55 * c.sky.wind)
    } else {
        1.
    };
    let target = if throttle < 0. {
        3.1 * throttle
    } else {
        r.cruise * sail * throttle * (1. - 0.20 * mass) * if boost { 1.30 } else { 1. }
    };
    let brake = target.signum() != b.speed.signum() && throttle.abs() > 0.08;
    let response = if brake {
        3.95
    } else if throttle.abs() < 0.08 {
        1.55
    } else {
        1.16
    };
    b.speed += (target - b.speed) * blend(dt, response / (1. + 0.36 * mass));
    if b.speed.abs() < 0.025 && throttle.abs() < 0.05 {
        b.speed = 0.;
    }
    let rudder = steer.clamp(-1., 1.);
    b.rudder += (rudder - b.rudder) * blend(dt, 6.);
    let rate = r.turn * (1. - 0.13 * mass) * (1. - 0.21 * (b.speed / r.cruise).abs().min(1.));
    b.yaw = wrap(b.yaw + b.rudder * rate * dt);
    b.p += b.forward() * b.speed * dt;
    b.stroke = (b.stroke + dt * (0.82 + 0.56 * b.speed.abs())) % TAU;
    // Advect by distance. Scaling absolute time by the current speed would
    // teleport every foam patch during acceleration in a long-running game.
    b.wake = (b.wake + b.speed.abs() * dt / b.wake_length()).fract();
}

impl Fleet {
    pub(super) fn clear_of_boats(&self, b: Boat) -> bool {
        self.boats
            .iter()
            .filter(|a| a.id != b.id || b.id == 0)
            .all(|a| {
                (a.p - b.p).length() > a.length() + b.length()
                    || [-0.4, -0.2, 0., 0.2, 0.4].into_iter().all(|u| {
                        a.hull_distance(b.p + b.forward() * b.length() * u)
                            > rig(b.k).beam * 0.46 + 0.14
                    })
            })
    }
    pub fn clear_helm(&mut self) {
        if let Some(id) = self.helm.take() {
            if let Some(b) = self.get_mut(id) {
                b.speed = 0.;
                b.rudder = 0.;
            }
        }
        self.orbit = 0.;
        self.elevation = 0.;
        self.spring = 0.;
        self.aground = 0.;
    }
    pub fn resume(&mut self, c: &mut Camera) {
        if let Some(b) = self.helm.and_then(|id| self.get(id)).copied() {
            self.orbit = 0.;
            self.elevation = 0.;
            self.aground = 0.;
            self.chase(c, b, 0., Vec2::ZERO);
        } else {
            self.clear_helm()
        }
    }
    pub fn board(&mut self, id: u64, c: &mut Camera) -> Result<(), &'static str> {
        let b = self.get(id).ok_or("Choose a boat")?;
        if b.p.distance(c.eye) > 16. {
            return Err("Move alongside the boat");
        }
        self.recall(id, c)
    }
    pub fn recall(&mut self, id: u64, c: &mut Camera) -> Result<(), &'static str> {
        self.get(id).ok_or("That boat is no longer here")?;
        self.clear_helm();
        self.helm = Some(id);
        self.resume(c);
        Ok(())
    }
    pub fn leave(&mut self, c: &mut Camera) -> Result<(), &'static str> {
        let b = *self
            .helm
            .and_then(|id| self.get(id))
            .ok_or("Board a boat first")?;
        let right = b.right();
        let forward = b.forward();
        let preferred = b
            .moor
            .map(|q| (q - b.p).with_y(0.).normalize_or_zero())
            .unwrap_or(right);
        let mut best = None;
        let mut score = f32::INFINITY;
        for i in 0..12 {
            let d = dir(b.yaw + i as f32 * (TAU / 12.));
            let across = d.dot(right);
            let r = if b.k == 261 && across < -0.5 {
                1.9
            } else {
                rig(b.k).beam * 0.5 + 0.54
            };
            let min = (r / across.abs().max(0.01))
                .min((b.length() * 0.5 + 0.58) / forward.dot(d).abs().max(0.01));
            for extra in [0., 0.56, 1.21, 1.92] {
                let q = b.p + d * (min + extra);
                if self
                    .boats
                    .iter()
                    .any(|other| other.id != b.id && other.hull_distance(q) < 0.38)
                {
                    continue;
                }
                let y = construction::support(
                    q + Y * (walking::EYE + 1.12),
                    terrain::walking_height(q + Y * 1.55),
                );
                if y > 1.55 {
                    continue;
                }
                let mut next = *c;
                let foot = y > -0.20;
                next.eye = q + Y * (y + walking::EYE);
                next.motion = Default::default();
                next.motion.foot = foot;
                next.float = !foot;
                next.yaw = yaw(d);
                next.pitch = -0.12;
                if !foot {
                    if harbor::solid(q, 0.28) {
                        continue;
                    }
                    next.eye.y = next.sea() + 0.42;
                    next.bob();
                }
                let rank = if foot { 0. } else { 5. } + extra - d.dot(preferred) * 0.73;
                if rank < score
                    && world::can_swim(next, &[])
                    && (foot || construction::swimmable(next.eye))
                {
                    best = Some(next);
                    score = rank;
                }
            }
        }
        *c = best.ok_or("No clear exit. Move away from the bank.")?;
        self.clear_helm();
        Ok(())
    }
    pub fn tie(&mut self, _c: Camera) -> Result<bool, &'static str> {
        let id = self.helm.ok_or("Board a boat first")?;
        let b = self.get_mut(id).ok_or("Missing boat")?;
        if b.moor.take().is_some() {
            return Ok(false);
        }
        if b.speed.abs() > 3.0 {
            return Err("Slow below 3 m/s to moor");
        }
        let mut best = None;
        let mut score = 6.01;
        for sign in [1., -1.] {
            let a = b.p + b.forward() * sign * b.length() * 0.45;
            for p in harbor::sockets(a, 6.) {
                let d = a.distance(p);
                if d < score {
                    best = Some(p);
                    score = d;
                }
            }
        }
        b.moor = Some(best.unwrap_or(b.p.with_y(ANCHOR)));
        b.speed = 0.;
        b.rudder = 0.;
        Ok(true)
    }
    fn chase(&mut self, c: &mut Camera, b: Boat, dt: f32, look: Vec2) {
        let r = rig(b.k);
        self.orbit = wrap(self.orbit + look.x);
        self.elevation = (self.elevation + look.y).clamp(-0.31, 0.67);
        if look.length_squared() > 1e-6 {
            self.spring = 1.35
        } else {
            self.spring = (self.spring - dt).max(0.);
            if self.spring <= 0. && b.speed.abs() > 0.4 {
                self.orbit *= (-2.25 * dt).exp();
                self.elevation *= (-2.25 * dt).exp();
            }
        }
        let target = b.p + Y * (0.92 + r.mast * 0.21 + wave(b.p.x, b.p.z, c.t, c.rain) * 0.13);
        let distance = r.length * 1.29 + 1.85;
        let elevation = 0.34 + self.elevation;
        let heading = b.yaw + self.orbit;
        let d = dir(heading);
        let offset =
            (-d * elevation.cos() + Y * elevation.sin()) * distance + d.cross(Y) * r.beam * 0.65;
        let mut eye = target;
        for i in 1..=13 {
            let p = target + offset * (i as f32 / 13.);
            if !terrain::sphere_clear(p, 0.25) || !clearance::swimmable(p, 0.18) {
                break;
            }
            eye = p;
        }
        if eye == target {
            eye += Y * 0.38 - d * 0.35;
        }
        let aim = target + d * (r.length * 0.38);
        let toward = (aim - eye).normalize_or_zero();
        c.yaw = yaw(toward);
        c.pitch = toward.y.asin().clamp(-1.52, 1.52);
        c.eye = eye;
        c.float = false;
        c.motion = Default::default();
    }
    pub fn tick(
        &mut self,
        c: &mut Camera,
        dt: f32,
        throttle: f32,
        turn: f32,
        look: Vec2,
        boost: bool,
    ) -> Option<&'static str> {
        let id = self.helm?;
        let mut b = *self.get(id)?;
        let dt = dt.clamp(0., 0.2);
        self.aground = (self.aground - dt).max(0.);
        let mut message = None;
        if let Some(p) = b.moor {
            if !b.anchored() && harbor::sockets(p, 0.6).iter().all(|q| q.distance(p) > 0.58) {
                b.moor = Some(b.p.with_y(ANCHOR));
                message = Some("Mooring removed. Anchor lowered.");
            }
        } else {
            let steps = (dt / 0.018).ceil().max(1.) as usize;
            let delta = dt / steps as f32;
            let water = tide(*c);
            for _ in 0..steps {
                let old = b;
                steer(&mut b, *c, delta, throttle.clamp(-1., 1.), turn, boost);
                if b.p == old.p && b.yaw == old.yaw {
                    continue;
                }
                let clear = |q: Boat| self.clear_of_boats(q) && navigable(q, q.draft(), water);
                if !clear(b) {
                    // Slide straight out when a swinging bow has touched the dock.
                    let retreat = Boat {
                        p: old.p + old.forward() * b.speed * delta,
                        yaw: old.yaw,
                        ..b
                    };
                    if clear(retreat) {
                        b = retreat;
                        continue;
                    }
                    let pivot = Boat {
                        p: old.p,
                        speed: 0.,
                        ..b
                    };
                    if clear(pivot) {
                        b = pivot
                    } else if !clear(old)
                        && navigable(b, b.draft(), 0.115)
                        && self.clear_of_boats(b)
                    {
                        // Pole out at walking pace on a falling tide.
                        b.speed = b.speed.clamp(-1.35, 1.35);
                    } else {
                        b = old;
                        b.speed = 0.;
                    }
                    if self.aground <= 0. {
                        message = Some(SHALLOW);
                        self.aground = 2.;
                    }
                    break;
                }
            }
        }
        *self.get_mut(id)? = b;
        self.chase(c, b, dt, look);
        surf_audio::wake(
            b.speed,
            if b.k <= 262 {
                b.stroke.cos().max(0.)
            } else {
                0.
            },
        );
        message
    }
}
