//! A cut trunk rotates around the remaining hinge. The angular acceleration
//! for a rod pivoting about one end is 3g sin(theta) / (2L). Each contact
//! sweeps from the old angle to the new one, even on a long render frame.
use super::*;
const MAX_GENERATIONS: u8 = 5;
const MAX_MOVING: usize = 12;
const IMPACT_DURATION: f32 = 0.61;
#[derive(Clone, Copy, Debug)]
pub(in crate::island) struct Cut {
    pub(in crate::island) hits: u8,
    pub(super) direction: i16,
    pub(super) harvest: harvest::Harvest,
    pub(super) uprooted: bool,
    pub(in crate::island) age: f32,
    pub(super) angle: f32,
    pub(super) speed: f32,
    pub(super) stop: f32,
    pub(super) impact: f32,
    pub(super) generation: u8,
}
impl Default for Cut {
    fn default() -> Self {
        Self {
            hits: 0,
            direction: 0,
            harvest: Default::default(),
            uprooted: false,
            age: 99.,
            angle: 0.,
            speed: 0.,
            stop: 0.,
            impact: IMPACT_DURATION,
            generation: 0,
        }
    }
}
impl Cut {
    pub(super) fn dir(self) -> Vec3 {
        let (s, c) = (self.direction as f32 * 0.001).sin_cos();
        vec3(c, 0., s)
    }
    pub(in crate::island) fn moving(self) -> bool {
        self.impact < IMPACT_DURATION
    }
    pub(in crate::island) fn contact(&mut self, hits: u8, away: Vec3, felled: bool) {
        self.age = 0.;
        self.hits = hits;
        self.direction = (away.z.atan2(away.x) * 1000.).round() as i16;
        if felled {
            self.angle = 0.;
            self.stop = 0.;
            self.impact = -1.;
            self.speed = 0.43;
        }
    }
    pub(in crate::island) fn encode(self) -> Value {
        json!([
            self.direction,
            self.angle.to_bits(),
            self.speed.to_bits(),
            self.stop.to_bits(),
            self.impact.to_bits(),
            self.generation,
            self.harvest.encode()
        ])
    }
    pub(in crate::island) fn decode(hits: u8, felled: bool, v: &Value) -> Self {
        let mut c = Self {
            hits,
            ..Default::default()
        };
        c.direction = v[0].as_i64().unwrap_or(0).clamp(-3142, 3142) as i16;
        let number = |idx: usize, lo: f32, hi: f32| {
            let n = f32::from_bits(u32::try_from(v[idx].as_u64()?).ok()?);
            (lo..=hi).contains(&n).then_some(n)
        };
        if felled {
            c.harvest = harvest::Harvest::decode(&v[6]);
            if let (Some(a), Some(w), Some(stop), Some(i)) = (
                number(1, 0., 2.4),
                number(2, 0., 12.),
                number(3, 0., 2.4),
                number(4, -1., IMPACT_DURATION),
            ) {
                c.angle = a;
                c.speed = w;
                c.stop = stop;
                c.impact = i;
                c.generation = v[5].as_u64().unwrap_or(0).min(MAX_GENERATIONS as u64) as u8;
            }
        }
        c
    }
    pub(super) fn visible(self, tree: &Tree) -> bool {
        self.hits < tree.strikes() || self.whole() || self.moving()
    }
    pub(in crate::island) fn direction_and_angle(self, tree: &Tree) -> [[f32; 4]; 2] {
        let d = self.dir();
        let r = tree.r.clamp(0.075, 0.48);
        let hinge = tree.hinge();
        let angle = if self.impact >= 0. && self.moving() {
            let t = self.impact;
            self.angle - (0.046 * self.speed.min(2.7)) * (t * 14.3).sin().abs() * (-t * 5.8).exp()
        } else {
            self.angle
        };
        let follow = if self.age < 0.36 && !self.moving() {
            0.011 * (self.age * 32.).sin() * (-self.age * 8.).exp()
        } else {
            0.
        };
        [
            [d.x, d.z, angle + follow, r],
            [
                hinge.x,
                hinge.y,
                hinge.z,
                (self.hits as f32 / tree.strikes() as f32).min(1.),
            ],
        ]
    }
}
impl Tree {
    pub(in crate::island) fn crop(p: Vec3, h: f32, key: u64) -> Self {
        let mut t = Self::new(key, p, h, "Orchard", Vec::new(), None);
        t.r = (h * 0.041).clamp(0.061, 0.256);
        t
    }
    pub(super) fn hinge(&self) -> Vec3 {
        self.trunk(if self.name == "Orchard" {
            0.35
        } else {
            (self.h * 0.41).min(0.74)
        })
    }
    pub(super) fn shaft(&self) -> f32 {
        (self.h - (self.hinge().y - self.root.y)).max(0.62)
    }
    fn stop(&self, dir: Vec3, height: impl Fn(f32, f32) -> f32) -> f32 {
        let pivot = self.hinge();
        let length = self.shaft();
        let mut limit = 2.25f32;
        let steps = (length * 0.97 / 0.34).ceil().clamp(4., 70.) as usize;
        for i in 1..=steps {
            let x = length * 0.97 * i as f32 / steps as f32;
            let p = pivot + dir * x;
            let y = height(p.x, p.z).max(-0.08) - pivot.y + self.r * 0.86;
            // A rock taller than the crown blocks the trunk along its face.
            // A cliff that drops below the tip's path offers no support.
            let vertical = (length * length - x * x).max(0.).sqrt();
            if y >= -vertical {
                limit = limit.min(x.atan2(y.min(vertical)));
            }
        }
        limit.clamp(0.23, 2.25)
    }
}
// Compute the angle at which the falling shaft first reaches a neighbour.
// Horizontal, longitudinal and vertical bounds reject misses across ravines.
fn impact(a: &Tree, dir: Vec3, b: &Tree) -> Option<(f32, f32, f32)> {
    let pivot = a.hinge();
    let toward = b.root - pivot;
    let x = toward.dot(dir);
    let len = a.shaft();
    if x < 0.32 || x > len + a.r + b.r {
        return None;
    }
    let side = toward.dot(dir.cross(Y)).abs();
    let reach = a.r + b.r + 0.095 + (0.055 * len).min(0.58);
    if side >= reach {
        return None;
    }
    let along = (x - (reach * reach - side * side).sqrt() * 0.68).max(0.21);
    if along > len {
        return None;
    }
    let y = (len * len - along * along).sqrt();
    let top = (toward.y + b.h * 0.94).min(y);
    if toward.y > top || top < -y {
        return None;
    }
    let angle = along.atan2(top);
    Some((angle, along.hypot(top), 1. - 0.53 * (side / reach).powi(2)))
}
pub(super) fn physics(
    f: &mut Forest,
    dt: f32,
    height: impl Fn(f32, f32) -> f32 + Copy,
) -> (u32, u32) {
    let mut seeds = 0u32;
    let mut moving = f.cuts.values().filter(|c| c.moving()).count();
    for c in f.cuts.values_mut() {
        c.age = (c.age + dt).min(99.)
    }
    if moving == 0 {
        return (0, 0);
    }
    let mut falling: Vec<_> = f
        .trees
        .iter()
        .enumerate()
        .filter(|(_, t)| f.cuts.get(&t.id).is_some_and(|c| c.moving()))
        .map(|(i, t)| (t.id, i))
        .collect();
    falling.sort_unstable();
    for (id, i) in falling {
        let t = &f.trees[i];
        let mut cut = f.cuts[&id];
        if cut.impact >= 0. {
            cut.impact = (cut.impact + dt).min(IMPACT_DURATION);
            if !cut.moving() {
                f.dirty = true;
            }
            f.cuts.insert(id, cut);
            continue;
        }
        let dir = cut.dir();
        if cut.stop == 0. {
            cut.stop = t.stop(dir, height)
        }
        let prev = cut.angle;
        let len = t.shaft();
        let steps = (dt * 120.).ceil().max(1.) as u32;
        let h = dt / steps as f32;
        for _ in 0..steps {
            cut.speed += (14.715 / len * cut.angle.sin() - 0.051 * cut.speed) * h;
            cut.angle += cut.speed * h;
            if cut.angle >= cut.stop {
                cut.angle = cut.stop;
                cut.impact = 0.;
                break;
            }
        }
        if cut.generation < MAX_GENERATIONS && moving < MAX_MOVING {
            let mut contacts = Vec::new();
            for (k, tgt) in f.trees.iter().enumerate() {
                if k == i
                    || tgt.root.with_y(0.).distance_squared(t.root.with_y(0.)) > (len + 2.).powi(2)
                    || f.fallen(tgt)
                {
                    continue;
                }
                if let Some((angle, lever, quality)) = impact(t, dir, tgt) {
                    if angle > prev && angle <= cut.angle {
                        contacts.push((angle, tgt.id, k, lever, quality))
                    }
                }
            }
            contacts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            for (_, key, k, lever, quality) in contacts {
                if moving >= MAX_MOVING {
                    break;
                }
                let other = &f.trees[k];
                let mut hit = f.cuts.get(&key).copied().unwrap_or_default();
                let momentum = lever * cut.speed * quality * (t.r / other.r).clamp(0.44, 1.6);
                if momentum < 1.55 {
                    continue;
                }
                let next = (other.root - t.root).with_y(0.).normalize_or(dir);
                let n = other.strikes();
                let heavy =
                    momentum > (3.55 + other.r * 3.) * (1. - 0.54 * hit.hits as f32 / n as f32);
                let hits = if heavy { n } else { (hit.hits + 1).min(n) };
                hit.contact(hits, dir.lerp(next, 0.69), hits == n);
                if hits == n {
                    hit.generation = cut.generation + 1;
                    hit.speed = (0.2 + 0.067 * momentum).clamp(0.34, 1.2);
                    seeds += u32::from(world::mix(key ^ 0x4652554954) % 3 == 0);
                    moving += 1;
                }
                f.cuts.insert(key, hit);
                f.dirty = true;
                cut.speed *= 0.86;
            }
        }
        f.cuts.insert(id, cut);
    }
    // Secondary falls only release wood when both cutting stages and pickup finish.
    (0, seeds)
}
pub(in crate::island) fn take_seeds() -> u32 {
    std::mem::take(&mut FOREST.write().unwrap().seeds)
}
pub(in crate::island) fn advance(dt: f32) -> u32 {
    if !dt.is_finite() || dt <= 0. {
        return 0;
    }
    let mut f = FOREST.write().unwrap();
    let active = f.cuts.values().any(|c| c.moving());
    if !super::super::husbandry::in_motion(dt, active) {
        for c in f.cuts.values_mut() {
            c.age = (c.age + dt).min(99.);
        }
        return 0;
    }
    // Orchard entries participate in the same sweep. Their own garden save
    // owns their progress and income, including when loading mid-fall.
    let base = f.trees.len();
    for (t, cut) in super::super::husbandry::orchard() {
        if let Some(c) = cut {
            f.cuts.insert(t.id, c);
        }
        f.trees.push(t)
    }
    let (logs, seeds) = physics(&mut f, dt.min(0.25), terrain::rock_top);
    f.seeds = f.seeds.saturating_add(seeds);
    let mut updates = Vec::new();
    while f.trees.len() > base {
        let t = f.trees.pop().unwrap();
        if let Some(c) = f.cuts.remove(&t.id) {
            updates.push((t.id, c))
        }
    }
    super::super::husbandry::apply_impacts(&updates);
    logs
}

pub(in crate::island) fn review_chain() -> Result<(), String> {
    if std::env::var_os("MOONVEIL_WORLD_DIR").is_none() {
        return Err("Use a test save for tree impacts".into());
    }
    let registry = FOREST.read().unwrap();
    let mut picked = None;
    'pair: for tree in registry
        .trees
        .iter()
        .filter(|t| t.h > 5. && t.root.y > 0.4 && !registry.fallen(t))
    {
        for b in &registry.trees {
            if tree.id == b.id || registry.fallen(b) {
                continue;
            }
            let d = (b.root - tree.root).with_y(0.);
            if d.length() < 0.47 * tree.h || d.length() > 0.8 * tree.h || tree.r < b.r * 0.82 {
                continue;
            }
            let dir = d.normalize();
            if let Some((at, lever, quality)) = impact(tree, dir, b) {
                // Choose a naturally heavy enough source. A light or glancing
                // touch should only make a wound on a stronger neighbour.
                let nominal = (0.43_f32.powi(2) + 29.43 / tree.shaft() * (1. - at.cos())).sqrt();
                let contact = nominal * lever * quality * (tree.r / b.r).clamp(0.44, 1.6);
                if contact > 1.22 * (3.55 + b.r * 3.)
                    && at < tree.stop(dir, terrain::rock_top) - 0.03
                {
                    picked = Some(vec![tree.clone(), b.clone()]);
                    break 'pair;
                }
            }
        }
    }
    drop(registry);
    let Some(pair) = picked else {
        eprintln!("No suitable domino pair on this island");
        return Ok(());
    };
    let mut f = Forest {
        trees: pair,
        ..Default::default()
    };
    let at = f.trees[0].root;
    let dir = (f.trees[1].root - at).with_y(0.).normalize();
    let root = f.trees[0].id;
    let mut cut = Cut::default();
    cut.contact(f.trees[0].strikes(), dir, true);
    f.cuts.insert(root, cut);
    let mut earned = 0;
    for _ in 0..240 {
        earned += physics(&mut f, 1. / 30., terrain::rock_top).0;
    }
    if earned != 0 || !f.fallen(&f.trees[1]) || !f.cuts[&f.trees[1].id].whole() {
        return Err(format!(
            "Directional tree chain failed or credited wood early ({})",
            earned
        ));
    }
    eprintln!(
        "TREE CHAIN PASS seed {}    {:?} to {:?}    second trunk still intact",
        world::active().seed,
        at,
        f.trees[1].root
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn grove(seed: u64) -> Forest {
        let mut f = Forest::default();
        for (i, p) in [
            vec3(0., 2., 0.),
            vec3(6., 2., 0.),
            vec3(12., 2., 0.),
            vec3(5., 2., 3.),
        ]
        .into_iter()
        .enumerate()
        {
            let id = world::mix(seed + i as u64);
            f.trees
                .push(Tree::new(id, p, 9., "Fig", vec![(p + Y, 0.29)], None));
        }
        let mut c = Cut::default();
        c.contact(3, Vec3::X, true);
        f.cuts.insert(f.trees[0].id, c);
        f
    }
    #[test]
    fn swept_domino_falls_miss_offset_tree_and_survive_saving() {
        for seed in [405, 2036, 693417] {
            for dt in [1. / 120., 1. / 30., 0.095] {
                let mut f = grove(seed);
                let mut credit = 0;
                for frame in 0..(9. / dt) as usize {
                    credit += physics(&mut f, dt, |_, _| 2.).0;
                    if frame % 13 == 0 {
                        let save = snapshot(&f);
                        f = grove(seed);
                        restore(&mut f, &save);
                        assert_eq!(save, snapshot(&f));
                    }
                }
                assert_eq!(credit, 0);
                assert!(f.cuts.values().all(|c| c.whole()));
                assert_eq!(f.cuts.len(), 3);
                assert!(f.cuts.values().all(|c| !c.moving()));
                assert!(!f.fallen(&f.trees[3]));
                assert_eq!(physics(&mut f, 0.17, |_, _| 2.), (0, 0))
            }
        }
    }
    #[test]
    fn impact_deflects_a_light_tree_and_cannot_pay_again_after_reloading() {
        let mut f = grove(76);
        f.trees[0].r = 0.066;
        f.trees[1].r = 0.54;
        let mut payout = 0;
        for _ in 0..150 {
            payout += physics(&mut f, 1. / 60., |_, _| 2.).0;
        }
        assert_eq!(payout, 0);
        assert!(!f.fallen(&f.trees[1]));
        assert_eq!(f.cuts.get(&f.trees[1].id).map(|c| c.hits), Some(1));
        let saved = snapshot(&f);
        restore(&mut f, &saved);
        for _ in 0..30 {
            assert_eq!(physics(&mut f, 0.1, |_, _| 2.), (0, 0))
        }
        assert_eq!(snapshot(&f), saved);
    }
    #[test]
    fn rising_cliff_stops_a_tree_before_it_reaches_a_neighbour() {
        let mut f = grove(9);
        for _ in 0..200 {
            physics(&mut f, 0.04, |x, _| if x > 1. { 10. } else { 2. });
        }
        assert_eq!(f.cuts.len(), 1);
    }
}
