//! A ripe plot attracts one local forager at a time. The animal must cover
//! the distance on foot and complete a visible rooting action before eating.
//! The gate state is checked again on every step and at the bite itself.
use super::*;

type Fence = (Vec3, Vec3);

fn cross(a: Vec3, b: Vec3) -> f32 {
    a.x * b.z - a.z * b.x
}
fn distance2(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let axis = flat(b - a);
    let delta = flat(p - a);
    let t = (axis.dot(delta) / axis.length_squared().max(1e-8)).clamp(0., 1.);
    (delta - axis * t).length_squared()
}
pub(super) fn clear(a: Vec3, b: Vec3, fences: &[Fence], radius: f32) -> bool {
    let lo = a.min(b) - vec3(radius, 1.25, radius);
    let hi = a.max(b) + vec3(radius, 1.25, radius);
    let limit = radius * radius;
    fences.iter().all(|&(p, q)| {
        if p.min(q).cmpgt(hi).any() || p.max(q).cmplt(lo).any() {
            return true;
        }
        if cross(b - a, p - a) * cross(b - a, q - a) < 0.
            && cross(q - p, a - p) * cross(q - p, b - p) < 0.
        {
            return false;
        }
        distance2(p, a, b) > limit
            && distance2(q, a, b) > limit
            && distance2(a, p, q) > limit
            && distance2(b, p, q) > limit
    })
}
pub(super) fn enclosed(p: Vec3, fences: &[Fence]) -> bool {
    // Conservative spawn exclusion for closed pens. An isolated panel
    // cannot exclude a whole terrain cell.
    fences.len() >= 3
        && (0..8).all(|i| !clear(p, p + heading(i as f32 * TAU / 8.) * 28., fences, 0.19))
}

struct Raid {
    animal: u64,
    plot: u64,
    time: f32,
    stalled: f32,
    chew: f32,
    steer: f32,
}

pub(super) struct Visits {
    wait: f32,
    raid: Option<Raid>,
}

impl Default for Visits {
    fn default() -> Self {
        Self {
            wait: 12.,
            raid: None,
        }
    }
}

#[derive(Default)]
pub(super) struct Update {
    pub boar: Option<u64>,
    pub eaten: Option<u64>,
    pub call: Option<&'static str>,
}

impl Visits {
    pub(super) fn save(&self) -> f32 {
        // No offline bites. Restart an interrupted approach with another
        // warning on return. A completed visit retains its full cooldown.
        if self.raid.is_some() {
            6.
        } else {
            self.wait.max(0.)
        }
    }
    pub(super) fn load(v: &Value) -> Self {
        Self {
            wait: v.as_f64().unwrap_or(12.).clamp(0., 160.) as f32,
            raid: None,
        }
    }
    pub(super) fn reset(&mut self) {
        self.raid = None;
        self.wait = self.wait.max(8.);
    }
    fn choose(
        &self,
        c: Camera,
        boars: &[Boar],
        crops: &[(u64, Vec3)],
        fences: &[Fence],
    ) -> Option<Raid> {
        let mut best = None;
        let mut distance = 32. * 32.;
        for &(plot, p) in crops {
            if p.distance_squared(c.eye) > 34. * 34. || enclosed(p, fences) {
                continue;
            }
            for b in boars {
                if b.state != Mood::Root || b.hits != 0 || b.left > 0. {
                    continue;
                }
                let d = b.p.distance_squared(p);
                if d >= distance
                    || (b.p.y - p.y).abs() > 4.
                    || b.p.distance_squared(c.eye) > 43. * 43.
                    || b.p.distance_squared(c.eye) < 3. * 3.
                    || !clear(b.p, p, fences, 0.26)
                {
                    continue;
                }
                best = Some(Raid {
                    animal: b.id,
                    plot,
                    time: 0.,
                    stalled: 0.,
                    chew: 0.,
                    steer: if b.id % 2 == 1 { 1. } else { -1. },
                });
                distance = d;
            }
        }
        best
    }
    pub(super) fn advance(
        &mut self,
        dt: f32,
        c: Camera,
        peace: bool,
        boars: &mut [Boar],
        crops: &[(u64, Vec3)],
        fences: &[Fence],
    ) -> Update {
        let mut out = Update::default();
        self.wait = (self.wait - dt).max(0.);
        if peace || crops.is_empty() {
            if self.raid.is_some() {
                self.reset()
            }
            return out;
        }
        if self.raid.is_none() && self.wait <= 0. {
            self.raid = self.choose(c, boars, crops, fences);
            self.wait = 8.;
            if self.raid.is_some() {
                out.call = Some("Boar call · Guard your crops");
            }
        }
        let Some(mut raid) = self.raid.take() else {
            return out;
        };
        let Some(b) = boars.iter_mut().find(|b| b.id == raid.animal) else {
            return out;
        };
        b.eating = false;
        if b.state != Mood::Root || b.hits != 0 {
            self.wait = 36.;
            return out;
        }
        let Some(&(_, target)) = crops.iter().find(|(id, _)| *id == raid.plot) else {
            return out;
        };
        let feet = c.eye - Y * EYE;
        if b.p.distance_squared(feet) < 2.85 * 2.85 && visible(b.p + Y * 0.6, feet + Y * 0.8) {
            b.enter(Mood::Watch, 0.6);
            self.wait = 42.;
            return out;
        }
        if target.distance_squared(c.eye) > 36. * 36.
            || raid.time >= 30.
            || raid.stalled > 1.8
            || !clear(b.p, target, fences, 0.26)
        {
            b.enter(Mood::Retreat, 1.25);
            self.wait = 18.;
            return out;
        }
        out.boar = Some(b.id);
        raid.time += dt;
        b.anim(dt);
        b.pace = 0.;
        let to = flat(target - b.p);
        let d = to.length();
        b.face(to, dt * 4.2);
        if d < 1.53 && (target.y - b.p.y).abs() < 0.72 {
            // A few seconds of snuffling give the player time to intervene.
            if heading(b.yaw).dot(to.normalize_or_zero()) > 0.69
                && visible(b.p + Y * 0.58, target + Y * 0.52)
            {
                b.eating = true;
                raid.chew += dt;
                if raid.chew >= 2.9 && raid.time >= 5.5 {
                    self.wait = 86. + noise(raid.plot ^ b.id) * 48.;
                    out.eaten = Some(raid.plot);
                    b.enter(Mood::Retreat, 1.9);
                    return out;
                }
            } else {
                raid.stalled += dt;
            }
        } else {
            let progress = heading(b.yaw).dot(to.normalize_or_zero());
            if progress > 0.28 {
                let pace = (0.81 + (d - 1.45).max(0.) * 0.42).min(2.4);
                if b.walk(pace, dt, fences) {
                    raid.stalled = (raid.stalled - dt).max(0.);
                } else {
                    // A small shoulder check around roots. A blocked path
                    // cancels the visit rather than clipping through rock.
                    b.yaw += raid.steer * dt * 7.5;
                    raid.stalled += dt;
                }
            }
        }
        self.raid = Some(raid);
        out
    }
}

// Scripted land check. Use the real terrain and a ripe plot next to the
// reoccupied den. Verify both closure during the tell and an open approach.
pub(super) fn review(h: &mut Herd, id: u64, mut c: Camera) -> Result<(), String> {
    let p = h
        .live
        .iter()
        .find(|b| b.id == id)
        .ok_or("No returning boar")?
        .p;
    let target = (0..16)
        .find_map(|i| {
            let q = p + heading(TAU * i as f32 / 16.) * 1.42;
            let (q, _) = ground(q)?;
            ((q.y - p.y).abs() < 0.57 && visible(p + Y * 0.58, q + Y * 0.52)).then_some(q)
        })
        .ok_or("No accessible soil next to the boar")?;
    let toward = flat(target - p).normalize_or_zero();
    c.eye = p + Y * EYE - toward * 6.;
    h.stream(c.eye, c.dir(), &[]);
    h.live.retain(|b| b.id == id);
    if h.live.len() != 1 {
        return Err("Den streamed out during garden check".into());
    }
    let crops = [(73, target)];
    let end = Y.cross(toward) * 2.;
    let gate = p.lerp(target, 0.5);
    let fence = [(gate - end, gate + end)];
    for closed in [true, false] {
        h.live[0].p = p;
        h.live[0].enter(Mood::Root, 0.);
        h.orchard = Visits::load(&json!(0.));
        if h.garden_tick(0.05, c, false, &crops, &[]).is_some()
            || !h.warning_call()
            || h.warning_call()
            || h.warning().is_none()
        {
            return Err("Raid needs one warning before any damage".into());
        }
        let mut bites = 0;
        for n in 1..=150 {
            let gain = h.garden_tick(0.05, c, false, &crops, if closed { &fence } else { &[] });
            if let Some(k) = gain {
                if k != 73 || n < 100 {
                    return Err("Bite at the wrong plot or too early".into());
                }
                bites += 1;
            }
        }
        if bites != usize::from(!closed) {
            return Err(format!(
                "Garden test on seed {}. Closed {}. Bites {}",
                world::active().seed,
                closed,
                bites
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pen() -> [Fence; 4] {
        let a = vec3(-2., 0., -2.);
        let b = vec3(2., 0., -2.);
        let c = vec3(2., 0., 2.);
        let d = vec3(-2., 0., 2.);
        [(a, b), (b, c), (c, d), (d, a)]
    }
    #[test]
    fn closing_the_gate_prevents_a_visit_even_at_an_angle() {
        let mut camera = Camera::new();
        camera.eye = vec3(0., EYE, 6.);
        let boars = [Boar::new(3, vec3(-7., 0., 1.), Y)];
        let crops = [(47, Vec3::ZERO)];
        let fences = pen();
        let visits = Visits::default();
        assert!(enclosed(Vec3::ZERO, &fences));
        assert!(!enclosed(Vec3::ZERO, &fences[..3]));
        assert!(visits.choose(camera, &boars, &crops, &fences).is_none());
        assert!(visits
            .choose(camera, &boars, &crops, &fences[..3])
            .is_some());
        assert!(!clear(
            vec3(-2.31, 0., 1.),
            vec3(-1.6, 0., 1.),
            &fences,
            0.2
        ));
        assert!(!clear(vec3(-2.1, 0., 2.1), Vec3::ZERO, &fences, 0.26));
    }
    #[test]
    fn closed_gate_or_removed_crop_interrupts_a_warned_approach() {
        let mut camera = Camera::new();
        camera.eye = vec3(0., EYE, 6.);
        let mut boars = [Boar::new(5, vec3(-8., 0., 0.), Y)];
        boars[0].yaw = PI;
        let crops = [(2, Vec3::ZERO)];
        let fences = pen();
        let mut visits = Visits::default();
        visits.wait = 0.;
        let step = visits.advance(0.02, camera, false, &mut boars, &crops, &fences[..3]);
        assert_eq!(step.boar, Some(5));
        assert!(step.call.is_some());
        let step = visits.advance(0.02, camera, false, &mut boars, &crops, &fences);
        assert!(step.boar.is_none() && step.eaten.is_none());
        assert!(visits.raid.is_none());
        assert!(visits.save() > 0.);
        assert_eq!(Visits::load(&json!(visits.save())).save(), visits.save());
    }
}
