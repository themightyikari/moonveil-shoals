//! Tür tanımından üç boyutlu balık geometrisi üretir.
//!
//! Model uzayı: +X burun yönü, +Y yukarı, +Z balığın sağı. Gövde boyu 1 birimdir.

mod anatomy;
mod giants;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;

use super::species::*;
use crate::util::{lerp, smoothstep, PI, TAU};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct FishVertex {
    pub pos: [f32; 3],
    pub nrm: [f32; 3],
    pub uv: [f32; 2],
    pub part: f32,
    pub flex: f32,
    pub aux: [f32; 3],
}

pub struct FishMesh {
    pub verts: Vec<FishVertex>,
    pub idx: Vec<u32>,
    /// Gövde dokusunda gözün yeri ve yarıçapı (u, v, du, dv): boyacı göz çukurunu buraya çizer.
    pub eye_uv: [f32; 4],
    /// Model merkezinden en uzak nokta (gövde boyu birimi).
    #[cfg_attr(not(test), allow(dead_code))]
    pub radius: f32,
}

// --- Doku atlası yerleşimi (texgen ile ortak) -------------------------------

pub const BODY_U0: f32 = 0.004;
pub const BODY_U1: f32 = 0.996;
pub const BODY_V0: f32 = 0.008;
pub const BODY_V1: f32 = 0.492;

/// Gövde parametresi (u boyunca, v sırttan karına) -> atlas koordinatı.
// Allocate 44% more samples at the muzzle and tail ends. Monotonic on
// [0,1], symmetric about 0.5 to preserve the two halves of the ray atlas.
pub(super) fn body_axis(u:f32)->f32 {u+0.44*u*(1.-u)*(1.-2.*u)}
pub fn body_uv(u: f32, v: f32) -> [f32; 2] {
    [lerp(BODY_U0, BODY_U1, body_axis(u)), lerp(BODY_V0, BODY_V1, v)]
}

/// Yüzgeç karosunun atlastaki dikdörtgeni: (x0, y0, x1, y1).
pub fn tile_rect(tile: u32) -> (f32, f32, f32, f32) {
    let col = (tile % 4) as f32;
    let row = (tile / 4) as f32;
    (
        col * 0.25 + 0.008,
        0.5 + row * 0.25 + 0.008,
        (col + 1.0) * 0.25 - 0.008,
        0.5 + (row + 1.0) * 0.25 - 0.008,
    )
}

pub fn tile_uv(tile: u32, a: f32, b: f32) -> [f32; 2] {
    let (x0, y0, x1, y1) = tile_rect(tile);
    [lerp(x0, x1, a), lerp(y0, y1, b)]
}

// --- Gövde yüzeyi ---------------------------------------------------------------

/// Gövde yüzeyinde bir nokta. `theta`: 0 sırt, π/2 sağ yan, π karın.
pub fn ring_point(b: &BodySpec, u: f32, theta: f32) -> Vec3 {
    let d = b.dorsal.eval(u).max(0.0);
    let v = b.ventral.eval(u).max(0.0);
    let w = b.width.eval(u).max(0.0);
    let c = (d - v) * 0.5;
    let hh = (d + v) * 0.5;
    let (st, ct) = theta.sin_cos();
    let pz = st * lerp(1.0, st.abs(), b.pinch);
    Vec3::new(0.5 - u, c + hh * ct, w * pz)
}

pub fn ring_normal(b: &BodySpec, u: f32, theta: f32) -> Vec3 {
    let e = 1.5e-3;
    let pu = ring_point(b, (u + e).min(1.0), theta) - ring_point(b, (u - e).max(0.0), theta);
    let pt = ring_point(b, u, theta + e) - ring_point(b, u, theta - e);
    let n = pu.cross(pt);
    if n.length_squared() < 1e-16 {
        Vec3::X
    } else {
        n.normalize()
    }
}

/// Yan görünüşteki yükseklikten (gövde ekseninden y) halka açısını bulur.
fn theta_for_height(b: &BodySpec, u: f32, y: f32) -> f32 {
    let d = b.dorsal.eval(u).max(1e-4);
    let v = b.ventral.eval(u).max(1e-4);
    let c = (d - v) * 0.5;
    let hh = (d + v) * 0.5;
    ((y - c) / hh).clamp(-0.92, 0.92).acos()
}

// --- Kurucu -----------------------------------------------------------------------

#[derive(Default)]
struct Builder {
    verts: Vec<FishVertex>,
    idx: Vec<u32>,
}

impl Builder {
    fn push(&mut self, pos: Vec3, nrm: Vec3, uv: [f32; 2], part: f32, flex: f32, aux: [f32; 3]) -> u32 {
        self.verts.push(FishVertex { pos: pos.to_array(), nrm: nrm.to_array(), uv, part, flex, aux });
        (self.verts.len() - 1) as u32
    }

    fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.idx.extend_from_slice(&[a, b, c]);
    }

    /// Üçgeni, yüzey normali `want` yönüne bakacak sırayla ekler.
    fn tri_facing(&mut self, a: u32, b: u32, c: u32, want: Vec3) {
        let p = |i: u32| Vec3::from_array(self.verts[i as usize].pos);
        let n = (p(b) - p(a)).cross(p(c) - p(a));
        if n.dot(want) >= 0.0 {
            self.tri(a, b, c);
        } else {
            self.tri(a, c, b);
        }
    }

    /// (na+1)×(nb+1) köşeli bir ızgarayı üçgenler. Köşeler satır satır (a dışta) eklenmiş olmalı.
    fn grid(&mut self, base: u32, na: u32, nb: u32) {
        for ia in 0..na {
            for ib in 0..nb {
                let a = base + ia * (nb + 1) + ib;
                let b = a + 1;
                let c = a + (nb + 1);
                let d = c + 1;
                self.tri(a, c, b);
                self.tri(b, c, d);
            }
        }
    }

    /// Bir ızgaranın normallerini komşu köşelerden hesaplar.
    fn grid_normals(&mut self, base: u32, na: u32, nb: u32) {
        let at = |v: &Vec<FishVertex>, ia: u32, ib: u32| Vec3::from_array(v[(base + ia * (nb + 1) + ib) as usize].pos);
        let mut out = Vec::with_capacity(((na + 1) * (nb + 1)) as usize);
        for ia in 0..=na {
            for ib in 0..=nb {
                let a0 = at(&self.verts, ia.saturating_sub(1), ib);
                let a1 = at(&self.verts, (ia + 1).min(na), ib);
                let b0 = at(&self.verts, ia, ib.saturating_sub(1));
                let b1 = at(&self.verts, ia, (ib + 1).min(nb));
                let n = (a1 - a0).cross(b1 - b0);
                out.push(if n.length_squared() < 1e-16 { Vec3::Z } else { n.normalize() });
            }
        }
        for (i, n) in out.into_iter().enumerate() {
            self.verts[base as usize + i].nrm = n.to_array();
        }
    }
}

// --- Üretim -------------------------------------------------------------------

pub fn generate(sp: &Species) -> FishMesh {
    if matches!(sp.id, SpeciesId::Orca | SpeciesId::Megalodon | SpeciesId::Shark) { return giants::generate(sp); }
    if sp.id == SpeciesId::Manta {
        return manta(sp);
    }
    let mut b = Builder::default();
    body(sp, &mut b);
    for f in &sp.median {
        median_fin(sp, f, &mut b);
    }
    if let Some(c) = &sp.caudal {
        caudal_fin(sp, c, &mut b);
    }
    for f in &sp.paired {
        paired_fin(sp, f, 1.0, &mut b);
        paired_fin(sp, f, -1.0, &mut b);
    }
    let eye_uv = eyes(sp, &mut b);
    finish(b, eye_uv)
}

fn finish(b: Builder, eye_uv: [f32; 4]) -> FishMesh {
    let radius = b
        .verts
        .iter()
        .map(|v| Vec3::from_array(v.pos).length())
        .fold(0.0f32, f32::max);
    FishMesh { verts: b.verts, idx: b.idx, eye_uv, radius }
}

fn station_u(i: usize, ns: usize) -> f32 {
    let t = i as f32 / (ns - 1) as f32;
    lerp(t, t * t * (3.0 - 2.0 * t), 0.55)
}

// Operculum, cheek, jaw and orbital relief. The two halves share
// the same profile so the silhouette stays symmetric through a turn.
fn contour(sp:&Species,u:f32,theta:f32)->Vec3 {
    let mut p = ring_point(&sp.body,u,theta);
    let y=theta.cos();
    // A muscular shoulder tapers into the peduncle. Reef grazers are
    // flatter in section than open-water sprinters.
    let shoulder=(-((u-0.355)/0.17).powi(2)).exp();
    let line=(-((y-0.12)/0.115).powi(2)).exp();
    let waist=(-((u-0.78)/0.165).powi(2)).exp();
    let (breadth,keel)=match sp.id {
        SpeciesId::Bonito=>(0.13,0.13), SpeciesId::Bream=>(0.085,0.065),
        SpeciesId::Sardine=>(0.042,0.09), SpeciesId::Grouper=>(0.18,0.081),
        SpeciesId::BlueTang|SpeciesId::YellowTang|SpeciesId::Idol=>(0.051,0.091),
        SpeciesId::Whale=>(0.053,0.13),_=>(0.07,0.06)
    };
    p.z*=1.+breadth*shoulder*(1.-0.39*line)+waist*(0.21*line-keel);
    let mound=|x:f32,w:f32| (-(x/w).powi(2)).exp();
    let brow=mound(u-sp.eye.u,0.044)*mound(y-0.59,0.24);
    let rib=mound(y-0.06,0.145);
    let taper=smoothstep(0.72,0.95,u);
    let muzzle=smoothstep(0.116,0.,u);
    // Species cross sections follow different feeding and swimming mechanics.
    match sp.id {
        SpeciesId::Sardine=>{
            p.y*=1.-0.165*taper+0.074*shoulder;
            p.z*=1.+0.15*shoulder-0.141*taper+0.064*brow;
        }
        SpeciesId::Bream=>{
            p.y*=1.+0.114*shoulder*smoothstep(-0.26,0.68,y);
            p.z*=1.+0.176*shoulder+0.09*brow;
        }
        SpeciesId::Clown=>{
            p.x+=0.012*muzzle*(1.-0.77*y*y);
            p.y*=1.+0.196*muzzle+0.054*shoulder;
            p.z*=1.+0.36*muzzle+0.11*brow;
        }
        SpeciesId::BlueTang=>{
            let back=mound(u-0.416,0.241)*smoothstep(0.,0.7,y);
            p.y+=0.021*back;
            p.z*=1.+0.083*brow+0.212*shoulder*line-0.12*taper;
        }
        SpeciesId::YellowTang|SpeciesId::Idol=>{
            let length=if sp.id==SpeciesId::Idol{0.061}else{0.028};
            p.x+=length*muzzle;
            p.y-=length*muzzle*0.32;
            p.y*=1.-0.14*muzzle;
            p.z*=1.-0.30*muzzle+0.122*brow;
        }
        SpeciesId::Bonito=>{
            p.z*=1.+0.17*shoulder;
            p.z+=theta.sin()*0.0095*mound(u-0.896,0.083)*rib;
            p.y*=1.-0.056*taper;
        }
        SpeciesId::Whale=>{
            let skull=mound(u-0.133,0.13);
            let bumps=(u*391.).cos().max(0.).powi(3)*mound(y-0.47,0.236)*skull;
            p.z*=1.+0.144*skull+0.045*bumps;
            p.y+=0.021*skull*smoothstep(0.,0.91,y)+0.005*bumps;
            p.y-=0.002*(theta*52.).sin()*smoothstep(-0.18,-0.81,y)*mound(u-0.25,0.191)*smoothstep(0.,0.045,u);
        }
        _=>{}
    }
    if sp.id==SpeciesId::Grouper {
        // Coral hind. The lower lip projects ahead of the upper jaw. The
        // curved folds meet at the same mouth seam for the entire strike.
        let d=y-0.062+3.74*u;
        let boulder=|s:f32,w:f32| (-(s/w).powi(2)).exp();
        let mask=boulder(u,0.124);
        let roll=(boulder(d+0.195,0.135)+0.89*boulder(d-0.162,0.119))*mask;
        let pressed=mask*boulder(d,0.078);
        let chin=mask*smoothstep(-0.01,-0.44,d);
        p.x+=0.016*chin + 0.009*roll - 0.006*pressed;
        p.y+=0.016*boulder(u,0.063)-0.003*chin;
        p.z*=1.+0.123*roll-0.061*pressed+0.093*chin;
        let cheek=boulder(u-0.216,0.054)*boulder(y+0.093,0.38);
        let hood=boulder(u-0.15,0.049)*boulder(y-0.696+0.61*(u-0.15),0.138);
        let orbit=boulder(u-0.146,0.026)*boulder(y-0.57,0.24);
        let jaw=boulder(u-0.153,0.022)*boulder(d+0.083,0.16);
        p.z+=theta.sin()*(0.012*cheek+0.009*hood-0.003*orbit+0.006*jaw);
    }
    if sp.gill_u > 0.0 && sp.id != SpeciesId::Shark {
        let g = sp.gill_u - 0.055*(y-0.05).powi(2);
        let cheek = (-((u-g+0.034)/0.048).powi(2)).exp();
        let groove = (-((u-g-0.006)/0.014).powi(2)).exp();
        let throat = (-((y+0.16)/0.69).powi(4)).exp();
        p.z *= 1.0+(0.092*cheek-0.041*groove)*throat;
        let jaw = if sp.id==SpeciesId::Grouper {0.115} else {0.056};
        let lip = (-((u/jaw)*1.48).powi(2)).exp();
        let crease = (-((y+0.19+u*3.0)/0.15).powi(2)).exp();
        p.x += lip*(0.009-(0.011*crease+0.005*y)*(u/0.009).min(1.0));
        p.z *= 1.0+lip*(0.30-0.22*crease);
        p.y *= 1.0+0.16*lip;
    }
    // Taper the caudal wrist into a shallow fan, extending the centre
    // behind the margins so the dorsal and ventral rays emerge gradually.
    if sp.id!=SpeciesId::Whale {
        let wrist=smoothstep(0.913,1.,u);
        p.x+=wrist*(0.014*y*y-0.009);
        p.z*=1.-0.81*wrist;
    }
    p
}

/// The lips share their resting edge. The lining unfolds only when the fish
/// takes food, leaving the original profile and shadow intact while cruising.
fn oral_lining(out: &mut Builder, pairs: &[(u32, u32)]) {
    const ROWS: [(f32, f32); 11] = [
        (0., 0.), (0.04, 0.024), (0.085, 0.12), (0.16, 0.39),
        (0.31, 0.81), (0.5, 1.), (0.69, 0.81), (0.84, 0.39),
        (0.915, 0.12), (0.96, 0.024), (1., 0.),
    ];
    let first = out.verts.len() as u32;
    for &(top, bottom) in pairs {
        let a = out.verts[top as usize];
        let b = out.verts[bottom as usize];
        let fold = smoothstep(0., 0.25, a.flex - b.flex);
        for (t, inset) in ROWS {
            let mut v = a;
            v.part = PART_MOUTH;
            v.flex = if t == 1. { b.flex } else { lerp(a.flex, b.flex, t) };
            v.aux = [inset * fold, t, a.aux[2]];
            out.verts.push(v);
        }
    }
    out.grid(first, pairs.len() as u32 - 1, ROWS.len() as u32 - 1);
}

fn body(sp: &Species, out: &mut Builder) {
    let bs = &sp.body;
    let detailed = sp.id != SpeciesId::Sardine;
    let ns = if detailed { if sp.id==SpeciesId::Grouper{264}else{160} } else { (bs.stations as usize).max(72) };
    let nr = if detailed { if sp.id==SpeciesId::Grouper{108}else{68} } else { (bs.ring as usize).max(32) };
    let base = out.verts.len() as u32;
    let (hinge, y0, slope) = lip_line(sp.id);
    let shark = sp.id == SpeciesId::Shark;
    let start = if shark { (0..ns).find(|&i| station_u(i, ns) >= 0.082).unwrap() } else { 0 };
    let end = (start..ns).find(|&i| station_u(i, ns) >= hinge).unwrap();
    let cut = if shark { nr / 3 + 2 } else { nr / 4 + usize::from(detailed) };
    let (raise, drop) = match sp.id {
        SpeciesId::Shark => (0., 0.77),
        SpeciesId::Whale => (0.025, 0.32),
        SpeciesId::Grouper => (0.13, 0.66),
        SpeciesId::YellowTang | SpeciesId::Idol => (0.14, 0.56),
        _ => (0.12, 0.62),
    };
    // Each side has a ring vertex on the exact painted lip line. The lower
    // surface gets an independent copy there. Shark mouths begin under the snout.
    let mut lower = Vec::new();
    for i in 0..ns {
        let u = station_u(i, ns);
        let weight = smoothstep(hinge, lerp(station_u(start, ns), hinge, 0.45), u);
        let seam = (y0 + slope * u).clamp(-0.89, 0.5).acos();
        let align = smoothstep(hinge + 0.058, hinge, u);
        for j in 0..nr {
            let k = j.min(nr - j);
            let side = if k <= cut {
                seam * k as f32 / cut as f32
            } else {
                lerp(seam, PI, (k - cut) as f32 / (nr / 2 - cut) as f32)
            };
            let angle = lerp(TAU * k as f32 / nr as f32, side, align);
            let theta = if j <= nr / 2 { angle } else { -angle };
            let p = contour(sp,u,theta);
            let e=0.001;
            let along = contour(sp,(u+e).min(1.0),theta)-contour(sp,(u-e).max(0.0),theta);
            let around = contour(sp,u,theta+e)-contour(sp,u,theta-e);
            let n = along.cross(around).try_normalize().unwrap_or(Vec3::X);
            let v = angle / PI;
            let upper = raise * weight * smoothstep(sp.eye.u * 0.74, 0., u);
            out.push(p, n, body_uv(u, v), PART_BODY, upper, [u, v, 0.5 - hinge]);
        }
    }
    let index = |i: usize, j: usize| base + (i * nr + j % nr) as u32;
    for i in start..=end {
        let u = station_u(i, ns);
        let flex = -drop * smoothstep(hinge, lerp(station_u(start, ns), hinge, 0.45), u);
        for j in cut..=nr-cut {
            let original = index(i, j);
            let mut v = out.verts[original as usize];
            v.flex = flex;
            let idx = if j == cut || j == nr-cut || i == start {
                out.verts.push(v);
                out.verts.len() as u32 - 1
            } else {
                out.verts[original as usize] = v;
                original
            };
            lower.push(idx);
        }
    }
    let jaw = |i: usize, j: usize| lower[(i - start) * (nr - 2 * cut + 1) + j - cut];
    for i in 0..ns - 1 {
        for j in 0..nr {
            let at = |row, col| if (start..end).contains(&i) && (cut..nr-cut).contains(&j) {
                jaw(row, col)
            } else {
                index(row, col)
            };
            out.tri(at(i, j), at(i + 1, j), at(i, j + 1));
            out.tri(at(i, j + 1), at(i + 1, j), at(i + 1, j + 1));
        }
    }
    let edge = |i, j| (index(i,j), jaw(i,j));
    let mut lips: Vec<_> = (start..=end).rev().map(|i| edge(i,cut)).collect();
    if shark {
        lips.extend((cut+1..nr-cut).map(|j| edge(start,j)));
    } else {
        // Close blunt snouts with two separate caps that travel with each jaw.
        for j in nr-cut+1..nr+cut {
            out.tri_facing(index(0,nr-cut), index(0,j), index(0,j+1), Vec3::X);
        }
        for j in cut+1..nr-cut {
            out.tri_facing(jaw(0,cut), jaw(0,j), jaw(0,j+1), Vec3::X);
        }
    }
    lips.extend((start..=end).map(|i| edge(i,nr-cut)));
    oral_lining(out, &lips);
    let chin = out.verts[lips[lips.len() / 2].1 as usize];
    anatomy::tongue(sp, out, Vec3::from_array(chin.pos), 0.5 - hinge, drop);
    anatomy::opercula(sp, out);
    // Kuyruk sapının ucunu kapat.
    let tail = Vec3::new(if sp.id==SpeciesId::Whale{-0.5}else{-0.509}, (bs.dorsal.eval(1.0) - bs.ventral.eval(1.0)) * 0.5, 0.0);
    let center = out.push(tail, -Vec3::X, body_uv(1.0, 0.5), PART_BODY, 0.0, [1.0, 0.5, 0.0]);
    let last = base + ((ns - 1) * nr) as u32;
    for j in 0..nr {
        out.tri_facing(center, last + j as u32, last + ((j + 1) % nr) as u32, -Vec3::X);
    }
}

fn median_fin(sp: &Species, f: &MedianFin, out: &mut Builder) {
    if f.tile==TILE_FINLET{
        // Finlets are individually swept blades with a visible gap between
        // successive roots. A single serrated membrane would bridge the gaps.
        let sign=if f.ventral{-1.}else{1.};
        for i in 0..7 {
            let u=lerp(f.u0,f.u1,i as f32/7.);
            let b=out.verts.len() as u32;
            let rim=|at:f32|if f.ventral{-sp.body.ventral.eval(at)}else{sp.body.dorsal.eval(at)};
            for j in 0..=7 {
                let a=j as f32/7.;
                let base=u+0.024*a;
                let h=(0.036-0.0021*i as f32)*(1.-a).sqrt();
                for k in 0..=4{
                    let t=k as f32/4.;
                    let pt=Vec3::new(0.5-base-(0.022-0.011*a)*t,rim(base)+sign*(t*h-0.005),0.);
                    out.push(pt,Vec3::Z,tile_uv(f.tile,a,t),f.part,t,[a,t,0.]);
                }
            }
            out.grid(b,7,4);
        }
        return;
    }
    let (na,nb)=(f.na*2,f.nb+f.nb/2);
    let base = out.verts.len() as u32;
    let sign = if f.ventral { -1.0 } else { 1.0 };
    for ia in 0..=na {
        let a = ia as f32 / na as f32;
        let u = lerp(f.u0, f.u1, a);
        let edge = contour(sp,u,if f.ventral{PI}else{0.}).y;
        let embed = 0.014;
        let spiny = f.tile == TILE_DORSAL && matches!(sp.id,SpeciesId::Grouper|SpeciesId::Clown|SpeciesId::Bream|SpeciesId::BlueTang|SpeciesId::YellowTang);
        let ray = (a*TAU*if sp.id==SpeciesId::Grouper {15.0} else {12.0}).cos();
        let h = f.height.eval(a).max(0.0) * if sp.id==SpeciesId::Grouper && spiny {
            let spike=(0.5+0.5*(a*TAU*19.0).cos()).powi(4);
            let web=smoothstep(0.59,0.41,a);
            0.96+web*(0.30*spike-0.109)+(1.-web)*0.044*ray
        }else if spiny {1.0+(0.115-0.095*a)*ray} else {1.0};
        let rake0 = lerp(f.rake.0, f.rake.1, a).to_radians();
        let curl = f.curl.to_radians();
        let dir_at = |t: f32| {
            let ang = rake0 + curl * t * t;
            Vec3::new(-ang.sin(), sign * ang.cos(), 0.0)
        };
        // Kök gövdenin biraz içinde başlar ki dalgalanırken boşluk açılmasın.
        let mut p = Vec3::new(0.5 - u, edge, 0.0) - dir_at(0.0) * embed;
        for ib in 0..=nb {
            let bb = ib as f32 / nb as f32;
            if ib > 0 {
                let mid = (ib as f32 - 0.5) / nb as f32;
                p += dir_at(mid) * ((h + embed) / nb as f32);
            }
            let cup=if spiny {0.004*ray+0.008*(a*PI).sin()} else {0.002*(a*TAU).sin()};
            out.push(p+Vec3::Z*cup*bb*bb, Vec3::Z, tile_uv(f.tile, a, bb), f.part, bb, [a, bb, 0.0]);
        }
    }
    out.grid(base, na, nb);
    out.grid_normals(base, na, nb);
}

fn caudal_fin(sp: &Species, f: &CaudalFin, out: &mut Builder) {
    let (na,nb)=(f.na*2,f.nb+f.nb/2);
    let bs = &sp.body;
    let base = out.verts.len() as u32;
    let top = bs.dorsal.eval(1.0);
    let bot = bs.ventral.eval(1.0);
    let wid = bs.width.eval(1.0);
    let embed = 0.035;
    for ia in 0..=na {
        let a = ia as f32 / na as f32;
        let ang0 = lerp(f.spread.0, -f.spread.1, a).to_radians();
        let scallop = if f.horizontal {-0.012*(-((a-0.5)/0.035).powi(2)).exp()+0.0028*(a*TAU*18.0).cos()} else {0.0035*(a*TAU*14.0).cos()};
        let len = f.len.eval(a).max(0.0) + embed + scallop;
        // Loblar uca doğru hafifçe geriye kıvrılır.
        let dir_at = |t: f32| {
            let ang = ang0 * (1.0 - 0.28 * t);
            if f.horizontal {
                Vec3::new(-ang.cos(), 0.0, ang.sin())
            } else {
                Vec3::new(-ang.cos(), ang.sin(), 0.0)
            }
        };
        let mut p = if f.horizontal {
            Vec3::new(-0.5 + embed, (top - bot) * 0.5, lerp(wid, -wid, a) * 0.85)
        } else {
            Vec3::new(-0.5 + embed, lerp(top, -bot, a) * 0.9, 0.0)
        };
        for ib in 0..=nb {
            let bb = ib as f32 / nb as f32;
            if ib > 0 {
                let mid = (ib as f32 - 0.5) / nb as f32;
                p += dir_at(mid) * (len / nb as f32);
            }
            let n = if f.horizontal { Vec3::Y } else { Vec3::Z };
            let bow = 0.014*(a*PI).sin()*(bb*PI).sin() + 0.004*(a*TAU*7.0).sin()*bb;
            out.push(p+n*bow, n, tile_uv(TILE_CAUDAL, a, bb), PART_CAUDAL, bb, [a, bb, 0.0]);
        }
    }
    out.grid(base, na, nb);
    out.grid_normals(base, na, nb);
}

fn paired_fin(sp: &Species, f: &PairedFin, side: f32, out: &mut Builder) {
    let (na,nb)=(f.na*2,f.nb+f.nb/2);
    let bs = &sp.body;
    let theta = f.theta.to_radians();
    let mut h = contour(sp, f.u, theta);
    let mut n = ring_normal(bs, f.u, theta);
    h.z *= side;
    n.z *= side;
    let hinge = h - n * 0.006;
    let sw = f.sweep.to_radians();
    let dr = f.drop.to_radians();
    let c = Vec3::new(-sw.cos() * dr.cos(), -dr.sin(), side * sw.sin() * dr.cos()).normalize();
    let e_vert = (Vec3::Y - c * c.dot(Vec3::Y)).normalize();
    let e_flat = (Vec3::X - c * c.dot(Vec3::X)).normalize();
    let e2 = e_vert.lerp(e_flat, f.flat).normalize();
    let nrm = c.cross(e2).normalize();
    let base = out.verts.len() as u32;
    for ia in 0..=na {
        let a = ia as f32 / na as f32;
        let phi = lerp(f.fan.0, f.fan.1, a).to_radians();
        let dir = c * phi.cos() + e2 * phi.sin();
        let len = f.len.eval(a).max(0.0);
        for ib in 0..=nb {
            let bb = ib as f32 / nb as f32;
            let camber = side*len*bb*(0.15*(PI*a).sin()*(1.0-bb)+0.037*(TAU*a).sin()*bb);
            let flute=0.009*len*bb*bb*(a*TAU*12.).cos();
            let p = hinge + dir * (len * bb) + nrm*(camber+flute);
            out.push(p, nrm, tile_uv(f.tile, a, bb), f.part, bb, hinge.to_array());
        }
    }
    out.grid(base, na, nb);
    out.grid_normals(base, na, nb);
}

fn eyes(sp: &Species, out: &mut Builder) -> [f32; 4] {
    let bs = &sp.body;
    let e = sp.eye;
    let theta = theta_for_height(bs, e.u, e.y);
    let hh = (bs.dorsal.eval(e.u) + bs.ventral.eval(e.u)) * 0.5;
    for side in [1.0f32, -1.0] {
        eye_cap(out, sp, e, theta, side);
    }
    let dv = e.r / (PI * (hh * theta.sin()).max(0.01));
    [e.u, theta / PI, e.r, dv]
}

fn eye_cap(out: &mut Builder, sp: &Species, e: EyeSpec, theta: f32, side: f32) {
    let bs = &sp.body;
    let mut p = if sp.id == SpeciesId::Orca { giants::orca_eye(sp,e.u,theta) } else { contour(sp, e.u, theta) };
    let mut n = ring_normal(bs, e.u, theta);
    p.z *= side;
    n.z *= side;
    // Göz ekseni yüzey normaliyle yana bakış arasında: balık yana bakar.
    let axis = (n + Vec3::new(0.0, 0.0, side) * 0.8).normalize();
    // Göz, başa gömülü daha büyük bir kürenin küçük bir takkesidir: hafifçe bombeli durur.
    let big = e.r * 1.6;
    eye_sphere(out, p - axis * (e.r * 1.32), axis, big, 46.0, 0.9 * e.r / big);
}

/// Küre takkesi biçiminde göz: aux.xy göz diskindeki konum (görünen kenarda 1),
/// gölgelendirici iris ve göz bebeğini bundan çizer.
fn eye_sphere(out: &mut Builder, center: Vec3, axis: Vec3, r: f32, phi_max_deg: f32, sin_vis: f32) {
    let mut t1 = Vec3::X - axis * axis.dot(Vec3::X);
    if t1.length_squared() < 1e-6 {
        t1 = Vec3::Y - axis * axis.dot(Vec3::Y);
    }
    let t1 = t1.normalize();
    let mut t2 = axis.cross(t1).normalize();
    if t2.y < 0.0 {
        t2 = -t2;
    }
    let (rings, segs) = (11u32, 32u32);
    let phi_max = phi_max_deg.to_radians();
    let base = out.verts.len() as u32;
    for ip in 0..=rings {
        let phi = phi_max * ip as f32 / rings as f32;
        for iq in 0..segs {
            let psi = TAU * iq as f32 / segs as f32;
            let d = axis * phi.cos() + (t1 * psi.cos() + t2 * psi.sin()) * phi.sin();
            let k = phi.sin() / sin_vis;
            out.push(center + d * r, d, [0.0, 0.0], PART_EYE, 0.0, [k * psi.cos(), k * psi.sin(), 1.0]);
        }
    }
    for ip in 0..rings {
        for iq in 0..segs {
            let a = base + ip * segs + iq;
            let b = base + ip * segs + (iq + 1) % segs;
            let c = base + (ip + 1) * segs + iq;
            let d = base + (ip + 1) * segs + (iq + 1) % segs;
            out.tri_facing(a, c, b, axis);
            out.tri_facing(b, c, d, axis);
        }
    }
}

// --- Manta vatozu -----------------------------------------------------------------

pub const MANTA_HALF_SPAN: f32 = 1.12;

/// Kanat ön kenarı (x), açıklık oranı t (0 orta hat .. 1 kanat ucu).
fn manta_le(t: f32) -> f32 {
    // Baş yüzgeçleri (ağzın iki yanındaki öne uzanan loblar).
    let lobe = 0.021 * (-((t - 0.105) / 0.042).powi(2)).exp();
    0.42 - 0.276*t - 0.324*t.powf(1.68) + 2.31*lobe
}

fn manta_te(t: f32) -> f32 {
    -0.5 + 0.35 * t.powf(0.675) - 0.03 * t
}

fn manta_surface(t: f32, c: f32, top: bool) -> Vec3 {
    let le = manta_le(t);
    let te = manta_te(t);
    let x = lerp(le, te, c);
    let thick = 0.085 * (1.0 - t).powf(1.4) + 0.004 * (1.0 - t) + 0.0015;
    let foil = (2.75 * c.sqrt() * (1.0 - c).powf(1.3)).min(1.0);
    // Baş bölgesi şişkin, kanatlar ince.
    let head = (-(t / 0.16).powi(2)).exp() * (-((c - 0.3) / 0.3).powi(2)).exp() * 0.03;
    let orbital=0.027*(-((t-0.156)/0.046).powi(2)-((c-0.056)/0.061).powi(2)).exp();
    let y = if top { thick * foil * 0.69 + head + orbital } else { -thick * foil * 0.38 - head * 0.4 };
    Vec3::new(x, y + 0.03 * t * t + 0.013*t*t*(3.7*c+2.8*t).sin(), MANTA_HALF_SPAN * t)
}

fn manta(sp: &Species) -> FishMesh {
    let mut out = Builder::default();
    let (nt, nc) = (84u32, 52u32);
    for side in [1.0f32, -1.0] {
        let upper = out.verts.len() as u32;
        for top in [true, false] {
            let base = out.verts.len() as u32;
            for it in 0..=nt {
                let t = (it as f32 / nt as f32).powf(1.5);
                for ic in 0..=nc {
                    let cl = ic as f32 / nc as f32;
                    // Kenarlarda daha sık örnekle.
                    let c = lerp(cl, cl * cl * (3.0 - 2.0 * cl), 0.6);
                    let mut p = manta_surface(t, c, top);
                    p.z *= side;
                    // The ram-feeding mouth sits between the cephalic lobes.
                    let strength = smoothstep(0.075, 0.035, t) * smoothstep(0.11, 0.0, c);
                    let flex = if top { 0.18 } else { -0.34 } * strength;
                    if ic == 0 {
                        p.y = 0.003*(1.-t) + t*t*(0.03 + 0.013*(2.8*t).sin());
                    }
                    let half = if top { 0.0 } else { 0.5 };
                    let uv = body_uv(half + t * 0.5, c);
                    out.push(p, Vec3::Y, uv, PART_BODY, flex, [t, c, 0.33]);
                }
            }
            out.grid_normals(base, nt, nc);
            // Normalleri dışa çevir ve üçgenleri ona göre sırala.
            let want = if top { Vec3::Y } else { -Vec3::Y };
            for v in &mut out.verts[base as usize..] {
                let n = Vec3::from_array(v.nrm);
                if n.dot(want) < 0.0 {
                    v.nrm = (-n).to_array();
                }
            }
            for it in 0..nt {
                for ic in 0..nc {
                    let a = base + it * (nc + 1) + ic;
                    let b = a + 1;
                    let c = a + (nc + 1);
                    let d = c + 1;
                    out.tri_facing(a, c, b, want);
                    out.tri_facing(b, c, d, want);
                }
            }
        }
        let lower = upper + (nt + 1) * (nc + 1);
        let lips: Vec<_> = (0..=nt)
            .map(|it| it * (nc + 1))
            .map(|j| (upper + j, lower + j))
            .take_while(|(a, _)| out.verts[*a as usize].aux[0] < 0.10)
            .collect();
        oral_lining(&mut out, &lips);
    }
    anatomy::tongue(sp, &mut out, Vec3::new(manta_le(0.), 0.003, 0.), 0.33, 0.34);
    anatomy::manta_slits(&mut out);
    // A tapered rolled feeding lobe on either side of the mouth. Build a
    // double-sided spiral with an open central trough and visible underside.
    for side in [-1.,1.] {
        let start=out.verts.len() as u32;
        for i in 0..=30 {
            let t=i as f32/30.;
            let center=Vec3::new(0.353+0.216*t,0.021-0.059*t+0.022*(PI*t).sin(),side*(0.133-0.015*t));
            for j in 0..=30 {
                let w=j as f32/30.;
                let q=lerp(-0.32,5.34,w)+0.76*t;
                let r=(0.031+0.029*w)*(1.-0.58*t.powi(3));
                let n=Vec3::new(0.,q.cos(),side*q.sin());
                let p=center+r*n;
                out.push(p,n,body_uv(0.037+w*0.019,0.01+0.082*(1.-t)),PART_BODY,0.,[0.112,t,0.33]);
            }
        }
        out.grid(start,30,30);
        let first=out.idx.len()-30*30*6;
        for i in (first..first+30*30*6).step_by(3){out.tri(out.idx[i],out.idx[i+2],out.idx[i+1]);}
    }
    // İnce kamçı kuyruk.
    let base = out.verts.len() as u32;
    let (ns, nr) = (36u32, 12u32);
    for i in 0..=ns {
        let f = i as f32 / ns as f32;
        let x = lerp(-0.46, -1.35, f);
        let r = lerp(0.012, 0.0012, f.sqrt());
        for j in 0..nr {
            let ang = TAU * j as f32 / nr as f32;
            let d = Vec3::new(0.0, ang.cos(), ang.sin());
            out.push(Vec3::new(x, 0.004, 0.0) + d * r, d, body_uv(0.02, 0.98), PART_BODY, 0.0, [0.0, 1.0, 0.0]);
        }
    }
    for i in 0..ns {
        for j in 0..nr {
            let a = base + i * nr + j;
            let b = base + i * nr + (j + 1) % nr;
            let c = base + (i + 1) * nr + j;
            let d = base + (i + 1) * nr + (j + 1) % nr;
            let want = Vec3::from_array(out.verts[a as usize].nrm);
            out.tri_facing(a, c, b, want);
            out.tri_facing(b, c, d, want);
        }
    }
    // Gözler başın iki yanında.
    for side in [1.0f32, -1.0] {
        let axis=Vec3::new(0.76,0.61,side).normalize();
        let mut p=manta_surface(0.166,0.033,true);
        p.z*=side;
        eye_sphere(&mut out, p - axis * (sp.eye.r * 0.4), axis, sp.eye.r, 82.0, 0.92);
    }
    finish(out, [0.0, 0.0, 0.0, 0.0])
}

/// These species share the original feeding rig. Orca and megalodon use
/// separate jaw, tooth and lining geometry tested in the giants module.
#[cfg(test)]
pub(crate) const FEEDING_SPECIES: [SpeciesId; 11] = [
    SpeciesId::Sardine,
    SpeciesId::Bream,
    SpeciesId::Clown,
    SpeciesId::BlueTang,
    SpeciesId::YellowTang,
    SpeciesId::Idol,
    SpeciesId::Bonito,
    SpeciesId::Grouper,
    SpeciesId::Shark,
    SpeciesId::Whale,
    SpeciesId::Manta,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atlas_reserves_both_flanks_and_preserves_the_ray_midline() {
        let mut last = body_axis(0.);
        assert_eq!(last, 0.);
        assert_eq!(body_axis(0.5), 0.5);
        for i in 1..=4096 {
            let u = i as f32 / 4096.;
            let x = body_axis(u);
            assert!(x > last && x <= 1.);
            assert!((x + body_axis(1. - u) - 1.).abs() < 1e-6);
            last = x;
        }
        for id in ALL_SPECIES {
            let size = species(id).tex_size;
            assert!(size >= 2048 && size.is_power_of_two(), "{id:?} atlas");
        }
    }

    #[test]
    fn every_species_builds_a_sane_mesh() {
        for id in ALL_SPECIES {
            let sp = species(id);
            let m = generate(&sp);
            assert!(m.verts.len() > 100, "{:?}: az köşe", id);
            assert_eq!(m.idx.len() % 3, 0);
            let n = m.verts.len() as u32;
            assert!(m.idx.iter().all(|&i| i < n), "{:?}: taşan indis", id);
            for v in &m.verts {
                assert!(v.pos.iter().all(|c| c.is_finite()), "{:?}: sonsuz konum", id);
                let l = Vec3::from_array(v.nrm).length();
                assert!((l - 1.0).abs() < 1e-2, "{:?}: normal uzunluğu {}", id, l);
                assert!(v.uv[0] >= 0.0 && v.uv[0] <= 1.0 && v.uv[1] >= 0.0 && v.uv[1] <= 1.0);
            }
            assert!(m.radius > 0.4 && m.radius < 2.0, "{:?}: yarıçap {}", id, m.radius);
        }
    }

    #[test]
    fn mouth_lining_edges_follow_the_skin() {
        for id in FEEDING_SPECIES {
            let mesh = generate(&species(id));
            let skin = |v: &&FishVertex| v.part == PART_BODY;
            let mut jaws = mesh.verts.iter().filter(skin);
            assert!(jaws.any(|v| v.flex < -0.25), "{id:?} needs a hinged lower jaw");
            let lining = mesh.verts.iter().filter(|v| v.part == PART_MOUTH);
            assert!(lining.clone().any(|v| v.aux[0] > 0.75), "{id:?} needs a recessed mouth");
            for rim in lining.filter(|v| matches!(v.aux[1], 0.0 | 1.0)) {
                // Position, pivot and angular displacement together determine each
                // lip's trajectory in all three passes, including previous poses.
                assert_eq!(rim.aux[0], 0.);
                assert!(mesh.verts.iter().filter(skin).any(|v|
                    v.pos == rim.pos && v.aux[2] == rim.aux[2] && v.flex == rim.flex
                ), "{id:?} has a detached lip");
            }
        }
    }

    #[test]
    fn body_normals_point_outward() {
        let sp = species(SpeciesId::Bream);
        for &(u, th) in &[(0.3f32, 0.5f32), (0.5, 1.6), (0.7, 2.8), (0.4, 4.0)] {
            let p = ring_point(&sp.body, u, th);
            let n = ring_normal(&sp.body, u, th);
            let axis = Vec3::new(p.x, 0.0, 0.0);
            assert!(n.dot(p - axis) > 0.0, "normal içe bakıyor u={} th={}", u, th);
        }
    }
}
