//! Contact geometry shared by placement, picking and walking.
use super::*;
impl Piece {
    pub(super) fn local_half(self) -> (f32, f32) {
        match self.kind {
            31 | 85 => (HALF, 0.8),
            32 => (0.8, 0.8),
            _ => (HALF, HALF),
        }
    }
    pub(super) fn half(self) -> Vec3 {
        let (u, v) = self.local_half();
        self.right().abs() * u + self.side().abs() * v
    }
    pub(super) fn partial(self) -> bool {
        matches!(self.kind, 31..=37 | 85)
    }
    pub(super) fn contains(self, q: Vec3, t: f32) -> bool {
        let v = self.local(q);
        let (x, z) = (v.x, v.z);
        let (a, b) = self.local_half();
        x.abs() <= a + t
            && z.abs() <= b + t
            && match self.kind {
                33 => x + z <= t * 1.42,
                34 => x + z <= 2.12 + t * 1.42,
                35 => x.abs() + z.abs() <= 2.27 + t * 1.42,
                36 => x.abs().max(z.abs()) >= 0.60 - t,
                37 => x * x + z * z >= (0.72 - t).max(0.).powi(2),
                _ => true,
            }
    }
    pub(super) fn pile(self, post: Vec3) -> Vec3 {
        if self.kind <= 1 {
            return post;
        }
        let (a, b) = self.local_half();
        let x = post.dot(self.right()).signum() * (a - 0.21);
        let z = post.dot(self.side()).signum() * (b - 0.21);
        let mut d = self.right() * x + self.side() * z;
        match self.kind {
            33 if x > 0. && z > 0. => d = self.right() * -0.12 + self.side() * -0.12,
            33 if x + z >= 0. => d -= (self.right() + self.side()) * 0.065,
            34 if x + z > 2. => d *= 0.695,
            35 => d *= 0.73,
            _ => {}
        }
        d
    }
    // Centres and widths of tread boards, from the top nosing down.
    pub(super) fn treads(self) -> impl Iterator<Item = (Vec3, f32, f32)> {
        let n = match self.kind {
            83 => 15,
            84 => 11,
            86 => 16,
            87 => 8,
            88 => 11,
            _ => 9,
        };
        (0..n).map(move |i| {
            let j = i as f32;
            let (x, z, w, d) = match self.kind {
                83 if i < 6 => (-0.59, j * 0.245 + 0.12, 1.12, 0.24),
                83 if i == 6 => (0., 1.98, 2.31, 1.01),
                83 => (0.59, 1.35 - (j - 7.) * 0.24, 1.12, 0.24),
                84 if i < 5 => (-0.38, j * 0.25 + 0.125, 1.04, 0.25),
                84 if i == 5 => (-0.38, 1.77, 1.04, 1.04),
                84 => (0.26 + (j - 6.) * 0.25, 1.77, 0.25, 1.04),
                86..=88 => (0., 0.14 + j * 0.101, 0.87, 0.118),
                _ => (0., j * 0.24 + 0.12, 1.12, 0.235),
            };
            (
                vec3(
                    x,
                    -(j + 1.) * if self.kind >= 86 { 0.218 } else { 0.17 },
                    z + HALF,
                ),
                w,
                d,
            )
        })
    }
    pub(super) fn tread(self, x: f32, z: f32) -> Option<f32> {
        self.treads()
            .find(|(p, w, d)| {
                (x - p.x).abs() <= w * 0.5 + 0.026 && (z + HALF - p.z).abs() <= d * 0.5 + 0.012
            })
            .map(|(p, ..)| -p.y)
    }
    pub(super) fn stair_pick(self, q: Vec3, d: Vec3) -> Option<f32> {
        self.treads()
            .filter_map(|(p, w, l)| ray_box(q, d, p, vec3(w * 0.5, 0.115, l * 0.5)))
            .min_by(f32::total_cmp)
    }
}
// A new bay contacts its neighbour at their real extents. For a narrow
// end, aim left/right of centre to select either edge of the wide bay.
pub(super) fn socket(
    site: &[Piece],
    eye: Vec3,
    dir: Vec3,
    target: Vec3,
    b: Piece,
    mode: u8,
) -> Option<(Vec3, Vec3)> {
    if mode == 5 {
        return None;
    }
    let mut best = None;
    let mut closest = f32::INFINITY;
    for t in site
        .iter()
        .copied()
        .filter(|p| p.tile() && p.xy(eye) <= RANGE + HALF)
    {
        let q = aim_deck(eye, dir, t);
        let aim = if t.xy(q) <= SPAN + HALF { q } else { target };
        if t.xy(aim) > SPAN + HALF {
            continue;
        }
        for (i, n) in SIDES.iter().copied().enumerate() {
            if mode != 0 && i + 1 != mode as usize {
                continue;
            }
            let u = Vec3::Y.cross(n);
            let slide = (t.half() - b.half()).dot(u.abs()).abs();
            let contact = t.p + n * t.half().dot(n.abs());
            for dx in [-slide, slide]
                .into_iter()
                .take(if slide < 0.01 { 1 } else { 2 })
            {
                let p = contact + n * b.half().dot(n.abs()) + u * dx;
                if eye.distance(p) > RANGE + 0.5 || mode == 0 && (p - eye).dot(dir) < 0.15 {
                    continue;
                }
                let score = (p - aim).with_y(0.).length_squared();
                if score < closest {
                    closest = score;
                    best = Some((p, contact + u * dx * 0.5));
                }
            }
        }
    }
    best
}
pub(super) fn readout(
    m: &mut Mesh,
    plan: &Plan,
    block: Option<&'static str>,
    eye: Vec3,
    dir: Vec3,
    snap: u8,
) -> String {
    let b = plan.b;
    if let Some(e) = block.or(plan.issue) {
        return e.into();
    }
    let cost = COST[b.kind];
    if plan.remove.is_some() {
        return format!("Remove {}    +{} wood", NAMES[b.kind], cost);
    }
    let mut line = plan.message().to_owned();
    let site = pieces();
    if b.tile() {
        let target = ground_target(eye, dir);
        if let Some((_, joint)) = socket(&site, eye, dir, target, b, snap) {
            let edge = edge_towards(b.p - joint) as usize;
            let alt = (edge + 1) % 4;
            timber::pin(m, joint, true);
            line = format!(
                "{} join    •    Alternate {}",
                SIDELABELS[edge], SIDELABELS[alt]
            );
            if let Some((_, other)) = socket(&site, eye, dir, target, b, alt as u8 + 1) {
                timber::pin(m, other, false)
            }
        } else {
            line = "Free placement".into()
        }
    } else if b.wall() {
        let i = b.r as usize;
        timber::pin(m, b.edge(), true);
        timber::pin(m, b.p + SIDES[(i + 1) % 4] * HALF, false);
        line = format!(
            "{} edge    •    Alternate {}",
            SIDELABELS[i],
            SIDELABELS[(i + 1) % 4]
        );
    }
    format!("{line}    /    Refund {cost} wood")
}
const SIDELABELS: [&str; 4] = ["South", "East", "North", "West"];
