//! One ambient wrasse uses the slim sardine skeleton. It can only swim out
//! of a coral when a client approaches. It never enters the process list.
use super::*;

pub(super) struct Cleaner {
    client: Option<u32>,
    coral: Vec3,
    pos: Vec3,
    dir: Vec3,
    side: f32,
    time: f32,
    strike: f32,
}

impl World {
    pub(super) fn tend_station(&mut self, dt: f32) {
        if !self.lanterns_on || self.cleaner_style.cap==0 {
            self.cleaner = None;
            return;
        }
        let eligible = |f: &Fish| {
            f.visit == Visit::Clean
                && f.visible(self.density)
                && f.state == State::Roaming
                && f.burst <= 0.
                && f.bite.is_none()
        };
        if self.cleaner.is_none() {
            let Some(client) = self.fish.iter().find(|f| eligible(f) && f.contact > 0.15) else {
                return;
            };
            let Some(home) = self.obstacles.iter().filter(|o| o.coral).min_by(|a, b| {
                a.pos
                    .distance_squared(client.goal)
                    .total_cmp(&b.pos.distance_squared(client.goal))
            }) else {
                return;
            };
            if client.pos.distance(home.pos) > 4. {
                return;
            }
            let delta = client.pos - home.pos;
            let side = if client.fwd.cross(client.up()).dot(delta) > 0. {
                -1.
            } else {
                1.
            };
            self.cleaner = Some(Cleaner {
                client: Some(client.id),
                coral: home.pos,
                pos: home.pos,
                dir: delta.try_normalize().unwrap_or(Vec3::X),
                side,
                time: 0.,
                strike: 0.,
            });
        }
        let c = self.cleaner.as_mut().unwrap();
        c.time += dt;
        let client = c.client.and_then(|id| {
            self.fish.iter().find(|f| {
                f.id == id
                    && eligible(f)
                    && f.contact > 0.06
                    && f.pos.distance_squared(c.coral) < 16.
            })
        });
        let (target, facing, strike) = if let Some(f) = client {
            let up = f.up();
            let right = f.fwd.cross(up) * c.side;
            let scale = f.shown_len(self.fish_scale);
            let wave = (c.time * 3.7).sin();
            let pulse = (c.time * 2.5).fract();
            let peck = smoothstep(0.05, 0.31, pulse) * smoothstep(0.72, 0.44, pulse);
            let spot = f.pos
                + scale
                    * (f.fwd * (0.16 + 0.12 * wave)
                        + up * (0.06 + 0.07 * (c.time * 4.6).cos())
                        + right * 0.095);
            let facing = (f.fwd * 0.53 - right + up * 0.13).normalize_or_zero();
            let target = spot - facing * (0.22 + 0.065 * (1. - peck)) * self.fish_scale * self.cleaner_style.scale();
            let near = smoothstep(0.44, 0.09, c.pos.distance(target));
            (target, facing, peck * near)
        } else {
            c.client = None;
            let back = c.coral - c.pos;
            if back.length_squared() < 0.008 {
                self.cleaner = None;
                return;
            }
            (c.coral, back.normalize(), 0.)
        };
        let step = target - c.pos;
        let look = if step.length_squared() > 0.25 {
            step.normalize()
        } else {
            step.try_normalize()
                .unwrap_or(facing)
                .lerp(facing, smoothstep(0.5, 0.2, step.length()))
        };
        let steering = if c.dir.dot(look) < -0.86 {
            c.dir.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X)
        } else {
            look
        };
        c.dir = c
            .dir
            .lerp(steering, damp(13., dt))
            .try_normalize()
            .unwrap_or(facing);
        c.pos += (step * damp(17., dt)).clamp_length_max(2.7 * dt);
        c.strike = strike;
    }
}

impl Cleaner {
    pub(super) fn draw(&self, scale: f32) -> FishInstance {
        let t = self.time;
        let mut fish = FishInstance::new(
            self.pos,
            self.dir,
            Vec3::Y,
            0.44 * scale,
            [t * 13., 0.68, 0.17 * (t * 6.).sin(), t * 10.],
            [1., 1., 1., -2.],
        );
        let jaw = idle_jaw(SpeciesId::Sardine, 9182, t, 0.45);
        fish.bite = [jaw.max(0.92 * self.strike); 2];
        fish.identify(SpeciesId::Sardine, 9182, 720., t);
        fish
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wrasse_tends_a_single_client_then_retires_without_process_side_effects() {
        let scene = crate::scene::env::build(7);
        let coral = scene.obstacles.iter().find(|o| o.coral).unwrap().pos;
        let mut world = World::new(123, 1.78, scene.obstacles, scene.anemone);
        let e = ProcEntry {
            key: "reef".into(),
            name: "reef".into(),
            detail: String::new(),
            category: Category::Office,
            school: false,
            mem_mb: 30.,
            cpu: 0.,
            procs: 1,
            pid: 1,
            conns: 0,
            countries: vec![],
            fresh: vec![],
        };
        world.spawn(e, false, None);
        let f = &mut world.fish[0];
        f.species = SpeciesId::Idol;
        f.pos = coral + Vec3::Y;
        f.fwd = Vec3::X;
        f.len = 1.;
        f.state = State::Roaming;
        f.goal = f.pos;
        f.contact = 1.;
        f.visit = Visit::Clean;
        world.tend_station(0.033);
        assert!(world.cleaner.is_none());
        world.show_lanterns(true);
        let mut open = 0.0_f32;
        for _ in 0..120 {
            world.tend_station(1. / 60.);
            let c = world.cleaner.as_ref().unwrap();
            assert!(c.dir.is_normalized());
            open = open.max(c.draw(1.).bite[0]);
        }
        assert!(open > 0.8);
        assert_eq!(
            world.fish_instances()[SpeciesId::Sardine.index()].len(),
            lantern::COUNT + 1
        );
        world.fish[0].visit = Visit::Cruise;
        for _ in 0..120 {
            world.tend_station(1. / 60.)
        }
        assert!(world.cleaner.is_none());
        assert_eq!(world.fish.len(), 1);
    }
}
