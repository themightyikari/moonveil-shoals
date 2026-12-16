//! Decorative fish share a sardine rig. Keep their paths and capture state
//! separate so they cannot affect process counts or acquire network labels.
use super::*;

pub(super) const COUNT: usize = 7;
#[derive(Default, Clone, Copy)]
pub(super) struct Lantern {
    pos: Vec3,
    fwd: Vec3,
    length: f32,
    beat: f32,
    bite: Option<Bite>,
}

impl Lantern {
    pub(super) fn end_meal(&mut self) {self.bite=None;}

    pub(super) fn update(&mut self, t: f32, index: usize, scale: f32, dt: f32, cove: bool) {
        let k = index as f32;
        // Small independent groups travel the central channel and the far
        // side of the arch. The analytical tangent keeps their noses on course.
        let (origin, rx, rz, phase) = if !cove {
            (Vec3::new(0., -1.52, 1.15), 7.6, 1.8, t * 0.152 + k * 0.158 - 1.25)
        } else if index < 4 {
            (Vec3::new(-0.9, -0.55, -2.6), 4.8, 4.2, t * (TAU * 1_129. / 32768.) + k * 0.265 - 1.25)
        } else {
            (Vec3::new(7.4, 0.35, -26.4), 3.6, 3.45, t * (TAU * 1_364. / 32768.) + k * 0.32)
        };
        self.pos = origin + Vec3::new(
            rx * phase.sin(),
            0.42 * (phase * 2.).sin() + 0.46 * (k * 2.4).cos(),
            rz * phase.cos() + 0.25 * k.sin(),
        );
        self.fwd = Vec3::new(rx * phase.cos(), 0.84 * (phase * 2.).cos(), -rz * phase.sin()).normalize();
        self.length = (0.90 + 0.25 * (k * 3.4).cos()) * scale;
        self.beat = t * (6.1 + 0.25 * k.sin()) + k;
        if let Some(strike) = &mut self.bite {
            strike.age += dt;
            if strike.age >= strike.duration {
                self.bite = None;
            }
        }
    }
    #[cfg(test)]
    pub(super) fn center(&self) -> Vec3 {self.pos}
    fn mouth(&self) -> Vec3 {
        self.pos + self.fwd * (self.length * 0.50)
    }
    pub(super) fn draw(&self, t: f32, i: usize) -> FishInstance {
        let mut fish = FishInstance::new(
            self.pos,
            self.fwd,
            Vec3::Y,
            self.length,
            [self.beat, 0.72 + 0.21 * (self.beat * 0.45).sin(), 0., t * 3.8 + i as f32],
            [0.07, 0.28, 0.46, -1.],
        );
        let rest = idle_jaw(SpeciesId::Sardine, 3703 + i as u32, t, 0.26);
        fish.bite = [rest.max(self.bite.map_or(0., Bite::opening)); 2];
        fish.identify(SpeciesId::Sardine, 3703 + i as u32, t, t);
        fish
    }
    pub(super) fn eat(&mut self, index: usize, b: &mut Bubble) {
        let bite = Bite::new(b.pos, self.length);
        self.bite = Some(bite);
        b.kind = BubbleKind::Lantern(index);
        b.life = bite.duration * 0.55;
        b.age = 0.;
    }
    pub(super) fn close_to(&self, b: &Bubble) -> bool {
        self.bite.is_none() && self.mouth().distance_squared(b.pos) < (0.11 + self.length * 0.104 + b.r * 0.55).powi(2)
    }
    pub(super) fn follow(&self, b: &mut Bubble) -> Option<Vec3> {
        let mouth = self.mouth();
        if let Some(bite) = self.bite {
            b.pos = (bite.origin + b.vel * b.age).lerp(mouth, smoothstep(0., 0.86, b.age / b.life));
            if b.age < b.life {
                return None;
            }
        }
        b.pop = 1.;
        Some(mouth)
    }
}
impl World {
    pub fn show_lanterns(&mut self, on: bool) {
        if on != self.lanterns_on {
            self.lanterns_on = on;
            for (i, fish) in self.lanterns.iter_mut().enumerate() {
                fish.bite = None;
                fish.update(self.time, i, self.fish_scale*self.lantern_style.scale(), 0., self.routes.is_some());
            }
            self.bubbles.retain(|b| !matches!(b.kind, BubbleKind::Lantern(_)));
        }
    }
    pub fn feed_lantern(&mut self, cam: &Camera, point: Vec2, screen: Vec2, behind: Option<u32>) -> bool {
        if !self.lanterns_on {
            return false;
        }
        let mut depth = behind
            .and_then(|id| self.fish_by_id(id))
            .and_then(|f| cam.project(f.pos, screen.x, screen.y))
            .map_or(f32::INFINITY, |(_, d)| d);
        let mut best = None;
        for (i, f) in self.lanterns.iter().take(self.lantern_style.cap as usize).enumerate() {
            let Some((at, z)) = cam.project(f.pos, screen.x, screen.y) else {
                continue;
            };
            if z >= depth {
                continue;
            }
            let along = Vec2::new(f.fwd.dot(cam.right()), -f.fwd.dot(cam.up()));
            let axis = along.try_normalize().unwrap_or(Vec2::X);
            let extent = f.length * screen.y / (2. * z * (cam.fov_y * 0.5).tan());
            let dx = (point - at).dot(axis) / (0.56 * extent * along.length()).max(8.);
            let dy = (point - at).perp_dot(axis) / (0.125 * extent).max(6.);
            if dx * dx + dy * dy <= 1. {
                best = Some(i);
                depth = z;
            }
        }
        let Some(i) = best else { return false };
        let start = self.bubbles.len();
        self.feed(self.lanterns[i].pos);
        let f = &mut self.lanterns[i];
        if f.bite.is_none() {
            if let Some(b) = self.bubbles[start..].iter_mut().find(|b| b.kind == BubbleKind::Food) {
                b.pos = f.mouth() + f.fwd * 0.17;
                b.vel = f.fwd * 0.23;
                f.eat(i, b);
            }
        }
        true
    }
}

#[test]
fn lanternfish_take_a_flake_and_do_not_add_processes() {
    let mut w = World::new(8, 1.778, vec![], Vec3::ZERO);
    w.show_lanterns(true);
    let cam = Camera::new(1.778, 0.);
    let (p, _) = cam.project(w.lanterns[4].pos, 1280., 720.).unwrap();
    assert!(w.feed_lantern(&cam, p, Vec2::new(1280., 720.), None));
    for _ in 0..11 {
        w.update(1. / 60., &mut |_| 0);
    }
    assert!(w.lanterns.iter().enumerate().any(|(i, f)| f.draw(w.time, i).bite[0] > 0.9));
    assert!(w.fish.is_empty());
    w.show_lanterns(false);
    assert!(!w.bubbles.iter().any(|b| matches!(b.kind, BubbleKind::Lantern(_))));
}
