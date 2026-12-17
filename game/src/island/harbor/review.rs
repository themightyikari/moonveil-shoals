use super::*;

fn aim(mut c: Camera, p: Vec3, q: Vec3) -> Camera {
    c.look(p, q);
    c.float = false;
    c.eye = p;
    c
}

fn pier(c: Camera, p: Vec3, rot: u8) -> Result<Camera, &'static str> {
    let f = SIDES[rot as usize];
    let r = Y.cross(f);
    let (raft, error) = plan(aim(c, p - f * 2.3 + Y * 2.1, p), 277, rot, 5);
    if let Some(msg) = error {
        return Err(msg);
    }
    place(raft)?;
    let a = raft.p;
    let (finger, error) = plan(aim(c, a + Y * walking::EYE, a + f * 1.2), 268, rot, rot + 1);
    if let Some(msg) = error {
        return Err(msg);
    }
    if finger.p.distance(a + f * 3.2) > 0.03 {
        return Err("Incorrect slip direction");
    }
    place(finger)?;
    let post = Site {
        k: 270,
        p: finger.p + f * 1.14 - r * 0.48,
        rot,
    };
    place(post)?;
    if remove(finger).is_ok()
        || !solid(finger.p, 0.12)
        || !sockets(post.p, 1.).iter().any(|q| tied_site(*q, post))
    {
        return Err("Pier bears a line and cannot be removed");
    }
    let extension = Site {
        k: 277,
        p: a + r * 3.10,
        rot,
    };
    place(extension)?;
    let light = Site { k: 287, p: a, rot };
    place(light)?;
    interact(light, c);
    let snapshot = save();
    load(&Value::Null);
    load(&snapshot);
    if save() != snapshot
        || board(finger.p + Y * walking::EYE, false).is_none()
        || !read().iter().any(|b| b.s == light && b.covered)
    {
        return Err("Harbor reload changed a fitting or walkable height");
    }
    interact(light, c);
    for (k, x, z) in [
        (281, 1.93, -1.21),
        (274, 3.7, 0.4),
        (288, 3.24, -0.99),
        (271, 0.43, 4.57),
        (272, -0.506, 2.57),
        (289, -1.316, 0.45),
    ] {
        place(Site {
            k,
            p: a + r * x + f * z,
            rot: (rot + u8::from(matches!(k, 272 | 289))) % 4,
        })?;
    }
    for (k, x, z) in [(278, -3., 3.3), (280, 5.64, 4.16), (279, 5.9, 1.1)] {
        let _ = place(Site {
            k,
            p: (a + r * x + f * z).with_y(0.),
            rot,
        });
    }
    let _ = place(Site {
        k: 266,
        p: a + r * 3.10 + f * 3.2,
        rot,
    });
    let mut cam = aim(
        c,
        a + f * 9.3 + r * 6.65 + Y * 3.48,
        a + r * 1.63 + f * 0.55 + Y * 1.69,
    );
    cam.fov = 56.;
    Ok(cam)
}

pub(in crate::island) fn test_dock(c: Camera) -> Result<Camera, String> {
    let before = save();
    let mut last = "No beach";
    for (_, stop) in littoral::stops() {
        let w = littoral::toward_water(stop).normalize_or_zero();
        let rot = SIDES
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.dot(w).total_cmp(&b.dot(w)))
            .unwrap()
            .0 as u8;
        for distance in [6., 8., 4., 11., 14., 18., 23., 30., 40.] {
            for along in [0., -7., 7.] {
                let p = (stop + w * distance + Y.cross(w) * along).with_y(0.);
                if !(-16.0..-0.16).contains(&terrain::floor(p.x, p.z)) {
                    continue;
                }
                load(&before);
                match pier(c, p, rot) {
                    Ok(cam) => return Ok(cam),
                    Err(message) => last = message,
                }
            }
        }
    }
    load(&before);
    Err(format!("No harbor site passed the placement test ({last})"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stairs_follow_direction_and_height() {
        for rot in 0..4 {
            let s = Site {
                k: 266,
                p: vec3(20., 1., 5.),
                rot,
            };
            assert_eq!(s.deck_at(s.p - s.side() * 1.53, 0.), Some(1.));
            assert!(s.deck_at(s.p + s.side() * 1.56, 0.).unwrap() < -0.34);
            assert!(s.deck_at(s.p + s.right() * 1.01, 0.).is_none());
        }
    }
    #[test]
    fn sockets_are_unique_and_local() {
        let deck = Site {
            k: 268,
            p: Vec3::ZERO,
            rot: 1,
        };
        let mut q = Vec::new();
        deck.rings(|p| q.push(p));
        assert_eq!(q.len(), 4);
        for (i, p) in q.iter().enumerate() {
            assert!(tied_site(*p, deck));
            assert!(!q[..i].contains(p));
        }
    }
}
