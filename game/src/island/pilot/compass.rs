//! North-up local bathymetry. Cache the terrain in world coordinates.
//! Moving one cell replaces a rim of samples instead of redrawing the chart.
use super::*;
const N: usize = 41;
const HALF: i32 = 20;
#[derive(Default)]
pub(super) struct Navigator {
    zoom: usize,
    key: Option<(u64, u32, u32)>,
    samples: Vec<(i32, i32, u32)>,
    tunnels: Vec<Vec<Vec3>>,
    shrines: Vec<temples::Site>,
    plans: Vec<FloorPlan>,
    temple_idx: usize,
    tunnel_idx: usize,
    beach_idx: usize,
    beaches: Vec<(littoral::Kind, Vec3)>,
    trail: std::collections::VecDeque<Vec3>,
}

struct FloorPlan {
    rooms: Vec<(&'static str, Vec3, f32)>,
    spans: Vec<(Vec3, Vec3)>,
}
fn height_ink(y: f32) -> u32 {
    if y < -0.65 {
        0x66c6cf
    } else if y > 0.85 {
        0xffcb7f
    } else {
        0xe4d8ba
    }
}
impl FloorPlan {
    fn new(site: temples::Site) -> Self {
        let mut spans = Vec::new();
        for route in site.walks() {
            for pair in route.windows(2) {
                let segment = (pair[0], pair[1]);
                if !spans.contains(&segment) && !spans.contains(&(pair[1], pair[0])) {
                    spans.push(segment)
                }
            }
        }
        Self {
            rooms: site.chambers(),
            spans,
        }
    }
    fn paint(&self, d: Vec3) -> Option<u32> {
        if d.z > -8.4 || d.z < -49. || d.x.abs() > 25. {
            return None;
        }
        for &(_, center, r) in &self.rooms {
            if (d - center).with_y(0.).length_squared() < (r + 0.86).powi(2) {
                return Some(height_ink(center.y));
            }
        }
        for &(a, b) in &self.spans {
            let ab = (b - a).with_y(0.);
            let t = ((d - a).dot(ab) / ab.length_squared().max(0.001)).clamp(0., 1.);
            let nearest = a.lerp(b, t);
            if (nearest - d).with_y(0.).length_squared() < 1.67 * 1.67 {
                return Some(height_ink(nearest.y));
            }
        }
        Some(if d.x.abs() < 20.5 && d.z > -44. {
            0x203139
        } else {
            0x49594f
        })
    }
}

fn swatch(y: f32) -> u32 {
    match y.floor() as i32 {
        ..=-64 => 0x0e1c37,
        -63..=-44 => 0x102944,
        -43..=-29 => 0x11334f,
        -28..=-19 => 0x16465e,
        -18..=-11 => 0x175d70,
        -10..=-6 => 0x1c7380,
        -5..=-3 => 0x298e91,
        -2..=-1 => 0x66b6ad,
        0 => 0xd1c89a,
        1..=3 => 0x98a967,
        4..=7 => 0x5a8755,
        8..=13 => 0x467356,
        14..=19 => 0x556f61,
        20..=26 => 0x7f8c73,
        _ => 0xb4b1a1,
    }
}
fn color(ui: &mut Controls, x: f32, y: f32, w: f32, h: f32, r: f32, c: u32) {
    let s = ui.s;
    ui.p.rect(s * x, s * y, s * w, s * h, s * r, rgba(c, 1.));
}
impl Navigator {
    fn refresh(&mut self, spec: world::Spec) {
        let key = Some((spec.seed, spec.generator, spec.relief));
        if self.key == key {
            return;
        }
        self.key = key;
        self.samples.clear();
        self.trail.clear();
        self.tunnels = trenches::routes();
        self.shrines = terrain::sites().to_vec();
        self.plans = self.shrines.iter().copied().map(FloorPlan::new).collect();
        self.temple_idx = 0;
        self.tunnel_idx = 0;
        self.beach_idx = 0;
        self.beaches = littoral::stops();
    }
    pub(super) fn resize(&mut self) {
        self.zoom = (self.zoom + 1) % 3;
        self.samples.clear()
    }
    pub(super) fn show(
        &mut self,
        ui: &mut Controls,
        c: Camera,
        spec: world::Spec,
        w: f32,
        h: f32,
        transient: bool,
        sea: Option<&seafaring::Sea>,
    ) {
        if spec.generator < 11 {
            return;
        }
        self.refresh(spec);
        let y = if sea.is_some() {
            102.
        } else if transient && w < 1110. {
            225.
        } else {
            125.
        };
        let width = 184.;
        let x = w - 21. - width;
        let cell = [2., 6., 0.][self.zoom];
        let small = self.zoom == 2 || h - y < 354.;
        if small {
            ui.button(
                w - 153.,
                y,
                132.,
                32.,
                "Map    Shift M",
                Action::ScaleMap,
                false,
            );
            return;
        }
        ui.panel(x, y, width, if sea.is_some() { 213. } else { 288. });
        let step = 4.;
        let left = x + 10.;
        let top = y + 38.;
        let loc = sea.and_then(|s| s.helm()).map_or(c.eye, |b| b.p);
        let mut center = loc;
        let active = self
            .shrines
            .iter()
            .position(|s| s.guard(loc) && sea.is_none());
        if let Some(idx) = active.filter(|_| self.zoom == 0) {
            let pin = self.shrines[idx].at(0., 0., -13.);
            center = loc + (pin - loc).clamp(Vec3::splat(-31.), Vec3::splat(31.));
        }
        let tx = (center.x / cell).round() as i32;
        let tz = (center.z / cell).round() as i32;
        self.samples.resize(N * N, (i32::MIN, i32::MIN, 0));
        let local = temples::nearby(loc);
        let coast = terrain::littoral();
        let px = left + step * 0.5;
        let pz = top + step * 0.5;
        let convert = |p: Vec3| {
            vec2(
                px + (p.x / cell - (tx - HALF) as f32) * step,
                pz + (p.z / cell - (tz - HALF) as f32) * step,
            )
        };
        for row in 0..N {
            let iz = tz - HALF + row as i32;
            let mut start = 0;
            let mut prev = 0;
            for j in 0..=N {
                let ix = tx - HALF + j as i32;
                let col = if j == N {
                    0
                } else {
                    let k = ix.rem_euclid(N as i32) as usize + N * iz.rem_euclid(N as i32) as usize;
                    if self.samples[k].0 != ix || self.samples[k].1 != iz {
                        let (x, z) = (ix as f32 * cell, iz as f32 * cell);
                        let ground = terrain::chart_height(spec, x, z);
                        let mut ink = swatch(ground);
                        if (-0.35..4.6).contains(&ground) {
                            let (bed, n) = terrain::bed_contact(x, z);
                            if let Some(b) = coast.sample(bed, n.y) {
                                ink = b.kind.ink();
                            }
                        }
                        for (site, plan) in self.shrines.iter().zip(&self.plans) {
                            let d = site.local(vec3(x, site.o.y, z));
                            if let Some(inside) = plan.paint(d) {
                                ink = inside;
                                break;
                            }
                            if d.x.abs() <= 14. && d.z.abs() < 14. {
                                ink = 0x796e51
                            }
                            if (d.z.abs() < 13. && d.x.abs() < 11.)
                                || (d.z >= 12. && d.z < 18. && d.x.abs() < 6.)
                            {
                                ink = if d.z.abs() > 5.8
                                    || (d.x - site.bridge(d.z)).abs() < 1.75
                                    || d.x * site.side > 8.
                                {
                                    0xcab689
                                } else {
                                    0x142934
                                };
                            }
                        }
                        self.samples[k] = (ix, iz, ink)
                    }
                    self.samples[k].2
                };
                if j > 0 && col != prev {
                    color(
                        ui,
                        left + step * start as f32,
                        top + step * row as f32,
                        step * (j - start) as f32 + 0.35,
                        step + 0.35,
                        0.,
                        prev,
                    );
                    start = j;
                }
                prev = col
            }
        }
        let map_c = vec2(left + 82., top + 82.);
        let dot = |ui: &mut Controls, pos: Vec2, r: f32, ink: u32| {
            color(ui, pos.x - r, pos.y - r, r * 2., r * 2., r, ink)
        };
        if let Some(sea) = sea {
            for s in harbor::all() {
                if !matches!(s.k,270|271|278..=280|285..=287|312|313|323|327|328|339|343) {
                    continue;
                }
                let p = convert(s.p);
                if (p - map_c).abs().max_element() < 78. {
                    dot(ui, p, 3.8, 0x062137);
                    dot(ui, p, 2.5, 0xffbb61);
                }
            }
            for b in sea
                .fleet
                .boats
                .iter()
                .filter(|b| Some(b.id) != sea.fleet.helm)
            {
                let p = convert(b.p);
                if (p - map_c).abs().max_element() < 78. {
                    dot(ui, p, 3.1, 0xfff3bf)
                }
            }
            if let Some(goal) = sea.destination {
                let d = convert(goal) - map_c;
                let end = map_c + d * (76. / d.abs().max_element().max(76.));
                let n = ((end - map_c).length() / 7.) as usize;
                for j in 1..n {
                    dot(ui, map_c.lerp(end, j as f32 / n as f32), 1.3, 0x89eeeb);
                }
                dot(ui, end, 5.3, 0x042233);
                dot(ui, end, 3.9, 0x78faff);
            }
        }
        for (_,p,_) in garrison::sites::merchants(){
            let pt=convert(p);
            if (pt-map_c).abs().max_element()<76.{dot(ui,pt,5.,0x142a1c);dot(ui,pt,3.25,0x91ffb1);}
        }
        garrison::sites::markers(|p,open|{
            let pt=convert(p);
            if (pt-map_c).abs().max_element()<76.{
                dot(ui,pt,5.,0x27140e);
                dot(ui,pt,3.5,if open {0xb8a26d}else{0xff6036});
                dot(ui,pt,1.55,0x261312);
            }
        });
        settlement::charted(|_,p,k|{
            let pt=convert(p);
            if (pt-map_c).abs().max_element()<76.{
                let ink=if k==7{0xffc763}else{atlas::INK[k]};
                dot(ui,pt,4.3,0x231a13);
                dot(ui,pt,2.9,ink);
                dot(ui,pt,1.1,0x301e13);
            }
        });
        for path in self.tunnels.iter().filter(|_| sea.is_none()) {
            if path.is_empty() {
                continue;
            }
            for &q in path.iter().step_by(if self.zoom == 0 { 1 } else { 2 }) {
                let pos = convert(q);
                if (pos - map_c).abs().max_element() < 80. {
                    dot(ui, pos, 1.48, 0x78efef)
                }
            }
            for &q in [path.first().unwrap(), path.last().unwrap()] {
                let p = convert(q);
                if (p - map_c).abs().max_element() < 77. {
                    dot(ui, p, 4., 0x052331);
                    dot(ui, p, 2.56, 0x68ffff)
                }
            }
        }
        for site in &self.shrines {
            let q = convert(site.at(0., 0., 11.));
            if (q - map_c).abs().max_element() < 76. {
                dot(ui, q, 5.8, 0x332b24);
                color(ui, q.x - 3., q.y - 3., 6., 6., 1., 0xffda7c);
            }
        }
        if let Some(i) = active.filter(|_| self.zoom == 0) {
            let s = self.shrines[i];
            for &(_, d, _) in self.plans[i].rooms.iter().skip(3) {
                let p = convert(s.at(d.x, d.y, d.z));
                if (p - map_c).abs().max_element() < 77. {
                    dot(ui, p, 4.1, 0x0a1e2c);
                    dot(ui, p, 2.6, height_ink(d.y));
                }
            }
        }
        if self.trail.back().is_none_or(|p| p.distance(loc) > 2.1) {
            if self.trail.len() >= 38 {
                self.trail.pop_front();
            }
            self.trail.push_back(loc);
        }
        for pt in &self.trail {
            let p = convert(*pt);
            if (p - map_c).abs().max_element() < 80. {
                dot(ui, p, 1.1, 0xfffbdf)
            }
        }
        let pointer = convert(loc);
        let yaw = sea.and_then(|s| s.helm()).map_or(c.yaw, |b| b.yaw);
        let h = vec2(yaw.sin(), -yaw.cos());
        for i in 1..=9 {
            dot(
                ui,
                pointer + h * (i as f32 * 1.45),
                3.65 - i as f32 * 0.29,
                0xffffff,
            )
        }
        dot(ui, pointer, 5.9, 0x0c1a24);
        dot(ui, pointer, 3.9, 0xfcfff0);
        color(ui, left + 4., top + 4., 20., 20., 5., 0x0a1e2c);
        ui.label(left + 9., top + 6., 12., true, 0xe6fff9, "N");
        ui.button(
            x + 6.,
            y + 4.,
            width - 12.,
            29.,
            if sea.is_some() {
                if self.zoom == 0 {
                    "Coast    82 m   +"
                } else {
                    "Coast    246 m   –"
                }
            } else if active.is_some() && self.zoom == 0 {
                "Temple     82 m    +"
            } else if self.zoom == 0 {
                "Local    82 m       +"
            } else {
                "Area    246 m      –"
            },
            Action::ScaleMap,
            false,
        );
        if sea.is_some() {
            return;
        }
        ui.button(
            x + 6.,
            y + 208.,
            84.,
            35.,
            "Temple",
            Action::Sanctuary,
            false,
        );
        ui.button(x + 94., y + 208., 84., 35., "Trench", Action::Chasm, false);
        color(ui, x + 12., y + 220., 4., 11., 2., 0xffda7c);
        color(ui, x + 100., y + 220., 4., 11., 2., 0x68ffff);
        let mut label_on_shore = None;
        if local.is_none() && c.motion.foot && c.eye.y < 6.4 {
            let (bed, n) = terrain::bed_contact(loc.x, loc.z);
            if (bed.y + walking::EYE - loc.y).abs() < 0.4 {
                label_on_shore = coast.sample(bed, n.y);
            }
        }
        ui.button(
            x + 6.,
            y + 247.,
            width - 12.,
            35.,
            "Beach",
            Action::Beach,
            label_on_shore.is_some(),
        );
        if let Some(b) = label_on_shore {
            ui.panel(x, y + 293., width, 31.);
            ui.label(x + 10., y + 300., 14., true, 0xffe8b8, b.kind.name());
        }
        if let Some(place) = local {
            ui.panel(x, y + 293., width, 31.);
            let mut label = place.name();
            let mut ink = 0xffdfac;
            if let Some(idx) = active {
                let p = place.local(loc);
                for &(name, center, r) in &self.plans[idx].rooms {
                    if (p - center).with_y(0.).length() < r + 1.2 && center.z < -9. {
                        label = name;
                        ink = height_ink(center.y);
                        break;
                    }
                }
            }
            ui.label(x + 10., y + 300., 14., true, ink, label);
        }
    }
}
// Follow a shore tangent that has a walkable foreground and sight of both
// land and water. A ray above the surf alone would favour looking out to sea.
pub(in crate::island) fn beach_arrival(mut c: Camera, foot: Vec3) -> Option<Camera> {
    let out = littoral::toward_water(foot).normalize_or_zero();
    if out.length_squared() < 0.9 {
        return None;
    }
    let eye = foot + Vec3::Y * walking::EYE;
    c.eye = eye;
    c.float = false;
    c.fov = 72.;
    c.motion = Default::default();
    c.motion.foot = true;
    if !walking::valid(c) {
        return None;
    }
    let mut looks: Vec<(f32, Vec3)> = Vec::with_capacity(6);
    for sign in [1., -1.] {
        for turn in [0.04, -0.24, 0.28] {
            let d = (out.cross(Vec3::Y) * sign + out * turn).normalize();
            let across = d.cross(Vec3::Y);
            let mut score = 0.;
            let mut enough = true;
            for r in [1., 2., 3., 5., 8., 12., 17.] {
                let q = foot + d * r;
                let rise = terrain::rock_top(q.x, q.z) - foot.y;
                if rise > 1.19 {
                    if r <= 3. {
                        enough = false
                    };
                    break;
                }
                score += if rise < -foot.y - 0.5 { 0.35 } else { 1. };
                if r >= 5. {
                    let l = q + across * (r * 0.49);
                    let r = q - across * (r * 0.49);
                    let a = terrain::rock_top(l.x, l.z);
                    let b = terrain::rock_top(r.x, r.z);
                    if a.min(b) < 0. && a.max(b) > 0.15 {
                        score += 1.55
                    }
                }
            }
            if enough {
                looks.push((score, d))
            }
        }
    }
    looks.sort_by(|(a, _), (b, _)| b.total_cmp(a));
    for (_, d) in looks {
        c.look(eye, eye + d - Vec3::Y * 0.17);
        c.eye = eye;
        c.float = false;
        c.motion.foot = true;
        // Confirm the first few steps on the same collision surface used by
        // the pilot. Walking on current islands uses the clearance grid.
        let mut step = c;
        let mut velocity = Vec3::ZERO;
        for _ in 0..26 {
            walking::advance(&mut step, d * 0.122, 1. / 30., 0., &[], &mut velocity);
            if !step.motion.foot {
                break;
            }
        }
        if step.motion.foot && (step.eye - c.eye).dot(d) > 2.98 && walking::valid(step) {
            return Some(c);
        }
    }
    None
}
impl Pilot {
    pub(in crate::island) fn jump_beach(&mut self) -> Option<littoral::Kind> {
        self.nav.refresh(self.book.current.spec);
        let n = self.nav.beaches.len();
        for _ in 0..n {
            let idx = self.nav.beach_idx % n;
            self.nav.beach_idx = (idx + 1) % n;
            let (kind, foot) = self.nav.beaches[idx];
            let Some(c) = beach_arrival(self.cam, foot) else {
                continue;
            };
            self.travel(c);
            self.tell(format!("Beach    ·    {}", kind.name()));
            return Some(kind);
        }
        self.tell("No accessible beach found on this map.".into());
        None
    }
    pub(super) fn jump_site(&mut self, ocean: bool) {
        self.nav.refresh(self.book.current.spec);
        if ocean {
            let n = self.nav.tunnels.len();
            for _ in 0..n {
                let i = self.nav.tunnel_idx % n;
                self.nav.tunnel_idx = (i + 1) % n;
                let path = &self.nav.tunnels[i];
                if path.len() < 5 {
                    continue;
                }
                let mut cam = self.cam;
                let mut hit = None;
                for k in 0..(path.len() / 4).max(1) {
                    cam.look(path[k], path[(k + 6).min(path.len() - 1)]);
                    if terrain::safe(cam.eye) && clearance::swimmable(cam.eye, 0.23) {
                        hit = Some(cam);
                        break;
                    }
                }
                if let Some(c) = hit {
                    let distance = path.windows(2).map(|p| p[1].distance(p[0])).sum::<f32>();
                    self.travel(c);
                    self.tell(format!(
                        "Trench {}    ·    {:.0} m to the far opening",
                        i + 1,
                        distance
                    ));
                    return;
                }
            }
            self.tell("No clear tunnel entrance found here.".into());
        } else {
            let n = self.nav.shrines.len();
            for _ in 0..n {
                let i = self.nav.temple_idx % n;
                self.nav.temple_idx = (i + 1) % n;
                let site = self.nav.shrines[i];
                let c = site.entry(self.cam);
                if walking::valid(c) {
                    self.travel(c);
                    self.tell(site.name().into());
                    return;
                }
            }
            self.tell("No accessible temple landing in this world.".into());
        }
    }
}
