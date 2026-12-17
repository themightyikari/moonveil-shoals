//! Exercise public actions on an empty ledger. The capture caller owns the
//! world, frame cadence and output. Restore live casts even on capture error.
use super::*;
pub(in crate::island) fn review(
    c: Camera,
    mut capture: impl FnMut(Camera, &str) -> Result<(), String>,
) -> Result<(), String> {
    let old = COAST.with(|s| s.replace(Coast::default()));
    let result = run(c, &mut capture);
    COAST.with(|s| s.replace(old));
    result
}
fn run(
    mut c: Camera,
    capture: &mut impl FnMut(Camera, &str) -> Result<(), String>,
) -> Result<(), String> {
    let valid = |q: Vec3| {
        q.x.abs().max(q.z.abs()) < world::bound() - 6. && terrain::rock_top(q.x, q.z) < -4.
    };
    let front = c.dir().with_y(0.).normalize_or(Vec3::Z);
    let spot = |at: Vec3, f: Vec3| {
        [4., 9., 15., 24., 35., 51., 71.]
            .into_iter()
            .map(|r| at.with_y(0.) + f * r)
            .find(|q| valid(*q) && valid(*q - f * 3.) && valid(*q + f.cross(Vec3::Y) * 2.))
            .map(|q| (q, f))
    };
    let (p, f) = spot(c.eye, front)
        .or_else(|| {
            littoral::stops()
                .into_iter()
                .find_map(|(_, p)| spot(p, littoral::toward_water(p)))
        })
        .ok_or("No fishing water")?;
    let side = Vec3::Y.cross(f);
    let eye = p - f * 4.1 + Vec3::Y * 1.74;
    c.look(eye, p + Vec3::Y * 0.42);
    c.float = false;
    c.eye = eye;
    c.fov = 49.;
    c.rain = 0.;
    c.sky.hour = 17.6;
    let mut stock = [0; 12];
    let mut tides = [0; 2];
    use_at(0, p, c, &mut stock, &mut tides)?;
    tick(0.55, c);
    c.t += 0.55;
    capture(c, "90-cast")?;
    // Drive the reaction at the boundary between simulation and rendering.
    let bite = || COAST.with_borrow(|s| s.line.map(|l| l.bite - l.age).ok_or("Missing line"));
    let next = bite()?;
    sight(Some(p + side));
    tick(next, c);
    c.t += next;
    if bite()? < 1. || drift().is_none_or(|s| s.scare.is_none()) {
        return Err("Hunter did not interrupt cast".into());
    }
    tick(1.70, c);
    c.t += 1.70;
    if bite()? > 0. {
        return Err("Missed bite".into());
    }
    capture(c, "91-bite")?;
    let mut under = c;
    under.look(p + side * 2.75 - Vec3::Y * 1.76, p - Vec3::Y * 1.23);
    under.fov = 68.;
    capture(under, "92-bait")?;
    use_at(0, p, c, &mut stock, &mut tides)?;
    tick(0.26, c);
    c.t += 0.26;
    capture(c, "93-catch")?;
    if active() || stock[6] != 1 {
        return Err("Fishing reward mismatch".into());
    }
    use_at(296, p, c, &mut stock, &mut tides)?;
    advance(57.);
    load(&save());
    use_at(296, p, c, &mut stock, &mut tides)?;
    load(&save());
    use_at(296, p, c, &mut stock, &mut tides)?;
    if tides[0] != 2 || COAST.with_borrow_mut(|s| s.population(p).2.debt) != 1 {
        return Err("Fishery save mismatch".into());
    }
    advance(28.);
    if COAST.with_borrow_mut(|s| s.population(p).2.debt) != 0 {
        return Err("Shoal did not repopulate".into());
    }
    eprintln!(
        "FISHERY PASS seed {} cast predator bite haul persistence recovery",
        world::active().seed
    );
    Ok(())
}
