//! South beach, basalt headland and the flooded sinkhole. All three height
//! queries and the swimmer collision use the same triangles as the renderer.
use super::{
    atoll, karst, upland,
    world::{active, key},
    Mesh,
};
use crate::util::{fbm2, lerp, smoothstep as ramp, vnoise2, vnoise3, Rng};
use glam::{vec3, Vec3};
use std::{
    f32::consts::TAU,
    sync::{Arc, RwLock},
};

// Spatial bins hold only triangle indices. No 3D array of empty
// ocean, and opposite sides of the cave can be occupied at the same x and z.
const CELL: f32 = 2.;
const N: usize = 268;
const ORIGIN: f32 = CELL * N as f32 * 0.5;
const SAND: f32 = 0.;
const ROCK: f32 = 1.;
const GRASS: f32 = 2.;
const BASALT: f32 = 3.;

fn bin(x: f32) -> usize {
    (((x + ORIGIN) / CELL) as usize).min(N - 1)
}

#[derive(Clone, Copy)]
struct Point {
    p: Vec3,
    n: Vec3,
    color: Vec3,
    mat: f32,
    ao: f32,
}
pub(super) mod lagoon;
mod ramparts;
pub(super) use ramparts::{fort_survey, FortSurvey};
#[cfg(test)]
pub(super) use ramparts::test_fort_survey;
mod townsites;
pub(super) use townsites::{districts,District};
struct Field {
    boroughs:Vec<District>,
    ramparts: Option<Arc<ramparts::Apron>>,
    v: Vec<Point>,
    t: Vec<[u32; 3]>,
    bins: Vec<Vec<u32>>,
    tops: Vec<f32>,
    digest: std::sync::OnceLock<String>,
    geo: Geology,
    open_walls: std::ops::Range<u32>,
    drip_roots: Vec<(u32, Vec3, f32)>,
    necropolis: Arc<[super::temples::Site]>,
    littoral: Arc<super::littoral::Survey>,
    shelf_vertices: usize,
    edits: std::sync::OnceLock<digging::Live>,
    // Sorted ranges of closed, detached talus meshes. Structural cliffs
    // and cave roofs never become individual quarry blocks.
    quarry: Vec<digging::Block>,
    ground_end: u32,
    rock_start: u32,
}
// The generation inputs belong to the field. Geometry builders never look
// up a mutable active world after they acquire a snapshot. reset() can drop
// the old field after the worker joins without invalidating outstanding Arcs.
static WORLD: RwLock<Option<Arc<Field>>> = RwLock::new(None);
fn field() -> Arc<Field> {
    if let Some(f) = WORLD.read().unwrap_or_else(|e| e.into_inner()).as_ref() {
        return Arc::clone(f);
    }
    let mut slot = WORLD.write().unwrap_or_else(|e| e.into_inner());
    Arc::clone(slot.get_or_insert_with(|| {
        let spec = active();
        Arc::new(Field::new(Geology::new(
            spec.seed,
            spec.generator,
            spec.relief,
        )))
    }))
}
pub(super) fn sites() -> Arc<[super::temples::Site]> {
    field().necropolis.clone()
}
pub(super) fn littoral() -> Arc<super::littoral::Survey> {
    field().littoral.clone()
}
pub(super) fn in_temple(p: Vec3) -> bool {
    WORLD.try_read().is_ok_and(|s| {
        s.as_ref()
            .is_some_and(|f| f.necropolis.iter().any(|s| s.guard(p)))
    })
}
pub fn reset() {
    *WORLD.write().unwrap_or_else(|e| e.into_inner()) = None;
}

// Terrain has its own namespace. Changing trees, fish, calendar, quality or
// which worker first touches an area cannot advance the geology stream.
const COAST: u64 = 0x636f_6173_7400_0002;
pub(super) fn sand_salt(seed: u64) -> u32 {
    Rng::new(key(seed, COAST, 0, 0, 0)).next_u64() as u32
}
const RIDGE: u64 = 0x7269_6467_6500_0002;
const STACK: u64 = 0x7374_6163_6b00_0002;
const TILE: u64 = 0x7469_6c65_0000_0002;
mod antiquities;
#[path = "terrain/archipelago.rs"]
mod archipelago;
pub(super) mod digging;
#[path = "terrain/ocean.rs"]
mod ocean;
mod scarps;
mod vaults;
mod cradle;
pub fn tile(i: i32, j: i32, detail: bool) -> Mesh {
    let spec = active();
    let g = Geology::new(spec.seed, spec.generator, spec.relief);
    ocean::tile(&g, i, j, detail)
}
pub(super) use archipelago::coast_type;
// Surveying a trench must not recursively request the modified seabed.
pub(super) fn trench_source(seed: u64, generator: u32, relief: u32) -> impl Fn(f32, f32) -> f32 {
    let g = Geology::new(seed, generator, relief);
    move |x, z| ocean::offshore_raw(&g, x, z)
}
// Read the parent plate before erosion and small-scale reef growth. Pacific
// shelf placement cannot depend on a terrain cache it helps populate.
pub(super) fn pacific_plate(seed: u64, relief: u32) -> impl Fn(Vec3) -> f32 {
    let plate = Geology::new(seed, 5, relief);
    move |p| ocean::bank(&plate, p.x, p.z)
}
#[derive(Clone, Copy)]
struct Uplift {
    x: f32,
    z: f32,
    rx: f32,
    rz: f32,
    h: f32,
}
impl Uplift {
    fn height(self, x: f32, z: f32) -> f32 {
        self.h * bump(x - self.x, z - self.z, self.rx, self.rz)
    }
}
#[derive(Clone, Copy)]
struct Geology {
    region: archipelago::Region,
    seed: u64,
    generator: u32,
    relief: u32,
    salt: u32,
    shift: [f32; 2],
    size: [f32; 2],
    shear: f32,
    sea_level: f32,
    channel: f32,
    mouth: f32,
    arch: f32,
    ridge: [Uplift; 4],
    stacks: [Uplift; 4],
    quarry: f32,
    spur: f32,
}
impl Geology {
    fn new(seed: u64, generator: u32, relief: u32) -> Self {
        let mut rng = Rng::new(key(seed, COAST, 0, 0, 0));
        let salt = rng.next_u64() as u32;
        let shift = [rng.range(-10., 4.), rng.range(-8., 1.)];
        let size = [rng.range(28., 47.), rng.range(24., 37.)];
        let ridge = std::array::from_fn(|i| {
            let mut r = Rng::new(key(seed, RIDGE, 0, 0, i as u64));
            let x = shift[0] + size[0] * (i as f32 * 0.37 - 0.57 + r.sym() * 0.14);
            let z = shift[1] + size[1] * r.range(-0.52, 0.36);
            Uplift {
                x,
                z,
                rx: r.range(7.5, 14.5),
                rz: r.range(8., 18.),
                h: r.range(6., 17.),
            }
        });
        // Four independent remnants of the old rim. Some stay underwater.
        // Others connect to the headland, making a hook or a tidal inlet.
        let stacks = std::array::from_fn(|i| {
            let mut r = Rng::new(key(seed, STACK, 0, 0, i as u64));
            let (x, z) = match i {
                0 => (r.range(-54., -32.), r.range(-22., 11.)),
                1 => (r.range(-38., 24.), r.range(-48., -32.)),
                2 => (r.range(20., 35.), r.range(-38., -6.)),
                _ => (r.range(-33., -16.), r.range(14., 31.)),
            };
            Uplift {
                x,
                z,
                rx: r.range(5., 14.),
                rz: r.range(6., 13.),
                h: r.range(-4., 13.),
            }
        });
        Self {
            region: archipelago::Region::new(seed, relief),
            seed,
            generator,
            relief,
            salt,
            shift,
            size,
            ridge,
            stacks,
            shear: rng.range(-0.38, 0.38),
            sea_level: rng.range(-2.4, 2.4),
            channel: rng.range(-27., 25.),
            mouth: rng.range(8., 17.),
            arch: rng.range(-1., 1.),
            quarry: rng.range(-29., 9.),
            spur: rng.range(0., 27.),
        }
    }
    fn legacy(&self) -> bool {
        self.generator == 1
    }
    fn noise_seed(&self, index: u32) -> u32 {
        if self.legacy() {
            index
        } else {
            self.salt ^ index
        }
    }
    // Legacy keeps its original RNG call sequence. Each new-world instance
    // resets its own SplitMix64 stream, including children in a cluster.
    fn place(&self, rng: &mut Rng, layer: u64, x: i32, z: i32, index: u64) {
        if !self.legacy() {
            *rng = Rng::new(key(self.seed, layer, x, z, index));
        }
    }
    fn shore(&self, x: f32, z: f32) -> f32 {
        if self.generator >= 3 {
            return self.archipelago(x, z);
        }
        if self.legacy() {
            return old_coast(x, z);
        }
        let mode = self.relief.min(2) as f32;
        let steepness = 0.45 + mode * 0.485;
        let granule = noise(x, z, 1.55, self.salt ^ 61);
        let stone = noise(x, z, 5.25, self.salt ^ 545);
        let coarse = strata(x, z, 21., self.salt ^ 321);
        let weather = 0.54 * stone + 0.21 * granule + 1.72 * coarse;
        let mut h = -10.4;
        if x.abs() < 88. && z.abs() < 82. {
            // A folded and sheared shield with a saddle across the north.
            // The south beach remains accessible as the ridges change.
            let warp = strata(x, z, 15., self.salt ^ 0x86fa);
            let sx = x - self.shift[0] + self.shear * z + 7.6 * coarse;
            let sz = z - self.shift[1] + 8. * warp;
            let sx = sx / self.size[0];
            let sz = sz / self.size[1];
            let radial = 32. * (1. - (sx * sx + sz * sz).sqrt());
            let inlet = bump(
                x - self.channel + warp * 5.,
                z + 25.,
                self.mouth * 0.78,
                21.,
            );
            let beach = ramp(6., 25., z) * ramp(36., 15., x.abs());
            let south = 5. * bump(x, z - 28., 12., 16.);
            let core = radial + weather * (3.8 - 2.43 * beach) - inlet * 30. - south;
            let foot = 14. - ((x - 33.) * (x - 33.) + (z - 6.) * (z - 6.) * 0.75).sqrt();
            let spine = 14. - ((x - 18.) * (x - 18.) * 0.41 + (z - 4.) * (z - 4.)).sqrt();
            let sill = 16. - ((x + 1.) * (x + 1.) * 0.46 + (z - 9.) * (z - 9.)).sqrt();
            let core = core
                .max(foot + weather)
                .max(spine + weather)
                .max(sill + weather * 0.48);
            let tide = bump(x - self.quarry + warp * 4., z - 26., 8. + 2. * mode, 17.);
            let mut coast = core + self.sea_level - 2.1 + mode * 2.1
                - self.spur * tide * ramp(8., 16., x.abs());
            // Natural barriers stay outside the travel lanes.
            coast = coast
                .min(45. - x + stone)
                .min(38. - z + stone)
                .min(56. + z + stone);
            let inland = coast.max(0.);
            let ridge = self.ridge.iter().map(|r| r.height(x, z)).sum::<f32>();
            let steep = ramp(-14., 20., x) * (1. - beach);
            let profile = coast.min(0.) * (0.28 + 0.24 * (1. - beach))
                + inland * 0.13
                + ramp(0.6, 13., inland)
                    * ((ridge * steepness + (1.2 + mode * 0.86) * weather).max(0.) + inland * 0.09)
                + ramp(-2.4, 4.8, coast) * steep * (5. + 2.1 * mode + weather);
            h = profile;
            for stack in self.stacks {
                let dx = (x - stack.x + coarse * 4.9) / stack.rx;
                let dz = (z - stack.z + warp * 4.3) / stack.rz;
                let stack_y = (stack.h + mode * 1.5) * (0.78 + mode * 0.21)
                    - (dx * dx + dz * dz) * 8.
                    + weather * 3.5;
                h = h.max(stack_y);
            }
            // Preserve a generous sandy corridor for the camera, without
            // flattening the rest of the shallow shelf or the reef walls.
            let island = h.min(1.4 * (49. - x)).min(1.4 * (53. - z));
            let skirt = -10.6 - 2. * strata(x, z, 13., self.salt ^ 424)
                + 2.25 * bump(x + 50., z - 30., 19., 20.);
            h = lerp(skirt, island, ramp(-11.2, -3., island));
        }
        let ridged = 0.95 * strata(x, z, 11., self.salt ^ 0x387f) + 0.18 * stone + 0.05 * granule;
        h += ridged * ramp(0., -6., h);
        let relief = weather * 1.2;
        let ring = (x * 0.96).hypot(z * 0.95);
        let edge = ring + coarse * 11. + noise(x, z, 27., self.salt ^ 71) * 6.;
        let outer = ramp(79., 131., edge);
        let abyss = -61. - 53. * ramp(98., 212., edge)
            + 17. * strata(x, z, 55., self.salt ^ 27)
            + 3. * relief;
        let plain = lerp(h, abyss, outer);
        let terrace = 3.7 * (plain * 0.53 + weather * 0.8).sin() * (1. - outer) * outer * 2.;
        let basin = bump(x - 215., z - 217., 48., 45.);
        let arch = ramp(9., 1., (x - 52.).abs()) * ramp(46., 17., (z - 8.).abs());
        let lagoon = ramp(38., 49., z) * ramp(78., 66., z) * ramp(99., 85., x.abs());
        let kelp = bump(x + 54., z - 38., 13., 18.);
        let corridor = arch.max(lagoon).max(kelp);
        let h = plain + terrace - 22. * basin - 3.6 * arch;
        let h = lerp(h, h.min(-5.6 + ridged), corridor);
        let edge_lane = ramp(-57., -63., z).max(ramp(-69., -74., x));
        let h = lerp(h, h.min(-5.6 + ridged), edge_lane);
        let h = lerp(h, h.min(-4.), ramp(32., 42., z));
        let h = lerp(h, h.min(-7.), ramp(43., 49., x));
        let h = h.min(-122. + 184. * (1. - ramp(0.91, 0.98, basin)));
        if h > 32. {
            32. + 14. * ((h - 32.) / 14.).tanh()
        } else {
            h.max(-122.)
        }
    }
}

fn shelf_vertex(mesh: &mut Mesh, geo: &Field, i: usize, v: &Point) -> u32 {
    let id = mesh.v(v.p, v.n, v.color, v.mat, v.ao);
    if geo.geo.generator >= 7 && i < geo.shelf_vertices && v.p.y > -0.1 {
        if let Some(m) = atoll::near(geo.geo.seed, v.p.x, v.p.z) {
            let (u, w) = m.local(v.p);
            let (cover, habitat) = upland::cover(m, u, w);
            let open = 1. - karst::shelter(m, u, w, v.p.y + 1.);
            // The same patch of earth continues under its plants, including
            // the ground seen through canopy gaps. Interpolate colour
            // over the actual mesh to avoid hard habitat boundaries.
            if geo.geo.generator >= 9 && v.p.y > 0.18 && open > 0.05 {
                use upland::Kind::*;
                let stain: u32 = match cover {
                    CloudForest => 0x53602e,
                    FernGully => 0x597739,
                    OrchidWood => 0x765332,
                    Grassland => 0xa99f45,
                    Wildflowers => 0x87a53e,
                    Savanna => 0xc19449,
                    Crags => 0x898384,
                    AlpineMeadow => 0x729045,
                    PineRidge => 0x796644,
                    Dunes => 0xe7c88b,
                    PalmBay => 0xc7b572,
                    SaltScrub => 0x988e56,
                    CliffGarden => 0x969477,
                    Sinkhole => 0x516540,
                    Limestone => 0xc3beaa,
                };
                let c = vec3(
                    (stain >> 16) as f32,
                    ((stain >> 8) & 255) as f32,
                    (stain & 255) as f32,
                ) / 255.;
                let c = if geo.geo.generator>=11 {
                    use upland::Province;
                    let pigment = match upland::province_at(m,u,w,v.p.y) {
                        Province::DarkForest=>vec3(0.16,0.235,0.093),
                        Province::Swamp=>vec3(0.21,0.23,0.107),
                        Province::Grassland=>vec3(0.57,0.66,0.22),
                        Province::Plains=>vec3(0.8,0.59,0.26),
                        Province::Meadow=>vec3(0.329,0.609,0.198),
                        Province::Snow=>vec3(0.68,0.79,0.88),
                        Province::Coast=>vec3(0.91,0.79,0.58),
                    };
                    c.lerp(pigment,0.56)
                } else { c };
                mesh.vtx[id as usize].col = v
                    .color
                    .lerp(c, open * ramp(0.18, 1.48, v.p.y) * ramp(0.36, 0.87, v.n.y))
                    .into();
            }
            mesh.motion([
                habitat.forest * open,
                -19.,
                habitat.trail * open,
                habitat.moisture * open,
            ]);
        }
    }
    if i < geo.shelf_vertices && geo.geo.generator >= 11 {
        if let Some(mut beach) = geo.littoral.sample(v.p, v.n.y) {
            // The shore shader mixes a separate gravel map over the base
            // material. Keep the sheltered sand fine even on volcanic seeds.
            if geo.geo.generator >= 13 && lagoon::beach(v.p) {
                beach.shingle = beach.shingle.min(0.10);
            }
            beach.apply(&mut mesh.vtx[id as usize].motion);
        }
    }
    // A path can continue across an exposed cave roof. The height test
    // in trail_wear keeps the colour off the floor underneath it.
    if geo.geo.generator >= 12 && v.mat < 3.5 && v.p.y > 0. && v.n.y > 0.55 {
        let wear = super::garrison::sites::trail_wear(v.p);
        let mask = &mut mesh.vtx[id as usize].motion[2];
        *mask = mask.max(wear);
    }
    id
}

pub fn build(mesh: &mut Mesh) {
    let geo = field();
    if geo.geo.generator >= 11 {
        geo.littoral.landings();
    }
    let mut first = 0;
    for (i, v) in geo.v.iter().enumerate() {
        let id = shelf_vertex(mesh, &geo, i, v);
        if i == 0 {
            first = id;
        }
        debug_assert_eq!(id, first + i as u32);
    }
    for &[a, b, c] in &geo.t {
        mesh.tri(first + a, first + b, first + c);
    }
    if geo.geo.generator >= 11 {
        geo.littoral.decorate(mesh);
    }
}

pub fn height(x: f32, z: f32) -> f32 {
    let s = field();
    s.sample(x, z, s.rock_start)
}
/// Return the surface under the feet rather than the ceiling of a buried
/// trail. Down-facing surfaces are never a candidate for support.
/// Log the actual triangle and layer when a branch walk collides.
pub(super) fn branch_contact(site: super::temples::Site, p: Vec3) {
    let s = field();
    for dy in [0., 0.52, 1.10] {
        let q = p - Vec3::Y * dy;
        let mut best = 0.31;
        let mut face = None;
        for j in bin(p.z - 0.31)..=bin(p.z + 0.31) {
            for i in bin(p.x - 0.31)..=bin(p.x + 0.31) {
                for &ix in &s.bins[j * N + i] {
                    let [a, b, c] = s.xyz(ix);
                    let dist = q.distance(nearest(q, a, b, c));
                    if dist < best {
                        best = dist;
                        face = Some(ix);
                    }
                }
            }
        }
        if let Some(ix) = face {
            let a = s.v[s.t[ix as usize][0] as usize];
            eprintln!(
                "Contact dy={dy}, d={best:.3}, mat {} later={} local {:?}",
                a.mat,
                ix >= s.rock_start,
                s.xyz(ix).map(|pt| site.local(pt))
            );
        }
    }
}
pub(super) fn walking_height(p: Vec3) -> f32 {
    trail_height(&field(),p,false).0
}

// Structures take their datum from the underlying trail. Boots and IK must
// instead land on a reachable rock face, even after a player chips it down.
// The highest point of a column is unsafe inside caves and below overhangs.
pub(super) fn footing(p:Vec3)->f32{
    step_surface(p).0
}
pub(super) fn step_surface(p:Vec3)->(f32,f32){
    trail_height(&field(),p,true)
}
// Inspection path only. Start with the highest small crown on a quarried
// boulder. Larger shelves are useful when the dry talus has been mined.
pub(super) fn ledges()->Vec<Vec3>{
    let s=field();
    let mut list=Vec::new();
    for b in &s.quarry{
        let mut best=None;
        for i in b.first_face..b.last_face{
            let [a,b,c]=s.xyz(i);
            let q=(a+b+c)/3.;
            if q.y>0.48 && (b-a).cross(c-a).normalize_or_zero().y>0.75 && best.is_none_or(|old:Vec3|q.y>old.y){
                best=Some(q)
            }
        }
        if let Some(q)=best {list.push(q);}
    }
    for i in (s.rock_start..s.t.len()as u32).step_by(11){
        let [a,b,c]=s.xyz(i);
        let q=(a+b+c)/3.;
        if q.y>0.48 && (b-a).cross(c-a).normalize_or_zero().y>0.85{list.push(q)}
    }
    list
}
fn trail_height(s:&Field,p:Vec3,rocks:bool)->(f32,f32){
    let (x, z) = (p.x, p.z);
    if s.geo.generator < 7 || x.abs().max(z.abs()) >= ocean::EDGE {
        return (s.sample(x, z, s.rock_start),1.);
    }
    let mut best = s.sample(x, z, s.ground_end);
    let mut normal=1.;
    for &i in &s.bins[bin(z) * N + bin(x)] {
        if i >= s.rock_start && !rocks {
            break;
        }
        if i < s.ground_end {
            continue;
        }
        let [a, b, c] = s.xyz(i);
        if a.y.min(b.y).min(c.y) > p.y || a.y.max(b.y).max(c.y) <= best {
            continue;
        }
        let (u, v) = (b - a, c - a);
        let det = u.x * v.z - u.z * v.x;
        if det >= -1e-7 {
            continue;
        }
        let (x, z) = (x - a.x, z - a.z);
        let f = (x * v.z - z * v.x) / det;
        let g = (z * u.x - x * u.z) / det;
        if f >= -0.00002 && g >= -0.00002 && f + g <= 1.00002 {
            let y = a.y + f * u.y + g * v.y;
            if y <= p.y && y>best {
                best=y;
                normal=if i>=s.rock_start{u.cross(v).normalize_or_zero().y}else{1.};
            }
        }
    }
    (best,normal)
}
pub fn floor(x: f32, z: f32) -> f32 {
    let s = field();
    s.sample(x, z, s.ground_end)
}
// Lowest ray hit on the actual roof, excluding loose masonry and talus.
pub(super) fn soffit(p: Vec3) -> Option<f32> {
    let s = field();
    s.intersection(p.x, p.z, s.ground_end, s.rock_start, -1.)
}
pub fn rock_top(x: f32, z: f32) -> f32 {
    field().sample(x, z, u32::MAX)
}

/// Highest visible point and its triangle normal in world coordinates.
/// Ground cover uses the physical surface, including narrow rock crowns.
pub fn bed_contact(x: f32, z: f32) -> (Vec3, Vec3) {
    let s = field();
    if s.geo.generator >= 4 && x.abs().max(z.abs()) >= ocean::EDGE {
        return ocean::bed_contact(&s.geo, x, z);
    }
    if let Some((y, i)) = s.hit(x, z, 0, u32::MAX, 1.) {
        let [a, b, c] = s.xyz(i);
        let normal = (b - a).cross(c - a).normalize_or_zero();
        // At the upper envelope the open side faces the water above.
        let normal = if normal.y < 0. { -normal } else { normal };
        (vec3(x, y, z), normal)
    } else {
        (vec3(x, ground(&s.geo, x, z), z), Vec3::Y)
    }
}

/// Immutable parent shelf and cave vaults for conservative renderer occlusion.
/// Only accept unanimated, opaque triangles whose indices are pinned at all
/// three render levels. Every face belongs to precisely one centroid bin.
pub(super) fn opaque_near(
    eye: Vec3,
    spec: super::world::Spec,
    mut emit: impl FnMut([u32; 3], [Vec3; 3]),
) {
    let Some(s) = WORLD.read().unwrap_or_else(|e| e.into_inner()).clone() else {
        return;
    };
    if (s.geo.seed, s.geo.generator, s.geo.relief) != (spec.seed, spec.generator, spec.relief) {
        return;
    }
    for bz in bin(eye.z - 32.)..=bin(eye.z + 32.) {
        for bx in bin(eye.x - 32.)..=bin(eye.x + 32.) {
            for &i in &s.bins[bz * N + bx] {
                if i >= s.rock_start {
                    break;
                }
                let a = s.t[i as usize];
                // The undistorted shelf includes grassy floors. The terrain
                // shader only changes their tint, and the shelf spacing
                // exceeds the largest compact() edge step at every LOD.
                if i >= s.ground_end && a.iter().any(|&index| s.v[index as usize].mat > 1.) {
                    continue;
                }
                let v = s.xyz(i);
                let p = (v[0] + v[1] + v[2]) / 3.;
                if bin(p.x) == bx && bin(p.z) == bz && p.distance_squared(eye) < 32. * 32. {
                    emit(a, v)
                }
            }
        }
    }
}

/// Visit full-resolution triangles once in their centroid's signed 64 m tile.
/// Normals use the original winding, including walls and cave ceilings.
/// The callback has no outstanding terrain lock and can query clearance.
pub fn visit_faces(i: i32, j: i32, mut visit: impl FnMut([Vec3; 3], Vec3)) {
    if !(-16..16).contains(&i) || !(-16..16).contains(&j) {
        return;
    }
    let s = field();
    if !(-4..4).contains(&i) || !(-4..4).contains(&j) {
        if s.geo.generator >= 4 {
            ocean::visit_faces(&s.geo, i, j, visit);
        }
        return;
    }
    // A face may be indexed in several two-metre bins. Only its centroid
    // bin reports it, without allocating a per-tile set of triangle IDs.
    let x = (64 * i) as f32;
    let z = (64 * j) as f32;
    for bz in bin(z)..bin(z + 64.) {
        for bx in bin(x)..bin(x + 64.) {
            for &id in &s.bins[bz * N + bx] {
                let [a, b, c] = s.xyz(id);
                let p = (a + b + c) / 3.;
                if bin(p.x) == bx && bin(p.z) == bz {
                    visit([a, b, c], (b - a).cross(c - a).normalize_or_zero());
                }
            }
        }
    }
}

// Small, current set of steep faces for the mineral grips. Use the
// resident contact mesh so digging away a rock removes its seam too.
pub(super) fn handholds(eye:Vec3, mut visit:impl FnMut([Vec3;3], Vec3)){
    if eye.x.abs().max(eye.z.abs())>260. || eye.y< -0.5{return}
    let f=field();
    for j in bin(eye.z-7.)..=bin(eye.z+7.){
        for i in bin(eye.x-7.)..=bin(eye.x+7.){
            for &id in &f.bins[j*N+i]{
                let [a,b,c]=f.xyz(id);
                let p=(a+b+c)/3.;
                if p.y<1.1 || bin(p.z)!=j || bin(p.x)!=i || p.distance_squared(eye)>49.{continue}
                let raw=(b-a).cross(c-a);
                if raw.y*raw.y>0.34*raw.length_squared() || raw.dot(eye-p)<=0.{continue}
                if f.necropolis.iter().any(|s| s.guard(p)){continue}
                visit([a,b,c],raw.normalize_or_zero())
            }
        }
    }
}

/// True for an open-water sphere entirely above the highest surface at its
/// centre and clear of the terrain on every side. Schools deliberately
/// avoid enclosed passages. The camera uses resolve() for those instead.
pub fn sphere_clear(p: Vec3, r: f32) -> bool {
    clear_volume(p, r, true)
}
pub(super) fn chamber_clear(p: Vec3, r: f32) -> bool {
    safe(p) && clear_volume(p, r, false)
}
fn clear_volume(p: Vec3, r: f32, open_water: bool) -> bool {
    if !p.is_finite() || !r.is_finite() || r < 0. {
        return false;
    }
    let s = field();
    let extent = p.x.abs().max(p.z.abs());
    let streaming = s.geo.generator >= 4;
    if extent + r > if streaming { ocean::LIMIT } else { 255. } {
        return false;
    }
    if streaming && extent + r >= ocean::EDGE && !ocean::sphere_clear(&s.geo, p, r) {
        return false;
    }
    if s.geo.generator >= 11
        && extent + r >= ocean::EDGE
        && !super::trenches::clear(p, r, open_water)
    {
        return false;
    }
    if streaming && extent - r >= ocean::EDGE {
        return true;
    }
    let low = p.y - r;
    if open_water
        && (!streaming || extent < ocean::EDGE)
        && s.current_top(bin(p.z) * N + bin(p.x)) >= low
        && s.sample(p.x, p.z, u32::MAX) >= low
    {
        return false;
    }
    for j in bin(p.z - r)..=bin(p.z + r) {
        for i in bin(p.x - r)..=bin(p.x + r) {
            let k = j * N + i;
            if s.current_top(k) < low {
                continue;
            }
            for &id in &s.bins[k] {
                let [a, b, c] = s.xyz(id);
                if a.y.max(b.y).max(c.y) < low || a.y.min(b.y).min(c.y) > p.y + r {
                    continue;
                }
                if p.distance_squared(nearest(p, a, b, c)) <= r * r {
                    return false;
                }
            }
        }
    }
    true
}

// Contact at sharp edges uses the closest point on the triangle, so swimming
// into a vertical surface allows a sideways slide rather than an upward jump.
// Diagnostic used only when a recorded trail cannot advance.
pub(super) fn describe_contact(p: Vec3) {
    let f = field();
    let h = walking_height(p);
    for height in [0.52, 1.10, 1.62] {
        let at = p.with_y(h + height);
        let mut best = (1e4, 0);
        for z in bin(at.z - 0.4)..=bin(at.z + 0.4) {
            for x in bin(at.x - 0.4)..=bin(at.x + 0.4) {
                for &ix in &f.bins[z * N + x] {
                    let [a, b, c] = f.xyz(ix);
                    let d = at.distance(nearest(at, a, b, c));
                    if d < best.0 {
                        best = (d, ix);
                    }
                }
            }
        }
        let ix = best.1;
        eprintln!("Foot probe {at:?} dist {:.3} {ix}/{} rock {} vertices {:?} mat {} normal {:?} valid {} push {:?}",
           best.0,f.ground_end,f.rock_start,f.xyz(ix),f.v[f.t[ix as usize][0] as usize].mat,
           f.v[f.t[ix as usize][0] as usize].n, f.safe(at), f.resolve(at,0.23)-at);
    }
}
pub fn resolve(p: Vec3, radius: f32) -> Vec3 {
    field().resolve(p, radius)
}
impl Field {
    fn resolve(&self, mut p: Vec3, radius: f32) -> Vec3 {
        let r = radius.max(0.025);
        let first = self.resolve_pass(p, r);
        if self.geo.generator < 4 || first.distance_squared(p) < 1e-10 {
            return first;
        }
        // A lateral projection against steep rock can push a large body
        // back across the resident edge. Alternate both sets of triangles
        // until the contact is stable, including at the four corners.
        if (first.x.abs().max(first.z.abs()) - ocean::EDGE).abs() > 3. * r
            && (p.x.abs().max(p.z.abs()) - ocean::EDGE).abs() > 3. * r
        {
            return first;
        }
        p = first;
        for _ in 0..12 {
            let next = self.resolve_pass(p, r);
            if next.distance_squared(p) < 1e-10 {
                return next;
            }
            p = next;
        }
        p
    }
    fn resolve_pass(&self, mut p: Vec3, r: f32) -> Vec3 {
        let s = self;
        if s.geo.generator >= 4 && p.x.abs().max(p.z.abs()) >= ocean::EDGE + r {
            let bed = ocean::resolve(&s.geo, p, r);
            if s.geo.generator < 11 {
                return bed;
            }
            let rock = super::trenches::resolve(bed, r);
            return if rock == bed {
                bed
            } else {
                ocean::resolve(&s.geo, rock, r)
            };
        }
        for _ in 0..4 {
            let last = p;
            for j in bin(p.z - r)..=bin(p.z + r) {
                for i in bin(p.x - r)..=bin(p.x + r) {
                    for &ix in &s.bins[j * N + i] {
                        let [a, b, c] = s.xyz(ix);
                        let lo = a.min(b).min(c) - r;
                        let hi = a.max(b).max(c) + r;
                        if p.cmplt(lo).any() || p.cmpgt(hi).any() {
                            continue;
                        }
                        let v = p - nearest(p, a, b, c);
                        let ds = v.length_squared();
                        if ds < r * r {
                            let n = (b - a).cross(c - a).normalize_or_zero();
                            if ds < 1e-10 || v.dot(n) < -1e-5 {
                                // A small overshoot at speed, back to the wet side.
                                p += n * (r - v.dot(n));
                            } else {
                                p += v * (r / ds.sqrt() - 1.);
                            }
                        }
                    }
                }
            }
            if (p - last).length_squared() < 1e-10 {
                break;
            }
        }
        if s.geo.generator >= 4 && p.x.abs().max(p.z.abs()) >= ocean::EDGE - r {
            p = ocean::resolve(&s.geo, p, r);
        }
        let bottom = s.sample(p.x, p.z, s.ground_end);
        p.y = p.y.max(bottom + r);
        p
    }
}
fn nearest(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0. && d2 <= 0. {
        return a;
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0. && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0. && d1 >= 0. && d3 <= 0. {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0. && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0. && d2 >= 0. && d6 <= 0. {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0. && d4 >= d3 && d5 >= d6 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let inv = 1. / (va + vb + vc);
    a + ab * (vb * inv) + ac * (vc * inv)
}

// Signed, continuous noise in metres. Broad geology is sampled across the
// whole coast, fine detail is strongest on exposed cliff faces.
fn noise(x: f32, z: f32, scale: f32, seed: u32) -> f32 {
    2. * vnoise2(x / scale, z / scale, seed) - 1.
}
fn strata(x: f32, z: f32, scale: f32, seed: u32) -> f32 {
    2. * fbm2(x / scale, z / scale, 4, seed) - 1.
}
fn bump(x: f32, z: f32, rx: f32, rz: f32) -> f32 {
    (-((x / rx).powi(2) + (z / rz).powi(2))).exp()
}
fn old_coast(x: f32, z: f32) -> f32 {
    let coarse = strata(x, z, 20., 321);
    let stone = noise(x, z, 4., 545);
    let micro = noise(x, z, 1.2, 61);
    let shore = ramp(8., 27., z) * ramp(42., 22., x.abs());
    let wall = ramp(-4., 19., x) * (1. - shore);
    // A crescent of beach between two points. The eastern point rises
    // steeply, while the southern shoreline slopes into pale sand.
    let sx = x + 4.1 * coarse + 2.0 * noise(x, z, 24., 91);
    let sz = z + 5. * bump(x, z - 27., 17., 14.) - 4.1 * bump(x + 28., z - 20., 10., 13.);
    let coast = 34. * (1. - (sx / 42.).hypot(sz / 34.))
        + (3.5 * coarse + stone * 0.9 + micro * 0.3) * (1. - 0.70 * shore);
    let inland = coast.max(0.);
    let foothill = ramp(1.5, 14., inland);
    let ridges = 19.5 * bump(x - 8., z + 7., 14., 15.)
        + 15. * bump(x + 18., z + 3., 11., 10.)
        + 13. * bump(x - 25., z + 1., 12., 14.)
        + 9. * bump(x + 6., z + 16., 11., 11.);
    let east = wall * ramp(-9., 9., coast);
    let relief = 2.3 * coarse + stone * 0.72 + micro * 0.28;
    let lower = coast.min(0.);
    let near = lower * (0.225 + 0.175 * (1. - shore));
    let beach = near
        + inland * 0.149
        + foothill * ((ridges + relief * 1.36).max(0.) + inland * 0.10)
        + ramp(-2.9, 3.6, coast) * wall * (7. + relief)
        + ramp(0., 12., inland) * ramp(2., 16., -z) * (4. + stone);
    let shoulder = ramp(-8., -35., coast);
    let shelf = -10.3 - 1.6 * strata(x, z, 21., 424) + 2.7 * bump(x + 50., z - 30., 22., 27.);
    let shoal = lerp(beach, shelf, shoulder) + relief * (0.3 * ramp(-1., -12., coast) + east * 0.5);
    let rag = 8. * coarse + 4. * noise(x, z, 28., 71) + 1.2 * stone;
    let edge = (x * 0.96).hypot(z * 0.95) + rag;
    let outer = ramp(81., 130., edge);
    let abyss = -63. - 51. * ramp(107., 209., edge) + 14. * strata(x, z, 51., 27) + 3. * relief;
    let plain = lerp(shoal, abyss, outer);
    // Additional stair-steps of limestone along the seaward break.
    let bank = plain + 1.65 * (plain * 0.54 + 0.35 * coarse).sin() * outer * (1. - outer) * 3.;
    let groyne = 5.6 * bump(x + 50., z + 30., 10., 26.) + 3.8 * bump(x - 69., z + 24., 15., 22.);
    let channel = 3.4 * bump(x - 52., z - 6., 5.7, 24.);
    let basin = 15. * bump(x - 215., z - 217., 48., 45.);
    (bank + groyne - channel - basin).max(-122.)
}

// A vertical sinkhole and a curving cut to the shelf edge. The roof is a
// separate closed volume, so divers can cross this strip at two depths.
fn ground(geo: &Geology, x: f32, z: f32) -> f32 {
    let weathering_edge = if geo.generator >= 5 { 126. } else { 254. };
    if geo.generator >= 4 && x.abs().max(z.abs()) >= weathering_edge {
        let h = ocean::offshore(geo, x, z);
        return if geo.generator >= 6 {
            super::atoll::elevation(geo.seed, geo.generator, x, z, h)
        } else {
            h
        };
    }
    let h = geo.shore(x, z);
    let h = if geo.generator >= 4 {
        ocean::buttresses(geo, x, z, ocean::shoulder(geo, x, z, h))
    } else {
        h
    };
    let h = if geo.generator >= 5 {
        super::lagoon::elevation(geo.seed, x, z, h)
    } else {
        h
    };
    let h = if geo.generator >= 6 {
        super::atoll::elevation(geo.seed, geo.generator, x, z, h)
    } else {
        h
    };
    let h = if geo.generator >= 13 { lagoon::shelf(geo.seed, x, z, h) } else { h };
    let h = if geo.generator == super::world::AWAKENING.generator { super::awakening::shelf(x,z,h) } else { h };
    let t = ramp(42., 80., x);
    let zc = 51. + 1.15 * ((x - 39.) * 0.17).sin() * t;
    let q = x.clamp(39., 91.);
    let d = (x - q).hypot(z - zc);
    if d > 24. {
        return h;
    }
    let texture = strata(x, z, 4.2, geo.noise_seed(812));
    let width = 11. - 3.2 * ramp(42., 54., x) + 11. * ramp(66., 88., x);
    let shaft = ramp(width + 1.2, width - 2.4, d + texture * 0.95);
    let toe = 10.3 * ramp(0.35, 0.94, d / width) * ramp(39., 48., x);
    let floor = -49. + toe + 2.4 * texture + 2.0 * ((x - 42.) * 0.28).sin();
    lerp(h, h.min(floor), shaft)
}

// The small map evaluates exactly the land function used for the shelf.
// It can preview another seed without replacing the active collision data.
pub(super) fn chart_height(spec: super::world::Spec, x: f32, z: f32) -> f32 {
    let h = preview(spec.seed, spec.generator, spec.relief, x, z);
    if spec.generator < 10 {
        return h;
    }
    if let Some(m) = atoll::islands_for(spec.seed, spec.generator)
        .iter()
        .find(|m| (x - m.o.x).abs() < 80. && (z - m.o.z).abs() < 80.)
    {
        let (u, v) = m.local(vec3(x, 0., z));
        if karst::roof(*m, u, v) > 0. {
            return h.max(karst::ceiling(*m, u, v) + 3.5);
        }
    }
    h
}
pub fn preview(seed: u64, generator: u32, relief: u32, x: f32, z: f32) -> f32 {
    // The chart must reproduce the cliff cuts even before the user
    // commits to loading a world. Reuse an installed plan when possible.
    struct Chart {
        geo: Geology,
        sites: Arc<[super::temples::Site]>,
        districts: Vec<District>,
        ramparts: Option<Arc<ramparts::Apron>>,
        protected: Vec<Vec3>,
    }
    thread_local! {
        static LAST:std::cell::RefCell<Option<Chart>>=const {std::cell::RefCell::new(None)};
    }
    LAST.with(|memo| {
        let mut value = memo.borrow_mut();
        if value.as_ref().is_none_or(|v| {
            (v.geo.seed, v.geo.generator, v.geo.relief) != (seed, generator, relief)
        }) {
            let geo = Geology::new(seed, generator, relief);
            let installed = WORLD.try_read().ok().and_then(|guard| {
                let f = guard.as_ref()?;
                ((f.geo.seed, f.geo.generator, f.geo.relief) == (seed, generator, relief))
                    .then(||(f.necropolis.clone(),f.boroughs.clone(),f.ramparts.clone()))
            });
            let (sites,districts,ramparts) = installed.unwrap_or_else(|| {
                if generator>=12 {
                    // The unvisited seed needs the same cave exclusions and
                    // graded platforms as a world loaded for play.
                    let f=Field::prepared(Geology::new(seed,generator,relief));
                    return (f.necropolis,f.boroughs,f.ramparts)
                }
                if generator < 11 {
                    return (Arc::from([]),vec![],None);
                }
                let axis = Field::shelf_axis(generator);
                let snap = |x: f32| axis[axis.partition_point(|v| *v < x).min(axis.len() - 1)];
                (super::temples::plans(seed, generator, |p| ground(&geo, snap(p.x), snap(p.z)))
                    .into(),vec![],None)
            });
            let protected = super::caverns::reservation(seed, generator);
            *value = Some(Chart { geo, sites, districts, ramparts, protected });
        }
        let chart = value.as_ref().unwrap();
        // The outermost shelf vertices are replaced by the ungraded ocean
        // in ocean::blend. A district apron can reach this seam.
        if generator >= 12 && x.abs().max(z.abs()) >= ocean::EDGE {
            return ocean::offshore(&chart.geo, x, z);
        }
        let mut p = vec3(x, ground(&chart.geo, x, z), z);
        for site in chart.sites.iter() {
            p = super::temples::bed(*site, p)
        }
        townsites::graded(p,&chart.districts,&chart.sites,&chart.protected,chart.ramparts.as_deref())
    })
}

/// A saved point may be under the sea arch or below the limestone roof.
/// Reject points inside closed solids by integrating oriented intersections
/// above the eye. Merely comparing with the highest surface would strand
/// swimmers saved in either passage. Flora is checked by the caller.
pub fn safe(p: Vec3) -> bool {
    let f = field();
    f.safe(p)
}

/// FNV-1a over signed centimetre values on tile edges, overhangs and
/// navigation probes, sorted in world coordinates, never allocation order.
pub fn digest() -> String {
    let f = field();
    f.digest.get_or_init(|| f.digest()).clone()
}
impl Field {
    fn safe(&self, p: Vec3) -> bool {
        let limit = if self.geo.generator >= 4 {
            ocean::LIMIT
        } else {
            255.
        };
        let sky = if self.geo.generator >= 6 { 110. } else { 2. };
        if !p.is_finite() || p.x.abs() > limit || p.z.abs() > limit || p.y > sky || p.y < -122. {
            return false;
        }
        if self.resolve(p, 0.27).distance_squared(p) > 0.000_001 {
            return false;
        }
        if self.geo.generator >= 4 && p.x.abs().max(p.z.abs()) >= ocean::EDGE {
            return true;
        }
        // A non-grid-aligned ray avoids double-counting the shared diagonal
        // of an exact rectangular face. Clearance has already been checked.
        let x = p.x as f64 + 0.000_171_571;
        let z = p.z as f64 + 0.000_293_711;
        let mut winding = 0;
        for &ix in &self.bins[bin(z as f32) * N + bin(x as f32)] {
            if ix < self.ground_end || self.open_walls.contains(&ix) {
                continue;
            }
            let [a, b, c] = self.xyz(ix).map(|v| v.as_dvec3());
            if a.y.max(b.y).max(c.y) <= p.y as f64 {
                continue;
            }
            let u = b - a;
            let v = c - a;
            let det = u.x * v.z - u.z * v.x;
            if det.abs() < 1e-16 {
                continue;
            }
            let i = ((x - a.x) * v.z - (z - a.z) * v.x) / det;
            let j = ((z - a.z) * u.x - (x - a.x) * u.z) / det;
            if i >= 0. && j >= 0. && i + j <= 1. && a.y + u.y * i + v.y * j > p.y as f64 {
                winding += if det > 0. { 1 } else { -1 };
            }
        }
        // The dripstones join the ceiling by penetrating the roof. Their
        // buried root rings need a virtual lid for winding tests, otherwise
        // any camera directly under a hanging tip would be pushed sideways.
        if p.y < -15. {
            for &(base, center, radius) in &self.drip_roots {
                if p.y >= center.y
                    || (p.x - center.x).abs() > radius
                    || (p.z - center.z).abs() > radius
                {
                    continue;
                }
                let mut inside = false;
                for j in 0..12 {
                    let a = self.v[(base + j) as usize].p.as_dvec3();
                    let b = self.v[(base + (j + 1) % 12) as usize].p.as_dvec3();
                    if (a.z > z) != (b.z > z) && x < a.x + (b.x - a.x) * (z - a.z) / (b.z - a.z) {
                        inside = !inside;
                    }
                }
                winding -= i32::from(inside);
            }
        }
        winding == 0
    }
    fn digest(&self) -> String {
        let mut h = 0xcbf29ce484222325u64;
        let mut feed = |k: i32| {
            for x in k.to_le_bytes() {
                h = (h ^ x as u64).wrapping_mul(0x100000001b3);
            }
        };
        let cm = |y: f32| (y * 100.).round() as i32;
        for j in -128..=128 {
            for i in -128..=128 {
                if i % 16 != 0 && j % 16 != 0 {
                    continue;
                }
                let x = 2. * i as f32;
                let z = 2. * j as f32;
                feed(cm(self.sample(x, z, self.ground_end)));
                feed(cm(self.sample(x, z, u32::MAX)));
            }
        }
        for (x, z, span) in [(39., 51., 14), (52., 8., 10), (60., 51., 14)] {
            for j in -span..=span {
                for i in -span..=span {
                    let x = x + i as f32;
                    let z = z + j as f32;
                    let under = self
                        .intersection(x, z, self.ground_end, self.rock_start, -1.)
                        .unwrap_or(-256.);
                    feed(cm(under));
                    feed(cm(self.sample(x, z, u32::MAX)));
                    for y in [-34., -12., -3., 0.] {
                        feed(self.safe(vec3(x, y, z)) as i32);
                    }
                }
            }
        }
        format!("{h:016x}")
    }
}

impl Field {
    // During Field::new the world write lock is held. Test the terraces
    // already chosen on this field, never the global terrain accessor.
    fn overlaps_town(&self, p: Vec3, half: Vec3) -> bool {
        self.boroughs.iter().any(|d| {
            let delta = (p - d.p).abs();
            if delta.x <= d.rx + half.x && delta.z <= d.rz + half.z {
                return true;
            }
            // Leave the space immediately outside the castle gate open. The road
            // survey runs later, after the high stone arches become collidable.
            if d.kind != 0 { return false; }
            let f = [Vec3::Z, Vec3::X, -Vec3::Z, -Vec3::X][d.turn as usize];
            let ahead = f.abs();
            let outward = ahead.x * d.rx + ahead.z * d.rz;
            let gate = d.p + f * (outward + 4.);
            let q = (p - gate).abs();
            q.x <= half.x + 2.4 + ahead.x * 1.6 && q.z <= half.z + 2.4 + ahead.z * 1.6
        })
    }

    fn prepared(geo: Geology) -> Self {
        let mut s = Self {
            geo,
            boroughs:Vec::new(),
            ramparts:None,
            digest: std::sync::OnceLock::new(),
            open_walls: 0..0,
            drip_roots: Vec::new(),
            v: Vec::with_capacity(860_000),
            t: Vec::with_capacity(1_500_000),
            bins: vec![vec![]; N * N],
            tops: vec![f32::NEG_INFINITY; N * N],
            shelf_vertices: 0,
            edits: std::sync::OnceLock::new(),
            quarry: Vec::new(),
            ground_end: 0,
            necropolis: Arc::from([]),
            littoral: Arc::default(),
            rock_start: 0,
        };
        s.shelf();
        let shelf_count = s.v.len();
        s.shelf_vertices = shelf_count;
        s.ground_end = s.t.len() as u32;
        s.bridge(false);
        if s.geo.generator == super::world::AWAKENING.generator { s.cradle_vault(); }
        if s.geo.generator >= 6 {
            s.island_roofs();
        }
        if s.geo.generator >= 11 {
            s.temple_complexes();
            if s.geo.generator>=12 {s.prepare_districts();}
        }
        s
    }
    fn new(geo: Geology) -> Self {
        let mut s=Self::prepared(geo);
        let shelf_count=s.shelf_vertices;
        if s.geo.generator>=11 {
            // Trace the shore on the excavated shelf. A ceiling or temple
            // interrupts the beach without altering the floor or collision.
            let heights: Vec<_> = s.v[..shelf_count]
                .iter()
                .map(|pt| {
                    let p = pt.p;
                    if (-4.0..5.).contains(&p.y)
                        && (s.necropolis.iter().any(|site| site.guard_radius(p, 0.9))
                            || s.intersection(p.x, p.z, s.ground_end, s.t.len() as u32, -1.)
                                .is_some())
                    {
                        f32::INFINITY
                    } else {
                        p.y
                    }
                })
                .collect();
            s.littoral = Arc::new(super::littoral::Survey::build(
                s.geo.seed,
                Self::shelf_axis(s.geo.generator),
                &heights,
            ));
        }
        s.rock_start = s.t.len() as u32;
        if s.geo.generator >= 6 {
            s.sanctuaries();
        }
        if s.geo.generator >= 7 {
            s.antiquities();
        }
        s.bridge(true);
        s.talus();
        s.karst();
        s.shingle();
        if s.geo.generator >= 3 {
            s.stacks();
            if s.geo.generator >= 10 {
                s.shore_scarps();
            }
        }
        if !s.geo.legacy() {
            s.pigments();
            if s.geo.generator >= 4 {
                for p in &mut s.v[..shelf_count] {
                    ocean::blend(&s.geo, p);
                }
            }
        }
        s
    }
    // A common mineral layer runs through sand, exposed bedrock and
    // fallen blocks. It is evaluated in metres, so neighboring pieces
    // carry the same deposits even if the renderer batches them differently.
    fn pigments(&mut self) {
        let geo = &self.geo;
        let theme = super::world::palette(super::world::Spec {
            seed: geo.seed,
            generator: geo.generator,
            relief: geo.relief,
            revision: 2,
        });
        let (sand, rock, patch) = match theme {
            // Coloured shell sand and coralline algae in the shallows.
            0 => (
                vec3(0.73, 0.67, 1.05),
                vec3(0.82, 0.74, 1.12),
                vec3(0.57, 0.29, 0.57),
            ),
            // Bleached shell hash and a pale limestone shore.
            1 => (
                vec3(1.04, 1.01, 0.98),
                vec3(1.10, 1.06, 0.99),
                vec3(0.44, 0.56, 0.34),
            ),
            // Dark silty streaks and mossy tide lines.
            2 => (
                vec3(0.82, 0.87, 0.71),
                vec3(0.83, 0.91, 0.76),
                vec3(0.28, 0.41, 0.16),
            ),
            // Iron veins and black ash.
            3 => (
                vec3(0.64, 0.49, 0.43),
                vec3(0.82, 0.63, 0.57),
                vec3(0.58, 0.24, 0.12),
            ),
            // Cool pale banks and blue-gray stone.
            4 => (
                vec3(0.89, 0.97, 1.17),
                vec3(0.90, 1.00, 1.08),
                vec3(0.31, 0.51, 0.51),
            ),
            _ => (
                vec3(0.47, 0.56, 0.76),
                vec3(0.69, 0.79, 1.01),
                vec3(0.12, 0.39, 0.48),
            ),
        };
        let s = geo.salt;
        for p in &mut self.v {
            if p.mat == GRASS {
                continue;
            }
            let [x, y, z] = p.p.to_array();
            let wet = ramp(1.2, -3., y);
            let wash = noise(x + y * 0.28, z - y * 0.14, 5.4, s ^ 0xda7);
            let vein = noise(x + 0.55 * z, y + z * 0.31, 0.86, s ^ 0xa17);
            let mut grit = p.color;
            if p.mat < ROCK {
                let streak = noise(x + 0.35 * z, z * 3.35 + wash, 3.2, s ^ 0x615);
                let deposit = ramp(0.15, 0.92, 0.85 * wash + 0.48 * streak + 0.24 * vein);
                let base = Vec3::ONE.lerp(sand, 0.11 + 0.89 * wet);
                grit *= base * (1. + 0.073 * wash - 0.17 * deposit);
            }
            if p.mat == SAND {
                p.color = grit;
            } else {
                let crust =
                    ramp(0.04, 0.93, wash + 0.45 * vein) * ramp(-42., -9., y) * ramp(2.9, 0., y);
                let stone = p.color * Vec3::ONE.lerp(rock, 0.37 + 0.63 * wet);
                let base = stone.lerp(patch, 0.6 * crust) * (0.97 + 0.12 * vein);
                p.color = if p.mat >= ROCK {
                    base
                } else {
                    grit.lerp(base, p.mat)
                };
            }
        }
    }
    fn xyz(&self, i: u32) -> [Vec3; 3] {
        let ids = self.t[i as usize];
        if i < self.ground_end {
            if let Some(live) = self.edits.get() {
                return ids.map(|v| live.point(self, v));
            }
        } else if self.quarry.first().is_some_and(|b| i >= b.first_face) {
            if let Some(live) = self.edits.get() {
                if let Some(pts) = live.mined(self, i, ids) {
                    return pts;
                }
            }
        }
        ids.map(|v| self.v[v as usize].p)
    }
    fn sample(&self, x: f32, z: f32, limit: u32) -> f32 {
        if self.geo.generator >= 4 && x.abs().max(z.abs()) >= ocean::EDGE {
            return ocean::sample(&self.geo, x, z);
        }
        self.intersection(x, z, 0, limit, 1.)
            .unwrap_or_else(|| ground(&self.geo, x, z))
    }
    fn intersection(&self, x: f32, z: f32, start: u32, limit: u32, sign: f32) -> Option<f32> {
        self.hit(x, z, start, limit, sign).map(|(y, _)| y)
    }
    fn hit(&self, x: f32, z: f32, start: u32, limit: u32, sign: f32) -> Option<(f32, u32)> {
        let mut id = 0;
        let mut top = -1000_f32;
        for &i in &self.bins[bin(z) * N + bin(x)] {
            if i >= limit {
                break;
            }
            if i < start {
                continue;
            }
            let [a, b, c] = self.xyz(i);
            if (a.y * sign).max(b.y * sign).max(c.y * sign) <= top {
                continue;
            }
            let (u, v) = (b - a, c - a);
            let det = u.x * v.z - u.z * v.x;
            if det.abs() < 1e-10 {
                continue;
            }
            let (x, z) = (x - a.x, z - a.z);
            let p = (x * v.z - z * v.x) / det;
            let q = (z * u.x - x * u.z) / det;
            if p >= -0.00002 && q >= -0.00002 && p + q <= 1.00002 {
                let y = sign * (a.y + u.y * p + v.y * q);
                if y > top {
                    id = i;
                    top = y;
                }
            }
        }
        (top > -1000.).then_some((sign * top, id))
    }
    fn push(&mut self, p: Vec3, color: Vec3, mat: f32, ao: f32) {
        self.v.push(Point {
            p,
            color,
            mat,
            ao: ao.clamp(0.14, 1.),
            n: Vec3::ZERO,
        });
    }
    fn face(&mut self, a: u32, b: u32, c: u32) {
        let [u, v, w] = [a, b, c].map(|k| self.v[k as usize].p);
        let n = (v - u).cross(w - u);
        if n.length_squared() < 1e-16 {
            return;
        }
        let unit = n.normalize();
        for k in [a, b, c] {
            self.v[k as usize].n += unit;
        }
        let (lo, hi) = (u.min(v).min(w), u.max(v).max(w));
        let id = self.t.len() as u32;
        self.t.push([a, b, c]);
        for j in bin(lo.z)..=bin(hi.z) {
            for i in bin(lo.x)..=bin(hi.x) {
                self.bins[j * N + i].push(id);
                self.tops[j * N + i] = self.tops[j * N + i].max(hi.y);
            }
        }
    }
    fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.face(a, b, c);
        self.face(a, c, d);
    }
    fn finish(&mut self, base: u32) {
        for v in &mut self.v[base as usize..] {
            v.n = v.n.try_normalize().unwrap_or(Vec3::Y);
        }
    }

    fn shelf_axis(generator: u32) -> Vec<f32> {
        let mut half = vec![0f32];
        let rings = if generator >= 4 {
            [(180, 0.4), (84, 0.75), (121, 1.), (0, 1.)]
        } else if generator >= 3 {
            [(180, 0.4), (84, 0.75), (47, 1.5), (20, 3.)]
        } else {
            [(180, 0.4), (53, 1.), (30, 2.5), (16, 4.)]
        };
        for (n, s) in rings {
            let start = *half.last().unwrap();
            for k in 1..=n {
                half.push(start + s * k as f32);
            }
        }
        let axis: Vec<f32> = half[1..]
            .iter()
            .rev()
            .map(|x| -x)
            .chain(half.iter().copied())
            .collect();
        axis
    }
    fn shelf(&mut self) {
        let axis = Self::shelf_axis(self.geo.generator);
        let n = axis.len() as u32;
        // The wider erosion stencil costs most on fractional samples near
        // the resident shoreline. Survey independent strips in parallel,
        // then assemble in the same row order as the triangle index buffer.
        let geo = &self.geo;
        let sample = |x: f32, z: f32| {
            let (x, z) = if geo.generator >= 4 && x.abs() >= ocean::EDGE {
                (x, z.round())
            } else if geo.generator >= 4 && z.abs() >= ocean::EDGE {
                (x.round(), z)
            } else {
                (x, z)
            };
            vec3(x, ground(geo, x, z), z)
        };
        let workers = if geo.generator >= 5 {
            std::thread::available_parallelism()
                .map_or(1, usize::from)
                .min(6)
        } else {
            1
        };
        let fill = |out: &mut [Point], first: usize| {
            for (j, row) in out.chunks_exact_mut(axis.len()).enumerate() {
                for (pt, &x) in row.iter_mut().zip(&axis) {
                    pt.p = sample(x, axis[first + j])
                }
            }
        };
        let at = self.v.len();
        self.v.resize(
            at + axis.len() * axis.len(),
            Point {
                p: Vec3::ZERO,
                n: Vec3::ZERO,
                color: Vec3::ONE,
                mat: SAND,
                ao: 1.,
            },
        );
        if workers == 1 {
            fill(&mut self.v[at..], 0)
        } else {
            std::thread::scope(|scope| {
                let rows = axis.len().div_ceil(workers * 3);
                let strips: Vec<_> = self.v[at..]
                    .chunks_mut(rows * axis.len())
                    .enumerate()
                    .collect();
                let mut tasks: Vec<Vec<_>> = (0..workers).map(|_| vec![]).collect();
                for (i, out) in strips {
                    tasks[i % workers].push((out, i * rows))
                }
                for task in tasks {
                    let fill = &fill;
                    scope.spawn(move || {
                        for (out, start) in task {
                            fill(out, start)
                        }
                    });
                }
            });
        }
        if geo.generator >= 11 {
            let find = |x: f32| (axis.partition_point(|v| *v < x)).min(axis.len() - 1);
            let sites = super::temples::plans(geo.seed, geo.generator, |q| {
                self.v[at + find(q.z) * axis.len() + find(q.x)].p.y
            });
            for s in &sites {
                for z in find(s.o.z - 63.)..=find(s.o.z + 63.) {
                    for x in find(s.o.x - 63.)..=find(s.o.x + 63.) {
                        let v = &mut self.v[at + z * axis.len() + x];
                        v.p = super::temples::bed(*s, v.p);
                    }
                }
            }
            self.necropolis = sites.into();
        }
        for j in 0..n - 1 {
            for i in 0..n - 1 {
                let a = j * n + i;
                let q = [a, a + n, a + n + 1, a + 1];
                if ocean::turn(&self.geo, q.map(|k| self.v[k as usize].p.y)) {
                    self.quad(a + n, a + n + 1, a + 1, a);
                } else {
                    self.quad(a, a + n, a + n + 1, a + 1);
                }
            }
        }
        self.finish(0);
        for v in &mut self.v {
            let [x, y, z] = v.p.to_array();
            let tone = strata(x, z, 5., self.geo.noise_seed(173));
            let slope = v.n.y + 0.12 * tone;
            let beach = self.geo.generator >= 13 && lagoon::beach(v.p);
            let dry = if beach { 0. } else { ramp(0.8, 2.6, y + tone * 0.55) };
            let rock = if beach { 0. } else { ramp(0.90, 0.64, slope) };
            let sand = vec3(0.92, 0.84, 0.67)
                .lerp(vec3(0.65, 0.68, 0.55), ramp(-1., -16., y) * 0.8)
                * (0.96 + tone * 0.09 + noise(x, z, 1.1, 5) * 0.03);
            let grass = vec3(0.30, 0.45, 0.16).lerp(vec3(0.17, 0.26, 0.08), 0.5 + 0.48 * tone);
            v.color = sand.lerp(grass, dry).lerp(stone(v.p), rock);
            v.mat = if self.geo.generator >= 5 && y < 0. {
                ramp(0.06, 0.87, rock)
            } else if rock > 0.45 {
                ROCK
            } else if dry > 0.4 {
                GRASS
            } else {
                SAND
            };
            let cave = ramp(25., 36., x) * ramp(89., 69., x) * ramp(17., 9., (z - 51.).abs());
            v.ao = 1. - 0.45 * cave * ramp(-10., -30., y) - 0.18 * rock;
        }
        self.horizon_shade(n as usize);
    }

    // Bake diffuse occlusion at the foot of the mountains, in gullies and
    // beneath the lip of the sinkhole. The axis spacing changes offshore,
    // so use measured distances rather than counting grid steps.
    fn horizon_shade(&mut self, n: usize) {
        for row in 16..n - 16 {
            for col in 16..n - 16 {
                let ix = row * n + col;
                let p = self.v[ix].p;
                let mut cover = 0.;
                for offset in [1, n, n - 1, n + 1] {
                    for sign in [false, true] {
                        let mut slope = 0f32;
                        for step in [2, 6, 16] {
                            let d = offset * step;
                            let v = self.v[if sign { ix + d } else { ix - d }].p - p;
                            if v.y > 0. {
                                slope = slope.max(v.y / v.length());
                            }
                        }
                        cover += slope;
                    }
                }
                self.v[ix].ao *= (1. - cover * 0.075).max(0.48);
            }
        }
    }

    // Ambient contact from fallen rocks is stable at every solar position.
    fn ground_contact(&mut self, center: Vec3, radius: Vec3) {
        let area = radius * 1.85;
        for j in bin(center.z - area.z)..=bin(center.z + area.z) {
            for i in bin(center.x - area.x)..=bin(center.x + area.x) {
                for &ix in &self.bins[j * N + i] {
                    if ix >= self.rock_start {
                        break;
                    }
                    for index in self.t[ix as usize] {
                        let v = &mut self.v[index as usize];
                        let r = (v.p - center) / radius;
                        if r.length_squared() < 3.42 {
                            let ao = 0.45 + 0.55 * ramp(0.54, 3.42, r.length_squared());
                            v.ao = v.ao.min(ao);
                        }
                    }
                }
            }
        }
    }

    // Rings along the arch's span. A closed volume spans the sides of the
    // cut, leaving a through passage. Both ends are buried in the shelf.
    fn bridge(&mut self, sea: bool) {
        if sea && self.overlaps_town(vec3(52., 0., 8.), vec3(16.5, 0., 8.)) {
            return;
        }
        let base = self.v.len() as u32;
        let rows = 128;
        let cols = 160;
        for k in 0..=rows {
            let u = (2. * k as f32 / rows as f32 - 1.) * if sea { 16. } else { 17. };
            let (top, bottom) = if sea {
                (
                    13. - 0.041 * u * u - 0.22 * u + 1.8 * (u * 0.62).sin(),
                    6.5 - 0.077 * u * u - 12. * ramp(6., 12., u.abs()),
                )
            } else {
                // A vault over the centreline drops steeply into the
                // supporting shoulders above both submerged rock faces.
                (
                    -7. - 0.005 * u * u,
                    -22.2 - 10.7 * ramp(1.4, 8.7, (u + 0.4).abs()),
                )
            };
            let taper = 1.
                - 0.999
                    * ramp(
                        if sea { 11. } else { 13. },
                        if sea { 16. } else { 17. },
                        u.abs(),
                    );
            for j in 0..cols {
                let a = TAU * j as f32 / cols as f32;
                let (s, c) = a.sin_cos();
                let f = taper / (c.powi(4) + s.powi(4)).sqrt().sqrt();
                let y = 0.5 * (top + bottom + s * f * (top - bottom));
                let y = if sea && !self.geo.legacy() {
                    y + self.geo.arch * (0.8 + 0.68 * s) * (1.4 + 1.3 * (u * 0.41).cos()) * taper
                } else {
                    y
                };
                let p = if sea {
                    vec3(
                        52. + u,
                        y,
                        8. + 1.4 * (u * 0.23).sin() + c * f * (4. - 0.11 * y),
                    )
                } else {
                    let scallop = 1.65 * (u * 0.46).sin() + 0.48 * (u * 1.62).sin();
                    let x = 60. + c * f * (12.7 + 0.95 * (u * 0.68).cos()) + scallop;
                    let dip = ramp(-12., -22., y);
                    vec3(
                        x,
                        y + dip
                            * (1.2 * (x * 0.49 + u * 0.34).sin()
                                + 1.3 * noise(x, u, 3.4, self.geo.noise_seed(503))),
                        51. + u + dip * 0.67 * (x * 0.39).sin(),
                    )
                };
                let rag =
                    1.2 * strata(
                        p.x + p.z * 0.32,
                        p.z + p.y * 0.55,
                        5.,
                        self.geo.noise_seed(987),
                    ) + 0.46 * noise(p.x + p.z, p.y * 2., 2., self.geo.noise_seed(218))
                        + 0.19 * (y * 3. + p.z * 0.32).sin();
                let dir = if sea { vec3(0., s, c) } else { vec3(c, s, 0.) };
                let p = p + dir * rag * taper;
                let color = stone(p).lerp(
                    vec3(0.19, 0.35, 0.11),
                    ramp(0.55, 1., s) * ramp(3., 9., p.y),
                );
                self.push(
                    p,
                    color,
                    if sea { BASALT } else { ROCK },
                    0.46 + 0.51 * ramp(-0.8, 0.7, s),
                );
            }
        }
        for k in 0..rows {
            for j in 0..cols {
                let a = base + k * cols + j;
                let b = base + k * cols + (j + 1) % cols;
                if sea {
                    self.quad(a, a + cols, b + cols, b);
                } else {
                    self.quad(a, b, b + cols, a + cols);
                }
            }
        }
        for k in [0, rows] {
            let a = base + k * cols;
            for j in 1..cols - 1 {
                if (k == 0) == sea {
                    self.face(a, a + j, a + j + 1);
                } else {
                    self.face(a, a + j + 1, a + j);
                }
            }
        }
        self.finish(base);
    }

    // Resample the two steep walls in vertical sections. A height field
    // alone leaves the rock stretched between very few points at this slope.
    // The section overlaps the main mesh along all four submerged margins.
    fn karst(&mut self) {
        self.open_walls.start = self.t.len() as u32;
        let mut rng = Rng::new(0x4b61727374);
        for side in [-1f32, 1.] {
            let base = self.v.len() as u32;
            let (nx, ny) = (148, 112);
            for i in 0..=nx {
                let x = 38. + i as f32 * 0.27;
                let zc = 51. + 1.15 * ((x - 39.) * 0.17).sin() * ramp(42., 80., x);
                // Surface samples from the open middle to the outer shelf.
                let profile: Vec<_> = (0..85)
                    .map(|j| self.sample(x, zc + side * j as f32 * 0.25, self.ground_end))
                    .collect();
                let mut j = 1;
                for row in 0..=ny {
                    let y = -51. + row as f32 * 0.35;
                    while j < 84 && profile[j] < y {
                        j += 1;
                    }
                    let d = (j as f32 - 1.
                        + ((y - profile[j - 1]) / (profile[j] - profile[j - 1]).max(0.01))
                            .clamp(0., 1.))
                        * 0.25;
                    let seam = ramp(38., 42., x)
                        * ramp(77., 72., x)
                        * ramp(-51., -45., y)
                        * ramp(-12., -17., y);
                    let shelf =
                        0.39 * (y * 1.5 + x * 0.22).sin() + 0.19 * (y * 3.87 + x * 0.4).cos();
                    let block = strata(x, y, 3.6, if side > 0. { 343 } else { 997 });
                    let ripple = noise(x, y, 0.72, 726);
                    let scallop = ramp(-32., -26., y) * ramp(-10., -21., y) * ramp(44., 53., x);
                    let lower = ramp(-37., -44., y);
                    let inset = -0.38
                        + seam
                            * (1.06
                                + shelf
                                + 0.72 * block
                                + 0.22 * ripple
                                + 1.45 * scallop
                                + lower);
                    let p = vec3(x, y, zc + side * (d - inset).max(3.85));
                    let tint = stone(p).lerp(vec3(0.24, 0.31, 0.31), 0.38 - 0.25 * block);
                    self.push(p, tint, ROCK, 0.40 + inset * 0.22 + 0.15 * ripple);
                }
            }
            for i in 0..nx {
                for j in 0..ny {
                    let a = base + i * (ny + 1) + j;
                    let b = a + ny + 1;
                    if side < 0. {
                        self.quad(a, b, b + 1, a + 1);
                    } else {
                        self.quad(a, a + 1, b + 1, b);
                    }
                }
            }
            self.finish(base);
        }
        // Irregular piles of fallen ledges around the base of the shaft and
        // the submerged arch. Keep a wide central gap to swim through.
        self.open_walls.end = self.t.len() as u32;
        for i in 0..144 {
            self.geo.place(&mut rng, 0x4b61727374, 1, 1, i);
            let on_rim = i < 48;
            let a = rng.range(0.25, 0.75) * TAU;
            let x = if on_rim { 39. } else { rng.range(42., 77.) };
            let origin = vec3(x, 0., 51.);
            let dir = if on_rim {
                vec3(a.cos(), 0., a.sin())
            } else if rng.chance(0.5) {
                Vec3::Z
            } else {
                -Vec3::Z
            };
            let y = if on_rim {
                rng.range(-46., -15.)
            } else if i % 2 == 0 {
                rng.range(-45., -39.)
            } else {
                rng.range(-31., -24.)
            };
            let (mut lo, mut hi) = (0., 21.);
            for _ in 0..12 {
                let d = (lo + hi) * 0.5;
                let p = origin + dir * d;
                if self.sample(p.x, p.z, self.ground_end) < y {
                    lo = d;
                } else {
                    hi = d;
                }
            }
            if !(4.8..20.).contains(&lo) {
                continue;
            }
            let p = origin + dir * hi + Vec3::Y * y;
            let r = rng.range(0.82, 2.7);
            let radius = vec3(r * 1.3, r * rng.range(0.32, 1.27), r.min(lo - 3.8));
            self.stone(p, radius, &mut rng);
        }
        // Pointed dripstone clusters hang from exact underside intersections.
        for group in 0..27 {
            self.geo.place(&mut rng, 0x64726970, 1, 1, group);
            let (x, z) = (rng.range(48., 72.), rng.range(46., 56.));
            let len = rng.range(1.45, 4.8);
            for k in 0..5 {
                let x = x + rng.sym() * 1.07;
                let z = z + rng.sym() * 0.85;
                if let Some(y) = self.intersection(x, z, self.ground_end, self.rock_start, -1.) {
                    let h = (len * if k == 0 { 1. } else { rng.range(0.23, 0.76) }).min(y + 30.);
                    if h > 0.55 && y < -18. {
                        self.dripstone(vec3(x, y, z), h, &mut rng);
                    }
                }
            }
        }
    }

    fn dripstone(&mut self, root: Vec3, h: f32, rng: &mut Rng) {
        let base = self.v.len() as u32;
        let spread = h * rng.range(0.135, 0.36);
        self.drip_roots
            .push((base, root + Vec3::Y * (0.23 * h), spread * 1.7));
        let skew = rng.sym() * 0.08 * h;
        for i in 0..=11 {
            let t = i as f32 / 11.;
            for j in 0..12 {
                let a = TAU * j as f32 / 12.;
                let lobe = 0.88 + 0.17 * (a * 5. + t * 2.).cos() + rng.sym() * 0.13;
                let radius = spread * lobe * ((1. - t).powi(3) + 0.34 * (1. - t));
                let p = root
                    + vec3(
                        radius * a.cos() + t * skew,
                        h * (0.23 - 1.23 * t),
                        radius * a.sin(),
                    );
                self.push(p, stone(p) * 1.19, ROCK, 0.26 + 0.67 * t);
            }
        }
        for i in 0..11 {
            for j in 0..12 {
                let a = base + i * 12 + j;
                let b = base + i * 12 + (j + 1) % 12;
                self.quad(a, b, b + 12, a + 12);
            }
        }
        self.finish(base);
    }

    fn shingle(&mut self) {
        let mut rng = Rng::new(0x5ea5_4e11);
        for group in 0..85 {
            self.geo.place(&mut rng, 0x5ea5_4e11, 0, 1, group);
            let x = rng.range(-20., 20.);
            let z = rng.range(25., 60.);
            for member in 0..7 {
                self.geo.place(
                    &mut rng,
                    0x706562626c65,
                    (x / 32.).floor() as i32,
                    (z / 32.).floor() as i32,
                    group * 8 + member,
                );
                let x = x + rng.sym() * 1.5;
                let z = z + rng.sym() * 0.7;
                let y = self.sample(x, z, self.ground_end);
                if y > 1.2 {
                    continue;
                }
                let r = rng.range(0.036, 0.21);
                self.stone(
                    vec3(x, y, z),
                    vec3(r, r * rng.range(0.24, 0.63), r * rng.range(0.48, 1.1)),
                    &mut rng,
                );
            }
        }
    }

    fn talus(&mut self) {
        let mut rng = Rng::new(0x496c616e64);
        for i in 0..460 {
            self.geo.place(&mut rng, 0x496c616e64, 0, 0, i);
            let a = rng.f32() * TAU;
            let (x, z, r) = if i < 145 {
                let d = rng.range(0.79, 1.15);
                (a.cos() * 42. * d, a.sin() * 34. * d, rng.range(1.2, 4.4))
            } else {
                let d = rng.range(40., 112.);
                (a.cos() * d, a.sin() * d, rng.range(0.52, 3.5))
            };
            // Locate the actual seeded coast instead of leaving the pilot ring
            // of boulders offshore when the island narrows.
            let (x, z) = if !self.geo.legacy() && i < 145 {
                let mut lo = 0.;
                let mut hi = 70.;
                for _ in 0..10 {
                    let d = (lo + hi) * 0.5;
                    if self.sample(a.cos() * d, a.sin() * d, self.ground_end) > 0. {
                        lo = d;
                    } else {
                        hi = d;
                    }
                }
                let d = (lo + rng.range(-3.4, 4.5)).max(4.);
                (a.cos() * d, a.sin() * d)
            } else {
                (x, z)
            };
            if (x.abs() < 14. && z > 15. && z < 63.)
                || (x > 28. && x < 94. && (z - 51.).abs() < 10.)
                || ((x - 52.).abs() < 7. && (z - 8.).abs() < 21.)
            {
                continue;
            }
            let large = i < 145 && (x > 25. || z < 15.);
            for k in 0..10 {
                self.geo.place(
                    &mut rng,
                    TILE,
                    (x / 32.).floor() as i32,
                    (z / 32.).floor() as i32,
                    i * 16 + k,
                );
                let dir = rng.f32() * TAU;
                let spread = if k == 0 { 0. } else { rng.range(0.55, 2.5) * r };
                let r = if k == 0 {
                    r
                } else if k < 3 {
                    r * rng.range(0.32, 0.67)
                } else {
                    r * rng.range(0.054, 0.25)
                };
                let x = x + spread * dir.cos();
                let z = z + spread * dir.sin();
                let y = self.sample(x, z, self.rock_start);
                if self.geo.generator >= 5
                    && z > -39. - r
                    && z < -11. + r
                    && (x - 8.).abs() < 16. + r
                {
                    // Keep the inlet clear of fallen basalt shoulders.
                    // Smaller stones collect along the outer berm.
                    if r > 0.29 || (-4.0..0.7).contains(&y) {
                        continue;
                    }
                }
                let h = if large {
                    rng.range(0.72, 1.6)
                } else {
                    rng.range(0.34, 0.87)
                };
                let radius = vec3(r, r * h, r * rng.range(0.55, 1.15));
                self.stone(vec3(x, y, z), radius, &mut rng);
            }
        }
    }

    fn stone(&mut self, center: Vec3, radius: Vec3, rng: &mut Rng) {
        if self.geo.generator >= 13 && lagoon::protected(center, radius.max_element() * 1.65 + 0.7) {
            return;
        }
        if self.overlaps_town(center, Vec3::splat(radius.max_element() * 1.65 + 0.7)) {
            return;
        }
        if !self.geo.legacy() {
            let x = center.x;
            let z = center.z;
            let margin = radius.max_element() * 1.65 + 0.6;
            // The old offshore rubble field now overlaps some of the new
            // islands. Inland ledges already have their own trail-aware rock.
            if self.geo.generator >= 10
                && center.y + margin > -8.
                && atoll::islands_for(self.geo.seed, self.geo.generator)
                    .iter()
                    .any(|m| (center - m.o).with_y(0.).length() < m.extent() + margin)
            {
                return;
            }
            let near = |x0: f32, z0: f32, x1: f32, z1: f32| {
                (x - x.clamp(x0, x1)).hypot(z - z.clamp(z0, z1)) < margin
            };
            if self.geo.generator >= 3
                && center.y + margin > -3.6
                && (x.abs() < 31. + margin && (z - 54. - x.abs()).abs() < margin * 1.5 + 1.)
            {
                return;
            }
            if (near(-54., 50., 91., 54.) && center.y + margin > -4.45)
                || (near(-54., 34., -54., 54.) && center.y + margin > -3.4)
                || (near(51., -28., 53., 40.) && center.y + margin > -3.4)
                || (near(31., 58., 31., 58.) && center.y + margin > -4.4)
                || (near(68., -23., 68., -23.) && center.y + margin > -1.2)
                || (near(39., 51., 39., 51.) || near(90., 51., 90., 51.))
                || (near(39., 51., 90., 51.) && (center.y + 34.).abs() < margin)
                || (near(215., 217., 215., 217.))
                || (center.y + margin > -1.2
                    && (near(-76., -65., 72., -64.)
                        || near(-76., -65., -76., 54.)
                        || near(72., -65., 72., 54.)
                        || near(-76., 54., 72., 54.)))
            {
                return;
            }
        }
        let (cols, rows) = if radius.x > 1.8 {
            (23, 13)
        } else if radius.x > 0.70 {
            (14, 8)
        } else {
            (8, 5)
        };
        let phase = rng.f32() * TAU;
        let shade = rng.range(0.75, 1.15);
        let twist = rng.sym() * 0.25;
        let tilt = rng.sym() * 0.35;
        let edge = rng.range(0.51, 0.92);
        let seed = rng.next_u64() as u32;
        // Talus can land on an exposed temple tread or reach through the
        // outer walls. Consume its seed before skipping so neighbours stay put.
        if self
            .necropolis
            .iter()
            .any(|site| site.guard_radius(center, radius.max_element() * 1.65))
        {
            return;
        }
        let base = self.v.len() as u32;
        if radius.x > 0.30 {
            self.ground_contact(center, radius);
        }
        for k in 0..=rows {
            let b = (k as f32 / rows as f32 - 0.5) * TAU * 0.5;
            let y = b.sin().signum() * b.sin().abs().powf(edge);
            let width = b.cos().max(0.).powf(edge);
            for j in 0..cols {
                let a = j as f32 / cols as f32 * TAU;
                let (s, c) = a.sin_cos();
                let rag = 0.82
                    + 0.31 * vnoise3(c * 1.65, y * 2.3, s * 1.65, seed)
                    + 0.085 * (y * 8. + phase + 0.8 * c).sin();
                let (s, c) = (a + phase + twist * y).sin_cos();
                let p = center
                    + radius
                        * vec3(
                            width * rag * c + tilt * y,
                            y + width * c * tilt * 0.24,
                            width * rag * s,
                        );
                self.push(
                    p,
                    stone(p) * shade,
                    if center.y > -1. { BASALT } else { ROCK },
                    0.39 + 0.61 * ramp(-0.1, 0.8, y),
                );
            }
        }
        for k in 0..rows {
            for j in 0..cols {
                let a = base + k * cols + j;
                let b = base + k * cols + (j + 1) % cols;
                self.quad(a, a + cols, b + cols, b);
            }
        }
        self.finish(base);
        if center.y >= -4. && radius.max_element() >= 0.3 && radius.max_element() <= 1.8 {
            self.quarry_block(base, center, radius);
        }
    }
}

fn stone(p: Vec3) -> Vec3 {
    let tint = noise(p.x, p.z, 4.1, 72);
    let grain = noise(p.x + p.z * 0.55, p.y * 2., 1.25, 792);
    let layer = (p.y * 3.75 + p.x * 0.25 + p.z * 0.35 + grain * 0.33 + tint).sin();
    let chalk = vec3(0.57, 0.52, 0.42).lerp(vec3(0.31, 0.345, 0.33), 0.5 + 0.5 * tint);
    let wet = ramp(2.1, 0.3, p.y) * ramp(-2., -0.6, p.y);
    chalk * (0.96 + grain * 0.13 + layer * 0.07 - 0.3 * wet)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clear(from: Vec3, to: Vec3) {
        let n = (from.distance(to) / 0.09).ceil() as usize;
        for j in 0..=n {
            let p = from.lerp(to, j as f32 / n as f32);
            assert!(resolve(p, 0.27).distance(p) < 1e-4, "blocked at {p:?}");
        }
    }

    #[test]
    fn main_swim_routes_are_clear() {
        if active().generator >= 3 {
            for side in [-1., 1.] {
                clear(vec3(0., -3., 54.), vec3(side * 30., -3., 84.));
                clear(vec3(side * 30., -3., 84.), vec3(side * 30., 0., 84.));
            }
        }
        clear(vec3(0., -2.5, 54.), vec3(39., -2.5, 51.));
        clear(vec3(39., -2.5, 51.), vec3(39., -34., 51.));
        clear(vec3(39., -34., 51.), vec3(90., -34., 51.));
        clear(vec3(90., -34., 51.), vec3(90., 0., 51.));
        clear(vec3(52., 0., 38.), vec3(52., 0., -19.));
        clear(vec3(52., -3., 38.), vec3(52., -3., -19.));
        clear(vec3(215., -105., 217.), vec3(215., -120., 217.));
    }

    #[test]
    fn solid_roof_can_be_approached_from_either_side() {
        let mut above = vec3(60., -2., 51.);
        let mut below = vec3(60., -34., 51.);
        for _ in 0..170 {
            above = resolve(above - Vec3::Y * 0.09, 0.27);
            below = resolve(below + Vec3::Y * 0.09, 0.27);
        }
        assert!(above.y > -10. && above.y < -4., "{above:?}");
        assert!(below.y < -20. && below.y > -32., "{below:?}");
        assert!(floor(60., 51.) < -45.);
    }

    #[test]
    fn saved_cameras_can_fit_both_above_and_below_an_overhang() {
        assert!(safe(vec3(60., -2.5, 51.)));
        assert!(safe(vec3(60., -34., 51.)));
        assert!(safe(vec3(52., 0., 8.)));
        assert!(!safe(vec3(60., -15., 51.)));
        assert!(!safe(vec3(0., -4., 0.)));
        assert!(!safe(vec3(0., -4., 1025.)));
        assert!(!safe(vec3(f32::NAN, -1., 3.)));
        for i in 0..=510 {
            let p = vec3(39. + i as f32 * 0.1, -34., 51.);
            assert!(safe(p), "saved view under the cave roof rejected at {p:?}");
        }
    }

    #[test]
    fn map_samples_match_the_rendered_shelf_vertices() {
        let f = field();
        let g = f.geo;
        for sample in f.v.iter().take(559 * 559).step_by(107) {
            let p = sample.p;
            let y = preview(g.seed, g.generator, g.relief, p.x, p.z);
            assert_eq!(p.y.to_bits(), y.to_bits(), "seed {} at {p:?} chart {y}", g.seed);
        }
    }

    #[test]
    fn map_threads_and_travel_order_do_not_move_the_coast() {
        fn samples(seed: u64, version: u32, relief: u32) -> Vec<u32> {
            (-24..=24)
                .flat_map(|x| {
                    (-18..=18).map(move |z| {
                        preview(seed, version, relief, x as f32 * 2., z as f32 * 2.).to_bits()
                    })
                })
                .collect()
        }
        let seeds = [0, 81, 2036, u64::MAX];
        let serial = seeds.map(|s| samples(s, 2, 1));
        std::thread::scope(|scope| {
            for split in 0..4 {
                let expected = &serial;
                scope.spawn(move || {
                    for j in (0..4).rev() {
                        let k = (j + split) % 4;
                        assert_eq!(expected[k], samples(seeds[k], 2, 1));
                    }
                });
            }
        });
        assert_ne!(serial[1], serial[2]);
        assert_ne!(serial[1], samples(seeds[1], 2, 2));
        assert_eq!(samples(0, 1, 1), samples(u64::MAX, 1, 2));
    }
    #[test]
    fn every_plate_has_a_dive_site_and_clear_exits() {
        let mut masks = std::collections::BTreeSet::new();
        for seed in [0, 2036, 81, 405, 1317, 507, 9597, u64::MAX] {
            for relief in 0..=2 {
                let sea = |x: f32, z: f32| preview(seed, 3, relief, x, z);
                assert!(sea(0., 0.) > 0.);
                assert!(sea(39., 51.) < -41.);
                for x in -19..=19 {
                    assert!(sea(x as f32 * 13., 171.) < -50.);
                }
                for side in [-1., 1.] {
                    for i in 0..=120 {
                        let t = i as f32 * 0.25;
                        assert!(
                            sea(side * t, 54. + t) < -3.5,
                            "seed {seed}, relief {relief}"
                        );
                    }
                }
                let mut land = Vec::new();
                for z in -21..=14 {
                    for x in -23..=23 {
                        if sea(x as f32 * 9., z as f32 * 9.) > 0.5 {
                            land.push((x, z));
                        }
                    }
                }
                assert!(
                    land.iter().any(|&(x, z)| x * x + z * z > 110),
                    "empty outer islands for seed {seed}"
                );
                if relief == 1 {
                    assert!(masks.insert(land), "repeated coastline on seed {seed}");
                }
            }
        }
    }
}
