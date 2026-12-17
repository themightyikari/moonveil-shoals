//! Shore and boat fishing. The catch ledger belongs to a patch of water,
//! not the gear. Rebuilding a trap cannot refill a depleted nursery.
use super::*;
use serde_json::{json, Value};
use std::{cell::RefCell, collections::BTreeMap};
mod art;
mod review;
pub(super) use art::{draw, model, size};
pub(super) use review::review;
#[cfg(test)]
mod tests;
type Cell = (i32, i32);
const PATCH: f32 = 28.;
const LIMIT: usize = 8192;
const RECOVERY: f64 = 84.;
fn cell(p: Vec3) -> Cell {
    ((p.x / PATCH).floor() as i32, (p.z / PATCH).floor() as i32)
}
fn mooring(k: usize, p: Vec3) -> (usize, i32, i32) {
    (k, (p.x * 4.).round() as i32, (p.z * 4.).round() as i32)
}
pub(super) fn forget(k: usize, p: Vec3) {
    COAST.with_borrow_mut(|b| {
        b.gear.remove(&mooring(k, p));
        if b.line
            .is_some_and(|f| f.kind == k && mooring(k, f.origin) == mooring(k, p))
        {
            b.line = None;
        }
    });
}
fn key((x, z): Cell, salt: u64) -> u64 {
    world::key(world::active().seed, 0x5aa67b3, x, z, salt)
}
fn cap(c: Cell) -> u32 {
    4 + (key(c, 233) % 4) as u32
}
#[derive(Clone, Copy, Debug, Default)]
struct Bank {
    debt: u32,
    next: f64,
    serial: u32,
}
impl Bank {
    fn replenish(&mut self, now: f64) {
        if self.debt != 0 && now >= self.next {
            let n = 1 + ((now - self.next) / RECOVERY).min(self.debt as f64) as u32;
            self.debt = self.debt.saturating_sub(n);
            if self.debt == 0 {
                self.next = 0.
            } else {
                self.next += RECOVERY * n as f64
            }
        }
    }
    fn take(&mut self, now: f64, total: u32, n: u32) -> u32 {
        self.replenish(now);
        let n = n.min(total.saturating_sub(self.debt));
        if self.debt == 0 && n != 0 {
            self.next = now + RECOVERY;
        }
        self.debt += n;
        self.serial = self.serial.wrapping_add(n);
        n
    }
}
#[derive(Clone, Copy)]
struct Bow {
    seat: Vec3,
    heading: Vec3,
}
#[derive(Clone, Copy)]
struct Float {
    target: Vec3,
    origin: Vec3,
    bow: Option<Bow>,
    age: f32,
    bite: f32,
    window: f32,
    bonus: bool,
    kind: usize,
    sample: u64,
}
#[derive(Clone, Copy)]
struct Flash {
    p: Vec3,
    to: Vec3,
    bow: Option<Bow>,
    age: f32,
    kind: usize,
    n: u32,
}
#[derive(Clone, Copy)]
pub(super) struct Drift {
    pub pos: Vec3,
    pub count: usize,
    pub scare: Option<Vec3>,
    pub key: u64,
}
#[derive(Clone, Default)]
struct Coast {
    time: f64,
    banks: BTreeMap<Cell, Bank>,
    gear: BTreeMap<(usize, i32, i32), f64>,
    bait: u32,
    pending: Option<Bow>,
    line: Option<Float>,
    flash: Option<Flash>,
    drift: Option<Drift>,
    leave: f32,
    // A sighting by the school affects the next simulation step. Rendering
    // alone must not advance fishing, debit a patch or generate a catch.
    predator: Option<Vec3>,
    alarm: f32,
}
thread_local! {static COAST:RefCell<Coast>=RefCell::new(Coast::default());}
pub(super) fn save() -> Value {
    COAST.with_borrow(|b| {
        let banks = b
            .banks
            .iter()
            .map(|(&(x, z), a)| (x, z, a.debt, a.next, a.serial))
            .collect::<Vec<_>>();
        let traps = b
            .gear
            .iter()
            .map(|(&(k, x, z), &next)| (k, x, z, next))
            .collect::<Vec<_>>();
        json!({"seconds":b.time,"bait":b.bait,"grounds":banks,"traps":traps})
    })
}
pub(super) fn load(v: &Value) {
    let mut b = Coast::default();
    b.time = v["seconds"].as_f64().unwrap_or(0.).clamp(0., 1e11);
    b.bait = v["bait"].as_u64().unwrap_or(0).min(24) as u32;
    for row in v["grounds"].as_array().into_iter().flatten().take(LIMIT) {
        if let Ok((x, z, debt, next, serial)) =
            serde_json::from_value::<(i32, i32, u32, f64, u32)>(row.clone())
        {
            if x.unsigned_abs() <= 64
                && z.unsigned_abs() <= 64
                && debt <= 7
                && next <= b.time + RECOVERY + 0.001
                && next >= 0.
            {
                b.banks.insert((x, z), Bank { debt, next, serial });
            }
        }
    }
    for row in v["traps"].as_array().into_iter().flatten().take(LIMIT) {
        if let Ok((kind, x, z, next)) =
            serde_json::from_value::<(usize, i32, i32, f64)>(row.clone())
        {
            if matches!(kind, 290 | 291 | 295..=297)
                && next >= 0.
                && next <= b.time + 200.
                && x.unsigned_abs() < 8192
                && z.unsigned_abs() < 8192
            {
                b.gear.insert((kind, x, z), next);
            }
        }
    }
    COAST.with(|a| a.replace(b));
}
pub(super) fn drift() -> Option<Drift> {
    COAST.with_borrow(|b| b.drift)
}
pub(super) fn sight(p: Option<Vec3>) {
    COAST.with_borrow_mut(|b| b.predator = p)
}
pub(super) fn active() -> bool {
    COAST.with_borrow(|b| b.line.is_some())
}
// Camera orbit must not move the pole. Pass the actual mounting point
// before casting and update it as the boat turns, rolls or drifts.
pub(super) fn bow(seat: Vec3, heading: Vec3) {
    if !seat.is_finite() || !heading.is_finite() {
        return;
    }
    let bow = Some(Bow {
        seat: seat.with_y(0.),
        heading: heading.with_y(0.).normalize_or(Vec3::Z),
    });
    COAST.with_borrow_mut(|b| match &mut b.line {
        Some(f) if f.bow.is_some() => f.bow = bow,
        None => b.pending = bow,
        _ => (),
    })
}
pub(super) fn advance(seconds: f32) {
    if !seconds.is_finite() || seconds <= 0. {
        return;
    }
    COAST.with_borrow_mut(|b| {
        b.time += seconds as f64;
        b.pending = None;
        b.line = None;
        b.drift = None;
        b.flash = None;
        b.predator = None;
        b.alarm = 0.;
    })
}
pub(super) fn tick(dt: f32, c: Camera) {
    if !(dt > 0. && dt.is_finite()) {
        return;
    }
    COAST.with_borrow_mut(|b| b.step(dt, c.eye));
}
impl Coast {
    fn step(&mut self, dt: f32, eye: Vec3) {
        self.time += dt as f64;
        if let Some(fx) = &mut self.flash {
            fx.age += dt;
            if fx.age > 0.89 {
                self.flash = None
            }
        }
        self.alarm = (self.alarm - dt).max(0.);
        if let Some(d) = &mut self.drift {
            if let Some(p) = self
                .predator
                .take()
                .filter(|p| p.distance_squared(d.pos) < 55.)
            {
                self.alarm = 1.62;
                d.scare = Some(p);
            } else if self.alarm == 0. {
                d.scare = None
            }
            if self.line.is_none() {
                self.leave -= dt;
                if self.leave <= 0. || d.pos.distance_squared(eye) > 35. * 35. {
                    self.drift = None;
                }
            }
        }
        if let Some(f) = &mut self.line {
            if f.target.distance_squared(eye) > 22. * 22.
                || eye.y < -1.2
                || f.bow
                    .is_some_and(|b| b.seat.distance_squared(f.target) > 11. * 11.)
            {
                self.line = None;
                return;
            }
            f.age += dt;
            if self.alarm > 0. {
                f.bite = f.bite.max(f.age + 1.25);
            }
            if f.age > f.bite + f.window || f.age > 15. {
                self.line = None;
            }
        }
    }
    fn population(&mut self, p: Vec3) -> (u32, u32, Bank) {
        let patch = cell(p);
        let a = self.banks.entry(patch).or_default();
        a.replenish(self.time);
        let total = cap(patch);
        (total.saturating_sub(a.debt), total, *a)
    }
    fn cast(
        &mut self,
        k: usize,
        p: Vec3,
        origin: Vec3,
        c: Camera,
        bow: Option<Bow>,
    ) -> Result<String, &'static str> {
        let (left, max, a) = self.population(p);
        if left == 0 {
            return Err("This shoal needs time to recover. Move farther down the coast.");
        }
        let id = key(cell(p), a.serial as u64);
        let twilight = feeding(c.sky.hour);
        let bonus = self.bait > 0;
        let nursery = harbor::nearest(p, 297, 9.).is_some();
        let bite = (2.94 + ((id >> 36) % 118) as f32 * 0.01 + (max - left) as f32 * 0.18
            - 0.93 * twilight
            - 0.72 * u8::from(bonus) as f32
            - 0.51 * u8::from(nursery) as f32)
            .max(1.45);
        let window = match k {
            292 => 2.65,
            293 => 2.25,
            _ => 1.86,
        } + 0.42 * u8::from(bonus) as f32;
        if bonus {
            self.bait -= 1;
        }
        self.line = Some(Float {
            target: p,
            origin,
            bow,
            age: 0.,
            bite,
            window,
            bonus,
            kind: k,
            sample: id,
        });
        self.drift = Some(Drift {
            pos: p - Vec3::Y * 0.74,
            count: left as usize + 3,
            scare: None,
            key: id,
        });
        self.leave = 3.8;
        self.flash = None;
        self.alarm = 0.;
        self.predator = None;
        Ok(format!(
            "Watch the float    /    {left} of {max} fish    /    {} bait",
            self.bait
        ))
    }
    fn reel(&mut self, s: &mut [u32; 12]) -> Result<String, &'static str> {
        let Some(f) = self.line.take() else {
            return Err("Cast a line first");
        };
        if self.alarm > 0. {
            return Ok("Line retrieved. A hunter scattered the school.".into());
        }
        if f.age < f.bite {
            return Ok("Reeled in early. Wait for the float to dip.".into());
        }
        let patch = cell(f.target);
        let haul = if f.kind == 292 || f.bonus { 2 } else { 1 };
        let n = self
            .banks
            .entry(patch)
            .or_default()
            .take(self.time, cap(patch), haul);
        if n == 0 {
            return Err("Shoal depleted");
        }
        self.flash = Some(Flash {
            p: f.target,
            to: f.bow.map_or(f.origin, |b| b.seat + Vec3::Y * 1.08),
            bow: f.bow,
            n,
            age: 0.,
            kind: (f.sample % 3) as usize,
        });
        if let Some(d) = &mut self.drift {
            d.count = d.count.saturating_sub(n as usize);
            d.scare = Some(f.target);
        }
        self.alarm = 0.82;
        s[6] = s[6].saturating_add(n);
        Ok(format!(
            "Landed {n} {}    /    Raw meat +{n}",
            ["silver bream", "blue runner", "reef perch"][(f.sample % 3) as usize]
        ))
    }
    fn gear(
        &mut self,
        k: usize,
        p: Vec3,
        s: &mut [u32; 12],
        t: &mut [u32; 2],
    ) -> Result<String, &'static str> {
        match k {
            294 => {
                if self.bait > 20 {
                    return Err("Bait pouch is full");
                }
                if t[0] == 0 {
                    return Err("Bring one kelp frond to make bait");
                }
                t[0] -= 1;
                self.bait += 4;
                return Ok(format!("Bait +4    /    {} ready", self.bait));
            }
            298 => {
                if t[0] == 0 {
                    return Err("Hang one kelp frond on the rail");
                }
                t[0] -= 1;
                s[10] = s[10].saturating_add(2);
                return Ok("Dried kelp    /    Fibre +2".into());
            }
            299 => {
                if t[1] == 0 {
                    return Err("Bring one shell to sort into hook bait");
                }
                if self.bait > 21 {
                    return Err("Bait pouch is full");
                }
                t[1] -= 1;
                self.bait += 3;
                return Ok(format!("Sorted shells    /    {} bait ready", self.bait));
            }
            290 | 291 | 295..=297 => {}
            _ => return Err("Choose fishing gear"),
        }
        let wait = match k {
            290 => 48.,
            291 => 94.,
            295 => 64.,
            296 => 56.,
            _ => 90.,
        };
        let id = mooring(k, p);
        let Some(&at) = self.gear.get(&id) else {
            if self.gear.len() >= LIMIT {
                return Err("Too many active lines");
            }
            self.gear.insert(id, self.time + wait);
            return Ok(format!("Set gear    /    Check in {wait:.0} seconds"));
        };
        if at > self.time {
            return Ok(format!(
                "Still soaking    /    {:.0} seconds",
                (at - self.time).ceil()
            ));
        }
        let result = match k {
            295 => {
                t[1] = t[1].saturating_add(2);
                "Shells +2".into()
            }
            296 => {
                t[0] = t[0].saturating_add(2);
                "Kelp +2".into()
            }
            297 => {
                let (left, total, _) = self.population(p);
                if left == total {
                    return Ok("The nursery is full of young fish".into());
                }
                if let Some(a) = self.banks.get_mut(&cell(p)) {
                    a.debt -= 1;
                    if a.debt == 0 {
                        a.next = 0.;
                    }
                }
                "Released juveniles    /    Local fish +1".into()
            }
            _ => {
                let q = cell(p);
                let n = self.banks.entry(q).or_default().take(
                    self.time,
                    cap(q),
                    if k == 291 { 2 } else { 1 },
                );
                if n == 0 {
                    return Err("Give the local fish time to return");
                }
                s[6] = s[6].saturating_add(n);
                format!("Emptied trap    /    Raw meat +{n}")
            }
        };
        self.gear.insert(id, self.time + wait);
        Ok(result)
    }
}
fn feeding(hour: f32) -> f32 {
    (1. - ((hour.rem_euclid(12.) - 6.).abs() / 3.3).min(1.)).powi(2)
}
pub(super) fn use_at(
    k: usize,
    p: Vec3,
    c: Camera,
    stock: &mut [u32; 12],
    tides: &mut [u32; 2],
) -> Result<String, &'static str> {
    COAST.with_borrow_mut(|b| {
        let bow = b.pending.take().filter(|_| k == 0);
        if b.line.is_some() {
            return b.reel(stock);
        }
        if !p.is_finite() || p.distance_squared(c.eye) > 22. * 22. {
            return Err("Move closer to the water");
        }
        if !matches!(k, 0 | 292 | 293) {
            return b.gear(k, p, stock, tides);
        }
        let toward = (p - c.eye)
            .with_y(0.)
            .normalize_or(c.dir().with_y(0.).normalize_or(Vec3::Z));
        let start = if k == 293 {
            p + Vec3::Y * 1.46
        } else if k == 292 {
            p + Vec3::Y * 1.28
        } else {
            let reach = (c.eye - p).with_y(0.).length();
            p - toward * reach.min(4.1) + Vec3::Y * 1.04
        };
        let p = if k == 293 { p + toward * 3.4 } else { p }.with_y(0.);
        if terrain::rock_top(p.x, p.z) > -0.89 || p.x.abs().max(p.z.abs()) > world::bound() - 1. {
            return Err("Aim over deeper water");
        }
        b.cast(k, p, start, c, bow)
    })
}
pub(super) fn hint() -> Option<String> {
    COAST.with_borrow(|b| {
        let f = b.line?;
        Some(if b.alarm > 0. {
            "Hunter nearby    /    Wait for the shoal".into()
        } else if f.age >= f.bite {
            format!("Reel now!    {:.1} s", f.window - (f.age - f.bite))
        } else if f.age + 0.62 > f.bite {
            "A nibble    /    Wait for the dip".into()
        } else {
            "Fishing    /    Watch the float".into()
        })
    })
}
pub(super) fn help(k: usize) -> &'static str {
    match k {
        290 => "Set over water. Check after 48 seconds for one fish.",
        291 => "Set in the shallows. After 94 seconds take up to two fish.",
        292 => "Use to lower the net. Use again when the float dips.",
        293 => "Face open water. Cast and wait for the float to dip, then reel.",
        294 => "One kelp makes four bait. Each baited cast can catch two fish.",
        295 => "Set in water. Gather two shells every 64 seconds.",
        296 => "Set in water. Cut two new kelp fronds after 56 seconds.",
        297 => "Fish bite sooner nearby. Check after 90 s to release juveniles.",
        298 => "Dry one kelp frond into two fibre.",
        299 => "Sort a shell into three pieces of bait for the next casts.",
        _ => "Cast over water. Wait for the float to dip, then reel.",
    }
}
