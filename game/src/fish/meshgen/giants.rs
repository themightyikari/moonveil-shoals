//! Solid, tapered airfoil fins and split jaw shells. Local coordinates match
//! the fish shader, including previous-pose reconstruction and shadow passes.
use super::*;
use crate::util::{smoothstep, Curve};

const ENAMEL: u32 = 7;
const SHARK_CHIN: f32 = 0.063;
fn is_orca(sp: &Species) -> bool {
    sp.id == SpeciesId::Orca
}

pub(super) fn generate(sp: &Species) -> FishMesh {
    let mut b = Builder::default();
    shell(sp, &mut b);
    let start = if is_orca(sp) { 0. } else { SHARK_CHIN };
    let chin = skin(sp, start, 0., true, 1.);
    let l = lip(sp, start);
    anatomy::tongue(sp, &mut b, chin, l.pivot, -angle_flex(l, true, is_orca(sp)));
    if is_orca(sp) {
        orca_teeth(sp, &mut b);
        orca_fins(&mut b);
    } else {
        if sp.id == SpeciesId::Shark {
            reef_fins(&mut b);
        } else {
            meg_fins(&mut b);
        }
        teeth(sp, &mut b);
        gill_slits(sp, &mut b);
    }
    // The shark eye is set flush beneath its brow. Sample its own pigmented
    // orbital material so the bright tropical-fish corneal glint is absent.
    let uv = if is_orca(sp) { eyes(sp, &mut b) } else { [0.; 4] };
    finish(b, uv)
}

#[derive(Clone, Copy)]
struct Lip {
    angle: f32,
    gap: f32,
    pivot: f32,
    weight: f32,
}

fn lip(sp: &Species, u: f32) -> Lip {
    if is_orca(sp) {
        let a = smoothstep(0., 0.14, u);
        // Low at the chin and subtly upturned near the eye.
        Lip {
            angle: PI * (0.513 + 0.117 * (PI * a).sin() + 0.08 * a),
            gap: 0.0035 * smoothstep(0., 0.013, u) * smoothstep(0.144, 0.107, u),
            pivot: 0.345,
            weight: smoothstep(0.169, 0.104, u),
        }
    } else {
        // A subterminal jaw. The rostrum overhangs a short seam on the underside,
        // slanting down and back towards the hinge rather than curling into the cheek.
        let q = (u - SHARK_CHIN).max(0.);
        let turn = (1. - (-q * 35.).exp()).sqrt();
        let joint = smoothstep(0.18, 0.117, u);
        Lip {
            angle: PI * (1. - 0.32 * turn - 0.009 * smoothstep(0.156, 0.198, u) - 0.068 * smoothstep(0.20, 0.33, u)),
            gap: 0.00164 * smoothstep(SHARK_CHIN, 0.072, u) * smoothstep(0.198, 0.153, u),
            pivot: 0.318,
            // The entire rostrum lifts with the upper jaw. Fading the lift
            // ahead of the chin folds the snout into a hook during a bite.
            weight: joint,
        }
    }
}

fn stripe_at(value: f32, center: f32, width: f32) -> f32 {
    (-((value - center) / width).powi(2)).exp()
}

fn slit_u(sp: &Species, k: f32, y: f32) -> f32 {
    if sp.id == SpeciesId::Shark {
        0.199 + k * 0.018 + 0.028 * y * y - 0.004 * y
    } else {
        0.202 + k * (0.026 - 0.0011 * k) + (0.056 - k * 0.005) * (y - 0.048).powi(2) - 0.009 * y
    }
}

fn gill_slits(sp: &Species, out: &mut Builder) {
    let (width, lift) = if sp.id == SpeciesId::Shark { (0.011, 0.0032) } else { (0.015, 0.0047) };
    for side in [-1., 1.] {
        for i in 0..5 {
            let k = i as f32;
            anatomy::flap(out, Vec3::Z * side, 10, lift, |t, offset| {
                let y = lerp(-0.44 + 0.012 * k, 0.46 - 0.025 * k, t);
                let u = slit_u(sp, k, y) + offset * width;
                let theta = y.acos();
                let p = skin(sp, u, theta / lip(sp, u).angle, false, side);
                (p, body_uv(u, theta / PI), [u, theta / PI])
            });
        }
    }
}

pub(super) fn orca_eye(sp: &Species, u: f32, theta: f32) -> Vec3 {
    skin(sp, u, theta / lip(sp, u).angle, false, 1.)
}

fn skin(sp: &Species, u: f32, v: f32, lower: bool, side: f32) -> Vec3 {
    let l = lip(sp, u);
    let theta = if lower { lerp(l.angle, PI, v) } else { v * l.angle };
    let mut p = ring_point(&sp.body, u, theta);
    let yy = theta.cos();
    let rim = if lower { 1. - v } else { v };
    let neck = if is_orca(sp) { 0.09 } else { 0.18 };
    let shift = if is_orca(sp) {
        -0.021
    } else if sp.id == SpeciesId::Shark {
        0.003
    } else {
        0.009
    };
    p.y += shift * smoothstep(neck, 0., u);
    if lower {
        p.y -= l.gap * 0.74;
        p.x -= l.gap * (if is_orca(sp) { 0.3 } else { 0.17 }) * (1. - 0.28 * v);
        p.z *= 1. - l.gap * 0.64;
    } else {
        p.y += l.gap * 0.26 * rim.powi(3);
    }
    let crease = (-((rim - 0.95) * 25.).powi(2)).exp();
    p.z += l.gap * (0.14 * crease - 0.14 * rim.powi(38)) * theta.sin();
    if sp.id == SpeciesId::Shark {
        // A rounded, flattened rostrum and a finer wrist than the pelagic shark.
        let tip = smoothstep(0.09, 0., u);
        let front=smoothstep(0.,0.033,u);
        let nose=stripe_at(u,0.039,0.012)*stripe_at(yy,-0.32,0.203);
        let lip=stripe_at(u,0.043,0.021)*stripe_at(yy,-0.235,0.33);
        let cheek=stripe_at(u,0.156,0.076)*stripe_at(yy,-0.07,0.4);
        p.z *= 1.067 + 0.61 * tip;
        p.z += theta.sin()*front*(0.0021*lip-0.0032*nose+0.0038*cheek);
        // A low, wedge-shaped rostrum and a strong lateral keel.
        p.y += tip*(0.0058-0.005*yy*front);
        p.z+=theta.sin()*stripe_at(yy,0.045,0.15)*stripe_at(u,0.814,0.182)*0.0059;
        p.y *= 1.16 + 0.14 * tip + 0.066 * stripe_at(u, 0.21, 0.13);
        p.y += 0.002 * yy * tip * smoothstep(0., 0.012, u);
        let eye = stripe_at(u, 0.099, 0.016) * stripe_at(yy, 0.103, 0.19);
        p.z += theta.sin() * (0.0044 * stripe_at(u, 0.106, 0.033) * stripe_at(yy, 0.31, 0.16) - 0.0022 * eye);
        for i in 0..5 {
            let d = u - slit_u(sp, i as f32, yy);
            p.z += stripe_at(yy, 0., 0.43) * (0.0023 * stripe_at(d, -0.0045, 0.005) - 0.0019 * stripe_at(d, 0., 0.003));
        }
        p.z *= 1. - 0.82 * smoothstep(0.944, 1., u);
    } else if !is_orca(sp) {
        // Full trunk and broad, blunt rostrum, tapering into the lateral keel.
        let forehead = (-((u - 0.147) / 0.133).powi(2)).exp();
        let shoulder = (-((u - 0.305) / 0.237).powi(2)).exp();
        let peduncle = smoothstep(0.51, 0.91, u);
        let upper = smoothstep(-0.44, 0.55, yy);
        p.y *= 0.956 + 0.098 * shoulder + 0.133 * forehead * upper + 0.29 * peduncle;
        p.y += 0.0118 * shoulder * upper * smoothstep(0., 0.04, u);
        p.y += 0.0045 * yy * smoothstep(0., 0.012, u) * smoothstep(0.064, 0.012, u);
        p.z *= 1. + 0.144 * shoulder + 0.161 * forehead + 0.14 * peduncle + 0.095 * smoothstep(0.059, 0.003, u);
        // Heavy lower jaw and recessed labial fold.
        let mandible = smoothstep(0.07, 0.105, u) * smoothstep(0.193, 0.163, u);
        p.z += theta.sin() * mandible * (0.0026 * stripe_at(rim, 0.85, 0.14) - 0.0029 * stripe_at(rim, 1., 0.044));
        if lower {
            let chin = smoothstep(SHARK_CHIN, 0.083, u) * smoothstep(0.137, 0.093, u);
            p.y -= (0.0026 * mandible + 0.0019 * chin) * (1. - rim * rim);
        }
        // Brow, eye socket and cheek. The surface must meet at both poles.
        let socket = stripe_at(u, 0.099, 0.018) * stripe_at(yy, 0.105, 0.19);
        let brow = stripe_at(u, 0.108, 0.034) * stripe_at(yy, 0.27 + 1.7 * (u - 0.102), 0.108);
        let cheek = stripe_at(u, 0.157, 0.042) * stripe_at(yy, -0.11, 0.41);
        p.z += theta.sin() * (0.0058 * brow - 0.0033 * socket + 0.0057 * cheek);
        // Five pairs of gill folds. The anterior apertures arch toward the snout.

        for i in 0..5 {
            let k = i as f32;
            let d = u - slit_u(sp, k, yy);
            let fade = smoothstep(-0.54 + 0.023 * k, -0.33, yy) * smoothstep(0.54 - k * 0.037, 0.27 - k * 0.02, yy);
            p.z += fade * (0.0012 * stripe_at(d, -0.007, 0.0065) - 0.0013 * stripe_at(d, 0.0007, 0.0041));
        }
        p.z += 0.015 * smoothstep(0.735, 0.956, u) * stripe_at(yy, 0.052, 0.175);
        p.z += 0.0038 * stripe_at(u, 0.755, 0.146) * stripe_at(yy, 0.07, 0.26);
        // Tuck the peduncle into the caudal roots so its cap never protrudes.
        p.z *= 1. - 0.85 * smoothstep(0.934, 1., u);
    } else {
        let dome = stripe_at(u, 0.091, 0.075) * smoothstep(0.004, 0.045, u);
        let upper = smoothstep(-0.02, 0.76, yy);
        let temple = stripe_at(u, 0.22, 0.121);
        p.y += 0.015 * dome * upper;
        p.z *= 1. + 0.107 * dome * upper + 0.086 * temple;
        p.z += 0.005 * stripe_at(u, 0.793, 0.165) * stripe_at(yy, -0.04, 0.19) * theta.sin();
    }
    p.z *= side;
    p
}
fn angle_flex(l: Lip, lower: bool, orca: bool) -> f32 {
    l.weight
        * if lower {
            if orca {
                -0.31
            } else {
                -0.56
            }
        } else if orca {
            0.025
        } else {
            0.118
        }
}

fn shell(sp: &Species, b: &mut Builder) {
    let orca = is_orca(sp);
    let ns = sp.body.stations as usize*2;
    let mut us = Vec::new();
    // More sections around the lips, forehead, gills and eyes.
    for i in 0..=ns {
        let x = i as f32 / ns as f32;
        us.push(0.155 * x + 0.845 * x * x);
    }
    // Keep the rostrum on the upper skull. The lower jaw starts independently
    // under it so that opening the mouth never stretches a strip of nose skin.
    let start = if orca {
        0
    } else {
        let i = us.partition_point(|&u| u < SHARK_CHIN);
        us[i] = SHARK_CHIN;
        // Extra cross sections around the curved front of the lower jaw.
        us.splice(i + 1..i + 1, [SHARK_CHIN + 0.0003, SHARK_CHIN + 0.0011, SHARK_CHIN + 0.0023]);
        i
    };
    for side in [-1., 1.] {
        for lower in [false, true] {
            let rows = &us[if lower { start } else { 0 }..];
            let nv = if !orca && !lower { sp.body.ring } else { sp.body.ring / 2 };
            let base = b.verts.len() as u32;
            for &u in rows {
                let l = lip(sp, u);
                let flex = angle_flex(l, lower, orca);
                for j in 0..=nv {
                    let v = j as f32 / nv as f32;
                    let y = if lower { lerp(l.angle, PI, v) } else { v * l.angle };
                    let p = skin(sp, u, v, lower, side);
                    let e = 0.0007;
                    let a = skin(sp, (u + e).min(1.), v, lower, side) - skin(sp, (u - e).max(0.), v, lower, side);
                    let c = skin(sp, u, v + e, lower, side) - skin(sp, u, v - e, lower, side);
                    // The two cap contours collapse at the nose and chin. Subnormal
                    // derivatives there lose precision even when normalize succeeds.
                    let tangent=side*a.cross(c);
                    let n=if tangent.length_squared()<1e-27 {
                        if lower{-Vec3::Y}else{Vec3::X}
                    }else{tangent.normalize()};
                    b.push(p, n, body_uv(u, y / PI), PART_BODY, flex, [u, y / PI, l.pivot]);
                }
            }
            surface(b, base, (rows.len() - 1) as u32, nv, side);
        }
        let base = b.verts.len() as u32;
        let mut count = 0;
        for &u in us[start..].iter().take_while(|&&u| u < 0.24) {
            let l = lip(sp, u);
            let top = skin(sp, u, 1., false, side);
            let bottom = skin(sp, u, 0., true, side);
            for j in 0..=10 {
                let y = j as f32 / 10.;
                let mut p = top.lerp(bottom, y);
                p.z -= side * l.gap * (PI * y).sin() * 0.38;
                p.x -= l.gap * (PI * y).sin() * 0.25;
                let flex = lerp(angle_flex(l, false, orca), angle_flex(l, true, orca), y);
                let n = Vec3::new(0.26, 0., side).normalize();
                // Fold back into the throat, keeping the edges welded to the lips.
                let inset = if j == 0 || j == 10 {
                    0.
                } else {
                    (PI * y).sin().sqrt() * l.weight.sqrt()
                };
                b.push(p, n, tile_uv(ENAMEL, 0.24, y), PART_MOUTH, flex, [inset, y * 0.69, l.pivot]);
            }
            count += 1;
        }
        surface(b, base, count - 1, 10, side);
    }
}
fn surface(b: &mut Builder, base: u32, nu: u32, nv: u32, sign: f32) {
    let start = b.idx.len();
    b.grid(base, nu, nv);
    if sign < 0. {
        for tri in b.idx[start..].chunks_exact_mut(3) {
            tri.swap(1, 2);
        }
    }
}

/// Rounded, interlocking cusps. Use the same root-collapse convention as
/// the shark teeth, but a circular section instead of a triangular blade.
fn orca_teeth(sp: &Species, b: &mut Builder) {
    for side in [-1., 1.] {
        for lower in [false, true] {
            for i in 0..11 {
                let t = i as f32 / 10.;
                let u = 0.009 + 0.109 * t + if lower { 0.005 } else { 0. };
                let edge = |x| skin(sp, x, if lower { 0. } else { 1. }, lower, side);
                let along = edge(u + 0.001) - edge(u - 0.001);
                let tangent = Vec3::new(along.x, 0., along.z).normalize();
                let out = Vec3::new(tangent.z, 0., -tangent.x) * side;
                let axis = if lower { Vec3::Y } else { -Vec3::Y };
                let root = edge(u) - out * 0.0044;
                let reach = (0.0083 - 0.003 * t * t) * if lower { 0.87 } else { 1. };
                let radius = 0.0031 - 0.001 * t;
                let l = lip(sp, u);
                let flex = angle_flex(l, lower, true);
                let base = b.verts.len() as u32;
                let mut push = |p, n, h| b.push(p, n, tile_uv(ENAMEL, 0.77, h), PART_BODY, flex, [root.y, -1., l.pivot]);
                for (h, r) in [(-0.19, 1.), (0.57, 0.73), (0.9, 0.36)] {
                    let center = root + axis * reach * h + tangent * (0.0013 * h * h);
                    for j in 0..6 {
                        let (s, c) = (TAU * j as f32 / 6.).sin_cos();
                        let radial = out * c + tangent * s;
                        let n = (radial + axis * (0.16 + 0.58 * h * h)).normalize();
                        push(center + radial * (radius * r), n, (h + 0.2) * 0.8);
                    }
                }
                let tip = push(root + axis * reach + tangent * 0.0013, axis, 0.94);
                for j in 0..6 {
                    let a = base + j;
                    let c = base + (j + 1) % 6;
                    let n = Vec3::from(b.verts[a as usize].nrm);
                    for k in [0, 6] {
                        b.tri_facing(a + k, c + k, c + k + 6, n);
                        b.tri_facing(c + k + 6, a + k + 6, a + k, n);
                    }
                    b.tri_facing(a + 12, c + 12, tip, axis);
                }
            }
        }
    }
}

fn teeth(sp: &Species, b: &mut Builder) {
    for side in [-1., 1.] {
        for lower in [false, true] {
            // The enamel sits behind the lips. The folded lining covers these short
            // cusps at rest, revealing them only when the jaw opens for food.
            let upper = [
                (0.072, 0.0062, 0.010),
                (0.087, 0.0079, 0.011),
                (0.106, 0.0066, 0.0097),
                (0.123, 0.0060, 0.0062),
                (0.138,0.0052,0.0051),
            ];
            let bottom = [(0.075,0.0038,0.0057),(0.087,0.0046,0.0066),(0.101,0.0047,0.0072),(0.115,0.0039,0.0061),(0.128,0.0036,0.0044)];
            let row = if lower { &bottom[..] } else { &upper[..] };
            for &(u, width, reach) in row {
                let (width, reach) = if sp.id == SpeciesId::Shark {
                    (width * 0.58, reach * 0.46)
                } else {
                    (width, reach * if lower {1.16} else {1.55})
                };
                let l = lip(sp, u);
                let edge = |x| skin(sp, x, if lower { 0. } else { 1. }, lower, side);
                let line = (edge(u + 0.001) - edge(u - 0.001)).normalize();
                let out = Vec3::new(line.z * side, 0., -line.x * side).normalize();
                let root = edge(u) - out * if lower { 0.0026 } else { 0.002 };
                let dir = if lower { Vec3::Y } else { -Vec3::Y };
                let tip = root + dir * reach + line * width * 0.26 + out * 0.0004;
                let flex = angle_flex(l, lower, false);
                // A negative secondary coordinate marks enamel. The vertex
                // shader folds the tooth row inward as the lips come together.
                let mut push = |p, n, a, y| b.push(p, n, tile_uv(ENAMEL, a, y), PART_BODY, flex, [root.y, -1., l.pivot]);
                let a = push(root - line * width - dir * 0.0015, (out - line * 0.36).normalize(), 0.62, 0.10);
                let c = push(root + line * width - dir * 0.0015, (out + line * 0.36).normalize(), 0.94, 0.10);
                let d = push(tip, (out + dir * 0.17).normalize(), 0.78, 0.89);
                let e = push(root + out * 0.0012, out, 0.78, 0.27);
                b.tri_facing(a, e, d, out);
                b.tri_facing(e, c, d, out);
                b.tri_facing(a, c, e, out);
            }
        }
    }
}

/// Loft hydrofoil sections across the span. Each row specifies span fraction,
/// leading and trailing u, half thickness and offset along the foil normal.
fn foil(b: &mut Builder, part: f32, tile: u32, origin: Vec3, span: Vec3, sections: &[[f32; 5]]) {
    let c = |i: usize| Curve::new(&sections.iter().map(|p| (p[0], p[i])).collect::<Vec<_>>());
    let (lead, trail, thick, rise) = (c(1), c(2), c(3), c(4));
    let normal = span.cross(-Vec3::X).normalize();
    let ns = if span.length() > 0.1 { 46 } else { 22 };
    let nr = if ns > 14 { 36 } else { 24 };
    let base = b.verts.len() as u32;
    for i in 0..=ns {
        let s = 0.5 - 0.5 * (PI * i as f32 / ns as f32).cos();
        let u0 = lead.eval(s);
        let u1 = trail.eval(s).max(u0 + 0.00012);
        for j in 0..=nr {
            let q = TAU * j as f32 / nr as f32;
            let a = 0.5 - 0.5 * q.cos();
            let z = q.sin() * (1.32 - 0.78 * a) * thick.eval(s).max(0.00008);
            let u = lerp(u0, u1, a);
            let mut p = origin + span * s + normal * (z + rise.eval(s));
            p.x = 0.5 - u;
            let flex = if part == PART_CAUDAL {
                ((u - 0.96) / 0.20).clamp(0., 1.)
            } else {
                s
            };
            let uv = tile_uv(tile, a, s);
            // Caudal lobes use local coordinates to blend skin and fin at the
            // wrist. Other appendages still need their exact rotation center.
            let aux=if part==PART_CAUDAL{[u,p.y,p.z]}else{origin.to_array()};
            b.push(p, Vec3::Y, uv, part, flex, aux);
        }
    }
    b.grid_normals(base, ns, nr);
    // Match winding to the analytic normal and weld normals across the UV seam.
    for i in 0..=ns {
        let k = (base + i * (nr + 1)) as usize;
        let j = k + nr as usize;
        let n = (Vec3::from_array(b.verts[k].nrm) + Vec3::from_array(b.verts[j].nrm))
            .try_normalize()
            .unwrap_or(Vec3::X);
        b.verts[k].nrm = n.to_array();
        b.verts[j].nrm = n.to_array();
    }
    // Blend the normals at the muscular base of each shark pectoral into
    // the flank. Its distal portion retains the foil normals through turns.
    if tile == TILE_PECTORAL && part == PART_PECT_WING && span.z.abs() > 0.20 {
        let outward = Vec3::new(0.04, -0.28, span.z.signum()).normalize();
        for v in &mut b.verts[base as usize..] {
            let normal = Vec3::from(v.nrm);
            let weight = smoothstep(0.385, 0.10, v.flex) * smoothstep(-0.40, 0.32, normal.dot(outward));
            v.nrm = normal.lerp(outward, 0.86 * weight).normalize_or_zero().to_array();
        }
    }
    if part==PART_CAUDAL && span.y.abs()>0.01 {
        for v in &mut b.verts[base as usize..]{
            let [u,h,z]=v.aux;
            let n=Vec3::from(v.nrm);
            let side=Vec3::new(-0.055,h*16.,z.signum()).normalize();
            let weight=smoothstep(1.052,0.957,u)*smoothstep(0.051,0.014,h.abs())*smoothstep(0.001,0.009,z.abs());
            if n.dot(side)>-0.25 {v.nrm=n.lerp(side,0.89*weight).normalize().to_array();}
        }
    }
    surface(b, base, ns, nr, 1.);
}

fn orca_fins(b: &mut Builder) {
    let v = Vec3::new;
    foil(
        b,
        PART_DORSAL,
        TILE_DORSAL,
        v(0., 0.094, 0.),
        v(0., 0.245, 0.),
        &[
            [0., 0.308, 0.593, 0.030, 0.],
            [0.075, 0.338, 0.564, 0.021, 0.],
            [0.15, 0.372, 0.532, 0.016, 0.],
            [0.30, 0.409, 0.51, 0.013, 0.],
            [0.55, 0.448, 0.512, 0.009, 0.001],
            [0.79, 0.481, 0.520, 0.006, 0.003],
            [0.96, 0.505, 0.524, 0.003, 0.006],
            [1., 0.517, 0.518, 0.0001, 0.007],
        ],
    );
    for side in [-1., 1.] {
        foil(
            b,
            PART_PECT_WING,
            TILE_PECTORAL,
            v(0.252, -0.040, 0.057 * side),
            v(0., -0.142, 0.147 * side),
            &[
                [0., 0.190, 0.31, 0.024, 0.],
                [0.18, 0.209, 0.320, 0.020, 0.003 * side],
                [0.45, 0.234, 0.359, 0.017, 0.005 * side],
                [0.71, 0.267, 0.392, 0.010, 0.002 * side],
                [0.9, 0.307, 0.397, 0.006, -0.004 * side],
                [0.98, 0.341, 0.375, 0.003, -0.007 * side],
                [1., 0.358, 0.359, 0.0001, -0.008 * side],
            ],
        );
        foil(
            b,
            PART_CAUDAL,
            TILE_CAUDAL,
            v(-0.49, 0., 0.),
            v(0., 0., 0.206 * side),
            &[
                [0., 0.933, 1.055, 0.015, 0.],
                [0.12, 0.958, 1.081, 0.014, 0.],
                [0.36, 0.978, 1.084, 0.011, -0.002 * side],
                [0.64, 1.008, 1.087, 0.008, -0.004 * side],
                [0.87, 1.057, 1.102, 0.004, -0.002 * side],
                [0.972, 1.092, 1.113, 0.002, 0.003 * side],
                [1., 1.113, 1.114, 0.0001, 0.005 * side],
            ],
        );
    }
}

fn reef_fins(b: &mut Builder) {
    let v = Vec3::new;
    foil(
        b,
        PART_DORSAL,
        TILE_DORSAL,
        v(0., 0.059, 0.),
        v(0., 0.149, 0.),
        &[
            [0., 0.273, 0.537, 0.02, 0.],
            [0.23, 0.323, 0.471, 0.013, 0.],
            [0.49, 0.369, 0.445, 0.009, 0.],
            [0.79, 0.415, 0.453, 0.006, 0.],
            [0.965, 0.438, 0.455, 0.002, 0.],
            [1., 0.449, 0.450, 0.0001, 0.],
        ],
    );
    foil(
        b,
        PART_DORSAL,
        TILE_DORSAL2,
        v(0., 0.023, 0.),
        v(0., 0.064, 0.),
        &[
            [0., 0.714, 0.849, 0.009, 0.],
            [0.5, 0.766, 0.813, 0.004, 0.],
            [1., 0.793, 0.794, 0.0001, 0.],
        ],
    );
    foil(
        b,
        PART_ANAL,
        TILE_ANAL,
        v(0., -0.019, 0.),
        v(0., -0.057, 0.),
        &[
            [0., 0.731, 0.835, 0.01, 0.],
            [0.6, 0.768, 0.799, 0.004, 0.],
            [1., 0.792, 0.793, 0.0001, 0.],
        ],
    );
    for side in [-1., 1.] {
        foil(
            b,
            PART_PECT_WING,
            TILE_PECTORAL,
            v(0.198, -0.034, 0.048 * side),
            v(0., -0.091, 0.184 * side),
            &[
                [0., 0.236, 0.409, 0.021, 0.],
                [0.22, 0.274, 0.385, 0.015, 0.],
                [0.48, 0.305, 0.39, 0.008, -0.009 * side],
                [0.85, 0.382, 0.423, 0.005, -0.014 * side],
                [1., 0.438, 0.439, 0.0001, -0.018 * side],
            ],
        );
        foil(
            b,
            PART_PELVIC,
            TILE_PELVIC,
            v(-0.11, -0.037, 0.02 * side),
            v(0., -0.05, 0.043 * side),
            &[
                [0., 0.533, 0.677, 0.01, 0.],
                [0.71, 0.609, 0.662, 0.005, 0.],
                [1., 0.652, 0.653, 0.0001, 0.],
            ],
        );
    }
    // Heterocercal tail, with a distinct subterminal notch and a shorter lower lobe.
    foil(
        b,
        PART_CAUDAL,
        TILE_CAUDAL,
        v(-0.476, 0., 0.),
        v(0., 0.171, 0.),
        &[
            [0., 0.909, 1.056, 0.017, 0.],
            [0.105,0.955,1.071,0.015,0.],
            [0.19, 0.983, 1.096, 0.013, 0.],
            [0.45, 1.035, 1.155, 0.009, 0.],
            [0.66, 1.093, 1.202, 0.007, 0.],
            [0.72, 1.115, 1.173, 0.005, 0.],
            [0.79, 1.14, 1.212, 0.004, 0.],
            [0.95, 1.211, 1.24, 0.002, 0.],
            [1., 1.243, 1.244, 0.0001, 0.],
        ],
    );
    foil(
        b,
        PART_CAUDAL,
        TILE_CAUDAL,
        v(-0.476, 0., 0.),
        v(0., -0.118, 0.),
        &[
            [0., 0.909, 1.056, 0.017, 0.],
            [0.108,0.939,1.049,0.016,0.],
            [0.221,0.967,1.045,0.014,0.],
            [0.34,0.984,1.046,0.012,0.],
            [0.56,1.002,1.059,0.009,0.],
            [0.732,1.026,1.074,0.006,0.],
            [0.881,1.054,1.092,0.003,0.],
            [0.963,1.078,1.099,0.0018,0.],
            [1.,1.097,1.098,0.0001,0.],
        ],
    );
}

fn meg_fins(b: &mut Builder) {
    let v = Vec3::new;
    foil(
        b,
        PART_DORSAL,
        TILE_DORSAL,
        v(0., 0.087, 0.),
        v(0., 0.154, 0.),
        &[
            [0., 0.307, 0.614, 0.041, 0.],
            [0.118, 0.331, 0.584, 0.033, 0.],
            [0.22, 0.372, 0.549, 0.024, 0.],
            [0.34, 0.397, 0.528, 0.021, 0.],
            [0.595, 0.437, 0.516, 0.013, 0.],
            [0.631, 0.443, 0.510, 0.012, 0.],
            [0.665, 0.448, 0.516, 0.011, 0.],
            [0.84, 0.471, 0.518, 0.007, 0.],
            [0.965, 0.494, 0.520, 0.004, 0.],
            [1., 0.512, 0.513, 0.0001, 0.],
        ],
    );
    foil(
        b,
        PART_DORSAL,
        TILE_DORSAL2,
        v(0., 0.032, 0.),
        v(0., 0.061, 0.),
        &[
            [0., 0.766, 0.889, 0.008, 0.],
            [0.5, 0.803, 0.856, 0.005, 0.],
            [1., 0.843, 0.844, 0.0001, 0.],
        ],
    );
    foil(
        b,
        PART_ANAL,
        TILE_ANAL,
        v(0., -0.023, 0.),
        v(0., -0.055, 0.),
        &[
            [0., 0.788, 0.895, 0.008, 0.],
            [0.47, 0.818, 0.86, 0.005, 0.],
            [1., 0.854, 0.855, 0.0001, 0.],
        ],
    );
    for side in [-1., 1.] {
        foil(
            b,
            PART_PECT_WING,
            TILE_PECTORAL,
            v(0.175, -0.043, 0.075 * side),
            v(0., -0.113, 0.232 * side),
            &[
                [0., 0.263, 0.45, 0.037, 0.],
                [0.17, 0.296, 0.431, 0.025, -0.002 * side],
                [0.47, 0.336, 0.427, 0.016, -0.006 * side],
                [0.75, 0.375, 0.451, 0.010, -0.009 * side],
                [0.94, 0.425, 0.469, 0.005, -0.012 * side],
                [1., 0.466, 0.467, 0.0001, -0.013 * side],
            ],
        );
        foil(
            b,
            PART_PELVIC,
            TILE_PELVIC,
            v(-0.121, -0.065, 0.035 * side),
            v(0., -0.058, 0.048 * side),
            &[
                [0., 0.561, 0.696, 0.010, 0.],
                [0.42, 0.602, 0.675, 0.008, 0.],
                [0.73, 0.645, 0.675, 0.005, 0.],
                [0.94, 0.669, 0.688, 0.002, 0.],
                [1., 0.683, 0.684, 0.0001, 0.],
            ],
        );
    }
    foil(
        b,
        PART_CAUDAL,
        TILE_CAUDAL,
        v(-0.488, 0., 0.),
        v(0., 0.211, 0.),
        &[
            [0., 0.923, 1.057, 0.024, 0.],
            [0.16, 0.963, 1.059, 0.018, 0.],
            [0.48, 1.011, 1.094, 0.011, 0.],
            [0.786, 1.071, 1.144, 0.007, 0.],
            [0.86, 1.092, 1.132, 0.004, 0.],
            [0.91, 1.111, 1.148, 0.003, 0.],
            [1., 1.143, 1.144, 0.0001, 0.],
        ],
    );
    foil(
        b,
        PART_CAUDAL,
        TILE_CAUDAL,
        v(-0.488, 0., 0.),
        v(0., -0.17, 0.),
        &[
            [0., 0.923, 1.057, 0.024, 0.],
            [0.24, 0.963, 1.058, 0.019, 0.],
            [0.54, 0.997, 1.082, 0.012, 0.],
            [0.86, 1.046, 1.114, 0.006, 0.],
            [1., 1.095, 1.096, 0.0001, 0.],
        ],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shark_jaw_rests_under_the_snout_and_slopes_back() {
        let sp = species(SpeciesId::Megalodon);
        assert_eq!(lip(&sp, 0.05).gap, 0.);
        assert_eq!(lip(&sp, 0.).weight, lip(&sp, SHARK_CHIN).weight);
        let mut previous_y = 0.;
        for u in [0.075, 0.10, 0.13, 0.16, 0.17] {
            let top = skin(&sp, u, 1., false, 1.);
            let bottom = skin(&sp, u, 0., true, 1.);
            assert!(top.y < previous_y, "lip rises at {u}: {top:?} from {previous_y}");
            assert!((0.0..0.002).contains(&(top.y - bottom.y)));
            previous_y = top.y;
        }
        assert!(angle_flex(lip(&sp, 0.09), true, false) < -0.5);
        assert_eq!(angle_flex(lip(&sp, 0.19), true, false), 0.);
    }

    #[test]
    fn oral_pads_do_not_pierce_the_chin_at_rest() {
        for id in [SpeciesId::Megalodon, SpeciesId::Shark, SpeciesId::Orca] {
            let sp = species(id);
            let mesh = generate(&sp);
            for v in mesh.verts.iter().filter(|v| v.part == anatomy::PART_TONGUE) {
                let p = Vec3::from(v.pos);
                // Trace the lower shell from the lip toward its centreline
                // to find the underside at this longitudinal and lateral position.
                let u = 0.5 - p.x;
                let (mut a, mut b) = (0., 1.);
                for _ in 0..12 {
                    let t = (a + b) * 0.5;
                    if skin(&sp, u, t, true, 1.).z > p.z.abs() { a = t; } else { b = t; }
                }
                let floor = skin(&sp, u, a, true, 1.);
                assert!(p.y > floor.y, "{id:?} pad at {p:?}, chin {floor:?}");
            }
        }
    }

    #[test]
    fn lining_matches_outer_lips_throughout_bite() {
        for id in [SpeciesId::Megalodon, SpeciesId::Shark, SpeciesId::Orca] {
            let mesh = generate(&species(id));
            let mut seams = 0;
            for v in mesh
                .verts
                .iter()
                .filter(|v| v.part == PART_MOUTH && v.aux[0] == 0. && v.flex.abs() > 0.)
            {
                // Equal position, hinge and rotation weight ensure the same transform at every gape.
                assert!(mesh.verts.iter().any(|s| s.part == PART_BODY
                    && s.aux[2] == v.aux[2]
                    && (s.flex - v.flex).abs() < 1e-6
                    && Vec3::from(s.pos).distance(Vec3::from(v.pos)) < 1e-6), "{id:?}");
                seams += 1;
            }
            assert!(seams > 32, "{id:?} lining");
        }
    }
}
