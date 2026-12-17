//! Local swim tracks for offline rendering. Each row stores just the camera,
//! simulation clock and weather. No screen pixels, input events or process data.
use super::{world, Camera};
use glam::Vec3;
use std::{
    fs::{self, File},
    io::{self, BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

// Little-endian f32s, constant frame rate. The clock in a row is the world
// clock, not a wall-clock timestamp. Version changes require a new header.
const LEGACY: &[u8] = b"Moonveil Swim 1 30\n";
const HEADER: &[u8] = b"Moonveil Swim 2 30\n";
const FPS: f64 = 30.;
const WIDTH: usize = 11;
const LENS: usize = WIDTH * 4;
// Fixed-size records allow incomplete recordings to fail before allocating.
const ROW: usize = LENS + 10 + 768;

#[derive(Default)]
pub struct Track {
    stream: Option<BufWriter<File>>,
    sampler: Sampler,
    error: Option<io::Error>,
}
#[derive(Default)]
struct Sampler {
    previous: Option<Camera>,
    next: f64,
}

impl Track {
    pub fn recording(&self) -> bool {
        self.stream.is_some()
    }

    pub fn toggle(&mut self) -> Result<String, String> {
        if let Some(mut stream) = self.stream.take() {
            if let Some(error) = self.error.take() {
                return Err(format!("Swim path write failed ({error})"));
            }
            stream
                .flush()
                .map_err(|e| format!("Swim path save failed ({e})"))?;
            return Ok("Saved to Videos / Moonveil / Shoals 24".into());
        }
        let mut stream = create_stream().map_err(|e| format!("Can't create swim path ({e})"))?;
        stream
            .write_all(HEADER)
            .and_then(|_| stream.flush())
            .map_err(|e| format!("Can't write swim path ({e})"))?;
        self.sampler = Sampler::default();
        self.stream = Some(stream);
        Ok("Recording swim path".into())
    }

    pub fn sample(&mut self, cam: Camera) {
        if let Some(stream) = &mut self.stream {
            if self.error.is_none() {
                if let Err(error) = self.sampler.append(stream, cam) {
                    self.error = Some(error);
                }
            }
        }
    }
}

fn videos() -> io::Result<PathBuf> {
    #[cfg(windows)]
    {
        use std::{ffi::OsString, os::windows::ffi::OsStringExt, ptr::null_mut};
        use windows_sys::Win32::UI::Shell::{SHGetFolderPathW, CSIDL_MYVIDEO, SHGFP_TYPE_CURRENT};
        // The shell honors Videos redirected to a different drive. This API
        // requires a MAX_PATH buffer and writes a NUL-terminated path.
        let mut path = [0u16; 260];
        let code = unsafe {
            SHGetFolderPathW(
                null_mut(),
                CSIDL_MYVIDEO as i32,
                null_mut(),
                SHGFP_TYPE_CURRENT as u32,
                path.as_mut_ptr(),
            )
        };
        if code == 0 && path[0] != 0 {
            let end = path.iter().position(|&x| x == 0).unwrap_or(path.len());
            return Ok(OsString::from_wide(&path[..end]).into());
        }
    }
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(|s| PathBuf::from(s).join("Videos"))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Videos folder is unavailable"))
}

// Preserve the pilot's on-disk frame format. The filename identifies the
// geometry for both live replays and rendering a recorded swim offline.
fn recorded_name(now: u128, s: world::Spec) -> String {
    format!(
        "Swim-{now}-{}-{}-{}-{}.mvisland",
        s.generator, s.seed, s.relief, s.revision
    )
}
pub fn recorded_world(path: &Path) -> Option<world::Spec> {
    if path.extension()? != "mvisland" {
        return None;
    }
    let mut fields = path
        .file_stem()?
        .to_str()?
        .strip_prefix("Swim-")?
        .split('-');
    fields.next()?.parse::<u128>().ok()?;
    let Some(g) = fields.next() else {
        return Some(world::LEGACY);
    };
    let spec = world::Spec {
        generator: g.parse().ok()?,
        seed: fields.next()?.parse().ok()?,
        relief: fields.next()?.parse().ok()?,
        revision: fields.next()?.parse().ok()?,
    };
    (fields.next().is_none()
        && (spec == world::LEGACY
            || (matches!(
                (spec.generator, spec.revision),
                (2, 2)
                    | (3, 3)
                    | (4, 4)
                    | (5, 5)
                    | (6, 6)
                    | (7, 7)
                    | (8, 8)
                    | (9, 9)
                    | (10, 10)
                    | (11, 11)
                    | (12, 12)
                    | (13, 13)
                    | (14, 14)
                    | (15, 15)
            ) && spec.relief <= 2)))
        .then_some(spec)
}
pub fn latest() -> Result<Vec<Camera>, String> {
    let active = world::active();
    let folder = videos().map_err(|e| e.to_string())?.join("Moonveil");
    let file = [
        folder.join("Shoals 24"),
        folder.join("Shoals 23"),
        folder.join("Shoals 22"),
        folder.join("Shoals 21"),
        folder.join("Shoals 20"),
        folder.join("Shoals 19"),
        folder.join("Shoals 18"),
        folder.join("Shoals 17"),
        folder.join("Shoals 16"),
        folder.join("Shoals 15"),
        folder.join("Shoals 14"),
        folder.join("Shoals 13"),
        folder.join("Shoals 12"),
        folder.join("Shoals 11"),
        folder.join("Shoals 10"),
        folder.join("Shoals 9"),
        folder.join("Shoals 8"),
        folder.join("Shoals 7"),
        folder.join("Shoals 6"),
        folder.join("Shoals 5"),
        folder.join("Shoals 4"),
        folder,
    ]
    .into_iter()
    .filter_map(|dir| fs::read_dir(dir).ok())
    .flatten()
    .filter_map(Result::ok)
    .map(|e| e.path())
    .filter(|p| recorded_world(p) == Some(active))
    .max_by_key(|p| p.file_name().map(|s| s.to_owned()))
    .ok_or("Record a swim in this world with V first")?;
    load(&file)
}
fn create_stream() -> io::Result<BufWriter<File>> {
    let folder = videos()?.join("Moonveil").join("Shoals 24");
    fs::create_dir_all(&folder)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    // Never truncate an earlier track if the system clock has been reset.
    let file = File::create_new(folder.join(recorded_name(now, world::active())))?;
    Ok(BufWriter::with_capacity(1320, file))
}

impl Sampler {
    fn append(&mut self, stream: &mut impl Write, cam: Camera) -> io::Result<()> {
        let last = self.previous.replace(cam);
        let t = cam.t as f64;
        let start = last.unwrap_or(cam);
        let gap = t - start.t as f64;
        // A bookmark or a long suspend is a cut. Interpolating it would
        // move the camera through land and generate a long frozen sequence.
        if last.is_none()
            || !(0.0..=0.5).contains(&gap)
            || start.eye.distance_squared(cam.eye) > 25.
        {
            self.next = t + 1. / FPS;
            return write_frame(stream, cam);
        }
        if gap == 0. {
            return Ok(());
        }
        while self.next <= t + 1e-6 {
            let u = ((self.next - start.t as f64) / gap).clamp(0., 1.) as f32;
            let blend = |x: f32, y: f32| x + (y - x) * u;
            let a = cam.yaw - start.yaw;
            let yaw = start.yaw + u * a.sin().atan2(a.cos());
            let mut key = if u < 0.5 { start } else { cam };
            key.eye = start.eye.lerp(cam.eye, u);
            key.yaw = yaw;
            key.pitch = blend(start.pitch, cam.pitch);
            key.fov = blend(start.fov, cam.fov);
            key.t = self.next as f32;
            key.rain = blend(start.rain, cam.rain);
            if (cam.band - start.band).abs() < 30. {
                key.band = blend(start.band, cam.band);
            }
            key.day = blend(start.day, cam.day);
            write_frame(stream, key)?;
            self.next += 1. / FPS;
        }
        Ok(())
    }
}

pub(super) fn write_frame(stream: &mut impl Write, cam: Camera) -> io::Result<()> {
    let fields = [
        cam.eye.x,
        cam.eye.y,
        cam.eye.z,
        cam.yaw,
        cam.pitch,
        cam.fov,
        cam.t,
        cam.rain,
        cam.band,
        cam.day,
        if cam.motion.foot {
            2.
        } else if cam.float {
            1.
        } else {
            0.
        },
    ];
    let mut row = [0u8; ROW];
    for (chunk, n) in row.chunks_exact_mut(4).zip(fields) {
        chunk.copy_from_slice(&n.to_le_bytes());
    }
    row[LENS..LENS + 4].copy_from_slice(&cam.motion.emerged.to_le_bytes());
    row[LENS + 4..LENS + 8].copy_from_slice(&cam.motion.immersed.to_le_bytes());
    if cam.sky.active() {
        let sky = serde_json::to_vec(&cam.sky.encode())?;
        if sky.len() > 768 {
            return Err(io::Error::other("Forecast record exceeds swim format"));
        }
        row[LENS + 8..LENS + 10].copy_from_slice(&(sky.len() as u16).to_le_bytes());
        row[LENS + 10..LENS + 10 + sky.len()].copy_from_slice(&sky);
    }
    stream.write_all(&row)
}

pub fn load(file: &Path) -> Result<Vec<Camera>, String> {
    let mut f = File::open(file).map_err(|e| format!("Can't open swim path ({e})"))?;
    let len = f.metadata().map_err(|e| e.to_string())?.len();
    let payload = len.saturating_sub(HEADER.len() as u64);
    let mut header = [0; HEADER.len()];
    f.read_exact(&mut header).map_err(|e| e.to_string())?;
    let size = if header == LEGACY { LENS } else { ROW } as u64;
    if payload == 0 || payload % size != 0 {
        return Err("Empty or incomplete swim path".into());
    }
    let count = usize::try_from(payload / size).map_err(|_| "Swim path too large")?;
    read_frames((&header[..]).chain(BufReader::new(f)), count)
}

fn read_frames(mut source: impl Read, count: usize) -> Result<Vec<Camera>, String> {
    let mut head = [0u8; HEADER.len()];
    if source.read_exact(&mut head).is_err() || (head != HEADER && head != LEGACY) {
        return Err("Unsupported swim path format".into());
    }
    let mut frames = Vec::new();
    for _ in 0..count {
        let mut row = [0u8; ROW];
        source
            .read_exact(&mut row[..if head == LEGACY { LENS } else { ROW }])
            .map_err(|_| "Incomplete swim path")?;
        let mut values = [0.; WIDTH];
        for (n, chunk) in values.iter_mut().zip(row.chunks_exact(4)) {
            *n = f32::from_le_bytes(chunk.try_into().unwrap());
        }
        let [x, y, z, yaw, pitch, fov, t, rain, band, day, float] = values;
        if values.iter().any(|v| !v.is_finite() || v.abs() > 1e8)
            || !(1.0..179.).contains(&fov)
            || pitch.abs() >= std::f32::consts::FRAC_PI_2
            || !(0.0..=1.).contains(&rain)
            || !(0.0..=1.).contains(&day)
            || !(float == 0. || float == 1. || float == 2.)
        {
            return Err("Invalid camera in swim path".into());
        }
        frames.try_reserve(1).map_err(|_| "Swim path too large")?;
        let mut motion = super::surface::State::default();
        let mut sky = super::weather::Sky::default();
        if head == HEADER {
            let n = u16::from_le_bytes(row[LENS + 8..LENS + 10].try_into().unwrap()) as usize;
            if n > 768 {
                return Err("Invalid forecast size".into());
            }
            if n > 0 {
                let json = serde_json::from_slice(&row[LENS + 10..LENS + 10 + n])
                    .map_err(|e| e.to_string())?;
                sky = super::weather::Sky::decode(&json).ok_or("Invalid weather in swim")?;
            }
            motion.emerged = f32::from_le_bytes(row[LENS..LENS + 4].try_into().unwrap());
            motion.immersed = f32::from_le_bytes(row[LENS + 4..LENS + 8].try_into().unwrap());
            if !motion.emerged.is_finite() || !motion.immersed.is_finite() {
                return Err("Invalid water transition".into());
            }
        }
        motion.foot = float == 2.;
        frames.push(Camera {
            eye: Vec3::new(x, y, z),
            yaw,
            pitch,
            fov,
            t,
            rain,
            band,
            day,
            float: float == 1.,
            motion,
            sky,
        });
    }
    Ok(frames)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recorded_path_matches_coast() {
        assert_eq!(
            recorded_world(Path::new("Swim-1223.mvisland")),
            Some(world::LEGACY)
        );
        assert_eq!(
            recorded_world(Path::new("Swim-1223-3-81-0-2.mvisland")),
            None
        );
        for s in [
            world::DEFAULT,
            world::V13,
            world::V12,
            world::V11,
            world::V10,
            world::V2,
            world::LEGACY,
            world::Spec {
                seed: u64::MAX,
                relief: 0,
                ..world::DEFAULT
            },
        ] {
            assert_eq!(recorded_world(Path::new(&recorded_name(1223, s))), Some(s));
        }
    }
    fn camera(t: f32) -> Camera {
        Camera {
            eye: Vec3::new(0., -3., 54.),
            yaw: 3.12,
            pitch: 0.1,
            fov: 64.,
            rain: 0.65,
            day: 0.8,
            band: -8.,
            float: false,
            motion: Default::default(),
            sky: Default::default(),
            t,
        }
    }
    #[test]
    fn off_by_default() {
        let mut track = Track::default();
        track.sample(camera(0.));
        assert!(!track.recording() && track.sampler.previous.is_none());
    }
    #[test]
    fn sample_at_thirty_and_turn_across_seam() {
        let mut rows = HEADER.to_vec();
        let mut sampler = Sampler::default();
        sampler.append(&mut rows, camera(0.)).unwrap();
        sampler.append(&mut rows, camera(0.)).unwrap();
        let mut next = camera(0.1);
        next.yaw = -3.12;
        next.eye.x = 0.9;
        sampler.append(&mut rows, next).unwrap();
        assert_eq!(rows.len(), HEADER.len() + 4 * ROW);
        let path = read_frames(&rows[..], 4).unwrap();
        assert!(path.iter().all(|c| c.yaw.abs() > 3.1));
        assert!((path[2].eye.x - 0.6).abs() < 1e-5);
        assert_eq!(path[3].day, next.day);
        assert_eq!(path[3].rain, next.rain);
    }
    #[test]
    fn bookmarks_are_cuts_and_large_gaps_do_not_fill_the_file() {
        let mut rows = HEADER.to_vec();
        let mut sampler = Sampler::default();
        let mut next = camera(0.2);
        next.eye.z = -34.;
        for cam in [camera(0.), next, camera(40.)] {
            sampler.append(&mut rows, cam).unwrap();
        }
        assert_eq!(rows.len(), HEADER.len() + 3 * ROW);
        assert_eq!(read_frames(&rows[..], 3).unwrap()[1].eye.z, -34.);
    }
    #[test]
    fn weather_record_and_old_tracks() {
        let mut c = camera(3.);
        super::super::weather::scene(&mut c, world::DEFAULT, 4, 17.1, 127.);
        c.motion.emerged = 2.5;
        let mut rows = HEADER.to_vec();
        write_frame(&mut rows, c).unwrap();
        let loaded = read_frames(&rows[..], 1).unwrap()[0];
        assert_eq!(loaded.sky, c.sky);
        assert_eq!(loaded.motion.emerged, 2.5);
        let mut old = LEGACY.to_vec();
        old.extend_from_slice(&rows[HEADER.len()..HEADER.len() + LENS]);
        let before = read_frames(&old[..], 1).unwrap()[0];
        assert_eq!(before.eye, c.eye);
        assert!(!before.sky.active());
    }
    #[test]
    fn bad_paths_are_rejected() {
        let mut rows = HEADER.to_vec();
        write_frame(&mut rows, camera(f32::NAN)).unwrap();
        assert!(read_frames(&rows[..], 1).is_err());
        rows[0] = 0;
        assert!(read_frames(&rows[..], 1).is_err());
        assert!(read_frames(HEADER, 2).is_err());
    }
}
