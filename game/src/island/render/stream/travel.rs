//! A continuous sprint along the coast. Only the start uses ensure(). Each
//! frame includes real draws and GPU completion, including denied movement.
use super::*;
use std::time::Duration;

const START_X: f32 = 257.;
const SPEED: f32 = 10.;
const LEGS: usize = 3;

#[test]
fn compare_saturated_cache_at_thirty_updates_per_second() {
    // Rounded up from profile_travel_tiles for the pairs in columns 5..7
    // along z=-192, seed 693417. Two workers build each pair concurrently.
    // This is a deterministic stress model, independent of real GPU timing.
    // Allow two 4 MiB writes per update in the new path (half the byte cap).
    const FRAME_RATE: usize = 30;
    const BUILD_FRAMES: usize = 75; // 2.5 s, near the slowest warm worker.
    let velocity = Vec3::X * SPEED;
    let simulate = |legacy: bool| {
        let mut waits = [0usize; LEGS];
        let mut frame = 0usize;
        let mut transfer_end = 0;
        let mut requests = [None; LEGS];
        for step in 0..=(64 * LEGS * FRAME_RATE / SPEED as usize) {
            let x = START_X + step as f32 * SPEED / FRAME_RATE as f32;
            let eye = vec3(x, -1.5, -192.);
            let route = Route::new(eye, velocity, false);
            for (i, mib) in [486, 553, 518].into_iter().enumerate() {
                let a = Address(13 * 32 + 21 + i);
                // With no spare capacity the old scheduler only admitted
                // tiles within the arrival ring. Its urgent quota was 4 MiB.
                let admit = if legacy {
                    a.dist(eye) <= arrival_ring(false)
                } else {
                    route.protected(a)
                };
                if requests[i].is_none() && admit {
                    let quota = if legacy { TRANSFER } else { BURST / 2 };
                    transfer_end =
                        (frame + BUILD_FRAMES).max(transfer_end) + (mib * MIB).div_ceil(quota);
                    requests[i] = Some(transfer_end);
                }
                if a.dist(eye) <= GUARD {
                    let hold = requests[i].unwrap().saturating_sub(frame);
                    waits[i] += hold;
                    frame += hold;
                }
            }
            frame += 1;
        }
        waits
    };
    let old = simulate(true);
    let new = simulate(false);
    eprintln!("Model at {FRAME_RATE} Hz, held frames in travel order. Old {old:?}, new {new:?}");
    assert!(new[0] < old[0] && new[1..] == [0, 0]);
    assert!(old.iter().all(|&n| n > 0));
}

pub(super) fn coast() -> Result<Camera, String> {
    let mut cam = Camera::new();
    for z in [-192., -224., -160., -256., -128., -288.] {
        if (0..=64 * LEGS).all(|m| {
            let p = vec3(START_X + m as f32, -1.5, z);
            terrain::safe(p) && terrain::rock_top(p.x, p.z) < -5.
        }) {
            cam.look(vec3(START_X, -1.5, z), vec3(START_X + 20., -1.5, z));
            return Ok(cam);
        }
    }
    Err("No unobstructed three-column reef route".into())
}

impl Render {
    pub(super) fn travel_crossings(&mut self, out: &wgpu::Texture) -> Result<(), String> {
        let mut cam = coast()?;
        self.ensure(cam)?;
        self.history_reset();
        let view = gfx::view(out);
        let cmd = self.draw(cam, &view, false);
        self.gpu.queue.submit(Some(cmd.finish()));
        self.gpu.device.poll(wgpu::Maintain::Wait);
        self.check()?;
        eprintln!(
            "Reef travel seed {} from {:?} east at {SPEED} m/s. Each wait includes every frame held within one 64 m leg.",
            world::active().seed, cam.eye
        );
        let mut dt = 1. / 60.;
        let mut peak = 0;
        let mut count = 0;
        let mut longest = Duration::ZERO;
        let mut scheduler = Duration::ZERO;
        for leg in 1..=LEGS {
            let goal = START_X + 64. * leg as f32;
            let mut held = Duration::ZERO;
            let mut waits = 0;
            while cam.eye.x < goal - 0.01 {
                let started = Instant::now();
                let ready = self.advance(cam, Vec3::X * SPEED)?;
                scheduler = scheduler.max(started.elapsed());
                let stream = self.stream.as_ref().unwrap();
                peak = peak.max(stream.used);
                if !stream.ready(self.previous.eye, GUARD) || stream.peak > BURST {
                    return Err("Stream lost its safe view or exceeded the upload cap".into());
                }
                if ready {
                    let old = cam.eye;
                    cam.t += dt;
                    cam.swim(Vec3::X * (SPEED * dt).min(goal - old.x), &self.blocks);
                    if !world::can_swim(cam, &self.blocks)
                        || cam.eye.x <= old.x
                        || (cam.eye.z - old.z).abs() > 0.1
                    {
                        return Err(format!("Reef travel obstructed at {:?}", cam.eye));
                    }
                }
                let shown = if ready { cam } else { self.previous };
                let cmd = self.draw(shown, &view, false);
                let submission = self.gpu.queue.submit(Some(cmd.finish()));
                self.gpu
                    .device
                    .poll(wgpu::Maintain::WaitForSubmissionIndex(submission));
                self.check()?;
                let frame = started.elapsed();
                longest = longest.max(frame);
                dt = frame.as_secs_f32().min(0.1);
                if !ready {
                    held += frame;
                    waits += 1;
                    if held > Duration::from_secs(30) {
                        return Err(format!("Reef travel timed out at {:?}", cam.eye));
                    }
                }
                count += 1;
            }
            eprintln!(
                "Crossing {leg} x={:.0} z={:.1} wait_ms={:.3} held_frames={waits}",
                goal - 1.,
                cam.eye.z,
                held.as_secs_f64() * 1000.
            );
        }
        eprintln!(
            "Reef travel {count} frames, longest frame {longest:?}, longest stream update {scheduler:?}, peak live {} MiB",
            peak / MIB
        );
        Ok(())
    }
}
