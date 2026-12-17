//! A north-up chart. Display and picking share the same 272-pixel chart crop.
use super::*;

#[derive(Default)]
pub(super) struct Chart {
    origin: Vec2,
    side: f32,
    pointer: Vec2,
    last_move: Option<Instant>,
    first: Option<(Instant, Vec2, bool)>,
    roost: Option<Vec2>,
    notice: &'static str,
}

fn project(p: Vec3) -> Vec2 {
    Vec2::splat(0.5) + vec2(p.x, p.z) / (2. * (world::bound() + 1.))
}

fn landing(mut c: Camera, uv: Vec2) -> Option<Camera> {
    let bound = world::bound();
    let center = (uv - Vec2::splat(0.5)) * (2. * (bound + 1.));
    c.motion = Default::default();
    c.pitch = 0.;
    // A map pixel can straddle a wall. Only accept clear points within a
    // few metres and check the live construction and excavated ground.
    for i in 0..49 {
        let (sn, cs) = (i as f32 * 2.399963).sin_cos();
        let q = (center + vec2(cs, sn) * (i as f32).sqrt() * 0.8)
            .clamp(Vec2::splat(-bound + 0.5), Vec2::splat(bound - 0.5));
        let (bed, n) = terrain::bed_contact(q.x, q.y);
        c.float = bed.y < -1.17;
        c.motion.foot = !c.float;
        if c.float {
            c.eye = vec3(q.x, 0.42, q.y);
            c.bob();
            if terrain::safe(c.eye)
                && construction::room(c.eye)
                && clearance::swimmable(c.eye, 0.28)
                && terrain::resolve(c.eye, 0.28).distance_squared(c.eye) < 1e-6
            {
                return Some(c);
            }
        } else if n.y > 0.6 {
            c.eye = bed + Vec3::Y * walking::EYE;
            c.eye.y = construction::support(c.eye, terrain::step_surface(c.eye).0) + walking::EYE;
            if walking::valid(c) {
                return Some(c);
            }
        }
    }
    None
}

impl Chart {
    fn select(&mut self, pos: Vec2, pad: bool, now: Instant) -> Option<Vec2> {
        if self.side <= 0. || !pos.is_finite() || pos.min_element() < 0. || pos.max_element() > 1. {
            self.first = None;
            return None;
        }
        self.pointer = pos;
        if self.first.take().is_some_and(|(t, p, k)| {
            pad == k
                && now.saturating_duration_since(t) <= Duration::from_millis(420)
                && p.distance(pos) * self.side <= 8.
        }) {
            return Some(pos);
        }
        self.first = Some((now, pos, pad));
        self.notice = "";
        None
    }
    pub(super) fn steer(&mut self, axis: Vec2, now: Instant) -> bool {
        let dt = self.last_move.replace(now).map_or(0., |t| {
            now.saturating_duration_since(t).as_secs_f32().min(0.05)
        });
        if axis == Vec2::ZERO {
            return false;
        }
        self.pointer = (self.pointer + axis * vec2(0.52, -0.52) * dt).clamp(Vec2::ZERO, Vec2::ONE);
        true
    }
    pub(super) fn draw(
        &mut self,
        ui: &mut Controls,
        w: f32,
        h: f32,
        c: Camera,
        spec: world::Spec,
        pad: bool,
        sailing: bool,
    ) {
        let s = ui.s;
        let size = (h - 104.).min(w - 64.);
        let x = (w - size) * 0.5;
        let y = (h - size) * 0.5 - 6.;
        self.origin = vec2(x, y) * s;
        self.side = size * s;
        let rect = |ui: &mut Controls, x: f32, y: f32, w: f32, h: f32, col: u32, alpha: f32| {
            ui.p.rect(x * s, y * s, w * s, h * s, 0., rgba(col, alpha));
        };
        rect(ui, 0., 0., w, h, 0x0f1216, 0.90);
        rect(ui, x - 2., y - 2., size + 4., size + 4., 0xddb57f, 1.);
        ui.p.image(
            x * s,
            y * s,
            self.side,
            self.side,
            [56. / 384., 0., 328. / 384., 1.],
            rgba(0xffffff, 1.),
            false,
        );
        let mid = |ui: &mut Controls, y: f32, body: &str, ink: u32| {
            let tw = ui.p.measure(15. * s, true, body) / s;
            ui.label((w - tw) * 0.5, y, 15., true, ink, body);
        };
        let amber = 0xffcf78;
        mid(
            ui,
            y - 32.,
            &format!(
                "World map      /      Seed {}      /      {} m",
                spec.seed,
                2 * (world::bound() as u32 + 1)
            ),
            amber,
        );
        let dot = |ui: &mut Controls, p: Vec2, r: f32, col: u32| {
            let p = vec2(x, y) + p * size;
            ui.p.rect(
                (p.x - r) * s,
                (p.y - r) * s,
                2. * r * s,
                2. * r * s,
                r * s,
                rgba(col, 1.),
            );
        };
        if spec.generator >= 10 {
            for home in borough::homes() {
                let p = project(home.door);
                dot(ui, p, 3.3, 0x271916);
                dot(ui, p, 2.2, amber);
            }
            if let Some(p) = self.roost {
                dot(ui, p, 6., 0x351827);
                dot(ui, p, 4., 0xff7052);
            }
        }
        let here = project(c.eye);
        dot(ui, here, 6., 0x0d252c);
        dot(ui, here, 4., 0xffffff);
        dot(
            ui,
            here + vec2(c.yaw.sin(), -c.yaw.cos()) * 9. / size,
            2.,
            0xffffff,
        );
        if !pad {
            let mouse = (ui.mouse - self.origin) / self.side;
            if mouse.min_element() >= 0. && mouse.max_element() <= 1. {
                self.pointer = mouse
            }
        }
        let p = self.pointer;
        if p.min_element() >= 0. && p.max_element() <= 1. {
            let at = vec2(x, y) + p * size;
            for d in [-1., 1.] {
                rect(ui, at.x + 8. * d - 3., at.y - 1., 6., 2., 0xffefbf, 1.);
                rect(ui, at.x - 1., at.y + 8. * d - 3., 2., 6., 0xffefbf, 1.);
            }
        }
        mid(
            ui,
            y + size + 9.,
            if self.roost.is_some() {
                "White   You      /      Gold   Towns      /      Red   Dragon roost"
            } else {
                "White   You      /      Gold   Towns      /      North is up"
            },
            amber,
        );
        let hint = if sailing {
            "Leave the helm to teleport"
        } else if !self.notice.is_empty() {
            self.notice
        } else if pad {
            "Left stick   Move      Double-tap A   Teleport      B   Close"
        } else {
            "Double-click to teleport      Right-click, Esc or M to close"
        };
        mid(ui, y + size + 31., hint, 0xfff0db);
    }
}

impl Pilot {
    pub(super) fn open_map(&mut self) {
        if self.book.busy() || self.workshop.recovery.left > 0. {
            return;
        }
        self.stop_replay();
        self.keys.clear();
        self.drag = false;
        self.desk.right_down = None;
        self.pad.motion = Default::default();
        self.menu = Menu::Map;
        self.hud = true;
        self.hits.clear();
        self.map = Chart {
            pointer: project(self.cam.eye),
            ..Default::default()
        };
    }
    pub(super) fn mark_roost(&mut self, p: Vec3) {
        self.open_map();
        self.map.roost = Some(project(p));
    }
    pub(super) fn close_map(&mut self) {
        self.menu = Menu::None;
        self.hits.clear();
        self.map = Default::default();
    }
    pub(super) fn check_map_landing(&mut self) -> Result<(), String> {
        let old = self.cam.eye;
        let now = Instant::now();
        self.cursor = self.map.origin + Vec2::splat(0.025) * self.map.side;
        self.map_press(false, now);
        if self.cam.eye != old || self.menu != Menu::Map {
            return Err("Single click moved player".into());
        }
        self.map_press(false, now + Duration::from_millis(130));
        if self.cam.eye.distance(old) < 100. || self.menu != Menu::None || !self.cam.float {
            return Err(format!(
                "Map did not find offshore landing at {:?}",
                self.cam.eye
            ));
        }
        Ok(())
    }
    pub(super) fn map_press(&mut self, pad: bool, now: Instant) {
        if self.menu != Menu::Map || self.workshop.sea.sailing() || self.book.busy() {
            return;
        }
        let p = if pad {
            self.map.pointer
        } else {
            (self.cursor - self.map.origin) / self.map.side
        };
        let Some(dest) = self.map.select(p, pad, now) else {
            return;
        };
        if awakening::in_pod(self.cam) && !awakening::memory().open {
            self.map.notice = "Open the cradle before travelling";
            return;
        }
        let Some(c) = landing(self.cam, dest) else {
            self.map.notice = "No clear landing here. Pick a spot nearby.";
            return;
        };
        self.close_map();
        self.workshop.controls = Default::default();
        self.workshop.bag.sitting = None;
        self.travel(c);
        self.remember();
        self.tell("Arrived".into());
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn requires_two_nearby_presses_with_one_device() {
        let mut chart = Chart {
            side: 600.,
            ..Default::default()
        };
        let now = Instant::now();
        let at = |ms| now + Duration::from_millis(ms);
        let p = Vec2::splat(0.4);
        assert_eq!(chart.select(p, false, now), None);
        assert_eq!(chart.select(p, false, at(600)), None);
        assert_eq!(chart.select(p + Vec2::splat(0.1), false, at(700)), None);
        assert_eq!(chart.select(p, false, at(800)), None);
        assert_eq!(chart.select(p, true, at(900)), None);
        assert_eq!(chart.select(p, true, at(1000)), Some(p));
        assert_eq!(chart.select(p, false, at(1100)), None);
        assert_eq!(chart.select(-p, false, at(1150)), None);
        assert_eq!(chart.select(p, false, at(1200)), None);
        assert_eq!(chart.select(p, false, at(1400)), Some(p));
    }
}
