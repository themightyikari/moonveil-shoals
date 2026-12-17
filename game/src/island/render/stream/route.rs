//! A 64 m tile may occupy hundreds of MiB. Keep full detail along the
//! predicted swim path even when the cache cannot fit distant scenery.
use super::*;

pub(super) struct Route {
    eye: Vec3,
    delta: Vec3,
    low: bool,
}

impl Route {
    pub(super) fn new(eye: Vec3, velocity: Vec3, low: bool) -> Self {
        // At the 10 m/s sprint this gives workers one column of lead time.
        // Vertical movement never predicts a change of water column.
        let delta = (velocity.with_y(0.) * 6.4).clamp_length_max(64.);
        Self { eye, delta, low }
    }

    pub(super) fn score(&self, a: Address) -> f32 {
        a.dist(self.eye).min(a.dist(self.eye + self.delta) + 7.)
    }

    // First distance along the route inside a guard-expanded tile. Using
    // the enclosing square is conservative at diagonal crossings and also
    // catches a tile touched only midway through the predicted step.
    fn entry(&self, a: Address) -> Option<f32> {
        if self.low || self.delta == Vec3::ZERO {
            return None;
        }
        let lo = a.origin() - self.eye - GUARD;
        let hi = lo + (64. + 2. * GUARD);
        let (mut enter, mut leave) = (0_f32, 1_f32);
        for axis in [0, 2] {
            let step = self.delta[axis];
            if step == 0. {
                if lo[axis] > 0. || hi[axis] < 0. {
                    return None;
                }
            } else {
                let l = lo[axis] / step;
                let h = hi[axis] / step;
                enter = enter.max(l.min(h));
                leave = leave.min(l.max(h));
            }
        }
        (enter <= leave).then(|| enter * self.delta.length())
    }

    pub(super) fn protected(&self, a: Address) -> bool {
        a.dist(self.eye) <= (GUARD + 3.).max(arrival_ring(self.low)) || self.entry(a).is_some()
    }

    pub(super) fn priority(&self, a: Address, fine: bool) -> f32 {
        let dist = a.dist(self.eye);
        if fine {
            if dist <= GUARD {
                return dist;
            }
            if let Some(entry) = self.entry(a) {
                return GUARD + entry;
            }
            if self.protected(a) {
                return 64. + dist;
            }
        }
        128. + self.score(a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn castle_exit_prepares_the_reef_despite_a_full_cache() {
        let p = vec3(158.425, 4.52, -178.922);
        let east = Address(13 * 32 + 20);
        let west = Address(13 * 32 + 16);
        let route = Route::new(p, Vec3::X * 10., false);
        assert!(!route.protected(east)); // Outside even a one-column lead.
        let p = p + Vec3::X * 10.;
        let route = Route::new(p, Vec3::X * 10., false);
        assert!(east.dist(p) > 2. * arrival_ring(false));
        assert!(route.protected(east));
        assert!(!route.protected(west));
        assert!(route.priority(east, true) < route.priority(west, true));
        assert!(!Route::new(p, Vec3::Y * 10., false).protected(east));
        assert!(!Route::new(p, Vec3::X * 10., true).protected(east));
        let back = Route::new(p, -Vec3::X * 10., false);
        assert!(!back.protected(east));
    }

    #[test]
    fn every_column_along_the_swim_guard_is_prefetched_in_both_directions() {
        for angle in 0..16 {
            let (x, z) = (angle as f32 * std::f32::consts::TAU / 16.).sin_cos();
            let velocity = vec3(x, 0., z) * 10.;
            let eye = vec3(-93., -4., 68.);
            let route = Route::new(eye, velocity, false);
            for k in 0..N {
                let a = Address(k);
                let needed = (0..=64).any(|s| a.dist(eye + velocity * (s as f32 * 0.1)) <= GUARD);
                assert!(!needed || route.protected(a), "{a:?} at angle {angle}");
            }
        }
    }
}
