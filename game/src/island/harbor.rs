//! Jetties use the same 3.2 m grid as the original pier. A ramp's height
//! always refers to its shoreward edge. Buoy anchors stay at chart datum,
//! independent of the height of the painted float and the instantaneous sea.
use super::{
    construction, fishery, garden, littoral, logging, routes, terrain, voyage, walking, world,
    Camera, Mesh,
};
use construction::cultivation::harbor_art as art;
use glam::{vec3, Vec3};
use serde_json::{json, Value};
use std::sync::{RwLock, RwLockReadGuard};
mod build;
mod review;
pub(super) use build::{place, plan, remove};
pub(super) use build::check_plan;
pub(super) use review::test_dock;

const SIDES: [Vec3; 4] = [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X];
const Y: Vec3 = Vec3::Y;
const LIMIT: usize = 256;
#[derive(Debug, Copy, Clone, PartialEq)]
pub(super) struct Site {
    pub k: usize,
    pub p: Vec3,
    pub rot: u8,
}
#[derive(Clone, Copy)]
struct Entry {
    s: Site,
    covered: bool,
    operated: f32,
}
impl Entry {
    fn new(s: Site) -> Self {
        Self {
            s,
            covered: false,
            operated: -30.,
        }
    }
}
static SITES: RwLock<Vec<Entry>> = RwLock::new(Vec::new());
fn read() -> RwLockReadGuard<'static, Vec<Entry>> {
    SITES.read().unwrap_or_else(|e| e.into_inner())
}
fn write() -> std::sync::RwLockWriteGuard<'static, Vec<Entry>> {
    SITES.write().unwrap_or_else(|e| e.into_inner())
}

impl Site {
    pub fn side(self) -> Vec3 {
        SIDES[self.rot as usize % 4]
    }
    pub(super) fn right(self) -> Vec3 {
        Y.cross(self.side())
    }
    fn local(self, p: Vec3) -> Vec3 {
        let d = p - self.p;
        vec3(d.dot(self.right()), d.y, d.dot(self.side()))
    }
    fn valid(self) -> bool {
        matches!(self.k,254..=260|266..=343)
            && self.rot < 4
            && self.p.is_finite()
            && self.p.x.abs().max(self.p.z.abs()) + 1.7 < world::bound()
            && self.p.y >= -1.5
            && self.p.y < 108.
            && (!self.wet() || self.p.y == 0.)
    }
    fn deck(self) -> bool {
        matches!(self.k, 254 | 266..=269 | 276 | 277 | 335 | 336 | 341..=343)
    }
    pub(super) fn wet(self) -> bool {
        matches!(self.k,278..=280|282|290..=292|295..=297|327|328)
    }
    fn ramp(self) -> bool {
        matches!(self.k, 254 | 266 | 267 | 269 | 276)
    }
    fn taper(self) -> f32 {
        match self.k {
            254 => 0.58,
            266 => 1.35,
            267 => 1.49,
            269 => 0.89,
            276 => (self.p.y - 0.34).clamp(-0.36, 1.18),
            _ => 0.,
        }
    }
    pub(super) fn height(self, z: f32) -> f32 {
        let mut t = (z / (2. * self.dims().z) + 0.5).clamp(0., 1.);
        if matches!(self.k, 266 | 267) {
            t = (t * 10.).floor().min(9.) / 9.
        }
        self.p.y - t * self.taper()
    }
    // Half width, full height, half length, in dock-local coordinates.
    pub(super) fn dims(self) -> Vec3 {
        match self.k {
            254 | 269 => vec3(1.19, 0.15, 1.6),
            255 => vec3(0.94, 0.63, 0.74),
            256 => vec3(1.03, 1.23, 1.39),
            257 => vec3(1.3, 1.1, 0.66),
            258 => vec3(1.43, 2.63, 1.39),
            259 => vec3(1.01, 2.39, 0.4),
            260 => vec3(1.29, 2.36, 0.67),
            266 => vec3(0.95, 0.17, 1.60),
            267 => vec3(0.49, 0.14, 0.66),
            268 => vec3(0.75, 0.19, 1.60),
            270 => vec3(0.20, 1.03, 0.2),
            271 => vec3(0.32, 0.23, 0.16),
            272 => vec3(0.83, 0.64, 0.21),
            273 => vec3(0.26, 0.3, 0.21),
            274 => vec3(0.82, 2.94, 0.8),
            275 => vec3(0.66, 1.16, 0.49),
            276 => vec3(0.83, 0.13, 1.6),
            277 => vec3(1.55, 0.23, 1.6),
            278 => vec3(0.34, 1.36, 0.34),
            279 => vec3(0.16, 2.29, 0.16),
            280 => vec3(0.45, 1.72, 0.45),
            281 | 283 => vec3(0.14, 2.68, 0.14),
            282 => vec3(0.17, 1.83, 0.17),
            284 => vec3(0.45, 1.89, 0.4),
            285 => vec3(0.67, 2.12, 0.42),
            286 => vec3(0.39, 1.74, 0.39),
            287 => vec3(1.09, 5.79, 1.09),
            288 => vec3(0.98, 1.28, 0.53),
            289 => vec3(0.63, 1.88, 0.18),
            290..=299 => fishery::size(self.k),
            300..=343=>super::settlement::dims(self.k),
            _ => Vec3::ZERO,
        }
    }
    fn half(self) -> Vec3 {
        let a = self.dims();
        self.right().abs() * a.x + self.side().abs() * a.z
    }
    fn deck_at(self, p: Vec3, m: f32) -> Option<f32> {
        if !self.deck() {
            return None;
        }
        let v = self.local(p);
        let e = self.dims();
        (v.x.abs() <= e.x + m && v.z.abs() <= e.z + m).then(|| self.height(v.z))
    }
    fn over(self, p: Vec3, m: f32) -> bool {
        let v = self.local(p);
        let e = self.dims();
        v.x.abs() < e.x + m && v.z.abs() < e.z + m
    }
    pub(super) fn blocks(self, eye: Vec3, h: f32) -> bool {
        if eye.distance_squared(self.p) > 81. {
            return false;
        }
        if let Some(y) = self.deck_at(eye, 0.) {
            return eye.y > y - 0.22 && eye.y - h < y - 0.04;
        }
        if self.deck() || matches!(self.k, 271 | 273 | 290..=299) {
            return false;
        }
        let v = self.local(eye);
        if v.y < -0.1 || v.y - h >= self.dims().y {
            return false;
        }
        match self.k {
            258 | 260 | 287 => {
                let e = self.dims();
                let x = v.x.abs() - e.x + 0.15;
                let z = v.z.abs() - e.z + 0.15;
                x.abs() < 0.23 && (z.abs() < 0.23 || self.k == 260 && v.z.abs() < 0.28)
            }
            314|323=> (v.x.abs()-1.12).abs()<0.27 && v.z.abs()<0.42 || v.y>2.05 && self.over(eye,0.08),
            305|311=>v.x.abs()>0.76 && v.z.abs()<0.2,
            306|304=>false,
            339|340=> (v.x.abs()-1.24).abs()<0.24 && (v.z.abs()-1.24).abs()<0.24,
            312|313=>v.with_y(0.).length()<0.26,
            289 => v.with_y(0.).length() < 0.22,
            _ => self.over(eye, 0.15),
        }
    }
    fn trace(self, c: Camera, range: f32) -> Option<f32> {
        let d = c.dir();
        let e = self.dims();
        let y = if self.deck() {
            -self.taper() * 0.5 - e.y * 0.5
        } else {
            e.y * 0.5
        };
        let mut extent = self
            .half()
            .with_y(e.y * 0.5 + self.taper().abs() * 0.5 + 0.035);
        let mut offset = self.p + Y * y - c.eye;
        if self.k == 273 {
            offset += self.side() * 0.22 - Y * 0.28;
            extent += self.side().abs() * 0.22 + Y * 0.09;
        }
        let mut lo = 0.01f32;
        let mut hi = range;
        for i in 0..3 {
            if d[i].abs() < 1e-5 {
                if offset[i].abs() > extent[i] {
                    return None;
                }
            } else {
                let a = (offset[i] - extent[i]) / d[i];
                let b = (offset[i] + extent[i]) / d[i];
                lo = lo.max(a.min(b));
                hi = hi.min(a.max(b));
            }
        }
        if lo > hi {
            return None;
        }
        if self.ramp() {
            for i in 0..=40 {
                let t = lo + (hi - lo) * (i as f32 / 40.);
                let q = c.eye + d * t;
                if let Some(surface) = self.deck_at(q, 0.02) {
                    if q.y >= surface - e.y - 0.04 && q.y <= surface + 0.035 {
                        return Some(t);
                    }
                }
            }
            return None;
        }
        Some(lo)
    }
    pub fn draw(self, m: &mut Mesh, c: Camera) {
        self.render(m, c, false, -30.);
    }
    fn render(self, m: &mut Mesh, c: Camera, covered: bool, op: f32) {
        if (290..300).contains(&self.k) {
            fishery::model(m, self.k, self.p, self.side(), c.t)
        } else {
            art::draw(m, c, self, covered, op)
        }
    }
    fn rings(self, mut add: impl FnMut(Vec3)) {
        let lift = match self.k {
            270 => 0.78,
            271 => 0.19,
            272 => 0.53,
            275 => 0.70,
            280 => 0.52,
            268 | 277 => {
                let e = self.dims();
                for s in [-1., 1.] {
                    for t in [-1., 1.] {
                        add(self.p
                            + self.right() * s * (e.x - 0.14)
                            + self.side() * t * (e.z - 0.21)
                            + Y * 0.14);
                    }
                }
                return;
            }
            _ => return,
        };
        add(self.p + Y * lift)
    }
}
pub(super) fn all() -> Vec<Site> {
    read().iter().map(|b| b.s).collect()
}
pub(super) fn append_plan(sites: Vec<Site>) {
    write().extend(sites.into_iter().map(Entry::new))
}
pub(super) fn nearest(p: Vec3, k: usize, range: f32) -> Option<Site> {
    read()
        .iter()
        .map(|b| b.s)
        .filter(|a| a.k == k && a.p.distance_squared(p) <= range * range)
        .min_by(|a, b| a.p.distance_squared(p).total_cmp(&b.p.distance_squared(p)))
}
pub(super) fn hit(c: Camera, range: f32) -> Option<Site> {
    let nearest = read()
        .iter()
        .map(|b| b.s)
        .filter(|s| s.p.distance_squared(c.eye) < (range + 7.).powi(2))
        .filter_map(|s| s.trace(c, range).map(|t| (s, t)))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    let (s, t) = nearest?;
    if terrain::digging::first_surface(c.eye, c.dir()).is_some_and(|p| p.distance(c.eye) + 0.13 < t)
    {
        None
    } else {
        Some(s)
    }
}
pub(super) fn protects(p: Vec3, r: f32) -> bool {
    read()
        .iter()
        .any(|b| b.s.over(p, r) && (p.y - b.s.p.y).abs() < 2.5 + r)
}
pub(super) fn occupies_tile(p: Vec3, remove: bool) -> bool {
    read().iter().any(|b| {
        let s = b.s;
        let v = (p - s.p).abs() - s.half();
        if remove {
            v.y < 0.08 && ((v.x < 1.58 && v.z < 1.58) || (s.deck() && v.x <= 1.61 && v.z <= 1.61))
        } else {
            (v.y < 1.7 || s.deck()) && v.x < 1.59 && v.z < 1.59
        }
    })
}
pub(super) fn solid(p: Vec3, r: f32) -> bool {
    construction::dock_solid(p, r)
        || read().iter().any(|b| {
            let s = b.s;
            s.p.y < 10. && !matches!(s.k,278|279|281..=285|290..=299) && s.over(p, r)
        })
}
pub(super) fn sockets(p: Vec3, r: f32) -> Vec<Vec3> {
    let mut anchors = Vec::new();
    let mut add = |q: Vec3| {
        if p.distance_squared(q) <= r * r {
            anchors.push(q)
        }
    };
    for b in read().iter() {
        b.s.rings(&mut add);
    }
    construction::harbor_decks(|center| {
        if (center - p).length_squared() < (r + 2.5).powi(2) {
            for d in SIDES {
                add(center + d * 1.49 + Y * 0.10)
            }
        }
    });
    anchors.sort_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)));
    anchors
}
pub(super) fn tied_site(socket: Vec3, site: Site) -> bool {
    let mut tied = false;
    site.rings(|q| tied |= q.distance_squared(socket) < 0.035 * 0.035);
    tied
}
pub(super) fn room(eye: Vec3, h: f32) -> bool {
    !read().iter().any(|b| b.s.blocks(eye, h))
}
pub(super) fn board(eye: Vec3, jump: bool) -> Option<f32> {
    read()
        .iter()
        .filter_map(|b| b.s.deck_at(eye, 0.025))
        .filter(|y| {
            *y >= -1.17 && *y - eye.y <= if jump { 1.37 } else { 0.51 } && *y - eye.y > -1.75
        })
        .max_by(f32::total_cmp)
}
pub(super) fn support(eye: Vec3, bed: f32) -> f32 {
    read()
        .iter()
        .filter_map(|b| b.s.deck_at(eye, 0.002))
        .filter(|y| *y <= eye.y - walking::EYE + 0.30)
        .fold(bed, f32::max)
}
pub(super) fn extend_tiles(v: &mut Vec<Vec3>) {
    v.extend(read().iter().filter(|b| b.s.deck()).map(|b| b.s.p))
}
pub(super) fn save() -> Value {
    Value::Array(
        read()
            .iter()
            .map(|b| {
                json!([
                    b.s.k,
                    b.s.p.to_array().map(f32::to_bits),
                    b.s.rot,
                    b.covered
                ])
            })
            .collect(),
    )
}
pub(super) fn load(v: &Value) {
    let mut next = Vec::<Entry>::new();
    for row in v.as_array().into_iter().flatten().take(LIMIT) {
        let Ok((k, bits, rot, off)) =
            serde_json::from_value::<(usize, [u32; 3], u8, bool)>(row.clone())
        else {
            continue;
        };
        let s = Site {
            k,
            p: Vec3::from_array(bits.map(f32::from_bits)),
            rot,
        };
        if s.valid() && !next.iter().any(|a| a.s == s) {
            next.push(Entry {
                s,
                covered: off,
                ..Entry::new(s)
            });
        }
    }
    *write() = next
}
pub(super) fn draw(m: &mut Mesh, c: Camera) {
    let dir = c.dir();
    for b in read().iter() {
        let d = b.s.p - c.eye;
        let limit = if matches!(b.s.k, 278..=289|312..=314|323|327|339..=343) {
            300.
        } else {
            100.
        };
        if d.length_squared() < limit * limit && d.dot(dir) > -8. {
            b.s.render(m, c, b.covered, b.operated)
        }
    }
}
pub(super) fn lights(c: Camera, mut add: impl FnMut(Vec3, f32)) {
    for b in read().iter().filter(|b| !b.covered) {
        let s = b.s;
        if s.p.distance_squared(c.eye) > 64. * 64. {
            continue;
        }
        let h = match s.k {
            278 => 1.13 + voyage::level(s.p, c),
            286 => 1.46,
            287 => 4.84,
            339=>1.89,343=>1.47,
            _ => continue,
        };
        add(
            s.p + Y * h,
            if s.k == 278 {
                2.54
            } else {
                0.91 + 0.066 * (c.t * 6.4 + s.p.x).sin()
            },
        );
    }
}
pub(super) fn action(s: Site) -> Option<&'static str> {
    Some(match s.k {
        257 => "Bend a plank",
        258 => "Check the sails",
        259 => "Inspect oars",
        260 => "Check repair frame",
        274 => "Raise loading hook",
        275 => "Turn winch",
        278 | 286 | 287 => "Switch beacon",
        280 | 285 => "Sound bell",
        281 | 283 => "Read the wind",
        282 => "Read tide staff",
        284 => "Signal the bay",
        288 => "Read chart",
        289 => "Read heading",
        290 => "Check fish trap",
        291 => "Check catch",
        292 => "Lower net",
        293 => "Cast fishing line",
        294 => "Make bait",
        295 => "Gather shells",
        296 => "Cut kelp",
        297 => "Release young fish",
        298 => "Dry fronds",
        299 => "Sort shells",
        324|308|309|331=>"Read the survey log",
        326=>"Print temple rubbing",
        325|332|310=>"Select exhibit",
        300..=343=>"Select discovery",
        _ => return None,
    })
}
pub(super) fn interact(s: Site, c: Camera) -> String {
    let mut list = write();
    let Some(v) = list.iter_mut().find(|a| a.s == s) else {
        return "Move closer".into();
    };
    v.operated = c.t;
    match s.k {
        257 => "Steamed planks ready for the boatyard".into(),
        258 => "Sail loft    /    Cloth and rigging in reach".into(),
        259 => "Oar rack    /    Paddle into the wind".into(),
        260 => "Careen a hull here before the next voyage".into(),
        274 => "Hoisting the cargo sling".into(),
        275 => "Taking in the line".into(),
        278 | 286 | 287 => {
            v.covered = !v.covered;
            if v.covered {
                "Beacon covered"
            } else {
                "Beacon lit"
            }
            .into()
        }
        280 | 285 => {
            super::surf_audio::bell();
            "Bell ringing".into()
        }
        281 | 283 => {
            let [x, z, w, _] = c.sky.uniform()[0];
            let deg = x.atan2(-z).to_degrees().rem_euclid(360.);
            format!("Wind toward {deg:.0}°    /    {:.0}% strength", 100. * w)
        }
        282 => format!(
            "Tide {:+.2} m    /    depth {:.1} m",
            voyage::tide(c),
            voyage::level(s.p, c) - terrain::floor(s.p.x, s.p.z)
        ),
        284 => "Signalled the channel".into(),
        288 => format!(
            "Chart    /    {:.0} east    {:.0} north    /    tide {:+.2} m",
            s.p.x,
            -s.p.z,
            voyage::tide(c)
        ),
        _ => format!(
            "Route bearing    /    {}°",
            [90, 0, 270, 180][s.rot as usize]
        ),
    }
}
pub(super) fn test_buoy(p: Vec3) -> Result<(), String> {
    place(Site {
        k: 280,
        p: p.with_y(0.),
        rot: 0,
    })
    .map_err(String::from)
}
