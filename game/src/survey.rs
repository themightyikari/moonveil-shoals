//! Native QA uses the live camera poses, not a second scene renderer.
use crate::{
    app::Core,
    cove::{self, helm::Helm},
    gfx,
};
use glam::{vec3, Vec3};
use std::path::Path;
use std::sync::atomic::Ordering;
fn save(core: &mut Core, helm: &mut Helm, base: &Path, name: &str) -> Result<(), String> {
    let (w, h) = core.out_size();
    let pixels = cove::capture(core, helm);
    let cam = core.camera();
    eprintln!(
        "{name} eye={:.4} aim={:.4} fov_y={:.3} hour={:.2} glow={} time={:.4} size={w}x{h}",
        cam.pos,
        cam.target,
        cam.fov_y.to_degrees(),
        core.hour(),
        core.studio.glow,
        core.time,
    );
    if core.gpu.errors.load(Ordering::Relaxed) > 0 {
        return Err("GPU error in survey".into());
    }
    gfx::renderer::save_png(&base.join(format!("{name}.png")), w, h, &pixels)
}
pub fn run(base: &Path) -> Result<(), String> {
    std::fs::create_dir_all(base).map_err(|e| e.to_string())?;
    let court = std::env::var_os("COURT_FINAL").is_some();
    let width = std::env::var("COVE_WIDTH")
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(if court { 2560 } else { 1280 });
    let instance = gfx::new_instance();
    let gpu = gfx::Gpu::new(&instance, None, false)?;
    let opts = cove::options(true);
    let mut c = Core::new(
        gpu,
        wgpu::TextureFormat::Rgba8UnormSrgb,
        width,
        width * 9 / 16,
        &opts,
    );
    if court {
        // Let the same simulated population settle around the court for all
        // captures. No live process names or changing poses between pairs.
        c.dive.select_reef(true);
    }
    let forest = std::env::var_os("KELP_STUDY").is_some();
    if forest {
        c.dive.select_site(crate::scene::Reef::Kelp);
    }
    let abyss = std::env::var_os("ABYSS_STUDY").is_some();
    let ember = std::env::var_os("EMBER_STUDY").is_some();
    if abyss {
        c.dive.select_site(crate::scene::Reef::Abyss);
    } else if ember {
        c.dive.select_site(crate::scene::Reef::Ember);
    }
    let lagoon = std::env::var_os("LAGOON_STUDY").is_some();
    if lagoon {
        c.dive.select_site(crate::scene::Reef::Lagoon);
    }
    let pacific = std::env::var_os("PACIFIC_STUDY").is_some();
    if pacific {
        c.dive.select_site(crate::scene::Reef::Pacific);
    }
    c.warm_up(5.);
    let mut h = Helm::default();
    h.hidden = true;
    if abyss {
        c.dive.select_site(crate::scene::Reef::Abyss);
        c.studio.glow = true;
        for (name, hour) in [("home", 12.), ("dusk", 18.92), ("lights", 23.)] {
            c.set_hour(Some(hour));
            save(&mut c, &mut h, base, name)?;
        }
        c.set_hour(Some(13.));
        for (index, name) in ["channel", "clock", "tuft", "fall", "choir", "spires"]
            .iter()
            .enumerate()
        {
            c.dive.jump(index);
            save(&mut c, &mut h, base, name)?;
        }
        for (name, eye, aim) in [
            ("sand", vec3(-0.75, -3.56, -382.5), vec3(0., -5.4, -385.5)),
            (
                "skull",
                vec3(9.15, -2.27, -403.4),
                vec3(5.65, -4.41, -408.5),
            ),
            ("ribs", vec3(-0.28, -3.72, -404.), vec3(1.65, -4., -410.)),
            ("over", vec3(-8., 2.71, -404.1), vec3(-1., -4.25, -410.)),
            (
                "geode",
                vec3(7.67, -1.18, -394.15),
                vec3(9.46, -1.42, -396.15),
            ),
            (
                "dial",
                vec3(-3.57, -1.97, -385.75),
                vec3(-4.65, -2.38, -388.7),
            ),
            ("back", vec3(2.42, -0.6, -422.), vec3(0., -2.72, -410.)),
            ("gate-a", vec3(-12., -0.48, -340.), vec3(-12., -1.54, -357.)),
            ("gate-b", vec3(-12., -0.78, -353.3), vec3(-12., 0.08, -361.)),
            ("gate-c", vec3(-12., -0.51, -374.6), vec3(-4., -1.49, -386.)),
        ] {
            let p = c.dive.water.reachable(eye);
            let d = (aim - p).normalize();
            c.dive.inspect(p, d.x.atan2(-d.z), d.y.asin());
            save(&mut c, &mut h, base, name)?;
        }
        c.set_hour(Some(23.));
        if std::env::var_os("ABYSS_MOTION").is_some() {
            c.dive.jump(1);
            c.dive.hold();
            save(&mut c,&mut h,base,"tick")?;
            for _ in 0..360 { c.tick(1./30.); }
            save(&mut c,&mut h,base,"tock")?;
        }
        for (index, name) in [(4, "neon"), (3, "ivory")] {
            c.dive.select_site(crate::scene::Reef::Abyss);
            c.dive.jump(index);
            save(&mut c, &mut h, base, name)?;
        }
        return Ok(());
    }
    if ember {
        c.dive.select_site(crate::scene::Reef::Ember);
        c.studio.glow = true;
        for (name, hour) in [("home", 12.), ("dusk", 18.92), ("lights", 23.)] {
            c.set_hour(Some(hour));
            save(&mut c, &mut h, base, name)?;
        }
        c.set_hour(Some(13.));
        for (index, name) in ["channel", "lantern", "cinder", "sub", "fans", "vents"]
            .iter()
            .enumerate()
        {
            c.dive.jump(index);
            save(&mut c, &mut h, base, name)?;
        }
        for (name, eye, aim) in [
            (
                "sand",
                vec3(-0.87, -3.27, -299.65),
                vec3(-1.6, -5.23, -302.56),
            ),
            ("dome", vec3(7.6, -2., -322.15), vec3(2., -3.61, -327.51)),
            ("engine", vec3(-9., -2.21, -324.), vec3(-4.81, -3.51, -330.)),
            ("over", vec3(3.77, 4.32, -321.), vec3(0., -3.98, -329.)),
            ("lip", vec3(7.64, 1.25, -315.14), vec3(9.62, 0.11, -317.)),
            (
                "firebox",
                vec3(-3.2, -2.14, -305.3),
                vec3(-4.65, -2.54, -308.7),
            ),
            ("back", vec3(-3.26, 0.7, -341.), vec3(0., -2.03, -329.)),
            ("channel-a", vec3(0., -0.42, -266.), vec3(0., -2.1, -278.)),
            ("channel-b", vec3(0., -0.42, -281.), vec3(0., -2.1, -293.)),
            ("channel-c", vec3(0., -0.42, -296.), vec3(0., -2.1, -308.)),
        ] {
            let p = c.dive.water.reachable(eye);
            let d = (aim - p).normalize();
            c.dive.inspect(p, d.x.atan2(-d.z), d.y.asin());
            save(&mut c, &mut h, base, name)?;
        }
        c.set_hour(Some(23.));
        for (index, name) in [(4, "neon"), (3, "hull")] {
            c.dive.select_site(crate::scene::Reef::Ember);
            c.dive.jump(index);
            save(&mut c, &mut h, base, name)?;
        }
        return Ok(());
    }
    if lagoon {
        c.dive.select_site(crate::scene::Reef::Lagoon);
        c.studio.glow = true;
        for (name, hour) in [("home", 12.), ("dusk", 18.92), ("lights", 23.)] {
            c.set_hour(Some(hour));
            save(&mut c, &mut h, base, name)?;
        }
        c.set_hour(Some(13.));
        for (index, name) in ["channel", "chair", "poppy", "outrigger", "garden", "arch"]
            .iter()
            .enumerate()
        {
            c.dive.jump(index);
            save(&mut c, &mut h, base, name)?;
        }
        for (name, eye, aim) in [
            (
                "shells",
                vec3(-0.94, -2.99, -225.02),
                vec3(-1.34, -4.24, -226.6),
            ),
            ("sail", vec3(0.9, 0.8, -244.), vec3(0., 0.5, -249.3)),
            ("bows", vec3(8.5, 0.06, -243.6), vec3(6.1, -2.2, -247.6)),
            ("over", vec3(-6., 3.87, -239.), vec3(-0.7, -2.76, -248.6)),
            ("bank", vec3(2., 1.81, -264.6), vec3(-5.8, 0.25, -278.)),
            ("back", vec3(3., 0.6, -263.), vec3(0., -1.23, -250.)),
            ("channel-a", vec3(0., -0.36, -192.), vec3(0., -4.8, -204.)),
            ("channel-b", vec3(0., -0.36, -207.), vec3(0., -2.67, -220.)),
            ("channel-c", vec3(0., -0.36, -222.), vec3(0., -2.03, -234.)),
            ("cove", vec3(0., -0.46, -239.5), vec3(-3., -1.76, -229.)),
        ] {
            if name == "cove" {
                c.set_hour(Some(18.92));
            }
            let p = c.dive.water.reachable(eye);
            let d = (aim - p).normalize();
            c.dive.inspect(p, d.x.atan2(-d.z), d.y.asin());
            save(&mut c, &mut h, base, name)?;
        }
        c.set_hour(Some(23.));
        for (index, name) in [(4, "neon"), (3, "wing")] {
            c.dive.select_site(crate::scene::Reef::Lagoon);
            c.dive.jump(index);
            save(&mut c, &mut h, base, name)?;
        }
        return Ok(());
    }
    if pacific {
        c.dive.select_site(crate::scene::Reef::Pacific);
        c.studio.glow = true;
        for (name, hour) in [("home", 12.), ("lights", 23.), ("dusk", 18.92)] {
            c.set_hour(Some(hour));
            save(&mut c, &mut h, base, name)?;
        }
        c.set_hour(Some(13.));
        for (i, name) in ["channel", "buoy", "skipper", "plane", "clams", "drop"]
            .iter()
            .enumerate()
        {
            c.dive.jump(i);
            save(&mut c, &mut h, base, name)?;
        }
        for (name, eye, aim) in [
            (
                "sand",
                vec3(-0.68, -3.76, -153.55),
                vec3(-1.24, -5.3, -155.36),
            ),
            ("engine", vec3(-1., -1.8, -170.), vec3(1.7, -2.95, -175.6)),
            ("garden", vec3(-11.5, -1., -159.), vec3(-8.25, -1.45, -162.)),
            (
                "channel-a",
                vec3(-11.5, -0.48, -126.),
                vec3(-10.5, -1.7, -137.),
            ),
            (
                "channel-b",
                vec3(-11.5, -0.48, -139.),
                vec3(-10., -1.72, -149.),
            ),
            (
                "channel-c",
                vec3(-11.5, -0.48, -151.),
                vec3(-6., -1.7, -157.),
            ),
            ("cockpit", vec3(10., -1.45, -168.), vec3(3.9, -3.6, -175.)),
            (
                "dials",
                vec3(-2.52, -2.4, -158.43),
                vec3(-4.2, -3.15, -161.26),
            ),
            ("over", vec3(1., 4.45, -178.), vec3(1., -3., -179.5)),
            ("bank", vec3(5.16, -1.92, -158.62), vec3(8.78, -3., -161.9)),
        ] {
            let p = c.dive.water.reachable(eye);
            let d = (aim - p).normalize();
            c.dive.inspect(p, d.x.atan2(-d.z), d.y.asin());
            save(&mut c, &mut h, base, name)?;
        }
        c.set_hour(Some(23.));
        for (index, name) in [(4, "neon"), (3, "wing")] {
            c.dive.select_site(crate::scene::Reef::Pacific);
            c.dive.jump(index);
            save(&mut c, &mut h, base, name)?;
        }
        return Ok(());
    }
    if forest {
        c.dive.select_site(crate::scene::Reef::Kelp);
        c.studio.glow = true;
        for (name, hour) in [("home", 12.), ("lights", 23.), ("dusk", 18.92)] {
            c.set_hour(Some(hour));
            save(&mut c, &mut h, base, name)?;
        }
        c.set_hour(Some(13.));
        for (i, name) in ["run", "bell", "moss", "tug", "arch", "canopy"]
            .iter()
            .enumerate()
        {
            c.dive.jump(i);
            save(&mut c, &mut h, base, name)?;
        }
        for (name, eye, aim) in [
            ("stars", vec3(-3.9, -3.45, -96.6), vec3(-5., -5., -99.4)),
            ("vault", vec3(-0.7, 0.24, -119.9), vec3(-0.3, -1., -112.)),
            (
                "dial",
                vec3(-2.1, -2.45, -104.5),
                vec3(-4.28, -3.66, -107.35),
            ),
            (
                "channel-a",
                vec3(-11.5, -0.5, -73.),
                vec3(-11.5, -1.72, -83.),
            ),
            (
                "channel-b",
                vec3(-11.5, -0.5, -84.),
                vec3(-10., -1.72, -94.),
            ),
            ("channel-c", vec3(-11.5, -0.5, -94.), vec3(-8.5, -1., -102.)),
        ] {
            let p = c.dive.water.reachable(eye);
            let d = (aim - p).normalize();
            c.dive.inspect(p, d.x.atan2(-d.z), d.y.asin());
            save(&mut c, &mut h, base, name)?;
        }
        return Ok(());
    }
    if court {
        return court_final(&mut c, &mut h, base, opts.seed);
    }
    if std::env::var_os("COURT_PROOF").is_some() {
        for (name, eye, at) in [
            ("home", vec3(1., -0.86, -45.), vec3(0., -2.2, -55.)),
            ("face", vec3(1.7, -1.6, -51.3), vec3(-3., -1.7, -55.)),
            ("regent", vec3(5.8, -3.38, -49.3), vec3(4., -4.23, -53.)),
            ("galley", vec3(6., -1., -61.), vec3(4., -3.9, -72.)),
            ("gate", vec3(-11., -1.56, -53.), vec3(-11., -1.65, -61.)),
            ("disc", vec3(7.5, -1.5, -39.), vec3(6., -4., -44.)),
            ("far", vec3(14., 3., -48.), vec3(-1., -2., -58.)),
            ("back", vec3(-4., -0.68, -61.), vec3(-3., -2., -55.)),
            ("reverse", vec3(1., 1., -46.), vec3(9., -2., -29.)),
        ] {
            let axis = (at - eye).normalize();
            c.dive.inspect(eye, axis.x.atan2(-axis.z), axis.y.asin());
            save(&mut c, &mut h, base, name)?;
        }
        return Ok(());
    }
    if std::env::var_os("COVE_WRECK").is_some() {
        // Camera positions are in world space so different hulls can be compared.
        let eye = vec3(-4.45, 0.97, -10.51);
        let axis = (vec3(0.35, -1.44, -20.33) - eye).normalize();
        c.dive.inspect(eye, axis.x.atan2(-axis.z), axis.y.asin());
        save(&mut c, &mut h, base, "stop4")?;
        for (name, eye, aim) in [
            (
                "broadside",
                vec3(-2.9, -0.5, -10.3),
                vec3(-1.3, -1.63, -19.7),
            ),
            (
                "stern",
                vec3(-9.6, -1.2, -14.55),
                vec3(-5.83, -2.09, -19.25),
            ),
            (
                "windows",
                vec3(-6.32, -2.11, -15.57),
                vec3(-5.25, -1.94, -19.5),
            ),
            (
                "waterline",
                vec3(-2.32, -3.31, -13.05),
                vec3(-1.7, -2.68, -19.9),
            ),
            ("prow", vec3(3.65, -1.92, -14.75), vec3(3.91, -3.08, -20.)),
            (
                "reverse",
                vec3(-0.25, -0.88, -29.3),
                vec3(-1.65, -1.67, -20.),
            ),
            ("deck", vec3(-0.6, 2.5, -16.9), vec3(-2.5, -2.2, -19.95)),
            ("bows", vec3(4.46, -1.8, -24.9), vec3(0.17, -2.87, -20.6)),
            (
                "breach",
                vec3(-0.25, -3.83, -15.2),
                vec3(-0.89, -3.62, -19.75),
            ),
            ("mast", vec3(-4.05, 1.29, -14.98), vec3(-3.84, 0.51, -19.5)),
            (
                "look",
                vec3(-6.65, 0.02, -11.58),
                vec3(-1.23, -1.52, -19.92),
            ),
            (
                "transom",
                vec3(-10.2, -1.35, -18.52),
                vec3(-6.46, -1.8, -19.04),
            ),
        ] {
            let d = (aim - eye).normalize();
            c.dive.inspect(eye, d.x.atan2(-d.z), d.y.asin());
            save(&mut c, &mut h, base, name)?;
        }
        return Ok(());
    }
    save(&mut c, &mut h, base, "home")?;
    for i in 0..6 {
        c.dive.jump(i);
        save(&mut c, &mut h, base, &format!("stop{}", i + 1))?;
    }
    for (name, eye, yaw, pitch) in [
        ("back", vec3(0., 0., 11.), 180f32, -10f32),
        ("west", vec3(-5., 0., 7.), -90., -8.),
        ("east", vec3(6., 0., -5.), 90., -8.),
        ("above", vec3(0., -0.8, 0.), -20., 82.),
        ("below", vec3(0., 3.5, 1.), 0., -78.),
        ("arch", vec3(10., -1.35, -13.), 8., -4.),
        ("reverse", vec3(10., -1.3, -26.), 174., -5.),
        ("hull", vec3(-6., -1., -25.), 120., -20.),
        ("outer", vec3(-11., 0., -30.), -42., -8.),
        ("backcorner", vec3(12., -1., 15.), 139., -8.),
        ("ceiling", vec3(7., 4.1, -5.), -79., 12.),
        ("macro", vec3(-3.8, -3.25, 3.), -45., -23.),
        ("bottom", vec3(2., -4., -6.), 27., -2.),
        ("landing", vec3(2., 1., -7.), 180., -11.),
    ] {
        c.dive.inspect(eye, yaw.to_radians(), pitch.to_radians());
        save(&mut c, &mut h, base, name)?;
    }
    c.dive.home();
    h.hidden = false;
    for i in 0..3 {
        h.panel = i;
        save(&mut c, &mut h, base, &format!("ui{i}"))?;
    }
    Ok(())
}
/// One frozen instant with the native cameras, light transport and wildlife.
/// Each first frame uses the actual Places button. Subsequent views obey the
/// same water volume, including when a new rock moves a close-up camera.
fn court_final(c: &mut Core, h: &mut Helm, base: &Path, seed: u64) -> Result<(), String> {
    const MOON: f32 = 23.;
    const NOON: f32 = 12.;
    const SUNSET: f32 = 18.9;
    let mut still = |core: &mut Core, name: &str, hour: f32, glow: bool| {
        core.set_hour(Some(hour));
        core.studio.glow = glow;
        eprint!("COURT_FINAL scene_seed=7 demo_seed={seed} ");
        save(core, h, base, name)
    };
    let look = |core: &mut Core, (eye, aim): (Vec3, Vec3)| {
        let eye = core.dive.water.reachable(eye);
        let d = (aim - eye).normalize();
        core.dive.inspect(eye, d.x.atan2(-d.z), d.y.asin());
    };

    c.dive.select_reef(true);
    for (name, hour, glow) in [
        ("home", MOON, true),
        ("off", MOON, false),
        ("noon", NOON, true),
        ("sunset", SUNSET, true),
    ] {
        still(c, name, hour, glow)?;
    }

    let face = (vec3(0.35, -1.57, -52.68), vec3(-2.65, -1.78, -54.74));
    let sand = (vec3(-1.25, -3.94, -51.42), vec3(-3.2, -4.25, -53.64));
    let hull = (vec3(1.2, -4.1, -64.8), vec3(4.6, -4.8, -69.6));
    let views = [
        // The Threshold: back to Moon Arch, bronze inlay, chart from above.
        [
            (vec3(5., -0.61, -47.), vec3(9., -1.65, -29.)),
            (vec3(4.84, -2.77, -42.31), vec3(6., -4.55, -44.)),
            (vec3(6.4, 1.9, -42.94), vec3(6., -4.55, -44.)),
        ],
        // Marble Court: curls, close profile, opposite shoulder.
        [
            (vec3(-4., -0.68, -61.), vec3(-3., -2., -55.)),
            face,
            (vec3(-7.35, 2.45, -50.7), vec3(-3., -2., -55.)),
        ],
        // Regent’s Step: side view along the portico, claws, broken cap.
        [
            (vec3(0.8, -3.74, -52.), vec3(4., -4.18, -52.96)),
            (vec3(4.78, -4.02, -50.43), vec3(4.21, -4.5, -52.48)),
            (vec3(3.61, 1.38, -51.8), vec3(4., -4.12, -53.56)),
        ],
        // The Oar Bed: bronze eye on the bow, swept stern, open ribs.
        [
            (vec3(13.7, -1.92, -65.1), vec3(10.9, -3.02, -70.5)),
            (vec3(-8., -2.5, -70.7), vec3(-2., -3.2, -73.)),
            (vec3(1.83, 4.57, -63.3), vec3(4., -4.1, -72.)),
        ],
        // Jade Passage: return through arch, torn fan, crown and pavement.
        [
            (vec3(-10.36, -1.45, -69.63), vec3(-11., -1.16, -60.4)),
            (vec3(-11.83, -1.87, -53.58), vec3(-13.6, -2.19, -57.2)),
            (vec3(-5.3, 3.6, -55.3), vec3(-11.2, -1.4, -60.1)),
        ],
        // High Steps: reverse vista, low over the terrace, route home.
        [
            (vec3(-13.9, 3.67, -58.92), vec3(3.58, -2.26, -51.1)),
            (vec3(11.74, -2.15, -51.8), vec3(2.63, -3.33, -54.72)),
            (vec3(9.41, 3.86, -58.9), vec3(4.51, -2.65, -42.2)),
        ],
    ];
    for (i, extra) in views.into_iter().enumerate() {
        let place = i + 1;
        c.dive.select_reef(true);
        c.dive.jump(i);
        still(c, &format!("{place}-1"), MOON, true)?;
        for (angle, pose) in extra.into_iter().enumerate() {
            look(c, pose);
            still(c, &format!("{place}-{}", angle + 2), MOON, true)?;
        }
    }

    // The back of the rolled hull is hidden from the entire approach.
    look(c, (vec3(6., -2.25, -81.32), vec3(4., -4.3, -72.)));
    still(c, "keel", MOON, true)?;
    for (subject, pose) in [("face", face), ("sand", sand), ("hull", hull)] {
        look(c, pose);
        for (light, hour) in [("moon", MOON), ("noon", NOON), ("sunset", SUNSET)] {
            for (mode, glow) in [("on", true), ("off", false)] {
                still(c, &format!("{subject}-{light}-{mode}"), hour, glow)?;
            }
        }
    }
    Ok(())
}

mod court;
pub fn movie() -> Result<(), String> {
    use std::io::Write;
    let instance = gfx::new_instance();
    let gpu = gfx::Gpu::new(&instance, None, false)?;
    let film = std::env::var("COURT_FILM").unwrap_or_default();
    let (w, h) = if film.is_empty() || film == "orbit" {
        (1920, 1080)
    } else {
        (1280, 720)
    };
    let mut core = Core::new(
        gpu,
        wgpu::TextureFormat::Rgba8UnormSrgb,
        w,
        h,
        &cove::options(true),
    );
    core.warm_up(5.);
    let mut helm = Helm::default();
    helm.hidden = true;
    let mut tour = cove::tour::Tour::new();
    let mut stream = std::io::stdout().lock();
    let wreck = std::env::var_os("COVE_WRECK").is_some();
    let count = if !film.is_empty() {
        core.dive.select_reef(true);
        if film == "forest" {
            core.dive.select_site(crate::scene::Reef::Kelp);
        }
        if film == "shelf" {
            core.dive.select_site(crate::scene::Reef::Pacific);
        }
        if film == "abyss" {
            core.dive.select_site(crate::scene::Reef::Abyss);
        }
        if film == "ember" {
            core.dive.select_site(crate::scene::Reef::Ember);
        }
        if film == "lagoon" {
            core.dive.select_site(crate::scene::Reef::Lagoon);
        }
        core.set_hour(Some(
            if film == "forest"
                || film == "shelf"
                || film == "lagoon"
                || film == "ember"
                || film == "abyss"
            {
                13.
            } else if film == "straits"
                || film == "crossing"
                || film == "islands"
                || film == "voyage"
                || film == "descent"
            {
                18.8
            } else if film == "orbit" {
                12.
            } else {
                23.
            },
        ));
        court::length(&film)?
    } else if wreck {
        4 * PASS
    } else {
        30 * cove::tour::DURATION
    };
    for i in 0..count {
        if !film.is_empty() {
            court::frame(&film, i, &mut core.dive, &mut helm)?;
        } else if wreck {
            track(&mut core.dive, i)
        } else {
            tour.step(&mut core.dive, 1. / 30.);
        }
        core.tick(1. / 30.);
        let pixels = cove::capture(&mut core, &mut helm);
        if core.gpu.errors.load(Ordering::Relaxed) > 0 {
            return Err("GPU validation failed".into());
        }
        if i % 30 == 15 {
            eprintln!("t={:.1} eye={:?}", i as f32 / 30., core.camera().pos);
        }
        stream.write_all(&pixels).map_err(|e| e.to_string())?
    }
    Ok(())
}

// Four short tracking shots around the wreck using the free swim lens.
const PASS: usize = 120;
fn track(dive: &mut crate::dive::Dive, i: usize) {
    let t = (i % PASS) as f32 / (PASS - 1) as f32;
    let f = t * (0.68 + 0.32 * t * (3. - 2. * t));
    let (start, end, look_at, look_to) = match i / PASS {
        0 => (
            vec3(-4.88, -0.18, -10.17),
            vec3(-1.74, -1.43, -11.79),
            vec3(-1.9, -1.83, -20.2),
            vec3(-1.94, -2.16, -20.7),
        ),
        1 => (
            vec3(-8.61, -1.01, -14.62),
            vec3(-5.89, -1.28, -15.7),
            vec3(-5.83, -1.89, -19.67),
            vec3(-5.48, -2.26, -20.1),
        ),
        2 => (
            vec3(-3.15, -3.24, -13.86),
            vec3(1.74, -2.95, -15.6),
            vec3(-1.97, -2.7, -20.51),
            vec3(2.14, -3., -21.84),
        ),
        _ => (
            vec3(2.92, -0.15, -27.86),
            vec3(-1.48, 0.38, -30.95),
            vec3(-1.21, -2.34, -20.63),
            vec3(-1.74, -2.11, -20.24),
        ),
    };
    let eye = start.lerp(end, f);
    let aim = look_at.lerp(look_to, f);
    let dir = (aim - eye).normalize();
    dive.inspect(eye, dir.x.atan2(-dir.z), dir.y.asin());
}
#[test]
fn cove_wreck_camera_clears_the_reef() {
    let terrain = crate::scene::env::build(7);
    let mut d = crate::dive::Dive::new(&terrain);
    drop(terrain);
    let mut prev = Vec3::ZERO;
    for i in 0..4 * PASS {
        track(&mut d, i);
        let p = d.camera(16. / 9.).pos;
        if i % PASS != 0 {
            assert!(p.distance(prev) < 0.087, "frame {i} from {prev:?} to {p:?}");
        }
        prev = p;
    }
}
