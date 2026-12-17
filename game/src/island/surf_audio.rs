//! The camera publishes a single acoustic snapshot. The audio worker reads
//! it once per PCM block and smooths its changes at the sample rate.
use crate::ambient::{Ambient, Stereo, RATE, STOP};
use std::f32::consts::TAU;
use std::sync::{
    atomic::{AtomicU32, Ordering},
    Arc,
};

// The ship and buoy signals are independent of contact/combat events.
// Drain the latest helm update per PCM block so suspended games go quiet.
static BELL: AtomicU32 = AtomicU32::new(0);
static WAKE: AtomicU32 = AtomicU32::new(0);
pub(super) fn bell() {
    BELL.store(1, Ordering::Release);
}
pub(super) fn wake(speed: f32, paddle: f32) {
    let speed = (speed.abs() * 3000.).min(65535.) as u32;
    let paddle = (paddle.clamp(0., 1.) * 65535.) as u32;
    WAKE.store(speed | (paddle << 16), Ordering::Release);
}

#[derive(Default)]
pub(super) struct Surf {
    output: Ambient,
    levels: Arc<AtomicU32>,
    thunder: Arc<AtomicU32>,
    event: Arc<AtomicU32>,
}

impl Surf {
    pub(super) fn update(
        &mut self,
        enabled: bool,
        immersion: f32,
        rain: f32,
        depth: f32,
        thunder: f32,
    ) {
        if !enabled {
            self.stop();
            return;
        }
        self.publish(immersion, rain, depth, thunder);
        self.output.set_source(100, || {
            let mut source = Coast::new(self.levels.clone(), self.thunder.clone());
            source.event = self.event.clone();
            source
        });
    }
    // Publishing is independent of whether an audio device is open. A
    // disabled frame must never briefly publish a live thunder envelope.
    fn publish(&self, immersion: f32, rain: f32, depth: f32, thunder: f32) {
        self.thunder
            .store((thunder.clamp(0., 1.) * 65535.) as u32, Ordering::Release);
        self.levels
            .store(Conditions::pack(immersion, rain, depth), Ordering::Release);
    }
    pub(super) fn strike(&self, event: u32) {
        self.event.store(event, Ordering::Release);
    }
    pub(super) fn stop(&mut self) {
        BELL.store(0, Ordering::Release);
        WAKE.store(0, Ordering::Release);
        self.event.store(0, Ordering::Release);
        self.thunder.store(0, Ordering::Release);
        self.output.set(0, true);
    }
    pub(super) fn unavailable(&self) -> bool {
        self.output.unavailable()
    }
}

#[derive(Clone, Copy, Debug)]
struct Conditions {
    wet: f32,
    rain: f32,
    depth: f32,
}
impl Conditions {
    fn pack(wet: f32, rain: f32, depth: f32) -> u32 {
        let scaled = |x: f32, q: f32, limit: f32| (x.clamp(0., limit) * q).round() as u32;
        scaled(wet, 1023., 1.)
            | (scaled(rain, 1023., 1.) << 10)
            | (scaled(depth, 32., 127.96) << 20)
    }
    fn read(data: &AtomicU32) -> Self {
        let k = data.load(Ordering::Acquire);
        Self {
            wet: (k & 1023) as f32 / 1023.,
            rain: ((k >> 10) & 1023) as f32 / 1023.,
            depth: (k >> 20) as f32 / 32.,
        }
    }
    fn approach(&mut self, b: Self) {
        self.wet += (b.wet - self.wet) * 0.00092;
        self.rain += (b.rain - self.rain) * 0.00015;
        self.depth += (b.depth - self.depth) * 0.00027;
    }
}

// Three overlapping bands of noise. Underwater filtering is applied to
// the same breaking wave that is audible on the other side of the surface.
#[derive(Default)]
struct Foam {
    wash: f32,
    body: f32,
    swell: f32,
    pressure: f32,
    dc: f32,
    drop: f32,
}
impl Foam {
    fn sample(
        &mut self,
        n: f32,
        grain: f32,
        c: Conditions,
        breaker: f32,
        gust: f32,
        impulse: f32,
    ) -> f32 {
        self.wash += (n - self.wash) * 0.283;
        self.body += (self.wash - self.body) * 0.074;
        self.swell += (self.body - self.swell) * 0.021;
        self.pressure += (self.swell - self.pressure) * 0.012;
        self.dc += (self.pressure - self.dc) * 0.0039;
        self.drop *= 0.978;
        if grain > 0.9984 {
            self.drop = 0.42 + 0.58 * n.abs();
        }
        let sea = (self.body - self.pressure) * (0.26 + 0.61 * breaker + 0.21 * c.rain);
        let wind = (self.wash - self.body) * (0.072 + 0.16 * gust + 0.105 * breaker);
        let shower =
            c.rain * ((n - self.wash) * 0.083 + (self.wash - self.body) * self.drop * 0.91);
        let air = sea + wind + shower;
        let near = 1. / (1. + c.depth * 0.084);
        let bed = (self.pressure - self.dc) * (1.12 + 0.47 * breaker);
        let under = bed
            + (self.swell - self.pressure) * (0.43 + 0.39 * breaker)
            + near * (0.16 * sea + 0.06 * shower);
        let splash = impulse * (self.wash - self.swell) * (0.67 - 0.45 * c.wet);
        air * (1. - c.wet) + under * c.wet + splash
    }
}

struct Coast {
    bell_left: u32,
    pressure: (u32, u32),
    wake: f32,
    stroke: f32,
    levels: Arc<AtomicU32>,
    mix: Conditions,
    thunder: Arc<AtomicU32>,
    low: f32,
    echo: f32,
    rumble: f32,
    diving: bool,
    seed: u32,
    gain: f32,
    phase: f32,
    surge: f32,
    event: Arc<AtomicU32>,
    cue: &'static [u8],
    call_left: u32,
    parry_left: u32,
    impact:(u32,u32),
    roost_left: u32,
    ray: bool,
    foam: [Foam; 3],
    ping_left: u32,
    ping_phase: f32,
    ping_rate: f32,
    pan: f32,
    gap: u32,
}

impl Coast {
    fn new(levels: Arc<AtomicU32>, thunder: Arc<AtomicU32>) -> Self {
        let mix = Conditions::read(&levels);
        Self {
            bell_left: 0,
            pressure: (0,0),
            wake: 0.,
            stroke: 0.,
            levels,
            mix,
            thunder,
            low: 0.,
            echo: 0.,
            rumble: 0.,
            diving: mix.wet > 0.5,
            seed: 0x9ceae5c3,
            gain: 0.,
            phase: 0.,
            surge: 1.,
            foam: Default::default(),
            event: Default::default(),
            cue: &[],
            call_left: 0,
            parry_left: 0,
            impact:(0,0),
            roost_left: 0,
            ray: false,
            ping_left: 0,
            ping_phase: 0.,
            ping_rate: 0.,
            pan: 0.,
            gap: RATE * 2,
        }
    }
    fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / 16_777_216.
    }
    fn bubble(&mut self) -> f32 {
        const COUNT: u32 = RATE / 12;
        if self.gap == 0 {
            self.ping_left = COUNT;
            self.ping_phase = 0.;
            self.ping_rate = (245. + self.random() * 662.) * TAU / RATE as f32;
            self.pan = 0.19 + self.random() * 0.62;
            let gap = if self.surge < 0.61 || self.random() < 0.26 {
                0.098 + self.random() * 0.13
            } else {
                2.3 + self.random() * 6.1
            };
            self.gap = (gap * RATE as f32) as u32;
        }
        self.gap -= 1;
        if self.ping_left == 0 {
            return 0.;
        }
        let age = 1. - self.ping_left as f32 / COUNT as f32;
        self.ping_phase += self.ping_rate * (1. + age * 0.41);
        self.ping_left -= 1;
        let tone = self.ping_phase.sin() * (1. - age).powi(3) * (age * 14.).min(1.);
        tone * self.mix.wet * if self.surge < 0.61 { 0.139 } else { 0.061 }
    }
}
impl Stereo for Coast {
    fn gain(&self) -> f32 {
        self.gain
    }
    fn silence(&mut self) {
        self.gain = 0.
    }
    fn render(&mut self, samples: &mut [i16], volume: u32) {
        let target = Conditions::read(&self.levels);
        let storm = self.thunder.load(Ordering::Acquire) as f32 / 65535.;
        let level = if volume == STOP {
            0.
        } else {
            volume.min(100) as f32 * 0.01
        };
        if self.gain == 0. {
            self.mix = target;
            self.low = 0.;
            self.echo = 0.;
            self.rumble = 0.;
            self.diving = target.wet >= 0.5;
            self.surge = 1.;
        }
        let dt = 1. / RATE as f32;
        // Only the latest interaction is eligible after a busy frame.
        // No filesystem or audio device work runs on the input thread.
        let action = self.event.swap(0, Ordering::AcqRel);
        if BELL.swap(0, Ordering::AcqRel) != 0 {
            self.bell_left = RATE * 2;
        }
        let boat = WAKE.swap(0, Ordering::AcqRel);
        let speed = (boat & 65535) as f32 / 36500.;
        let stroke = (boat >> 16) as f32 / 65535.;
        if (18..=21).contains(&action) { self.pressure=(action,RATE); } else if (14..=17).contains(&action){self.impact=(action,RATE/2)}else if action == 10 {
            self.call_left = RATE * 3 / 4;
        } else if action == 11 {
            self.parry_left = RATE / 3;
        } else if action == 12 || action == 13 {
            self.roost_left = RATE / 2;
            self.ray = action == 13;
        } else if action != 0 {
            self.cue = match action {
                1 => include_bytes!("../../assets/shore-sfx/wood_hit_02.pcm"),
                2 => include_bytes!("../../assets/shore-sfx/wood_hit_06.pcm"),
                3 => include_bytes!("../../assets/shore-sfx/wood_hit_08.pcm"),
                4 => include_bytes!("../../assets/shore-sfx/wood_falling_03.pcm"),
                5 => include_bytes!("../../assets/shore-sfx/mud02.pcm"),
                6 => include_bytes!("../../assets/shore-sfx/gravel.pcm"),
                7 => include_bytes!("../../assets/shore-sfx/wood_hammer_02.pcm"),
                8 => include_bytes!("../../assets/shore-sfx/wood_breaking_02.pcm"),
                _ => include_bytes!("../../assets/shore-sfx/wood_cracking_02.pcm"),
            };
        }
        for stereo in samples.chunks_exact_mut(2) {
            // Two falling grunts and a separate counter chime keep combat cues
            // audible even when a contact sample is still playing.
            let mut cue = 0.;
            if self.impact.1>0{
                let (kind,left)=self.impact;
                let t=0.5-left as f32/RATE as f32;
                let (fund,decay,gain)=match kind {14=>(128.,23.,0.36),15=>(92.,16.,0.47),16=>(68.,10.,0.56),_=>(166.,36.,0.15)};
                let wave=t*std::f32::consts::TAU;
                let body=(wave*fund*(0.71+1.6*(-40.*t).exp())).sin();
                let snap=(wave*1537.+4.*(wave*461.).sin()).sin()*(-87.*t).exp();
                cue+=gain*(t*560.).min(1.)*(body*(-decay*t).exp()+0.32*snap);
                self.impact.1-=1;
            }
            if self.pressure.1 > 0 {
                let (kind,left)=self.pressure;
                let time=1.-left as f32/RATE as f32;
                // Brass catch, leaking valve, seated valve and final resonance.
                let tap=|t:f32| if t<=0.{0.}else{
                    let w=TAU*t;
                    0.173*(t*720.).min(1.)*(-33.*t).exp()*((w*868.).sin()+0.42*(w*1594.).sin())
                };
                cue+=tap(time);
                if kind==18 { cue+=tap(time-0.216); }
                if kind==19 { cue+=0.51*tap(time-0.064)+0.38*tap(time-0.146); }
                let t=(time-if kind==18{0.43}else{0.07}).max(0.);
                let f=match kind {18=>76.,19=>113.,20=>267.,_=>174.};
                cue+=0.24*(t*40.).min(1.)*(-t*6.5).exp()*(TAU*(f*t+0.23*(t*11.).sin())).sin();
                self.pressure.1-=1;
            }
            if self.bell_left > 0 {
                let t = 2. - self.bell_left as f32 / RATE as f32;
                let clapper = TAU * 518. * t;
                cue += (t * 320.).min(1.)
                    * (-3.35 * t).exp()
                    * 0.27
                    * (clapper.sin()
                        + (1.005 * clapper).sin() * 0.43
                        + (2.71 * clapper).sin() * 0.37
                        + (4.19 * clapper).sin() * 0.17);
                self.bell_left -= 1;
            }
            self.wake += (speed - self.wake) * if speed > self.wake { 0.0019 } else { 0.00012 };
            self.stroke += (stroke - self.stroke) * 0.00073;
            if self.call_left > 0 {
                let t = 0.75 - self.call_left as f32 / RATE as f32;
                let local = if t < 0.37 { t } else { t - 0.37 };
                let phase =
                    TAU * (131. * local - 84. * local * local + 0.026 * (TAU * 24. * local).sin());
                let env = (local * 38.).min(1.) * (1. - local / 0.32).max(0.).powi(2);
                cue += env
                    * (phase.sin() + 0.51 * (phase * 2.).sin() + 0.3 * (phase * 4.).sin())
                    * 0.47;
                self.call_left -= 1;
            }
            if self.parry_left > 0 {
                let t = 1. / 3. - self.parry_left as f32 / RATE as f32;
                cue += 0.22
                    * (t * 400.).min(1.)
                    * (-14. * t).exp()
                    * ((TAU * 1050. * t).sin() + 0.43 * (TAU * 1660. * t).sin());
                self.parry_left -= 1;
            }
            if self.roost_left > 0 {
                // Dry roosts chirp three times. Flooded chambers get a lower
                // doubled whistle. Both envelopes end before the lunge.
                let t = 0.5 - self.roost_left as f32 / RATE as f32;
                let spacing = if self.ray { 0.25 } else { 1. / 6. };
                let local = (t % spacing) / spacing;
                let phase = if self.ray {
                    TAU * spacing * (243. * local + 101. * local * local)
                } else {
                    TAU * spacing * (2170. * local - 865. * local * local)
                };
                let envelope = (local * 14.).min(1.) * (1. - local).powi(3);
                cue += envelope
                    * (phase.sin() + 0.32 * (2.03 * phase).sin())
                    * if self.ray { 0.46 } else { 0.26 };
                self.roost_left -= 1;
            }
            let contact = if let [lo, hi, rest @ ..] = self.cue {
                self.cue = rest;
                i16::from_le_bytes([*lo, *hi]) as f32 / 32768.
            } else {
                0.
            };
            self.gain += (level - self.gain).clamp(-dt / 0.15, dt / 0.51);
            self.mix.approach(target);
            // Ignore tiny reversals while the eye rides the meniscus.
            if (self.diving && self.mix.wet < 0.29) || (!self.diving && self.mix.wet > 0.71) {
                self.diving = !self.diving;
                self.surge = 0.;
                if self.diving {
                    self.gap = RATE / 33;
                }
            }
            self.surge = (self.surge + dt).min(1.);
            let splash = (1. - self.surge).powi(4) * (self.surge * 30.).min(1.);
            self.phase += dt * TAU / 56.;
            if self.phase >= TAU {
                self.phase -= TAU;
            }
            let surge = self.phase * 10. + 0.84 * (self.phase * 3.).sin();
            let gust = self.mix.rain * (0.73 + 0.24 * (self.phase * 7.).sin());
            let mut sound = [0.; 3];
            for (j, bus) in sound.iter_mut().enumerate() {
                let noise = self.random() * 2. - 1.;
                let grains = self.random();
                let wave = 0.51 + 0.46 * (surge + [0., -0.34, 0.56][j]).cos();
                *bus = self.foam[j].sample(noise, grains, self.mix, wave, gust, splash);
            }
            let ping = self.bubble();
            // A distant low rumble from the same pressure field as the swell.
            // The simulation supplies its delayed envelope, so an occlusion
            // or long pause never accumulates deferred thunder events.
            self.rumble += (storm - self.rumble) * 0.00057;
            self.low += (self.foam[0].swell - self.low) * 0.014;
            self.echo += (self.low - self.echo) * 0.004;
            let thunder =
                self.rumble * (self.low - self.echo) * 3.45 / (1. + 0.034 * self.mix.depth);
            for (i, pcm) in stereo.iter_mut().enumerate() {
                let near = if i == 0 { self.pan } else { 1. - self.pan };
                let wash = &self.foam[i + 1];
                let bow = self.wake
                    * (0.55 + 0.16 * (surge * 6.).sin() + self.stroke * 0.97)
                    * (wash.body + 0.32 * wash.wash - 1.32 * wash.swell);
                let v = 0.77 * sound[0]
                    + 0.55 * sound[i + 1]
                    + near * ping
                    + thunder
                    + contact
                    + cue
                    + bow;
                let a = v * self.gain * 0.33;
                *pcm = (a / (1. + a.abs()) * 32767.).round() as i16;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn synth(wet: f32, rain: f32, depth: f32) -> Coast {
        Coast::new(
            Arc::new(AtomicU32::new(Conditions::pack(wet, rain, depth))),
            Default::default(),
        )
    }
    #[test]
    fn thunder_envelope_is_bounded_and_closes_cleanly() {
        let mut clear = synth(0., 1., 0.);
        let mut storm = synth(0., 1., 0.);
        storm.thunder.store(65535, Ordering::Release);
        let mut a = vec![0; 2 * RATE as usize];
        let mut b = a.clone();
        clear.render(&mut a, 100);
        storm.render(&mut b, 100);
        assert!(a != b && b.iter().all(|n| n.unsigned_abs() < 25_000));
        storm.render(&mut b, STOP);
        assert!(b[b.len() - 500..].iter().all(|&n| n == 0));
    }
    #[test]
    fn thunder_fades_on_pause_and_cover_without_carrying_into_a_clear_restart() {
        // Same deterministic wave noise on both sides isolates the thunder
        // contribution in real 30 ms stereo blocks. No playback worker.
        let mut ctl = Surf::default();
        ctl.publish(0., 0.82, 0., 0.);
        let mut scene = Coast::new(ctl.levels.clone(), ctl.thunder.clone());
        let mut reference = synth(0., 0.82, 0.);
        let mut a = [0i16; 1920];
        let mut b = a;
        for covered in [false, true] {
            for i in 0..20 {
                scene.render(&mut a, 100);
                reference.render(&mut b, 100);
                assert_eq!(a, b, "Unexpected thunder after restart at block {i}");
                if i == 0 {
                    assert!(scene.gain() > 0. && scene.gain() < 0.06);
                }
            }
            assert_eq!(scene.gain(), 1.);
            ctl.publish(0., 0.82, 0., 1.);
            for _ in 0..12 {
                scene.render(&mut a, 100);
                reference.render(&mut b, 100);
            }
            assert!(scene.rumble > 0.99 && a != b);
            if covered {
                ctl.stop();
            } else {
                ctl.update(false, 0., 0.82, 0., 1.);
            }
            assert_eq!(ctl.thunder.load(Ordering::Acquire), 0);
            for _ in 0..6 {
                scene.render(&mut a, 0);
                reference.render(&mut b, 0);
            }
            assert_eq!(scene.gain(), 0.);
            assert!(a.iter().all(|&sample| sample == 0));
            ctl.publish(0., 0.82, 0., 0.);
        }
        // A world saved mid-storm resumes through the ordinary attack.
        ctl.publish(0., 0.82, 0., 0.8);
        scene.render(&mut a, 100);
        assert!(scene.gain() < 0.06 && scene.rumble > 0.);
        assert!(a.iter().any(|&sample| sample != 0));
    }
    #[test]
    fn a_deep_dive_attenuates_the_delayed_thunder() {
        let delta = |depth| {
            let mut sea = synth(1., 0.82, depth);
            let mut thunder = synth(1., 0.82, depth);
            thunder.thunder.store(65535, Ordering::Release);
            let mut a = vec![0; 2 * RATE as usize];
            let mut b = a.clone();
            sea.render(&mut a, 100);
            thunder.render(&mut b, 100);
            let power: f64 = a
                .iter()
                .zip(&b)
                .map(|(&a, &b)| (a as f64 - b as f64).powi(2))
                .sum();
            (power / a.len() as f64).sqrt()
        };
        let shallow = delta(0.);
        let deep = delta(90.);
        eprintln!(
            "Thunder alone, stereo RMS in PCM units: {shallow:.1} near surface, {deep:.1} at 90 m"
        );
        assert!(shallow > 100. && deep > 0. && deep < 0.30 * shallow);
    }
    fn energy(data: &[i16]) -> f64 {
        let mut power = 0.;
        for pair in data.windows(3).step_by(2) {
            power += ((pair[2] as f64) - (pair[0] as f64)).powi(2);
        }
        (power / data.len() as f64).sqrt()
    }
    #[test]
    fn cave_calls_are_distinct_and_end_before_contact() {
        let render = |event| {
            let mut audio = synth(0., 0., 0.);
            let mut samples = vec![0; RATE as usize * 2];
            audio.event.store(event, Ordering::Release);
            audio.render(&mut samples, 100);
            samples
        };
        let quiet = render(0);
        let bat = render(12);
        let ray = render(13);
        for call in [&bat, &ray] {
            assert!(call.iter().zip(&quiet).any(|(&a, &b)| a.abs_diff(b) > 200));
            assert_eq!(&call[RATE as usize..], &quiet[RATE as usize..]);
        }
        assert_ne!(bat, ray);
    }
    #[test]
    fn opt_in_and_no_device_on_mute() {
        let mut controller = Surf::default();
        controller.update(false, 1., 1., 10., 0.);
        controller.stop();
        assert!(!controller.unavailable());
        let k = Conditions::read(&AtomicU32::new(Conditions::pack(
            f32::NAN,
            2.,
            f32::INFINITY,
        )));
        assert!(k.wet == 0. && k.rain == 1. && k.depth > 127. && k.depth < 128.);
    }
    #[test]
    fn air_rain_and_depth_are_audibly_distinct_without_clipping() {
        let mut pcm = vec![0; RATE as usize * 6];
        let mut band = |wet, rain, depth| {
            synth(wet, rain, depth).render(&mut pcm, 100);
            assert!(pcm.chunks_exact(2).any(|p| p[0] != p[1]));
            assert!(pcm.iter().all(|s| s.unsigned_abs() < 24_000));
            energy(&pcm[RATE as usize * 2..])
        };
        let clear = band(0., 0., 0.);
        let rain = band(0., 1., 0.);
        let half = band(0.5, 1., 0.);
        let dive = band(1., 1., 34.);
        assert!(
            rain > clear * 1.3 && rain > half && half > dive * 2. && dive > 0.,
            "{clear} {rain} {half} {dive}"
        );
    }
    #[test]
    fn crossing_is_block_invariant_and_shutdown_fades_to_silence() {
        let mut a = synth(0., 0.4, 0.);
        let mut b = synth(0., 0.4, 0.);
        let mut whole = vec![0; RATE as usize * 2];
        let mut split = whole.clone();
        for (wet, d) in [(0., 0.), (1., 4.), (1., 32.), (0., 0.)] {
            for s in [&a, &b] {
                s.levels
                    .store(Conditions::pack(wet, 0.73, d), Ordering::Release);
            }
            a.render(&mut whole, 100);
            for part in split.chunks_mut(610) {
                b.render(part, 100);
            }
            assert_eq!(whole, split);
            assert_eq!(a.diving, wet > 0.5);
        }
        a.render(&mut whole, STOP);
        assert!(whole[RATE as usize..].iter().all(|&v| v == 0));
    }
}
