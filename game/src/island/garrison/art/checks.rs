use super::*;
use crate::island::garrison::{stride::footfall, Enemy, Post};

fn roster() -> impl Iterator<Item = Enemy> {
    let styles = [0, 5, 4, 5, 7, 2, 7, 6, 6, 6, 5, 5, 0, 4, 4, 0, 0];
    (0..8)
        .map(|k| (k, 0))
        .chain(
            styles
                .into_iter()
                .enumerate()
                .map(|(i, k)| (k, (i + 1) as u8)),
        )
        .map(|(kind, style)| {
            Enemy::new(Post {
                style,
                kind,
                id: 19,
                group: 1,
                p: Vec3::ZERO,
            })
        })
}

fn mesh(c: Camera, a: Pose) -> Mesh {
    let mut m = Mesh::default();
    draw(&mut m, c, a);
    assert!(!m.idx.is_empty() && m.idx.len() % 3 == 0);
    assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
    assert!(m.vtx.iter().all(|v| Vec3::from(v.p).is_finite()
        && Vec3::from(v.n).is_normalized()
        && Vec3::from(v.col).is_finite()));
    m
}

fn changed(a: &Mesh, b: &Mesh) -> bool {
    a.vtx
        .iter()
        .zip(&b.vtx)
        .filter(|(a, b)| Vec3::from(a.p).distance_squared(Vec3::from(b.p)) > 0.018_f32.powi(2))
        .take(10)
        .count()
        == 10
}

#[test]
fn every_roster_skin_moves_at_all_levels_and_on_its_own_attack_clock() {
    let mut camera = Camera::new();
    for mut enemy in roster() {
        let who = enemy.post.label();
        for distance in [3., 11., 24.] {
            camera.eye = Z * distance;
            let rest = Pose {
                ground: None,
                age: 0.,
                gait: 0.,
                ..enemy.pose()
            };
            let idle = mesh(camera, rest);
            assert!(
                changed(&idle, &mesh(camera, Pose { age: 1.6, ..rest })),
                "{who} idle"
            );
            for direction in [X, -Z] {
                let walk = Pose {
                    speed: 2.3,
                    travel: direction,
                    ..rest
                };
                let first = mesh(camera, walk);
                let next = mesh(camera, Pose { gait: PI, ..walk });
                assert!(changed(&first, &next), "{who} gait at {distance}");
                if !rest.hovering() {
                    let low = first
                        .vtx
                        .iter()
                        .map(|v| v.p[1])
                        .fold(f32::INFINITY, f32::min);
                    assert!(
                        (-0.025..0.057).contains(&low),
                        "{who} at {distance} floor {low}"
                    );
                }
            }
            for attack in 0..3 {
                enemy.move_id = attack;
                let contact = enemy.action().step();
                let strike = Pose {
                    attack,
                    contact,
                    ..rest
                };
                let wind = mesh(camera, Pose { wind: 1., ..strike });
                let hit = mesh(
                    camera,
                    Pose {
                        swing: contact,
                        ..strike
                    },
                );
                let recovery = mesh(
                    camera,
                    Pose {
                        recovery: 0.62,
                        ..strike
                    },
                );
                assert!(
                    changed(&wind, &hit) && changed(&hit, &recovery),
                    "{who} move {attack} at {distance}"
                );
                let reset = mesh(
                    camera,
                    Pose {
                        recovery: 1.,
                        ..strike
                    },
                );
                assert!(
                    !changed(&idle, &reset),
                    "{who} did not settle after {attack}"
                );
            }
            let hit = Pose {
                impulse: vec3(0.6, 0., -0.8),
                hurt: 0.73,
                ..rest
            };
            assert!(changed(&idle, &mesh(camera, hit)), "{who} impact");
            let fallen = mesh(camera, Pose { dead: 0.71, ..hit });
            assert!(changed(&idle, &fallen), "{who} death");
        }
    }
}

#[test]
fn support_cancels_world_travel_and_blocked_windups_settle() {
    let mut enemy = roster().next().unwrap();
    enemy.yaw = 0.;
    let dt = 1. / 60.;
    for direction in [X, -Z, Z] {
        for _ in 0..60 {
            let previous = enemy.p;
            enemy.p += direction * dt;
            enemy.animate_stride(dt, previous, enemy.yaw);
        }
        assert!(enemy.travel.dot(direction) > 0.99);
        enemy.gait = 0.4;
        let position = |a: Pose| a.p + a.foot(X * 0.12, 0., 0.55, 0.1) * a.height();
        let support = position(enemy.pose());
        let last = enemy.p;
        enemy.p += direction * dt;
        enemy.animate_stride(dt, last, enemy.yaw);
        assert!(support.distance(position(enemy.pose())) < 0.001);
    }
    let phase = enemy.gait;
    enemy.begin(1);
    for _ in 0..30 {
        enemy.animate_stride(dt, enemy.p, enemy.yaw);
    }
    assert_eq!(enemy.gait, phase);
    assert_eq!(enemy.pose().stepping(), 0.);
    for t in 0..100 {
        let (_, a) = footfall(TAU * t as f32 / 100., 0.55);
        let (_, b) = footfall(TAU * t as f32 / 100. + PI, 0.55);
        assert!(a == 0. || b == 0.);
    }
}

#[test]
fn interrupted_attack_releases_the_current_pose_before_the_fall() {
    use crate::island::garrison::Mode::{Dead, Flinch, Swing};
    for mut enemy in roster() {
        enemy.set(Swing, 0.5);
        enemy.left = 0.5 * (1. - enemy.action().step());
        let contact = Rig::timed(&enemy.pose()).cast;
        for state in [Flinch, Dead] {
            enemy.set(state, 0.8);
            assert!(!enemy.in_attack());
            assert_eq!(Rig::timed(&enemy.pose()).cast, contact);
        }
        enemy.age += 0.09;
        assert!((0.49..0.51).contains(&Rig::timed(&enemy.pose()).cast));
        enemy.age += 0.10;
        assert_eq!(Rig::timed(&enemy.pose()).cast, 0.);
    }
}

#[test]
fn feet_meet_independent_heights_and_the_stomp_plants_at_contact() {
    let floor = |p: Vec3| p.x * 0.21;
    let base = Pose {
        kind: 6,
        ground: Some(floor),
        attack: 2,
        contact: 0.56,
        ..Pose::default()
    };
    let ankle = vec3(-0.231, 0., -0.032);
    let up = Rig::new(&Pose { wind: 1., ..base }).joint[12].at(ankle);
    let planted = Rig::new(&Pose {
        swing: base.contact,
        ..base
    })
    .joint[12]
        .at(ankle);
    assert!(up.y > planted.y + 0.13);
    assert!((planted.y - floor(planted)).abs() < 0.001);
}
