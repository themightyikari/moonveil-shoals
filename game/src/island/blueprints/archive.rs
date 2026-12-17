use super::*;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn starters() -> Vec<Design> {
    // IDs are Plans menu IDs. These go through exactly the same quote,
    // preview, collision tests and world stores as a player capture.
    let mut shelter = vec![];
    for (k, r) in [(5, 0), (10, 2), (6, 1), (10, 3), (28, 0), (8, 0), (24, 0)] {
        shelter.push(Part::new(k, Vec3::ZERO, r));
    }
    shelter.last_mut().unwrap().offset.z = -0.5;
    let mut shop = vec![];
    for x in -1..=1 {
        for z in [-1, 1] {
            let p = vec3(x as f32 * 3.2, 0., z as f32 * 1.6);
            shop.push(Part::new(5, p, 0));
            // The gables close the exterior. No duplicate canopy posts
            // through the aisle between adjoining rooms.
            let front = z > 0;
            shop.push(Part::new(
                if x == 0 { 506 } else { 505 },
                p + Vec3::Y * 2.5,
                0,
            ));
            shop.push(Part::new(
                513,
                p + vec3(0., 2.5, z as f32 * 1.5),
                if front { 0 } else { 2 },
            ));
            if x != 0 {
                shop.push(Part::new(
                    if front { 445 } else { 436 },
                    p + Vec3::X * (x as f32 * 1.52),
                    if x > 0 { 1 } else { 3 },
                ));
            }
            let k = match (x, front) {
                (-1, true) => 444,
                (0, true) => 425,
                (_, true) => 449,
                (0, false) => 447,
                _ => 439,
            };
            shop.push(Part::new(
                k,
                p + Vec3::Z * (z as f32 * 1.52),
                if front { 0 } else { 2 },
            ));
        }
    }
    shop.push(Part::new(28, vec3(0., 0., 1.6), 0));
    shop.push(Part::new(24, vec3(-3.2, 0., -1.6), 0));
    shop.push(Part::new(25, vec3(0., 0., -1.6), 0));
    for (k, x, y, z, r) in [
        (344, -3.2, 0., 1.60, 0),
        (394, -3.82, 0.82, 1.57, 0),
        (365, -3.15, 0.82, 1.67, 0),
        (396, -2.56, 0.82, 1.54, 0),
        (354, -3.25, 0., 0.56, 0),
        (355, -3.22, 0., 2.61, 0),
        (345, 3.2, 0., 2.33, 0),
        (404, 2.77, 0.93, 2.30, 0),
        (396, 3.58, 0.93, 2.33, 0),
        (417, 3.2, 0., -2.26, 0),
        (347, 3.74, 0., -0.47, 3),
        (423, 1.75, 0., 1.38, 0),
        (385, -3.14, 0.82, 1.31, 0),
    ] {
        let mut b = Part::new(k, vec3(x, y, z), r);
        if k == 423 {
            b.text = "FRESH FISH".into()
        }
        shop.push(b);
    }
    vec![
        Design {
            name: "Shore shelter".into(),
            parts: shelter,
        },
        Design {
            name: "Fish seller's cottage".into(),
            parts: shop,
        },
        gatehouse(),
    ]
}

fn gatehouse() -> Design {
    // The central arch opens onto an oak gate and a second arch beyond it.
    // Side rooms are entered from the secured side. A continuous stone walk
    // links the upper galleries over the passage.
    let mut pieces = Vec::new();
    let mut add = |k, x, y, z, r| pieces.push(Part::new(k, vec3(x, y, z), r));
    for x in [-3.2, 0., 3.2] {
        for z in [-1.6, 1.6] {
            add(5, x, 0., z, 0);
            if !(x > 0. && z < 0.) {
                add(if x == 0. { 503 } else { 500 }, x, 2.50, z, 0);
            }
        }
        add(464, x, 2.66, -3.12, 2);
    }
    add(28, 0., 0., 1.6, 0);
    add(28, 0., 0., -1.6, 2);
    add(460, 0., 0., 3.12, 0);
    add(432, 0., 0., 0., 0);
    add(456, 0., 0., -3.12, 2);
    add(464, 0., 2.66, 3.12, 0);
    for sign in [-1., 1.] {
        let x = sign * 3.2;
        let out = if sign > 0. { 1 } else { 3 };
        let inside = (out + 2) % 4;
        add(469, x, 0., 3.12, 0);
        add(441, sign * 1.68, 0., 1.6, inside);
        add(443, sign * 4.72, 0., 1.6, out);
        if x < 0. {
            add(458, x, 0., 0., 2);
        }
        add(453, x, 0., -3.12, 2);
        add(441, sign * 4.72, 0., -1.6, out);
        add(450, x, 2.66, 3.12, 0);
        add(
            if x > 0. { 456 } else { 467 },
            sign * 1.68,
            2.66,
            1.6,
            inside,
        );
        add(451, sign * 4.72, 2.66, 1.6, out);
        add(456, x, 2.66, 0., 2);
        add(473, sign * 4.72, 2.66, -1.6, out);
        add(519, x, 5.16, 1.6, 0);
    }
    add(362, -3.2, 0., -2.26, 0);
    add(404, -3.65, 0.8, -2.26, 0);
    add(408, -2.79, 0.8, -2.26, 0);
    add(354, -3.2, 0., -1.19, 2);
    // The east rear bay is open over the ladder. The top rung meets
    // the southern gallery and gives access to the curtain walk.
    add(furnish::LADDER, 3.2, 0., -furnish::HALF_FLIGHT, 2);
    add(24, 3.2, 0., 1.6, 2);
    add(25, -3.2, 0., 1.6, 2);
    Design {
        name: "Saltwatch gatehouse".into(),
        parts: pieces,
    }
}
impl Default for Library {
    fn default() -> Self {
        Self {
            plans: starters(),
            active: None,
            digest: None,
            read_only: false,
            local: None,
            cache: Default::default(),
            variants: Default::default(),
            draft: None,
            selection: None,
        }
    }
}
impl Design {
    pub(super) fn encode(&self) -> Value {
        json!({"name":self.name,"parts":self.parts.iter().map(|p|json!([p.k,p.p.to_array(),p.turn,p.offset.to_array(),p.text])).collect::<Vec<_>>()})
    }
    pub(super) fn decode(v: &Value) -> Option<Self> {
        let name = label(v.get("name")?.as_str()?);
        let data = v.get("parts")?.as_array()?;
        if name.is_empty() || data.is_empty() || data.len() > MAX_PARTS {
            return None;
        }
        let mut parts = Vec::with_capacity(data.len());
        for row in data {
            let (k, pos, turn, off, text) =
                serde_json::from_value::<(usize, [f32; 3], u8, [f32; 3], String)>(row.clone())
                    .ok()?;
            let p = Vec3::from_array(pos);
            let offset = Vec3::from_array(off);
            if !(matches!(k,4..=8|10..=33|39..=40|42..=260) || (266..furnish::END).contains(&k))
                || turn > 3
                || !p.is_finite()
                || p.abs().max_element() > 96.1
                || !offset.is_finite()
                || offset.abs().max_element() > 1.6
                || text.len() > 16
                || !text.bytes().all(|b| (32..127).contains(&b))
            {
                return None;
            }
            parts.push(Part {
                k,
                p,
                turn,
                offset,
                text,
            });
        }
        Some(Self { name, parts })
    }
}
const MAX_ARCHIVE: usize = 1500 * 1024;
fn root() -> Option<PathBuf> {
    if cfg!(test) {
        None
    } else {
        library::directory().ok().map(|p| p.join("Blueprints"))
    }
}
fn read(dir: &Path) -> Result<Option<Vec<u8>>, String> {
    let path = dir.join("catalog.json");
    let meta = match path.metadata() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Ok(v) => v,
        _ => return Err("Cannot read the blueprint folder".into()),
    };
    if meta.len() > MAX_ARCHIVE as u64 {
        return Err("Blueprint file is too large".into());
    }
    fs::read(path)
        .map(Some)
        .map_err(|_| "Cannot read the saved designs".into())
}
fn fingerprint(b: &[u8]) -> [u8; 32] {
    Sha256::digest(b).into()
}
fn decode_catalog(v: &Value) -> Option<Vec<Design>> {
    let rows = v.as_array()?;
    if rows.len() > MAX_PLANS {
        return None;
    }
    rows.iter().map(Design::decode).collect()
}
fn encode_catalog(list: &[Design]) -> Value {
    Value::Array(list.iter().map(Design::encode).collect())
}
pub(super) fn publish(
    dir: &Path,
    previous: Option<[u8; 32]>,
    plans: &[Design],
) -> Result<[u8; 32], String> {
    let data = serde_json::to_vec(&json!({"version":1,"plans":encode_catalog(plans)}))
        .map_err(|_| "Unable to encode plans")?;
    if data.len() > MAX_ARCHIVE {
        return Err("The blueprint file is full. Remove an unused plan.".into());
    }
    let _guard = library::lock(dir).map_err(|_| "Cannot lock the blueprint folder")?;
    if read(dir)?.as_deref().map(fingerprint) != previous {
        return Err("The library changed in another window. Reload this world.".into());
    }
    library::replace(&dir.join("catalog.json"), &data, None)
        .map_err(|_| "Cannot write the blueprint library")?;
    Ok(fingerprint(&data))
}
impl Library {
    pub(super) fn open(&mut self, dir: &Path) -> Result<(), String> {
        let Some(bytes) = read(dir)? else {
            return Ok(());
        };
        let v: Value = serde_json::from_slice(&bytes).map_err(|_| "Invalid blueprint library")?;
        if v["version"] != 1 {
            return Err("Newer version required".into());
        }
        self.plans = decode_catalog(&v["plans"]).ok_or("Invalid building plan")?;
        self.digest = Some(fingerprint(&bytes));
        Ok(())
    }
    pub(super) fn edit(&mut self, f: impl FnOnce(&mut Vec<Design>)) -> Result<(), String> {
        if self.read_only {
            return Err("Cannot edit a damaged or unreadable blueprint library".into());
        }
        let mut plans = self.plans.clone();
        f(&mut plans);
        if let Some(dir) = root() {
            // An in-progress site may refer to a saved plan someone has since
            // deleted from a different world. Never publish it as a new plan.
            let mut copy = plans.clone();
            if let Some(local) = self.local {
                let i = copy
                    .iter()
                    .position(|p| *p == self.plans[local])
                    .ok_or("Finish the project first")?;
                copy.remove(i);
            }
            self.digest = Some(publish(&dir, self.digest, &copy)?);
        }
        self.plans = plans;
        self.selection = None;
        self.cache.take();
        self.variants.take();
        self.draft = None;
        Ok(())
    }
    pub(super) fn close(&mut self) {
        self.active = None;
        if let Some(i) = self.local.take() {
            self.plans.remove(i);
        }
        self.cache.take();
        self.variants.take();
    }
    pub(in crate::island) fn save(&self) -> Value {
        let active=self.active.as_ref().map(|a|
            json!({"design":self.plans[a.index].encode(),"at":a.pose.pos.to_array(),"turn":a.pose.turn,"paid":a.paid.0})
        );
        // If storage is intentionally unavailable (e.g. a test world), keep
        // the designs in its save. Real worlds only carry the active project.
        let local = if root().is_none() {
            Some(encode_catalog(&self.plans))
        } else {
            None
        };
        json!({"version":1,"active":active,"plans":local})
    }
    pub(in crate::island) fn load(v: &Value) -> Self {
        let mut out = Self::default();
        if let Some(dir) = root() {
            out.read_only = out.open(&dir).is_err();
        } else if let Some(plans) = decode_catalog(&v["plans"]) {
            out.plans = plans;
        }
        let Some(a) = v.get("active").filter(|a| a.is_object()) else {
            return out;
        };
        let Some(plan) = Design::decode(&a["design"]) else {
            return out;
        };
        let Ok(p) = serde_json::from_value::<[f32; 3]>(a["at"].clone()) else {
            return out;
        };
        let Ok(paid) = serde_json::from_value::<[u32; 17]>(a["paid"].clone()) else {
            return out;
        };
        let Some(turn) = a["turn"].as_u64().filter(|t| *t < 4) else {
            return out;
        };
        let pos = Vec3::from_array(p);
        if !pos.is_finite()
            || pos.abs().max_element() > 4096.
            || paid.iter().any(|&n| n > 1_000_000)
        {
            return out;
        }
        let index = out
            .plans
            .iter()
            .position(|p| *p == plan)
            .unwrap_or_else(|| {
                let i = out.plans.len();
                out.plans.push(plan);
                out.local = Some(i);
                i
            });
        out.active = Some(Project {
            index,
            pose: Pose {
                pos,
                turn: turn as u8,
            },
            paid: Bill(paid),
        });
        out
    }
}
