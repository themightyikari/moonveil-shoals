//! Sahne: su hacminin ölçüleri, kamera, günün saatine göre ışık.

pub mod env;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reef {
    Lagoon,
    Ember,
    #[default]
    Moonveil,
    Abyss,
    Pacific,
    Kelp,
    Ruins,
}

impl Reef {
    pub const ALL: [Self; 7] = [
        Self::Lagoon, Self::Ember, Self::Moonveil, Self::Abyss, Self::Pacific, Self::Kelp, Self::Ruins,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Lagoon => "Lagoon", Self::Ember => "Ember", Self::Moonveil => "Moonveil",
            Self::Abyss => "Abyss", Self::Pacific => "Pacific", Self::Kelp => "Kelp", Self::Ruins => "Ruins",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.name().eq_ignore_ascii_case(s))
    }
    pub fn next(self) -> Self { Self::ALL[(self as usize + 1) % Self::ALL.len()] }
}

#[derive(Clone, Copy, Debug)]
pub struct Studio {
    pub reef: Reef,
    pub glow: bool,
    pub garden: bool,
    pub life: bool,
}

use crate::gfx::Globals;
use crate::util::*;
use glam::{Mat4, Vec2, Vec3, Vec4};

pub const SURFACE_Y: f32 = 7.0;
pub const FLOOR_Y: f32 = -6.0;
pub const CAM_Z: f32 = 16.0;

pub struct Camera {
    pub pos: Vec3,
    pub target: Vec3,
    pub fov_y: f32,
    pub aspect: f32,
    pub view: Mat4,
    pub view_proj: Mat4,
}

impl Camera {
    /// `t`: saniye; kamera çok yavaş salınır, böylece derinlik hissedilir.
    pub fn new(aspect: f32, t: f64) -> Camera {
        let aspect = aspect.max(0.2);
        let fov_y = 38.0f32.to_radians() * (1.778 / aspect).powf(0.35).clamp(0.75, 1.3);
        // Zaman çift duyarlıklıdır: günlerce açık kalan duvar kâğıdında da salınım pürüzsüz kalır.
        let s = |k: f64, phase: f64| (t * k + phase).sin() as f32;
        let sway = Vec3::new(s(0.043, 0.0) * 0.55, s(0.031, 1.0) * 0.22, s(0.027, std::f64::consts::FRAC_PI_2) * 0.3);
        let pos = Vec3::new(0.0, 0.55, CAM_Z) + sway;
        let target = Vec3::new(s(0.021, 0.0) * 0.4, -0.95, 0.0);
        Self::framed(aspect, pos, target, fov_y)
    }

    /// All camera paths share projection, clipping and the picking transform.
    pub(crate) fn framed(aspect: f32, pos: Vec3, target: Vec3, fov_y: f32) -> Camera {
        let view = Mat4::look_at_rh(pos, target, Vec3::Y);
        let proj = Mat4::perspective_rh(fov_y, aspect, 0.12, 220.0);
        Camera { pos, target, fov_y, aspect, view, view_proj: proj * view }
    }

    /// Verilen derinlikte (z) görünen alanın yarı genişliği ve yarı yüksekliği.
    pub fn half_extent(&self, z: f32) -> (f32, f32) {
        let d = (CAM_Z - z).max(1.0);
        let hh = d * (self.fov_y * 0.5).tan();
        (hh * self.aspect, hh)
    }

    pub fn right(&self) -> Vec3 {
        self.view.row(0).truncate()
    }

    pub fn up(&self) -> Vec3 {
        self.view.row(1).truncate()
    }

    /// Dünya noktasını ekran pikseline çevirir; kameranın arkasındaysa None.
    pub fn project(&self, p: Vec3, w: f32, h: f32) -> Option<(Vec2, f32)> {
        let c = self.view_proj * Vec4::new(p.x, p.y, p.z, 1.0);
        if c.w <= 0.01 {
            return None;
        }
        let ndc = c.truncate() / c.w;
        Some((Vec2::new((ndc.x * 0.5 + 0.5) * w, (0.5 - ndc.y * 0.5) * h), c.w))
    }

    /// Ekran pikselinden dünyaya giden ışın (başlangıç, yön).
    pub fn ray(&self, px: f32, py: f32, w: f32, h: f32) -> (Vec3, Vec3) {
        let ndc = Vec2::new(px / w * 2.0 - 1.0, 1.0 - py / h * 2.0);
        let inv = self.view_proj.inverse();
        let far = inv * Vec4::new(ndc.x, ndc.y, 1.0, 1.0);
        let far = far.truncate() / far.w;
        (self.pos, (far - self.pos).normalize())
    }
}

/// Günün saatine ve sistemin yüküne göre suyun görünümü.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub studio: Studio,
    pub night: f32,
    pub sun_dir: Vec3,
    pub sun_int: f32,
    pub sun_col: Vec3,
    pub amb_up: Vec3,
    pub amb_dn: Vec3,
    pub water_deep: Vec3,
    pub water_mid: Vec3,
    pub water_top: Vec3,
    pub absorb: Vec3,
    pub fog_start: f32,
    pub turbidity: f32,
    pub shaft: f32,
    pub exposure: f32,
    pub glow: f32,
    pub caustic: f32,
}

fn v3(c: [f32; 3]) -> Vec3 {
    Vec3::new(c[0], c[1], c[2])
}

/// `hour`: 0..24 yerel saat. `turbidity`: 0 (berrak) .. 1 (bulanık; bellek doluyken).
pub fn look_for(hour: f32, turbidity: f32, studio: Studio) -> Look {
    let h = hour.rem_euclid(24.0);
    let day = smoothstep(5.3, 7.6, h) * (1.0 - smoothstep(17.6, 20.3, h));
    let night = 1.0 - day;
    // Gün doğumu ve batımında ışık sıcak tonlara kayar.
    let golden = (1.0 - ((h - 6.6).abs() / 1.6).min(1.0)).max(1.0 - ((h - 18.9).abs() / 1.7).min(1.0));
    let golden = golden * golden * (3.0 - 2.0 * golden) * if studio.reef == Reef::Abyss { 0.04 } else { 1.0 };

    // Güneş gün boyunca bir yandan öbür yana geçer; gece ay sabit durur.
    let a = saturate((h - 6.0) / 13.0) * PI;
    let sun_day = Vec3::new(0.62 * a.cos(), -1.0, -0.2 - 0.1 * a.sin()).normalize();
    let moon = Vec3::new(-0.28, -1.0, -0.16).normalize();
    let sun_dir = sun_day.lerp(moon, night).normalize();

    let day_col = Vec3::new(1.0, 0.95, 0.84).lerp(Vec3::new(1.0, 0.56, 0.26), golden);
    let moon_col = Vec3::new(0.5, 0.68, 1.0);
    let sun_col = day_col.lerp(moon_col, night);
    let sun_int = lerp(2.9 - 0.7 * golden, 0.72, night);

    let t = saturate(turbidity);
    let clear = |day_c: u32, night_c: u32| v3(hex(day_c)).lerp(v3(hex(night_c)), night);
    let (mut water_top, mut water_mid, mut water_deep, light, intensity) = match studio.reef {
        Reef::Lagoon => (clear(0x60efde,0x14578c), clear(0x047a91,0x07265a), clear(0x061e40,0x030b21), Vec3::new(1.0,1.0,0.96), 1.0),
        Reef::Ember => (clear(0xffb36a,0xa56074), clear(0x365775,0x30204a), clear(0x161632,0x120922), Vec3::new(1.3,0.69,0.38), 1.04),
        Reef::Moonveil => (clear(0x6066cf,0x44399d), clear(0x191954,0x120f41), clear(0x050922,0x040617), Vec3::new(0.48,0.56,1.35), 0.52),
        Reef::Abyss => (clear(0x185780,0x102d5a), clear(0x04132b,0x02091c), clear(0x030717,0x010310), Vec3::new(0.25,0.69,1.25), 0.18),
        Reef::Pacific => (clear(0x93f2ff,0x2485b8), clear(0x118fc7,0x073873), clear(0x062958,0x031637), Vec3::new(1.09,1.09,0.97), 1.18),
        Reef::Kelp => (clear(0xb6d989,0x356d61), clear(0x216d5b,0x083732), clear(0x072429,0x04141c), Vec3::new(1.21,1.08,0.63), 0.82),
        Reef::Ruins => (clear(0x88dad1,0x346993), clear(0x18617a,0x132b54), clear(0x0c233a,0x071431), Vec3::new(1.25,1.03,0.69), 0.99),
    };
    let sun_col = sun_col * light;
    let sun_int = sun_int * intensity;
    // Bulanık su yeşile döner ve daha az ışık geçirir.
    let murk = Vec3::new(0.62, 1.0, 0.72);
    water_top = water_top.lerp(water_top * murk, t * 0.8) * (1.0 + 0.25 * golden);
    water_mid = water_mid.lerp(water_mid * murk, t * 0.8);
    water_deep = water_deep.lerp(water_deep * murk, t * 0.8);
    // Gün doğumu ve batımında yüzey sıcak tonlara döner; derinlik mavi kalır.
    water_top = water_top.lerp(Vec3::new(0.96, 0.6, 0.36), golden * 0.5);
    water_mid = water_mid.lerp(water_mid * Vec3::new(1.25, 0.95, 0.9), golden * 0.5);

    let amb_up = Vec3::new(0.08,0.052,0.044) * (1.0 - night * 0.70) + (water_top * 0.62 + Vec3::splat(0.01)) * lerp(1.0, 1.15, night);
    let amb_dn = water_deep * 1.25 + water_mid * 0.1;
    let absorb = match studio.reef {
        Reef::Abyss => Vec3::new(0.083,0.047,0.024),
        Reef::Kelp => Vec3::new(0.069,0.034,0.049),
        Reef::Pacific => Vec3::new(0.042,0.026,0.017),
        _ => Vec3::new(0.059,0.036,0.028),
    } * (1.0 + 1.5 * t);
    Look {
        studio,
        night,
        sun_dir,
        sun_int,
        sun_col,
        amb_up,
        amb_dn,
        water_deep,
        water_mid,
        water_top,
        absorb,
        fog_start: lerp(8.0, 3.0, t),
        turbidity: t,
        shaft: lerp(1.0, 0.55, night) * (1.0 + 0.5 * golden) * match studio.reef { Reef::Kelp=>1.33, Reef::Ruins=>1.2, Reef::Abyss=>0.60,_=>1.0 },
        exposure: lerp(1.0, 1.4, night),
        glow: if studio.glow { if matches!(studio.reef,Reef::Moonveil | Reef::Abyss) { 1.0 } else { 0.075 + 0.925 * night } } else { 0.0 },
        caustic: lerp(1.0, 0.75, night) * (1.0 - 0.4 * t),
    }
}

/// Match the optical transition through the strait in scene.wgsl. Landmarks
/// and their navigation bounds stay put as the water and substrate change.
pub(crate) fn abyss_mix(z:f32)->f32 {crate::util::smoothstep(339.,373.,-z)}
#[test]
fn abyss_crossing_has_no_light_step(){
    assert_eq!(abyss_mix(-339.),0.);
    assert_eq!(abyss_mix(-373.),1.);
    assert_eq!(abyss_mix(-356.),0.5);
    for i in 0..340 {
        let z=-339.-i as f32*0.1;
        assert!((0.0..=0.0045).contains(&(abyss_mix(z-0.1)-abyss_mix(z))));
    }
}
pub(crate) fn ember_mix(z:f32)->f32 {crate::util::smoothstep(266.,296.,-z)}
#[test]
fn ember_pass_blends_in_both_directions(){
    assert_eq!(ember_mix(-266.),0.);
    assert_eq!(ember_mix(-296.),1.);
    assert!((ember_mix(-281.)-0.5).abs()<0.0001);
    for i in 0..300 {
        let z=-266.-i as f32*0.1;
        assert!((0.0..=0.0051).contains(&(ember_mix(z-0.1)-ember_mix(z))));
    }
}
pub(crate) fn lagoon_mix(z:f32)->f32 {crate::util::smoothstep(192.,222.,-z)}
#[test]
fn tropical_water_crosses_gradually_in_both_directions(){
    assert_eq!(lagoon_mix(-192.),0.);
    assert_eq!(lagoon_mix(-222.),1.);
    assert!((lagoon_mix(-207.)-0.5).abs()<0.0001);
    for i in 0..300 {
        let z=-192.-i as f32*0.1;
        assert!((0.0..=0.0051).contains(&(lagoon_mix(z-0.1)-lagoon_mix(z))));
    }
}
pub(crate) fn pacific_mix(z:f32)->f32 {crate::util::smoothstep(129.,153.,-z)}
#[test]
fn bluewater_blends_at_both_ends() {
    assert_eq!(pacific_mix(-129.),0.);
    assert_eq!(pacific_mix(-153.),1.);
    assert!((pacific_mix(-141.)-0.5).abs()<0.0001);
    for i in 0..240 {
        let z=-129.-0.1*i as f32;
        assert!((0.0..=0.0063).contains(&(pacific_mix(z-0.1)-pacific_mix(z))));
    }
}
pub(crate) fn forest_mix(z:f32)->f32 {crate::util::smoothstep(76.,98.,-z)}
pub(crate) fn court_mix(z:f32)->f32 {crate::util::smoothstep(24.,46.,-z)}

#[test]
fn forest_light_eases_across_the_full_channel(){
    assert_eq!(forest_mix(-76.),0.);
    assert_eq!(forest_mix(-98.),1.);
    assert!((forest_mix(-87.)-0.5).abs()<0.0001);
    for i in 0..220{
        let z=-76.-0.1*i as f32;
        assert!((0.0..=0.007).contains(&(forest_mix(z-0.1)-forest_mix(z))));
    }
}

#[test]
fn strait_light_eases_across_the_full_channel() {
    assert_eq!(court_mix(-24.),0.);
    assert_eq!(court_mix(-46.),1.);
    assert!((court_mix(-35.)-0.5).abs()<0.0001);
    let mut prev=0.;
    for i in 1..=220 {
        let w=court_mix(-24.-0.1*i as f32);
        assert!((prev..=prev+0.007).contains(&w));
        prev=w;
    }
}
pub fn connected_look(hour:f32, haze:f32, studio:Studio, z:f32) -> Look {
    let mut c=look_for(hour,haze,studio);
    let q=court_mix(z);
    if q<=0. {return c;}
    let r=look_for(hour,haze,Studio{reef:Reef::Ruins,..studio});
    c.water_top=c.water_top.lerp(r.water_top,q);
    c.water_mid=c.water_mid.lerp(r.water_mid*Vec3::new(0.85,1.3,1.05),q);
    c.water_deep=c.water_deep.lerp(r.water_deep,q);
    c.amb_up=c.amb_up.lerp(r.amb_up*1.18,q);
    c.amb_dn=c.amb_dn.lerp(r.amb_dn*1.2,q);
    c.absorb=c.absorb.lerp(r.absorb,q);
    c.sun_int=crate::util::lerp(c.sun_int,r.sun_int,q);
    c.sun_col=c.sun_col.lerp(r.sun_col,q);
    c.shaft=crate::util::lerp(c.shaft,r.shaft,q);
    let t=forest_mix(z);
    if t>0. {
        let k=look_for(hour,haze,Studio{reef:Reef::Kelp,..studio});
        c.water_top=c.water_top.lerp(k.water_top*Vec3::new(0.62,0.95,1.57),t);
        c.water_mid=c.water_mid.lerp(k.water_mid*Vec3::new(0.57,0.82,1.1),t);
        c.water_deep=c.water_deep.lerp(k.water_deep,t);
        c.amb_up=c.amb_up.lerp(k.amb_up*Vec3::new(0.53,0.63,1.13),t);
        c.amb_dn=c.amb_dn.lerp(k.amb_dn*Vec3::new(0.76,1.11,1.37),t);
        c.absorb=c.absorb.lerp(k.absorb*Vec3::new(1.42,1.26,0.93),t);
        c.sun_int=crate::util::lerp(c.sun_int,k.sun_int*0.91,t);
        c.sun_col=c.sun_col.lerp(k.sun_col*Vec3::new(1.03,1.0,1.49),t);
        c.shaft=crate::util::lerp(c.shaft,k.shaft*1.03,t);
    }
    let b=pacific_mix(z);
    if b>0. {
        let p=look_for(hour,haze,Studio{reef:Reef::Pacific,..studio});
        c.water_top=c.water_top.lerp(p.water_top*Vec3::new(0.68,1.0,1.06),b);
        c.water_mid=c.water_mid.lerp(p.water_mid*Vec3::new(0.55,0.82,1.02),b);
        c.water_deep=c.water_deep.lerp(p.water_deep*Vec3::new(0.67,0.95,1.42),b);
        c.amb_up=c.amb_up.lerp(p.amb_up*Vec3::new(0.81,0.62,0.74),b);
        c.amb_dn=c.amb_dn.lerp(p.amb_dn*1.39,b);
        c.absorb=c.absorb.lerp(p.absorb*Vec3::new(1.37,1.14,1.31),b);
        c.sun_int=crate::util::lerp(c.sun_int,p.sun_int*0.81,b);
        c.sun_col=c.sun_col.lerp(p.sun_col*Vec3::new(1.06,1.02,0.94),b);
        c.shaft=crate::util::lerp(c.shaft,p.shaft*1.02,b);
    }
    let l=lagoon_mix(z);
    if l>0. {
        let p=look_for(hour,haze,Studio{reef:Reef::Lagoon,..studio});
        c.water_top=c.water_top.lerp(p.water_top*Vec3::new(1.09,1.03,0.92),l);
        c.water_mid=c.water_mid.lerp(p.water_mid*Vec3::new(0.72,1.14,0.94),l);
        c.water_deep=c.water_deep.lerp(p.water_deep*Vec3::new(0.72,1.36,1.02),l);
        c.amb_up=c.amb_up.lerp(p.amb_up*Vec3::new(0.91,0.7,0.76),l);
        c.amb_dn=c.amb_dn.lerp(p.amb_dn*Vec3::new(1.25,1.72,1.55),l);
        c.absorb=c.absorb.lerp(p.absorb*Vec3::new(0.74,0.62,0.84),l);
        c.sun_int=crate::util::lerp(c.sun_int,p.sun_int*0.92,l);
        c.sun_col=c.sun_col.lerp(p.sun_col*Vec3::new(1.14,1.04,0.86),l);
        c.shaft=crate::util::lerp(c.shaft,p.shaft*1.26,l);
    }
    let e=ember_mix(z);
    if e>0. {
        let p=look_for(hour,haze,Studio{reef:Reef::Ember,..studio});
        c.water_top=c.water_top.lerp(p.water_top*Vec3::new(1.01,0.89,1.21),e);
        c.water_mid=c.water_mid.lerp(p.water_mid*Vec3::new(0.83,0.65,0.94),e);
        c.water_deep=c.water_deep.lerp(p.water_deep*Vec3::new(1.21,0.8,1.09),e);
        c.amb_up=c.amb_up.lerp(p.amb_up*Vec3::new(0.56,0.71,1.02),e);
        c.amb_dn=c.amb_dn.lerp(p.amb_dn*Vec3::new(1.51,0.81,1.18),e);
        c.absorb=c.absorb.lerp(p.absorb,e);
        c.sun_int=crate::util::lerp(c.sun_int,p.sun_int*0.89,e);
        c.sun_col=c.sun_col.lerp(p.sun_col*Vec3::new(0.93,1.09,1.4),e);
        c.shaft=crate::util::lerp(c.shaft,p.shaft*1.09,e);
    }
    let d=abyss_mix(z);
    if d>0. {
        let p=look_for(hour,haze,Studio{reef:Reef::Abyss,..studio});
        c.water_top=c.water_top.lerp(p.water_top*Vec3::new(0.55,0.67,0.93),d);
        c.water_mid=c.water_mid.lerp(p.water_mid*Vec3::new(0.86,1.32,1.68),d);
        c.water_deep=c.water_deep.lerp(p.water_deep*Vec3::new(0.86,0.89,1.22),d);
        c.amb_up=c.amb_up.lerp(p.amb_up*Vec3::new(0.72,1.14,1.35),d);
        c.amb_dn=c.amb_dn.lerp(p.amb_dn*Vec3::new(1.84,1.09,1.51),d);
        c.absorb=c.absorb.lerp(p.absorb,d);
        c.sun_int=crate::util::lerp(c.sun_int,p.sun_int*0.64,d);
        c.sun_col=c.sun_col.lerp(p.sun_col*Vec3::new(0.61,0.97,1.43),d);
        c.shaft=crate::util::lerp(c.shaft,p.shaft*0.69,d);
    }
    c
}

/// Gölge haritası için güneşin gözünden dik izdüşüm.
pub fn light_view_proj(sun_dir: Vec3) -> Mat4 {
    let center = Vec3::new(0.0, 0.0, -4.0);
    let eye = center - sun_dir * 40.0;
    let view = Mat4::look_at_rh(eye, center, Vec3::Z);
    let proj = Mat4::orthographic_rh(-25.0, 25.0, -21.0, 21.0, 20.0, 62.0);
    proj * view
}

/// `time`: gölgelendiricilerin gördüğü (sarılmış) zaman. `drift`: parçacıkların akıntıyla
/// kat ettiği toplam yol.
pub fn globals(cam: &Camera, look: &Look, time: f32, current: f32, drift: f32, w: u32, h: u32) -> Globals {
    let (wf, hf) = (w.max(1) as f32, h.max(1) as f32);
    let r = cam.right();
    let u = cam.up();
    let v4 = |v: Vec3, w: f32| [v.x, v.y, v.z, w];
    Globals {
        view_proj: cam.view_proj.to_cols_array_2d(),
        inv_view_proj: cam.view_proj.inverse().to_cols_array_2d(),
        light_vp: (light_view_proj(look.sun_dir) * Mat4::from_translation(Vec3::Z * (-cam.pos.z - 8.).clamp(0.,185.))).to_cols_array_2d(),
        cam_pos: v4(cam.pos, time),
        sun_dir: v4(look.sun_dir, look.sun_int),
        sun_col: v4(look.sun_col, look.caustic),
        amb_up: v4(look.amb_up, SURFACE_Y),
        amb_dn: v4(look.amb_dn, FLOOR_Y),
        water_deep: v4(look.water_deep, drift),
        water_mid: v4(look.water_mid, look.fog_start),
        water_top: v4(look.water_top, look.turbidity),
        screen: [wf, hf, 1.0 / wf, 1.0 / hf],
        misc: [look.night, current, look.shaft, look.exposure],
        absorb: v4(look.absorb, look.glow),
        cam_right: v4(r, look.studio.reef as u8 as f32),
        cam_up: v4(u, look.studio.garden as u8 as f32),
        ocean:[0.,0.,0.,time], wake:[0.;4],
        visitor_style: [1.;4],
        shore:[0.,-5.9,1.,0.], prior_shore:[0.,-5.9,1.,0.], gait:[0.;4], prior_gait:[0.;4], stance:[0.;4],feet:[[0.;4];8],prior_feet:[[0.;4];8],
        berth:env::wreck::berth(look.studio.reef,0),
        imprints:[[0.;4];8],
        coral:[look.studio.glow as u8 as f32,0.,1.,0.],
        previous:cam.view_proj.to_cols_array_2d(), jitter:[0.;4],
        deep: [look.studio.life as u8 as f32, 1.0, 1.0, 0.0],
    }
}
