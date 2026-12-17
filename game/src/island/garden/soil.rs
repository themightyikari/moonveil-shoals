//! Persistent surface treatments. Only brush strokes go into the save.
//! Tessellating their union once per affected tile prevents z-fighting
//! between successive strokes, including when a path crosses a field.
use super::*;
use std::collections::BTreeMap;

pub(super) const CAP: usize = 1024;
const STEP: f32 = 0.125;
const N: usize = 24;
const SIDE: f32 = STEP * N as f32;
const FIELD_RADIUS: f32 = 1.12;
const PATH_RADIUS: f32 = 0.78;
type Tile = (i32, i32);

#[derive(Clone, Copy)]
struct Stroke {
    at: Vec3,
    path: bool,
}
impl Stroke {
    fn radius(self) -> f32 {
        if self.path {
            PATH_RADIUS
        } else {
            FIELD_RADIUS
        }
    }
    fn tiles(self) -> impl Iterator<Item = Tile> {
        let r = self.radius() + 2. * STEP;
        let axis = move |p: f32| ((p - r) / SIDE).floor() as i32..=((p + r) / SIDE).floor() as i32;
        axis(self.at.z).flat_map(move |z| axis(self.at.x).map(move |x| (x, z)))
    }
}

#[derive(Clone, Default)]
pub(super) struct Soil {
    strokes: Vec<Stroke>,
    tiles: BTreeMap<Tile, Option<Arc<Mesh>>>,
}

impl Soil {
    pub(super) fn load(data: &Value) -> Self {
        let mut soil = Self::default();
        for row in data.as_array().into_iter().flatten().take(CAP) {
            let Ok([x, y, z, kind]) = serde_json::from_value::<[i32; 4]>(row.clone()) else {
                continue;
            };
            if !(-260000..=260000).contains(&x)
                || !(-260000..=260000).contains(&z)
                || !(0..=112000).contains(&y)
                || !(0..=1).contains(&kind)
            {
                continue;
            }
            let at = vec3(x as f32, y as f32, z as f32) / 1000.;
            soil.push(Stroke {
                at,
                path: kind == 1,
            });
        }
        soil
    }
    pub(super) fn save(&self) -> Value {
        Value::Array(
            self.strokes
                .iter()
                .map(|s| {
                    let [x, y, z] = (s.at * 1000.).round().as_ivec3().to_array();
                    json!([x, y, z, i32::from(s.path)])
                })
                .collect(),
        )
    }
    fn push(&mut self, s: Stroke) {
        for tile in s.tiles() {
            self.tiles.insert(tile, None);
        }
        self.strokes.push(s);
    }
    fn covering(&self, p: Vec3) -> Option<&Stroke> {
        self.strokes
            .iter()
            .rev()
            .find(|s| flat(s.at - p) < s.radius() && (s.at.y - p.y).abs() < 0.64)
    }
    pub(super) fn ready(&self, p: Vec3) -> bool {
        // A second stroke can overlap the first. Keep the centre of the
        // previous bed plantable unless a path actually crossed it.
        self.strokes
            .iter()
            .rev()
            .find(|s| {
                let r = if s.path {
                    PATH_RADIUS
                } else {
                    FIELD_RADIUS - 0.22
                };
                flat(s.at - p) < r && (s.at.y - p.y).abs() < 0.64
            })
            .is_some_and(|s| !s.path)
    }
    pub(super) fn prepare_existing(&mut self, p: Vec3) {
        if self.strokes.len() < CAP && !self.ready(p) {
            self.push(Stroke { at: p, path: false });
        }
    }

    fn clear(&mut self, at: Vec3, radius: f32) {
        self.strokes.retain(|s| {
            if flat(s.at - at) > radius || (s.at.y - at.y).abs() > 2. {
                return true;
            }
            for tile in s.tiles() {
                self.tiles.insert(tile, None);
            }
            false
        });
    }

    fn draw_tile(pos: Tile, strokes: &[Stroke]) -> Mesh {
        let mut m = Mesh::default();
        let origin = vec3(pos.0 as f32 * SIDE, 0., pos.1 as f32 * SIDE);
        let local: Vec<_> = strokes
            .iter()
            .filter(|s| {
                let d = (s.at - origin).with_y(0.);
                d.x >= -1.5 && d.z >= -1.5 && d.x <= SIDE + 1.5 && d.z <= SIDE + 1.5
            })
            .collect();
        if local.is_empty() {
            return m;
        }
        let mut ids = [[u32::MAX; N + 1]; N + 1];
        // Perturb the contour in world coordinates so neighbouring tiles
        // agree. Grooves in the cultivated loam run continuously across joins.
        for (z, row) in ids.iter_mut().enumerate() {
            for (x, id) in row.iter_mut().enumerate() {
                let mut p = origin + vec3(x as f32, 0., z as f32) * STEP;
                let grain = (p.x * 54.8 + p.z * 35.79).sin() * (p.z * 67.44 - p.x * 24.1).cos();
                let edge = 0.03 * grain + 0.035 * (p.x * 9.3 - p.z * 6.7).cos();
                let Some(s) = local
                    .iter()
                    .rev()
                    .find(|s| flat(s.at - p) < s.radius() + edge)
                else {
                    continue;
                };
                let (root, n) = terrain::bed_contact(p.x, p.z);
                if root.y < 0.1 || (root.y - s.at.y).abs() > 0.65 || n.y < 0.60 {
                    continue;
                }
                let ridge = if s.path {
                    0.
                } else {
                    0.5 + 0.5 * (p.x * 17.6 + 0.21 * (p.z * 4.8).sin()).cos()
                };
                let pigment = if s.path {
                    vec3(0.51, 0.32, 0.16)
                } else {
                    vec3(0.245, 0.112, 0.050)
                };
                p.y = root.y + 0.020 + 0.004 * grain + 0.024 * ridge;
                let color = pigment * (0.86 + 0.13 * grain + 0.29 * ridge);
                *id = m.v(p, n, color, 0.14, 0.);
                m.motion([0.17 + grain * 0.08, -19., 0.018, 0.45]);
            }
        }
        for z in 0..N {
            for x in 0..N {
                let a = ids[z][x];
                let b = ids[z + 1][x];
                let c = ids[z + 1][x + 1];
                let d = ids[z][x + 1];
                if a != u32::MAX && c != u32::MAX {
                    if b != u32::MAX {
                        m.tri(a, b, c);
                    }
                    if d != u32::MAX {
                        m.tri(a, c, d);
                    }
                } else if b != u32::MAX && d != u32::MAX {
                    if a != u32::MAX {
                        m.tri(a, b, d);
                    }
                    if c != u32::MAX {
                        m.tri(b, c, d);
                    }
                }
            }
        }
        m
    }

    pub(super) fn draw(&mut self, m: &mut Mesh, c: Camera) {
        if self.tiles.is_empty() {
            return;
        }
        let dir = c.dir().with_y(0.);
        self.tiles.retain(|&pos, mesh| {
            let delta = vec3(pos.0 as f32 + 0.5, 0., pos.1 as f32 + 0.5) * SIDE - c.eye;
            if delta.length_squared() > 48. * 48. || delta.dot(dir) < -5. {
                return true;
            }
            let tile = mesh.get_or_insert_with(|| Arc::new(Self::draw_tile(pos, &self.strokes)));
            if tile.vtx.is_empty() {
                return false;
            }
            let base = m.vtx.len() as u32;
            m.vtx.extend_from_slice(&tile.vtx);
            m.idx.extend(tile.idx.iter().map(|idx| idx + base));
            true
        });
    }
}

impl Garden {
    pub fn ground_radius(path: bool) -> f32 {
        if path {
            PATH_RADIUS
        } else {
            FIELD_RADIUS
        }
    }
    pub fn check_surface(&self, p: Vec3, path: bool) -> Result<(), &'static str> {
        if self
            .soil
            .covering(p)
            .is_some_and(|s| s.path == path && flat(s.at - p) < 0.34)
        {
            return Err(if path {
                "This is already a path"
            } else {
                "Soil ready for planting"
            });
        }
        if self.soil.strokes.len() >= CAP {
            return Err("Clear old paths or plots with grass first");
        }
        Ok(())
    }
    pub fn prepare(&mut self, p: Vec3, path: bool) {
        self.soil.clear(p, 0.34);
        self.soil.push(Stroke { at: p, path });
        husbandry::disturb(p, Self::ground_radius(path) + 0.06);
    }
    pub fn erase_surface(&mut self, p: Vec3, r: f32) {
        self.soil.clear(p, r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_latest_treatment_under_the_bed_counts() {
        let x = vec3(15.5, 1., -4.3);
        let mut s = Soil::default();
        s.prepare_existing(x);
        assert!(s.ready(x + Vec3::Z * 0.72));
        assert!(!s.ready(x + Vec3::Y * 1.4));
        s.push(Stroke {
            at: x + Vec3::X * 0.5,
            path: true,
        });
        let mut loaded = Soil::load(&s.save());
        assert!(!loaded.ready(x));
        assert!(loaded.ready(x - Vec3::X * 0.6));
        assert_eq!(s.save(), loaded.save());
        loaded.clear(x, 1.1);
        assert!(!loaded.ready(x));
    }
    #[test]
    fn legacy_beds_allow_replanting_without_duplicate_soil() {
        let bed = Plot::new(1, 152, vec3(6., 1., 2.), 0, 1);
        let mut g = Garden::default();
        g.beds.push(bed);
        let mut old = g.save();
        old.as_object_mut().unwrap().remove("soil");
        let restored = Garden::load(&old);
        assert!(restored.soil.ready(bed.p));
        assert_eq!(restored.soil.strokes.len(), 1);
        assert_eq!(Garden::load(&restored.save()).soil.strokes.len(), 1);
    }
    #[test]
    fn invalid_brush_data_cannot_create_unbounded_tiles() {
        let s = Soil::load(&json!([
            [0, 1000, 0, 2],
            [0, 1000, -261000, 1],
            [],
            [0, -400, 0, 0]
        ]));
        assert!(s.tiles.is_empty());
    }
}
