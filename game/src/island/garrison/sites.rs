//! Seeded encounters. The guard addresses survive streaming, discovery and a reload.
//! Restoring treasure never depends on whether the AI happened to be streamed in.
use super::Post;
use crate::island::{
    atoll, clearance, climbing, construction, garrison, temples, terrain, upland, walking, world,
    Camera, Mesh,
};
use crate::util::Rng;
use glam::{vec3, Vec3};
use serde_json::{json, Value};
use std::{cell::RefCell, collections::BTreeSet};
const Y: Vec3 = Vec3::Y;
#[derive(Clone, Copy)]
struct Prop {
    n: usize,
    p: Vec3,
    face: Vec3,
    size: Vec3,
    solid: f32,
}
#[derive(Clone)]
pub(in crate::island) struct Camp {
    pub group: u64,
    pub twin: Option<u64>,
    pub name: &'static str,
    pub class: usize,
    pub p: Vec3,
    pub face: Vec3,
    pub roster: Vec<Post>,
    pub cache: Vec3,
    props: Vec<Prop>,
    pub approach: Vec3,
}
#[derive(Default)]
struct State {
    seed: Option<world::Spec>,
    camps: Vec<Camp>,
    towns: Towns,
    market:usize,
    opened: BTreeSet<u64>,
    unsealed:BTreeSet<u64>,
    blade: bool,
    ward: bool,
    next: usize,
}
thread_local! {static STATE:RefCell<State>=RefCell::new(State::default());}
include!("frontiers.rs");
const TITLE: [&str; 18] = [
    "Saltwind camp",
    "Sunken grove",
    "Wolf ridge",
    "Cinder quarry",
    "Gate of the dead",
    "Choir of ashes",
    "Tuskgate village","Moor patrol","Night watch","The ossuary","Bell tower","Dragon’s roost","Hollow chapel","Drowned camp","Red keep","Rime spire","Razorback pen","The broken cart",
];
fn spawn(id: u64, k: usize, n: usize, p: Vec3) -> Post {
    Post {
        style:0,
        id: 0x39b1_0000_0000_0000 | (world::mix(id ^ n as u64) & 0xffff_ffff_ffff),
        group: id,
        p,
        kind: k,
    }
}
fn flat(p: Vec3) -> Vec3 {
    p.with_y(0.)
}
fn random_angle(r: &mut Rng) -> Vec3 {
    let a = r.f32() * std::f32::consts::TAU;
    vec3(a.sin(), 0., a.cos())
}
// The road survey runs before the vegetation upload. Do not consult a
// worker's local copies of the settlement, player structures or flora
// while deciding which clearings and approaches to reserve.
fn camp_room(eye: Vec3) -> bool {
    if world::active().generator < 12 {
        return walking::room(eye);
    }
    terrain::safe(eye) && [0.52, 1.1].iter().all(|&drop| {
        let q = eye - Y * drop;
        terrain::resolve(q, 0.23).distance_squared(q) < 1e-6
    })
}
fn camp_clear(p: Vec3, r: f32) -> bool {
    world::active().generator >= 12 || clearance::swimmable(p, r)
}
fn ground(p: Vec3) -> Option<Vec3> {
    let y = terrain::height(p.x, p.z);
    if !(0.28..90.).contains(&y) || temples::reserved(p.with_y(y)) {
        return None;
    }
    let p = p.with_y(terrain::rock_top(p.x, p.z));
    if p.y > y + 0.35 || !p.is_finite() {
        return None;
    }
    for d in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
        let q = p + d * 0.74;
        if (p.y - terrain::rock_top(q.x, q.z)).abs() > 0.49 {
            return None;
        }
    }
    if !camp_clear(p + Y * 0.85, 0.54) || !terrain::safe(p + Y * 0.85) {
        return None;
    }
    Some(p)
}
fn accessible(a: Vec3, b: Vec3) -> bool {
    let mut y = a.y;
    let steps = (a.distance(b) / 0.57).ceil() as i32;
    for i in 1..=steps {
        let q = a.lerp(b, i as f32 / steps as f32);
        let h = terrain::rock_top(q.x, q.z);
        if (h - y).abs() > 0.54 || h < 0.22 || !camp_clear(q.with_y(h + 0.85), 0.35) {
            return false;
        }
        y = h;
    }
    true
}
fn floor_art(n: usize, p: Vec3, face: Vec3, w: f32, h: f32, d: f32, solid: f32) -> Prop {
    Prop {
        n,
        p,
        face,
        size: vec3(w, h, d),
        solid,
    }
}
fn wild(m: atoll::Island, class: usize, existing: &[Camp], reserved: &impl Fn(Vec3) -> bool) -> Option<Camp> {
    let group = world::key(m.seed, 0x69736c655f666f72, m.id as i32, class as i32, 0);
    let mut rng = Rng::new(group);
    let anchor = upland::anchor(m, [1, 0, 3, 2,0,0,1,0,3,0,2][class]);
    let mut candidates = vec![];
    // Sample the biome before spending collision queries on a clearing.
    for i in 0..640 {
        let q = if class != 0 && i < 360 {
            anchor + random_angle(&mut rng) * rng.range(0., 27.)
        } else {
            m.o + random_angle(&mut rng) * rng.range(4., 78.)
        };
        if flat(q).abs().max_element() > 247.
            || existing.iter().any(|s| flat(s.p - q).length() < 22.)
        {
            continue;
        }
        let h = terrain::height(q.x, q.z);
        if h < 0.33 || class == 0 && h > 2.05 || class != 0 && h < 1.3 {
            continue;
        }
        let (u, v) = m.local(q);
        let z = upland::zone(m, u, v);
        use upland::Biome::*;
        let score = match class {
            6 if matches!(z.biome,Plains|Forest) => 2.+if matches!(z.kind,upland::Kind::Savanna|upland::Kind::Grassland|upland::Kind::OrchidWood){2.}else{0.},
            7 if matches!(z.biome,Plains|Forest) => 1.+if matches!(z.kind,upland::Kind::FernGully|upland::Kind::CloudForest){2.}else{0.},
            8 if matches!(z.biome,Mountain|Karst|Forest)=>1.+if matches!(z.kind,upland::Kind::PineRidge|upland::Kind::Crags){2.}else{0.},
            10 if matches!(z.biome,Mountain|Karst|Plains)=>1.+h*0.1,
            6..=10=>continue,
            0 => {
                if h < 1.6 || z.biome == Coast {
                    3. - (h - 0.95).abs()
                } else {
                    continue;
                }
            }
            1 => {
                let tree = upland::sample(m, u, v).forest;
                if z.biome == Forest || tree > 0.38 {
                    3. * tree
                } else {
                    continue;
                }
            }
            2 => {
                if matches!(z.biome, Mountain | Karst) || h > 5. {
                    3. - (h - 8.).abs() * 0.10
                } else {
                    continue;
                }
            }
            _ => {
                if matches!(z.biome, Karst | Mountain) || h > 7. {
                    h * 0.14
                        + if z.kind == upland::Kind::Crags {
                            2.
                        } else {
                            0.
                        }
                } else {
                    continue;
                }
            }
        };
        candidates.push((score + rng.f32() * 1.2, q));
    }
    candidates.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    for (_, q) in candidates.into_iter().take(70) {
        if reserved(q) {continue}
        let Some(p) = ground(q) else { continue };
        let mut slots = vec![];
        let town=matches!(class,6|10);
        for _ in 0..if town{150}else{65} {
            let candidate = p + random_angle(&mut rng) * rng.range(if town{2.92}else{2.1}, if town{8.4}else{6.4});
            if slots.iter().any(|&a| flat(a - candidate).length() < (if town{3.68}else{2.3})) {
                continue;
            }
            if let Some(t) = ground(candidate) {
                if (t.y - p.y).abs() < 1.65 && accessible(p, t) {
                    slots.push(t)
                }
            }
            if slots.len() >= 9 {
                break;
            }
        }
        if slots.len() < (if town {8}else{5}) {
            continue;
        }
        let face = flat(slots[0] - p).normalize();
        slots.sort_by(|a, b| a.dot(face).total_cmp(&b.dot(face)));
        let approach = slots.pop().unwrap();
        let members: &[usize] = match class {
            0 => &[0, 1, 0, 1],
            1 => &[2, 3, 2],
            2 => &[7, 7, 7, 3],
            _ => &[6, 1, 6],
        };
        let members:&[usize]=match class{6=>&[0,0,5,0],7=>&[2,2,7],8=>&[4,5,7],10=>&[4,4,5],_=>members};
        let n = members.len().min(slots.len() - 1);
        let mut roster = vec![];
        for (i, &k) in members.iter().take(n).enumerate() {
            let spot = slots.pop().unwrap();
            let mut post=spawn(group,k,i,spot);
            post.style=match (class,k,i){(6,0,_)=>1,(6,5,_)=>2,(8|10,4,_)=>3,(8|10,5,_)=>4,(_,7,0)|(7,7,_)=>5,(7,2,_)=>6,(8,7,_)=>7,_=>0};
            roster.push(post);
        }
        let mut props = vec![];
        // The heavy silhouette sits behind the defenders. Signs, fire and
        // offerings grow around it only where another flat pocket exists.
        for (i, s) in slots.into_iter().enumerate() {
            if class>=6 {
                let (a,w,h,d,r)=match (class,i){
                    (6,0)=>(15,3.85,3.9,3.7,1.47),(6,1)=>(16,2.45,5.8,2.45,1.04),(6,2)=>(14,3.12,2.9,3.,1.28),(6,3)=>(17,2.84,2.65,2.91,1.15),
                    (10,0)=>(26,3.85,6.1,3.7,1.37),(10,1|2)=>(25,3.,2.6,1.,0.84),
                    (7,0)=>(7,2.61,1.86,1.65,0.62),(7,_)=>(9,1.22,0.77,0.82,0.39),
                    (8,0)=>(22,1.86,4.35,1.53,0.68),(_,_)=> (24,0.96,2.2,0.90,0.23)};
                props.push(floor_art(15+a,s-Y*0.19,face,w,h,d,r));
            } else if i == 0 {
                props.push(match class {
                    0 => floor_art(0, s - Y * 0.13, face, 3.13, 1.9, 2.76, 1.1),
                    1 => floor_art(13, s - Y * 0.21, face, 2.04, 2.56, 2., 0.8),
                    2 => floor_art(6, s - Y * 0.31, face, 2.21, 3.88, 2.1, 0.72),
                    _ => floor_art(11, s - Y * 0.2, face, 3.08, 2.55, 2.01, 0.98),
                });
            } else {
                props.push(match (class, i) {
                    (0, 1) => floor_art(3, s - Y * 0.04, face, 1.5, 0.47, 1.5, 0.),
                    (0, 2) => floor_art(14, s - Y * 0.09, face, 1.25, 1.49, 1.73, 0.28),
                    (0, _) => floor_art(2, s - Y * 0.02, face, 0.95, 0.56, 0.51, 0.),
                    (1, _) => floor_art(4, s - Y * 0.17, face, 1.54, 2.85, 0.92, 0.35),
                    (2, _) => floor_art(5, s - Y * 0.02, face, 0.41, 0.47, 0.51, 0.),
                    _ => floor_art(10, s - Y * 0.17, face, 1.26, 2.31, 1.48, 0.39),
                })
            }
        }
        if class == 0 {
            let o = props[0].p;
            props.push(floor_art(1, o + Y * 1.69, face, 1., 1.41, 0.15, 0.));
        }
        return Some(Camp {
            group,twin:None,
            name: TITLE[class],
            class,
            p,
            face,
            roster,
            cache: p,
            props,
            approach,
        });
    }
    None
}
fn crypt(s: temples::Site, inner: bool) -> Camp {
    let class = if inner { 5 } else { 4 };
    let group = world::key(s.salt, 0x63686f6972, class as i32, 0, 0);
    let face = s.front;
    // Use the actual choir floor. Its height, hand and distance from the
    // bridge differ per sanctuary. The far bridge wall is solid masonry.
    let plan = s.plan();
    let (z, h) = if inner { (plan.choir, plan.throne) } else { (8., 0.) };
    let p = s.at(0., h, z);
    let cache = if inner {
        climbing::treasure(s)
    } else {
        s.at(3.6, 0., 9.)
    };
    let approach = s.at(0., h, if inner { z + 2.83 } else { 15.4 });
    let formation = if inner {
        [(-1.58, 0.76, 4), (1.61, 0.94, 4), (0., -0.96, 5)]
    } else {
        [(-1.86, 1., 4), (1.61, 1.41, 4), (0., -1.12, 5)]
    };
    let roster = formation
        .into_iter()
        .enumerate()
        .map(|(i, (x, d, k))| spawn(group, k, i, s.at(x, h, z + d)))
        .collect();
    let mut props = vec![];
    for sign in [-1., 1.] {
        let b = if inner { s.at(sign * 2.91, h - 0.02, z + 2.32) }
            else { s.at(sign * 3.64, -0.06, z + 2.85) };
        props.push(floor_art(8, b, face, 1.02, 2.69, 0.67, 0.22));
        if inner {
            if sign != plan.hand {
                props.push(floor_art(7, s.at(4.22 * sign, h - 0.04, z + 0.31), face,
                    1.72, 1.34, 1.25, 0.50))
            }
        } else {
            props.push(floor_art(
                12,
                s.at(5.64 * sign, -0.18, 14.4),
                face,
                1.12,
                2.67,
                1.21,
                0.42,
            ))
        }
    }
    Camp {
        group,twin:None,
        name: TITLE[class],
        class,
        p,
        face,
        roster,
        cache,
        props,
        approach,
    }
}
fn generate(spec: world::Spec, reserved: &impl Fn(Vec3) -> bool) -> Vec<Camp> {
    let mut camps = vec![];
    if spec.generator < 10 {
        return camps;
    }
    for &s in terrain::sites().iter() {
        camps.push(crypt(s, false));
        camps.push(crypt(s, true));
        chambers(s,&mut camps);
    }
    for m in atoll::islands(spec.seed) {
        for k in [0, 1, 2 + (m.id + spec.seed as usize) % 2] {
            if let Some(f) = wild(m, k, &camps, reserved) {
                camps.push(f);
            }
        }
    }
    for m in atoll::islands(spec.seed) {
        for k in [6,7,8,10] {if let Some(f)=wild(m,k,&camps,reserved){camps.push(f)}}
    }
    frontiers(&mut camps,spec,reserved);
    camps.sort_by_key(|a| a.class);
    camps
}
fn each<T>(f: impl FnOnce(&[Camp]) -> T) -> T {
    let key = world::active();
    STATE.with_borrow_mut(|a| {
        if a.seed != Some(key) {
            a.camps = if key.generator >= 12 {
                survey(|plan| plan.camps.clone())
            } else {
                generate(key, &street)
            };
            a.towns = villages(key,&a.camps);
            a.seed = Some(key);
        }
        f(&a.camps)
    })
}
pub(in crate::island) fn nearby(c: Camera) -> Vec<Post> {
    each(|forts| {
        forts
            .iter()
            .filter(|s| active(s.class,c.sky.hour) && s.p.distance_squared(c.eye) < 55. * 55.)
            .flat_map(|s| s.roster.iter().copied())
            .filter(|p| !construction::protects(p.p, 0.48))
            .collect()
    })
}
pub(in crate::island) fn all() -> Vec<Camp> {
    each(|a| a.to_vec())
}
pub(in crate::island) fn markers(mut f: impl FnMut(Vec3, bool)) {
    each(|_| ());
    STATE.with_borrow(|a| {
        for s in &a.camps {
            f(s.p, a.opened.contains(&s.group))
        }
    })
}
pub(in crate::island) fn load(v: &Value) {
    let mut a = State::default();
    if v["world"].as_u64() == Some(world::active().seed) {
        if let Some(t) = v["opened"].as_array() {
            a.opened
                .extend(t.iter().filter_map(|e| e.as_u64()).take(256));
        }
        if let Some(t)=v["unsealed"].as_array(){
            a.unsealed.extend(t.iter().filter_map(|e|e.as_u64()).take(256));
        }
        a.ward = v["ward"]==true;
        a.blade = v["blade"].as_bool().unwrap_or(false);
    }
    STATE.set(a);
}
pub(in crate::island) fn save() -> Value {
    STATE.with_borrow(|a| json!({"world":world::active().seed,"opened":a.opened,"unsealed":a.unsealed,"blade":a.blade,"ward":a.ward}))
}
pub(in crate::island) fn ward()->bool {STATE.with_borrow(|a|a.ward)}
pub(in crate::island) fn relic_active() -> bool {
    STATE.with_borrow(|a| a.blade)
}
pub(in crate::island) fn visit(mut c: Camera, feet: Vec3, look: Vec3) -> Camera {
    c.motion = Default::default();
    c.motion.foot = true;
    c.float = false;
    let eye = feet + Y * walking::EYE;
    c.look(eye, look);
    c.eye = eye;
    c.float = false;
    c.motion.foot = true;
    c.fov = 70.;
    c
}
pub(in crate::island) fn tour(c: Camera) -> Option<(Camera, &'static str)> {
    let mut options = vec![];
    for k in 0..TITLE.len() {
        if !active(k,c.sky.hour){continue;}
        if let Some(f) = each(|a| {
            a.iter().filter(|s| s.class == k).find_map(|s| {
                let v = visit(c, s.approach, s.roster[0].p + Y * 0.88);
                walking::valid(v).then_some((v, s.name))
            })
        }) {
            options.push(f)
        }
    }
    for &s in terrain::sites().iter() {
        let v = visit(c, climbing::approach(s), climbing::treasure(s) + Y * 0.1);
        if walking::valid(v) {
            options.push((v, "Upper vault"));
            break;
        }
    }
    let next=STATE.with_borrow(|a|a.next);
    if next==options.len() {
        if let Some(v)=crate::island::spider::cave_visit(c) {
            STATE.with_borrow_mut(|a|a.next=0);
            return Some((v,"Venomfang brood"));
        }
    }
    if options.is_empty() {
        return None;
    }
    STATE.with_borrow_mut(|a| {
        let i = a.next % options.len();
        a.next = i + 1;
        Some(options[i])
    })
}

fn cache_at(c: Camera) -> Option<(u64, usize)> {
    each(|a| {
        a.iter().find_map(|s| {
            let d = s.cache + Y * 0.49 - c.eye;
            (d.length_squared() < 2.56 * 2.56
                && d.normalize_or_zero().dot(c.dir()) > 0.42
                && crate::island::foragers::visible(c.eye, s.cache + Y * 0.56))
            .then_some((s.group, s.class))
        })
    })
}
pub(super) fn unseal(group:u64)->bool{
    STATE.with_borrow_mut(|a|a.unsealed.insert(group))
}
fn unlocked(group:u64)->bool{
    STATE.with_borrow(|a|a.unsealed.contains(&group))||garrison::cleared(group)
}
fn opened(group: u64) -> bool {
    STATE.with_borrow(|s| s.opened.contains(&group))
}
fn status(group: u64, class: usize, hour:f32) -> String {
    if !active(class,hour)&&!unlocked(group){return if class==7{"Patrol returns at dawn"}else{"Watch returns at dusk"}.into();}
    if opened(group) {
        return "Chest emptied".into();
    }
    if !unlocked(group) {
        return format!(
            "Sealed   /   {} guards at {}",
            garrison::alive(group),
            TITLE[class]
        );
    }
    if class==11{"Take the Storm heart".into()}else if class == 5 && !relic_active() {
        "Take the tideglass edge".into()
    } else {
        "Open stronghold chest".into()
    }
}
pub(in crate::island) fn hint(c: Camera) -> Option<String> {
    cache_at(c)
        .filter(|(g, _)| !opened(*g))
        .map(|(g, k)| status(g, k,c.sky.hour))
}
pub(in crate::island) fn open(c: Camera) -> Option<(String, u32)> {
    let (g, k) = cache_at(c)?;
    if opened(g) {
        return None;
    }
    if !unlocked(g) {
        return Some((status(g, k,c.sky.hour), 0));
    }
    STATE.with_borrow_mut(|a| {
        if !a.opened.insert(g) {
            return None;
        }
        if k==11{return Some(("Storm heart   /   Stormglass unlocked at forge".into(),u32::MAX))}
        let n = 2 + k.min(5) as u32;
        let msg = if k == 5 && !a.blade {
            a.blade = true;
            "Tideglass edge   /   +1 against guards   /   7 coins".to_owned()
        } else {
            if let Some(twin)=a.camps.iter().find(|s|s.group==g).and_then(|s|s.twin){
                if a.opened.contains(&twin) {
                    a.ward=true;
                    format!("Ash ward   /   -25% projectile damage   /   +{n} coins")
                }else{format!("Half seal   /   Search the opposite gallery   /   +{n} coins")}
            }else{format!("{}   /   +{n} coins", TITLE[k])}
        };
        Some((msg, n))
    })
}
pub(in crate::island) fn local(c: Camera) -> Option<(&'static str, usize, bool)> {
    let (name, group) = each(|a| {
        a.iter()
            .filter(|s| active(s.class,c.sky.hour)&&s.p.distance(c.eye) < 14.)
            .min_by(|s, t| {
                s.p.distance_squared(c.eye)
                    .total_cmp(&t.p.distance_squared(c.eye))
            })
            .map(|s| (s.name, s.group))
    })?;
    Some((name, garrison::alive(group), opened(group)))
}
pub(super) fn blocked(p: Vec3, radius: f32) -> bool {
    STATE.with_borrow(|a| {
        a.towns.blocks(p, radius) || a.camps.iter().any(|s| {
            if (p.y - s.cache.y).abs() < 1.1
                && flat(s.cache - p).length_squared() < (0.45 + radius).powi(2)
            {
                return true;
            }
            s.p.distance_squared(p) < 13. * 13.
                && s.props.iter().any(|o| {
                    o.solid > 0.
                        && p.y <= o.p.y + o.size.y + 0.2
                        && p.y + 1.4 >= o.p.y
                        && flat(o.p - p).length_squared() < (o.solid + radius).powi(2)
                })
        })
    })
}
pub(in crate::island) fn bump(c: &mut Camera, old: Vec3) {
    if !c.motion.foot {
        return;
    }
    STATE.with_borrow(|a|a.towns.bump(c,old));
    each(|a| {
        for s in a {
            if s.p.distance_squared(c.eye) > 13. * 13. {
                continue;
            }
            for obj in &s.props {
                if obj.solid == 0. || c.eye.y < obj.p.y || c.eye.y > obj.p.y + obj.size.y + 1.42 {
                    continue;
                }
                let q = flat(c.eye - obj.p);
                if q.length_squared() < (obj.solid + 0.21).powi(2)
                    && q.length_squared() < flat(old - obj.p).length_squared()
                {
                    c.eye.x = old.x;
                    c.eye.z = old.z;
                }
            }
        }
    });
}
pub(in crate::island) fn resident_model(m:&mut Mesh,id:usize,p:Vec3,face:Vec3,size:Vec3,far:bool,t:f32){model(m,floor_art(id,p,face,size.x,size.y,size.z,0.),far,t,false)}
fn model(m: &mut Mesh, o: Prop, far: bool, t: f32, empty: bool) {
    type Raw = (Vec<[f32; 9]>, Vec<u16>);
    static MODELS: std::sync::OnceLock<Vec<Raw>> = std::sync::OnceLock::new();
    let models = MODELS.get_or_init(|| {
        let all=[&crate::artwork::bytes(34)[..],&crate::artwork::bytes(35)[..],&crate::artwork::bytes(36)[..]].concat();
        let mut src = &all[..];
        let mut v = Vec::new();
        while !src.is_empty() {
            let n = u32::from_le_bytes(src[..4].try_into().unwrap()) as usize;
            let m = u32::from_le_bytes(src[4..8].try_into().unwrap()) as usize;
            let xyz = src[8..8 + n * 36]
                .chunks_exact(36)
                .map(bytemuck::pod_read_unaligned::<[f32; 9]>)
                .collect();
            src = &src[8 + n * 36..];
            let indices = src[..m * 2]
                .chunks_exact(2)
                .map(bytemuck::pod_read_unaligned::<u16>)
                .collect();
            src = &src[m * 2..];
            v.push((xyz, indices));
        }
        v
    });
    let (vs, ix) = &models[o.n * 2 + far as usize];
    let start = m.vtx.len() as u32;
    let side = Y.cross(o.face);
    let orient = |v: Vec3| side * v.x + Y * v.y + o.face * v.z;
    for &[x, y, z, a, b, d, u, v, w] in vs {
        let mut p = vec3(x, y, z) * o.size;
        let mut n = (vec3(a, b, d) / o.size).normalize_or(Y);
        let mut color = vec3(u, v, w);
        if o.n == 1 {
            p.z += 0.16 * (t * 2.7 + x * 4. + y * 2.1).sin() * (1. - y);
        } else if o.n == 9 && empty {
            color *= 0.43;
            if y > 0.52 {
                let hinge = vec3(0., 0.52, -0.46) * o.size;
                let rot = glam::Mat3::from_rotation_x(-1.1);
                p = hinge + rot * (p - hinge);
                n = rot * n;
            }
        }
        m.v(
            o.p + orient(p),
            orient(n),
            color * 1.14 + Vec3::splat(0.009),
            20.25,
            1.,
        );
    }
    m.idx.extend(ix.iter().map(|&i| start + i as u32));
}
fn glint(m: &mut Mesh, p: Vec3, t: f32, r: f32, col: Vec3) {
    let first = m.vtx.len() as u32;
    for tip in [1., -1.] {
        m.v(p + Y * r * tip * 2.4, Y * tip, col, 110., 1.);
    }
    for i in 0..4 {
        let a = t + i as f32 * std::f32::consts::FRAC_PI_2;
        let q = vec3(a.cos(), 0., a.sin());
        m.v(p + q * r, q, col * 0.65, 110., 1.);
    }
    for i in 0..4 {
        let a = first + 2 + i;
        let b = first + 2 + (i + 1) % 4;
        m.tri(first, b, a);
        m.tri(first + 1, a, b);
    }
}
pub(in crate::island) fn draw(m: &mut Mesh, c: Camera) {
    each(|_| ());
    STATE.with_borrow(|a| {
        a.towns.draw(m,c);
        if world::active().generator>=12 {crate::island::borough::residents(m,c);}
        for s in &a.camps {
            if s.cache.distance_squared(c.eye) < 32. * 32. {
                let empty = a.opened.contains(&s.group);
                let chest = floor_art(9, s.cache, s.face, 1.19, 0.93, 0.88, 0.);
                model(
                    m,
                    chest,
                    c.eye.distance_squared(s.cache) > 9. * 9.,
                    c.t,
                    empty,
                );
                if !empty {
                    let col = if a.unsealed.contains(&s.group)||garrison::cleared(s.group) {
                        vec3(0.35, 2.15, 1.77)
                    } else {
                        vec3(2.15, 0.44, 0.12)
                    };
                    let p = s.cache + Y * (1.22 + 0.055 * (c.t * 3.).sin());
                    glint(m, p, c.t, 0.078, col);
                    for j in 0..4 {
                        let t = c.t * 1.9 + j as f32 * 1.57;
                        glint(
                            m,
                            p + vec3(t.cos() * 0.206, 0.056 * (t * 2.).sin(), t.sin() * 0.206),
                            t,
                            0.014,
                            col * 0.92,
                        );
                    }
                }
            }
            if s.p.distance_squared(c.eye) > 52. * 52. {
                continue;
            }
            for &o in &s.props {
                if (o.p - c.eye).dot(c.dir()) < -6. {
                    continue;
                }
                model(m, o, o.p.distance_squared(c.eye) > 10. * 10., c.t, false);
                if matches!(o.n, 3 | 4 | 8 | 10 | 11) {
                    let col = if o.n == 8 {
                        vec3(0.54, 1.93, 2.66)
                    } else {
                        vec3(2.76, 0.68, 0.17)
                    };
                    for j in 0..8 {
                        let v = j as f32;
                        let u = (v * 0.31 + c.t * 0.8).fract();
                        let a = v * 1.93 + c.t;
                        let tip = o.p + Y * o.size.y * 0.89;
                        let p = tip + vec3(a.cos() * 0.15, u * 0.61, a.sin() * 0.15);
                        glint(
                            m,
                            p,
                            a,
                            (1. - u) * if o.n == 3 { 0.105 } else { 0.038 },
                            col,
                        );
                    }
                }
            }
        }
    })
}

include!("settlers.rs");
