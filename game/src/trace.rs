//! Optional CPU-side submission timestamps. Never write a file on the frame path.
//! Set MOONVEIL_TRACE_FRAMES=1 with --exit-after and redirect stdout.
use crate::sys::vsync::{qpc, qpc_frequency};
use std::io::{self, Write};

#[derive(Default, Clone, Copy)]
pub struct Sample {
    pub due: i64,
    pub wake: i64,
    pub dispatch: i64,
    pub enter: i64,
    pub copy_done: i64,
    pub present: i64,
    pub submitted: i64,
    pub finished: i64,
    pub generated: bool,
    pub ready: bool,
    pub stride: u32,
    pub cpu_ms: f32,
    pub gpu_ms: f32,
    pub reef: u8,
    pub effects: u8,
}
pub struct Trace {
    pub sample: Sample,
    samples: Vec<Sample>,
}
impl Trace {
    pub fn new(seconds: Option<f32>) -> Option<Self> {
        let seconds = seconds?;
        if std::env::var_os("MOONVEIL_TRACE_FRAMES").as_deref() != Some(std::ffi::OsStr::new("1")) {
            return None;
        }
        let n = (seconds.clamp(1., 3600.) * 64.) as usize;
        Some(Self {
            sample: Sample::default(),
            samples: Vec::with_capacity(n),
        })
    }
    pub fn dispatch(&mut self, due: i64, wake: i64) {
        self.sample.due = due;
        self.sample.wake = wake;
        self.sample.dispatch = qpc();
    }
    pub fn end(&mut self) {
        let mut s = std::mem::take(&mut self.sample);
        if s.submitted != 0 && self.samples.len() < self.samples.capacity() {
            s.finished = qpc();
            self.samples.push(s);
        }
    }
    pub fn flush(&self) -> io::Result<()> {
        let mut out = io::BufWriter::new(io::stdout().lock());
        writeln!(out, "TRACE_HZ {}", qpc_frequency())?;
        writeln!(out,"TRACE_FIELDS due,wake,dispatch,enter,copy_done,present,submitted,finished,generated,ready,stride,cpu_ms,gpu_ms,reef,effects")?;
        for s in &self.samples {
            writeln!(
                out,
                "TRACE {},{},{},{},{},{},{},{},{},{},{},{:.4},{:.4},{},{}",
                s.due,
                s.wake,
                s.dispatch,
                s.enter,
                s.copy_done,
                s.present,
                s.submitted,
                s.finished,
                s.generated as u8,
                s.ready as u8,
                s.stride,
                s.cpu_ms,
                s.gpu_ms,
                s.reef,
                s.effects
            )?;
        }
        out.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn excludes_startup_and_does_not_reuse_a_tick() {
        let mut t = Trace {
            sample: Sample::default(),
            samples: Vec::with_capacity(2),
        };
        t.dispatch(60, 61);
        t.end();
        t.sample.submitted = 84;
        t.end();
        assert_eq!(t.samples.len(), 1);
        assert_eq!(t.samples[0].due, 0);
        assert_eq!(t.samples[0].submitted, 84);
    }
}
