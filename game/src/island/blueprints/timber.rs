//! The normal deck renderer and support rules, applied to an entire plan.
//! Keep the batch detached until the final payment is accepted.
use super::*;

pub(in crate::island) fn snapshot() -> Vec<(usize, Vec3, u8, Vec3)> {
    pieces()
        .iter()
        .map(|b| {
            // Open gates are a state of the paid gate, never a second recipe.
            let k = match b.kind {
                30 => 30,
                0..=29 => b.kind + 4,
                _ => b.kind + 49,
            };
            (k, b.p, b.r, b.offset)
        })
        .collect()
}

#[derive(Default)]
pub(in crate::island) struct Batch(Vec<Piece>);

impl Batch {
    pub fn push(&mut self, kind: usize, p: Vec3, r: u8, offset: Vec3) {
        self.0.push(Piece {
            kind,
            p,
            r,
            offset,
            toggled: false,
            legs: [0.; 4],
        });
    }
    pub fn tiles(&self) -> Vec<Vec3> {
        self.0
            .iter()
            .filter(|b| b.tile() && !b.partial())
            .map(|b| b.p)
            .collect()
    }
    pub fn count(&self) -> usize {
        self.0.len()
    }
    pub fn draw(&self, m: &mut Mesh, index: usize) {
        timber::piece(m, self.0[index], &self.0);
    }
    pub fn fit(
        &mut self,
        eye: Vec3,
        movable: bool,
        transform: &mut f32,
    ) -> Result<(), &'static str> {
        if self.0.is_empty() {
            return Ok(());
        }
        let existing = pieces().clone();
        if self.0.len() + existing.len() > CAP {
            return Err("Settlement limit reached");
        }
        let mut lift = f32::NEG_INFINITY;
        let mut depth = f32::INFINITY;
        let mut clearance = f32::NEG_INFINITY;
        for b in self.0.iter_mut().filter(|b| b.tile()) {
            let mut high = f32::NEG_INFINITY;
            let mut low = f32::INFINITY;
            let mut sample = |q: Vec3| {
                let h = terrain::height(q.x, q.z);
                low = low.min(h);
                high = high.max(h);
                h
            };
            for i in -2..=2 {
                for j in -2..=2 {
                    let q = b.p
                        + vec3(
                            i as f32 * b.half().x * 0.494,
                            0.,
                            j as f32 * b.half().z * 0.494,
                        );
                    if b.contains(q, 0.05) {
                        sample(q);
                    }
                }
            }
            b.legs = POSTS.map(|q| sample(b.p + b.pile(q)));
            lift = lift.max((high + 0.14).max(0.68) - b.p.y);
            clearance = clearance.max(high - b.p.y);
            depth = depth.min(low - b.p.y + if b.kind == FLOOR { 4.5 } else { 16. });
        }
        if !lift.is_finite() {
            return Err("Include the floor beneath these fittings");
        }
        if !movable {
            lift = 0.;
        }
        *transform = lift;
        for b in &mut self.0 {
            b.p.y += lift;
            if b.tile() {
                b.legs = b.legs.map(|y| (b.p.y - y).clamp(0., 16.));
            }
        }
        if clearance > lift + 0.015 {
            return Err("The bank cuts through this floor");
        }
        if lift > depth {
            return Err("Too deep for these posts");
        }
        // A selection may be made in any order. Save supporting tiles first
        // so that the regular world loader reconstructs every fitting.
        self.0.sort_by_key(|b| !b.tile());
        for (i, &b) in self.0.iter().enumerate() {
            if !(0.0..109.).contains(&b.p.y) || b.p.x.abs().max(b.p.z.abs()) + HALF > world::bound()
            {
                return Err("Outside the building area");
            }
            if b.obstructs(eye, 1.62)
                || b.tile() && b.contains(eye, 0.20) && (eye.y - b.p.y).abs() < 4.5
            {
                return Err("Step outside the building");
            }
            if b.position(b.offset) != b.offset
                || existing.iter().chain(&self.0[..i]).any(|a| a.conflicts(b))
            {
                return Err("A deck or fitting occupies this spot");
            }
            if b.tile() {
                if super::super::borough::plot(b.p, HALF) {
                    return Err("A town building occupies this spot");
                }
                if super::super::routes::protects(b.p, HALF)
                    || super::super::harbor::solid(b.p, HALF)
                    || super::super::garden::protects(b.p, HALF)
                {
                    return Err("Leave more room beside other structures");
                }
                for x in -1..=1 {
                    for z in -1..=1 {
                        let q = b.p
                            + vec3(
                                x as f32 * b.half().x * 0.76,
                                0.54,
                                z as f32 * b.half().z * 0.76,
                            );
                        if b.contains(q, 0.05)
                            && (!terrain::safe(q) || !super::super::clearance::swimmable(q, 0.16))
                        {
                            return Err("Clear the site before building");
                        }
                    }
                }
            } else if !self
                .0
                .iter()
                .any(|a| a.tile() && !a.partial() && a.shares(b.p))
            {
                return Err("Include the floor beneath these fittings");
            }
        }
        Ok(())
    }
    pub fn commit(self) {
        SITE.write()
            .unwrap_or_else(|e| e.into_inner())
            .extend(self.0)
    }
}
