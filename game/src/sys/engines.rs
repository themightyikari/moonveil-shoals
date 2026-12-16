//! Sample the Windows GPU Engine counter on the existing process worker.
//! A missing reading is distinct from an observed idle engine.
use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct Usage {
    pub total: Option<f32>,
    pub apps: HashMap<String, f32>,
}

impl Usage {
    pub fn app(&self, key: &str) -> Option<f32> {
        self.apps.get(key).copied()
    }

    pub fn demo(entries: &[super::ProcEntry]) -> Self {
        // Demo mode never mixes a user's real counters with fictional programs.
        let mut usage = Self::default();
        let mut total = 0.;
        for e in entries {
            let value = if e.key == super::RESIDENT {
                23. + e.cpu * 4.
            } else {
                (e.cpu * 0.55).min(14.)
            }
            .clamp(0., 100.);
            total += value;
            usage.apps.insert(e.key.clone(), value);
        }
        usage.total = Some(total.min(100.));
        usage
    }
}

#[derive(Default)]
pub(super) struct Engines {
    totals: HashMap<String, f32>,
    processes: HashMap<u32, Vec<(String, f32)>>,
}
impl Engines {
    fn add(&mut self, name: &str, value: f64) {
        if !value.is_finite() || value < 0. {
            return;
        }
        let Some((pid, engine)) = name.strip_prefix("pid_").and_then(|s| s.split_once('_')) else {
            return;
        };
        let Ok(pid) = pid.parse::<u32>() else { return };
        // Keep the adapter LUID and physical adapter index in the key.
        let Some((engine, _)) = engine.split_once("_engtype_") else {
            return;
        };
        let v = value.min(100.) as f32;
        *self.totals.entry(engine.into()).or_default() += v;
        self.processes
            .entry(pid)
            .or_default()
            .push((engine.into(), v));
    }
    pub fn total(&self) -> Option<f32> {
        self.totals
            .values()
            .copied()
            .reduce(f32::max)
            .map(|x| x.min(100.))
    }
    pub fn group(&self, pids: &[u32]) -> Option<f32> {
        // Combine an app's child processes on each engine before finding
        // its busiest one. Parallel engines must never be added together.
        let mut sums: HashMap<&str, f32> = HashMap::new();
        for pid in pids {
            if let Some(rows) = self.processes.get(pid) {
                for (engine, value) in rows {
                    *sums.entry(engine).or_default() += value;
                }
            }
        }
        sums.into_values().reduce(f32::max).map(|x| x.min(100.))
    }
}

#[cfg(windows)]
use windows_sys::Win32::System::Performance::*;
#[derive(Default)]
pub(super) struct Reader {
    #[cfg(windows)]
    query: isize,
    #[cfg(windows)]
    counter: isize,
    #[cfg(windows)]
    buffer: Vec<u64>,
    #[cfg(windows)]
    retry: u8,
}
#[cfg(windows)]
impl Drop for Reader {
    fn drop(&mut self) {
        if self.query != 0 {
            unsafe {
                PdhCloseQuery(self.query);
            }
        }
    }
}
impl Reader {
    #[cfg(not(windows))]
    pub fn read(&mut self) -> Engines {
        Engines::default()
    }

    #[cfg(windows)]
    pub fn read(&mut self) -> Engines {
        let mut out = Engines::default();
        if self.retry != 0 {
            self.retry -= 1;
            return out;
        }
        unsafe {
            if self.query == 0 {
                let path = windows_sys::core::w!("\\GPU Engine(*)\\Utilization Percentage");
                let mut q = 0;
                if PdhOpenQueryW(std::ptr::null(), 0, &mut q) != 0 {
                    self.retry = 20;
                    return out;
                }
                if PdhAddEnglishCounterW(q, path, 0, &mut self.counter) != 0 {
                    PdhCloseQuery(q);
                    self.retry = 20;
                    return out;
                }
                self.query = q;
                PdhCollectQueryData(q); // Rate counters require two observations.
                return out;
            }
            if PdhCollectQueryData(self.query) != 0 {
                PdhCloseQuery(self.query);
                self.query = 0;
                self.retry = 2;
                return out;
            }
            for _ in 0..2 {
                let (mut size, mut count) = (0, 0);
                let call = PdhGetFormattedCounterArrayW;
                if call(
                    self.counter,
                    PDH_FMT_DOUBLE,
                    &mut size,
                    &mut count,
                    std::ptr::null_mut(),
                ) != PDH_MORE_DATA
                    || size == 0
                    || size > 32 * 1024 * 1024
                {
                    break;
                }
                self.buffer.resize((size as usize).div_ceil(8), 0);
                let ptr = self
                    .buffer
                    .as_mut_ptr()
                    .cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
                let status = call(self.counter, PDH_FMT_DOUBLE, &mut size, &mut count, ptr);
                if status == PDH_MORE_DATA {
                    continue;
                }
                if status != 0
                    || count as usize
                        > self.buffer.len() * 8 / std::mem::size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>()
                {
                    break;
                }
                // PDH owns neither array nor strings. Both live in buffer until the next collection.
                let limit = self.buffer.as_ptr().add(self.buffer.len()) as usize;
                for item in std::slice::from_raw_parts(ptr, count as usize) {
                    let value = &item.FmtValue;
                    if value.CStatus > 1 {
                        continue;
                    }
                    let start = item.szName as usize;
                    if start < ptr as usize || start >= limit || start % 2 != 0 {
                        continue;
                    }
                    let name =
                        std::slice::from_raw_parts(item.szName, ((limit - start) / 2).min(512));
                    if let Some(n) = name.iter().position(|&c| c == 0) {
                        out.add(
                            &String::from_utf16_lossy(&name[..n]),
                            value.Anonymous.doubleValue,
                        );
                    }
                }
                break;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn combines_only_matching_engines_and_tracks_idle() {
        let mut e = Engines::default();
        for (pid, adapter, engine, v) in [
            (1, 1, 0, 20.),
            (2, 1, 0, 32.),
            (1, 1, 1, 48.),
            (2, 2, 0, 14.),
            (3, 1, 1, 31.),
            (4, 1, 2, 0.),
        ] {
            e.add(
                &format!("pid_{pid}_luid_{adapter}_phys_0_eng_{engine}_engtype_3D"),
                v,
            );
        }
        assert_eq!(e.total(), Some(79.));
        assert_eq!(e.group(&[1, 2]), Some(52.));
        assert_eq!(e.group(&[1]), Some(48.));
        assert_eq!(e.group(&[4]), Some(0.));
        assert_eq!(e.group(&[98]), None);
        e.add("pid_1_luid_1_phys_0_eng_0_engtype_3D", f64::NAN);
        assert_eq!(e.total(), Some(79.));
    }
}
