//! The crossing check uses the same chart search as the player destination.
//! It only steers under power. No teleport or scripted hull positions after launch.
use super::*;

// The protected home bay is its own land mass. The atoll table contains
// only the outer islands and can have a single entry on sparse worlds.
fn centers() -> Vec<Vec3> {
    let mut result = atoll::islands(world::active().seed).map(|a| a.o);
    result.push(Vec3::ZERO);
    result
}
fn nearest(ports: &[Vec3], p: Vec3) -> usize {
    ports
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
        .unwrap()
        .0
}

fn coast(c: Camera, ports: &[Vec3], id: usize, heading: f32) -> Option<(Vec3, Vec3)> {
    let o = ports[id];
    let d = dir(heading);
    let seed = world::active().seed;
    // Follow the outer strand rather than a lagoon. Sample ground, not
    // wreck geometry. A detached needle is not a viable landing.
    let shore = (4..=112).rev().map(|i| o + d * i as f32).find(|q| {
        terrain::floor(q.x, q.z) > 0.14
            && nearest(ports, *q) == id
            && if o == Vec3::ZERO {
                q.x.abs() < 68. && q.z.abs() < 70.
            } else {
                atoll::near(seed, q.x, q.z).is_some_and(|m| m.id == id)
            }
    })?;
    let y = terrain::floor(shore.x, shore.z);
    let mut walk = c;
    walk.float = false;
    walk.motion.foot = true;
    walk.eye = shore.with_y(y + walking::EYE);
    if y > 1.44 || !walking::valid(walk) {
        return None;
    }
    for off in [11., 15., 19., 23., 28., 34., 41.] {
        let q = shore + d * off;
        if nearest(ports, q) != id {
            break;
        }
        let h = terrain::height(q.x, q.z);
        if h < -2.3 && h > -114. && navigable(Boat::new(265, q, heading), 0.68, -0.115) {
            // A swimmer needs a clear path into the shallows too.
            for i in 1..=(off * 2.) as usize {
                let p = shore + d * (i as f32 * 0.5);
                let rock = terrain::rock_top(p.x, p.z);
                if rock > 0.94
                    || !clearance::swimmable(p.with_y(0.56 + rock.max(0.)), 0.19)
                    || harbor::solid(p, 0.19)
                {
                    return None;
                }
            }
            return Some((q, walk.eye - Y * walking::EYE));
        }
    }
    None
}
fn channel(c: Camera) -> Option<(Boat, Vec3, Vec3, Vec3)> {
    let ports = centers();
    let mut legs = vec![];
    for (i, &a) in ports.iter().enumerate() {
        for (j, &b) in ports.iter().enumerate() {
            if i == j {
                continue;
            }
            let n = (b - a).normalize_or_zero();
            let score =
                (a.distance(b) - 275.).abs() + c.eye.distance(a) * 0.05 - 50. * n.dot(wind(c));
            legs.push((score, i, j));
        }
    }
    legs.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, i, j) in legs {
        let bearing = yaw(ports[j] - ports[i]);
        let points = |id, angle: f32| {
            (0..31)
                .filter_map(|step| {
                    let side = if step % 2 == 0 { 1. } else { -1. };
                    let dt = side * ((step + 1) / 2) as f32 * 0.098;
                    coast(c, &ports, id, angle + dt).map(|(p, shore)| (dt, p, shore))
                })
                .collect::<Vec<_>>()
        };
        let a = points(i, bearing);
        let b = points(j, bearing + PI);
        let mut ties = vec![];
        for &(du, p, shore) in &a {
            for &(dv, q, bank) in &b {
                let gap = p.distance(q);
                if gap < 43. {
                    continue;
                }
                let score =
                    (du.abs() + dv.abs()) * 31. + (gap - 135.).abs() * 0.57 + (du + dv).abs() * 24.;
                ties.push((score, p, q, shore, bank))
            }
        }
        ties.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, p, end, shore, bank) in ties.into_iter().take(64) {
            let boat = Boat::new(265, p, yaw(end - p));
            let n = (p.distance(end) / 0.68).ceil() as usize;
            if (0..=n).all(|i| {
                navigable(
                    Boat {
                        p: p.lerp(end, i as f32 / n as f32),
                        ..boat
                    },
                    0.68,
                    -0.115,
                )
            }) {
                return Some((boat, end, shore, bank));
            }
        }
    }
    None
}
pub(in crate::island) fn passage(c: Camera) -> Option<(Boat, Vec3)> {
    channel(c).map(|(b, end, _, _)| (b, end))
}
fn run(mut c: Camera) -> Result<(), String> {
    c.sky.hour = 18.5;
    c.sky.locked = true;
    let ports = centers();
    let (mut b, end, shore, bank) = channel(c).ok_or("No open reach between two islands")?;
    let nearest = |p| nearest(&ports, p);
    if nearest(shore) != nearest(b.p) || nearest(bank) != nearest(end) {
        return Err("Route misses the landing".into());
    }
    eprintln!("Channel survey: {} distinct islands ({} outer + home), walkable shores at {:?} and {:?}, swim {:.1} / {:.1} m",ports.len(),ports.len()-1,shore,bank,shore.distance(b.p),bank.distance(end));
    if nearest(b.p) == nearest(end) {
        return Err("Both stops are on the same island".into());
    }
    b.cargo[0] = 39;
    b.cargo[1] = 30;
    b.cargo[5] = 4;
    b.tool = Some(34);
    let start = b.p;
    let mut f = Fleet::default();
    let id = f.launch(b, c)?;
    f.recall(id, &mut c)?;
    if f.can_add(id, 1, c).is_ok() {
        return Err("Hold accepted excess freight".into());
    }
    let mut landed = false;
    for _ in 0..3900 {
        let ship = *f.get(id).unwrap();
        let turn = wrap(yaw(end - ship.p) - ship.yaw);
        let remaining = (end - ship.p).dot(b.forward());
        let thr = if remaining > ship.speed * 0.75 + 0.8 {
            1.
        } else {
            0.
        };
        if remaining < 2. && ship.speed < 1.25 {
            landed = true;
            break;
        }
        c.t += 1. / 30.;
        if let Some(e) = f.tick(
            &mut c,
            1. / 30.,
            thr,
            (turn * 3.).clamp(-1., 1.),
            Vec2::ZERO,
            false,
        ) {
            return Err(format!("{e} at {:?}, {remaining:.1} m remaining", ship.p));
        }
        if !c.eye.is_finite() {
            return Err("Invalid chase camera".into());
        }
    }
    let arrival = *f.get(id).unwrap();
    if !landed || arrival.p.distance(end) > 3. {
        return Err(format!(
            "Missed arrival {:?} from {:?} to {:?}",
            arrival.p, start, end
        ));
    }
    let mut placed = false;
    for side in [1., -1.] {
        for u in [0.15, 0., -0.25] {
            let p = arrival.p
                + arrival.right() * side * 3.45
                + arrival.forward() * arrival.length() * u;
            if harbor::place(harbor::Site { k: 280, p, rot: 0 }).is_ok() {
                placed = true;
                break;
            }
        }
        if placed {
            break;
        }
    }
    if !placed {
        return Err("No clear berth for the bell buoy".into());
    }
    f.tie(c)?;
    let tied = *f.get(id).unwrap();
    if tied.anchored() || tied.moor.is_none() {
        return Err("Missed the mooring ring".into());
    }
    let old_tide = tide(c);
    let record = f.save();
    let snapshot: Value = serde_json::from_str(&record.to_string()).map_err(|e| e.to_string())?;
    let mut again = Fleet::load(&snapshot);
    c.sky.hour = 3.;
    c.t += 772.;
    again.resume(&mut c);
    again.tick(&mut c, 1. / 30., 1., 1., Vec2::ZERO, false);
    let rebuilt = *again.get(id).ok_or("Missing saved boat")?;
    if again.save() != record
        || rebuilt.cargo != b.cargo
        || rebuilt.tool != b.tool
        || rebuilt.p != arrival.p
        || again.helm != Some(id)
    {
        return Err("Cargo, helm or mooring changed after reload".into());
    }
    again.leave(&mut c)?;
    if again.nearest(c.eye) != Some(id) {
        return Err("Boat cannot be reached after tide change".into());
    }
    again.board(id, &mut c)?;
    eprintln!("SAILING PASS seed {} island {} to {} {:.1} m at full load, {} cargo including pickaxe, tied and reboarded at tide {old_tide:.3} to {:.3}",world::active().seed,nearest(start)+1,nearest(end)+1,arrival.p.distance(start),b.load(),tide(c));
    Ok(())
}
pub(in crate::island) fn crossing(c: Camera) -> Result<(), String> {
    let initial = harbor::save();
    let result = run(c);
    harbor::load(&initial);
    result
}
