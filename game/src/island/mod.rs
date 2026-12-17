//! Island pilot. The classic Cove renderer and its settings are kept independent.
mod atlas;
mod atoll;
mod botany;
mod caldera;
mod caverns;
mod clearance;
mod coast;
mod discoveries;
mod driftbeds;
mod ember;
mod fouling;
mod habitat;
mod hollows;
mod karst;
mod lagoon;
mod library;
mod lithic;
mod littoral;
mod mantle;
mod midnight;
mod nacre;
mod pacific;
mod passage;
mod past;
mod pilot;
mod relics;
mod render;
mod review;
mod ruins;
mod screenshot;
mod shoal;
mod streets;
mod surf_audio;
mod surface;
mod temples;
mod terns;
mod terrain;
mod tidepool;
mod track;
mod trenches;
mod upland;
mod walking;
mod construction;
mod garden;
mod harbor;
mod furnish;
mod awakening;
mod borough;
mod interiors;
mod joinery;
mod settlement;
mod voyage;
mod fishery;
mod stone;
mod routes;
mod logging;
mod salvage;
mod climbing;
mod garrison;
mod spider;
mod quarry;
mod hearth;
mod husbandry;
mod homestead;
mod camp;
mod campart;
mod castaway;
mod foragers;
mod weather;
mod wildlife;
mod world;
use crate::cove::loading::{self, complete, Step};
use crate::gfx::{
    self,
    ui::{rgba, Painter, UiGpu},
    Gpu,
};
use glam::{vec2, vec3, Mat4, Vec2, Vec3};
use std::{sync::Arc, time::Instant};
use wgpu::util::DeviceExt;

// The instanced and hand-modelled plants share a flowering range. Use a
// slowly curving moisture field with a narrower belt of established seed.
fn bloom_patch(p: Vec3, ny: f32, salt: u64) -> f32 {
    use crate::util::{smoothstep as ramp, vnoise2};
    if ny <= 0.78 || p.y <= 1.8 || p.y >= 31. {
        return 0.;
    }
    let s = world::mix(salt ^ 0xbadc_8057) as u32;
    let u = p.x + 0.44 * p.z;
    let v = p.z - 0.44 * p.x;
    let eddy = vnoise2(u * 0.047, v * 0.08, s ^ 710);
    let band = vnoise2(u * 0.041 + eddy * 0.55, v * 0.078 - eddy * 0.91, s);
    if band < 0.48 {
        return 0.;
    }
    let local = vnoise2(u * 0.173, v * 0.241, s ^ 12);
    let h = ramp(1.8, 5.1, p.y) * (1. - ramp(18., 31., p.y) * 0.88);
    ramp(0.78, 0.92, ny) * ramp(0.59, 0.83, 0.79 * band + 0.21 * local) * h
}

#[test]
fn shared_bloom_field_keeps_long_grassy_spans() {
    for seed in [405, 693417, 2036] {
        let mut gaps = 0;
        let mut bright = 0;
        for x in -60..60 {
            for z in -60..60 {
                let p = vec3(x as f32, 8., z as f32);
                let chance = bloom_patch(p, 0.98, seed);
                gaps += usize::from(chance == 0.);
                bright += usize::from(chance > 0.55);
                assert_eq!(bloom_patch(p, 0.78, seed), 0.);
                assert_eq!(bloom_patch(p.with_y(1.7), 1., seed), 0.);
                assert!(bloom_patch(p.with_y(28.), 0.98, seed) <= chance);
            }
        }
        assert!(
            gaps > 8200 && bright > 250 && bright < 4150,
            "{seed} gaps {gaps}, bright {bright}"
        );
    }
}

pub fn requested() -> bool {
    !std::env::args().any(|a| a == "--classic")
        && (std::env::args().any(|a| {
            matches!(
                a.as_str(),
                "--island" | "--island-review" | "--island-smoke" | "--island-film"
            )
        }) || std::env::current_exe().is_ok_and(|p| {
            p.file_stem().is_some_and(|s| {
                s.eq_ignore_ascii_case("Moonveil Island")
                    || s.eq_ignore_ascii_case("Moonveil Worlds")
                    || s.eq_ignore_ascii_case("Moonveil Atlas")
                    || s.eq_ignore_ascii_case("Moonveil Ocean")
                    || s.eq_ignore_ascii_case("Moonveil Tides")
                    || s.eq_ignore_ascii_case("Moonveil Tempest")
                    || s.eq_ignore_ascii_case("Moonveil Shoals")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 2")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 3")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 4")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 5")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 6")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 7")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 8")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 9")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 10")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 11")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 12")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 13")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 14")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 15")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 16")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 17")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 18")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 19")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 20")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 21")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 22")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 23")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 24")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 25")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 26")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 27")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 28")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 29")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 30")
                    || s.eq_ignore_ascii_case("Moonveil Shoals 40") || s.eq_ignore_ascii_case("Moonveil Shoals 39") || s.eq_ignore_ascii_case("Moonveil Shoals 38") || s.eq_ignore_ascii_case("Moonveil Shoals 37") || s.eq_ignore_ascii_case("Moonveil Shoals 36") || s.eq_ignore_ascii_case("Moonveil Shoals 35") || s.eq_ignore_ascii_case("Moonveil Shoals 34") || s.eq_ignore_ascii_case("Moonveil Shoals 33") || s.eq_ignore_ascii_case("Moonveil Shoals 32") || s.eq_ignore_ascii_case("Moonveil Shoals 31")
            })
        }))
}
pub fn run() -> Result<(), String> {
    crate::artwork::check()?;
    if std::env::var_os("PC_AQUARIUM_BACKEND").is_none()
        && !std::env::args().any(|a| a == "--vulkan")
    {
        std::env::set_var("PC_AQUARIUM_BACKEND", "dx12");
    }
    render::fx::restore();
    if std::env::args().any(|a| a == "--island-review" || a == "--island-film") {
        world::activate(world::command_spec().unwrap_or(world::DEFAULT));
        review::run()
    } else {
        pilot::run()
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    p: [f32; 3],
    n: [f32; 3],
    col: [f32; 3],
    mat: f32,
    aux: f32,
    motion: [f32; 4],
}
#[derive(Default)]
pub struct Mesh {
    trees: Vec<logging::Tree>,
    harvest: Vec<salvage::Site>,
    plants: Vec<logging::Plant>,
    specimen_pines: Vec<(Vec3, f32, f32)>,
    vtx: Vec<Vertex>,
    idx: Vec<u32>,
    blocks: Vec<(Vec3, f32)>,
    soft: Vec<(Vec3, f32)>,
    swimmers: Vec<shoal::Swimmer>,
    features: Vec<clearance::Feature>,
    jets: Vec<clearance::Jet>,
}
impl Mesh {
    pub fn v(&mut self, p: Vec3, n: Vec3, color: Vec3, mat: f32, aux: f32) -> u32 {
        self.vtx.push(Vertex {
            p: p.into(),
            n: n.into(),
            col: color.into(),
            mat,
            aux,
            motion: [0.; 4],
        });
        self.vtx.len() as u32 - 1
    }
    pub fn motion(&mut self, v: [f32; 4]) {
        self.vtx.last_mut().unwrap().motion = v;
    }
    pub fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.idx.extend([a, b, c])
    }
    pub fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.idx.extend([a, b, c, a, c, d])
    }
    pub fn soft_block(&mut self, p: Vec3, radius: f32) {
        self.soft.push((p, radius));
    }
    pub fn block(&mut self, p: Vec3, radius: f32) {
        self.blocks.push((p, radius))
    }
}

fn wave(x: f32, z: f32, t: f32, rain: f32) -> f32 {
    let a = (0.16 + 0.43 * rain) * surface::exposure(x, z);
    a * ((0.255 * x + 0.169 * z - 1.73 * t).sin()
        + 0.47 * (-0.34 * x + 0.408 * z - 2.28 * t).sin()
        + 0.22 * (0.835 * x + 0.233 * z - 2.92 * t).sin()
        + 0.09 * (-0.62 * x + 1.21 * z - 3.65 * t).sin())
}
#[derive(Clone, Copy, Debug)]
struct Camera {
    eye: Vec3,
    yaw: f32,
    pitch: f32,
    fov: f32,
    t: f32,
    rain: f32,
    band: f32,
    day: f32,
    float: bool,
    motion: surface::State,
    sky: weather::Sky,
}
#[test]
fn light_cache_holds_across_small_reversals_but_not_cascade_changes() {
    let mut c = Camera::new();
    for (spacing, y) in [(128.0_f32, -24.), (48., 14.)] {
        let a = vec3(-2. * spacing, y, 0.);
        let b = a + Vec3::X * spacing;
        c.eye = a.lerp(b, 0.5) + Vec3::X * 0.33;
        assert!(c.reuse_shadow(a, b));
        assert!(c.reuse_shadow(b, a));
        assert!(!c.reuse_shadow(a, b.with_y(0.)));
        c.eye = b;
        assert!(!c.reuse_shadow(a, b));
    }
}
impl Camera {
    fn new() -> Self {
        let mut s = Self {
            eye: Vec3::ZERO,
            yaw: 0.,
            pitch: 0.,
            fov: 64.,
            t: 3.,
            rain: 0.,
            band: -110.,
            day: 1.,
            float: false,
            motion: Default::default(),
            sky: Default::default(),
        };
        s.goto(0);
        s
    }
    fn look(&mut self, p: Vec3, toward: Vec3) {
        self.eye = p;
        self.motion = Default::default();
        let d = (toward - p).normalize();
        self.yaw = d.x.atan2(-d.z);
        self.pitch = d.y.asin();
        self.float = p.y >= 0.;
        self.bob();
    }
    fn goto(&mut self, id: usize) {
        let (p, q) = match id {
            1 => ([0., 0.4, 54.], [-3., 4., 10.]),
            2 => ([52., 0.4, 38.], [52., 1.8, 6.]),
            3 => ([-54., -3., 38.], [-50., -4., 25.]),
            4 => ([31., -4.1, 58.], [42., -14., 49.]),
            5 => ([40., -33., 51.], [85., -35., 51.]),
            6 => ([68., 0.4, -23.], [40., 3., 8.]),
            7 => ([88., -31., 51.], [41., -34., 51.]),
            _ => ([0., -2.5, 54.], [-3., -2.9, 37.]),
        };
        self.fov = 64.;
        self.look(p.into(), q.into());
    }
    fn dir(self) -> Vec3 {
        vec3(
            self.yaw.sin() * self.pitch.cos(),
            self.pitch.sin(),
            -self.yaw.cos() * self.pitch.cos(),
        )
    }
    fn sea(self) -> f32 {
        wave(self.eye.x, self.eye.z, self.t, self.rain)
    }
    fn bob(&mut self) {
        if self.float {
            if world::active().generator >= 5 {
                surface::floating(self)
            } else {
                self.eye.y = self.sea() + 0.42;
            }
        } else {
            self.motion.tracking = false;
        }
    }
    fn sun(self) -> Vec3 {
        if self.sky.active() {
            return self.sky.sun();
        }
        vec3(-0.57, 0.1 + 0.82 * self.day, -0.47 + 0.92 * self.day).normalize()
    }
    fn swim(&mut self, delta: Vec3, blocks: &[(Vec3, f32)]) {
        self.steer(delta, blocks, delta.y > 0.0001)
    }
    fn steer(&mut self, delta: Vec3, blocks: &[(Vec3, f32)], rise: bool) {
        let limit = world::bound();
        let streaming = world::active().generator >= 4;
        let tides = world::active().generator >= 5;
        // A settled swimmer has no desired displacement. Contact resolution
        // on a zero-length step used to alternate between two nearby faces.
        // Keep real corrections for newly streamed solids and shallow water.
        if tides
            && !rise
            && !self.float
            && delta == Vec3::ZERO
            && self.eye.y < -1.2
            && terrain::safe(self.eye)
            && clearance::swimmable(self.eye, 0.17)
        {
            self.motion.tracking = false;
            surface::crossing(self);
            return;
        }
        let steps = (delta.length() / 0.09).ceil().max(1.) as usize;
        for _ in 0..steps {
            let mut p = self.eye + delta / steps as f32;
            p.x = p.x.clamp(-limit, limit);
            p.z = p.z.clamp(-limit, limit);
            let line = wave(p.x, p.z, self.t, self.rain) + 0.42;
            let entering = if tides {
                rise && delta.y > 0.0001 && p.y >= line - 0.195
            } else {
                p.y >= line && delta.y >= 0.
            };
            if self.float || entering {
                if !self.float && tides {
                    self.motion.tracking = true;
                    if !(0.0..=0.1).contains(&(self.t - self.motion.last)) {
                        self.motion.last = self.t;
                    }
                }
                self.float = true;
                if !tides {
                    p.y = line
                } else if entering {
                    p.y = p.y.min(line)
                } else {
                    p.y = self.eye.y
                }
            } else if tides {
                p.y = p.y.min((line - 0.23).max(
                    self.eye.y - 4.2 * (self.t - self.motion.last).clamp(0., 0.1) / steps as f32,
                ));
            }
            if self.float {
                // Block the swimmer's submerged body even when a crest lifts the eye clear.
                let body = terrain::resolve(vec3(p.x, -0.24, p.z), 0.26);
                p.x = body.x;
                p.z = body.z;
                if body.y > -0.23 {
                    let old = self.eye;
                    let n = vec2(
                        terrain::floor(old.x + 0.22, old.z) - terrain::floor(old.x - 0.22, old.z),
                        terrain::floor(old.x, old.z + 0.22) - terrain::floor(old.x, old.z - 0.22),
                    )
                    .normalize_or_zero();
                    let along = vec3(n.y, 0., -n.x);
                    let next = old + along * delta.dot(along) / steps as f32;
                    p.x = next.x - 0.012 * n.x;
                    p.z = next.z - 0.012 * n.y;
                }
            }
            if streaming {
                p = clearance::resolve(p, 0.19);
            } else {
                for &(c, r) in blocks {
                    if p.distance_squared(c) < (r + 0.19).powi(2) {
                        p = c + (p - c).normalize_or_zero() * (r + 0.19);
                    }
                }
            }
            p = terrain::resolve(p, 0.27);
            // Keep the swimmer in water. At a sloping shore, slide along the contour.
            if (!tides || !self.float)
                && p.y > line + 0.001
                && terrain::height(p.x, p.z) > line - 0.29
            {
                let n = vec2(
                    terrain::height(p.x + 0.16, p.z) - terrain::height(p.x - 0.16, p.z),
                    terrain::height(p.x, p.z + 0.16) - terrain::height(p.x, p.z - 0.16),
                )
                .normalize_or_zero();
                let tangent = vec3(n.y, 0., -n.x);
                p = self.eye + tangent * (delta.dot(tangent) / steps as f32)
                    - vec3(n.x, 0., n.y) * 0.025;
                p = terrain::resolve(p, 0.27);
            }
            if streaming
                && (!terrain::safe(p)
                    || !clearance::swimmable(p, 0.17)
                    || p.x.abs() > limit
                    || p.z.abs() > limit
                    || (self.float
                        && (!terrain::safe(vec3(p.x, -0.24, p.z))
                            || !clearance::swimmable(vec3(p.x, -0.24, p.z), 0.17))))
            {
                break;
            }
            if tides
                && !self.float
                && self.eye.y < -1.2
                && (p - self.eye).dot(delta) < -1e-8
                && terrain::safe(self.eye)
                && clearance::swimmable(self.eye, 0.17)
            {
                break;
            }
            if !construction::swimmable(p) { break; }
            self.eye = p;
            if !tides && self.eye.y > line + 0.8 {
                self.float = false;
            }
        }
        self.bob();
        if tides {
            surface::crossing(self);
        }
    }
    fn shadow_center(self) -> Vec3 {
        if world::active().generator >= 10 && self.eye.y > 0.5 {
            let snap = |x: f32| (x / 48.).round() * 48.;
            return vec3(snap(self.eye.x), 14., snap(self.eye.z));
        }
        if world::active().generator >= 4 {
            let snap = |x: f32| (x / 128.).round() * 128.;
            return vec3(snap(self.eye.x), -24., snap(self.eye.z));
        }
        vec3(0., -17., 0.)
    }
    // Keep the cached sun projection across small reversals around a snap
    // line. Rebuild on world/light changes and whenever the cascade changes.
    fn reuse_shadow(self, old: Vec3, requested: Vec3) -> bool {
        if old == requested {
            return true;
        }
        if old.y != requested.y {
            return false;
        }
        let band = if requested.y > 0. { 30.0 } else { 80.0 };
        (self.eye.x - old.x).abs() < band && (self.eye.z - old.z).abs() < band
    }
    fn uniform(self, w: u32, h: u32) -> Frame {
        let d = self.dir();
        let vp = Mat4::perspective_rh(self.fov.to_radians(), w as f32 / h as f32, 0.043, 1100.)
            * Mat4::look_to_rh(self.eye, d, Vec3::Y);
        let sun = self.sun();
        let s = world::active();
        let [habitat, water, physical, biomes, depths] = atlas::lighting(self.eye, s);
        let mut limestone = [[0.; 4]; 2];
        let mut lighting = [
            [1., 0.40, 0.][surface::caustics() as usize],
            0.,
            0.,
            if s.generator >= 10 {
                3.
            } else if s.generator >= 9 {
                2.
            } else if s.generator >= 8 {
                1.
            } else {
                0.
            },
        ];
        if s.generator >= 7 {
            let m = atoll::islands(s.seed)
                .into_iter()
                .min_by(|a, b| {
                    self.eye
                        .distance_squared(a.o)
                        .total_cmp(&self.eye.distance_squared(b.o))
                })
                .expect("Each seed has a landing");
            if self.eye.distance(m.o) < 137. {
                limestone[0] = [m.o.x, m.o.z, m.a.x, m.a.z];
                limestone[1] = [
                    karst::axis(m, 26.4),
                    karst::axis(m, -26.4),
                    upland::sign(m),
                    m.phase,
                ];
            }
            if let Some(m) = atoll::near(s.seed, self.eye.x, self.eye.z) {
                let (u, v) = m.local(self.eye);
                lighting[1] = karst::shelter(m, u, v, self.eye.y);
                if self.eye.y > 0.8 {
                    lighting[2] = upland::sample(m, u, v).forest;
                }
            }
        }
        let sky_seed = world::key(s.seed, world::WEATHER, 0, 0, 1);
        let climate = if s.generator >= 3 {
            [
                (sky_seed & 65535) as f32 / 65535.,
                ((sky_seed >> 16) & 65535) as f32 / 65535.,
                world::palette(s) as f32,
                ((sky_seed >> 32) & 65535) as f32 / 65535.,
            ]
        } else {
            [0.; 4]
        };
        let c = if s.generator >= 3 {
            self.shadow_center()
        } else {
            vec3(4., -5., 6.)
        };
        let extent = if s.generator >= 10 && c.y > 0. {
            116.
        } else if s.generator >= 3 {
            255.
        } else {
            111.
        };
        let reach = if s.generator >= 3 { 448. } else { 204. };
        let light = Mat4::orthographic_rh(-extent, extent, -extent, extent, 1., 2. * reach + 52.)
            * Mat4::look_at_rh(c + sun * reach, c, Vec3::Y);
        let [wind, forecast, solar, squall] = self.sky.uniform();
        Frame {
            wind,
            forecast,
            solar,
            squall,
            neighbors: [[0.; 4]; 20],
            habits: [[0.; 4]; 20],
            jets: [[0.; 4]; 16],
            visibility: [surface::particles() as f32, 0., 0., 0.],
            lighting,
            limestone,
            hearth: hearth::lights(),
            wash: terrain::digging::wash(self.t),
            focus: [0.;4],
            shelter: [0.; 4],
            vp: vp.to_cols_array_2d(),
            inv: vp.inverse().to_cols_array_2d(),
            eye: self.eye.extend(self.t).into(),
            sun: sun.extend(self.day).into(),
            weather: [self.rain, self.band, self.t, self.sea()],
            viewport: [w as f32, h as f32, 1. / w as f32, 1. / h as f32],
            light: light.to_cols_array_2d(),
            habitat,
            water,
            physical,
            biomes,
            depths,
            climate,
            ocean: surface::uniform(self, s.generator),
            gaze: d.extend((self.fov.to_radians() * 0.5).tan()).into(),
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Frame {
    vp: [[f32; 4]; 4],
    inv: [[f32; 4]; 4],
    eye: [f32; 4],
    sun: [f32; 4],
    weather: [f32; 4],
    viewport: [f32; 4],
    light: [[f32; 4]; 4],
    gaze: [f32; 4],
    habitat: [f32; 4],
    water: [f32; 4],
    physical: [f32; 4],
    biomes: [f32; 4],
    depths: [f32; 4],
    climate: [f32; 4],
    ocean: [f32; 4],
    wind: [f32; 4],
    forecast: [f32; 4],
    solar: [f32; 4],
    squall: [f32; 4],
    neighbors: [[f32; 4]; 20],
    habits: [[f32; 4]; 20],
    jets: [[f32; 4]; 16],
    visibility: [f32; 4],
    lighting: [f32; 4],
    limestone: [[f32; 4]; 2],
    hearth: [[f32; 4]; 8],
    wash:[f32;4],
    focus:[f32;4],
    shelter: [f32; 4],
}
