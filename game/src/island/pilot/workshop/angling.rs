//! A spear fitting for water. Only the fitting is saved. An in-flight
//! projectile can never be replayed to collect a second reward after a load.
use super::*;
use crate::island::campart::Art;
use glam::vec3;
#[derive(Default)]
pub(in crate::island) struct Harpoon {
    tier: u8,
    shot: Option<Cast>,
}
struct Cast {
    origin: Vec3,
    tip: Vec3,
    dir: Vec3,
    power: u8,
    returning: bool,
}
impl Harpoon {
    pub fn load(v: &Value) -> Self {
        Self {
            tier: v.as_u64().unwrap_or(0).min(2) as u8,
            shot: None,
        }
    }
    pub fn save(&self) -> Value {
        json!(self.tier)
    }
    pub fn label(&self) -> &'static str {
        ["Craft harpoon", "Equip harpoon", "Equip prism harpoon"][self.tier as usize]
    }
    pub fn help(&self, upgrade: bool) -> &'static str {
        match (upgrade, self.tier) {
            (_, 2) => "Prism barbs. Cast up to 16 m underwater. On land the shaft is a spear.",
            (true, _) => "At a forge with Bench II, spend 1 tide prism, 2 copper and 2 fish bones.",
            (_, 0) => "At a bench, bind 2 logs, 2 stone and 1 kelp. Includes the spear.",
            _ => "Cast up to 11 m underwater. Aim or lock on. The barbs return on a tether.",
        }
    }
    pub fn ready(&self) -> bool {
        self.tier > 0
    }
    pub fn busy(&self) -> bool {
        self.shot.is_some()
    }
    pub fn cast(&mut self, c: Camera, id: Option<u64>, bonus: u32) -> Result<String, String> {
        if self.busy() || !self.ready() {
            return Err("Wait for the line to return".into());
        }
        let origin = c.eye - Vec3::Y * 0.108;
        let dir = id
            .and_then(|k| quarry::tracked(k, c))
            .map_or(c.dir(), |q| (q.0 - origin).normalize_or(c.dir()));
        self.shot = Some(Cast {
            origin,
            tip: origin,
            dir,
            power: (1 + self.tier * 2) + (bonus.min(6) as u8),
            returning: false,
        });
        Ok("Harpoon cast".into())
    }
    pub fn draw(&self, m: &mut Mesh, c: Camera) {
        let Some(s) = &self.shot else { return };
        let mut art = Art { m, fine: true };
        let side = s.dir.cross(Vec3::Y).normalize_or(Vec3::X);
        let tail = s.tip - s.dir * 0.91;
        let handle = c.eye + c.dir() * 0.56 + side * 0.19 - Vec3::Y * 0.20;
        let metal = if self.tier == 2 {
            vec3(0.24, 1.52, 1.29)
        } else {
            vec3(0.98, 0.70, 0.38)
        };
        let mut last = handle;
        for j in 1..=9 {
            let t = j as f32 / 9.;
            let p = handle.lerp(tail, t)
                - Vec3::Y * (t * (1. - t) * if s.returning { 0.21 } else { 0.55 });
            if last.distance_squared(p) > 0.00001 {
                art.rod(last, p, 0.009, vec3(0.71, 0.51, 0.24), 35.);
            }
            last = p
        }
        art.rod(tail, s.tip, 0.023, vec3(0.40, 0.20, 0.085), 34.);
        for j in [-1., 1.] {
            art.rod(
                s.tip,
                s.tip - s.dir * 0.20 + side * j * 0.064,
                0.016,
                metal,
                110.,
            );
        }
        for j in 1..=4 {
            art.hoop(
                tail + s.dir * (0.057 * j as f32),
                s.dir,
                0.026,
                0.007,
                metal,
                106.,
            );
        }
    }
    fn step(&mut self, dt: f32, c: Camera) -> Option<(String, u32)> {
        let s = self.shot.as_mut()?;
        if s.origin.distance_squared(c.eye) > 25. * 25. {
            self.shot = None;
            return None;
        }
        if s.returning {
            let d = c.eye - s.tip;
            let pull = dt * 24.;
            if d.length() <= pull + 0.46 {
                self.shot = None;
            } else {
                s.tip += d.normalize() * pull
            }
            return None;
        }
        let range = if self.tier > 1 { 16. } else { 11. };
        let budget = dt.clamp(0., 0.25) * 18.;
        let parts = (budget / 0.22).ceil().max(1.) as u32;
        for _ in 0..parts {
            let next = s.tip + s.dir * (budget / parts as f32);
            if next.y > 0.34
                || next.distance_squared(s.origin) > range * range
                || !salvage::sight(s.origin, next)
            {
                s.returning = true;
                break;
            }
            let contact = quarry::spear(s.origin, s.tip, next, s.power);
            s.tip = next;
            if contact.is_some() {
                s.returning = true;
                return contact;
            }
        }
        None
    }
}
impl Workshop {
    pub(in crate::island) fn rig_harpoon(
        &mut self,
        upgrade: bool,
        c: Camera,
    ) -> Result<String, String> {
        let [_, bench, forge] = self.bag.stations(c.eye);
        if upgrade {
            if self.harpoon.tier != 1 {
                return Err(if self.harpoon.tier == 0 {
                    "Craft the harpoon first"
                } else {
                    "Prism barbs already fitted"
                }
                .into());
            }
            if !forge
                || self.progress.level < 1
                || self.bones < 2
                || self.skills.prisms == 0
                || self.progress.copper < 2
            {
                return Err(self.harpoon.help(true).into());
            }
            self.progress.copper -= 2;
            self.bones -= 2;
            self.skills.prisms -= 1;
            self.harpoon.tier = 2;
        } else if !self.harpoon.ready() {
            if !bench || self.timber < 2 || self.bag.stone < 2 || self.tides[0] < 1 {
                return Err(self.harpoon.help(false).into());
            }
            self.timber -= 2;
            self.bag.stone -= 2;
            self.tides[0] -= 1;
            self.harpoon.tier = 1;
        }
        self.arms.levels[1] = self.arms.levels[1].max(1);
        self.arms.active = 1;
        self.open = true;
        self.choose(36, c);
        Ok("Harpoon ready in water. Spear equipped on land.".into())
    }
    pub(in crate::island) fn tick_line(&mut self, dt: f32, c: Camera) -> Option<String> {
        let (note, bones) = self.harpoon.step(dt, c)?;
        self.controls.connect();
        self.bones = self.bones.saturating_add(bones);
        self.sound = 2;
        Some(note)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_duplicate_cast_on_load() {
        let mut line = Harpoon::load(&json!(1));
        let c = Camera::new();
        line.cast(c, None, 0).unwrap();
        assert!(line.cast(c, None, 0).is_err());
        let loaded = Harpoon::load(&line.save());
        assert!(loaded.ready() && !loaded.busy());
        assert_eq!(Harpoon::load(&json!(4000)).tier, 2)
    }
}
