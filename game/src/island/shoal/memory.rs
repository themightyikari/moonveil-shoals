//! Persistent experience is owned by the simulation thread. World generation,
//! the terrain workers and read-only world previews never update this book.
//! Only a save whose ID matches the active book can receive its snapshot.
use super::*;
use crate::island::Camera;
use serde_json::{json, Value};
use std::cell::RefCell;

const MAX_ANIMALS: usize = 2048;
const MAX_BEDS: usize = 768;
const STEP: f32 = 0.25;
thread_local! { static BOOK:RefCell<Book>=RefCell::new(Book::default()); }

// Time is measured in quarter seconds of active simulation, not wall time.
// A closed world cannot quietly forget its residents. Encounters continue
// to fade as the diver swims in another district of the same world.
#[derive(Default, Clone, Copy, Debug)]
pub(super) struct Recall {
    pub diver: f32, // positive = startled, negative = comfortable
    pub threat: f32,
    pub foe: u64,
    pub danger: Vec3,
    pub reward: f32,
    pub patch: Vec3,
    pub friend: u64,
    pub bond: f32,
    pub recent_prey: u64,
    pub lead: f32,
    pub attempted: u32,
}
#[derive(Clone, Copy, Default)]
struct Entry {
    last: u32,
    traits: Recall,
    nearby: bool,
}
#[derive(Default)]
pub(super) struct Book {
    epoch: u64,
    id: String,
    seed: u64,
    clock: u32,
    fraction: f32,
    encounters: u64,
    animals: HashMap<u64, Entry>,
    beds: HashMap<u64, Entry>,
    habits: [[f32; 4]; 20],
    // A transient list of what is happening on this simulation tick.
    // Never serialize camera-relative observations into a save.
    pub(super) notes: Vec<Note>,
}

fn trim(table: &mut HashMap<u64, Entry>, max: usize) {
    if table.len() <= max {
        return;
    }
    // Batch eviction, with deterministic tie breaks for a dense shoal.
    let mut order = table.iter().map(|(&k, e)| (e.last, k)).collect::<Vec<_>>();
    let remove = order.len() - max * 7 / 8;
    order.select_nth_unstable(remove);
    for &(_, k) in &order[..remove] {
        table.remove(&k);
    }
}
impl Recall {
    fn aged(mut self, ticks: u32) -> Self {
        if ticks > 0 {
            let sec = ticks as f32 * STEP;
            self.diver *= (-sec / if self.diver < 0. { 1400. } else { 190. }).exp();
            self.threat *= (-sec / 96.).exp();
            self.reward *= (-sec / 740.).exp();
            self.bond *= (-sec / 1060.).exp();
            self.lead *= (-sec / 760.).exp();
        }
        self
    }
}
impl Book {
    fn rows(table: &HashMap<u64, Entry>) -> Value {
        let mut rows = table.iter().collect::<Vec<_>>();
        rows.sort_unstable_by_key(|(&id, _)| id);
        // Fixed-point encoding avoids f32 -> JSON -> f64 drift across saves.
        let weight = |v: f32| (v.clamp(-1., 1.) * 32767.).round() as i32;
        let point = |p: Vec3| p.to_array().map(|x| (x * 100.).round() as i32);
        Value::Array(
            rows.into_iter()
                .map(|(&key, e)| {
                    let r = e.traits;
                    json!([
                        key,
                        e.last,
                        weight(r.diver),
                        weight(r.threat),
                        r.foe,
                        point(r.danger),
                        weight(r.reward),
                        point(r.patch),
                        r.friend,
                        weight(r.bond),
                        r.recent_prey,
                        weight(r.lead),
                        r.attempted,
                        e.nearby
                    ])
                })
                .collect(),
        )
    }
    fn encode(&self) -> Value {
        json!({"version":1,"seed":self.seed,"id":self.id,"clock":self.clock,"encounters":self.encounters,
           "animals":Self::rows(&self.animals),"beds":Self::rows(&self.beds)})
    }
    fn read(table: &Value, cap: usize, clock: u32) -> Option<HashMap<u64, Entry>> {
        let rows = table.as_array()?;
        if rows.len() > cap {
            return None;
        }
        let mut result = HashMap::with_capacity(rows.len());
        let weight = |v: &Value| -> Option<f32> {
            let a = v.as_i64()?;
            (-32767..=32767).contains(&a).then_some(a as f32 / 32767.)
        };
        let point = |v: &Value| -> Option<Vec3> {
            let axis = |i: usize| -> Option<f32> {
                let a = v[i].as_i64()?;
                (-200_000..=200_000).contains(&a).then_some(a as f32 / 100.)
            };
            Some(vec3(axis(0)?, axis(1)?, axis(2)?))
        };
        for row in rows {
            let key = row[0].as_u64()?;
            let last = u32::try_from(row[1].as_u64()?).ok()?;
            let traits = Recall {
                diver: weight(&row[2])?,
                threat: weight(&row[3])?,
                foe: row[4].as_u64()?,
                danger: point(&row[5])?,
                reward: weight(&row[6])?,
                patch: point(&row[7])?,
                friend: row[8].as_u64()?,
                bond: weight(&row[9])?,
                recent_prey: row[10].as_u64()?,
                lead: weight(&row[11])?,
                attempted: u32::try_from(row[12].as_u64()?).ok()?,
            };
            if last > clock
                || traits.attempted > clock
                || traits.threat < 0.
                || traits.reward < 0.
                || traits.bond < 0.
            {
                return None;
            }
            let nearby = row[13].as_bool()?;
            if result
                .insert(
                    key,
                    Entry {
                        last,
                        traits,
                        nearby,
                    },
                )
                .is_some()
            {
                return None;
            }
        }
        Some(result)
    }
    fn load(&mut self, v: &Value) -> Option<()> {
        if v["version"].as_u64()? != 1
            || v["seed"].as_u64()? != self.seed
            || v["id"].as_str()? != self.id
        {
            return None;
        }
        let clock = u32::try_from(v["clock"].as_u64()?).ok()?;
        let encounters = v["encounters"].as_u64()?;
        let animals = Self::read(&v["animals"], MAX_ANIMALS, clock)?;
        let beds = Self::read(&v["beds"], MAX_BEDS, clock)?;
        self.clock = clock;
        self.encounters = encounters;
        self.animals = animals;
        self.beds = beds;
        Some(())
    }
    pub fn get(&self, key: u64, bed: bool) -> Recall {
        let map = if bed { &self.beds } else { &self.animals };
        map.get(&key)
            .map(|e| e.traits.aged(self.clock.saturating_sub(e.last)))
            .unwrap_or_default()
    }
    pub fn set(&mut self, key: u64, bed: bool, value: Recall, nearby: bool) {
        let map = if bed {
            &mut self.beds
        } else {
            &mut self.animals
        };
        let e = map.entry(key).or_default();
        if nearby && (!e.nearby || self.clock.saturating_sub(e.last) > 18) {
            self.encounters = self.encounters.saturating_add(1);
        }
        *e = Entry {
            last: self.clock,
            traits: value,
            nearby,
        };
    }
    pub fn now(&self) -> u32 {
        self.clock
    }
    pub fn show(&mut self, slots: [[f32; 4]; 20]) {
        self.habits = slots;
    }
    fn summary(&self) -> String {
        format!(
            "{} swimmers   ·   {} bottom dwellers   ·   {} encounters",
            self.animals.len(),
            self.beds.len(),
            self.encounters
        )
    }
}
pub(in crate::island) fn restore(id: &str, seed: u64, src: &Value) {
    BOOK.with(|slot| {
        let mut b = slot.borrow_mut();
        let mut book = Book {
            id: id.to_owned(),
            seed,
            epoch: b.epoch.wrapping_add(1),
            ..Book::default()
        };
        let _ = book.load(src);
        *b = book;
    })
}
pub(in crate::island) fn snapshot(id: &str) -> Option<Value> {
    BOOK.with(|slot| {
        let b = slot.borrow();
        (!id.is_empty() && id == b.id).then(|| b.encode())
    })
}
pub(in crate::island) fn habits(out: &mut [[f32; 4]; 20]) {
    BOOK.with(|slot| *out = slot.borrow().habits)
}
#[derive(Clone, Copy)]
pub(super) struct Note {
    pub key: u64,
    pub p: Vec3,
    pub subject: &'static str,
    pub action: &'static str,
    pub partner: &'static str,
    pub history: &'static str,
    pub rank: f32,
}

pub(in crate::island) fn field(cam: Camera, tracked: &mut Option<u64>) -> [String; 3] {
    BOOK.with(|slot| {
        let b = slot.borrow();
        let score = |note: &Note| {
            let delta = note.p - cam.eye;
            let center = delta.normalize_or_zero().dot(cam.dir());
            note.rank + center * 3.1 - delta.length() * 0.19
                + if Some(note.key) == *tracked { 2.4 } else { 0. }
        };
        if let Some(n) = b
            .notes
            .iter()
            .filter(|n| n.p.distance_squared(cam.eye) < 26. * 26.)
            .max_by(|a, b| score(a).total_cmp(&score(b)))
        {
            *tracked = Some(n.key);
            let delta = n.p - cam.eye;
            let side = cam.dir().cross(Vec3::Y).dot(delta);
            let along = delta.dot(cam.dir());
            let direction = if along < 0. {
                "Behind"
            } else if side.abs() < along * 0.24 {
                "Ahead"
            } else if side > 0. {
                "Right"
            } else {
                "Left"
            };
            let depth = if delta.y > 1.5 {
                "above"
            } else if delta.y < -1.5 {
                "below"
            } else {
                "level"
            };
            [
                format!(
                    "{}   ·   {:05X}       {} {:.1} m   ·   {}",
                    n.subject,
                    world::mix(n.key) & 0xfffff,
                    direction,
                    delta.length(),
                    depth
                ),
                format!("{}{}", n.action, n.partner),
                n.history.into(),
            ]
        } else {
            *tracked = None;
            [
                "Field notes".into(),
                "Watching for nearby activity".into(),
                "Swim closer or choose a sighting with F12.".into(),
            ]
        }
    })
}
pub(in crate::island) fn summary() -> String {
    BOOK.with(|slot| slot.borrow().summary())
}
pub(super) fn epoch() -> u64 {
    BOOK.with(|slot| slot.borrow().epoch)
}
pub(super) fn update(seed: u64, dt: f32, force: bool, observe: impl FnOnce(&mut Book, bool)) {
    BOOK.with(|slot| {
        let mut b = slot.borrow_mut();
        if b.seed != seed {
            if !b.id.is_empty() {
                return;
            }
            *b = Book {
                seed,
                ..Book::default()
            };
        }
        b.fraction += dt;
        let ticking = b.fraction >= STEP;
        if ticking {
            b.clock = b.clock.saturating_add(1);
            b.fraction -= STEP;
        }
        if !force && !ticking {
            return;
        }
        b.notes.clear();
        observe(&mut b, ticking);
        if ticking {
            trim(&mut b.animals, MAX_ANIMALS);
            trim(&mut b.beds, MAX_BEDS);
            if (b.clock == 1 || b.clock % 40 == 0)
                && std::env::var_os("MOONVEIL_MEMORY_LOG").is_some()
            {
                eprintln!("Wildlife memory {} {}", b.clock, b.summary());
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_seed_saves_do_not_share_animal_memories() {
        for seed in [693417u64, 405, 2036] {
            restore("a", seed, &Value::Null);
            let before = epoch();
            let id = u64::MAX - 1;
            let sample = Recall {
                diver: -0.822,
                foe: id,
                threat: 0.615,
                lead: -0.31,
                friend: 91,
                bond: 0.85,
                recent_prey: 29,
                attempted: 1,
                danger: vec3(-988.844, -78.065, 433.991),
                patch: vec3(28., -90., 6.),
                reward: 0.18,
            };
            update(seed, STEP, false, |b, tick| {
                assert!(tick);
                b.set(88, false, sample, true);
                b.set(48, true, sample, true);
            });
            let first = snapshot("a").unwrap();
            assert_eq!(first["encounters"], 2);
            assert!(snapshot("b").is_none());
            let recovered = serde_json::from_slice(&serde_json::to_vec(&first).unwrap()).unwrap();
            restore("b", seed, &recovered);
            assert_ne!(epoch(), before);
            assert_eq!(snapshot("b").unwrap()["animals"], json!([]));
            restore("a", seed + 1, &first);
            assert_eq!(snapshot("a").unwrap()["beds"], json!([]));
            restore("a", seed, &recovered);
            assert_eq!(snapshot("a").unwrap(), first);
            update(seed, 0., true, |b, tick| {
                assert!(!tick);
                let r = b.get(88, false);
                assert_eq!(r.foe, id);
                assert_eq!(b.get(48, true).friend, 91);
                assert!(r.danger.distance(sample.danger) < 0.009);
                assert!((r.diver - sample.diver).abs() < 0.0001);
            });
            assert_eq!(snapshot("a").unwrap(), first);
            restore("", 0, &Value::Null);
        }
    }
    #[test]
    fn incomplete_or_duplicate_rows_cannot_poison_restored_steering() {
        let mut b = Book::default();
        b.set(
            11,
            false,
            Recall {
                threat: 0.6,
                ..Recall::default()
            },
            true,
        );
        let mut v = b.encode();
        let row = v["animals"][0].clone();
        v["animals"].as_array_mut().unwrap().push(row);
        let mut out = Book::default();
        assert!(out.load(&v).is_none());
        assert!(out.animals.is_empty());
        let mut v = b.encode();
        v["animals"][0][5] = json!([0, 0, 8_000_000]);
        assert!(out.load(&v).is_none());
        assert!(out.animals.is_empty());
    }
    #[test]
    fn quiet_observation_counts_once_and_older_experiences_fade_first() {
        let mut b = Book::default();
        let profile = Recall {
            threat: 1.,
            bond: 1.,
            diver: -1.,
            ..Recall::default()
        };
        for i in 0..35 {
            b.clock = i;
            b.set(99, true, profile, true);
        }
        assert_eq!(b.encounters, 1);
        b.clock += 960;
        let l = b.get(99, true);
        assert!(l.threat < 0.10 && l.bond > 0.72 && l.diver < -0.8);
        b.set(99, true, l, true);
        assert_eq!(b.encounters, 2);
        for i in 0..=MAX_ANIMALS as u64 {
            b.clock += 1;
            b.set(i, false, profile, false);
        }
        trim(&mut b.animals, MAX_ANIMALS);
        assert!(!b.animals.contains_key(&0));
        assert!(b.animals.contains_key(&(MAX_ANIMALS as u64)));
        assert!(b.animals.len() <= MAX_ANIMALS);
        assert!(serde_json::to_vec(&b.encode()).unwrap().len() < 500_000);
    }
}
