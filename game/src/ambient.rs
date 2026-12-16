//! Optional stereo reef ambience. Only the dedicated worker owns WinMM.
//! Volume is applied to our samples, so neither a mixer setting nor the
//! output level of another application changes when the dock slider moves.
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

pub(crate) const STOP: u32 = u32::MAX;
pub(crate) const RATE: u32 = 32_000;
const FRAMES: usize = 960; // three 30 ms blocks queued at most

#[derive(Default)]
struct Control {
    volume: AtomicU32,
    failed: AtomicBool,
}

#[derive(Default)]
pub struct Ambient {
    control: Arc<Control>,
    worker: Option<JoinHandle<()>>,
    requested: u32,
}

// The mixer and device stay on one thread. Each application mode supplies
// its own source. A silent source can release its output device entirely.
pub(crate) trait Stereo: Send + 'static {
    fn render(&mut self, samples: &mut [i16], volume: u32);
    fn gain(&self) -> f32;
    fn silence(&mut self);
}

impl Ambient {
    pub fn set(&mut self, volume_percent: u32, paused: bool) {
        let volume = if paused { 0 } else { volume_percent.min(100) };
        self.set_source(volume, Sea::new);
    }

    pub(crate) fn set_source<T: Stereo>(&mut self, volume: u32, source: impl FnOnce() -> T) {
        let volume = volume.min(100);
        if volume == self.requested {
            return;
        }
        self.requested = volume;
        self.control.volume.store(volume, Ordering::Release);
        if let Some(worker) = &self.worker {
            worker.thread().unpark();
        } else if volume > 0 {
            let control = self.control.clone();
            let sea = source();
            self.worker = thread::Builder::new()
                .name("reef-audio".into())
                .spawn(move || play(control, sea))
                .ok();
            if self.worker.is_none() {
                self.control.failed.store(true, Ordering::Relaxed);
            }
        }
    }

    pub fn unavailable(&self) -> bool {
        self.requested > 0 && self.control.failed.load(Ordering::Relaxed)
    }
}

impl Drop for Ambient {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            self.control.volume.store(STOP, Ordering::Release);
            worker.thread().unpark();
            // Give a normal shutdown time to fade out. A stalled audio
            // driver must never hold the application open indefinitely.
            let limit = std::time::Instant::now() + Duration::from_millis(460);
            while !worker.is_finished() && std::time::Instant::now() < limit {
                thread::sleep(Duration::from_millis(5));
            }
        }
    }
}

fn play(control: Arc<Control>, mut sea: impl Stereo) {
    loop {
        match control.volume.load(Ordering::Acquire) {
            STOP => return,
            0 => thread::park(),
            _ => {
                let result = output::stream(&control, &mut sea);
                if result.is_err() {
                    control.failed.store(true, Ordering::Relaxed);
                    sea.silence();
                    let target = control.volume.load(Ordering::Acquire);
                    if target != STOP && target != 0 {
                        thread::park_timeout(Duration::from_secs(8));
                    }
                }
            }
        }
    }
}

// Two low-pass stages soften the current. Remove the subsonic component
// before adding the higher, more directional water detail.
#[derive(Default)]
struct Water {
    surface: f32,
    body: f32,
    bass: f32,
    dc: f32,
}

impl Water {
    fn next(&mut self, noise: f32) -> f32 {
        self.surface += (noise - self.surface) * 0.188;
        self.body += (self.surface - self.body) * 0.062;
        self.bass += (self.body - self.bass) * 0.024;
        self.dc += (self.bass - self.dc) * 0.0075;
        (self.bass - self.dc) * 0.88 + (self.body - self.bass) * 0.24 + (self.surface - self.body) * 0.025
    }
}

struct Sea {
    seed: u32,
    water: [Water; 3],
    tide: f32,
    gain: f32,
    next_bubble: usize,
    bubble: usize,
    pitch: f32,
    phase: f32,
    pan: f32,
    echo: Vec<f32>,
    head: usize,
}

impl Sea {
    fn new() -> Self {
        Self {
            seed: 0x1524fa36,
            water: Default::default(),
            tide: 0.,
            gain: 0.,
            next_bubble: RATE as usize * 3,
            bubble: 0,
            pitch: 0.,
            phase: 0.,
            pan: 0.,
            echo: vec![0.; RATE as usize * 143 / 1000],
            head: 0,
        }
    }

    fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 * (1. / 16_777_216.)
    }
}

impl Stereo for Sea {
    fn gain(&self) -> f32 {
        self.gain
    }

    fn silence(&mut self) {
        self.gain = 0.;
    }

    fn render(&mut self, samples: &mut [i16], volume: u32) {
        use std::f32::consts::TAU;
        let v = if volume == STOP { 0. } else { volume.min(100) as f32 * 0.01 };
        let target = v * (0.40 + 0.60 * v);
        let slew = 1. / (RATE as f32 * if target < self.gain { 0.23 } else { 0.80 });
        let frame_time = 1. / RATE as f32;
        for pair in samples.chunks_exact_mut(2) {
            self.gain += (target - self.gain).clamp(-slew, slew);
            let bed = 0.73 + 0.14 * self.tide.sin() + 0.085 * (self.tide * 3.).cos();
            self.tide += TAU * frame_time / 39.;
            if self.tide >= TAU {
                self.tide -= TAU;
            }
            let mut water = [0.; 3];
            for (i, value) in water.iter_mut().enumerate() {
                let n = self.random() * 2. - 1.;
                *value = self.water[i].next(n);
            }
            // Sparse bubble trains rise in pitch. Both attack and decay
            // reach zero, including at the boundary between audio blocks.
            if self.next_bubble == 0 {
                self.bubble = RATE as usize / 9;
                self.phase = 0.;
                self.pitch = TAU * (330. + self.random() * 570.) * frame_time;
                self.pan = self.random() * 0.76 + 0.12;
                let gap = if self.random() < 0.44 {
                    0.14 + self.random() * 0.33
                } else {
                    2.5 + self.random() * 8.
                };
                self.next_bubble = (gap * RATE as f32) as usize;
            }
            self.next_bubble -= 1;
            let mut chime = 0.;
            if self.bubble > 0 {
                let rem = self.bubble as f32 / (RATE / 9) as f32;
                self.phase += self.pitch * (1. + 0.36 * (1. - rem));
                chime = 0.056 * self.phase.sin() * rem * rem * ((1. - rem) * 15.).min(1.);
                self.bubble -= 1;
            }
            let reflection = self.echo[self.head];
            self.echo[self.head] = chime + reflection * 0.18;
            self.head = (self.head + 1) % self.echo.len();
            for (i, out) in pair.iter_mut().enumerate() {
                let weight = if i == 0 { self.pan } else { 1. - self.pan };
                let pressure = (0.82 * water[0] + 0.55 * water[i + 1]) * bed;
                let mix = pressure + chime * weight + 0.27 * reflection * (1. - weight);
                *out = (mix * self.gain * 26000.).round() as i16;
            }
        }
    }
}

mod output {
    use super::*;
    use std::{
        cell::UnsafeCell,
        mem::{self, size_of},
        ptr,
    };
    use windows_sys::Win32::{
        Foundation::{CloseHandle, HANDLE},
        Media::Audio::*,
        System::Threading::{CreateEventW, WaitForSingleObject},
    };

    const HEADER_SIZE: u32 = size_of::<WAVEHDR>() as u32;

    struct Block {
        header: Box<UnsafeCell<WAVEHDR>>,
        pcm: Box<[i16]>,
        prepared: bool,
    }

    impl Block {
        fn new() -> Self {
            // WinMM owns both pointers until the header is released. Their
            // allocations stay put even when a Block moves in its vector.
            let mut pcm = vec![0i16; 2 * FRAMES].into_boxed_slice();
            let mut header: WAVEHDR = unsafe { mem::zeroed() };
            header.lpData = pcm.as_mut_ptr().cast();
            header.dwBufferLength = mem::size_of_val(&*pcm) as u32;
            Self {
                header: Box::new(UnsafeCell::new(header)),
                pcm,
                prepared: false,
            }
        }
        fn reclaim(&mut self, device: HWAVEOUT) -> Result<bool, ()> {
            if !self.prepared {
                return Ok(true);
            }
            match unsafe { waveOutUnprepareHeader(device, self.header.get(), HEADER_SIZE) } {
                WAVERR_STILLPLAYING => Ok(false),
                0 => {
                    self.prepared = false;
                    Ok(true)
                }
                _ => Err(()),
            }
        }
        fn queue(&mut self, device: HWAVEOUT) -> Result<(), ()> {
            unsafe {
                (*self.header.get()).dwFlags = 0;
                if waveOutPrepareHeader(device, self.header.get(), HEADER_SIZE) != 0 {
                    return Err(());
                }
                self.prepared = true;
                if waveOutWrite(device, self.header.get(), HEADER_SIZE) != 0 {
                    return Err(());
                }
            }
            Ok(())
        }
    }

    pub(super) fn stream(control: &Control, sea: &mut impl Stereo) -> Result<(), ()> {
        let format = WAVEFORMATEX {
            wFormatTag: 1,
            nChannels: 2,
            nSamplesPerSec: RATE,
            nAvgBytesPerSec: RATE * 4,
            nBlockAlign: 4,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let event = unsafe { CreateEventW(ptr::null(), 0, 0, ptr::null()) };
        if event.is_null() {
            return Err(());
        }
        let mut device: HWAVEOUT = ptr::null_mut();
        if unsafe { waveOutOpen(&mut device, u32::MAX, &format, event as usize, 0, CALLBACK_EVENT) } != 0 {
            unsafe {
                CloseHandle(event);
            }
            return Err(());
        }
        let mut stream = Stream {
            device,
            event,
            blocks: (0..3).map(|_| Block::new()).collect(),
        };
        control.failed.store(false, Ordering::Relaxed);
        loop {
            let mut pending = false;
            for block in &mut stream.blocks {
                if !block.reclaim(device)? {
                    pending = true;
                    continue;
                }
                let volume = control.volume.load(Ordering::Acquire);
                if (volume == 0 || volume == STOP) && sea.gain() == 0. {
                    continue;
                }
                sea.render(&mut block.pcm, volume);
                block.queue(device)?;
                pending = true;
            }
            if !pending {
                return Ok(());
            }
            if unsafe { WaitForSingleObject(event, 650) } != 0 {
                return Err(());
            }
        }
    }

    struct Stream {
        device: HWAVEOUT,
        event: HANDLE,
        blocks: Vec<Block>,
    }

    impl Drop for Stream {
        fn drop(&mut self) {
            unsafe {
                if self.blocks.iter().any(|b| b.prepared) {
                    waveOutReset(self.device);
                }
                for mut block in self.blocks.drain(..) {
                    if !matches!(block.reclaim(self.device), Ok(true)) {
                        // A broken driver still has the pointer. Keep the
                        // allocation valid even in this failure path.
                        mem::forget(block);
                    }
                }
                if waveOutClose(self.device) == 0 {
                    CloseHandle(self.event);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mute_and_coverage_do_not_open_a_device() {
        let mut a = Ambient::default();
        a.set(0, false);
        a.set(75, true);
        assert!(a.worker.is_none() && !a.unavailable());
    }
    #[test]
    fn soundscape_is_stereo_continuous_and_fades_to_exact_silence() {
        let mut a = Sea::new();
        let mut pcm = vec![0; RATE as usize * 2 * 10];
        a.render(&mut pcm, 100);
        let mut b = Sea::new();
        let mut split = vec![0; pcm.len()];
        for block in split.chunks_mut(FRAMES * 2) {
            b.render(block, 100);
        }
        assert_eq!(pcm, split);
        assert!(pcm.chunks_exact(2).any(|p| p[0] != p[1]));
        assert!(pcm.iter().all(|&s| s.unsigned_abs() < 30_000));
        let rms = |data: &[i16]| (data.iter().map(|&s| (s as f64).powi(2)).sum::<f64>() / data.len() as f64).sqrt();
        assert!(rms(&pcm[10_000..]) > 400.);
        assert!(rms(&pcm[..2000]) < 0.1 * rms(&pcm[10_000..]));
        a.render(&mut pcm[..20_000], 0);
        assert!(pcm[16_000..20_000].iter().all(|&s| s == 0));
        a.render(&mut pcm[..20_000], 40);
        assert!(a.gain > 0. && a.gain < 0.4);
        a.render(&mut pcm[..20_000], STOP);
        assert_eq!(a.gain, 0.);
    }
}
