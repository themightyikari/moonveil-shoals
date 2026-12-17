use super::*;
use furnish::Mode;
pub(super) fn address(p: Vec3) -> [i32; 3] {
    (p * 100.).round().as_ivec3().to_array()
}
pub(in crate::island) fn vacate(p: Vec3) {
    COUNTY.with_borrow_mut(|b| {
        if b.log.bed == Some(address(p)) {
            b.log.bed = None
        }
    });
}
fn resident(b: &County, p: Vec3) -> Option<(u64, usize)> {
    b.lots
        .iter()
        .filter(|l| l.tenant && !b.owned(l) && l.near(p, 0.1))
        .find(|l| {
            l.parts
                .iter()
                .any(|a| matches!(a.k, 357 | 62..=65) && address(a.p) == address(p))
        })
        .map(|l| (l.id, l.trade()))
}
fn on_loan(p:Vec3)->bool {
    awakening::active() && p.distance(awakening::at(16.41,awakening::DECK,-0.95))<0.12 && !awakening::memory().shelter
}
pub(in crate::island) fn bed_hint(p: Vec3) -> String {
    if on_loan(p){return "Ask Neri on the pier about shelter".into()}
    COUNTY.with_borrow(|b| {
        if let Some((id, role)) = resident(b, p) {
            format!("Bed belongs to {}", owner_in(b, id, role))
        } else if b.log.bed == Some(address(p)) {
            "Your bed   /   Sleep to dusk or dawn".into()
        } else {
            "Claim bed for yourself".into()
        }
    })
}
pub(in crate::island) fn claim_bed(p: Vec3) -> Result<(), String> {
    if on_loan(p){return Err("Ask Neri on the pier about shelter".into())}
    COUNTY.with_borrow_mut(|b| {
        if let Some((id, role)) = resident(b, p) {
            return Err(format!("This bed belongs to {}", owner_in(b, id, role)));
        }
        if b.log.bed == Some(address(p)) {
            return Ok(());
        }
        b.log.bed = Some(address(p));
        Err("Bed claimed. Use again to sleep.".into())
    })
}
pub(in crate::island) struct Target {
    pub item: furnish::Item,
    pub role: usize,
    pub key: u64,
    pub owned: bool,
    pub price: u32,
    id: u64,
    lot: usize,
    j: usize,
    confirm: bool,
}
impl Target {
    pub fn name(&self) -> &'static str {
        NAMES[self.role]
    }
    pub fn k(&self) -> usize {
        self.item.s.k
    }
    pub fn mode(&self) -> Option<Mode> {
        (self.k() >= 344).then(|| furnish::spec(self.k()).mode)
    }
    pub fn deed(&self) -> bool {
        !self.owned
            && (matches!(self.role, 21..=23)
                || matches!(
                    self.mode(),
                    Some(
                        Mode::Sign
                            | Mode::Wall
                            | Mode::Arch
                            | Mode::Column
                            | Mode::Beam
                            | Mode::Roof
                    )
                ))
    }
    pub fn prompt(&self) -> String {
        let label = if self.role == 19 {
            "Castle walls and towers"
        } else {
            self.name()
        };
        if self.confirm {
            return format!("Confirm   /   {label}   /   {} coins", self.price);
        }
        if self.price == 0 {
            format!("Claim abandoned {}   /   Free", self.name().to_lowercase())
        } else {
            format!("Buy {label}   /   {} coins", self.price)
        }
    }
    fn validate<'a>(&self, b: &'a County) -> Result<&'a Lot, String> {
        b.lots
            .get(self.lot)
            .filter(|l| l.id == self.id && self.j < l.parts.len() && b.intact(l, self.j))
            .ok_or("Site changed".into())
    }
    pub fn buy(
        &self,
        now: f32,
        coins: &mut u32,
        pending: impl Fn(u64) -> bool,
    ) -> Result<String, String> {
        COUNTY.with_borrow_mut(|b| {
            let l = self.validate(b)?;
            if b.owned(l) || !self.deed() {
                return Err("Check the property sign".into());
            }
            let deeds: Vec<_> = b
                .lots
                .iter()
                .filter(|v| {
                    v.id == l.id
                        || (l.role == 19 && v.district == l.district && matches!(v.role, 15 | 20))
                })
                .map(|v| v.id)
                .collect();
            if deeds.iter().any(|&id| pending(id)) {
                return Err("Collect outstanding orders before buying".into());
            }
            if *coins < l.price() {
                return Err(format!(
                    "{} costs {} coins. You have {}.",
                    l.name(),
                    l.price(),
                    coins
                ));
            }
            if !confirmed(b, l.id, now) {
                let note = if l.role == 19 {
                    "Transfers all towers and walls. Guards leave."
                } else if l.tenant {
                    "Resident leaves and shop closes."
                } else {
                    "Transfers this property."
                };
                let msg = format!("{note} Use again for {} coins.", l.price());
                b.confirm = Some((self.id, now));
                return Ok(msg);
            }
            *coins -= l.price();
            b.log.deeds.extend(deeds);
            b.confirm = None;
            Ok(format!(
                "{} claimed. Dismantle individual pieces to salvage.",
                self.name()
            ))
        })
    }
    pub fn toggle(&self, eye: Vec3) -> Result<String, String> {
        COUNTY.with_borrow_mut(|b| {
            let l = self.validate(b)?;
            let open = !b.open(l, self.j);
            if self.mode() != Some(Mode::Door)
                || furnish::blocks(&l.parts[self.j].item(open), eye, 1.62)
            {
                return Err("Step clear of the doorway".into());
            }
            if open {
                b.log.flipped.remove(&self.key);
            } else {
                b.log.flipped.insert(self.key);
            }
            b.invalidate(self.id);
            Ok(if open { "Opened door" } else { "Closed door" }.into())
        })
    }
    pub fn remove(&self) -> Result<(), String> {
        COUNTY.with_borrow_mut(|b| {
            let l = self.validate(b)?;
            if !b.owned(l) {
                return Err("Claim this property first".into());
            }
            if matches!(self.k(), 357 | 62..=65) && b.log.bed == Some(address(self.item.s.p)) {
                b.log.bed = None
            }
            b.log.gone.insert(self.key);
            b.log.labels.remove(&self.key);
            b.log.flipped.remove(&self.key);
            b.log.crops.remove(&self.key);
            b.invalidate(self.id);
            Ok(())
        })
    }
    pub fn harvest(&self, day: u32) -> Result<(), String> {
        COUNTY.with_borrow_mut(|b| {
            self.validate(b)?;
            if !self.owned {
                return Err("Claim this garden first".into());
            }
            if b.log.crops.get(&self.key).is_some_and(|v| *v >= day) {
                return Err("Come back tomorrow".into());
            }
            b.log.crops.insert(self.key, day);
            b.invalidate(self.id);
            Ok(())
        })
    }
}
fn confirmed(b: &County, id: u64, now: f32) -> bool {
    b.confirm
        .is_some_and(|(lot, when)| lot == id && (0.12..=7.).contains(&(now - when)))
}
pub(in crate::island) fn dawn(day: u32) {
    COUNTY.with_borrow_mut(|b| {
        if b.log.crops.values().any(|&d| day > d) {
            b.log.crops.retain(|_, d| day <= *d);
            b.rev = version();
            b.changes.clear();
        }
    })
}
pub(in crate::island) fn hit(c: Camera, range: f32) -> Option<Target> {
    if world::active().generator < 12 {
        return None;
    }
    ensure();
    COUNTY.with_borrow(|b| {
        let mut best = range;
        let mut result = None;
        for (i, l) in b
            .lots
            .iter()
            .enumerate()
            .filter(|(_, l)| l.near(c.eye, range + 0.8))
        {
            for (j, p) in l.parts.iter().enumerate() {
                if !b.intact(l, j) {
                    continue;
                }
                let open = b.open(l, j);
                let Some(t) = (if p.k >= 344 {
                    furnish::trace(p.site(), c)
                } else {
                    let half = match p.k {
                        151..=162 => vec3(0.55, 0.29, 0.55),
                        26 => vec3(0.87, 0.54, 0.48),
                        _ => vec3(0.55, 0.56, 0.52),
                    };
                    construction::ray_box(
                        c.eye,
                        c.dir(),
                        p.p + Vec3::Y * half.y,
                        rotate(half, p.r).abs(),
                    )
                }) else {
                    continue;
                };
                if t < 0.025 || t > best {
                    continue;
                }
                if p.k >= 344 {
                    let s = furnish::spec(p.k);
                    let q = local(c.eye + c.dir() * t - p.p, p.r);
                    if (s.mode == Mode::Arch || open)
                        && q.x.abs() < s.top.max(s.dims.x * 0.66)
                        && q.y < s.dims.y - 0.32
                    {
                        continue;
                    }
                }
                best = t;
                let key = l.key(j);
                let mut item = p.item(open);
                if let Some(text) = b.log.labels.get(&key) {
                    item.text = text.clone()
                }
                result = Some(Target {
                    item,
                    role: l.role,
                    key,
                    owned: b.owned(l),
                    price: l.price(),
                    id: l.id,
                    lot: i,
                    j,
                    confirm: confirmed(b, l.id, c.t),
                });
            }
        }
        result
    })
}
pub(in crate::island) fn label(s: Site, txt: &str) -> Result<String, String> {
    let text = txt.trim();
    if text.is_empty() || text.len() > 16 || !text.bytes().all(|v| (32..127).contains(&v)) {
        return Err("Use 1 to 16 letters or numbers".into());
    }
    COUNTY.with_borrow_mut(|b| {
        let (id, key) = b
            .lots
            .iter()
            .filter(|l| b.owned(l))
            .find_map(|l| {
                l.parts
                    .iter()
                    .enumerate()
                    .find(|(j, a)| {
                        a.site() == s && furnish::spec(s.k).mode == Mode::Sign && b.intact(l, *j)
                    })
                    .map(|(j, _)| (l.id, l.key(j)))
            })
            .ok_or("Claim the building before editing signs")?;
        b.log.labels.insert(key, text.into());
        b.invalidate(id);
        Ok(format!("Sign reads {text}"))
    })
}
pub(in crate::island) fn capture(mut add: impl FnMut(Site, String)) {
    COUNTY.with_borrow(|b| {
        for l in b.lots.iter().filter(|v| b.owned(v)) {
            for (j, p) in l.parts.iter().enumerate() {
                if b.intact(l, j) {
                    add(
                        p.site(),
                        b.log.labels.get(&l.key(j)).unwrap_or(&p.text).clone(),
                    )
                }
            }
        }
    })
}
