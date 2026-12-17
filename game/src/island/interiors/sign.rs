use super::*;
mod script;

// Both faces have independent, outward-reading lettering. The vertical centre,
// usable half-width, half-height, and face depth stay shared with the frame.
fn panel(k: usize) -> (f32, f32, f32, f32, Vec3) {
    match k {
        420 => (1.375, 0.85, 0.235, 0.055, BLUE),
        421 => (1.52, 0.644, 0.309, 0.06, WINE * 0.68),
        422 => (1.23, 0.709, 0.16, 0.043, WALNUT),
        _ => (0.705, 0.61, 0.31, 0.047, v(0.079, 0.139, 0.128)),
    }
}
pub(super) fn frame(a: &mut Art, k: usize) {
    let (y, x, h, z, paint) = panel(k);
    let c = Y * y;
    a.slab(c, v(x * 2., h * 2., z * 2.), paint, OAK);
    for i in [-1., 1.] {
        a.board(
            c + Y * i * (h + 0.019),
            x * 2. + 0.081,
            z * 2. + 0.013,
            0.04,
            if k == 422 { TEAK } else { HONEY },
        );
        a.slab(
            c + Y * i * (h - 0.029),
            v(x * 2. - 0.04, 0.011, z * 2. + 0.005),
            BRASS,
            METAL,
        );
        for j in [-1., 1.] {
            a.rod(
                c + v(i * (x - 0.035), j * (h - 0.065), -z - 0.006),
                c + v(i * (x - 0.035), j * (h - 0.065), z + 0.006),
                0.012,
                BRASS,
                METAL,
            )
        }
        let foot = X * i * (x + 0.07);
        match k {
            420 | 421 => {
                let top = if k == 420 { 1.7 } else { 2. };
                a.beam(foot, foot + Y * top, 0.127, 0.127, WALNUT);
                a.vessel(
                    foot + Y * (top - 0.04),
                    &[
                        (0., 0.079),
                        (0.043, 0.079),
                        (0.051, 0.042),
                        (0.089, 0.034),
                        (0.156, 0.008),
                    ],
                    BRASS,
                    METAL,
                );
                a.vessel(
                    foot,
                    &[(0., 0.146), (0.063, 0.146), (0.125, 0.107), (0.218, 0.098)],
                    PEWTER * 0.68,
                    STONE,
                );
                a.hoop(foot + Y * 0.91, Y, 0.086, 0.01, BRASS, METAL);
                if k == 420 {
                    a.beam(
                        foot + Y * 0.73,
                        foot + Y * 1.12 - X * i * 0.36,
                        0.075,
                        0.075,
                        TEAK,
                    );
                    a.rod(foot + Y * 0.31, foot + Y * 0.38, 0.093, ROPE, CLOTH);
                } else {
                    a.rod(
                        X * i * 0.43 + Y * 1.821,
                        X * i * 0.43 + Y * 1.941,
                        0.013,
                        IRON,
                        METAL,
                    );
                    a.hoop(X * i * 0.43 + Y * 1.88, Z, 0.033, 0.008, BRASS, METAL);
                }
            }
            422 => {
                if i > 0. {
                    a.beam(O, Y * 1.035, 0.133, 0.127, WALNUT);
                    a.hoop(Y * 0.99, Y, 0.09, 0.012, ROPE, CLOTH);
                    a.vessel(O, &[(0., 0.148), (0.07, 0.133), (0.18, 0.093)], TEAK, OAK);
                }
                a.beam(
                    X * x + Y * (y + i * h),
                    X * 0.931 + Y * y,
                    0.077,
                    0.057,
                    HONEY,
                );
            }
            _ => {
                for side in [-1., 1.] {
                    a.beam(
                        foot + Z * side * 0.29 + Y * 0.013,
                        foot + Y * 1.119,
                        0.071,
                        0.067,
                        TEAK,
                    );
                }
                a.rod(
                    foot + Y * 1.1 - Z * 0.061,
                    foot + Y * 1.1 + Z * 0.061,
                    0.034,
                    BRASS,
                    METAL,
                );
                a.rod(
                    foot + Y * 0.28 - Z * 0.223,
                    foot + Y * 0.28 + Z * 0.223,
                    0.008,
                    ROPE,
                    CLOTH,
                );
            }
        }
    }
    if k == 420 {
        a.board(Y * 1.662, 2.14, 0.19, 0.072, TEAK)
    }
    if k == 421 {
        a.board(Y * 1.951, 1.608, 0.16, 0.092, WALNUT)
    }
    if k == 423 {
        a.board(Y * 1.126, 1.47, 0.114, 0.066, WALNUT)
    }
}

// Reserve alphabet for machines without a usable system font.
fn glyph(ch: char) -> [u8; 5] {
    match ch.to_ascii_uppercase() {
        'A' => [126, 9, 9, 9, 126],
        'B' => [127, 73, 73, 73, 54],
        'C' => [62, 65, 65, 65, 34],
        'D' => [127, 65, 65, 34, 28],
        'E' => [127, 73, 73, 73, 65],
        'F' => [127, 9, 9, 9, 1],
        'G' => [62, 65, 73, 73, 58],
        'H' => [127, 8, 8, 8, 127],
        'I' => [0, 65, 127, 65, 0],
        'J' => [32, 64, 65, 63, 1],
        'K' => [127, 8, 20, 34, 65],
        'L' => [127, 64, 64, 64, 64],
        'M' => [127, 2, 12, 2, 127],
        'N' => [127, 4, 8, 16, 127],
        'O' => [62, 65, 65, 65, 62],
        'P' => [127, 9, 9, 9, 6],
        'Q' => [62, 65, 81, 33, 94],
        'R' => [127, 9, 25, 41, 70],
        'S' => [38, 73, 73, 73, 50],
        'T' => [1, 1, 127, 1, 1],
        'U' => [63, 64, 64, 64, 63],
        'V' => [15, 48, 64, 48, 15],
        'W' => [127, 32, 24, 32, 127],
        'X' => [99, 20, 8, 20, 99],
        'Y' => [3, 4, 120, 4, 3],
        'Z' => [97, 81, 73, 69, 67],
        '0' => [62, 81, 73, 69, 62],
        '1' => [0, 66, 127, 64, 0],
        '2' => [98, 81, 73, 73, 70],
        '3' => [34, 65, 73, 77, 50],
        '4' => [24, 20, 18, 127, 16],
        '5' => [39, 69, 69, 69, 57],
        '6' => [62, 73, 73, 73, 48],
        '7' => [1, 113, 9, 5, 3],
        '8' => [54, 73, 73, 73, 54],
        '9' => [6, 73, 73, 73, 62],
        ' ' => [0; 5],
        '-' => [8; 5],
        '+' => [8, 8, 62, 8, 8],
        '!' => [0, 0, 95, 0, 0],
        '&' => [54, 73, 86, 32, 80],
        '#' => [20, 127, 20, 127, 20],
        '@' => [62, 65, 93, 85, 94],
        '.' => [0, 0, 96, 0, 0],
        ',' => [0, 64, 48, 0, 0],
        ':' => [0, 0, 54, 0, 0],
        ';' => [0, 64, 54, 0, 0],
        '\'' => [0, 0, 3, 0, 0],
        '"' => [0, 3, 0, 3, 0],
        '(' => [0, 28, 34, 65, 0],
        ')' => [0, 65, 34, 28, 0],
        '/' => [32, 16, 8, 4, 2],
        '\\' => [2, 4, 8, 16, 32],
        '_' => [64; 5],
        '=' => [20; 5],
        '*' => [20, 8, 62, 8, 20],
        '<' => [8, 20, 34, 65, 0],
        '>' => [0, 65, 34, 20, 8],
        '$' => [36, 42, 127, 42, 18],
        '%' => [35, 19, 8, 100, 98],
        '^' => [4, 2, 1, 2, 4],
        '[' => [0, 127, 65, 65, 0],
        ']' => [0, 65, 65, 127, 0],
        '|' => [0, 0, 127, 0, 0],
        '~' => [8, 4, 8, 16, 8],
        '`' => [0, 1, 2, 0, 0],
        '{' => [8, 54, 65, 0, 0],
        '}' => [0, 0, 65, 54, 8],
        _ => [2, 1, 81, 9, 6],
    }
}
pub(super) fn paint(a: &mut Art, k: usize, text: &str) {
    if script::letter(a,k,text){return}
    let (y, x, h, z, _) = panel(k);
    let s = if text.trim().is_empty() {
        "Harbour"
    } else {
        text.trim()
    };
    let s = &s[..s.char_indices().nth(16).map_or(s.len(), |(i, _)| i)];
    // Tall panels can carry two lines. Split only at an existing word
    // boundary so labels, prices and names remain exactly as entered.
    let split = if k != 422 && s.chars().count() >= 11 {
        s.match_indices(' ')
            .filter_map(|(i, _)| {
                let (left, right) = s.split_at(i);
                let (left, right) = (left.trim_end(), right.trim_start());
                (left.len() >= 3 && right.len() >= 3).then_some((left, right))
            })
            .min_by_key(|(a, b)| a.len().abs_diff(b.len()))
    } else {
        None
    };
    let (top, bottom) = split.unwrap_or((s, ""));
    let two = !bottom.is_empty();
    let cells = (top.chars().count().max(bottom.chars().count()) * 6 - 1) as f32;
    let dx = ((x - 0.064) * 2. / cells).min(0.056);
    let dy = ((h - 0.052) * 2. / if two { 15. } else { 7. }).min(dx * 1.36);
    let dx = dx.min(dy * 1.25);
    for (line, label) in [top, bottom].into_iter().enumerate() {
        if label.is_empty() {
            continue;
        }
        let cy = y + if two {
            if line == 0 {
                4. * dy
            } else {
                -4. * dy
            }
        } else {
            0.
        };
        let width = (label.chars().count() * 6 - 1) as f32;
        // Slightly raised enamel keeps the strokes clear of the wood
        // when the sign is viewed from the far side of the square.
        for (index, ch) in label.chars().enumerate() {
            let pixels = glyph(ch);
            for row in 0..7 {
                let mut col = 0;
                while col < 5 {
                    if pixels[col] & (1 << row) == 0 {
                        col += 1;
                        continue;
                    }
                    let begin = col;
                    while col < 5 && pixels[col] & (1 << row) != 0 {
                        col += 1;
                    }
                    for side in [-1., 1.] {
                        let p = v(
                            ((index * 6 + begin) as f32 - width * 0.5 - 0.045) * dx * side,
                            cy + (2.5 - row as f32) * dy,
                            (z + 0.012) * side,
                        );
                        let d = X * ((col - begin) as f32 + 0.09) * dx * side;
                        let u = Y * dy;
                        a.face([p, p + d, p + d + u, p + u], IVORY, 110.);
                    }
                }
            }
        }
    }
}
