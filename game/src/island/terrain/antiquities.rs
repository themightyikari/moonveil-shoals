//! The island masons used a common shell and sun motif above and below
//! the water. Every course, relief and arch stone uses the terrain's closed
//! faces, so lights, contacts and shadows all have the same silhouette.
use super::super::{atoll::Island, karst};
use super::*;


#[path="sanctum.rs"] mod sanctum;
const Y: Vec3 = Vec3::Y;
// Existing salvage finishes in shore.wgsl and weathering.wgsl.
const MARBLE: f32 = 52.;
const BRONZE: f32 = 61.;
const ENAMEL: f32 = 53.;
const LIGHT: f32 = 62.;
const BONE: Vec3 = Vec3::new(0.83, 0.725, 0.52);
const DEEP: Vec3 = Vec3::new(0.17, 0.235, 0.20);
const GOLD: Vec3 = Vec3::new(0.81, 0.46, 0.108);
const PATINA: Vec3 = Vec3::new(0.094, 0.465, 0.43);

#[derive(Copy, Clone)]
struct Court {
    base: Vec3,
    x: Vec3,
    front: Vec3,
}

impl Court {
    fn new(base: Vec3, front: Vec3) -> Self {
        Self {
            base,
            x: Y.cross(front),
            front,
        }
    }
    fn at(self, x: f32, y: f32, z: f32) -> Vec3 {
        self.base + self.x * x + Y * y + self.front * z
    }
    fn shift(self, x: f32, y: f32, z: f32) -> Self {
        Self {
            base: self.at(x, y, z),
            ..self
        }
    }
    fn radial(self, theta: f32) -> Vec3 {
        let (s, c) = theta.sin_cos();
        self.x * c + Y * s
    }
}

impl Field {
    pub(super) fn antiquities(&mut self) {
        if self.geo.generator < 7 {
            return;
        }
        for m in crate::island::atoll::islands_for(self.geo.seed, self.geo.generator) {
            for index in 0..4 {
                let mut g = Rng::new(key(m.seed, 0x736f_6c61_7269_7337, m.id as i32, index, 0));
                match index {
                    0 => self.summit(m, &mut g),
                    1 => self.chamber(m, 1., &mut g),
                    2 => self.chamber(m, -1., &mut g),
                    _ => self.flooded(m, &mut g),
                }
            }
        }
    }

    fn course(&mut self, f: Court, size: Vec3, col: Vec3, mat: f32) {
        let base = self.v.len();
        self.ashlar(f.base, f.x, Y, size, col);
        for v in &mut self.v[base..] {
            v.mat = mat
        }
    }

    // A broad foot can straddle eroded terrain at its outside corner.
    // Sink the lowest course below all nine floor samples. Never project
    // up onto the cave roof or onto previously built masonry.
    fn footing(&mut self, f: Court, w: f32, d: f32, top: f32) {
        let mut low = f.base.y;
        for x in [-0.5, 0., 0.5] {
            for z in [-0.5, 0., 0.5] {
                let p = f.at(x * w, 0., z * d);
                low = low.min(self.sample(p.x, p.z, self.ground_end));
            }
        }
        let low = low - f.base.y - 0.24;
        self.course(
            f.shift(0., (top + low) * 0.5, 0.),
            vec3(w, top - low, d),
            DEEP,
            ROCK,
        );
    }

    // A true radial block, tapered to share the arch's spring point. The
    // bevel radius is limited by the shallowest piece, including inlays.
    fn voussoir(
        &mut self,
        f: Court,
        inner: f32,
        outer: f32,
        depth: f32,
        start: f32,
        end: f32,
        material: (Vec3, f32),
    ) {
        let first = self.v.len() as u32;
        let (col, mat) = material;
        let b = 0.046_f32.min(0.22 * (outer - inner).min(depth));
        let half = 0.5 * depth;
        let profile = [
            (inner, b - half),
            (inner, half - b),
            (inner + b, half),
            (outer - b, half),
            (outer, half - b),
            (outer, b - half),
            (outer - b, -half),
            (inner + b, -half),
        ];
        let steps = (((end - start) * 7.).ceil() as u32).max(1);
        for k in 0..=steps {
            let theta = lerp(start, end, k as f32 / steps as f32);
            let radial = f.radial(theta);
            for (j, &(r, z)) in profile.iter().enumerate() {
                let p = f.base + radial * r + f.front * z;
                let age = noise(p.x + p.y * 0.26, p.z + p.y * 0.44, 1.55, self.geo.salt);
                self.push(
                    p,
                    col * (0.94 + 0.124 * age),
                    mat,
                    if j == 0 || j == 1 { 0.75 } else { 0.97 },
                );
            }
        }
        for k in 0..steps {
            for j in 0..8 {
                let a = first + k * 8 + j;
                let b = first + k * 8 + (j + 1) % 8;
                self.quad(a, b, b + 8, a + 8);
            }
        }
        let back = first + steps * 8;
        for j in 1..7 {
            self.face(first, first + j + 1, first + j);
            self.face(back, back + j, back + j + 1);
        }
        self.finish(first);
    }

    // Concave shell over a bronze back plate. Each ridge catches a sliver
    // of light, and small turquoise tesserae pick out the compass points.
    fn rose(&mut self, f: Court, r: f32, teeth: usize, lit: bool) {
        let first = self.v.len() as u32;
        let n = teeth as u32 * 4;
        let rings = [
            (0.995, -0.055, DEEP, MARBLE),
            (1., 0.066, DEEP, MARBLE),
            (0.959, 0.128, BONE, MARBLE),
            (0.865, 0.132, BONE, MARBLE),
            (0.853, 0.106, GOLD, BRONZE),
            (0.826, 0.157, GOLD, BRONZE),
            (0.788, 0.144, GOLD, BRONZE),
            (0.755, 0.092, DEEP, ENAMEL),
            (0.526, 0.107, PATINA, ENAMEL),
            (0.325, 0.195, GOLD, BRONZE),
            (0.26, 0.211, GOLD, BRONZE),
            (0.217, 0.176, DEEP, ENAMEL),
            (0.199, 0.201, PATINA, if lit { LIGHT } else { ENAMEL }),
            (
                0.105,
                0.28,
                Vec3::new(0.48, 0.88, 0.79),
                if lit { LIGHT } else { ENAMEL },
            ),
        ];
        for (k, &(rad, offset, col, mat)) in rings.iter().enumerate() {
            for i in 0..n {
                let reach = if k == 8 && i % 4 == 2 { 0.173 } else { 0. };
                let u = TAU * i as f32 / n as f32;
                let p =
                    f.base + r * (f.radial(u) * (rad + reach) + f.front * (offset + reach * 0.43));
                let c = if k == 8 && i % 4 == 2 { BONE } else { col };
                self.push(p, c, mat, 0.94);
            }
        }
        let last = first + (rings.len() - 1) as u32 * n;
        self.push(f.base - f.front * (r * 0.055), DEEP, MARBLE, 0.6);
        self.push(
            f.base + f.front * (r * 0.302),
            BONE,
            if lit { LIGHT } else { ENAMEL },
            1.,
        );
        let cap = last + n;
        for i in 0..n {
            let j = (i + 1) % n;
            for k in 0..rings.len() as u32 - 1 {
                let a = first + k * n + i;
                let b = first + k * n + j;
                self.quad(a, b, b + n, a + n);
            }
            self.face(cap, first + j, first + i);
            self.face(cap + 1, last + i, last + j);
        }
        self.finish(first);
        for tooth in 0..teeth {
            let t = TAU * tooth as f32 / teeth as f32;
            let dark = tooth % 3 == 1;
            let material = if dark {
                (PATINA, ENAMEL)
            } else {
                (GOLD, BRONZE)
            };
            self.voussoir(
                f.shift(0., 0., 0.138 * r),
                0.882 * r,
                0.947 * r,
                r * 0.038,
                t - 0.064,
                t + 0.064,
                material,
            );
        }
    }

    // Raised mosaic bands over a dark recess. Keep the field of broken
    // tiles seed-stable if an unrelated neighbouring altar is rebuilt.
    fn band(&mut self, f: Court, width: f32, height: f32, g: &mut Rng) {
        self.course(f, vec3(width, height, 0.081), DEEP, MARBLE);
        let cells = (width / (height * 0.92)).round().clamp(3., 22.) as usize;
        for j in 0..cells {
            if g.chance(0.13) {
                continue;
            }
            let center = ((j as f32 + 0.5) / cells as f32 - 0.5) * width;
            let rotated = (f.x + Y) * 0.5_f32.sqrt();
            let s = 0.59 * height.min(width / cells as f32);
            let old = self.v.len();
            self.ashlar(
                f.at(center, 0., 0.041),
                rotated,
                f.front.cross(rotated),
                vec3(s, s, 0.057),
                if j % 2 == 0 { GOLD } else { PATINA },
            );
            for p in &mut self.v[old..] {
                p.mat = if j % 2 == 0 { BRONZE } else { ENAMEL }
            }
        }
    }

    fn summit(&mut self, m: Island, g: &mut Rng) {
        let v = if m.id == 0 { 28. } else { -28. };
        let center = m.point(-29., v, 0.);
        if self.overlaps_town(center, Vec3::splat(8.5)) {
            return;
        }
        let f = Court::new(
            center.with_y(self.sample(center.x, center.z, self.ground_end)),
            m.a,
        );
        if m.id == 0 {
            self.moon_gate(f, g);
        } else {
            for side in [-1., 1.] {
                self.guardian(f.shift(side * 3.92, 0., -0.67), side, g);
            }
        }
        // Worn entrance stelae and the broken bases across the back of
        // the court; leave a generous route through the centre.
        for sign in [-1., 1.] {
            for row in [-1., 1.] {
                let mut post = f.shift(sign * g.range(3.12, 3.88), 0., row * 4.21);
                post.base.y = self.sample(post.base.x, post.base.z, self.ground_end);
                self.footing(post, 1.42, 1.32, 0.31);
                self.course(
                    post.shift(0., 0.387, 0.),
                    vec3(1.24, 0.18, 1.14),
                    BONE,
                    MARBLE,
                );
                let n = if row > 0. {
                    1 + g.below(2)
                } else {
                    2 + g.below(5)
                };
                for k in 0..n {
                    self.drum(
                        post.at(0., 0.47 + 0.598 * k as f32, 0.),
                        0.607,
                        0.492 - 0.019 * k as f32,
                        0.986,
                        BONE,
                    );
                }
                let top = 0.47 + n as f32 * 0.598;
                if n < 4 {
                    self.course(
                        post.shift(0., top + 0.051, 0.),
                        vec3(1.08, 0.145, 1.08),
                        PATINA,
                        BRONZE,
                    );
                }
                self.rubble(post.shift(sign * 1.29, 0., 0.), g, 4);
            }
        }
    }

    fn rubble(&mut self, f: Court, g: &mut Rng, count: usize) {
        for _ in 0..count {
            let p = f.at(g.sym() * 0.49, 0., g.sym() * 0.54);
            let ground = self.sample(p.x, p.z, self.ground_end);
            let angle = g.range(-0.61, 0.61);
            let axis = f.x * angle.cos() + f.front * angle.sin();
            let h = g.range(0.25, 0.64);
            let lean = g.sym() * 0.32;
            self.ashlar(
                p.with_y(ground + h * 0.19),
                axis * lean.cos() + Y * lean.sin(),
                Y * lean.cos() - axis * lean.sin(),
                vec3(g.range(0.37, 0.94), h, g.range(0.28, 0.68)),
                DEEP.lerp(BONE, g.f32()),
            );
        }
    }

    fn moon_gate(&mut self, f: Court, g: &mut Rng) {
        for side in [-1., 1.] {
            let p = f.shift(side * 3.04, 0., 0.);
            self.footing(p, 2.46, 2.85, 0.36);
            self.course(p.shift(0., 0.684, 0.), vec3(2.16, 0.687, 2.54), BONE, ROCK);
            self.course(
                p.shift(0., 1.068, 0.),
                vec3(2.32, 0.145, 2.63),
                PATINA,
                BRONZE,
            );
            self.course(
                p.shift(0., 1.218, 0.),
                vec3(2.18, 0.193, 2.28),
                BONE,
                MARBLE,
            );
            self.band(p.shift(0., 0.67, 1.269), 1.87, 0.308, g);
            self.rubble(p.shift(side * 1.64, 0., 0.), g, 6);
        }
        // A cut circle seated deep in its abutments. Concentric courses
        // remain uninterrupted; only the projecting rim has lost teeth.
        let hub = f.shift(0., 2.53, 0.);
        let count = 31;
        let pitch = TAU * 0.686 / count as f32;
        for i in 0..count {
            let t = TAU * 0.25 + (i - 15) as f32 * pitch;
            let a = t - pitch * 0.501;
            let b = t + pitch * 0.501;
            let boss = i == 15;
            let depth = if boss { 2.28 } else { g.range(1.82, 1.99) };
            let radius = if boss { 4.03 } else { g.range(3.62, 3.77) };
            let color = BONE.lerp(DEEP, g.range(0.02, 0.31));
            self.voussoir(hub, 2.412, radius, depth, a, b, (color, MARBLE));
            for face in [-1., 1.] {
                let relief = hub.shift(0., 0., face * depth * 0.5);
                self.voussoir(relief, 2.543, 2.693, 0.131, a, b, (DEEP, ROCK));
                if !g.chance(0.11) {
                    self.voussoir(
                        relief,
                        2.721,
                        2.804,
                        0.089,
                        a + 0.004,
                        b - 0.004,
                        (GOLD, BRONZE),
                    );
                }
                if i % 2 == 0 && !g.chance(0.18) {
                    self.voussoir(
                        relief,
                        2.92,
                        3.416,
                        0.119,
                        t - 0.039,
                        t + 0.039,
                        (PATINA, BRONZE),
                    );
                }
            }
            if i > 1 && i < count - 2 && !boss && !g.chance(0.24) {
                self.voussoir(
                    hub,
                    radius - 0.13,
                    radius + g.range(0.1, 0.39),
                    1.69,
                    a + 0.003,
                    b - 0.003,
                    (DEEP, ROCK),
                );
            }
        }
        self.rose(hub.shift(0., 3.25, 1.129), 0.686, 16, false);
        self.rose(
            Court::new(hub.at(0., 3.25, -1.129), -hub.front),
            0.686,
            16,
            false,
        );
    }

    // Cut one continuous face. A second return around the perimeter joins
    // the relief to a flat back within the stone body, keeping the relief
    // watertight from the low chin all the way up under the headdress.
    fn mask(&mut self, f: Court, stone: Vec3, side: f32) {
        let first = self.v.len() as u32;
        let (w, h) = (64u32, 84u32);
        let index = |x, y| first + x + y * (w + 1);
        let ridge = |x: f32, r: f32| (-((x / r).powi(2))).exp();
        for j in 0..=h {
            let y = lerp(-1.576, 1.351, j as f32 / h as f32);
            let width = 1.294 - 0.298 * ramp(-0.33, -1.56, y) - 0.067 * ramp(0.76, 1.37, y);
            for i in 0..=w {
                let x = (2. * i as f32 / w as f32 - 1.) * width;
                let a = x.abs();
                let rim = ramp(width - 0.287, width, a);
                let mut depth = 1.41 - 0.21 * a * a - 0.238 * rim;
                // Swept arches above shell eyes cut into a deep socket.
                let eye = a - 0.55;
                let arch = 0.584 + 0.155 * a - 1.4 * (a - 0.76).max(0.).powi(2);
                let brow = ridge(y - arch, 0.152) * ramp(1.19, 0.78, a);
                let lid = (y - 0.293 - 0.057 * a) / 0.133;
                let seam = (eye / 0.38).powi(2) + lid * lid;
                let shell = ramp(0.92, 0.43, seam);
                let pupil = ramp(0.132, 0.071, (eye + side * 0.014).hypot(y - 0.356));
                let socket = ridge(eye, 0.463) * ridge(y - 0.353, 0.191);
                depth += 0.245 * brow - 0.139 * socket
                    + 0.104 * ridge(seam, 0.751)
                    + 0.066 * ridge(seam - 1.47, 0.52);
                // Faceted bridge, broad nose wings and two short grooves
                // beneath them. The lower half tapers into a single jaw.
                let bridge = ramp(-0.388, -0.242, y) * ramp(0.95, 0.495, y);
                let nose = 0.524 * (1. - 0.45 * y) * bridge * ramp(0.307 - 0.116 * y, 0.068, a);
                let wing = ridge(a - 0.239, 0.141) * ridge(y + 0.217, 0.115);
                let nostril = ridge(a - 0.218, 0.084) * ridge(y + 0.309, 0.043);
                let cheek = ridge(a - 0.726, 0.317) * ridge(y + 0.075, 0.286);
                depth += nose + 0.274 * wing - 0.098 * nostril + 0.175 * cheek;
                let line = y + 0.758 + 0.277 * a * a;
                let mouth = ramp(0.702, 0.387, a);
                let slit = ridge(line, 0.034) * mouth;
                let lip = mouth
                    * (ridge(line - 0.064 + 0.034 * ridge(a, 0.08), 0.073)
                        + ridge(line + 0.099, 0.08));
                let chin = ridge(y + 1.247, 0.239) * ridge(a, 0.617);
                depth += 0.137 * lip - 0.083 * slit + 0.195 * chin;
                depth += 0.041 * ridge(a - 0.094, 0.05) * ridge(y + 0.526, 0.164);
                depth -= 0.144 * ramp(-1.31, -1.58, y);
                // Traces of mineral paint remain in carved cheek lines.
                let stripe = (a - 0.727 + 0.29 * y).abs();
                let paint = (ridge(stripe, 0.049) + ridge(stripe - 0.154, 0.032))
                    * ramp(0.1, -0.114, y)
                    * ramp(-0.741, -0.311, y);
                depth -= 0.026 * paint;
                let p = f.at(x, 3.12 + y, depth);
                let grain = noise(p.x + y, p.z - y, 0.126, self.geo.salt);
                let c = stone * (1.15 + 0.087 * grain + 0.127 * brow - 0.26 * rim);
                let c = c.lerp(PATINA, 0.86 * paint);
                let c = c.lerp(BONE * 1.54, shell).lerp(DEEP * 0.44, pupil);
                self.push(
                    p,
                    c,
                    ROCK,
                    1. - 0.339 * socket - 0.59 * slit - 0.54 * nostril - 0.341 * rim,
                );
                if i > 0 && j > 0 {
                    self.quad(
                        index(i - 1, j - 1),
                        index(i, j - 1),
                        index(i, j),
                        index(i - 1, j),
                    );
                }
            }
        }
        let edge: Vec<_> = (0..w)
            .map(|i| index(i, 0))
            .chain((0..h).map(|j| index(w, j)))
            .chain((0..w).rev().map(|i| index(i + 1, h)))
            .chain((0..h).rev().map(|j| index(0, j + 1)))
            .collect();
        let back = self.v.len() as u32;
        for &i in &edge {
            let p = self.v[i as usize].p;
            self.push(
                p + f.front * (0.514 - (p - f.base).dot(f.front)),
                stone,
                ROCK,
                0.63,
            );
        }
        let hub = self.v.len() as u32;
        self.push(f.at(0., 3.12, 0.514), stone, ROCK, 0.62);
        for i in 0..edge.len() {
            let j = (i + 1) % edge.len();
            let (a, b) = (back + i as u32, back + j as u32);
            self.quad(edge[i], a, b, edge[j]);
            self.face(hub, b, a);
        }
        self.finish(first);
    }

    // Opposing guardians have broad stone brows and shell-inlaid eyes.
    // Small asymmetries in the regalia survive the erosion of one cheek.
    fn guardian(&mut self, f: Court, side: f32, g: &mut Rng) {
        let stone = BONE.lerp(DEEP, g.range(0.19, 0.34));
        self.footing(f, 3.77, 3.68, 0.41);
        for row in 0..4 {
            let k = row as f32;
            self.course(
                f.shift(0., 0.541 + 0.27 * k, 0.),
                vec3(3.62 - 0.29 * k, 0.29, 3.51 - 0.27 * k),
                if row == 2 { DEEP } else { stone },
                ROCK,
            );
        }
        self.band(f.shift(0., 1.086, 1.48), 2.52, 0.22, g);
        for k in 0..5 {
            let t = k as f32;
            self.course(
                f.shift(0., 1.86 + t * 0.723, -0.215),
                vec3(2.18 + t * 0.144, 0.73, 2.05 + 0.055 * t),
                stone,
                ROCK,
            );
        }
        self.mask(f, stone, side);
        let face = f.shift(0., 3.4, 1.19);
        for sign in [-1., 1.] {
            let cracked = sign == side;
            self.course(
                face.shift(sign * 1.306, -0.47, -0.72),
                vec3(0.524, 1.086, 1.182),
                stone,
                ROCK,
            );
            self.rose(face.shift(sign * 1.375, -0.475, -0.153), 0.346, 8, false);
            for n in 0..if cracked { 1 } else { 3 } {
                let q = face.shift(
                    sign * (1.49 + 0.081 * n as f32),
                    0.026 + n as f32 * 0.41,
                    -0.59,
                );
                self.course(q, vec3(0.527, 0.432, 1.635), stone, ROCK);
            }
        }
        self.course(
            face.shift(0., 1.102, -0.614),
            vec3(3.377, 0.647, 1.948),
            DEEP,
            ROCK,
        );
        self.band(face.shift(0., 1.099, 0.353), 3.21, 0.405, g);
        self.course(
            f.shift(0., 5.112, 0.),
            vec3(3.45, 0.37, 2.858),
            stone,
            MARBLE,
        );
        let crown = 1 + g.below(3);
        for j in 0..crown {
            self.course(
                f.shift(0., 5.498 + 0.419 * j as f32, 0.),
                vec3(2.746 - 0.496 * j as f32, 0.429, 2.27 - 0.322 * j as f32),
                stone,
                ROCK,
            );
        }
        self.rose(f.shift(0., 5.349, 1.404), 0.582, 16, false);
        self.rubble(f.shift(side * 1.74, 0., 2.23), g, 5);
    }

    // A tidal mark, set in a dark stone plaque. The short arc and the
    // small gilded wheel change sides across the two pillars.
    fn tidal_mark(&mut self, f: Court, side: f32) {
        self.course(f, vec3(1.421, 1.827, 0.155), DEEP, ROCK);
        let tile = f.shift(0., 0.16, 0.066);
        self.rose(tile.shift(0.218 * side, 0.258, 0.), 0.313, 8, false);
        for j in 0..3 {
            let material = if j == 1 {
                (GOLD, BRONZE)
            } else {
                (PATINA, ENAMEL)
            };
            let offset = 0.131 * j as f32;
            let delta = if j == 2 { 0.029 } else { 0. };
            self.voussoir(
                tile.shift(-side * 0.04, 0.046 - offset, 0.),
                0.506 + delta,
                0.609 + delta,
                0.131,
                TAU * 0.52 - side * 0.316,
                TAU * 0.98 - side * 0.316,
                material,
            );
        }
    }

    fn sun_disc(&mut self, f: Court, r: f32, teeth: usize) {
        let first = self.v.len();
        self.rose(f, r, teeth, false);
        for p in &mut self.v[first..] {
            let distance = (p.p - f.base).length() / r;
            if distance < 0.33 {
                p.color = vec3(1.38, 0.764, 0.196);
                p.mat = BRONZE;
            } else if p.mat == ENAMEL {
                p.color = vec3(0.702, 0.128, 0.062) * (0.591 + p.color.y);
            } else if p.mat == BRONZE {
                p.color = vec3(1.1, 0.657, 0.153);
            }
        }
    }

    fn chamber(&mut self, m: Island, sign: f32, g: &mut Rng) {
        let v = 26.4 * sign;
        let u = karst::axis(m, v);
        let f = Court::new(m.point(u, v, 2.), -m.b * sign);
        // Keep buried galleries. Only a gate tall enough to breach a town
        // terrace and its approach need to be excluded together.
        if self.boroughs.iter().any(|d| d.p.y <= f.base.y + 7.5
            && d.distance(f.at(0., 0., 4.5)) <= 10.) {
            return;
        }
        // The sides of the hall open on the bypass gallery. Place all
        // heavy structures behind it, leaving both axes unobstructed.
        for side in [-1., 1.] {
            let p = f.shift(side * 3.78, 0., 0.);
            if sign > 0. {
                self.footing(p, 2.78, 2.68, 0.355);
                for j in 0..6 {
                    let k = j as f32;
                    let w = 2.222 - k * 0.109;
                    self.course(
                        p.shift(0., 0.671 + k * 0.642, 0.),
                        vec3(w, 0.65, 1.94),
                        if j == 1 || j == 5 { DEEP } else { BONE },
                        ROCK,
                    );
                }
                self.band(p.shift(0., 1.325, 0.974), 1.84, 0.342, g);
                self.tidal_mark(p.shift(0., 2.807, 0.952), side);
                self.tidal_mark(Court::new(p.at(0., 2.807, -0.952), -p.front), -side);
                for offset in [-1., 1.] {
                    for face in [-1., 1.] {
                        let q = p.shift(offset * 0.942, 0., face * 0.897);
                        self.drum(q.at(0., 0.35, 0.), 0.37, 0.317, 0.85, DEEP);
                        self.drum(q.at(0., 0.71, 0.), 3.32, 0.242, 0.79, BONE);
                        self.drum(q.at(0., 4.02, 0.), 0.19, 0.235, 1.34, DEEP);
                    }
                }
                for j in 0..3 {
                    let k = j as f32;
                    self.course(
                        p.shift(-side * k * 0.214, 4.335 + k * 0.32, 0.),
                        vec3(2.61 + k * 0.466, 0.341, 2.45),
                        if j == 1 { PATINA } else { BONE },
                        MARBLE,
                    );
                }
            } else {
                // The low sun shrines face one another across a wide aisle.
                self.footing(p, 3.05, 3.31, 0.337);
                let condition = g.below(3);
                for j in 0..5 {
                    let k = j as f32;
                    self.course(
                        p.shift(0., 0.49 + k * 0.334, 0.),
                        vec3(2.96 - k * 0.29, 0.343, 2.94 - k * 0.32),
                        if j % 2 == 0 { BONE } else { DEEP },
                        MARBLE,
                    );
                }
                self.band(p.shift(0., 0.836, 1.315), 2.21, 0.244, g);
                self.course(p.shift(0., 2.86, 0.), vec3(1.81, 1.86, 1.28), DEEP, ROCK);
                self.sun_disc(p.shift(0., 3.151, 0.627), 1.395, 18);
                self.sun_disc(Court::new(p.at(0., 3.151, -0.627), -f.front), 1.36, 16);
                // A through-stone joins the two sun faces. The bronze rays
                // are socketed into it, even across the crown of the disk.
                for k in 0..12 {
                    let t = TAU / 12.;
                    self.voussoir(
                        p.shift(0., 3.151, 0.),
                        0.23,
                        1.31,
                        1.284,
                        t * k as f32,
                        t * (k + 1) as f32,
                        (DEEP, ROCK),
                    );
                }
                for k in 0..13 {
                    if k == condition || k > 11 && side < 0. {
                        continue;
                    }
                    let t = (k as f32 + 0.5) * TAU / 26.;
                    let shape = if k % 2 == 0 && k > 1 && k < 11 {
                        2.01
                    } else {
                        1.72
                    };
                    self.voussoir(
                        p.shift(0., 3.151, 0.),
                        1.22,
                        shape,
                        0.23,
                        t - 0.076,
                        t + 0.076,
                        (GOLD, BRONZE),
                    );
                }
                for off in [-1., 1.] {
                    let a = p.shift(off * 0.992, 0., 0.);
                    self.course(
                        a.shift(0., 2.24, 0.),
                        vec3(0.453, 0.665, 0.882),
                        GOLD,
                        BRONZE,
                    );
                }
            }
            self.rubble(p.shift(side * 1.963, 0., 0.18), g, 5);
            let q = f.shift(side * 3.87, 0., 9.91);
            self.footing(q, 1.62, 1.57, 0.34);
            let n = 1 + g.below(4);
            for k in 0..n {
                self.drum(
                    q.at(0., 0.326 + k as f32 * 0.686, 0.),
                    0.702,
                    0.57 - k as f32 * 0.019,
                    0.968,
                    BONE,
                );
            }
            self.drum(
                q.at(0., 0.326 + n as f32 * 0.686, 0.),
                0.175,
                0.602,
                1.17,
                PATINA,
            );
        }
        if sign > 0. {
            self.course(
                f.shift(0., 5.483, 0.),
                vec3(9.792, 0.767, 2.24),
                DEEP,
                MARBLE,
            );
            for side in [-1., 1.] {
                let face = Court::new(f.at(0., 5.49, 1.12 * side), f.front * side);
                self.band(face.shift(2.69, 0., 0.), 3.84, 0.55, g);
                self.band(face.shift(-2.69, 0., 0.), 3.84, 0.55, g);
                self.course(
                    face.shift(0., 0.018, 0.043),
                    vec3(1.322, 0.82, 0.222),
                    DEEP,
                    ROCK,
                );
                self.rose(face.shift(0., 0.079, 0.148), 0.89, 16, true);
            }
            self.course(
                f.shift(0., 5.964, 0.),
                vec3(10.15, 0.233, 2.56),
                BONE,
                MARBLE,
            );
            for j in -4..=4 {
                let k = (j as f32).abs();
                if k > 2. && g.chance(0.28) {
                    continue;
                }
                let h = 0.99 - k * 0.19;
                self.course(
                    f.shift(j as f32 * 0.953, 6.052 + 0.5 * h, 0.),
                    vec3(0.958, h, 1.62),
                    BONE,
                    ROCK,
                );
            }
        }
    }

    fn flooded(&mut self, m: Island, g: &mut Rng) {
        // Below the water the piers follow the sloping bed. Their lintel
        // stays above the wave crest, framing a full-width swim passage.
        let u = 40.5;
        let f = Court::new(m.point(u, m.stream(u), 0.), m.a);
        if self.overlaps_town(f.base, Vec3::splat(6.5)) {
            return;
        }
        for side in [-1., 1.] {
            let p = f.shift(4.21 * side, 0., 0.);
            let ground = self.sample(p.base.x, p.base.z, self.ground_end);
            let floor = p.shift(0., ground, 0.);
            self.footing(floor, 2.78, 2.61, 0.62);
            self.course(
                floor.shift(0., 0.715, 0.),
                vec3(2.45, 0.304, 2.32),
                PATINA,
                BRONZE,
            );
            let from = ground + 0.82;
            let rows = ((1.92 - from) / 0.946).round().max(2.) as usize;
            let step = (1.92 - from) / rows as f32;
            for i in 0..rows {
                let t = (i as f32 + 0.5) / rows as f32;
                let w = 2.15 - 0.44 * t;
                self.course(
                    p.shift(0., from + (i as f32 + 0.5) * step, 0.),
                    vec3(w, step + 0.011, 1.832),
                    if i % 4 == 0 { DEEP } else { BONE },
                    ROCK,
                );
            }
            self.course(
                p.shift(0., 2.211, 0.),
                vec3(2.61, 0.63, 2.411),
                BONE,
                MARBLE,
            );
            let jewel = ((from + 1.92) * 0.5).max(-3.4);
            for face in [-1., 1.] {
                let plinth = Court::new(p.at(0., jewel, face * 0.907), f.front * face);
                self.rose(plinth, 0.833, 14, true);
                if step > 0.44 && rows >= 4 {
                    self.band(plinth.shift(0., -1.13, 0.), 1.47, 0.242, g);
                    self.band(plinth.shift(0., 1.13, 0.), 1.47, 0.242, g);
                }
            }
            // A second, more deeply buried line of broken fluted columns
            // echoes the gate on the lagoon side of the intersection.
            let u = 25.69;
            let q = m.point(u, m.stream(u) + side * 3.92, 0.);
            if self.overlaps_town(q, Vec3::splat(1.9)) {
                continue;
            }
            let bed = self.sample(q.x, q.z, self.ground_end);
            let base = Court::new(q.with_y(bed), m.a);
            self.footing(base, 2.19, 2.22, 0.4);
            self.drum(base.at(0., 0.39, 0.), 0.291, 0.98, 0.844, DEEP);
            let n = 3 + g.below(6);
            for k in 0..n {
                self.drum(
                    base.at(0., 0.661 + k as f32 * 0.781, 0.),
                    0.794,
                    0.725 - k as f32 * 0.018,
                    0.976,
                    BONE,
                );
            }
        }
        self.course(
            f.shift(0., 2.824, 0.),
            vec3(10.048, 0.727, 1.877),
            DEEP,
            MARBLE,
        );
        self.course(
            f.shift(0., 3.28, 0.),
            vec3(10.41, 0.242, 2.064),
            BONE,
            MARBLE,
        );
        for face in [-1., 1.] {
            let slab = Court::new(f.at(0., 2.82, face * 0.935), f.front * face);
            self.band(slab.shift(-2.891, 0., 0.), 3.71, 0.42, g);
            self.band(slab.shift(2.891, 0., 0.), 3.71, 0.42, g);
            self.rose(slab.shift(0., 0.173, 0.), 0.824, 14, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;


    // Isolate masonry from scenery. An empty shelf makes sample() use the
    // same world-space ground function used to build the terrain mesh.
    fn masonry(seed: u64, generator: u32) -> Field {
        let mut f = Field {
            boroughs:Vec::new(),
            ramparts:None,
            geo: Geology::new(seed, generator, 1),
            digest: std::sync::OnceLock::new(),
            edits: std::sync::OnceLock::new(),
            quarry: Vec::new(),
            open_walls: 0..0,
            drip_roots: Vec::new(),
            v: Vec::new(),
            t: Vec::new(),
            bins: vec![vec![]; N * N],
            tops: vec![f32::NEG_INFINITY; N * N],
            shelf_vertices: 0,
            ground_end: 0,
            necropolis: Arc::from([]),
            littoral: Default::default(),
            rock_start: 0,
        };
        f.antiquities();
        f
    }

    #[test]
    fn closed_stones_and_inlays() {
        let f = masonry(90210, 7);
        assert!(!f.t.is_empty());
        assert!(f.v.iter().all(|v| v.p.is_finite() && v.n.is_finite()));
        // Each directed edge must have exactly one neighbour running
        // the other way, including the ends of broken radial courses.
        let mut edges = Vec::with_capacity(f.t.len() * 3);
        for &[a, b, c] in &f.t {
            for (u, v) in [(a, b), (b, c), (c, a)] {
                edges.push((u.min(v), u.max(v), u < v));
            }
        }
        edges.sort_unstable();
        for pair in edges.chunks(2) {
            let (a, b, forwards) = pair[0];
            assert!(!forwards);
            assert_eq!(pair[1], (a, b, true));
        }
    }

    #[test]
    fn courts_and_gateways_leave_room_to_pass() {
        assert!(masonry(42, 6).v.is_empty());
        for seed in [0, 42, u64::MAX] {
            let f = masonry(seed, 7);
            let clear = |p: Vec3| {
                assert_eq!(f.resolve(p, 0.34), p, "obstruction in seed {seed}");
            };
            for m in atoll::islands_for(seed, f.geo.generator) {
                let v = if m.id == 0 { 28. } else { -28. };
                let walk = |u, v| {
                    let p = m.point(u, v, 0.);
                    let floor = f.sample(p.x, p.z, f.ground_end);
                    for eye in [0.44, 1.62] {
                        clear(p.with_y(floor + eye));
                    }
                };
                for step in 0..=64 {
                    let d = step as f32 * 0.25;
                    for offset in [-1.16, 0., 1.16] {
                        walk(-37. + d, v + offset);
                        for sign in [-1., 1.] {
                            let v = sign * (14. + d);
                            walk(karst::axis(m, v) + offset, v);
                        }
                        for u in [23. + d, 43. - d] {
                            for y in [-6., -3.45, 0.] {
                                clear(m.point(u, m.stream(u) + offset, y));
                            }
                        }
                    }
                }
            }
        }
    }
}
