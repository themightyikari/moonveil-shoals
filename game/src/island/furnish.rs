//! The same pieces are used by hand placement and by saved structures.
//! Positions are bottom centres. A rotation of zero faces +Z.
use super::{borough, construction, harbor::Site, interiors, joinery, terrain, world, Camera, Mesh};
use glam::{vec3, Vec3};
use serde_json::{json, Value};
use std::sync::{RwLock, RwLockReadGuard};

pub(super) const FIRST: usize = 344;
pub(super) const BUILD: usize = 424;
pub(super) const LADDER: usize = BUILD + 10 * joinery::TABS.len();
pub(super) const BREW: usize = LADDER + 1;
pub(super) const ENCHANT: usize = BREW + 1;
pub(super) const LAPIDARY: usize = ENCHANT + 1;
pub(super) const ARMOUR_STAND: usize = LAPIDARY + 1;
pub(super) const END: usize = ARMOUR_STAND + 1;

// The open well is one bay deep. Keep the last tread flush with the upper
// deck and leave a flat strip at the foot for entering from the side.
pub(super) const TREADS: usize = 16;
pub(super) const RISE: f32 = 2.66 / TREADS as f32;
pub(super) const RUN: f32 = 0.16;
pub(super) const HALF_FLIGHT: f32 = RUN * TREADS as f32 * 0.5;
pub(super) const FIRST_TREAD: f32 = HALF_FLIGHT - RUN * 0.5;
pub(super) fn stair_height(z: f32) -> f32 {
    RISE + (FIRST_TREAD - z) * (RISE / RUN)
}
const LIMIT: usize = 2048;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Prop,
    Furniture,
    Sign,
    Wall,
    Door,
    Arch,
    Beam,
    Floor,
    Roof,
    Column,
}
use Mode::*;
#[derive(Clone, Copy, Debug)]
pub(super) struct Spec {
    pub name: &'static str,
    pub dims: Vec3,
    pub cost: [u32; 4],
    pub mode: Mode,
    pub top: f32,
    pub help: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Item {
    pub s: Site,
    pub text: String,
    pub open: bool,
}
pub(super) fn spec(k: usize) -> Spec {
    if k == BREW {
        Spec{name:"Brew house",dims:vec3(0.98,1.58,0.60),cost:[5,4,0,0],mode:Furniture,top:0.,help:"Ferment grain or honey and infuse diving potions. Use a sheltered floor."}
    } else if k==ENCHANT {
        Spec{name:"Enchanting table",dims:vec3(0.96,1.50,0.5),cost:[4,5,0,1],mode:Furniture,top:0.,help:"Bind an inscription with mead and fish bones. Upgrade with rare finds."}
    } else if k==LAPIDARY {
        Spec{name:"Lapidary bench",dims:vec3(1.,1.42,0.48),cost:[4,4,0,0],mode:Furniture,top:0.89,help:"Cut gems, open sockets in your equipment and set or recover a stone."}
    } else if k == ARMOUR_STAND {
        Spec{name:"Armour stand",dims:vec3(0.53,1.94,0.34),cost:[4,0,0,2],mode:Furniture,top:0.,help:"Face the stand into the room and leave space in front."}
    } else if k == LADDER {
        Spec{name:"Gallery stairs",dims:vec3(0.56,2.66,HALF_FLIGHT),cost:[4,0,0,1],mode:Furniture,top:0.,help:"Aim at the lower bay. Rotate so the high end meets the upper deck. Leave that bay open above."}
    } else if k < BUILD {
        interiors::spec(k)
    } else {
        joinery::spec(k)
    }
}
pub(super) fn draw(m: &mut Mesh, item: &Item) {
    let first = m.vtx.len();
    if item.s.k >= BREW {
        interiors::station(m,item.s)
    } else if item.s.k == LADDER {
        joinery::gallery_ladder(m, item.s)
    } else if item.s.k < BUILD {
        interiors::draw(m, item.s, &item.text)
    } else {
        joinery::draw(m, item.s, item.open)
    }
    for v in &mut m.vtx[first..] {
        if v.mat == 4.25 {
            v.motion[0] = match v.motion[0] {
                22. => 36.,
                18. => 37.,
                20. => 38.,
                other => other,
            };
        }
    }
}
pub(super) fn scene(m: &mut Mesh) {
    for i in read().iter() {
        draw(m, i);
    }
}
static ITEMS: RwLock<Vec<Item>> = RwLock::new(Vec::new());
fn read() -> RwLockReadGuard<'static, Vec<Item>> {
    ITEMS.read().unwrap_or_else(|e| e.into_inner())
}
fn write() -> std::sync::RwLockWriteGuard<'static, Vec<Item>> {
    ITEMS.write().unwrap_or_else(|e| e.into_inner())
}
pub(super) fn all() -> Vec<Item> {
    read().clone()
}

fn valid(i: &Item) -> bool {
    let s = i.s;
    (FIRST..END).contains(&s.k)
        && s.rot < 4
        && s.p.is_finite()
        && s.p.x.abs().max(s.p.z.abs()) + spec(s.k).dims.max_element() < world::bound()
        && (-3.0..128.0).contains(&s.p.y)
        && (!i.open || spec(s.k).mode == Door)
        && i.text.len() <= 16
        && i.text.bytes().all(|b| (32..127).contains(&b))
}
pub(super) fn save() -> Value {
    Value::Array(
        read()
            .iter()
            .map(|i| json!([i.s.k, i.s.p.to_array(), i.s.rot, i.text, i.open]))
            .collect(),
    )
}
pub(super) fn load(v: &Value) {
    let mut items = Vec::new();
    for row in v.as_array().into_iter().flatten().take(LIMIT) {
        if let Ok((k, p, rot, text, open)) =
            serde_json::from_value::<(usize, [f32; 3], u8, String, bool)>(row.clone())
        {
            let i = Item {
                s: Site {
                    k,
                    p: p.into(),
                    rot,
                },
                text,
                open,
            };
            if valid(&i) {
                items.push(i)
            }
        }
    }
    *write() = items;
}
pub(super) fn extent(s: Site) -> Vec3 {
    let d = spec(s.k).dims;
    if s.rot % 2 == 0 {
        d
    } else {
        vec3(d.z, d.y, d.x)
    }
}
fn local(s: Site, p: Vec3) -> Vec3 {
    let d = p - s.p;
    vec3(s.right().dot(d), d.y, s.side().dot(d))
}
pub(super) fn heavy_bay(p: Vec3) -> bool {
    read().iter().any(|item| {
        let s = item.s;
        let q = (s.p - p).abs();
        q.y < 0.06 && q.x.max(q.z) < 1.70 && edge(spec(s.k).mode) && spec(s.k).cost[1] >= 4
    })
}
pub(super) fn solid_edge(pos: Vec3, dir: Vec3) -> bool {
    read().iter().any(|item| {
        let s = item.s;
        let d = s.p - pos;
        (d.y.abs() < 0.15
            && (d.dot(dir) - 1.52).abs() < 0.18
            && d.dot(dir.cross(Vec3::Y)).abs() < 0.55)
            && spec(s.k).mode == Mode::Wall
            && s.side().dot(dir).abs() > 0.9
    })
}
fn edge(mode: Mode) -> bool {
    matches!(mode, Wall | Door | Arch)
}
pub(super) fn overlaps(a: Site, b: Site) -> bool {
    let delta = (a.p - b.p).abs();
    if delta.max_element() > 10. {
        return false;
    }
    let da = extent(a);
    let db = extent(b);
    if a.p.y + da.y <= b.p.y + 0.025 || b.p.y + db.y <= a.p.y + 0.025 {
        return false;
    }
    let ma = spec(a.k).mode;
    let mb = spec(b.k).mode;
    // Rafters meet beams and triangular gable ends inside the roof volume.
    let gable = |k| matches!(k, 513 | 523);
    if matches!((ma, mb), (Roof, Beam) | (Beam, Roof)) {
        return false;
    }
    if ma == Roof && mb == Roof && gable(a.k) != gable(b.k) {
        let (infill, panel) = if gable(a.k) { (a, b) } else { (b, a) };
        if infill.rot % 2 == panel.rot % 2 && (local(panel, infill.p).z.abs() - 1.5).abs() < 0.2 {
            return false;
        }
    }
    let tol = if ma == Prop || mb == Prop {
        0.008
    } else {
        0.036
    };
    if delta.x >= da.x + db.x - tol || delta.z >= da.z + db.z - tol {
        return false;
    }
    // Butt joints share their end post. Interior intersections still block.
    if edge(ma) && edge(mb) && a.rot % 2 != b.rot % 2 {
        return delta.x < da.x.max(db.x) - 0.26 && delta.z < da.z.max(db.z) - 0.26;
    }
    if (ma == Column && edge(mb)) || (mb == Column && edge(ma)) {
        let (w, col) = if ma == Column { (b, a) } else { (a, b) };
        return local(w, col.p).x.abs() < spec(w.k).dims.x - 0.22;
    }
    if ma == Beam && mb == Beam && a.rot % 2 != b.rot % 2 {
        return false;
    }
    true
}
fn fits_list(list: &[Item], items: &[Item]) -> bool {
    list.len() + items.len() <= LIMIT
        && items
            .iter()
            .all(|i| valid(i) && !borough::overlap(i.s) && !list.iter().any(|b| overlaps(i.s, b.s)))
}
pub(super) fn fits(items: &[Item]) -> bool {
    fits_list(&read(), items)
}
pub(super) fn append(items: &[Item]) -> Result<(), String> {
    let mut list = write();
    if !fits_list(&list, items) {
        return Err("Site obstructed or construction limit reached".into());
    }
    list.extend_from_slice(items);
    Ok(())
}
pub(super) fn remove(s: Site) -> Result<(), String> {
    let mut list = write();
    let at = list
        .iter()
        .position(|b| b.s == s)
        .ok_or("Already removed")?;
    let d = spec(s.k);
    if list.iter().any(|i| {
        let q = local(s, i.s.p);
        i.s != s
            && q.x.abs() <= d.dims.x + 0.025
            && q.z.abs() <= d.dims.z + 0.025
            && ((q.y - d.dims.y).abs() < 0.045
                || (d.top > 0. && !edge(d.mode) && (q.y - d.top).abs() < 0.045))
    }) {
        return Err("Remove what rests on this piece first".into());
    }
    list.remove(at);
    Ok(())
}
pub(super) fn extend_tiles(v: &mut Vec<Vec3>) {
    v.extend(
        read()
            .iter()
            .filter(|b| spec(b.s.k).mode == Floor)
            .map(|i| i.s.p),
    );
}
pub(super) fn on_tile(p: Vec3) -> bool {
    read().iter().any(|b| {
        let q = (b.s.p - p).abs();
        q.x < 1.65 && q.z < 1.65 && q.y < 0.07
    })
}
pub(super) fn blocks(b: &Item, eye: Vec3, h: f32) -> bool {
    site_blocks(b.s, b.open, eye, h)
}
// Both the generated lots and player pieces walk against these shapes. Keep
// the small Site value separate so movement never clones a sign's lettering.
pub(super) fn site_blocks(s: Site, open: bool, eye: Vec3, h: f32) -> bool {
    let q = local(s, eye);
    if q.abs().max_element() > 10. {
        return false;
    }
    let a = spec(s.k);
    let d = a.dims;
    if s.k == LADDER || matches!(a.mode, Prop | Roof) || q.y < 0.05 || q.y - h > d.y - 0.045 {
        return false;
    }
    if a.mode == Floor && q.y - h > d.y - 0.38 {
        return false;
    }
    if q.z.abs() > d.z + 0.17 || q.x.abs() > d.x + 0.17 {
        return false;
    }
    if (a.mode == Arch || a.mode == Door && open) && q.x.abs() < a.top - 0.16 && q.y < d.y - 0.04
    {
        return false;
    }
    true
}
pub(super) fn room(eye: Vec3, h: f32) -> bool {
    !read().iter().any(|b| blocks(b, eye, h))
}
pub(super) fn support(eye: Vec3, bed: f32) -> f32 {
    read()
        .iter()
        .filter_map(|i| footing(i.s, eye))
        .fold(bed, f32::max)
}
pub(super) fn footing(s: Site, eye: Vec3) -> Option<f32> {
    let feet = eye.y - 1.62;
    let q = local(s, eye);
    if q.abs().max_element() > 8. {
        return None;
    }
    if s.k == LADDER && q.x.abs() <= 0.54 && q.z.abs() <= HALF_FLIGHT + 0.01 {
        // Smooth both directions through the physical tread centres.
        let y = s.p.y + stair_height(q.z).clamp(0., 2.66);
        return (y <= feet + 0.42).then_some(y);
    }
    let a = spec(s.k);
    let y = s.p.y + a.dims.y;
    (a.mode == Floor
        && y <= feet + 0.39
        && q.x.abs() <= a.dims.x + 0.04
        && q.z.abs() <= a.dims.z + 0.04)
        .then_some(y)
}
pub(super) fn roof_at(p: Vec3) -> bool {
    read().iter().any(|b| covers(b.s, p))
}
pub(super) fn covers(s: Site, p: Vec3) -> bool {
    let q = local(s, p);
    if q.y > 0.1 || q.y < -9.5 || matches!(s.k, 513 | 523) {
        return false;
    }
    let a = spec(s.k);
    // A hairline join at a roof ridge must also block rain.
    matches!(a.mode, Roof | Floor) && q.x.abs() <= a.dims.x + 0.025 && q.z.abs() <= a.dims.z + 0.025
}
pub(super) fn trace(s: Site, c: Camera) -> Option<f32> {
    let d = extent(s);
    let half = vec3(d.x, d.y * 0.5, d.z);
    construction::ray_box(c.eye, c.dir(), s.p + Vec3::Y * half.y, half)
}
pub(super) fn hit(c: Camera, range: f32) -> Option<Item> {
    read()
        .iter()
        .filter_map(|i| {
            let t = trace(i.s, c)?;
            if t < 0.025 || t > range {
                return None;
            }
            let a = spec(i.s.k);
            if a.mode == Arch || a.mode == Door && i.open {
                let q = local(i.s, c.eye + c.dir() * t);
                if q.x.abs() < a.top && q.y < a.dims.y - 0.4 && a.mode == Arch {
                    return None;
                }
            }
            Some((t, i))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, i)| i.clone())
}
pub(super) fn act(s: Site, txt: Option<&str>, eye: Vec3) -> Result<String, String> {
    let mut items = write();
    let Some(b)=items.iter_mut().find(|i| i.s==s) else {
        drop(items);
        if let Some(t)=txt {return super::borough::label(s,t)}
        return Err("Piece is gone".into())
    };
    match spec(s.k).mode {
        Sign => {
            let text = txt.unwrap_or("").trim();
            if text.is_empty() || text.len() > 16 || !text.bytes().all(|q| (32..127).contains(&q)) {
                return Err("Use 1 to 16 letters or numbers".into());
            }
            b.text = text.into();
            Ok(format!("Sign reads {}", b.text))
        }
        Door => {
            b.open = !b.open;
            if blocks(b, eye, 1.62) {
                b.open = !b.open;
                return Err("Step clear of the doorway".into());
            }
            Ok(if b.open { "Opened door" } else { "Closed door" }.into())
        }
        _ => Err("No action here".into()),
    }
}

// Choose a deck surface by ray distance. Small props can instead use a
// tabletop. The same candidate is evaluated for the preview and the click.
fn fitted(mut s: Site, center: Vec3, half: Vec3, q: Vec3, snap: u8) -> Site {
    let a = spec(s.k);
    let d = extent(s);
    let r = q - center;
    let dir = match snap {
        1 => Vec3::Z,
        2 => Vec3::X,
        3 => Vec3::NEG_Z,
        4 => Vec3::NEG_X,
        _ if r.x.abs() * half.z > r.z.abs() * half.x => Vec3::X * r.x.signum(),
        _ => Vec3::Z * r.z.signum(),
    };
    let width = dir.dot(half).abs();
    s.p = q;
    match a.mode {
        Wall | Door | Arch if snap != 5 => {
            let along = Vec3::Y.cross(dir);
            let spare = (along.dot(half).abs() - a.dims.x).max(0.);
            s.p = center + dir * (width - 0.08) + along * spare * r.dot(along).signum();
            s.rot = (if dir.z > 0. {
                0
            } else if dir.x > 0. {
                1
            } else if dir.z < 0. {
                2
            } else {
                3
            } + s.rot)
                % 4;
        }
        Furniture if s.k == LADDER && snap != 5 => {
            s.p = center - s.side() * (half.dot(s.side()).abs() - HALF_FLIGHT).max(0.)
        }
        Column if snap != 5 => {
            s.p = center
                + vec3(
                    (half.x - 0.13) * r.x.signum(),
                    0.,
                    (half.z - 0.13) * r.z.signum(),
                )
        }
        Floor => s.p = center + dir * (width + dir.dot(d).abs()) - Vec3::Y * d.y,
        Roof if matches!(s.k, 513 | 523) && snap != 5 => {
            let n = s.side();
            s.p = center + Vec3::Y * 2.5 + n * (half.dot(n).abs() - 0.1) * r.dot(n).signum()
        }
        Roof if matches!(s.k, 512 | 522) && snap != 5 => {
            s.p = center + Vec3::Y * 2.5 + s.right() * 0.8 * r.dot(s.right()).signum()
        }
        Roof | Beam if snap != 5 => s.p = center + Vec3::Y * 2.5,
        _ => {
            let limit = (half - d.with_y(0.)).max(Vec3::ZERO);
            let pos = if snap == 5 || a.mode == Prop {
                r
            } else {
                (r * 10.).round() / 10.
            };
            s.p = center + pos.clamp(-limit, limit);
        }
    }
    s
}
pub(super) fn plan(c: Camera, k: usize, rot: u8, snap: u8) -> (Item, Option<&'static str>) {
    let a = spec(k);
    let dir = c.dir();
    let ground = terrain::digging::first_surface(c.eye, dir);
    let mut dist = ground
        .map(|p| p.distance(c.eye) + 0.12)
        .unwrap_or(8.)
        .min(8.);
    let mut anchor = None;
    let mut consider = |p: Vec3, half: Vec3, furniture: bool| {
        if dir.y >= -0.001 {
            return;
        }
        let t = (p.y - c.eye.y) / dir.y;
        let q = c.eye + dir * t;
        let d = (q - p).abs();
        if t > 0.05 && t < dist && d.x <= half.x && d.z <= half.z {
            anchor = Some((p, half, q, furniture));
            dist = t;
        }
    };
    construction::harbor_decks(|p| consider(p, vec3(1.6, 0., 1.6), false));
    borough::each_surface(c.eye, |p, half, desk| {
        if !desk || a.mode == Prop {
            consider(p, half, desk)
        }
    });
    let list = read();
    for i in list.iter() {
        let t = spec(i.s.k);
        let desk = t.mode == Furniture && a.mode == Prop && t.top > 0.;
        if desk || t.mode == Floor {
            let h = if desk { t.top } else { t.dims.y };
            consider(i.s.p + Vec3::Y * h, extent(i.s).with_y(0.), desk)
        }
    }
    let mut s = Site {
        k,
        p: c.eye + dir * 3.6,
        rot: rot % 4,
    };
    let mut err = None;
    if let Some((base, half, q, desk)) = anchor {
        s = fitted(s, base, half, q, snap);
        if desk && (extent(s).x > half.x + 0.04 || extent(s).z > half.z + 0.04) {
            err = Some("Choose a larger work surface")
        }
        if matches!(a.mode, Beam | Roof) && snap == 5 {
            s.p.y += 2.5
        }
        // Aim into the central half of a framed bay to place the upper floor.
        // The outside band keeps placing adjacent decks.
        if a.mode == Floor && snap == 0 && (q - base).with_y(0.).abs().max_element() < 0.79 {
            let has_frame = list.iter().any(|i| {
                let t = spec(i.s.k);
                let delta = i.s.p - base;
                (t.mode == Column || edge(t.mode))
                    && (t.dims.y - 2.5).abs() < 0.04
                    && delta.y.abs() < 0.04
                    && delta.with_y(0.).abs().max_element() < 1.65
            }) || construction::frame_near(base);
            if has_frame {
                s.p = base + Vec3::Y * 2.5
            }
        }
        if matches!(a.mode, Roof | Beam)
            && !list.iter().any(|i| {
                let diff = i.s.p - s.p;
                (diff.y + spec(i.s.k).dims.y).abs() < 0.28 && diff.with_y(0.).length() < 2.5
            })
            && !construction::frame_near(base)
        {
            err = Some("Build a wall or pillar under this span")
        }
    } else if let Some(p) = ground.filter(|p| p.distance(c.eye) <= 8.) {
        s.p = if snap == 5 {
            p
        } else {
            (p * 10.).round() / 10.
        };
        s.p.y = terrain::floor(s.p.x, s.p.z);
        if a.mode == Floor {
            let d = extent(s);
            let mut top = s.p.y;
            let mut low = top;
            for x in [-1., 1.] {
                for z in [-1., 1.] {
                    let y = terrain::floor(s.p.x + x * d.x * 0.93, s.p.z + z * d.z * 0.93);
                    top = top.max(y);
                    low = low.min(y);
                }
            }
            s.p.y = top - 0.035;
            if top - low > 0.42 {
                err = Some("Level the ground or start on a timber foundation")
            }
        }
        if matches!(a.mode, Roof | Beam) {
            err = Some("Aim at a floor under the span")
        }
    } else {
        err = Some("Aim at a floor or nearby ground")
    }
    let b = Item {
        s,
        text: if a.mode == Sign {
            "Harbour".into()
        } else {
            String::new()
        },
        open: false,
    };
    if err.is_none() {
        if !valid(&b) {
            err = Some("Outside the building area")
        } else if blocks(&b, c.eye, 1.62) {
            err = Some("Step out of the way")
        } else if list.len() >= LIMIT {
            err = Some("Construction limit reached")
        } else if a.mode == Floor && super::logging::protects(s.p, 2.25) {
            err = Some("Clear nearby trees before building")
        } else if let Some(issue) = borough::placement_issue(s) {
            err = Some(issue)
        } else if list.iter().any(|i| overlaps(i.s, s))
            || construction::timber_occupied(s.p, 0.06)
        {
            err = Some("Another piece is in the way")
        }
    }
    (b, err)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn site(k: usize, p: Vec3) -> Site {
        Site { k, p, rot: 0 }
    }
    #[test]
    fn architecture_and_furniture_have_complete_recipes() {
        for k in FIRST..END {
            let a = spec(k);
            assert!(
                !a.name.is_empty()
                    && !a.help.is_empty()
                    && a.dims.min_element() > 0.
                    && a.cost.iter().any(|v| *v > 0),
                "{k}"
            );
        }
    }
    #[test]
    fn closing_a_door_changes_the_same_collision_used_for_walking() {
        let k = (BUILD..END).find(|&k| spec(k).mode == Door).unwrap();
        let mut b = Item {
            s: site(k, Vec3::ZERO),
            open: false,
            text: String::new(),
        };
        let eye = Vec3::Y * 1.62;
        assert!(blocks(&b, eye, 1.62));
        b.open = true;
        assert!(!blocks(&b, eye, 1.62));
        assert!(blocks(&b, eye + Vec3::X * (spec(k).dims.x - 0.04), 1.62));
    }
    #[test]
    fn corners_join_and_a_table_accepts_props() {
        let base = Vec3::ZERO;
        let half = vec3(1.6, 0., 1.6);
        let a = fitted(site(434, base), base, half, Vec3::X, 0);
        let b = fitted(site(434, base), base, half, Vec3::Z, 0);
        assert!(!overlaps(a, b));
        assert!(overlaps(a, a));
        let desk = site(344, base);
        let t = spec(344);
        let top = base + Vec3::Y * t.top;
        let prop = fitted(site(364, base), top, t.dims.with_y(0.), top, 0);
        assert!(t.top > 0. && !overlaps(desk, prop));
    }
}
