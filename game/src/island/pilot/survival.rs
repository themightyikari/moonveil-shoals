use super::*;
use camp::Focus;
use workshop::Workshop;
pub(super) struct Controls {
    pub lock: Option<u64>,
    pub rolling: f32,
    pub stamina: f32,
    pub direction: Vec3,
    pub fatigue: f32,
    pub flash: f32,
    pub turn: Vec2,
    pub jump_queue: f32,
    pub coyote: f32,
}
impl Default for Controls {
    fn default() -> Self {
        Self {
            lock: None,
            rolling: 0.,
            direction: Vec3::ZERO,
            stamina: 100.,
            fatigue: 0.,
            flash: 0.,
            turn: Vec2::ZERO,
            jump_queue: 0.,
            coyote: 0.,
        }
    }
}
impl Workshop {
    pub(super) fn stock(&self) -> [u32; 12] {
        let b = &self.bag;
        let x = &self.camp.meals;
        [
            self.timber,
            b.stone,
            b.grass,
            b.seeds,
            b.coal,
            b.ingots,
            self.herd.meat,
            self.herd.hide,
            x[0],
            x[1],
            x[2],
            x[3],
        ]
    }
    pub(super) fn apply_stock(&mut self, s: [u32; 12]) {
        self.timber = s[0];
        self.bag.stone = s[1];
        self.bag.grass = s[2];
        self.bag.seeds = s[3];
        self.bag.coal = s[4];
        self.bag.ingots = s[5];
        self.herd.meat = s[6];
        self.herd.hide = s[7];
        self.camp.meals.copy_from_slice(&s[8..]);
    }
    pub(super) fn hud(&self, ui: &mut super::Controls, w: f32, _h: f32, cam: Camera) {
        let s = ui.s;
        if self.controls.flash > 0. {
            let col = rgba(0xd42b0b, self.controls.flash * 0.38);
            for x in [0., w - 10.] {
                ui.p.rect(x * s, 0., 10. * s, _h * s, 0., col)
            }
        }
        if self.controls.stamina < 99.9 || self.controls.lock.is_some() {
            ui.panel(14., 89., 253., 27.);
            ui.p.rect(
                29. * s,
                100. * s,
                221. * s,
                5. * s,
                1. * s,
                rgba(0x1d1006, 1.),
            );
            ui.p.rect(
                29. * s,
                100. * s,
                2.21 * s * self.controls.stamina,
                5. * s,
                1. * s,
                rgba(0xaee285, 1.),
            );
        }
        if let Some((p, hp, warn)) = self.controls.lock.and_then(|id| self.herd.tracked(id, cam)) {
            let x = w * 0.5 - 112.;
            ui.panel(x, 83., 224., 53.);
            ui.label(
                x + 14.,
                90.,
                14.,
                true,
                0xffe4b1,
                &format!(
                    "Shore boar    {:.1} m   {}",
                    p.distance(cam.eye),
                    if warn { "Rush!" } else { "Locked" }
                ),
            );
            ui.p.rect(
                (x + 13.) * s,
                117. * s,
                198. * s,
                7. * s,
                1. * s,
                rgba(0x190905, 1.),
            );
            ui.p.rect(
                (x + 13.) * s,
                117. * s,
                198. * s * hp,
                7. * s,
                s,
                rgba(0xf06f47, 1.),
            );
        }
    }
}
impl Pilot {
    pub(super) fn shown(&self) -> Camera {
        if self.book.current.spec.generator < 10 {
            return self.cam;
        }
        let w = &self.workshop;
        let target = w
            .controls
            .lock
            .and_then(|id| w.herd.tracked(id, self.cam))
            .map(|t| t.0);
        w.actor
            .view(self.cam, !w.camp.first, w.bag.sitting.is_some(), target)
    }
    pub(super) fn camera_mode(&mut self) {
        let first = !self.workshop.camp.first;
        self.workshop.camp.first = first;
        self.workshop.save_at = Some(self.clock + 0.5);
        self.tell(
            if first {
                "First person"
            } else {
                "Third person"
            }
            .into(),
        );
    }
    pub(super) fn target(&mut self) {
        let w = &mut self.workshop;
        if w.controls.lock.take().is_some() {
            self.tell("Released target".into());
            return;
        }
        if let Some(id) = w.herd.acquire(self.cam) {
            w.controls.lock = Some(id);
            w.bag.sitting = None;
            w.open = true;
            w.choose(36, self.cam);
            self.book.current.drift = false;
            self.hud = true;
            self.tell("Locked on    /    Roll to evade a rush".into())
        } else {
            self.tell("Face a boar within 18 metres".into())
        }
    }
    pub(super) fn dodge(&mut self, axes: Vec2) {
        let w = &mut self.workshop;
        if !self.cam.motion.foot || w.controls.rolling > 0. || self.cam.motion.fall.abs() > 0.6 {
            return;
        }
        if w.controls.stamina < 28. {
            self.tell("Catch your breath".into());
            return;
        }
        let flat = vec3(self.cam.yaw.sin(), 0., -self.cam.yaw.cos());
        let d = if axes.length_squared() > 0.025 {
            (flat * axes.y + flat.cross(Vec3::Y) * axes.x).normalize()
        } else {
            -flat
        };
        w.bag.sitting = None;
        w.controls.direction = d;
        w.controls.rolling = 0.6;
        w.controls.fatigue = 0.95;
        w.controls.stamina -= 28.;
        w.actor.roll(d);
        self.hud = true;
    }
    pub(super) fn station(&mut self, action: Focus) {
        let c = self.cam;
        let w = &mut self.workshop;
        match action {
            Focus::Store(id, k) => {
                w.camp.chest = Some((id, k));
                w.bag.notice.clear();
                self.sheet(Some(dashboard::Sheet::Store))
            }
            Focus::Sleep(p) => {
                if !c.motion.foot || !w.camp.covered(p) {
                    self.tell("Sleep under a roof, leaf shelter or canopy".into());
                    return;
                }
                if (6.0..17.).contains(&c.sky.hour) {
                    self.tell("Rest here after dusk or before sunrise".into());
                    return;
                }
                if c.sky.hour >= 17. {
                    w.bag.day += 1
                }
                self.cam.sky.hour = 6.35;
                self.cam.sky.clock = 1;
                w.bag.seen_hour = Some(6.35);
                self.cam.sky.locked = false;
                self.cam.t += 0.1;
                w.camp.refuge = Some(c.eye);
                w.herd.hp = 100;
                w.controls.stamina = 100.;
                self.tell("Morning   /   Health restored".into());
                self.save_now()
            }
            Focus::Sit(p) => {
                if c.motion.foot {
                    w.bag.sitting = Some(p);
                    self.vel = Vec3::ZERO;
                    self.book.current.drift = false;
                    self.tell("Resting".into())
                }
            }
            Focus::Cook(i) => {
                let msg = match w.camp.cook(i, c.rain, &w.bag, &mut w.herd.meat) {
                    Ok(msg) => {
                        w.save_at = Some(self.clock + 0.25);
                        msg
                    }
                    Err(msg) => msg,
                };
                self.tell(msg.into())
            }
        }
    }
    pub(super) fn advance_survival(&mut self, dt: f32, axis: Vec2, lift: f32) {
        let w = &mut self.workshop;
        let ctrl = &mut w.controls;
        if axis.length_squared() > 0.001 || lift.abs() > 0.01 {
            w.bag.sitting = None
        }
        ctrl.rolling = (ctrl.rolling - dt).max(0.);
        ctrl.flash = (ctrl.flash - dt * 2.9).max(0.);
        ctrl.fatigue = (ctrl.fatigue - dt).max(0.);
        if ctrl.fatigue <= 0. {
            ctrl.stamina = (ctrl.stamina + dt * 26.).min(100.)
        }
        let gain = logging::advance(dt);
        let seeds = logging::take_seeds();
        if gain > 0 || seeds > 0 {
            w.timber = w.timber.saturating_add(gain);
            w.bag.seeds += seeds;
            w.camp.meals[2] += 2;
            w.camp.meals[3] += 1;
            w.save_at = Some(self.clock + 0.45);
        }
        husbandry::tick(dt);
        w.bag.clock(dt, self.cam);
        let hp = w.herd.hp;
        let ready = w.camp.advance(dt, self.cam.rain, &w.bag);
        w.herd.tick(dt, self.cam, w.bag.sitting.is_some());
        if w.herd.hp < hp {
            if (0.11..0.55).contains(&ctrl.rolling) {
                w.herd.hp = hp
            } else {
                ctrl.flash = 1.;
                if w.camp.mantle {
                    w.herd.hp = hp.saturating_sub(9)
                }
            }
        }
        if w.herd.hp == 0 {
            let mut c = self.cam;
            c.motion = Default::default();
            c.motion.foot = true;
            c.float = false;
            let mut returned = false;
            for p in [
                w.camp.refuge,
                construction::landing().map(|a| a.0),
                Some(self.book.current.home.eye),
            ]
            .into_iter()
            .flatten()
            {
                c.eye = p;
                if walking::valid(c) {
                    self.cam = c;
                    returned = true;
                    break;
                }
            }
            self.vel = Vec3::ZERO;
            w.herd.hp = 45;
            ctrl.lock = None;
            w.bag.sitting = None;
            self.notice = if returned {
                "Recovered at camp. Your pack is safe."
            } else {
                "Recovered. Your pack is safe."
            }
            .into();
            self.expiry = self.clock + 3.;
        }
        if (hp != w.herd.hp || ready) && w.save_at.is_none() {
            w.save_at = Some(self.clock + 0.5)
        }
        if let Some(id) = ctrl.lock {
            if let Some((p, _, _)) = w.herd.tracked(id, self.cam) {
                let delta = (p - self.cam.eye).normalize_or_zero();
                let d = delta.x.atan2(-delta.z) - self.cam.yaw;
                let t = 1. - (-11. * dt).exp();
                self.cam.yaw += d.sin().atan2(d.cos()) * t;
                self.cam.pitch += (delta.y.asin() - self.cam.pitch) * t;
            } else {
                ctrl.lock = None
            }
        }
        if ready {
            self.tell("Food is ready to collect".into())
        } else if gain > 0 {
            self.tell(format!("Falling timber   +{gain} logs"))
        }
    }
}
