use super::*;
impl Garden {
    pub fn preview(
        &self,
        c: Camera,
        k: usize,
        rot: u8,
        day: u32,
        stock: [u32; 12],
        home: &homestead::Home,
        camp: &camp::Camp,
    ) -> (Plot, Result<&'static str, &'static str>) {
        self.preview_at(c, k, rot, day, stock, home, camp, camp::ground(c))
    }
    pub fn preview_at(
        &self, c: Camera, k: usize, rot: u8, day: u32, stock: [u32; 12],
        home: &homestead::Home, camp: &camp::Camp, (p, ok): (Vec3, bool),
    ) -> (Plot, Result<&'static str, &'static str>) {
        let mut b = Plot::new(self.next, k, p, rot, day);
        let mut best = 0.84;
        let mut fitted = false;
        // Snap only matching ports. A corner can turn either way by choosing the
        // other end of a wattle section. A hoop shares a bed's centre.
        for &q in &self.beds {
            if (p.y - q.p.y).abs() > 1.2 {
                continue;
            }
            let mut pos = b.p;
            let mut test = |v: Vec3| {
                let d = flat(p - v);
                if d < best {
                    best = d;
                    pos = v.with_y(terrain::rock_top(v.x, v.z));
                    fitted = true
                }
            };
            if b.link() {
                for outlet in q.outlets().into_iter().flatten() {
                    if (outlet - q.p).normalize().dot(b.side()) > 0.98 {
                        test(outlet + b.side() * 0.85)
                    }
                }
            } else if b.barrier() && q.barrier() {
                for a in [-0.85, 0.85] {
                    for z in [-0.85, 0.85] {
                        test(q.p + q.right() * a + b.right() * z)
                    }
                }
            } else if b.cover() && q.crop() || b.crop() && q.cover() {
                test(q.p)
            }
            b.p = pos;
        }
        let check = || {
            if !ok || !c.motion.foot || b.p.y < 0.20 || b.p.distance(c.eye) > 6.75 {
                return Err("Aim down at dry, exposed soil");
            }
            if self.beds.len() >= 160 || self.next == u64::MAX {
                return Err("Dismantle an old garden piece first");
            }
            if b.blocks(c.eye, 1.62) {
                return Err("Step clear of the piece");
            }
            if self.beds.iter().any(|q| b.overlaps(*q)) {
                return Err("Leave room beside the next bed");
            }
            if (b.cover() || b.crop())
                && self.beds.iter().any(|q| {
                    (q.cover() && b.crop() || q.crop() && b.cover())
                        && (0.16..1.24).contains(&flat(q.p - b.p))
                })
            {
                return Err("Aim at the centre of the bed");
            }
            let r = if b.barrier() { 0.22 } else { size(k).x * 0.70 };
            if logging::protects(b.p, r)
                || construction::plot(b.p, r)
                || home.protects(b.p, r)
                || camp.protected(b.p, r)
            {
                return Err("Clear nearby roots or fittings");
            }
            let ext = b.bounds() * 0.84;
            for x in [-1., 1.] {
                for z in [-1., 1.] {
                    let v = b.p + vec3(x * ext.x, 0., z * ext.z);
                    if (terrain::rock_top(v.x, v.z) - b.p.y).abs()
                        > if b.barrier() { 0.41 } else { 0.26 }
                        || terrain::rock_top(v.x, v.z) < 0.08
                    {
                        return Err("Level this patch above the tide");
                    }
                }
            }
            if b.link()
                && self
                    .beds
                    .iter()
                    .any(|q| q.joins(b) && b.p.y - q.p.y > if q.source() { 0.26 } else { 0.045 })
            {
                return Err("Lower the ground. Water runs downhill");
            }
            if b.crop() && self.seeds == 0 {
                return Err("Cut grass or use the seed nursery");
            }
            if b.crop() && (terrain::floor(b.p.x,b.p.z) - b.p.y).abs() > 0.16 {
                return Err("Plant on exposed soil, away from rock");
            }
            if needs_tilling(k) && !self.soil.ready(b.p) {
                return Err("Till this patch before planting");
            }
            let (l, s) = cost(k);
            if stock[0] < l || stock[1] < s {
                return Err("Gather logs or stone first");
            }
            Ok(if fitted {
                "Aligned with the neighbouring piece"
            } else if b.link() {
                "Free end. Rotate to join an outlet"
            } else if b.crop() && b.p.y < 1.2 && !matches!(k, 156 | 159) {
                "Salt spray here. Add a screen"
            } else {
                "Ready to place"
            })
        };
        let result = check();
        (b, result)
    }
    pub fn place(&mut self, mut b: Plot, stock: &mut [u32; 12]) -> String {
        let (logs, stone) = cost(b.k);
        stock[0] -= logs;
        stock[1] -= stone;
        if b.crop() {
            self.seeds -= 1;
            // Exposure combines altitude with a search for actual water. A low
            // inland depression is not automatically a salty beach.
            let mut salt = 0f32;
            for step in 0..12 {
                let a = step as f32 * std::f32::consts::TAU / 12.;
                for r in [3., 6., 10., 16.] {
                    let q = b.p + vec3(a.cos(), 0., a.sin()) * r;
                    if terrain::floor(q.x, q.z) < 0.05 {
                        salt = salt.max((1. - r / 20.) * (1. - b.p.y / 5.).max(0.));
                        break;
                    }
                }
            }
            b.salt = salt;
        }
        husbandry::disturb(
            b.p,
            if b.barrier() {
                0.43
            } else {
                size(b.k).x + 0.38
            },
        );
        self.next += 1;
        self.beds.push(b);
        self.sync();
        if b.crop() {
            format!("Planted {}    /    {} seeds left", name(b.k), self.seeds)
        } else {
            format!("Built {}", name(b.k))
        }
    }
    pub fn focus(&self, c: Camera, remove: bool) -> Option<usize> {
        let dir = c.dir();
        self.beds
            .iter()
            .enumerate()
            .filter_map(|(idx, b)| {
                let mut best = f32::MAX;
                let h = size(b.k).y.min(2.);
                let width = if b.barrier() { 0.34 } else { 0.51 };
                for t in [0.12, 0.45, 0.78] {
                    for side in [-0.53, 0., 0.53] {
                        let side = if b.barrier() { side } else { 0. };
                        let d = b.p + Vec3::Y * h * t + b.right() * side - c.eye;
                        let depth = d.dot(dir);
                        let err = (d - dir * depth).length();
                        if depth > 0.08
                            && depth < if remove { 5.2 } else { 3.85 }
                            && err < width + depth * 0.065
                        {
                            let extra = if b.cover() && !remove {
                                1.5
                            } else if b.cover() && t < 0.45 {
                                0.9
                            } else {
                                0.
                            };
                            best = best.min(err + depth * 0.18 + extra);
                        }
                    }
                }
                (best < f32::MAX).then_some((idx, best))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
    pub fn remove(&mut self, i: usize, stock: &mut [u32; 12]) -> String {
        let b = self.beds.remove(i);
        let (l, s) = cost(b.k);
        stock[0] += l;
        stock[1] += s;
        if b.crop() && b.picked == 0 {
            self.seeds += 1
        }
        self.sync();
        format!("Removed {}", name(b.k))
    }
    pub fn prompt(&self, c: Camera) -> Option<String> {
        let b = self.beds[self.focus(c, false)?];
        Some(if b.crop() {
            let condition = if b.status() == "Salt spray"
                && self
                    .beds
                    .iter()
                    .any(|v| matches!(v.k, 178 | 180 | 181 | 176) && v.p.distance(b.p) < 2.)
            {
                "Sheltered"
            } else {
                b.status()
            };
            format!(
                "{}   {:.0}%   /   {}   /   Water {:.0}%",
                name(b.k),
                (b.growth * 100.).floor(),
                condition,
                b.wet * 100.
            )
        } else if b.source() {
            format!("Fill flask   /   {}   {:.0}%", name(b.k), b.wet * 100.)
        } else if matches!(b.k, 170 | 177) {
            format!("{} {}", if b.open { "Close" } else { "Open" }, name(b.k))
        } else if b.link() {
            format!(
                "{}   /   {}",
                name(b.k),
                if b.wet > 0. { "Flowing" } else { "No flow" }
            )
        } else {
            name(b.k).to_owned()
        })
    }
    pub fn tend(
        &mut self,
        i: usize,
        c: Camera,
        day: u32,
        s: &mut [u32; 12],
        kelp: &mut u32,
        stamina: &mut f32,
    ) -> Result<String, &'static str> {
        let b = self.beds[i];
        let k = b.k;
        if b.crop() {
            if b.growth < 1. {
                if b.wet > 0.77 {
                    return Err("The soil is already wet");
                }
                if self.flask == 0 {
                    return Err("Refill at a rain barrel or use a trench");
                }
                self.flask -= 1;
                self.beds[i].wet = (b.wet + 0.38).min(1.);
                return Ok(format!(
                    "Watered {}    /    {} pours left",
                    name(k),
                    self.flask
                ));
            }
            let pollinated = self
                .beds
                .iter()
                .any(|q| q.k == 183 && q.p.distance(b.p) < 4.);
            let n = 1 + (b.health >= 0.38) as u32 + (b.health >= 0.75) as u32 + pollinated as u32;
            self.food += n;
            self.seeds += 1;
            let plant = &mut self.beds[i];
            plant.picked = plant.picked.saturating_add(1);
            plant.day = day;
            plant.growth = if matches!(k, 154..=156 | 159) {
                0.56
            } else {
                0.06
            };
            plant.feed = 0.;
            self.targets();
            return Ok(format!("{}   +{n} produce   +1 seed", name(k)));
        }
        if k == 170 || k == 177 {
            if b.open && (Plot { open: false, ..b }).blocks(c.eye, 1.62) {
                return Err("Step out of the gateway first");
            }
            self.beds[i].open = !b.open;
            self.sync();
            return Ok(format!(
                "{}   {}",
                name(k),
                if b.open { "Closed" } else { "Open" }
            ));
        }
        if b.source() {
            let cap = if self.large { 9 } else { 4 };
            let qty = (b.wet * 10.).floor() as u32;
            let n = qty.min(cap - self.flask.min(cap));
            if n == 0 {
                return Err(if self.flask >= cap {
                    "Flask full"
                } else {
                    "Wait for rain to refill the collector"
                });
            }
            self.flask += n;
            self.beds[i].wet = (b.wet - n as f32 * 0.1).max(0.);
            return Ok(format!("Flask    {} / {cap}", self.flask));
        }
        let msg = match k {
            172 | 173 => {
                let plant = self
                    .beds
                    .iter_mut()
                    .filter(|q| q.crop() && q.p.distance(b.p) < 4.6 && q.feed < 0.3)
                    .min_by(|a, z| {
                        a.p.distance_squared(b.p)
                            .total_cmp(&z.p.distance_squared(b.p))
                    })
                    .ok_or("Place beside a bed that needs compost")?;
                if *kelp > 0 {
                    *kelp -= 1
                } else if s[10] >= 2 {
                    s[10] -= 2
                } else {
                    return Err("Need a kelp frond or two fibres");
                }
                plant.feed = 1.;
                "Mulched a nearby bed"
            }
            174 => {
                if s[2] > 0 {
                    s[2] -= 1
                } else if self.food > 0 {
                    self.food -= 1
                } else {
                    return Err("Bring a grass seed or produce");
                };
                self.seeds += 3;
                "Planting seeds  +3"
            }
            185..=187 => {
                if s[7] == 0 {
                    return Err("Collect a hide from a boar");
                }
                s[7] -= 1;
                self.leather += 1;
                "Leather  +1"
            }
            188..=190 => {
                if s[10] >= 3 {
                    s[10] -= 3
                } else if *kelp >= 2 {
                    *kelp -= 2
                } else {
                    return Err("Need three fibres or two kelp");
                }
                self.cloth += 1;
                "Cloth  +1"
            }
            191 => {
                if self.guard {
                    return Err("Wrist guard already fitted");
                }
                if self.leather == 0 || self.cloth == 0 {
                    return Err("Need one leather and one cloth");
                }
                self.leather -= 1;
                self.cloth -= 1;
                self.guard = true;
                "Wrist guard fitted"
            }
            192 | 193 => {
                if self.cloth < if k == 192 { 2 } else { 1 } || k == 193 && self.food == 0 {
                    return Err("Need two cloth or cloth and produce at a dye bath");
                }
                if k == 193 {
                    self.food -= 1;
                    self.cloth -= 1
                } else {
                    self.cloth -= 2
                }
                self.wraps += 1;
                "Bandage  +1"
            }
            194 => {
                if self.large {
                    return Err("Already carrying a clay flask");
                }
                if s[1] < 2 {
                    return Err("Need two stone");
                }
                s[1] -= 2;
                self.large = true;
                "Clay flask fitted   /   Holds 9 pours"
            }
            196 => {
                if self.food == 0 {
                    return Err("Harvest a crop first");
                }
                if *stamina >= 99. {
                    return Err("Stamina full");
                }
                self.food -= 1;
                *stamina = 100.;
                "Fresh juice   /   Stamina full"
            }
            198 | 200 => {
                if s[6] == 0 || self.food == 0 {
                    return Err("Need one meat and one produce");
                }
                s[6] -= 1;
                self.food -= 1;
                self.meals += 2;
                "Hearty meals  +2"
            }
            204 => {
                if *kelp == 0 || self.food == 0 {
                    return Err("Need a kelp frond and one produce");
                }
                *kelp -= 1;
                self.food -= 1;
                self.jars += 1;
                "Trail ration  +1"
            }
            195 | 197 | 199 | 201..=203 => {
                if self.food < 2 {
                    return Err("Harvest two portions of produce");
                }
                self.food -= 2;
                self.jars += 1;
                "Preserves  +1"
            }
            _ => return Ok(help(k).into()),
        };

        Ok(msg.into())
    }
}

impl Garden {
    pub fn use_item(
        &mut self,
        i: usize,
        hp: &mut u32,
        stamina: &mut f32,
        grass: &mut u32,
    ) -> &'static str {
        if i == 5 {
            if self.food > 0 {
                self.food -= 1
            } else if *grass > 0 {
                *grass -= 1
            } else {
                return "Cut grass for seed or harvest a crop first";
            }
            self.seeds = self.seeds.saturating_add(2);
            return "Planting seeds  +2";
        }
        let (amt, inc, boost) = match i {
            1 => (&mut self.food, 12, 18.),
            2 => (&mut self.jars, 25, 40.),
            3 => (&mut self.meals, 55, 100.),
            4 => (&mut self.wraps, 32, 0.),
            _ => return "Open a recipe first",
        };
        if *amt == 0 {
            return "None in your pack";
        }
        if *hp >= 100 && (*stamina >= 99.99 || boost == 0.) {
            return "Already recovered";
        }
        *hp = (*hp + inc).min(100);
        *stamina = (*stamina + boost).min(100.);
        *amt -= 1;
        if i == 4 {
            "Bandaged wound"
        } else {
            "Ate a portion"
        }
    }
}
