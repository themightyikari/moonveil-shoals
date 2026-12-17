use super::*;

// Pose inspection never consumes player resources or writes a save.
pub(in crate::island) fn stage(posts: &[Post], attack: usize, t: f32, face: Vec3) {
    let mut s = Band::default();
    s.sync(posts.to_vec());
    for e in &mut s.members {
        e.last = face - Y * walking::EYE;
        e.face(face - e.p, TAU);
        e.begin(attack % 3);
        let a = e.action();
        if t >= 2. {
            e.set(Recover, a.recovery)
        } else if t >= 1. {
            e.set(Swing, a.strike)
        }
        e.left = (1. - t.fract()) * e.duration;
    }
    BAND.set(s)
}

pub(in crate::island) fn review(c: Camera, posts: &[Post],id:u64) -> Result<(), String> {
    let backup = BAND.with(|s| s.take());
    let result = run(c, posts,id);
    BAND.set(backup);
    result
}
fn run(mut c: Camera, posts: &[Post],id:u64) -> Result<(), String> {
    let post = posts
        .iter()
        .filter(|p| p.id==id&&foragers::visible(c.eye, p.p + Y * CHEST[p.kind]))
        .min_by(|a, b| {
            a.p.distance_squared(c.eye)
                .total_cmp(&b.p.distance_squared(c.eye))
        })
        .ok_or("No exposed garrison post")?;
    let aim = post.p + Y * CHEST[post.kind];
    let eye=c.eye;
    c.look(eye, aim);
    c.eye=eye;
    c.motion.foot = true;
    c.float = false;
    stage(posts, 0, 0.62, c.eye);
    if tracked(post.id, c).is_none() {
        return Err("Guard could not be tracked".into());
    }
    let mut count = 0;
    while tracked(post.id, c).is_some() {
        if count >= if (8..=10).contains(&post.style){48}else{12} {
            return Err("Guard failed to drop".into());
        }
        if strike(c, Some(post.id), 2).is_none() {
            return Err(format!(
                "Guard outside blade reach at {:.2} m",
                c.eye.distance(aim)
            ));
        }
        count += 1;
        BAND.with_borrow_mut(|s| s.age(0.40));
    }
    let snapshot = save();
    load(&snapshot);
    BAND.with_borrow_mut(|s| s.sync(posts.to_vec()));
    if tracked(post.id, c).is_some() || take(c, false).is_none() || take(c, false).is_some() {
        return Err("Guard death or loot did not persist".into());
    }
    rest(600.);
    BAND.with_borrow_mut(|s| s.sync(posts.to_vec()));
    if tracked(post.id, c).is_none() {
        return Err("Guard failed to respawn".into());
    }
    eprintln!(
        "GARRISON PASS {} strikes={count} death, reload, loot, respawn",
        post.label()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(kind: usize) -> Post {
        Post {
            style:0,
            id: 0x39b1_0000_0000_2000 + kind as u64,
            kind,
            p: Vec3::ZERO,
            group: 12,
        }
    }

    #[test]
    fn every_roster_has_three_reachable_attacks_and_a_locked_aim_window() {
        for k in 0..8 {
            let mut e = Enemy::new(at(k));
            let mut seen = [false; 3];
            for n in 0..128 {
                e.turn = n;
                // A guarded humanoid may use its riposte only after defence.
                e.guard_lock = if n == 0 { 0. } else { 0.9 };
                for r in [1.2, 2.22, 3.1, 4.0, 7.] {
                    let i = e.choose_attack(r);
                    e.move_id = i;
                    let a = e.action();
                    if r < a.reach + a.travel * 0.79 - 0.13 {
                        seen[i] = true
                    }
                }
            }
            assert!(seen.iter().all(|&v| v), "{k} {seen:?}");
            let moves = combat::kit(k);
            for (i, a) in moves.iter().enumerate() {
                assert!(a.wind > 0.35 && a.recovery > 0.5 && a.strike > 0.25);
                assert!(a.damage > 0 && a.damage < 40);
                assert!(moves[..i].iter().all(|earlier| earlier.name != a.name));
                if !a.ranged() {
                    assert!(a.hits(Vec3::Z * 0.85, Vec3::Z));
                    assert!(!a.hits(Vec3::Z * (a.reach + 0.2), Vec3::Z));
                    assert!(!a.hits(Y * 1.6, Vec3::Z));
                }
            }
        }
    }
    #[test]
    fn vacant_posts_reopen_but_an_empty_region_never_unlocks_a_cache() {
        let old = BAND.with(|b| b.take());
        let posts = vec![at(0), at(1)];
        BAND.with_borrow_mut(|s| {
            for p in &posts {
                s.vacant.insert(p.id, 441.);
            }
            s.sync(posts.clone());
        });
        assert!(cleared(12));
        assert!(!cleared(13));
        assert_eq!(alive(12), 0);
        let snapshot = save();
        load(&snapshot);
        BAND.with_borrow_mut(|s| s.sync(posts.clone()));
        assert!(cleared(12));
        rest(600.);
        BAND.with_borrow_mut(|s| s.sync(posts));
        assert!(!cleared(12));
        assert_eq!(alive(12), 2);
        BAND.set(old);
    }

    #[test]
    fn no_chase_attack_when_the_target_is_out_of_sight() {
        let mut e = Enemy::new(at(0));
        e.set(Chase, 0.);
        e.yaw = 0.;
        e.last = Vec3::Z * 1.45;
        e.alert = 4.;
        assert!(e.opening().is_none());
        e.sees = true;
        assert_eq!(e.opening(), Some(0));
        e.last += Y * 2.;
        assert!(e.opening().is_none());
    }

    #[test]
    fn deflection_requires_a_frontal_light_melee_blow() {
        let mut c=Camera::new();
        let eye=Y*walking::EYE+Vec3::Z*1.3;
        c.look(eye,Y);c.eye=eye;
        for (kind,attack,ok) in [(0,0,true),(4,0,true),(3,0,false),(5,1,false)]{
            stage(&[at(kind)],attack,1.2,eye);
            BAND.with_borrow_mut(|b|b.source=Some(b.members[0].center()));
            assert_eq!(parry(c),ok);
            if ok {BAND.with_borrow(|b|assert_eq!(b.members[0].state,Flinch));}
        }
        stage(&[at(0)],0,1.2,eye);
        BAND.with_borrow_mut(|b|b.source=Some(b.members[0].center()));
        c.yaw+=std::f32::consts::PI;
        assert!(!parry(c));
        BAND.set(Default::default());
    }
    #[test]
    fn front_guard_can_riposte() {
        let mut e = Enemy::new(at(0));
        e.yaw = 0.;
        let mut c = Camera::new();
        c.eye = Y * walking::EYE + Vec3::Z * 1.6;
        e.set(Guard, 0.6);
        let _ = e.struck(c, 0, 0);
        assert_eq!(e.hp, HP[0] - 1);
        assert_eq!(e.state, Wind);
        assert_eq!(e.move_id, 2);
    }
}
