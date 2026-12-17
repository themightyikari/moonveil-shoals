//! A land resident is keyed by island, territory and slot *before* placement
//! retries. Its key is independent of the order other animals found a perch.
//! Only the simulation thread can publish residents into a matching world.
use super::*;
use serde_json::{json, Value};
use std::cell::RefCell;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(super) struct Experience {
    // Tolerance increases after an uneventful encounter at the edge of sight.
    // A surprise at close range instead leaves an animal more wary.
    pub visitor: f32,
    pub danger: Vec3,
    pub risk: f32,
    pub companion: u64,
    pub affinity: f32,
    pub patch: Vec3,
    pub reward: f32,
    pub quarry: u64,
    pub trail: Vec3,
    pub lead: f32,
}
impl Experience {
    pub fn fade(&mut self) {
        // Time is local to a simulated island. Pausing, closing the game or
        // exploring a different island does not cost the herd its memories.
        self.visitor *= 1. - DT / if self.visitor > 0. { 210. } else { 1080. };
        self.risk *= 1. - DT / 68.;
        self.reward *= 1. - DT / 500.;
        self.affinity *= 1. - DT / 820.;
        self.lead *= 1. - DT / 78.;
    }
    pub fn encounter(&mut self, p: Vec3, kind: Species, distance: f32) -> bool {
        let base = if kind.eye() < 0.6 { 2.75 } else { 4.35 };
        if distance < base * (1. + self.visitor * 0.38) {
            self.visitor += (1. - self.visitor) * DT * 1.22;
            self.danger = p;
            self.risk = self.risk.max(0.72);
            true
        } else {
            if distance < base + 3.4 {
                self.visitor -= (1. + self.visitor) * DT * 0.082;
            }
            false
        }
    }
    pub fn familiar(&mut self, other: u64) {
        if self.companion != other {
            // A temporary separation shouldn't dissolve a family bond.
            self.affinity = (self.affinity - DT * 0.14).max(0.);
            if self.affinity > 0. {
                return;
            }
            self.companion = other;
        }
        self.affinity += (1. - self.affinity) * DT * 0.37;
    }
    pub fn graze(&mut self, p: Vec3) {
        if self.reward < 0.33 {
            self.patch = p;
        } else if p.distance_squared(self.patch) > 12.25 {
            self.reward -= DT * 0.065;
            return;
        }
        self.reward += (1. - self.reward) * DT * 0.72;
    }
    pub fn revisit(&self, k: Species, pos: Vec3, roll: f32) -> Option<Vec3> {
        let (point, probability) = if k == Fox {
            (self.trail, self.lead * 0.73)
        } else {
            (self.patch, self.reward * 0.51)
        };
        let d = pos.distance_squared(point);
        (probability > roll
            && (3.24..256.).contains(&d)
            && (self.risk < 0.22 || point.distance_squared(self.danger) > 25.))
            .then_some(point)
    }
}

// The renderer owns active agents. A bounded snapshot in the same thread
// lets ordinary saves, auto-save, and quit all use the same commit path.
// A restore advances the epoch even when switching to another copy of the
// very same seed while the renderer keeps all its meshes.
#[derive(Default)]
struct Book {
    id: String,
    spec: Option<world::Spec>,
    epoch: u64,
    pending: Value,
    elapsed: f32,
    residents: Vec<Animal>,
}
thread_local! {static CURRENT: RefCell<Book> = RefCell::new(Book::default());}

pub(in crate::island) fn restore(id: &str, spec: world::Spec, payload: &Value) {
    CURRENT.with_borrow_mut(|b| {
        *b = Book {
            id: id.into(),
            spec: Some(spec),
            epoch: b.epoch.wrapping_add(1),
            ..Default::default()
        };
        if spec.generator >= 8
            && payload["v"] == 1
            && payload["id"] == id
            && payload["seed"] == spec.seed
            && payload["generator"] == spec.generator
            && payload["revision"] == spec.revision
            && payload["relief"] == spec.relief
            && payload["animals"]
                .as_array()
                .is_some_and(|r| r.len() <= MAX)
        {
            b.pending = payload.clone();
        }
    });
}

pub(in crate::island) fn snapshot(id: &str) -> Option<Value> {
    CURRENT.with_borrow(|b| {
        let spec = b.spec?;
        if b.id != id || spec.generator < 8 {
            return None;
        }
        if b.residents.is_empty() {
            // An imported save can be committed before the first rendered frame.
            return (!b.pending.is_null()).then(|| b.pending.clone());
        }
        let rows: Vec<_> = b.residents.iter().map(record).collect();
        Some(
            json!({"v":1,"id":id,"seed":spec.seed,"generator":spec.generator,
            "revision":spec.revision,"relief":spec.relief,
            "elapsed":b.elapsed.to_bits(),"animals":rows}),
        )
    })
}

// JSON integers preserve f32 bits, including the pose at a cliff edge, and
// keep file checksums stable through serializers with different precisions.
fn record(a: &Animal) -> Value {
    let h = a.learned;
    let point = |p: Vec3| p.to_array().map(f32::to_bits);
    let motion = [
        a.phase, a.speed, a.hunger, a.alert, a.head, a.cooldown, a.rethink, a.hunting,
    ]
    .map(f32::to_bits);
    let steering = [a.scare, a.blocked, a.side, a.pitch, a.roll].map(f32::to_bits);
    let habits = [h.visitor, h.risk, h.affinity, h.reward, h.lead].map(f32::to_bits);
    json!({
        "key":a.key,"at":point(a.p),"face":point(a.f),"goal":point(a.goal),
        "motion":motion,"steering":steering,"away":point(a.away),"behavior":a.mode as u8,
        "danger":point(h.danger),"friend":h.companion,"food":point(h.patch),
        "quarry":h.quarry,"trail":point(h.trail),
        "habits":habits,"stance":[a.posture.to_bits(),a.flight.to_bits()]
    })
}

fn scalar(v: &Value, lo: f32, hi: f32) -> Option<f32> {
    let n = f32::from_bits(u32::try_from(v.as_u64()?).ok()?);
    (lo..=hi).contains(&n).then_some(n)
}
fn point(v: &Value) -> Option<Vec3> {
    let a = v.as_array()?;
    let [x, y, z] = a.as_slice() else {
        return None;
    };
    Some(vec3(
        scalar(x, -2048., 2048.)?,
        scalar(y, -256., 256.)?,
        scalar(z, -2048., 2048.)?,
    ))
}

fn recalled(mut a: Animal, row: &Value) -> Option<Animal> {
    let pos = point(&row["at"])?;
    let face = point(&row["face"])?;
    if pos.distance_squared(a.home) > 48. * 48.
        || (face.length_squared() - 1.).abs() > 0.01
        || face.y != 0.
    {
        return None;
    }
    let (p, _, _) = support(pos, face, a.k, a.size)?;
    if (p.y - pos.y).abs() > 0.2 {
        return None;
    }
    let m = row["motion"].as_array()?;
    let h = row["habits"].as_array()?;
    let s = row["steering"].as_array()?;
    if m.len() != 8 || h.len() != 5 || s.len() != 5 {
        return None;
    }
    a.p = p;
    a.old = p;
    a.f = face;
    a.before = face;
    a.mode = *[
        Mode::Browse,
        Mode::Roam,
        Mode::Watch,
        Mode::Follow,
        Mode::Stalk,
        Mode::Chase,
        Mode::Flee,
        Mode::Guard,
        Mode::Freeze,
        Mode::Return,
        Mode::Nuzzle,
        Mode::Crouch,
        Mode::Flush,
    ]
    .get(usize::try_from(row["behavior"].as_u64()?).ok()?)?;
    if let Some(pose) = row.get("stance") {
        a.posture = scalar(&pose[0], -1., 1.)?;
        a.flight = scalar(&pose[1], 0., 0.56)?;
    }
    a.scare = scalar(&s[0], 0., 1.)?;
    a.blocked = scalar(&s[1], 0., 1.)?;
    a.side = scalar(&s[2], -1., 1.)?;
    a.pitch = scalar(&s[3], -1., 1.)?;
    a.roll = scalar(&s[4], -1., 1.)?;
    a.away = point(&row["away"])?;
    if a.away.length_squared() > 1.02 || a.side.abs() != 1. {
        return None;
    }
    a.goal = point(&row["goal"])?;
    a.phase = scalar(&m[0], 0., 1e9)?;
    a.old_phase = a.phase;
    a.speed = scalar(&m[1], 0., 8.)?;
    a.hunger = scalar(&m[2], 0., 1.)?;
    a.alert = scalar(&m[3], 0., 1.)?;
    a.head = scalar(&m[4], -1., 1.)?;
    a.cooldown = scalar(&m[5], 0., 18.)?;
    a.rethink = scalar(&m[6], -1., 8.)?;
    a.hunting = scalar(&m[7], 0., 7.)?;
    a.learned = Experience {
        visitor: scalar(&h[0], -1., 1.)?,
        risk: scalar(&h[1], 0., 1.)?,
        danger: point(&row["danger"])?,
        companion: row["friend"].as_u64()?,
        affinity: scalar(&h[2], 0., 1.)?,
        reward: scalar(&h[3], 0., 1.)?,
        patch: point(&row["food"])?,
        quarry: row["quarry"].as_u64()?,
        lead: scalar(&h[4], 0., 1.)?,
        trail: point(&row["trail"])?,
    };
    Some(a)
}

pub(super) fn is_current(pop: &Population) -> bool {
    CURRENT.with_borrow(|b| b.epoch == pop.epoch && b.spec == pop.spec)
}

pub(super) fn resume(pop: &mut Population, spec: world::Spec) {
    CURRENT.with_borrow_mut(|b| {
        if pop.spec == Some(spec) && pop.epoch == b.epoch {
            return;
        }
        pop.spawn(spec);
        pop.epoch = b.epoch;
        if b.spec != Some(spec) || spec.generator < 8 {
            return;
        }
        // Rebuilding the renderer during the same session must not undo
        // experience gained after the previous save.
        if !b.residents.is_empty() {
            pop.actors.clone_from(&b.residents);
            pop.elapsed = b.elapsed;
            return;
        }
        if let Some(rows) = b.pending["animals"].as_array() {
            pop.elapsed = scalar(&b.pending["elapsed"], 0., 1e9).unwrap_or(0.);
            for a in &mut pop.actors {
                if let Some(saved) = rows
                    .iter()
                    .find(|r| r["key"] == a.key)
                    .and_then(|r| recalled(*a, r))
                {
                    *a = saved;
                }
            }
        }
        b.pending = Value::Null;
        b.residents.clone_from(&pop.actors);
        b.elapsed = pop.elapsed;
    });
}

pub(super) fn publish(pop: &Population) {
    CURRENT.with_borrow_mut(|b| {
        if b.spec == pop.spec && b.epoch == pop.epoch {
            b.elapsed = pop.elapsed;
            b.residents.clone_from(&pop.actors);
        }
    });
}

// Run this check with actual navigation and obstruction data, leaving the
// renderer, its active residents and the user's files untouched.
pub(in crate::island) fn verify(id: &str, spec: world::Spec) -> Result<(), String> {
    let live = CURRENT.take();
    let result = exercise(id, spec);
    CURRENT.set(live);
    result
}
fn exercise(id: &str, spec: world::Spec) -> Result<(), String> {
    let mut save = library::new(spec, "Land memory check".into(), Camera::new());
    save.id = id.into();
    let mut pop = Population::default();
    restore(id, spec, &Value::Null);
    resume(&mut pop, spec);
    if pop.actors.is_empty() {
        return Err("No land residents on current world".into());
    }
    let islands = atoll::islands_for(spec.seed, spec.generator);
    for island in 0..islands.len() {
        for step in 0..245 {
            let observer = if (138..158).contains(&step) {
                pop.actors
                    .iter()
                    .find(|a| a.island == island && a.k == Doe)
                    .ok_or("No doe in land simulation")?
                    .p
                    + Vec3::Y * 1.52
                    + Vec3::X * 0.35
            } else {
                islands[island].o.with_y(65.)
            };
            pop.tick(observer);
        }
    }
    publish(&pop);
    let experienced =
        |test: fn(Experience) -> bool| pop.actors.iter().filter(|a| test(a.learned)).count();
    let counts = [
        experienced(|h| h.visitor > 0.),
        experienced(|h| h.risk > 0.),
        experienced(|h| h.reward > 0.),
        experienced(|h| h.affinity > 0.),
        experienced(|h| h.lead > 0.),
    ];
    if counts[..4].contains(&0) {
        return Err(format!(
            "Land memory check did not cover all encounters {counts:?}"
        ));
    }
    save.herds = snapshot(id).ok_or("No land snapshot")?;
    let reopened = library::roundtrip(&save)?;
    let keyset: std::collections::BTreeSet<_> = pop.actors.iter().map(|a| a.key).collect();
    if keyset.len() != pop.actors.len() {
        return Err("Resident keys collided".into());
    }
    let mut expected = Population {
        spec: Some(spec),
        actors: pop.actors.clone(),
        elapsed: pop.elapsed,
        ..Default::default()
    };

    // Switching to an equal-spec world does not force a renderer rebuild.
    // A late publish queued for the first world cannot taint the new one.
    restore("same-seed", spec, &reopened.herds);
    publish(&pop);
    resume(&mut pop, spec);
    if snapshot(id).is_some()
        || pop
            .actors
            .iter()
            .any(|a| a.learned != Experience::default())
    {
        return Err("Animal history escaped its world".into());
    }
    restore(id, spec, &reopened.herds);
    resume(&mut pop, spec);
    if pop.actors.len() != expected.actors.len()
        || pop.actors.iter().zip(&expected.actors).any(|(a, b)| {
            a.key != b.key || a.learned != b.learned || a.p.distance(b.p) > 0.01 || a.f != b.f
        })
    {
        return Err("Land positions or habits changed after reopening".into());
    }
    if snapshot(id).as_ref() != Some(&reopened.herds) {
        return Err("Land snapshot not stable across restart".into());
    }
    // Continuing both branches must also yield the same next decisions.
    for m in islands {
        for _ in 0..32 {
            let observer = m.o.with_y(65.);
            expected.tick(observer);
            pop.tick(observer);
        }
    }
    if expected
        .actors
        .iter()
        .zip(&pop.actors)
        .any(|(a, b)| record(a) != record(b))
    {
        return Err("Land movement diverged on the first steps after load".into());
    }
    eprintln!("Land memory restored {} residents. Wary {}, danger {}, grazing {}, companions {}, tracking {}. Same-seed isolation and {} further ticks passed.",
        expected.actors.len(),counts[0],counts[1],counts[2],counts[3],counts[4],32 * islands.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn world_switches_reset_land_animals_even_for_identical_seeds() {
        let save = library::new(world::active(), "Heritage".into(), Camera::new());
        if save.spec.generator >= 8 {
            verify(&save.id, save.spec).unwrap();
        }
    }
    #[test]
    fn older_animals_restore_before_stance_was_added() {
        let spec = world::active();
        if spec.generator < 8 {
            return;
        }
        let mut group = Population::default();
        group.spawn(spec);
        let plain = *group.actors.iter().find(|a| a.k == Pheasant).unwrap();
        let mut bird = plain;
        bird.mode = Mode::Flush;
        bird.flight = 0.27;
        bird.learned.risk = 0.44;
        let data = record(&bird);
        let live = recalled(plain, &data).unwrap();
        assert_eq!(live.mode, Mode::Flush);
        assert_eq!(live.flight, bird.flight);
        let mut legacy = record(&plain);
        legacy.as_object_mut().unwrap().remove("stance");
        let old = recalled(plain, &legacy).unwrap();
        assert_eq!(old.flight, 0.);
        assert_eq!(old.posture, 0.);
        assert_eq!(old.mode, plain.mode);
    }
    #[test]
    fn experience_changes_an_animals_choices() {
        let mut shy = Experience::default();
        let mut calm = Experience::default();
        for _ in 0..220 {
            shy.fade();
            calm.fade();
            assert!(shy.encounter(Vec3::Z, Doe, 1.));
            assert!(!calm.encounter(Vec3::Z, Doe, 5.));
        }
        assert!(shy.encounter(Vec3::Z, Doe, 4.65));
        assert!(!calm.encounter(Vec3::Z, Doe, 4.1));
        for _ in 0..80 {
            calm.graze(Vec3::Z * 5.);
            calm.familiar(112);
        }
        assert_eq!(calm.revisit(Doe, Vec3::ZERO, 0.1), Some(Vec3::Z * 5.));
        calm.danger = Vec3::Z * 6.;
        calm.risk = 0.99;
        assert!(calm.revisit(Doe, Vec3::ZERO, 0.1).is_none());
        calm.familiar(218);
        assert_eq!(calm.companion, 112);
        for _ in 0..3000 {
            calm.fade();
        }
        assert_eq!(calm.revisit(Doe, Vec3::ZERO, 0.1), Some(Vec3::Z * 5.));
        calm.lead = 1.;
        calm.trail = Vec3::X * 7.;
        assert_eq!(calm.revisit(Fox, Vec3::ZERO, 0.1), Some(Vec3::X * 7.));
    }
    #[test]
    fn guard_seed_revision_and_bounds() {
        let spec = world::DEFAULT;
        let row = json!({"v":1,"id":"a","seed":spec.seed,"revision":spec.revision,"generator":spec.generator,"relief":spec.relief,"animals":[]});
        restore("a", spec, &row);
        assert_eq!(snapshot("a").unwrap(), row);
        for other in [
            world::Spec {
                seed: spec.seed.wrapping_add(1),
                ..spec
            },
            world::Spec {
                revision: spec.revision + 1,
                ..spec
            },
            world::Spec {
                relief: spec.relief + 1,
                ..spec
            },
        ] {
            restore("a", other, &row);
            assert!(snapshot("a").is_none());
        }
        let mut big = row;
        big["animals"] = Value::Array(vec![Value::Null; MAX + 1]);
        restore("a", spec, &big);
        assert!(snapshot("a").is_none());
        assert!(point(&json!([f32::NAN.to_bits(), 1, 0])).is_none());
        assert!(point(&json!([1, 2])).is_none());
    }
}
