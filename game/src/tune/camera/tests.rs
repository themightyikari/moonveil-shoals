use super::*;
use std::fs;

#[test]
fn original_lens_is_exact_and_tripod_is_locked() {
    let director = Director::default();
    for t in [0., 0.12, 25., 1.8e6] {
        let cam = director.view(CameraSettings::default(), 1.72, t);
        assert_eq!(cam.view_proj, Camera::new(1.72, t).view_proj);
    }
    let tripod = CameraSettings::parse("3,140,-20,20");
    let a = director.view(tripod, 1.72, 0.);
    let b = director.view(tripod, 1.72, 1.8e6);
    assert_eq!(a.view_proj, b.view_proj);
    assert_ne!(a.view_proj, Camera::new(1.72, 0.).view_proj);
}

#[test]
fn path_switches_and_speed_changes_dont_jump() {
    let dir = Director::default();
    let mut c = CameraSettings::default();
    let mut last = dir.view(c, 1.77, 1000.);
    let mut excursion = 0f32;
    for frame in 1..1_200 {
        let clock = 1000. + frame as f64 / 60.;
        match frame {
            61 => c.mode = 1,
            300 => c.mode = 2,
            500 => c.pace = 175,
            580 => c.pace = 25,
            599 => c.pace = 125,
            700 => c.mode = 3,
            950 => c = CameraSettings::default(),
            _ => {}
        }
        let next = dir.view(c, 1.77, clock);
        assert_eq!(next.view_proj, dir.view(c, 1.77, clock).view_proj);
        assert!((last.pos - next.pos).length() < 0.16);
        assert!((last.target - next.target).length() < 0.10);
        excursion = excursion.max(next.pos.x.abs());
        last = next;
    }
    assert!(excursion > 2.);
    assert_eq!(
        last.view_proj,
        Camera::new(1.77, 1000. + 1199. / 60.).view_proj
    );
}

#[test]
fn composition_and_picking_agree_on_any_monitor() {
    for mode in 0..4 {
        let c = CameraSettings {
            mode,
            pan: 100,
            tilt: -100,
            zoom: 200,
            ..Default::default()
        };
        let dir = Director::default();
        for aspect in [0.43, 1., 1.777, 3.55] {
            for t in [2., 24., 89., 1.8e6] {
                let cam = dir.view(c, aspect, t);
                assert!(cam.view_proj.is_finite());
                assert!(cam.pos.z >= 13.);
                let (w, h) = (1080. * aspect, 1080.);
                let (point, _) = cam.project(cam.target, w, h).unwrap();
                assert!((point.x - w * 0.5).abs() < 0.005 && (point.y - h * 0.5).abs() < 0.005);
                let (eye, ray) = cam.ray(point.x, point.y, w, h);
                assert!(ray.dot((cam.target - eye).normalize()) > 0.99999);
            }
        }
    }
}

#[test]
fn framing_controls_and_photo_actions_have_separate_hits() {
    let mut dock = Dock::default();
    let mut p = Painter::new();
    dock.camera = CameraSettings::demo();
    dock.draw_camera(&mut p, [0., 0., 278., 420.], 1., None);
    for (i, &(r, id)) in dock.hits.iter().enumerate() {
        assert!((400..500).contains(&id));
        assert!(r[0] >= 0. && r[1] >= 72. && r[0] + r[2] <= 278. && r[1] + r[3] <= 412.);
        for &(b, _) in &dock.hits[i + 1..] {
            assert!(
                r[0] + r[2] <= b[0]
                    || r[1] + r[3] <= b[1]
                    || b[0] + b[2] <= r[0]
                    || b[1] + b[3] <= r[1]
            );
        }
    }
    dock.camera_press(415);
    dock.camera_press(406);
    dock.camera_press(412);
    assert!(dock.dirty && dock.camera.clean() && dock.camera.grid);
    let saved = dock.camera.save();
    assert_eq!(CameraSettings::parse(&saved), dock.camera);
    dock.camera_press(417);
    assert!(matches!(dock.action, Some(TrayCmd::Screenshot)));
    assert_eq!(saved, dock.camera.save());
    dock.camera_press(416);
    assert!(dock.camera.clean());
    assert_eq!(dock.camera.pan, 0);
    assert!(!dock.camera.grid);
}

#[test]
fn capture_extent_is_bounded_and_preserves_aspect() {
    let c = CameraSettings::parse("2,120,0,0,100,2");
    assert_eq!(c.photo_size((1280, 720)), (3840, 2160));
    assert_eq!(c.photo_size((720, 1280)), (2160, 3840));
    for (w, h) in [
        (1080, 1080),
        (3840, 1600),
        (1280, 720),
        (1080, 1920),
        (5760, 1080),
    ] {
        let (x, y) = c.photo_size((w, h));
        assert!(x.max(y) <= 3840 && x * y <= 3840 * 2160 + 3840);
        assert!((x as f32 * h as f32 - y as f32 * w as f32).abs() <= w.max(h) as f32);
    }
    assert_eq!(
        CameraSettings::parse("1,100,0,0,100,1").photo_size((1439, 899)),
        (1439, 899)
    );
    assert_eq!(
        CameraSettings::parse("9,abc,-300,500,0,4,9").save(),
        "3,100,-100,100,25,2,1"
    );
}

#[test]
fn rapid_photos_keep_existing_files_and_round_trip_png_pixels() {
    let key = format!(
        "moonveil-camera-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let dir = std::env::temp_dir().join(key);
    fs::create_dir(&dir).unwrap();
    let path = dir.join("capture.png");
    let rgba = [3, 11, 17, 255, 80, 90, 109, 255];
    fs::write(&path, b"existing photo").unwrap();
    let first = save_photo(&path, 2, 1, &rgba).unwrap();
    let next = save_photo(&path, 2, 1, &rgba).unwrap();
    assert_ne!(first, next);
    assert_eq!(fs::read(&path).unwrap(), b"existing photo");
    let mut reader = png::Decoder::new(fs::File::open(&next).unwrap())
        .read_info()
        .unwrap();
    let mut pixels = [0u8; 8];
    reader.next_frame(&mut pixels).unwrap();
    assert_eq!(pixels, rgba);
    drop(reader);
    assert!(save_photo(&path, 1, 2, &[]).is_err());
    for file in [path, first, next] {
        fs::remove_file(file).unwrap();
    }
    fs::remove_dir(dir).unwrap();
}
