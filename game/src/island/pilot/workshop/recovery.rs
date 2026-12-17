//! A death and the transfer to its pack are one save operation. Only fungible
//! materials leave the inventory. Keys, tools and earned equipment stay put.
use super::*;
use crate::island::campart::Art;
use glam::vec3;
const PAUSE: f32 = 2.35;
#[derive(Clone, Debug)]
struct Pack {
    eye: Vec3,
    foot: bool,
    supplies: [u32; 12],
}
#[derive(Default)]
pub(in crate::island::pilot) struct Recovery {
    pub left: f32,
    packs: Vec<Pack>,
}
impl Recovery {
    pub(super) fn save(&self) -> Value {
        json!({"time":self.left,"bags":self.packs.iter().map(|p|json!([p.eye.to_array(),p.foot,p.supplies])).collect::<Vec<_>>()})
    }
    pub(super) fn load(v: &Value) -> Self {
        let mut r = Self {
            left: v["time"].as_f64().unwrap_or(0.).clamp(0., PAUSE as f64) as f32,
            ..Default::default()
        };
        for item in v["bags"].as_array().into_iter().flatten() {
            if let Ok((p, foot, supplies)) =
                serde_json::from_value::<([f32; 3], bool, [u32; 12])>(item.clone())
            {
                let eye = Vec3::from_array(p);
                if eye.is_finite() && supplies.iter().any(|n| *n > 0) {
                    r.packs.push(Pack {
                        eye,
                        foot,
                        supplies,
                    })
                }
            }
        }
        r
    }
    fn take(&mut self, c: Camera, stock: &mut [u32; 12]) {
        if self.left > 0. {
            return;
        }
        self.left = PAUSE;
        let mut supplies = [0; 12];
        // Leave all prepared meals and a reserve of wood and stone for recovery.
        for i in 0..8 {
            let keep = if i < 2 { 2 } else { 0 };
            supplies[i] = stock[i].saturating_sub(keep).div_ceil(3);
            stock[i] -= supplies[i];
        }
        if supplies.iter().all(|&v| v == 0) {
            return;
        }
        if let Some(p) = self.packs.iter_mut().find(|v| v.eye.distance(c.eye) < 0.65) {
            for (old, n) in p.supplies.iter_mut().zip(supplies) {
                *old = old.saturating_add(n)
            }
        } else {
            self.packs.push(Pack {
                eye: c.eye,
                foot: c.motion.foot,
                supplies,
            })
        }
    }
    fn closest(&self, eye: Vec3) -> Option<usize> {
        self.packs
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                a.eye
                    .distance_squared(eye)
                    .total_cmp(&b.eye.distance_squared(eye))
            })
            .map(|(i, _)| i)
    }
    pub fn distance(&self, c: Camera) -> Option<f32> {
        self.closest(c.eye)
            .map(|i| self.packs[i].eye.distance(c.eye))
    }
    pub fn hint(&self, c: Camera) -> Option<String> {
        let p = &self.packs[self.closest(c.eye)?];
        let d = p.eye - c.eye;
        if d.length() < 2.85 {
            return Some("Recover dropped pack".into());
        }
        let local = vec2(d.x, d.z).normalize_or_zero();
        let view = vec2(c.dir().x, c.dir().z).normalize_or_zero();
        let turn = if local.dot(view) > 0.94 {
            "ahead"
        } else if local.dot(view) < -0.94 {
            "behind"
        } else if view.perp_dot(local) > 0. {
            "right"
        } else {
            "left"
        };
        Some(format!("Pack   {} m   {turn}", d.length().ceil() as i32))
    }
    fn recover(&mut self, c: Camera, stock: &mut [u32; 12]) -> Option<u32> {
        let i = self.closest(c.eye)?;
        if self.packs[i].eye.distance(c.eye) >= 2.85 || self.left > 0. {
            return None;
        }
        let mut amount = 0u32;
        for (held, drop) in stock.iter_mut().zip(self.packs.remove(i).supplies) {
            *held = held.saturating_add(drop);
            amount = amount.saturating_add(drop)
        }
        Some(amount)
    }
    pub(super) fn draw(&self, m: &mut Mesh, c: Camera) {
        let mut art = Art { m, fine: true };
        for p in &self.packs {
            if p.eye.distance_squared(c.eye) > 95. * 95. {
                continue;
            }
            let y = Vec3::Y;
            let at = p.eye - y * if p.foot { walking::EYE - 0.03 } else { 0.24 };
            let brass = vec3(1.19, 0.67, 0.18);
            art.vessel(
                at,
                &[
                    (0., 0.12),
                    (0.05, 0.24),
                    (0.23, 0.27),
                    (0.4, 0.083),
                    (0.46, 0.12),
                ],
                vec3(0.36, 0.132, 0.05),
                35.,
            );
            art.hoop(at + y * 0.4, y, 0.092, 0.019, brass, 35.);
            for n in 0..6 {
                let r =
                    glam::Mat3::from_rotation_y(n as f32 * std::f32::consts::TAU / 6.) * Vec3::X;
                art.rod(
                    at + y * 0.4 + r * 0.09,
                    at + y * 0.23 + r * 0.27,
                    0.013,
                    brass,
                    35.,
                );
            }
            let beacon = at + y * (1.14 + (c.t * 2.5).sin() * 0.07);
            art.vessel(
                beacon,
                &[(-0.18, 0.), (0., 0.095), (0.18, 0.)],
                vec3(3., 1.5, 0.35),
                35.,
            );
            art.hoop(beacon, y, 0.148, 0.012, brass, 35.);
        }
    }
    pub fn curtain(&self, ui: &mut super::super::Controls, w: f32, h: f32, c: Camera) {
        let s = ui.s;
        let t = ((PAUSE - self.left) * 4.).clamp(0., 1.);
        ui.p.rect(0., 0., s * w, s * h, 0., rgba(0x100509, 0.39 + t * 0.36));
        let mut center = |msg: &str, size: f32, y: f32, color| {
            let width = ui.p.measure(size * s, true, msg);
            ui.p.text(
                (s * w - width) * 0.5,
                y * s,
                size * s,
                true,
                rgba(color, 1.),
                msg,
            );
        };
        center("You died", 58., h * 0.43 - 27., 0xf38365);
        center(
            if self.distance(c).is_some_and(|v| v < 1.) {
                "Your materials are in the marked pack"
            } else {
                "Returning to safety"
            },
            18.,
            h * 0.43 + 56.,
            0xf0d4b6,
        );
        ui.p.rect(
            (w * 0.5 - 119.) * s,
            (h * 0.43 + 99.) * s,
            238. * s * self.left / PAUSE,
            2. * s,
            0.,
            rgba(0xbd6047, 1.),
        );
    }
}
impl Workshop {
    pub(in crate::island::pilot) fn fall(&mut self, c: Camera) {
        let mut stock = self.stock();
        self.recovery.take(c, &mut stock);
        self.apply_stock(stock);
        self.controls = Default::default();
        self.bag.sitting = None;
        self.actor.flinch();
    }
    pub(super) fn recover_pack(&mut self, c: Camera) -> Option<u32> {
        let mut stock = self.stock();
        let amount = self.recovery.recover(c, &mut stock)?;
        self.apply_stock(stock);
        Some(amount)
    }
}
impl Pilot {
    pub(in crate::island::pilot) fn death_tick(&mut self, dt: f32) {
        let w = &mut self.workshop;
        w.recovery.left = (w.recovery.left - dt).max(0.);
        if w.recovery.left > 0. {
            return;
        }
        let mut c = self.cam;
        c.motion = Default::default();
        c.motion.foot = true;
        c.float = false;
        for p in [
            w.camp.refuge,
            walking::home(c).map(|h| h.eye),
            construction::landing().map(|a| a.0),
            Some(self.book.current.home.eye),
        ]
        .into_iter()
        .flatten()
        {
            c.eye = p;
            if walking::valid(c) {
                self.cam = c;
                break;
            }
        }
        self.vel = Vec3::ZERO;
        w.skills.refill_air();
        w.herd.hp = 55;
        w.controls = Default::default();
        w.controls.iframe = 3.;
        w.save_at = Some(self.clock + 0.05);
        self.notice = w
            .recovery
            .hint(self.cam)
            .map_or_else(|| "Recovered".into(), |s| format!("Recovered   /   {s}"));
        self.expiry = self.clock + 4.;
        self.remember();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn death_and_recovery_survive_reloads_without_duplication() {
        let mut r = Recovery::default();
        let mut c = Camera::new();
        let mut stock = [11, 7, 2, 4, 1, 5, 2, 7, 1, 2, 3, 4];
        let start = stock;
        r.take(c, &mut stock);
        let after = stock;
        assert!(after[0] < start[0]);
        assert_eq!(after[8..], start[8..]);
        let mut r = Recovery::load(&r.save());
        r.take(c, &mut stock);
        assert_eq!(stock, after);
        assert_eq!(r.recover(c, &mut stock), None);
        r.left = 0.;
        c.eye.x += 10.;
        assert_eq!(r.recover(c, &mut stock), None);
        c.eye.x -= 10.;
        assert!(r.recover(c, &mut stock).is_some());
        assert_eq!(stock, start);
        assert_eq!(Recovery::load(&r.save()).recover(c, &mut stock), None)
    }
}
