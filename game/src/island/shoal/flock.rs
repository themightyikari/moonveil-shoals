//! Survey records are home ranges and identities. Swimming integrates from actual
//! neighbours every tick, independently of culling, camera rotation and temporal AA.
use super::*;
use crate::island::quarry;
mod experience;
mod grounds;
mod hunt;
mod nursery;
use crate::island::{clearance, fishery, ruins, Camera};
use hunt::{Drive, Stroke, Wake};

pub(in crate::island) fn visitors(out: &mut Vec<Swimmer>, i: i32, j: i32) {
    let w = world::active();
    if w.generator < 5 {
        return;
    }
    fauna::populate(out, i, j);
    let owns = |p: Vec3| (p.x / 64.).floor() as i32 == i && (p.z / 64.).floor() as i32 == j;
    // Each colony has a sheltered channel between the central shell and
    // its crescent, a pair of cave mouths, and two opposing shelf walls.
    // Only one side of each opening gathers a school. The other remains
    // quiet. The ordinary collision, pursuit and flocking steps take over.
    for f in crate::island::nacre::fields(w.seed) {
        let side = Vec3::Y.cross(f.along);
        for (stop, anchor) in [f.garden, f.cave, f.shelf].into_iter().enumerate() {
            if !owns(anchor) {
                continue;
            }
            let key = world::mix(f.key ^ 0x9acc7e135ab ^ stop as u64);
            let mut g = Rng::new(key);
            let bank = if g.chance(0.5) { side } else { -side };
            use SpeciesId::*;
            let (p, lift, id, count, size, radius) = match stop {
                0 => (
                    f.garden + bank * g.range(3.21, 4.35) + f.along * g.range(-1.84, 1.21),
                    g.range(1.76, 2.81),
                    [Idol, YellowTang, BlueTang][g.below(3)],
                    3 + g.below(3),
                    g.range(0.38, 0.53),
                    g.range(1.73, 2.36),
                ),
                1 => (
                    f.throat(if g.chance(0.56) {
                        g.range(-9.7, -6.91)
                    } else {
                        g.range(5.51, 11.43)
                    }) + bank * g.range(0.38, 1.71),
                    g.range(2.75, 4.21),
                    Sardine,
                    6 + g.below(5),
                    g.range(0.29, 0.45),
                    g.range(2.09, 3.64),
                ),
                _ => (
                    f.shelf + bank * g.range(2.6, 3.73) + f.along * g.range(-3.2, 5.61),
                    g.range(2.1, 3.84),
                    [Sardine, Bream, BlueTang, Idol][g.below(4)],
                    3 + g.below(4),
                    g.range(0.38, 0.58),
                    g.range(1.72, 2.9),
                ),
            };
            let center = p.with_y((terrain::rock_top(p.x, p.z) + lift).min(-2.2));
            let speed = g.range(0.21, 0.35);
            for k in 0..count {
                out.push(Swimmer {
                    visitor: None,
                    id,
                    lantern: id == Sardine,
                    dolphin: false,
                    lagoon_ray: false,
                    pigment: world::mix(key ^ (k as u64 + 5102)) as u32,
                    center: center + Vec3::Y * g.sym() * 0.39,
                    angle: g.sym() * 3.14,
                    radius,
                    speed,
                    length: size * g.range(0.74, 1.1),
                });
            }
        }
    }
    // The current brings lanternfish to sheltered arches. Open-water populations
    // are still recruited from the ordinary sardine habitat records.
    for d in ruins::districts(w.seed) {
        let mut c = d.court + d.along * 3.8;
        if !owns(c) {
            continue;
        }
        c.y = (terrain::rock_top(d.court.x, d.court.z) + 4.72 + unit(d.key, 563) * 0.88).min(-3.);
        let mut rng = Rng::new(d.key ^ 0x68fcfa86);
        for k in 0..rng.range(14., 26.) as u32 {
            out.push(Swimmer {
                visitor: None,
                id: SpeciesId::Sardine,
                dolphin: false,
                lagoon_ray: false,
                lantern: true,
                pigment: world::mix(d.key ^ k as u64) as u32,
                center: c + Vec3::Y * rng.sym() * 0.64,
                angle: rng.sym() * 1.7,
                radius: rng.range(2.6, 3.3),
                speed: 0.268,
                length: rng.range(0.24, 0.44),
            });
        }
    }
    // Bream and grazers shelter along the road and at leeward plinths.
    // Different founders and heights keep the two groups from moving as one.
    for d in ruins::districts(w.seed) {
        let mut rng = Rng::new(d.key ^ 0x561df124);
        for bed in 0..2 {
            let mut c = if bed == 0 {
                d.road(rng.range(29., 49.)).0
            } else {
                d.monument
                    + Vec3::Y.cross(d.along)
                        * rng.range(4.8, 7.)
                        * if rng.chance(0.5) { -1. } else { 1. }
            };
            if !owns(c) {
                continue;
            }
            let mut rng = Rng::new(world::mix(d.key ^ 0x91ca53 ^ bed));
            if rng.f32() > 0.81 {
                continue;
            }
            c.y = (terrain::rock_top(c.x, c.z) + rng.range(2.15, 4.6)).min(-2.2);
            let id = [
                SpeciesId::Idol,
                SpeciesId::Bream,
                SpeciesId::YellowTang,
                SpeciesId::BlueTang,
                SpeciesId::Clown,
            ][(rng.f32() * 4.99) as usize];
            let speed = rng.range(0.16, 0.29);
            let len = rng.range(0.32, 0.67);
            for k in 0..rng.range(4., 12.) as u64 {
                out.push(Swimmer {
                    visitor: None,
                    id,
                    lantern: false,
                    dolphin: false,
                    lagoon_ray: false,
                    pigment: world::mix(d.key ^ 0x38f629 ^ (bed << 12) ^ k) as u32,
                    center: c + Vec3::Y * rng.sym() * 0.68,
                    angle: rng.sym() * 3.,
                    radius: rng.range(2.5, 3.6),
                    speed,
                    length: len * rng.range(0.72, 1.1),
                });
            }
        }
    }
    // Allocate at most one large visitor per suitable shelf. Test the whole
    // volume occupied by the moving body again against streamed scenery at runtime.
    let key = world::key(w.seed, world::WILDLIFE, i, j, 0x51e6f9);
    let mut rng = Rng::new(key);
    if rng.f32() > 0.32 {
        return;
    }
    for _ in 0..6 {
        let mut c = vec3(
            i as f32 * 64. + rng.range(13., 51.),
            0.,
            j as f32 * 64. + rng.range(13., 51.),
        );
        let bottom = terrain::rock_top(c.x, c.z);
        if bottom > -34. {
            continue;
        }
        let whale = rng.f32() < 0.6;
        c.y = if whale {
            rng.range(-19., -10.)
        } else {
            bottom * rng.range(0.44, 0.68)
        };
        out.push(Swimmer {
            visitor: None,
            id: if whale {
                SpeciesId::Whale
            } else {
                SpeciesId::Megalodon
            },
            dolphin: false,
            lagoon_ray: false,
            lantern: false,
            pigment: key as u32,
            center: c,
            angle: rng.sym() * 3.14,
            radius: 10.,
            speed: if whale { 0.179 } else { -0.231 },
            length: if whale {
                rng.range(7.2, 10.8)
            } else {
                rng.range(5.8, 8.1)
            },
        });
        break;
    }
}

fn unit(k: u64, salt: u64) -> f32 {
    (world::mix(k ^ salt) >> 40) as f32 / 16777216.
}
fn free(p: Vec3, r: f32) -> bool {
    p.y + r < -0.72 && clearance::clear(p, r) && terrain::sphere_clear(p, r)
}
fn horizontal(a: f32) -> Vec3 {
    vec3(a.cos(), 0., a.sin())
}

#[derive(Clone, Copy)]
pub(super) struct Animal {
    pub fish: Swimmer,
    family: u64,
    pub(super) key: u64,
    phase: f32,
    rate: f32,
    pub p: Vec3,
    pub dir: Vec3,
    pub bend: f32,
    pub old: Vec3,
    pub facing: Vec3,
    pub flex: f32,
    speed: f32,
    clear_center: Vec3,
    clear_step: f32,
    check: f32,
    avoid: Vec3,
    probe: f32,
    drive: Drive,
    startle: Vec3,
    site: Option<Vec3>,
    home: Option<nursery::Home>,
    recall: memory::Recall,
    visit: experience::Visit,
    pub stroke: Stroke,
    pub previous: Stroke,
}
impl Animal {
    fn family(s: &Swimmer) -> u64 {
        world::mix(
            ((s.center.x.to_bits() as u64) << 32 | s.center.z.to_bits() as u64)
                ^ (s.speed.to_bits() as u64).rotate_left(22)
                ^ s.id.index() as u64,
        )
    }
    fn radius(s: &Swimmer) -> f32 {
        if let Some(k) = s.visitor {
            return s.length * k.radius() + 0.06;
        }
        s.length
            * if s.lagoon_ray || s.id == SpeciesId::Manta {
                0.85
            } else {
                0.59
            }
            + 0.045
    }
    fn birth(
        s: &Swimmer,
        key: u64,
        family: u64,
        t: f32,
        test: impl Fn(Vec3, f32) -> bool,
    ) -> Option<Self> {
        let phase = unit(key, 11) * 6.283;
        let a = unit(family, 8) * 6.283;
        let dir = horizontal(a);
        let r = Self::radius(s);
        let len = s.length;
        let depth = if s.dolphin {
            1.8
        } else {
            (s.radius * 0.39).clamp(0.64, 3.9)
        };
        let base = s.center - dir * (0.27 * s.radius);
        let mut p = None;
        for i in 0..7 {
            let q = if i == 6 {
                s.pose(t).0
            } else {
                let u = i * 121 + 6;
                let reach = (len * 4.5).min(s.radius * 0.95).max(0.75);
                base + dir * ((unit(key, u) - 0.5) * 2.35 * reach)
                    + dir.cross(Vec3::Y) * ((unit(key, u + 1) - 0.5) * 1.43 * reach)
                    + Vec3::Y * ((unit(key, u + 2) - 0.5) * depth * 1.54 + i as f32 * 0.39)
            };
            if test(q, r) {
                p = Some(q);
                break;
            }
        }
        let p = p?;
        let dir =
            (dir + vec3(phase.sin(), (unit(key, 30) - 0.5) * 1.6, phase.cos()) * 0.29).normalize();
        let rate = (s.speed.abs() * s.radius).clamp(
            if s.visitor == Some(fauna::Kind::Angler) {
                0.18
            } else {
                0.32
            },
            3.8,
        ) * (0.94 + 0.12 * unit(key, 90));
        Some(Self {
            fish: *s,
            family,
            key,
            phase,
            rate,
            p,
            old: p,
            dir,
            facing: dir,
            bend: 0.,
            flex: 0.,
            speed: rate,
            clear_center: p,
            clear_step: 0.,
            check: 0.,
            avoid: Vec3::ZERO,
            probe: 0.,
            drive: Drive::default(),
            startle: Vec3::ZERO,
            site: None,
            home: None,
            recall: memory::Recall::default(),
            visit: experience::Visit::default(),
            stroke: Stroke {
                time: t,
                effort: 0.48,
                jaw: 0.,
            },
            previous: Stroke {
                time: t,
                effort: 0.48,
                jaw: 0.,
            },
        })
    }
    // Smooth changes of destination, with time to coast past each mark.
    // Consecutive destinations have independent bearings and depths.
    fn mark(&self, t: f32) -> Vec3 {
        let s = self.fish;
        let k = self.family;
        let period = (1.38 / s.speed.abs().max(0.02)).clamp(3.8, 12.);
        let f = t / period + unit(k, 7) * 48.;
        let at = |i: u64| {
            let u = world::mix(k ^ i);
            let range = s.radius * (0.82 + unit(u, 5) * 0.88);
            let lift = (s.radius * 0.8).clamp(1.65, 6.5);
            horizontal(6.283 * unit(u, 6)) * range + Vec3::Y * (2. * unit(u, 4) - 0.85) * lift
        };
        let w = f.rem_euclid(1.);
        let mut goal =
            s.center + at(f.floor() as u64).lerp(at(f.floor() as u64 + 1), w * w * (3. - 2. * w));
        goal.y = goal.y.min(-1.1 - Self::radius(&s));
        goal
    }
    fn advance(
        &mut self,
        kin: &[Self],
        wakes: &[Wake],
        cam: Camera,
        dt: f32,
        test: impl Fn(Vec3, f32) -> bool,
    ) -> bool {
        let s = self.fish;
        let t = cam.t;
        let r = Self::radius(&s);
        let l = s.length;
        self.previous = self.stroke;
        self.old = self.p;
        self.facing = self.dir;
        self.flex = self.bend;
        self.check -= dt;
        if self.check <= 0. {
            if !test(self.p, r) {
                return false;
            }
            self.check = 0.6 + unit(self.key, 99) * 0.7;
            self.clear_step = 0.;
        }
        if dt <= 0. {
            return true;
        }
        let mass = kin.len() >= 26 && s.id == SpeciesId::Sardine && self.home.is_none();
        let mut align = Vec3::ZERO;
        let mut gather = Vec3::ZERO;
        let mut space = Vec3::ZERO;
        let mut n = 0.;
        let mut ripple = Vec3::ZERO;
        let gap = (1.38 * l).clamp(0.38, 5.6);
        let range = (gap * 6.).clamp(3.3, 18.);
        for other in kin {
            if other.key == self.key {
                continue;
            }
            let offset = other.p - self.p;
            let d2 = offset.length_squared();
            if d2 > range * range {
                continue;
            }
            let d = d2.max(0.0001).sqrt();
            // A familiar companion has more influence on alignment and
            // carries a stronger escape signal after the group disperses.
            let trust = if other.key == self.recall.friend {
                1. + 1.7 * self.recall.bond
            } else {
                1.
            };
            let weight = trust
                * (1. - d / range)
                * (if self.dir.dot(offset) > -0.6 * d {
                    1.
                } else {
                    0.32
                });
            align += weight * other.dir;
            gather += weight * offset;
            n += weight;
            ripple += weight * other.startle;
            let personal = gap * 0.5 + other.fish.length * 0.69;
            if d < personal {
                space -= offset / d * (1. - d / personal).powi(2);
            }
        }
        let resident = self.home.is_some();
        let crowded = !resident
            && (matches!(
                s.id,
                SpeciesId::Sardine | SpeciesId::Bonito | SpeciesId::Bream
            ) || s.dolphin);
        let (mut alarm, traffic) = self.evade(wakes, dt);
        let bait = fishery::drift().filter(|s| {
            !resident && l <= 1.05 && !self.hunter() && self.p.distance_squared(s.pos) < 70.
        });
        if let Some(predator) = bait.and_then(|s| s.scare) {
            let split = horizontal(6.283 * unit(self.key, 302)) - Vec3::Y * 0.37;
            alarm += (self.p - predator).normalize_or_zero() + split * 0.67;
        }
        // The orbit camera can be several metres behind the player.
        let eye = quarry::observer(cam.eye);
        let diver = self.p - eye;
        let range = (if l < 1. { 1.55 } else { l * 0.7 + 1.2 }) * (1. + 0.49 * self.recall.diver);
        if diver.length_squared() < range * range {
            alarm += diver.normalize_or_zero() * (1. - diver.length() / range);
            if l < 1.5 {
                let flank = self.dir.cross(Vec3::Y).normalize_or(Vec3::X);
                let sign = if self.key & 1 == 0 { 1. } else { -1. };
                alarm += (diver.normalize_or_zero() + flank * sign * 0.53)
                    * (1. - diver.length() / range).powi(2);
            }
        }
        if n > 0. && (crowded || resident) && !self.hunter() {
            // Distress travels one group radius. Don't feed the secondary
            // signal back into itself after a predator has passed.
            alarm += ripple / n * 0.44;
        }
        let fear = alarm.length().min(1.);
        let mut goal = self.mark(t + 0.7 * unit(self.key, 47));
        let cadence = if resident {
            self.tend(kin, t, dt, fear, &mut goal)
        } else {
            let rate = self.habitat(t, &mut goal) * self.forage(t, &mut goal, dt);
            if fear < 0.4 && world::active().generator >= 5 {
                crate::island::driftbeds::steer(
                    cam, self.p, self.dir, t, l, s.id, s.dolphin, &mut goal,
                );
                crate::island::hollows::steer(
                    cam, self.p, self.dir, t, l, s.id, s.dolphin, &mut goal,
                );
            }
            rate
        };
        let cadence = cadence * self.intent(t, &mut goal, fear);
        if let Some(bait) = bait.filter(|b| b.scare.is_none() && fear < 0.16) {
            let circle = horizontal(0.84 * t + self.phase);
            let target = bait.pos + circle * (0.24 + 0.75 * unit(self.key, 105))
                - Vec3::Y * (0.49 + 0.36 * unit(self.key, 91));
            let weight = (1. - self.p.distance_squared(bait.pos) / 70.).powi(2);
            goal = goal.lerp(target, 0.94 * weight);
        }
        let g = goal - self.p;
        let wobble = t * (0.66 + unit(self.key, 17) * 0.45) + self.phase;
        let mut steer = g.normalize_or_zero()
            * (0.89 + (g.length() / s.radius.max(1.) - 1.5).clamp(0., 2.))
            + self.dir * 0.48
            + space * 4.9
            + alarm * 6.5;
        if n > 0. && !resident {
            steer += align / n * if crowded { 1.22 } else { 0.63 };
            steer += (gather / n / (gap * 1.68)).clamp_length_max(1.42)
                * if crowded { 1.23 } else { 0.68 };
        }
        steer += vec3(
            wobble.sin(),
            0.94 * (wobble * 1.29).cos(),
            (wobble * 0.82).sin(),
        ) * if resident {
            0.17
        } else if crowded {
            0.25
        } else {
            0.51
        };
        let surge = (t * 1.26 + unit(self.family, 21) * 6.28 + 0.31 * self.phase).cos();
        let mut target = self.rate
            * (0.89
                + 0.21 * surge
                + 0.09 * wobble.sin()
                + 0.41 * surge.max(0.).powi(7)
                + 1.95 * fear);
        target *= cadence;
        if mass && !self.hunter() {
            // Short acceleration travels from nose to tail rather than
            // switching speeds on the same frame. Alternate the bank on
            // successive passes. Keep sight of the same local neighbours.
            let upstream = horizontal(6.283 * unit(self.family, 22));
            let local = self.p - s.center;
            let period = 4.3 + 3.1 * unit(self.family, 71);
            let clock = t + period * unit(self.family, 52)
                - 0.088 * local.dot(upstream)
                - 0.064 * unit(self.key, 12);
            let cycle = (clock / period).floor();
            let k = world::mix(self.family ^ cycle.to_bits() as u64);
            let sweep = horizontal(6.283 * unit(k, 21));
            let side = sweep.cross(Vec3::Y);
            let elapsed = clock.rem_euclid(period);
            let pulse = (1. - ((elapsed - 0.62) / 0.57).abs()).max(0.);
            let release = (1. - ((elapsed - 1.22) / 0.54).abs()).max(0.);
            let burst = pulse * pulse * (3. - 2. * pulse);
            let interest = 1. - fear;
            let dart = (sweep + Vec3::Y * ((unit(k, 45) - 0.5) * 0.79)).normalize();
            let return_arc = if unit(k, 17) < 0.5 { -1. } else { 1. };
            steer += ((dart * burst + side * return_arc * release * 0.48) * 4.8
                - local.normalize_or_zero()
                    * ((local.length() / s.radius.max(1.) - 0.8).max(0.) * 1.4))
                * interest;
            if n > 0. {
                steer += gather / n * (0.82 + 0.48 * release) + align / n * 0.69 + space * 2.5;
            }
            // Don't add the full burst to a fish already racing ahead.
            let cruise = target.max(self.rate * 1.23).min(1.79);
            target = cruise + (3.28 - cruise) * burst * interest;
        }
        // Even a hovering little reef fish can dart one or two body lengths.
        target = target.max(fear * (1.04 + l.min(1.) * 1.43));
        if self.hunter() {
            self.chase(kin, &mut steer, &mut target, dt);
        }
        steer += traffic * 7.4;
        let jaw = if diver.length_squared() < 16. * 16. {
            quarry::helm(self.key, self.p, self.dir, &mut steer, &mut target)
        } else {
            0.
        };
        let surface = self.p.y + r + 0.72;
        if surface > -0.94 {
            steer.y -= ((surface + 0.94) * 2.6).max(0.);
        }
        let response = if mass {
            10.8
        } else if resident {
            7.8
        } else {
            3.4
        };
        self.speed += (target - self.speed) * (1. - (-dt * (response + fear * 2.1)).exp());
        self.probe -= dt;
        if self.probe <= 0. {
            self.probe = (0.16 + unit(self.key, 77) * 0.21) / (1. + self.speed * 0.34);
            let reach = if resident {
                (self.speed * 0.53).clamp(0.16, 0.92)
            } else {
                (self.speed * 1.27).clamp(0.65, 4.)
            };
            let forward = (self.dir * 1.6 + steer.normalize_or_zero()).normalize_or_zero();
            self.avoid = Vec3::ZERO;
            if !test(
                self.p + forward * reach,
                r + if resident { 0.045 } else { 0.18 },
            ) {
                self.avoid = self.escape(forward, reach, r, &test);
            }
        }
        steer += self.avoid * if self.hunter() { 7.2 } else { 4.4 };
        steer.y = steer.y.clamp(-1.4, 1.4);
        let turn = if mass {
            7.6
        } else if resident {
            8.8
        } else {
            (2.95 / (l + 0.32).sqrt()).clamp(0.58, 4.6)
        } + fear * 2.3;
        // A target straight aft cancels a linear blend. Start a banking
        // turn on the sighted side and keep the nose moving through it.
        if self.dir.dot(steer.normalize_or_zero()) < -0.86 {
            let flank = self.dir.cross(Vec3::Y).normalize_or_zero();
            let side = if flank.dot(steer).abs() < 0.04 {
                if self.key & 1 == 0 {
                    1.
                } else {
                    -1.
                }
            } else {
                flank.dot(steer).signum()
            };
            steer += flank * side * steer.length() * 0.67;
        }
        let mut next = self.dir.lerp(
            steer.try_normalize().unwrap_or(self.dir),
            1. - (-turn * dt).exp(),
        );
        next = next.try_normalize().unwrap_or(self.dir);
        let vertical = if s.visitor.is_some() { 0.57 } else { 0.69 };
        if next.y.abs() > vertical {
            let toward = next
                .with_y(0.)
                .normalize_or(self.dir.with_y(0.).normalize_or(Vec3::X));
            next =
                toward * (1. - vertical * vertical).sqrt() + Vec3::Y * vertical * next.y.signum();
        }
        let step = self.speed * dt;
        let mut p = self.p + next * step;
        if l < 1.5 && diver.length_squared() < 2. {
            let d = p - eye;
            let overlap = (0.32 + 0.18 * l - d.length()).max(0.);
            p += d.normalize_or(Vec3::X) * overlap.min(3.7 * dt);
        }
        // A zero cache radius denotes an unvalidated or rejected center.
        // Retrying the identical rounded position must test it again.
        if self.clear_step <= 0. || p.distance_squared(self.clear_center) > self.clear_step.powi(2)
        {
            self.clear_center = p;
            self.clear_step = (0.34 + 0.18 * self.speed).min(0.89);
            if !test(p, r + self.clear_step) {
                self.clear_step = 0.;
                if !test(p, r + 0.5 * step) {
                    self.avoid = self.escape(next, step.max(0.4), r, &test);
                    self.probe = 0.27;
                    self.speed *= 0.66;
                    self.actuate(dt);
                    let pivot = (self.dir + self.avoid * (dt * turn * 2.)).normalize_or(self.dir);
                    // A blocked nose must be able to yaw away from a wall.
                    // Keep the horizontal component even during a steep climb.
                    let side = pivot
                        .with_y(0.)
                        .normalize_or(self.dir.with_y(0.).normalize_or(Vec3::X));
                    let pitch = pivot.y.clamp(-vertical, vertical);
                    self.dir = side * (1. - pitch * pitch).sqrt() + Vec3::Y * pitch;
                    return true;
                }
            }
        }
        let bend = (next.cross(self.dir).y * l * 0.45 / step.max(0.001)).clamp(-0.29, 0.29);
        self.bend += (bend - self.bend) * (dt * 7.).min(1.);
        self.actuate(dt);
        self.stroke.jaw = self.stroke.jaw.max(jaw);
        self.p = p;
        self.dir = next;
        true
    }
    fn escape(&self, forward: Vec3, reach: f32, r: f32, test: &impl Fn(Vec3, f32) -> bool) -> Vec3 {
        let lateral =
            forward.cross(Vec3::Y).normalize_or_zero() * if self.key & 1 == 1 { 1. } else { -1. };
        for d in [Vec3::Y, lateral, -lateral, Vec3::NEG_Y, -forward] {
            let q = (d + 0.32 * forward).normalize_or_zero();
            if test(self.p + q * reach, r) {
                return q;
            }
        }
        -forward + 0.33 * lateral
    }
}

#[derive(Default)]
pub(super) struct Flock {
    last: HashMap<u64, Animal>,
    active: Vec<Animal>,
    wakes: Vec<Wake>,
    grounds: grounds::Grounds,
    seed: u64,
    epoch: u64,
    time: Option<f32>,
}
impl Flock {
    // Pose from the settled live school. The static route is only a home
    // range and may have no relationship to the current direction of travel.
    pub(super) fn review_swimmer(&self, mut cam: Camera) -> Option<Camera> {
        let mut fish = self
            .active
            .iter()
            .filter(|a| {
                a.fish.visitor.is_none()
                    && a.fish.id == SpeciesId::Clown
                    && a.p.distance_squared(cam.eye) < 18. * 18.
            })
            .collect::<Vec<_>>();
        fish.sort_by(|a, b| {
            a.p.distance_squared(cam.eye)
                .total_cmp(&b.p.distance_squared(cam.eye))
        });
        for a in fish {
            let length = a.fish.length;
            let lateral = a.dir.cross(Vec3::Y).normalize_or_zero();
            let focal = a.p - a.dir * length * 0.038;
            let distance = (length * 1.65).max(1.);
            for sign in [-1., 1.] {
                let eye = focal + lateral * distance * sign;
                if eye.y > -0.6
                    || !(0..8).all(|i| {
                        let q = eye.lerp(focal, i as f32 / 8.);
                        terrain::safe(q) && clearance::clear(q, 0.17)
                    })
                {
                    continue;
                }
                cam.look(eye, focal);
                cam.fov = 2. * (length * 0.59 / distance).atan().to_degrees();
                eprintln!(
                    "Velocity probe: live clownfish at {:?}, camera {:?}, fov {}",
                    a.p, eye, cam.fov
                );
                return Some(cam);
            }
        }
        None
    }
    pub(super) fn shoal_view(
        &self,
        mut cam: Camera,
        avoid: Option<u64>,
    ) -> Option<(Camera, usize, u64)> {
        let mut schools = Vec::new();
        let mut pos = 0;
        while pos < self.active.len() {
            let head = &self.active[pos];
            let end = self.active[pos..]
                .iter()
                .take_while(|a| a.family == head.family)
                .count()
                + pos;
            let members = &self.active[pos..end];
            if members.len() >= 26 && head.fish.id == SpeciesId::Sardine {
                let center = members.iter().map(|f| f.p).sum::<Vec3>() / members.len() as f32;
                let course = members
                    .iter()
                    .map(|f| f.dir)
                    .sum::<Vec3>()
                    .with_y(0.)
                    .normalize_or(Vec3::Z);
                let d =
                    cam.eye.distance(center) + if Some(head.family) == avoid { 200. } else { 0. };
                schools.push((d, center, course, members, head.family));
            }
            pos = end;
        }
        schools.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, p, course, members, key) in schools {
            for a in [1.57f32, -1.57, 2.32, -2.32, 0.8, -0.8, 3.14, 0.] {
                let axis = course.cross(Vec3::Y) * a.sin() + course * a.cos();
                for d in [5.7, 4.6, 7.9] {
                    let eye = p + (axis + Vec3::Y * if p.y < -4. { 0.21 } else { -0.19 }) * d;
                    if eye.y > -0.87
                        || !free(eye, 0.49)
                        || !(1..11).all(|j| free(eye.lerp(p, j as f32 / 12.), 0.12))
                    {
                        continue;
                    }
                    cam.look(eye, p + course * 0.47);
                    cam.fov = 54.;
                    cam.float = false;
                    return Some((cam, members.len(), key));
                }
            }
        }
        None
    }
    pub(super) fn neighbors(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.active.iter().map(|a| (a.p, Animal::radius(&a.fish)))
    }
    pub fn step<'a>(
        &mut self,
        cam: Camera,
        actors: impl Iterator<Item = &'a Swimmer>,
    ) -> &[Animal] {
        let seed = world::active().seed;
        let epoch = memory::epoch();
        if self.epoch != epoch || self.seed != seed {
            self.epoch = epoch;
            self.last.clear();
            self.time = None;
            self.grounds = grounds::Grounds::default();
        }
        let elapsed = cam.t - self.time.replace(cam.t).unwrap_or(cam.t);
        if self.seed != seed || elapsed < 0. || elapsed > 3. {
            self.last.clear();
            self.seed = seed;
        }
        self.active.clear();
        self.wakes.clear();
        let refresh = self.grounds.refresh(cam, seed);
        self.wakes.extend_from_slice(self.grounds.wakes());
        // A baited patch attracts a small transient family. These swimmers
        // use the same clearance, pursuit and motion as the wild fish.
        let bait = fishery::drift();
        let mut school = Vec::new();
        if let Some(d) = bait {
            for i in 0..d.count {
                let key = world::mix(d.key ^ (i as u64 + 3111));
                school.push(Swimmer {
                    visitor: None,
                    id: SpeciesId::Sardine,
                    dolphin: false,
                    lagoon_ray: false,
                    lantern: false,
                    pigment: key as u32,
                    center: d.pos - Vec3::Y * 0.64,
                    angle: unit(key, 11) * 6.283,
                    radius: 1.6,
                    speed: 0.41,
                    length: 0.22 + 0.13 * unit(key, 41),
                });
            }
        }
        for (s, home) in actors
            .map(|s| (s, None))
            .chain(school.iter().map(|s| (s, None)))
            .chain(
                self.grounds
                    .residents
                    .iter()
                    .map(|(s, home)| (s, Some(*home))),
            )
        {
            if s.center.distance_squared(cam.eye) > (88. + s.radius + s.length).powi(2) {
                continue;
            }
            let family = Animal::family(s);
            let key = world::mix(family ^ (s.pigment as u64));
            if !quarry::fish_alive(key) {
                self.last.remove(&key);
                continue;
            }
            if let Some(mut a) = self.last.get(&key).copied().or_else(|| {
                Animal::birth(s, key, family, cam.t, |q, r| {
                    self.active
                        .iter()
                        .rev()
                        .take_while(|a| a.family == family)
                        .all(|a| {
                            a.p.distance_squared(q) > ((s.length + a.fish.length) * 0.54).powi(2)
                        })
                        && free(q, r)
                })
            }) {
                a.settle(home);
                if a.hunter() || a.fish.length > 1.12 || a.guarding() {
                    self.wakes.push(Wake::from(&a));
                }
                self.active.push(a);
            }
        }
        self.last.clear();
        if let Some(d) = bait {
            fishery::sight(
                self.active
                    .iter()
                    .filter(|a| a.hunter() && a.fish.length > 1.15)
                    .map(|a| a.p)
                    .filter(|q| q.distance_squared(d.pos) < 55.)
                    .min_by(|p, q| {
                        p.distance_squared(d.pos)
                            .total_cmp(&q.distance_squared(d.pos))
                    }),
            );
        }
        // A one-dimensional broad phase removes distant encounters cheaply.
        self.wakes
            .sort_unstable_by(|a, b| a.p.x.total_cmp(&b.p.x).then_with(|| a.key.cmp(&b.key)));
        let extent = 8.4 + self.wakes.iter().map(|w| w.length).fold(0., f32::max);
        let dt = elapsed.clamp(0., 0.095);
        if world::active().generator >= 5 {
            memory::update(seed, dt, refresh, |book, tick| {
                experience::observe(&mut self.active, &self.grounds, cam, book, tick);
            });
        }
        // Siblings come from the same contiguous emission batch. Evaluate the
        // entire family against one snapshot so iteration order cannot bias it.
        let mut start = 0;
        while start < self.active.len() {
            let mut end = start + 1;
            while end < self.active.len() && self.active[end].family == self.active[start].family {
                end += 1;
            }
            for &a in &self.active[start..end] {
                let mut b = a;
                if b.hunter() && (dt > 0. || b.check == 0.) {
                    b.scan(&self.active, dt, free);
                }
                if b.home.is_some() {
                    if b.probe <= dt {
                        b.inspect(&self.active);
                    }
                } else if refresh || b.check == 0. {
                    b.site = self.grounds.target(&b, free);
                }
                let radius = extent + b.fish.length;
                let from = self.wakes.partition_point(|w| w.p.x < b.p.x - radius);
                let to = self.wakes.partition_point(|w| w.p.x <= b.p.x + radius);
                if b.advance(
                    &self.active[start..end],
                    &self.wakes[from..to],
                    cam,
                    dt,
                    free,
                ) {
                    self.last.insert(b.key, b);
                }
            }
            start = end;
        }
        self.active.retain_mut(|a| {
            if let Some(new) = self.last.get(&a.key) {
                *a = *new;
                true
            } else {
                false
            }
        });
        quarry::begin_school();
        for a in &self.active {
            if a.p.distance_squared(cam.eye) > 40. * 40. {
                continue;
            }
            let s = a.fish;
            let name = if let Some(k) = s.visitor {
                VISITORS[k as usize]
            } else if s.dolphin {
                "Dolphin"
            } else if s.lagoon_ray {
                "Spotted ray"
            } else if s.lantern {
                "Lanternfish"
            } else {
                [
                    "Sardine",
                    "Bream",
                    "Clownfish",
                    "Blue tang",
                    "Yellow tang",
                    "Moorish idol",
                    "Bonito",
                    "Grouper",
                    "Shark",
                    "Whale",
                    "Manta ray",
                    "Orca",
                    "Megalodon",
                ][s.id.index()]
            };
            let shark =
                s.visitor.is_none() && matches!(s.id, SpeciesId::Shark | SpeciesId::Megalodon);
            quarry::swimmer(a.key, a.p, a.dir, s.length, name, shark);
        }
        self.trace_hunts(cam, elapsed);
        static TRACE_RUN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *TRACE_RUN.get_or_init(|| std::env::var_os("MOONVEIL_RUN_LOG").is_some())
            && (refresh || elapsed == 0. || (cam.t * 5.).fract() < 0.17)
        {
            if let Some((shot, n, key)) = self.shoal_view(cam, None) {
                eprintln!(
                    "Bait camera {n} {:?} {:?} {} {key} range {:.2}",
                    shot.eye,
                    shot.eye + 5.8 * shot.dir(),
                    cam.t,
                    cam.eye.distance(shot.eye)
                );
            }
        }
        static TRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *TRACE.get_or_init(|| std::env::var_os("MOONVEIL_FLOCK_LOG").is_some()) {
            let mut counts = [0usize; 13];
            let mut lamps = 0;
            let mut failed = 0;
            let mut total = Vec3::ZERO;
            for a in &self.active {
                counts[a.fish.id.index()] += 1;
                if !free(a.p, Animal::radius(&a.fish)) {
                    failed += 1;
                }
                if a.fish.lantern {
                    lamps += 1;
                    total += a.p;
                }
            }
            eprintln!(
                "Flock {:.2} count {:?} lamps {} blocked {} center {:?}",
                cam.t,
                counts,
                lamps,
                failed,
                total / lamps.max(1) as f32
            );
        }
        &self.active
    }
    pub fn seek(&self, cam: Camera, which: usize, remote: bool) -> Option<Camera> {
        let kind = *fauna::ALL.get(which)?;
        let local: Vec<_> = self
            .active
            .iter()
            .copied()
            .filter(|a| a.fish.visitor == Some(kind))
            .collect();
        // An animal in the active ring is not necessarily visible. A narrow
        // ledge, the sea surface or the very edge of the chart can occlude
        // all camera angles. Exhaust its viewpoints before searching outward.
        if let Some(view) = Self::frame_visitor(cam, which, local, remote) {
            return Some(view);
        }
        if remote {
            let x = (cam.eye.x / 64.).floor() as i32;
            let z = (cam.eye.z / 64.).floor() as i32;
            for range in 0i32..=31 {
                let mut options = vec![];
                for i in (x - range).max(-16)..=(x + range).min(15) {
                    for j in (z - range).max(-16)..=(z + range).min(15) {
                        if (i - x).abs().max((j - z).abs()) != range {
                            continue;
                        }
                        let Some(s) = kind.resident(i, j) else {
                            continue;
                        };
                        // The current streamed poses have already been tried.
                        // Never send the diver back to their predicted homes.
                        if s.center.distance_squared(cam.eye) < 42. * 42.
                            || self.active.iter().any(|a| {
                                a.fish.visitor == Some(kind) && a.fish.pigment == s.pigment
                            })
                        {
                            continue;
                        }
                        let f = Animal::family(&s);
                        if let Some(a) =
                            Animal::birth(&s, world::mix(f ^ s.pigment as u64), f, cam.t, free)
                        {
                            options.push(a);
                        }
                    }
                }
                if let Some(view) = Self::frame_visitor(cam, which, options, true) {
                    return Some(view);
                }
            }
        }
        None
    }
    fn frame_visitor(
        mut cam: Camera,
        which: usize,
        mut options: Vec<Animal>,
        remote: bool,
    ) -> Option<Camera> {
        options.sort_by(|a, b| {
            a.p.distance_squared(cam.eye)
                .total_cmp(&b.p.distance_squared(cam.eye))
        });
        for a in options {
            let cross = a.dir.cross(Vec3::Y).normalize_or_zero();
            let size = a.fish.length;
            let reach = (size * if which == 3 { 1.91 } else { 1.57 }).max(2.01);
            let dive = if which >= 5 { 0.42 } else { 0.07 };
            for (side, rise, head) in [
                (cross, dive, 0.39),
                (-cross, dive, 0.4),
                (cross, -0.15, 0.2),
                (-cross, -0.18, 0.17),
                (cross, 0.94, -0.25),
                (-cross, 0.94, -0.25),
                (cross, -1.04, 0.32),
                (-cross, -1.04, 0.32),
                (a.dir, 0.11, 0.02),
                (-a.dir, -0.1, 0.1),
            ] {
                let eye = a.p + (side + head * a.dir + Vec3::Y * rise).normalize_or_zero() * reach;
                let focus = a.p + a.dir * size * 0.11;
                if !free(eye, 0.67) || !(1..12).all(|i| free(eye.lerp(focus, i as f32 / 12.), 0.23))
                {
                    continue;
                }
                cam.look(eye, focus);
                cam.fov = (2.
                    * (size * if which == 3 { 0.81 } else { 0.672 } / reach)
                        .atan()
                        .to_degrees())
                .clamp(24., 58.);
                if world::can_swim(cam, &[]) {
                    if std::env::var_os("MOONVEIL_FLOCK_LOG").is_some() {
                        eprintln!(
                            "Resident camera {} {:?} subject {:?} {:.1} local {}",
                            VISITORS[which], eye, a.p, cam.fov, !remote
                        );
                    }
                    return Some(cam);
                }
            }
        }
        None
    }
    pub fn watch(&self, mut cam: Camera, giant: bool, remote: bool) -> Option<Camera> {
        let mut list: Vec<_> = self
            .active
            .iter()
            .filter(|a| {
                if a.fish.visitor.is_some() {
                    return false;
                }
                if giant {
                    matches!(a.fish.id, SpeciesId::Megalodon | SpeciesId::Whale)
                } else {
                    a.fish.lantern
                }
            })
            .collect();
        let mut distant = vec![];
        if list.is_empty() && remote {
            if giant {
                let (x, z) = (
                    (cam.eye.x / 64.).floor() as i32,
                    (cam.eye.z / 64.).floor() as i32,
                );
                for range in 1i32..=5 {
                    for i in (x - range).max(-16)..=(x + range).min(15) {
                        for j in (z - range).max(-16)..=(z + range).min(15) {
                            if (i - x).abs().max((j - z).abs()) != range {
                                continue;
                            }
                            visitors(&mut distant, i, j);
                        }
                    }
                    if distant
                        .iter()
                        .filter(|s| {
                            s.visitor.is_none()
                                && matches!(s.id, SpeciesId::Whale | SpeciesId::Megalodon)
                        })
                        .count()
                        >= 3
                    {
                        break;
                    }
                }
            } else {
                if let Some(d) = ruins::districts(world::active().seed)
                    .into_iter()
                    .min_by_key(|d| d.court.distance_squared(cam.eye) as i32)
                {
                    let p = d.court + d.along * 3.8;
                    visitors(
                        &mut distant,
                        (p.x / 64.).floor() as i32,
                        (p.z / 64.).floor() as i32,
                    );
                }
            }
        }
        let candidates: Vec<_> = distant
            .iter()
            .filter(|s| {
                if s.visitor.is_some() {
                    return false;
                }
                if giant {
                    matches!(s.id, SpeciesId::Whale | SpeciesId::Megalodon)
                } else {
                    s.lantern
                }
            })
            .filter_map(|s| {
                let f = Animal::family(s);
                Animal::birth(s, world::mix(f ^ s.pigment as u64), f, cam.t, free)
            })
            .collect();
        list.extend(candidates.iter());
        list.sort_by(|a, b| {
            a.p.distance_squared(cam.eye)
                .total_cmp(&b.p.distance_squared(cam.eye))
        });
        for a in list {
            let d = if giant { a.fish.length * 1.42 } else { 3.4 };
            let cross = a.dir.cross(Vec3::Y).normalize_or_zero();
            for side in [cross, -cross, a.dir, -a.dir] {
                let eye = a.p + (side + 0.23 * a.dir + Vec3::Y * 0.12) * d;
                if free(eye, 0.56) && (1..9).all(|i| free(eye.lerp(a.p, i as f32 / 9.), 0.14)) {
                    cam.look(eye, a.p + a.dir * (d * 0.16));
                    cam.fov = if giant { 50. } else { 48. };
                    if world::can_swim(cam, &[]) {
                        if std::env::var_os("MOONVEIL_FLOCK_LOG").is_some() {
                            eprintln!(
                                "Wildlife camera {:?} subject {:?} distance {:.1} local {}",
                                a.fish.id, a.p, d, !remote
                            );
                        }
                        return Some(cam);
                    }
                }
            }
        }
        None
    }
}

// Use the same integrator as the draw pass, with a synthetic enclosing reef so
// the test can track exact penetration, depth change, cohesion, and steering.
#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn camera() -> Camera {
        Camera {
            eye: Vec3::splat(80.),
            yaw: 0.,
            pitch: 0.,
            fov: 65.,
            t: 0.,
            rain: 0.,
            day: 1.,
            band: -100.,
            float: false,
            motion: Default::default(),
            sky: Default::default(),
        }
    }
    pub(super) fn body(k: u32) -> Animal {
        let fish = Swimmer {
            visitor: None,
            id: SpeciesId::Sardine,
            lantern: true,
            dolphin: false,
            lagoon_ray: false,
            center: vec3(0., -12. + (k as f32 * 5.).sin() * 0.5, 0.),
            radius: 4.6,
            length: 0.41,
            speed: 0.27,
            angle: k as f32,
            pigment: k,
        };
        let f = Animal::family(&fish);
        Animal::birth(&fish, world::mix(f ^ k as u64), f, 2., |_, _| true).unwrap()
    }

    #[test]
    fn dolphins_and_sharks_intercept_then_release_a_real_swimming_school() {
        for dolphin in [true, false] {
            let mut predator = body(117);
            predator.fish.dolphin = dolphin;
            predator.fish.id = if dolphin {
                SpeciesId::Orca
            } else {
                SpeciesId::Shark
            };
            predator.fish.radius = 7.;
            predator.fish.length = 2.2;
            predator.fish.center = vec3(-6., -12., 0.);
            predator.rate = 2.1;
            predator.p = vec3(-9., -12., 0.);
            predator.dir = Vec3::X;
            let mut prey = (1..=14).map(body).collect::<Vec<_>>();
            for b in &mut prey {
                b.dir = Vec3::Z;
            }
            let mut cam = camera();
            let mut closed = predator;
            closed.scan(&prey, 0.04, |_, _| false);
            assert!(!closed.tracking(), "No tracking through a solid wall");
            let mut first = None;
            let mut nearest = 99f32;
            let mut rate = 0f32;
            let mut flash = 0usize;
            let mut recovered = false;
            let mut jaw = 0f32;
            for frame in 0..600 {
                let dt = 1. / 60.;
                cam.t = frame as f32 * dt;
                let wake = Wake::from(&predator);
                predator.scan(&prey, dt, |_, _| true);
                if predator.tracking() && first.is_none() {
                    first = Some(frame);
                }
                if !predator.tracking() && first.is_some() {
                    recovered = true;
                }
                assert!(predator.advance(&[], &[wake], cam, dt, |_, _| true));
                let before = prey.clone();
                for a in &mut prey {
                    assert!(a.advance(&before, &[wake], cam, dt, |_, _| true));
                    nearest = nearest.min(a.p.distance(predator.p));
                }
                flash = flash.max(prey.iter().filter(|a| a.startle.length() > 0.25).count());
                rate = rate.max(predator.speed);
                jaw = jaw.max(predator.stroke.jaw);
                assert!(predator.dir.is_normalized() && predator.p.is_finite());
            }
            eprintln!("Chase dolphin={dolphin} lock={first:?} shortest separation {nearest:.2} m, burst {rate:.2} m/s, {flash} escaping, jaw {jaw:.2}, recovered={recovered}");
            assert!(first.is_some() && recovered && nearest < 4. && rate > 2.7 && flash >= 3);
        }
    }

    #[test]
    fn hunters_ignore_juvenile_rays_turtles_and_each_other() {
        let mut shark = body(10);
        shark.fish.id = SpeciesId::Shark;
        shark.fish.length = 2.6;
        shark.dir = Vec3::X;
        shark.p = vec3(-7., -12., 0.);
        let mut other = body(11);
        let mut ray = body(12);
        let mut dolphin = body(13);
        other.fish.visitor = Some(fauna::Kind::Hawksbill);
        ray.fish.lagoon_ray = true;
        dolphin.fish.dolphin = true;
        dolphin.fish.id = SpeciesId::Orca;
        shark.scan(&[other, ray, dolphin], 0.04, |_, _| true);
        assert!(!shark.tracking());
    }

    #[test]
    fn visitors_can_dive_coast_and_return_without_spinning_into_surface() {
        for k in fauna::ALL {
            let mut a = body(19);
            a.fish.visitor = Some(k);
            a.fish.id = k.id();
            a.rate = if k == fauna::Kind::Angler { 0.35 } else { 1.2 };
            a.fish.length = 1.;
            a.fish.center = vec3(0., -5.2, 0.);
            a.p = a.fish.center;
            let mut cam = camera();
            let mut high = -100_f32;
            let mut low = 0_f32;
            let mut top = 0_f32;
            let mut slow = 100_f32;
            let mut previous = a.stroke.time;
            for j in 0..1500 {
                cam.t = j as f32 * 0.04;
                assert!(a.advance(&[], &[], cam, 0.04, |p, r| p.y + r < -0.72
                    && p.y - r > -16.));
                high = high.max(a.p.y);
                low = low.min(a.p.y);
                top = top.max(a.speed);
                slow = slow.min(a.speed);
                assert!(a.dir.is_normalized() && a.p.is_finite() && a.stroke.time > previous);
                previous = a.stroke.time;
            }
            eprintln!("Visitor {k:?} {low:.2}..{high:.2}m speed {slow:.2}..{top:.2}");
            assert!(high - low > 0.25 && top - slow > 0.1);
        }
    }
    #[test]
    fn a_dolphin_pod_flanks_a_moving_target_and_breaks_lost_sight() {
        let mut pod = [body(41), body(42), body(43)];
        let mut fish = body(13);
        fish.p = vec3(7., -8., 0.);
        fish.dir = Vec3::X;
        for (i, a) in pod.iter_mut().enumerate() {
            a.p = vec3(-5., -8., 0.);
            a.fish.center = a.p;
            a.dir = Vec3::X;
            a.fish.id = SpeciesId::Orca;
            a.fish.dolphin = true;
            a.fish.length = if i == 1 { 1.64 } else { 2.1 };
            a.scan(&[fish], 0.03, |_, _| true);
            assert!(a.tracking());
        }
        let mut turns = [Vec3::ZERO; 3];
        for (i, a) in pod.into_iter().enumerate() {
            let mut guide = a;
            let mut speed = 0.;
            guide.chase(&pod, &mut turns[i], &mut speed, 0.03);
            assert!(speed > 1.);
            for _ in 0..5 {
                guide.scan(&[fish], 0.03, |_, _| false);
            }
            assert!(!guide.tracking());
        }
        assert!(turns[1].z * turns[2].z < 0.);
        assert!(turns[0].y < turns[1].y);
    }

    #[test]
    fn a_lure_brings_in_small_fish_until_they_spot_an_ambush() {
        let mut small = body(1);
        small.p = vec3(0., -8., 0.);
        small.dir = Vec3::X;
        let mut angler = body(4);
        angler.fish.visitor = Some(fauna::Kind::Angler);
        angler.fish.length = 0.85;
        angler.p = small.p + Vec3::X * 2.64;
        angler.dir = Vec3::NEG_X;
        let (fear, attraction) = small.evade(&[Wake::from(&angler)], 0.03);
        assert!(fear.length() < 0.01 && attraction.x > 0.);
        let moray = Wake::moray(small.p + Vec3::X * 1.14, Vec3::NEG_X, 0.94);
        let (escape, _) = small.evade(&[moray], 0.03);
        assert!(escape.x < -0.1);
        for _ in 0..150 {
            small.evade(&[], 0.03);
        }
        assert!(small.startle.length() < 0.01);
    }

    #[test]
    fn a_rejected_endpoint_does_not_become_a_cached_clearance() {
        // At high frame rates adjacent blocked steps may round to the
        // exact same f32 coordinates while a swimmer banks away.
        let mut a = body(23);
        a.probe = 0.5;
        a.check = 0.5;
        let mut trial = a;
        let dt = 1. / 120.;
        assert!(trial.advance(&[], &[], camera(), dt, |_, _| true));
        let blocked = trial.p;
        let before = a.p;
        assert_ne!(before, blocked);
        a.clear_step = 0.;
        a.clear_center = blocked;
        assert!(a.advance(&[], &[], camera(), dt, |p, _| p != blocked));
        assert_eq!(a.p, before);
    }

    #[test]
    fn an_otter_takes_breaks_between_feeding_dives() {
        let mut otter = body(6);
        otter.fish.visitor = Some(fauna::Kind::Otter);
        let patch = otter.p + Vec3::NEG_Y * 4.3;
        otter.site = Some(patch);
        let mut dives = 0;
        let mut rests = 0;
        for step in 0..300 {
            let mut goal = otter.p;
            otter.forage(step as f32 * 0.1, &mut goal, 0.1);
            if goal.distance(patch) < 0.05 {
                dives += 1;
            }
            if goal.distance(otter.p) < 0.05 {
                rests += 1;
            }
        }
        assert!(dives > 22 && rests > 22);
    }
    #[test]
    fn school_dives_turns_regroups_and_clears_reefs() {
        let mut cam = camera();
        let mut shoal = (1..=20).map(body).collect::<Vec<_>>();
        let open = |p: Vec3, r: f32| {
            p.x.abs() + r < 5. && p.z.abs() + r < 5. && p.y + r < -8. && p.y - r > -17.
        };
        let mut lo = -12f32;
        let mut hi = lo;
        let mut heading = 0.;
        let mut depth = 0.;
        let mut radius = 0.;
        let mut turns = 0;
        for i in 0..900 {
            let snapshot = shoal.clone();
            cam.t = i as f32 / 30.;
            for a in &mut shoal {
                assert!(a.advance(&snapshot, &[], cam, 1. / 30., open));
                assert!(open(a.p, Animal::radius(&a.fish)));
                assert!(a.p.distance(a.old) < 0.12 && a.dir.is_normalized());
                lo = lo.min(a.p.y);
                hi = hi.max(a.p.y);
                if a.dir.dot(snapshot[0].dir) < -0.6 {
                    turns += 1
                }
            }
            let average = shoal.iter().map(|a| a.p).sum::<Vec3>() / 20.;
            let dir = shoal.iter().map(|a| a.dir).sum::<Vec3>() / 20.;
            heading += dir.length();
            radius += average.with_y(0.).length();
            depth += shoal.iter().map(|a| (a.p.y - average.y).abs()).sum::<f32>() / 20.;
        }
        eprintln!("30 s: depths {lo:.2}..{hi:.2}, mean alignment {:.3}, vertical spread {:.3}, mean distance to origin {:.2}, divergent turns {turns}",heading/900.,depth/900.,radius/900.);
        assert!(
            hi - lo > 2.5 && heading / 900. > 0.58 && depth / 900. > 0.18 && radius / 900. > 0.65
        );
    }
    #[test]
    fn large_sardine_school_accelerates_together_and_recovers() {
        let mut cam = camera();
        let mut school = (1..=62).map(body).collect::<Vec<_>>();
        for a in &mut school {
            a.fish.length = 0.27;
            a.rate = 0.78;
            a.speed = 0.78;
        }
        let mut events = 0;
        let mut pulsing = false;
        let mut coherent = 0;
        for i in 0..630 {
            cam.t = i as f32 / 30.;
            let snapshot = school.clone();
            let mut fast = 0;
            let mut direction = Vec3::ZERO;
            for a in &mut school {
                assert!(a.advance(&snapshot, &[], cam, 1. / 30., |_, _| true));
                assert!(a.p.distance(a.old) < 0.12 && a.dir.is_normalized());
                if a.speed > 1.92 {
                    fast += 1;
                    direction += a.dir;
                }
            }
            if fast >= 36 {
                coherent += usize::from(direction.length() > 0.61 * fast as f32);
                events += usize::from(!pulsing);
                pulsing = true;
            } else if fast < 8 {
                pulsing = false;
            }
        }
        assert!(
            events >= 2 && coherent >= 6,
            "{events} events, {coherent} aligned frames"
        );
    }

    #[test]
    fn diver_and_predator_interrupt_cruising() {
        let cam = camera();
        let a = body(6);
        let mut b = a;
        let mut c = a;
        let alarm = a.p + a.dir.cross(Vec3::Y) * 0.82;
        let mut h = cam;
        h.eye = alarm;
        let mut q = a;
        let mut shark = body(13);
        shark.fish.id = SpeciesId::Shark;
        shark.fish.length = 2.6;
        shark.p = alarm;
        shark.dir = (a.p - alarm).normalize();
        for _ in 0..10 {
            assert!(b.advance(&[], &[Wake::from(&shark)], cam, 0.04, |_, _| true));
            assert!(c.advance(&[], &[], h, 0.04, |_, _| true));
            assert!(q.advance(&[], &[], cam, 0.04, |_, _| true));
        }
        assert!(
            b.p.distance(alarm) > q.p.distance(alarm) && c.p.distance(alarm) > q.p.distance(alarm)
        );
        assert!(b.speed > q.speed && c.speed > q.speed);
    }

    #[test]
    #[ignore = "Changes the active island. Run on its own."]
    fn active_schools_over_real_stone() {
        use crate::island::{botany, discoveries, mantle, streets};
        let saved = world::active();
        for seed in [693417, 405, 2036] {
            world::activate(world::Spec {
                seed,
                ..world::DEFAULT
            });
            clearance::reset();
            let mut base = Mesh::default();
            botany::build(&mut base);
            let mut resident = Mesh::default();
            super::super::build(&mut resident, &base);
            drop((base, resident));
            let mut swimmers = vec![];
            let d = ruins::districts(seed)[0];
            let x = (d.court.x / 64.).floor() as i32;
            let z = (d.court.z / 64.).floor() as i32;
            for i in x - 1..=x + 1 {
                for j in z - 1..=z + 1 {
                    if !(-16..16).contains(&i) || !(-16..16).contains(&j) {
                        continue;
                    }
                    let mut field = botany::tile(i, j, true);
                    discoveries::populate(&mut field, i, j);
                    let mut tile = clearance::build(&field);
                    let mut plants = Mesh::default();
                    mantle::fill(&mut plants, i, j, &field);
                    tile.add_blocks(&plants.blocks);
                    tile.add_soft_blocks(&plants.soft);
                    tile.features = std::mem::take(&mut plants.features);
                    tile.features.append(&mut field.features);
                    botany::benthic::settle(&mut plants, &mut tile, &field, i, j);
                    crate::island::tidepool::settle(&mut plants, &mut tile, &field, i, j);
                    clearance::publish(i, j, tile);
                    swimmers.append(&mut field.swimmers);
                    visitors(&mut swimmers, i, j);
                }
            }
            let mut flock = Flock::default();
            let mut sample_count = 0;
            let mut lamps = 0;
            let mut min = 0f32;
            let mut max = -100f32;
            let mut tracked = std::collections::HashSet::new();
            let mut residents = std::collections::HashSet::new();
            for place in 0..3 {
                let (mut cam, _, _) = streets::visit(camera(), place, false, Some(0)).unwrap();
                assert!(world::can_swim(cam, &[]));
                for frame in 0..300 {
                    cam.t = 23. + (place * 300 + frame) as f32 / 30.;
                    let school = flock.step(cam, swimmers.iter());
                    for a in school {
                        if a.p.distance_squared(cam.eye) > 32. * 32. {
                            continue;
                        }
                        sample_count += 1;
                        tracked.insert(a.key);
                        if a.home.is_some() {
                            residents.insert(a.key);
                        }
                        assert!(
                            free(a.p, Animal::radius(&a.fish)),
                            "seed {seed}, place {place}, {:?} at {:?}",
                            a.fish.id,
                            a.p
                        );
                        if a.fish.lantern && place == 0 {
                            lamps += 1;
                            min = min.min(a.p.y);
                            max = max.max(a.p.y);
                        }
                    }
                }
            }
            eprintln!("Survey {seed} individuals {} residents {} positions {sample_count} lantern positions {lamps} depth {min:.1}..{max:.1}",tracked.len(),residents.len());
            assert!(lamps > 1000 && max - min > 1.1 && tracked.len() > 12);
        }
        clearance::reset();
        world::activate(saved);
    }
}
