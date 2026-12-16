//! Pigment and surface relief for the large open-water species.
use super::*;

fn stripe(d: f32, width: f32) -> f32 {
    1. - smoothstep(0.3 * width, width, d.abs())
}
fn oval(x: f32, y: f32) -> f32 {
    1. - smoothstep(0.88, 1.06, x * x + y * y)
}
pub(super) fn body(sp: &Species, u: f32, v: f32, y: f32, n: f32, speck: f32, seed: u32) -> Skin {
    if sp.id == SpeciesId::Orca {
        orca(u, v, y, n, speck, seed)
    } else {
        shark(u, v, y, n, speck, seed, sp.id == SpeciesId::Shark)
    }
}

fn orca(u: f32, v: f32, y: f32, n: f32, speck: f32, seed: u32) -> Skin {
    let black = hex(0x0a1320);
    let grey = hex(0x203344);
    let ivory = hex(0xe8f2ee);
    let mut s = Skin::new(mix3(black, grey, 0.3 * n + 0.44 * smoothstep(-0.35, 1., y)));
    // The mouth line turns gently upward as it approaches the corner.
    let a = smoothstep(0., 0.14, u);
    let lip = 0.513 + 0.117 * (PI * a).sin() + 0.08 * a;
    let lower = 0.673 + 0.085 * smoothstep(0.14, 0.36, u) - 0.038 * smoothstep(0.37, 0.57, u) + 0.258 * smoothstep(0.78, 0.92, u);
    let border = lerp(lip + 0.013, lower, smoothstep(0.087, 0.228, u));
    s.tint(ivory, smoothstep(border - 0.006, border + 0.006, v + 0.004 * (speck - 0.5)));
    // Large sweeping, hooked white flank blaze, connected to the belly patch.
    let r = (u - 0.647) / 0.151;
    let upper = 0.511 + 0.11 * r + 0.226 * r * r;
    let lower = 0.628 + 0.260 * r + 0.169 * r * r;
    let hook = smoothstep(0.535, 0.62, u) * smoothstep(0.82, 0.786, u);
    let tip = smoothstep(0.566, 0.635, u - 0.065 * (v - 0.64));
    let mask = smoothstep(upper, upper + 0.011, v) * smoothstep(lower + 0.012, lower, v);
    s.tint(ivory, mask * hook.max(tip * smoothstep(0.8, 0.76, u)));
    // White patch behind, above and distinct from the actual eye.
    let x = (u - 0.206) / 0.062;
    let cy = 0.43 - 0.048 * x - 0.022 * (1. - x * x) + 0.009 * (speck - 0.5);
    let patch = oval(x, (v - cy) / (0.068 + 0.021 * x.clamp(-1.,1.)));
    s.tint(ivory, patch);
    // The pale grey saddle curves back behind the dorsal fin.
    let edge = 0.514 + 0.35 * v * v + 0.018 * (v * 18.).sin();
    let back = 0.685 - 0.97 * v * v;
    let saddle = smoothstep(edge - 0.021, edge + 0.026, u + 0.042 * (speck - 0.5)) * smoothstep(back + 0.015, back - 0.041, u);
    s.tint(hex(0xa5b7bf), saddle * (0.31 + 0.18 * n + 0.19 * speck));
    // Closed blowhole and a narrow pair of lip folds.
    let hole = oval((u - 0.177 - 0.84 * v * v) / 0.007, v / 0.044);
    s.tint(hex(0x01050a), hole);
    s.height -= hole * 0.65;
    let line = stripe(v - lip, 0.012) * smoothstep(0.146, 0.118, u);
    s.tint(hex(0x020205), line);
    let ripple = fbm2(u * 42., v * 94., 2, seed + 935);
    s.height += (ripple - 0.5) * 0.08 - 0.18 * line;
    s.rough = 0.31 + 0.11 * speck;
    s.silver = 0.065 + 0.06 * n;
    s
}

fn shark(u: f32, v: f32, y: f32, n: f32, speck: f32, seed: u32, reef: bool) -> Skin {
    let pores = fbm2(u * 208., v * 119., 2, seed + 211);
    let mottling = fbm2(u * 14., v * 8., 3, seed + 721);
    let grain = vnoise2(u * 517., v * 307., seed + 652);
    let pebble = fbm2(u * 83., v * 39., 2, seed + 222);
    // Gunmetal back grading into warm pewter. Break up the white boundary
    // into irregular hooked tongues, then carry it along the caudal keels.
    let shoulder = smoothstep(0.12, 0.34, u) * smoothstep(0.70, 0.54, u);
    let flank_grey = mix3(hex(0x566d75), hex(0x989888), mottling * 0.57 + speck * 0.3);
    let mut s = Skin::new(mix3(
        hex(0x172b33),
        flank_grey,
        smoothstep(0.91, -0.39, y + 0.33 * (n - 0.5) + 0.21 * (speck - 0.5)),
    ));
    let ragged = 0.245 * (pebble - 0.5) + 0.12 * (pores - 0.5) + 0.25 * (speck - 0.5);
    let edge = -0.19 - 0.11 * smoothstep(0.05, 0.16, u) - 0.12 * shoulder
        + 0.146 * smoothstep(0.54, 0.66, u)
        + 0.095 * (u * 33. - 1.73).cos() * smoothstep(0.09, 0.26, u)
        + ragged * (0.24 + 0.71 * smoothstep(0.087, 0.205, u));
    let edge = if reef {
        -0.21 + 0.045 * (u * 6.1).sin() + 0.085 * (mottling - 0.5)
    } else {
        edge
    };
    if reef {
        let dorsal = smoothstep(0.94,-0.23,y+0.27*(mottling-0.5));
        s.col = mix3(hex(0x202f36),hex(0xa19074),dorsal);
        let haze = smoothstep(0.67,0.34,mottling+0.105*pores);
        s.tint(hex(0x637578),0.31*haze);
        let chevron = (u*62.-2.2*y.abs()+2.3*speck).cos();
        s.shade(1.+0.09*chevron*shoulder+0.42*(mottling-0.50));
        let stripe_y = 0.04 + 0.065 * (u * 7.8).cos() + 0.03 * (n - 0.5);
        let band = stripe(y - stripe_y, 0.17) * smoothstep(0.26, 0.36, u) * smoothstep(0.86, 0.63, u);
        s.tint(hex(0xe4d9c4), 0.40 * band);
    } else {
        // Low-contrast dorsal mottling and a darker shoulder saddle.
        let dorsal = smoothstep(-0.18, 0.68, y);
        s.shade(1. + dorsal * (mottling - 0.55) * 0.38 - 0.12 * shoulder);
    }
    let soft=if reef{0.084}else{0.038};
    let belly = smoothstep(edge+soft, edge-soft, y);
    if reef{
        // Shadow where the pectoral foil rolls into the body.
        let pocket=((-((u-0.27)/0.103).powi(2)-((y+0.36)/0.61).powi(2))).exp();
        s.shade(1.-0.35*pocket);
    }
    let lip_zone = smoothstep(0.18, 0.10, u);
    let pale = mix3(hex(0xc1b9a2), hex(0xf2f1df), smoothstep(-1., -0.34, y) + 0.1 * lip_zone);
    s.tint(pale, belly);
    let grain_mask = 0.68 * (1.0 - 0.56 * belly) * (0.41 + 0.59 * smoothstep(0.98, 0.48, y));
    s.shade(1. + grain_mask * (0.32 * (mottling - 0.5) + 0.22 * (pebble - 0.5) + 0.31 * (pores - 0.5) + 0.47 * (grain - 0.5)));
    let stipple = smoothstep(0.79, 0.95, pores) * smoothstep(0.34, 0.75, pebble);
    s.shade(1. - 0.52 * stipple);
    s.silver = (0.19 + 0.16 * speck) * (1. - 0.62 * belly);
    s.rough = 0.43 + 0.14 * speck + 0.10 * (grain - 0.5);
    s.height = (grain - 0.5) * 0.14 + (pores - 0.5) * 0.16;
    // The pectoral socket darkens behind the gills, just above the armpit.
    if (0.253..0.485).contains(&u) {
        let seam = ((u - 0.354) / 0.071).powi(2) + ((y + 0.473 + 0.436 * (u - 0.331)) / 0.145).powi(2);
        s.tint(hex(0x17262c), (0.42 * speck + 0.71) * (-seam).exp());
        s.height -= 0.37 * (-seam).exp();
    }
    if (0.168..0.333).contains(&u) {
        // Arched, tapered openings. A narrow warm shadow under each leading
        // flap and a paler scar on the trailing tissue give them depth.
        for i in 0..5 {
            let k = i as f32;
            let d = u - (0.202 + k * (0.026 - 0.0011 * k) + (0.056 - k * 0.005) * (y - 0.048).powi(2) - 0.009 * y);
            let d = if reef {
                u - (0.199 + k * 0.018 + 0.028 * y * y - 0.004 * y)
            } else {
                d
            };
            let height = (y - 0.013 + 0.008 * k) / (0.54 - k * 0.030) * if reef { 1.12 } else { 1. };
            let fade = smoothstep(1.06, 0.81, height.abs());
            let w = (1. - height * height).max(0.);
            let breadth = 0.0008 + (0.0026 - 0.00028 * k) * w;
            let depth = stripe(d, breadth) * fade;
            let ridge = stripe(d + 0.0045, 0.0040) * fade;
            let furrow = stripe(d - 0.001, 0.009) * fade;
            s.shade(1. - 0.32 * furrow + 0.29 * ridge);
            s.tint(mix3(hex(0x170f10), hex(0x491e18), speck * 0.65), depth * (0.87 + 0.13 * w));
            s.height += 0.42 * ridge - depth * 0.56;
            s.rough += depth * 0.13;
        }
    }
    if u < 0.205 {
        // Small sensory pits arranged in fields on the pale underside of the nose.
        let mask = smoothstep(0.15, 0.04, u) * smoothstep(0.25, -0.38, y);
        let pits = mask * smoothstep(0.65, 0.884, grain) * smoothstep(0.32, 0.65, pores);
        s.shade(1. - 0.79 * pits);
        s.height -= 0.75 * pits;
        // Paired comma-shaped nostrils, tucked below the leading edge.
        let x = (u - 0.039) / 0.0074;
        let dy = (y + 0.34 - 0.113 * x - 0.032 * x * x) / 0.096;
        let nare = oval(x, dy * (1. + 0.51 * x).max(0.31));
        s.tint(hex(0x161f20), nare * 0.86);
        s.shade(1.0 - 0.32 * oval(x * 0.71, dy * 0.34) + 0.2 * oval(x, dy - 1.6));
        s.height -= nare * 0.64;
        // Subterminal labial furrow, widening slightly at the commissure.
        let mouth = 1. - 0.32 * (1. - (-35. * (u - 0.063).max(0.)).exp()).sqrt() - 0.009 * smoothstep(0.156, 0.198, u);
        let extent = smoothstep(0.062, 0.075, u) * smoothstep(0.200, 0.170, u);
        let lip = stripe(v - mouth, 0.009) * extent;
        let fold = stripe(v - mouth + 0.004, 0.038) * extent;
        s.tint(hex(0x846f60), 0.53 * fold);
        s.tint(hex(0x332625), 0.68 * lip);
        s.height -= 0.44 * lip + 0.14 * fold;
        if (0.056..0.157).contains(&u) {
            // Sunken dark iris and cornea cradled by a hooded lid.
            let x = (u - 0.099) / if reef { 0.0106 } else { 0.0072 };
            let h = (y - 0.102 - 0.018 * x) / if reef { 0.179 } else { 0.098 };
            let r = (x * x + h * h).sqrt();
            let hood = (-((x - 0.32) / 2.66).powi(2) - ((h - 1.64) / 0.90).powi(2)).exp();
            let socket = (-((x - 0.22) / 1.77).powi(2) - (h / 1.67).powi(2)).exp();
            let lid = stripe(h + 0.93 - 0.46 * x * x, 0.24) * smoothstep(1.6, 0.61, x.abs());
            let iris = smoothstep(1.09, 0.83, r) * smoothstep(0.92, 0.63, h);
            let pupil = smoothstep(0.76, 0.61, r);
            s.shade(1. + 0.23 * hood - 0.75 * socket + 0.26 * lid);
            let dark = mix3(if reef { hex(0x907a55) } else { hex(0x343930) }, hex(0x060b0f), pupil);
            s.tint(dark, iris);
            let glint = (-((x + 0.26) / 0.37).powi(2) - ((h - 0.33) / 0.20).powi(2)).exp();
            s.tint(hex(0x839399), glint * 0.54);
            s.height += 0.85 * hood - 0.42 * socket + 0.53 * lid + iris * 0.47;
            s.silver *= 1. - iris;
            s.rough = lerp(s.rough, 0.29, iris);
        }
    }
    // Curved sensory line and a few broken streaks across the shoulder.
    let flank = y - 0.145 - 0.108 * (u * 9.61).cos() + 0.036 * (speck - 0.5);
    let band = stripe(flank, 0.027) * smoothstep(0.263, 0.37, u) * smoothstep(0.964, 0.87, u);
    s.shade(1. - 0.087 * band);
    s.height -= 0.195 * band;
    if reef {
        return s;
    }
    for (root, k, z) in [
        (0.139, 0.042, 0.57),
        (0.151, 0.037, 0.54),
        (0.48, -0.067, 0.32),
        (0.506, -0.080, 0.235),
        (0.538, -0.052, 0.26),
        (0.708, 0.043, 0.62),
    ] {
        let q = (y - z) / 0.34;
        let tear = stripe(
            u - root - k * (q + 0.29 * q * q) + 0.003 * (pores - 0.5) + 0.004 * (mottling - 0.5),
            0.0027,
        ) * smoothstep(1., 0.47, q.abs());
        s.tint(hex(0xc1c3bd), tear * (0.045 + 0.22 * speck));
        s.height -= 0.39 * tear;
    }

    s
}

pub(super) fn fin(id: SpeciesId, tile: u32, a: f32, b: f32, seed: u32) -> Skin {
    let orca = id == SpeciesId::Orca;
    if tile == 7 {
        let enamel = mix3(hex(0xa68565), hex(0xefe8c8), smoothstep(0.14, 0.57, b));
        let dark = mix3(hex(0x0d0712), hex(0x602e38), smoothstep(0.29, 0.48, (b - 0.48).abs()));
        let mut s = Skin::new(if a < 0.5 { dark } else { enamel });
        s.rough = 0.58;
        return s;
    }
    let n = fbm2(a * 11., b * 7., 3, seed + 47);
    let base = if orca {
        hex(0x0c1824)
    } else {
        match tile {
            TILE_DORSAL | TILE_DORSAL2 => hex(0x33434a),
            TILE_CAUDAL => hex(0x485257),
            TILE_PELVIC | TILE_ANAL => hex(0xa7aca6),
            _ => hex(0x575e5f),
        }
    };
    let mut s = Skin::new(mul3(base, 0.95 + 0.13 * n));
    let tip = smoothstep(0.74, 1.03, b);
    s.shade(1. - 0.29 * tip);
    if !orca {
        s.tint(hex(0xa1a5a6), smoothstep(0.9, 1., a + 0.064 * (n - 0.5)) * 0.38);

        // Faint, stretched collagen fibres and the dark leading tip.
        let marks = fbm2(a * 69. - b * 12., b * 9., 2, seed + 291);
        let leading = smoothstep(0.16, 0., a);
        s.shade(1. + 0.25 * (marks - 0.5) + 0.21 * (n - 0.5) + 0.20 * leading);
        if tile == TILE_PECTORAL {
            s.tint(hex(0x7e807b), 0.84 * smoothstep(0.44, 0.17, b));
            s.shade(1. + 0.39 * (fbm2(a * 41., b * 53., 2, seed + 924) - 0.5) * smoothstep(0.49, 0.16, b));
            s.tint(hex(0x1a252b), smoothstep(0.74, 0.92, b + 0.09 * (n - 0.5)));
        }
        if tile == TILE_CAUDAL {
            s.tint(hex(0x222b31), 0.5 * smoothstep(0.64, 0.99, b));
        }
        s.silver = 0.14;
    }
    if id == SpeciesId::Shark {
        let shoulder = match tile {
            TILE_DORSAL => 0.54,
            TILE_PECTORAL => 0.69,
            TILE_CAUDAL => 0.74,
            _ => 0.78,
        };
        let fibres=fbm2((a+0.29*b)*53.,b*7.7+3.81*n,3,seed+384);
        let tip_arch=if tile==TILE_DORSAL{0.21*(a-0.6)+0.092*(a*PI).sin()}else{0.12*(a-0.51)};
        let q=b-shoulder-tip_arch+0.047*(n-0.5)+0.016*(fibres-0.5);
        let base_shade = smoothstep(0.81,0.08,b);
        let skin=if tile==TILE_PECTORAL{hex(0x857b68)}else{hex(0x37464b)};
        s.tint(skin, 0.88*base_shade);
        s.shade(0.735+0.345*n+0.13*(1.-a));
        s.tint(hex(0xd4c9b5),smoothstep(-0.166,-0.047,q)*(0.64+0.28*fibres));
        s.tint(hex(0x11191e),smoothstep(-0.034,0.024,q));
        s.shade(0.76+0.54*fibres-0.14*a);
        s.height+=0.24*(fibres-0.5);
        s.tint(hex(0xdee2d8), smoothstep(0.935, 0.998, a) * smoothstep(0.17, 0.46, b) * 0.58);
    }
    s.rough = if orca { 0.36 } else { 0.51 };
    s.height += (n - 0.5) * 0.14;
    s
}
