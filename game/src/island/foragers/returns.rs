//! Active game seconds and explicit sleeps age empty dens. A den and its
//! previous occupant's unclaimed parcel have separate lifetimes.
use super::*;

#[derive(Default)]
pub(super) struct Dens {
    now: f64,
    vacancies: BTreeMap<u64, f64>,
    // Only reconsider the current stream window on an actual deadline or a
    // nearby postponed arrival. Distant cells wake on demand.
    check: Option<f64>,
}

impl Dens {
    fn postpone(&mut self, time: f64) {
        self.check = Some(time.min(self.check.unwrap_or(time)));
    }
    fn vacant(&mut self, id: u64, seconds: f64) {
        let due = self.now + seconds;
        self.vacancies.insert(id, due);
        self.postpone(due);
    }
    fn missing(&mut self, id: u64) {
        self.vacant(id, 300. + 120. * f64::from(noise(id ^ 0x543ab379)));
    }
    pub(super) fn advance(&mut self, seconds: f32) -> bool {
        if !(seconds.is_finite() && seconds > 0.) {
            return false;
        }
        self.now += f64::from(seconds);
        if !self.check.is_some_and(|t| self.now >= t) {
            return false;
        }
        self.check = self
            .vacancies
            .values()
            .copied()
            .filter(|t| *t > self.now)
            .min_by(f64::total_cmp);
        true
    }
    pub(super) fn waiting(&self, id: u64) -> bool {
        self.vacancies.get(&id).is_some_and(|t| *t > self.now)
    }
    pub(super) fn occupied_site(&mut self, id: u64, p: Vec3, eye: Vec3, dir: Vec3) -> bool {
        if !self.vacancies.contains_key(&id) {
            return false;
        }
        // Wait until the camera has moved on. Try the same den later rather
        // than inserting a fresh enemy on top of a camp or in the crosshair.
        let delta = p - eye;
        let near = delta.length_squared() < 12. * 12.;
        let watched =
            delta.length_squared() < 32. * 32. && dir.dot(delta.normalize_or_zero()) > 0.52;
        if near || watched {
            self.postpone(self.now + 5.);
            return true;
        }
        false
    }
    pub(super) fn settle(&mut self, id: u64, spoils: &mut BTreeMap<u64, Option<Vec3>>) {
        if self.vacancies.remove(&id).is_some() && spoils.get(&id) == Some(&None) {
            spoils.remove(&id);
        }
    }
    pub(super) fn save(&self) -> Vec<(u64, f64)> {
        self.vacancies
            .iter()
            .map(|(&id, &t)| (id, (t - self.now).max(0.)))
            .collect()
    }
    pub(super) fn load(data: &Value, spoils: &BTreeMap<u64, Option<Vec3>>) -> Self {
        let mut out = Self::default();
        if let Some(array) = data.as_array() {
            for row in array.iter().take(16384) {
                if let (Some(k), Some(s)) = (row[0].as_u64(), row[1].as_f64()) {
                    out.vacant(k, s.clamp(0., 420.));
                }
            }
        } else {
            // Shoals 33 tombstones had no age. Start one fresh rest period.
            for &id in spoils.keys() {
                out.missing(id);
            }
        }
        out
    }
}

impl Herd {
    pub(super) fn fallen(&mut self, id: u64, p: Vec3) {
        self.dens.missing(id);
        // Preserve uncollected parcels across repeated hunts. Keeping parity
        // preserves the meat yield, previously calculated from the den ID.
        let mut key = id;
        while self.spoils.get(&key).is_some_and(Option::is_some) {
            key = key.wrapping_add(2);
        }
        self.spoils.insert(key, Some(p));
    }
    pub(super) fn picked_up(&mut self, id: u64) {
        if !self.dens.vacancies.contains_key(&id) {
            self.spoils.remove(&id);
        }
    }
    pub fn rest(&mut self, seconds: f32, _c: Camera) {
        if !seconds.is_finite() || seconds <= 0. {
            return;
        }
        self.alert = None;
        self.calling = false;
        self.orchard.reset();
        self.cooldown = 0.;
        for b in &mut self.live {
            if b.state != Mood::Root {
                b.enter(Mood::Retreat, 1.35);
            }
        }
        if self.dens.advance(seconds) {
            // Recheck visible dens on the next simulation frame; sleeping
            // must not force a synchronous terrain scan.
            self.region = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn elapsed_time_survives_reload_and_a_sleep_but_not_pause() {
        let mut h = Herd::default();
        h.fallen(7, Vec3::X);
        assert!(h.collect(7).is_some());
        assert!(!h.dens.advance(100.));
        let before = h.dens.save()[0].1;
        assert!((200.0..=320.).contains(&before));
        let mut h = Herd::load(&h.save());
        assert_eq!(h.dens.save()[0].1, before);
        assert!(!h.dens.advance(0.));
        assert!(!h.dens.advance(f32::NAN));
        assert!(!h.dens.advance(-17.));
        assert!(h.dens.waiting(7));
        h.rest(420., Camera::new());
        assert!(!h.dens.waiting(7));
        assert!(h.dens.occupied_site(7, Vec3::X, Vec3::ZERO, -Vec3::X));
        assert!(h.dens.occupied_site(7, Vec3::X * 19., Vec3::ZERO, Vec3::X));
        assert!(!h.dens.advance(4.));
        assert!(h.dens.advance(2.));
        assert!(!h.dens.occupied_site(7, Vec3::X * 19., Vec3::ZERO, -Vec3::X));
        h.dens.settle(7, &mut h.spoils);
        assert!(h.spoils.is_empty());
        assert!(h.collect(7).is_none());
    }
    #[test]
    fn older_world_and_repeat_hunts_preserve_each_parcel_once() {
        let mut h = Herd::load(&json!({"marks":[[31,[2.,1.,0.]],[8,null]]}));
        assert!(h.dens.waiting(31) && h.dens.waiting(8));
        assert!(h.dens.advance(425.));
        h.dens.settle(31, &mut h.spoils);
        h.fallen(31, Vec3::Z * 8.);
        let mut h = Herd::load(&h.save());
        let old = h.closest(Vec3::X * 2. + Y).unwrap().0;
        let new = h.closest(Vec3::Z * 8.).unwrap().0;
        assert_ne!(old, new);
        assert!(h.collect(old).is_some() && h.collect(new).is_some());
        assert_eq!((h.meat, h.hide), (6, 2));
        let mut h = Herd::load(&h.save());
        assert!(h.collect(old).is_none() && h.collect(new).is_none());
        assert!(h.dens.waiting(31));
    }
}
