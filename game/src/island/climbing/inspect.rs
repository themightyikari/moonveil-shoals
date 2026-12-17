//! Rehearse actual button movement against the generated contact mesh.
use super::*;
fn launch(mut c: Camera, p: Vec3, dir: Vec3, water: bool) -> Camera {
    c.motion = Default::default();
    c.float = water;
    c.motion.foot = !water;
    c.eye = p;
    if water {
        c.eye.y = c.sea() + 0.42;
    }
    c.yaw = dir.x.atan2(-dir.z);
    c.pitch = 0.22;
    c.fov = 67.;
    c
}

fn swim(start: Camera, blocks: &[(Vec3, f32)], hz: u32) -> Option<[Camera; 3]> {
    let mut c = start;
    let dir = c.dir().with_y(0.).normalize();
    let mut g = Grip::default();
    let dt = 1. / hz as f32;
    let mut stamina = 100.;
    let mut fatigue: f32 = 0.;
    let mut velocity = dir * 2.6;
    let mut mid = None;
    for _ in 0..hz * 3 {
        c.t += dt;
        velocity = velocity.lerp(dir * 2.6, 1. - (-9. * dt).exp());
        let before = c.eye;
        advance(
            &mut c,
            velocity * dt,
            dt,
            0.,
            WallInput {
                hold: true,
                jump_edge: false,
            },
            blocks,
            &mut velocity,
            &mut g,
            &mut stamina,
            &mut fatigue,
        );
        if !c.eye.is_finite() || c.eye.distance(before) > 0.65 {
            return None;
        }
        if g.active() && c.eye.y > 1.19 && mid.is_none() {
            mid = Some(c);
        }
        if !g.active() && c.motion.foot && c.motion.fall == 0. {
            let floor = terrain::footing(c.eye);
            if floor < 0.19 || floor - terrain::floor(c.eye.x, c.eye.z) < 0.26 {
                return None;
            }
            let at = c.eye;
            for _ in 0..hz / 3 {
                c.t += dt;
                advance(
                    &mut c,
                    Vec3::ZERO,
                    dt,
                    0.,
                    WallInput::default(),
                    blocks,
                    &mut velocity,
                    &mut g,
                    &mut stamina,
                    &mut fatigue,
                );
            }
            if !walking::valid(c)
                || c.eye.distance(at) > 0.02
                || (c.eye.y - EYE - floor).abs() > 0.015
            {
                return None;
            }
            return Some([start, mid?, c]);
        }
    }
    None
}

pub(in crate::island) fn review(
    base: Camera,
    blocks: &[(Vec3, f32)],
) -> Result<[Camera; 3], String> {
    let mut tries = 0;
    for q in terrain::ledges() {
        if q.y > 3.6 || temples::reserved(q) || terrain::floor(q.x, q.z) > q.y - 0.52 {
            continue;
        }
        let top = q + UP * EYE;
        if (terrain::footing(top) - q.y).abs() > 0.04 || !walking::room(top) {
            continue;
        }
        for i in 0..12 {
            let a = std::f32::consts::TAU * i as f32 / 12.;
            let dir = vec3(a.sin(), 0., -a.cos());
            for r in [1.34, 1.77, 2.3, 3.1, 4.05] {
                let start = launch(base, q - dir * r, dir, true);
                if terrain::footing(start.eye) > -1.36
                    || !free(start.eye)
                    || !terrain::safe(start.eye.with_y(-0.24))
                {
                    continue;
                }
                tries += 1;
                if tries > 96 {
                    return Err(format!("No stable shore climb in {tries} attempts"));
                }
                let Some(trip) = swim(start, blocks, 60) else {
                    continue;
                };
                if ![30, 120]
                    .into_iter()
                    .all(|hz| swim(start, blocks, hz).is_some())
                {
                    continue;
                }
                eprintln!("SHORE PASS seed={} water={:?} landed={:?} attempts={tries} held grip, no jump, stable footing @30/60/120Hz",world::active().seed,start.eye,trip[2].eye);
                return Ok(trip);
            }
        }
    }
    Err(format!("No wet shore near rock in {tries} attempts"))
}

pub(in crate::island) fn temple_review(
    base: Camera,
    s: temples::Site,
) -> Result<[Camera; 3], String> {
    let start = launch(base, approach(s) + UP * EYE, -s.front, false);
    let mut c = start;
    let mut g = Grip::default();
    let mut stamina = 100.;
    let mut fatigue: f32 = 0.;
    let mut velocity = Vec3::ZERO;
    let mut stops = vec![];
    let dt = 1. / 60.;
    let mut pause = 0;
    let mut lunged = false;
    for _ in 0..420 {
        let rest = pause > 0;
        if rest {
            pause -= 1;
        }
        c.t += dt;
        fatigue = (fatigue - dt).max(0.);
        if fatigue == 0. {
            stamina = f32::min(100., stamina + 26. * dt)
        }
        let aim = if rest { Vec3::ZERO } else { -s.front * 3.7 };
        velocity = velocity.lerp(aim, 1. - (-9. * dt).exp());
        let attached = g.active();
        let jump_edge = attached && !lunged && !rest;
        let prior = stamina;
        advance(
            &mut c,
            velocity * dt,
            dt,
            0.,
            WallInput {
                hold: !rest,
                jump_edge,
            },
            &[],
            &mut velocity,
            &mut g,
            &mut stamina,
            &mut fatigue,
        );
        if jump_edge {
            if (prior - stamina - LUNGE_COST).abs() > 0.01 || g.burst <= 0. {
                return Err("No upward lunge from the temple wall".into());
            }
            lunged = true;
        }
        if attached && !g.active() && c.motion.fall == 0. {
            let pt = s.local(c.eye - UP * EYE);
            if pt.y > s.plan().throne + 4.98 {
                if !lunged
                    || stops.len() != 2
                    || !walking::valid(c)
                    || (c.eye - UP * EYE).distance(treasure(s)) > 1.24
                {
                    return Err(format!(
                        "Bad treasure landing at {pt:?} stops {}",
                        stops.len()
                    ));
                }
                eprintln!("CLIMB PASS seed={} {} lunge cost {LUNGE_COST}, reached coffer, two rests, end={pt:?}",world::active().seed,s.name());
                return Ok([start, stops[0], c]);
            }
            stops.push(c);
            pause = 52;
        }
    }
    Err(format!(
        "Climb stopped at {:?} start={:?} stops={} g={g:?} foot={} valid={}",
        s.local(c.eye - UP * EYE),
        s.local(start.eye - UP * EYE),
        stops.len(),
        c.motion.foot,
        walking::valid(c)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wall_jump_is_a_bounded_single_stroke() {
        for hz in [30, 60, 120] {
            let mut g = Grip::default();
            let mut stamina = 100.;
            let mut fatigue = 0.;
            g.request_lunge(&mut stamina, &mut fatigue);
            assert_eq!(stamina, 100.);
            g.attached = true;
            g.auto = true;
            g.request_lunge(&mut stamina, &mut fatigue);
            assert_eq!(stamina, 100.);
            g.auto = false;
            g.exit = Some(g.last - UP * 0.14);
            g.request_lunge(&mut stamina, &mut fatigue);
            assert_eq!(stamina, 100.);
            g.exit = None;
            g.request_lunge(&mut stamina, &mut fatigue);
            g.request_lunge(&mut stamina, &mut fatigue);
            assert_eq!(stamina, 100. - LUNGE_COST);
            let dt = 1. / hz as f32;
            let n = (dt / 0.010).ceil();
            let mut extra = 0.;
            while g.burst > 0. {
                let speed = g.speed(dt / n);
                assert!(speed * dt / n < 0.10);
                extra += (speed - ASCEND) * dt / n;
            }
            assert!((1.15..1.22).contains(&extra));
            stamina = LUNGE_COST - 1.;
            g.request_lunge(&mut stamina, &mut fatigue);
            assert_eq!(stamina, LUNGE_COST - 1.);
            assert_eq!(g.burst, 0.);
            assert!(g.short > 0.);
        }
    }
    // Exercise the automatic wading transition separately from the rock
    // replay, using the shoreline survey rather than favourable handpicked
    // coordinates. No Jump or grip is ever sent on this route.
    fn walk_in(base: Camera, seed: u64) {
        use crate::island::littoral;
        let (mut attempts, mut dry, mut shallow) = (0, 0, 0);
        for (kind, spot) in littoral::stops() {
            if !matches!(kind, littoral::Kind::Swash) {
                continue;
            }
            let dir = -littoral::toward_water(spot).with_y(0.).normalize_or_zero();
            let Some((mut cam, range)) = (3..=25).find_map(|m| {
                let start = launch(base, spot - dir * m as f32, dir, true);
                (terrain::footing(start.eye) < -1.36 && free(start.eye)).then_some((start, m))
            }) else {
                continue;
            };
            attempts += 1;
            let (mut grip, mut speed) = (Grip::default(), dir * 3.7);
            let (mut stamina, mut fatigue) = (100., 0.);
            let mut waded = false;
            for _ in 0..(range + 4) * 20 {
                let dt = 1. / 60.;
                cam.t += dt;
                advance(
                    &mut cam,
                    dir * 3.7 * dt,
                    dt,
                    0.,
                    WallInput::default(),
                    &[],
                    &mut speed,
                    &mut grip,
                    &mut stamina,
                    &mut fatigue,
                );
                assert!(cam.eye.is_finite() && (!grip.active() || grip.auto));
                assert_eq!(stamina, 100.);
                if !grip.active() && cam.motion.foot && cam.motion.fall == 0. && walking::valid(cam)
                {
                    if cam.eye.y < EYE {
                        waded = true;
                    }
                    if cam.eye.y > EYE + 0.02 {
                        dry += 1;
                        break;
                    }
                }
            }
            if waded {
                shallow += 1;
            }
        }
        eprintln!("WADE {seed} swash lines {attempts}, stood in shallows {shallow}, reached dry ground {dry} with no grip or jump");
        if attempts > 0 {
            assert!(dry > 0, "No authored beach accessible for seed {seed}");
        }
    }
    #[test]
    fn seam_has_space_for_arms_and_knee() {
        for q in [Vec3::ZERO, vec3(101., 0., -12.), vec3(-100., 0., 204.)] {
            let p = q.with_y(5.);
            let hold = p - UP * seam(p);
            assert!(foothold(hold));
            assert!(foothold(hold + Vec3::X * 0.38));
            assert!(!foothold(hold + UP));
            assert!(foothold(hold + UP * SPACING));
            assert!(hold.y < ASCEND * 100. / COST);
        }
    }
    #[test]
    fn chest_shelf_keeps_two_clear_rests() {
        for i in 0..24 {
            let s = temples::Site {
                o: Vec3::Y * 2.24,
                front: Vec3::Z,
                salt: i,
                side: if i % 2 == 0 { -1. } else { 1. },
                kind: (i % 3) as usize,
            };
            let [a, b, c] = shelves(s);
            assert!(a.1 - b.1 > 0.60 && b.1 - c.1 > 0.60);
            assert!(a.0 > 1. && b.0 > a.0 + 1. && c.0 > b.0 + 1.);
            let route = s.local(treasure(s)) - s.local(approach(s));
            assert!((route.y - 5.).abs() < 0.01 && route.z < -2.8 && route.x.abs() < 0.02);
        }
    }
    #[test]
    #[ignore = "rebuilds entire archipelagos, run alone"]
    fn approaches_and_outposts() {
        use crate::island::garrison::sites;
        let old = world::active();
        for seed in [405, 408, 693417] {
            world::activate(world::Spec {
                seed,
                ..world::DEFAULT
            });
            let base = Camera::new();
            let mut total = 0;
            let mut landed = 0;
            let mut clear_rock = 0;
            let mut released = 0;
            let start = std::time::Instant::now();
            let camps = sites::all();
            eprintln!("POSTS {seed} built in {:?}", start.elapsed());
            let mut kinds = [0; 8];
            for s in &camps {
                let mut a = 0;
                for q in &s.roster {
                    kinds[q.kind] += 1;
                    if walking::room(q.p + UP * EYE) {
                        a += 1
                    }
                }
                eprintln!(
                    "SITE {} actual {a}/{} clear foot columns @{:?}",
                    s.name,
                    s.roster.len(),
                    s.p
                );
                assert_eq!(
                    a,
                    s.roster.len(),
                    "Obstructed guard at {} on {seed}",
                    s.name
                );
            }
            eprintln!("POPULATION {seed} {kinds:?}");
            let respawn = sites::save();
            sites::load(&respawn);
            assert_eq!(
                camps.iter().map(|a| a.p).collect::<Vec<_>>(),
                sites::all().iter().map(|a| a.p).collect::<Vec<_>>()
            );
            'many: for q in terrain::ledges() {
                if q.y < 0.25 || q.y > 3.6 || temples::reserved(q) || !walking::room(q + UP * EYE) {
                    continue;
                }
                for i in 0..12 {
                    let a = std::f32::consts::TAU * i as f32 / 12.;
                    let dir = vec3(a.sin(), 0., -a.cos());
                    let mut cam = launch(base, q - dir * 3.3, dir, true);
                    if terrain::footing(cam.eye) > -1.36
                        || !free(cam.eye)
                        || !terrain::safe(cam.eye.with_y(-0.24))
                    {
                        continue;
                    }
                    let mut stamina = 100.;
                    let mut fatigue = 0.;
                    let mut velocity = dir * 2.6;
                    let mut g = Grip::default();
                    let dt = 1. / 60.;
                    let mut ok = false;
                    for _ in 0..270 {
                        cam.t += dt;
                        velocity = velocity.lerp(dir * 2.6, 1. - (-9. * dt).exp());
                        advance(
                            &mut cam,
                            velocity * dt,
                            dt,
                            0.,
                            WallInput {
                                hold: true,
                                jump_edge: false,
                            },
                            &[],
                            &mut velocity,
                            &mut g,
                            &mut stamina,
                            &mut fatigue,
                        );
                        assert!(cam.eye.is_finite());
                        if !g.active()
                            && cam.motion.foot
                            && cam.motion.fall == 0.
                            && walking::valid(cam)
                            && cam.eye.y > EYE + 0.16
                        {
                            ok = true;
                            if terrain::footing(cam.eye)
                                > terrain::floor(cam.eye.x, cam.eye.z) + 0.23
                            {
                                clear_rock += 1
                            }
                            break;
                        }
                    }
                    total += 1;
                    if ok {
                        landed += 1;
                    } else {
                        // Missing a dry foothold is not the same as being trapped.
                        // Release the grip and test that ordinary swim/step input
                        // can still move at least a body width away from the lip.
                        let side = UP.cross(dir);
                        let mut escape = 0.0_f32;
                        for away in [-dir, side, -side, dir] {
                            let mut release = cam;
                            let mut grip = g;
                            let mut v = velocity;
                            let (mut left, mut exhausted) = (stamina, fatigue);
                            for _ in 0..90 {
                                release.t += dt;
                                v = v.lerp(away * 2.6, 1. - (-9. * dt).exp());
                                advance(
                                    &mut release,
                                    v * dt,
                                    dt,
                                    0.,
                                    WallInput::default(),
                                    &[],
                                    &mut v,
                                    &mut grip,
                                    &mut left,
                                    &mut exhausted,
                                );
                                let distance = (release.eye - cam.eye).with_y(0.).length();
                                if terrain::safe(release.eye) {
                                    escape = escape.max(distance);
                                }
                            }
                            if escape >= 0.72 {
                                break;
                            }
                            eprintln!("BLOCKED at {:?} foot {} float {} fall {} grip {} floor {} release to {:?} foot {} float {} grip {}",cam.eye,cam.motion.foot,cam.float,cam.motion.fall,g.active(),terrain::footing(cam.eye),release.eye,release.motion.foot,release.float,grip.active());
                        }
                        eprintln!("MISS {seed} {q:?} dir {dir:?} end {:?} attached {} escape {escape:.2}m",cam.eye,g.active());
                        if escape >= 0.72 {
                            released += 1
                        }
                    }
                    if total >= 32 {
                        break 'many;
                    }
                }
            }
            eprintln!("BANK {seed} dry {landed}/{total} high rock {clear_rock}");
            eprintln!(
                "RELEASE {seed} free to move after missed landing {released}/{}",
                total - landed
            );
            assert_eq!(landed + released, total, "Shoreline trap on {seed}");
            assert!(total >= 24 && landed * 5 >= total * 4);
            walk_in(base, seed);
        }
        world::activate(old);
    }
    #[test]
    #[ignore = "rebuilds entire archipelagos, run alone"]
    fn exits_and_sanctuaries() {
        let old = world::active();
        for seed in [405, 408, 693417] {
            world::activate(world::Spec {
                seed,
                ..world::DEFAULT
            });
            let c = Camera::new();
            review(c, &[]).unwrap();
            for &s in terrain::sites().iter() {
                temple_review(c, s).unwrap();
            }
        }
        world::activate(old);
    }
}
