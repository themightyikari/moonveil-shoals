//! Island worlds live in their own directory. The classic Cove camera file
//! is read only to suggest a habitat. Never persist process or device data.
use super::{world::Spec, Camera};
use glam::Vec3;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    cmp::Reverse,
    collections::BTreeSet,
    fs::{self, File, OpenOptions},
    io::{self, ErrorKind, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

const SCHEMA: u64 = 1;
const MAX_BYTES: u64 = 2 * 1024 * 1024;
type Result<T> = std::result::Result<T, String>;

#[derive(Clone)]
pub struct Save {
    pub spec: Spec,
    pub id: String,
    pub wildlife: Value,
    pub name: String,
    pub favorite: bool,
    pub cam: Camera,
    pub home: Camera,
    pub views: Vec<(String, Camera)>,
    pub explored: Vec<u32>,
    pub drift: bool,
    pub rain: usize,
    pub light: usize,
    pub weather_clock: f32,
    pub updated: u64,
}

pub(super) fn directory() -> Result<PathBuf> {
    if let Some(d) = std::env::var_os("MOONVEIL_WORLD_DIR") {
        if d.is_empty() {
            return Err("The world directory is empty".into());
        }
        return Ok(d.into());
    }
    if cfg!(test) {
        return Err("Use a temporary world directory in tests".into());
    }
    std::env::var_os("LOCALAPPDATA")
        .filter(|d| !d.is_empty())
        .map(|d| {
            PathBuf::from(d)
                .join("Moonveil Island")
                .join("Worlds")
                .join("Shoals 17")
        })
        .ok_or_else(|| "Local application data is unavailable".into())
}

fn now() -> std::time::Duration {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
}

fn unique_id() -> String {
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let h = Sha256::new()
        .chain_update(now().as_nanos().to_le_bytes())
        .chain_update(std::process::id().to_le_bytes())
        .chain_update(SERIAL.fetch_add(1, Ordering::Relaxed).to_le_bytes());
    format!("{:x}", h.finalize())[..32].to_string()
}
fn valid_id(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
pub fn new(spec: Spec, name: String, cam: Camera) -> Save {
    Save {
        spec,
        id: unique_id(),
        wildlife: Value::Null,
        name,
        favorite: false,
        cam,
        home: cam,
        views: vec![],
        explored: vec![],
        drift: false,
        rain: 0,
        light: 0,
        weather_clock: 0.,
        updated: 0,
    }
}

pub(super) fn pose(c: Camera) -> Value {
    let mut pose = json!({"eye":c.eye.to_array(),"yaw":c.yaw,"pitch":c.pitch,"fov":c.fov,
           "time":c.t,"rain":c.rain,"front":c.band,"day":c.day,"floating":c.float});
    if c.sky.active() {
        pose["sky"] = c.sky.encode()
    }
    pose
}
fn number(v: &Value) -> Option<f32> {
    let n = v.as_f64()? as f32;
    (n.is_finite() && n.abs() <= 1e8).then_some(n)
}
fn camera(v: &Value) -> Option<Camera> {
    let p = v["eye"].as_array()?;
    if p.len() != 3 {
        return None;
    }
    let mut c = Camera {
        eye: Vec3::new(number(&p[0])?, number(&p[1])?, number(&p[2])?),
        yaw: number(&v["yaw"])?,
        pitch: number(&v["pitch"])?,
        fov: number(&v["fov"])?,
        t: number(&v["time"])?,
        rain: number(&v["rain"])?,
        band: number(&v["front"])?,
        day: number(&v["day"])?,
        float: v["floating"].as_bool()?,
        motion: Default::default(),
        sky: super::weather::Sky::decode(&v["sky"])?,
    };
    // Holding the filter at the saved eye for delta=0 prevents a full
    // frame of instant swell correction during the first collision pass.
    if c.sky.active() {
        c.motion.last = c.t;
        c.motion.tracking = c.float;
    }
    // Checking location against the actual coastline needs the recorded
    // generator installed first. The pilot does that on entry and recall.
    (c.pitch.abs() < std::f32::consts::FRAC_PI_2
        && (1.0..179.).contains(&c.fov)
        && (0.0..=1.).contains(&c.rain)
        && (0.0..=1.).contains(&c.day)
        && c.t >= 0.)
        .then_some(c)
}
fn label(v: &Value) -> Option<String> {
    let s = v.as_str()?;
    (s.len() <= 256 && !s.trim().is_empty() && !s.chars().any(char::is_control))
        .then(|| s.to_owned())
}
fn integer(v: &Value) -> Option<u32> {
    u32::try_from(v.as_u64()?).ok()
}
fn data(s: &Save) -> Value {
    let views: Vec<_> = s
        .views
        .iter()
        .map(|(name, c)| json!({"name":name,"camera":pose(*c)}))
        .collect();
    let mut value = json!({"schema":SCHEMA,"id":s.id,"name":s.name,"favorite":s.favorite,
           "seed":s.spec.seed,"generator":s.spec.generator,"terrain":{"relief":s.spec.relief},
           "revision":s.spec.revision,"updated":s.updated,
           "camera":pose(s.cam),"home":pose(s.home),"views":views,"explored":s.explored,
           "drift":s.drift,"rain":s.rain,"light":s.light,"weather_clock":s.weather_clock});
    // Omitting the optional payload preserves existing signed world files.
    if !s.wildlife.is_null() {
        value["wildlife"] = s.wildlife.clone();
    }
    value
}
fn parse(v: &Value) -> Option<Save> {
    let marks = v["views"].as_array()?;
    let tiles = v["explored"].as_array()?;
    if marks.len() > 256 || tiles.len() > 65536 {
        return None;
    }
    let spec = Spec {
        seed: v["seed"].as_u64()?,
        generator: integer(&v["generator"])?,
        revision: integer(&v["revision"])?,
        relief: integer(&v["terrain"]["relief"])?,
    };
    let s = Save {
        spec,
        id: v["id"].as_str()?.into(),
        wildlife: v["wildlife"].clone(),
        name: label(&v["name"])?,
        favorite: v["favorite"].as_bool()?,
        cam: camera(&v["camera"])?,
        home: camera(&v["home"])?,
        views: marks
            .iter()
            .map(|b| Some((label(&b["name"])?, camera(&b["camera"])?)))
            .collect::<Option<_>>()?,
        explored: tiles.iter().map(integer).collect::<Option<_>>()?,
        drift: v["drift"].as_bool()?,
        rain: integer(&v["rain"])? as usize,
        light: integer(&v["light"])? as usize,
        weather_clock: number(&v["weather_clock"])?,
        updated: v["updated"].as_u64()?,
    };
    (s.rain <= 2 && s.light <= 2 && s.weather_clock >= 0. && s.spec.relief <= 2).then_some(s)
}
// Hash the canonical typed representation so f32 values survive the JSON round trip.
fn checksum(v: &Value) -> String {
    format!("{:x}", Sha256::digest(v.to_string().as_bytes()))
}
fn encode(s: &Save) -> Vec<u8> {
    let mut v = data(s);
    v["sha256"] = Value::String(checksum(&v));
    v.to_string().into_bytes()
}
fn invalid() -> io::Error {
    io::Error::new(ErrorKind::InvalidData, "Incomplete or damaged island save")
}
fn decode(bytes: &[u8], id: &str) -> io::Result<Save> {
    let v: Value = serde_json::from_slice(bytes).map_err(|_| invalid())?;
    if v["schema"].as_u64().is_some_and(|n| n > SCHEMA)
        || v["generator"].as_u64().is_some_and(|n| n > 5)
        || v["revision"].as_u64().is_some_and(|n| n > 5)
    {
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            "This world needs a newer version of Moonveil",
        ));
    }
    let s = parse(&v).ok_or_else(invalid)?;
    if v["schema"] != SCHEMA
        || s.id != id
        || !valid_id(id)
        || s.spec.generator == 0
        || s.spec.revision == 0
        || v["sha256"] != checksum(&data(&s))
    {
        return Err(invalid());
    }
    Ok(s)
}

fn read(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    let mut bytes = vec![];
    File::open(path)?.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(invalid());
    }
    Ok(bytes)
}
fn read_slot(root: &Path, id: &str) -> io::Result<Save> {
    if !valid_id(id) {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "Invalid world identifier",
        ));
    }
    let mut damaged = false;
    // A committed primary always wins over a partially written update.
    // Only a missing or corrupt file permits a fallback. Never silently
    // revert an unsupported newer world to a backup from this build.
    for ext in ["json", "bak"] {
        let path = root.join(format!("{id}.{ext}"));
        match read(&path, MAX_BYTES).and_then(|b| decode(&b, id)) {
            Ok(s) => return Ok(s),
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) if e.kind() == ErrorKind::InvalidData => damaged = true,
            Err(e) => return Err(e),
        }
    }
    if damaged {
        Err(invalid())
    } else {
        Err(io::Error::new(ErrorKind::NotFound, "World not found"))
    }
}

fn scan(root: &Path) -> io::Result<Vec<Save>> {
    let entries = match fs::read_dir(root) {
        Ok(e) => e,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(e),
    };
    let mut ids = BTreeSet::new();
    for entry in entries {
        let file = entry?.path();
        if !matches!(
            file.extension().and_then(|s| s.to_str()),
            Some("json" | "bak")
        ) {
            continue;
        }
        if let Some(id) = file
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| valid_id(s))
        {
            ids.insert(id.to_owned());
        }
    }
    let mut out = vec![];
    for id in ids {
        match read_slot(root, &id) {
            Ok(s) => out.push(s),
            Err(e) => eprintln!("A world could not be loaded ({e})"),
        }
    }
    out.sort_by_key(|s| (Reverse(s.favorite), Reverse(s.updated)));
    Ok(out)
}
// A Shoals save shadows a previous-world ID without ever changing that
// original. Older versions cannot validate a checksum with weather fields.
fn previous_root(root: &Path) -> Option<&Path> {
    if std::env::var_os("MOONVEIL_WORLD_DIR").is_none() {
        root.parent()
    } else {
        None
    }
}
pub fn load(id: &str) -> Result<Save> {
    let root = directory()?;
    match read_slot(&root, id) {
        Err(e) if e.kind() == ErrorKind::NotFound && previous_root(&root).is_some() => {
            let parent = previous_root(&root).unwrap();
            match read_slot(&parent.join("Shoals 16"), id)
                .or_else(|e| {
                    if e.kind() == ErrorKind::NotFound {
                        read_slot(&parent.join("Shoals 15"), id)
                    } else {
                        Err(e)
                    }
                })
                .or_else(|e| {
                    if e.kind() == ErrorKind::NotFound {
                        read_slot(&parent.join("Shoals 14"), id)
                    } else {
                        Err(e)
                    }
                })
                .or_else(|e| {
                    if e.kind() == ErrorKind::NotFound {
                        read_slot(&parent.join("Shoals 13"), id)
                    } else {
                        Err(e)
                    }
                })
                .or_else(|e| {
                    if e.kind() == ErrorKind::NotFound {
                        read_slot(&parent.join("Shoals 12"), id)
                    } else {
                        Err(e)
                    }
                })
                .or_else(|e| {
                    if e.kind() == ErrorKind::NotFound {
                        read_slot(&parent.join("Shoals 11"), id)
                    } else {
                        Err(e)
                    }
                })
                .or_else(|e| {
                    if e.kind() == ErrorKind::NotFound {
                        read_slot(&parent.join("Shoals 10"), id)
                    } else {
                        Err(e)
                    }
                })
                .or_else(|e| {
                    if e.kind() == ErrorKind::NotFound {
                        read_slot(&parent.join("Shoals 9"), id)
                    } else {
                        Err(e)
                    }
                })
                .or_else(|e| {
                    if e.kind() == ErrorKind::NotFound {
                        read_slot(&parent.join("Shoals 8"), id)
                    } else {
                        Err(e)
                    }
                })
                .or_else(|e| {
                    if e.kind() == ErrorKind::NotFound {
                        read_slot(&parent.join("Shoals 7"), id)
                    } else {
                        Err(e)
                    }
                })
                .or_else(|e| {
                    if e.kind() == ErrorKind::NotFound {
                        read_slot(&parent.join("Shoals 6"), id)
                    } else {
                        Err(e)
                    }
                })
                .or_else(|e| {
                    if e.kind() == ErrorKind::NotFound {
                        read_slot(&parent.join("Shoals 5"), id)
                    } else {
                        Err(e)
                    }
                })
                .or_else(|e| {
                    if e.kind() == ErrorKind::NotFound {
                        read_slot(&parent.join("Shoals 4"), id)
                    } else {
                        Err(e)
                    }
                }) {
                Err(e) if e.kind() == ErrorKind::NotFound => read_slot(parent, id),
                result => result,
            }
        }
        r => r,
    }
    .map_err(|e| e.to_string())
}
pub fn list() -> Result<Vec<Save>> {
    let root = directory()?;
    let mut out = scan(&root).map_err(|e| e.to_string())?;
    if let Some(old) = previous_root(&root) {
        for s in scan(&old.join("Shoals 16"))
            .map_err(|e| e.to_string())?
            .into_iter()
            .chain(scan(&old.join("Shoals 15")).map_err(|e| e.to_string())?)
            .chain(
                scan(&old.join("Shoals 14"))
                    .map_err(|e| e.to_string())?
                    .into_iter(),
            )
            .chain(scan(&old.join("Shoals 13")).map_err(|e| e.to_string())?)
            .chain(scan(&old.join("Shoals 12")).map_err(|e| e.to_string())?)
            .chain(scan(&old.join("Shoals 11")).map_err(|e| e.to_string())?)
            .chain(scan(&old.join("Shoals 10")).map_err(|e| e.to_string())?)
            .chain(scan(&old.join("Shoals 9")).map_err(|e| e.to_string())?)
            .chain(scan(&old.join("Shoals 8")).map_err(|e| e.to_string())?)
            .chain(scan(&old.join("Shoals 7")).map_err(|e| e.to_string())?)
            .chain(scan(&old.join("Shoals 6")).map_err(|e| e.to_string())?)
            .chain(scan(&old.join("Shoals 5")).map_err(|e| e.to_string())?)
            .chain(scan(&old.join("Shoals 4")).map_err(|e| e.to_string())?)
            .chain(scan(old).map_err(|e| e.to_string())?)
        {
            if !out.iter().any(|other| other.id == s.id) {
                out.push(s)
            }
        }
        out.sort_by_key(|s| (Reverse(s.favorite), Reverse(s.updated)));
    }
    Ok(out)
}
pub fn imported(id: &str) -> bool {
    directory().is_ok_and(|p| {
        valid_id(id)
            && previous_root(&p).is_some()
            && !p.join(format!("{id}.json")).exists()
            && !p.join(format!("{id}.bak")).exists()
    })
}
pub(super) fn roundtrip(save: &Save) -> Result<Save> {
    decode(&encode(save), &save.id).map_err(|e| e.to_string())
}

// One short cross-process lock serializes commits during window handoff.
// File locks are released even if a process exits unexpectedly.
fn lock(root: &Path) -> io::Result<File> {
    fs::create_dir_all(root)?;
    let f = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(root.join(".lock"))?;
    f.lock()?;
    Ok(f)
}
fn replace(path: &Path, bytes: &[u8], id: Option<&str>) -> io::Result<()> {
    let tmp = path.with_extension("pending");
    let mut stream = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&tmp)?;
    stream.write_all(bytes)?;
    stream.sync_all()?;
    drop(stream);
    let check = read(&tmp, MAX_BYTES)?;
    if check != bytes {
        return Err(invalid());
    }
    if let Some(id) = id {
        decode(&check, id)?;
    }
    // Same-directory rename replaces an existing regular file atomically
    // on Windows. The old primary survives any failure before this point.
    fs::rename(tmp, path)
}
fn commit(root: &Path, s: &mut Save) -> io::Result<()> {
    if !valid_id(&s.id) {
        return Err(invalid());
    }
    let _lock = lock(root)?;
    let old = match read_slot(root, &s.id) {
        Ok(prev) => {
            if prev.spec != s.spec {
                return Err(io::Error::new(
                    ErrorKind::InvalidInput,
                    "Copy this world before changing its terrain",
                ));
            }
            if prev.updated > s.updated {
                return Err(io::Error::new(
                    ErrorKind::AlreadyExists,
                    "This world was saved in another window. Reopen it first.",
                ));
            }
            Some(prev)
        }
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    let mut next = s.clone();
    next.updated = (now().as_millis() as u64).max(s.updated.saturating_add(1));
    let bytes = encode(&next);
    decode(&bytes, &s.id)?;
    // On first save the backup is itself recoverable if interrupted.
    // On repair, retain the validated backup instead of copying a corrupt primary.
    let backup = old.as_ref().map(encode);
    replace(
        &root.join(format!("{}.bak", s.id)),
        backup.as_deref().unwrap_or(&bytes),
        Some(&s.id),
    )?;
    replace(&root.join(format!("{}.json", s.id)), &bytes, Some(&s.id))?;
    s.updated = next.updated;
    Ok(())
}
pub fn write(s: &mut Save) -> Result<()> {
    commit(&directory()?, s).map_err(|e| format!("Could not save world ({e})"))
}

fn last(root: &Path) -> Option<String> {
    let id = String::from_utf8(read(&root.join("weather-recent.txt"), 32).ok()?).ok()?;
    read_slot(root, &id).ok()?;
    Some(id)
}
pub fn recent() -> Option<String> {
    last(&directory().ok()?)
}
fn select(root: &Path, id: &str) -> io::Result<()> {
    let _lock = lock(root)?;
    read_slot(root, id)?;
    replace(&root.join("weather-recent.txt"), id.as_bytes(), None)
}
pub fn mark_recent(id: &str) -> Result<()> {
    select(&directory()?, id).map_err(|e| e.to_string())
}

fn previous_reef(bytes: &[u8]) -> Option<String> {
    if let Ok(name) = serde_json::from_slice::<String>(bytes) {
        return matches!(
            name.as_str(),
            "Moonveil" | "Ruins" | "Kelp" | "Pacific" | "Lagoon" | "Ember" | "Abyss"
        )
        .then_some(name);
    }
    // Held cameras in original Cove were six numbers. Use the same cutoffs
    // as dive::area for the habitat only, never import the original position.
    let pose = serde_json::from_slice::<[f32; 6]>(bytes).ok()?;
    if !pose.into_iter().all(f32::is_finite) {
        return None;
    }
    let z = pose[2];
    let reef = if z < -356. {
        "Abyss"
    } else if z < -281. {
        "Ember"
    } else if z < -207. {
        "Lagoon"
    } else if z < -141. {
        "Pacific"
    } else if z < -87. {
        "Kelp"
    } else if z < -38. {
        "Ruins"
    } else {
        "Moonveil"
    };
    Some(reef.into())
}
pub fn legacy() -> Option<String> {
    if cfg!(test) || std::env::var_os("MOONVEIL_WORLD_DIR").is_some() {
        return None;
    }
    let path = PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
        .join("Moonveil Cove")
        .join("moonveil-view-v1.json");
    previous_reef(&read(&path, 4096).ok()?)
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Folder(PathBuf);
    impl Folder {
        fn new() -> Self {
            let d = std::env::temp_dir().join(format!("Moonveil-test-{}", unique_id()));
            fs::create_dir(&d).unwrap();
            Self(d)
        }
        fn file(&self, s: &Save, ext: &str) -> PathBuf {
            self.0.join(format!("{}.{ext}", s.id))
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            if let Ok(entries) = fs::read_dir(&self.0) {
                for item in entries.flatten() {
                    let _ = fs::remove_file(item.path());
                }
            }
            let _ = fs::remove_dir(&self.0);
        }
    }
    fn sample() -> Save {
        let mut c = Camera::new();
        c.eye = Vec3::new(-31.79, -33.474, 0.213);
        c.yaw = 12.012;
        c.pitch = -0.77;
        c.fov = 51.5;
        c.rain = 0.827;
        c.day = 0.21;
        c.t = 99.441;
        c.band = -18.22;
        let mut s = new(
            Spec {
                seed: u64::MAX,
                generator: 2,
                revision: 2,
                relief: 1,
            },
            "Kelp 🌊".into(),
            c,
        );
        s.home = Camera::new();
        s.views = vec![("Above the arch".into(), s.home), ("Inside".into(), s.cam)];
        s.explored = vec![0, 99, 3878, 421];
        s.weather_clock = 13.33;
        s.rain = 2;
        s.light = 1;
        s.drift = true;
        s
    }
    #[test]
    fn weather_restart_recovers_the_complete_transition() {
        let dir = Folder::new();
        let mut c = Camera::new();
        let spec = crate::island::world::DEFAULT;
        c.sky = crate::island::weather::Sky::new(spec);
        c.sky.mode = 4;
        c.sky.hour = 17.3;
        c.sky.age = 51.6;
        c.sky.clock = 1;
        c.sky.storm = 0.673;
        c.sky.rain = 0.408;
        c.sky.thunder = 0.072;
        c.sky.wind = 0.315;
        c.rain = 0.291;
        c.float = true;
        let mut s = new(spec, "Weather".into(), c);
        s.views.push(("Front".into(), c));
        commit(&dir.0, &mut s).unwrap();
        select(&dir.0, &s.id).unwrap();
        let reopened = read_slot(&dir.0, &last(&dir.0).unwrap()).unwrap();
        assert_eq!(s.cam.sky, reopened.cam.sky);
        assert_eq!(s.views[0].1.sky, reopened.views[0].1.sky);
        assert_eq!(s.cam.eye, reopened.cam.eye);
        assert_eq!(s.cam.rain, reopened.cam.rain);
        assert!(reopened.cam.motion.tracking);
        assert_eq!(reopened.cam.motion.last, c.t);
    }
    #[test]
    fn roundtrip_all_fields_and_prefer_favorites() {
        let d = Folder::new();
        let mut a = sample();
        let mut b = sample();
        assert_ne!(a.id, b.id);
        assert_eq!(a.spec, b.spec);
        a.favorite = true;
        b.explored.clear();
        b.drift = false;
        b.cam.float = true;
        commit(&d.0, &mut a).unwrap();
        commit(&d.0, &mut b).unwrap();
        select(&d.0, &b.id).unwrap();
        assert_eq!(last(&d.0), Some(b.id.clone()));
        let saves = scan(&d.0).unwrap();
        assert_eq!(saves.len(), 2);
        assert_eq!(data(&saves[0]), data(&a));
        assert_eq!(data(&saves[1]), data(&b));
        assert_eq!(saves[1].spec.seed, u64::MAX);
        assert!(saves[0].updated > 0);
    }
    #[test]
    fn damage_interruption_and_repair_preserve_the_last_good_copy() {
        let d = Folder::new();
        let mut s = sample();
        commit(&d.0, &mut s).unwrap();
        let old = s.clone();
        let main = d.file(&s, "json");
        let pending = d.file(&s, "pending");
        s.name = "Second view".into();
        commit(&d.0, &mut s).unwrap();
        fs::write(&pending, b"partial").unwrap();
        assert_eq!(read_slot(&d.0, &s.id).unwrap().name, s.name);
        fs::write(&main, b"{").unwrap();
        assert_eq!(data(&read_slot(&d.0, &s.id).unwrap()), data(&old));
        let mut restored = scan(&d.0).unwrap().pop().unwrap();
        restored.name = "Recovered".into();
        commit(&d.0, &mut restored).unwrap();
        assert_eq!(data(&read_slot(&d.0, &s.id).unwrap()), data(&restored));
        let mut invalid = data(&restored);
        invalid["sha256"] = json!(checksum(&invalid));
        invalid["seed"] = json!(1);
        fs::write(&main, invalid.to_string()).unwrap();
        assert_eq!(data(&read_slot(&d.0, &s.id).unwrap()), data(&old));
        fs::remove_file(&main).unwrap();
        assert_eq!(data(&scan(&d.0).unwrap()[0]), data(&old));
    }
    #[test]
    fn cannot_mutate_a_supported_generator_or_roll_back_a_newer_one() {
        let d = Folder::new();
        let mut s = sample();
        s.spec = Spec {
            seed: 0,
            generator: 1,
            revision: 1,
            relief: 1,
        };
        commit(&d.0, &mut s).unwrap();
        let original = fs::read(d.file(&s, "json")).unwrap();
        s.spec.generator = 2;
        assert!(commit(&d.0, &mut s).is_err());
        assert_eq!(fs::read(d.file(&s, "json")).unwrap(), original);
        let mut copy = new(s.spec, s.name.clone(), s.cam);
        commit(&d.0, &mut copy).unwrap();
        assert_eq!(scan(&d.0).unwrap().len(), 2);
        s.spec.generator = 6;
        let unknown = encode(&s);
        fs::write(d.file(&s, "json"), &unknown).unwrap();
        assert!(read_slot(&d.0, &s.id).is_err());
        s.spec.generator = 1;
        assert!(commit(&d.0, &mut s).is_err());
        assert_eq!(fs::read(d.file(&s, "json")).unwrap(), unknown);
        assert_eq!(scan(&d.0).unwrap().len(), 1);
    }
    #[test]
    fn stale_and_malformed_updates_leave_both_files_alone() {
        let d = Folder::new();
        let mut s = sample();
        commit(&d.0, &mut s).unwrap();
        let mut stale = s.clone();
        s.cam.t += 12.;
        commit(&d.0, &mut s).unwrap();
        let main = fs::read(d.file(&s, "json")).unwrap();
        let backup = fs::read(d.file(&s, "bak")).unwrap();
        assert!(commit(&d.0, &mut stale).is_err());
        s.cam.yaw = f32::NAN;
        assert!(commit(&d.0, &mut s).is_err());
        assert!(read_slot(&d.0, "../moonveil-view-v1").is_err());
        assert_eq!(fs::read(d.file(&s, "json")).unwrap(), main);
        assert_eq!(fs::read(d.file(&s, "bak")).unwrap(), backup);
    }
    #[test]
    fn simultaneous_updates_commit_one_snapshot_without_mixing_them() {
        let d = Folder::new();
        let mut s = sample();
        commit(&d.0, &mut s).unwrap();
        let mut left = s.clone();
        let mut right = s.clone();
        left.name = "West".into();
        left.cam.eye.x = -37.;
        right.name = "East".into();
        right.cam.eye.x = 39.;
        let (a, b) = std::thread::scope(|scope| {
            let a = scope.spawn(|| commit(&d.0, &mut left));
            let b = scope.spawn(|| commit(&d.0, &mut right));
            (a.join().unwrap(), b.join().unwrap())
        });
        assert_ne!(a.is_ok(), b.is_ok());
        let winner = if a.is_ok() { left } else { right };
        let saved = read_slot(&d.0, &s.id).unwrap();
        assert_eq!(data(&saved), data(&winner));
        let backup = decode(&fs::read(d.file(&s, "bak")).unwrap(), &s.id).unwrap();
        assert_eq!(data(&backup), data(&s));
    }
    #[test]
    fn old_preferences_are_hints_only() {
        assert_eq!(previous_reef(br#""Ember""#).as_deref(), Some("Ember"));
        assert_eq!(previous_reef(b"[1,2,-103,0,1,53]").as_deref(), Some("Kelp"));
        assert_eq!(
            previous_reef(b"[1,2,-382,0,1,53]").as_deref(),
            Some("Abyss")
        );
        assert_eq!(previous_reef(b"[]"), None);
        assert_eq!(previous_reef(br#""Unknown""#), None);
    }
}
