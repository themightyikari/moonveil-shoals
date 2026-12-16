//! Ekranın yenileme anlarına göre zamanlama.
//!
//! Saniyede 30 kare gibi bir sınır yalnızca zamanlayıcıyla tutulursa kareler ekranın yenileme
//! anlarına göre kayar: bazı kareler bir, bazıları üç yenileme boyunca ekranda kalır ve yavaş,
//! düzgün hareket (süzülen bir balina) takılıyormuş gibi görünür. Bunun yerine yenilemeler
//! sayılır: her kare tam olarak aynı sayıda yenileme boyunca gösterilir.

use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use windows_sys::Win32::Graphics::Dwm::{DwmFlush, DwmGetCompositionTimingInfo, DWM_TIMING_INFO};
use windows_sys::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};

/// Yüksek duyarlıklı sayaç.
pub fn qpc() -> i64 {
    let mut v = 0i64;
    unsafe { QueryPerformanceCounter(&mut v) };
    v
}

/// Sayacın bir saniyedeki adım sayısı.
pub fn qpc_frequency() -> i64 {
    let mut v = 0i64;
    unsafe { QueryPerformanceFrequency(&mut v) };
    v.max(1)
}

#[derive(Default)]
pub struct Timing {
    /// Bileştiricinin bildirdiği son yenileme anı (sayaç adımı).
    pub vblank: i64,
    /// İki yenileme arasındaki süre (sayaç adımı).
    pub period: i64,
    pub hz: f32,
    /// Diagnostics only. These counters can advance at different rates on
    /// virtual displays. Phase locking always uses the raw QPC clock.
    pub refresh: u64,
    pub dx_refresh: u32,
}

/// Masaüstü bileştiricisinin (DWM) zamanlaması; alınamazsa `None`.
pub fn timing() -> Option<Timing> {
    let mut info: DWM_TIMING_INFO = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<DWM_TIMING_INFO>() as u32;
    if unsafe { DwmGetCompositionTimingInfo(std::ptr::null_mut(), &mut info) } < 0 {
        return None;
    }
    // Yapı sıkıştırılmış olduğundan alanlar önce yerel değişkenlere kopyalanır.
    let (period, vblank, rate) = ({ info.qpcRefreshPeriod } as i64, { info.qpcVBlank } as i64, {
        info.rateRefresh
    });
    if period <= 0 {
        return None;
    }
    let hz = if rate.uiDenominator > 0 && rate.uiNumerator > 0 {
        rate.uiNumerator as f32 / rate.uiDenominator as f32
    } else {
        qpc_frequency() as f32 / period as f32
    };
    Some(Timing {
        vblank,
        period,
        hz,
        refresh: info.cRefresh,
        dx_refresh: info.cDXRefresh,
    })
}

/// Saniyedeki kare sınırı için kaç yenilemede bir kare çizileceği (60 Hz ekranda 30 kare → 2).
///
/// Sınır aşılmaz: 144 Hz ekranda 30 kare istenirse 5 yenilemede bir (28,8 kare) çizilir. Ekranın
/// hızı sınıra hiç uymuyorsa (60 Hz ekranda 45 kare) `None` döner ve zamanlayıcı kullanılır.
pub fn divisor(refresh_hz: f32, target_fps: f32) -> Option<u32> {
    if !(refresh_hz >= 20.0 && refresh_hz <= 1000.0) || !(target_fps >= 1.0) {
        return None;
    }
    // Sınırı %5'ten çok aşmayan en küçük bölen (59,94 Hz ekran 60 sayılsın diye pay bırakılır).
    let k = (refresh_hz / (target_fps * 1.05)).ceil().max(1.0);
    let actual = refresh_hz / k;
    if actual >= target_fps * 0.7 {
        Some(k as u32)
    } else {
        None
    }
}

struct Shared {
    /// Kaç yenilemede bir haber verileceği; 0 ise durur.
    step: AtomicU32,
    /// Haber verildi, henüz işlenmedi (üst üste yığılmasın).
    pending: AtomicBool,
    align: AtomicBool,
    /// Bileştirici bekletiyor mu? Ekran kapalıyken ya da oturum kilitliyken bekleme hemen döner.
    healthy: AtomicBool,
    quit: AtomicBool,
    /// Ekranın yenileme hızı (binde bir Hz); bilinmiyorsa 0.
    millihertz: AtomicU32,
}

/// Ekranın yenilemelerini sayıp her `step` yenilemede bir haber veren yardımcı iş parçacığı.
///
/// Bekleme (`DwmFlush`) olay döngüsünü tıkamasın diye ayrı iş parçacığında yapılır; döngü,
/// haber gelmezse kendi zamanlayıcısıyla devam eder.
pub struct Ticker {
    shared: Arc<Shared>,
    thread: std::thread::Thread,
    parked_probe: AtomicI64,
}

impl Ticker {
    pub fn spawn(wake: impl Fn(i64,i64) + Send + 'static) -> Option<Ticker> {
        let first = timing()?;
        let shared = Arc::new(Shared {
            step: AtomicU32::new(0),
            pending: AtomicBool::new(false),
            align: AtomicBool::new(false),
            healthy: AtomicBool::new(true),
            quit: AtomicBool::new(false),
            millihertz: AtomicU32::new((first.hz * 1000.0) as u32),
        });
        let inner = shared.clone();
        let handle = std::thread::Builder::new()
            .name("vsync".into())
            .spawn(move || run(&inner, wake))
            .ok()?;
        Some(Ticker {
            shared,
            thread: handle.thread().clone(),
            parked_probe: AtomicI64::new(qpc()),
        })
    }

    /// Kaç yenilemede bir haber verilsin? 0: durdur.
    pub fn align_output(&self, enabled: bool) {
        self.shared.align.store(enabled, Ordering::Relaxed);
    }

    pub fn set_step(&self, step: u32) {
        if self.shared.step.swap(step, Ordering::Relaxed) != step {
            self.thread.unpark();
        }
    }

    pub fn hz(&self) -> Option<f32> {
        // An active, timer-paced window can switch from a fractional rate
        // back to a supported divisor. The worker is parked in this case.
        // Paused and covered windows never request this rate.
        if self.shared.step.load(Ordering::Relaxed) == 0 {
            let now = qpc();
            if now - self.parked_probe.load(Ordering::Relaxed) >= qpc_frequency() {
                self.parked_probe.store(now, Ordering::Relaxed);
                if let Some(t) = timing() {
                    self.shared.millihertz.store((t.hz * 1000.) as u32, Ordering::Relaxed);
                }
            }
        }
        match self.shared.millihertz.load(Ordering::Relaxed) {
            0 => None,
            m => Some(m as f32 / 1000.0),
        }
    }

    pub fn healthy(&self) -> bool {
        self.shared.healthy.load(Ordering::Relaxed)
    }

    /// Haber alındı: bir sonraki haber yeniden gönderilebilir.
    pub fn ack(&self) {
        self.shared.pending.store(false, Ordering::Relaxed);
    }
}

impl Drop for Ticker {
    fn drop(&mut self) {
        self.shared.quit.store(true, Ordering::Relaxed);
        self.thread.unpark();
    }
}

// Track the DWM oscillator instead of inheriting every DwmFlush wake-up delay.
// DWM can report either side of the current refresh. Only its phase matters.
#[derive(Default)]
struct RefreshClock {
    deadline: i64,
    wake: i64,
    period: i64,
    step: u32,
}

impl RefreshClock {
    fn next(&mut self, info: &Timing, now: i64, hz: i64, step: u32) -> Option<i64> {
        let p = info.period;
        if p < hz / 1000 || p > hz / 20 || step == 0 || info.vblank <= 0 || (now - info.vblank).abs() > 2 * p {
            return None;
        }
        let span = p * i64::from(step);
        let phase = info.vblank + (hz * 3 / 1000).min(p / 4);
        let restart =
            self.deadline == 0 || self.step != step || (self.period - p).abs() > p / 250 || now > self.deadline + span * 2;
        let mut deadline = if restart {
            // Anchor once. Leave enough space after a mode change to avoid
            // submitting twice on the same refresh.
            let earliest = now.max(self.wake + span / 2);
            earliest + (phase - earliest).rem_euclid(p)
        } else {
            let expected = self.deadline + span;
            let error = (phase - expected + p / 2).rem_euclid(p) - p / 2;
            // Filter DWM timestamp noise and follow gradual refresh drift.
            expected + (error / 8).clamp(-p / 160, p / 160)
        };
        if deadline < now - span / 2 {
            // Drop elapsed deadlines. Never replay a backlog after a stall.
            deadline += ((now - deadline + span - 1) / span) * span;
        }
        self.deadline = deadline;
        self.step = step;
        self.period = p;
        // If the OS woke us late, recover phase over a few refreshes rather
        // than following one long interval with one very short interval.
        Some(if restart {
            deadline
        } else {
            deadline.max(self.wake + span * 94 / 100)
        })
    }
}

// High-resolution waits are local to this thread. No system timer change.
struct PhaseTimer {
    handle: windows_sys::Win32::Foundation::HANDLE,
    hz: i64,
    tail: i64,
}
impl PhaseTimer {
    fn new() -> Self {
        use windows_sys::Win32::System::Threading::*;
        let handle = unsafe {
            CreateWaitableTimerExW(
                std::ptr::null(),
                std::ptr::null(),
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ALL_ACCESS,
            )
        };
        let hz = qpc_frequency();
        Self {
            handle,
            hz,
            tail: hz / 2500,
        }
    }
    fn wait(&mut self, deadline: i64) -> bool {
        use windows_sys::Win32::System::Threading::*;
        if self.handle.is_null() {
            return false;
        }
        let delay = deadline - qpc();
        if delay <= 0 {
            return true;
        }
        let tail = self.tail;
        if delay > tail {
            let due = -((delay - tail) * 10_000_000 / self.hz).max(1);
            unsafe {
                if SetWaitableTimer(self.handle, &due, 0, None, std::ptr::null(), 0) == 0 {
                    return false;
                }
                let timeout = (delay * 1000 / self.hz + 4).clamp(4, 125) as u32;
                if WaitForSingleObject(self.handle, timeout) != 0 {
                    return false;
                }
            }
            // Learn the timer's local overshoot. Release the extra reserve
            // slowly. Only the active wallpaper interpolation clock uses this
            // reserve. The active wait stays below 0.90 ms per output.
            let overshoot = qpc() - (deadline - tail);
            let budget = (overshoot + self.hz / 8000).clamp(self.hz / 3500, self.hz * 9 / 10000);
            self.tail = if budget > tail { budget } else { tail - (tail - budget) / 40 };
        }
        while qpc() < deadline {
            std::hint::spin_loop();
        }
        true
    }
}
impl Drop for PhaseTimer {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                windows_sys::Win32::Foundation::CloseHandle(self.handle);
            }
        }
    }
}

fn run(shared: &Shared, wake: impl Fn(i64,i64)) {
    let mut timer = PhaseTimer::new();
    let mut clock = RefreshClock::default();
    let mut count = 0u32;
    // Önceki beklemenin dönüş anı (yalnızca art arda yapılan beklemeler için).
    let mut last: Option<Instant> = None;
    let mut hz_read: Option<Instant> = None;
    let (mut bad_run, mut good_run) = (0u32, 0u32);
    while !shared.quit.load(Ordering::Relaxed) {
        let step = shared.step.load(Ordering::Relaxed);
        if step == 0 {
            count = 0;
            last = None;
            clock = RefreshClock::default();
            std::thread::park();
            continue;
        }
        // Yenileme hızı saniyede bir yeniden okunur: ekran ayarı değişmiş olabilir.
        if hz_read.map(|t| t.elapsed() > Duration::from_secs(1)).unwrap_or(true) {
            hz_read = Some(Instant::now());
            if let Some(t) = timing() {
                shared.millihertz.store((t.hz * 1000.0) as u32, Ordering::Relaxed);
            }
        }
        let period = match shared.millihertz.load(Ordering::Relaxed) {
            0 => 1.0 / 60.0,
            m => 1000.0 / m as f32,
        };
        if shared.align.load(Ordering::Relaxed) && shared.healthy.load(Ordering::Relaxed) {
            let due = timing().and_then(|t| clock.next(&t, qpc(), timer.hz, step));
            if due.is_some_and(|d| timer.wait(d)) {
                clock.wake = qpc();
                count = 0;
                last = None;
                bad_run = 0;
                if !shared.quit.load(Ordering::Relaxed)
                    && shared.step.load(Ordering::Relaxed) == step
                    && !shared.pending.swap(true, Ordering::Relaxed)
                {
                    wake(due.unwrap_or(0),clock.wake);
                }
                continue;
            }
        }
        // Unavailable high resolution timer, stale clock, or conventional
        // presentation. Keep the original blocking DWM health check.
        clock = RefreshClock::default();
        let ok = unsafe { DwmFlush() } >= 0;
        let now = Instant::now();
        let gap = last.map(|t| now.duration_since(t).as_secs_f32());
        last = Some(now);
        let healthy = shared.healthy.load(Ordering::Relaxed);
        // Art arda iki bekleme arası bir yenilemeden çok kısaysa bileştirici bekletmiyor demektir.
        let bad = !ok || gap.map(|g| g < period * 0.3).unwrap_or(false);
        if bad {
            good_run = 0;
            bad_run += 1;
            if bad_run >= 3 || !healthy {
                shared.healthy.store(false, Ordering::Relaxed);
                // Boşa dönme: bir süre sonra yeniden yokla.
                last = None;
                std::thread::sleep(Duration::from_millis(250));
            }
            continue;
        }
        if gap.is_some() {
            bad_run = 0;
            good_run += 1;
        }
        if !healthy {
            if good_run >= 4 {
                shared.healthy.store(true, Ordering::Relaxed);
            }
            continue;
        }
        count += 1;
        if count >= step {
            count = 0;
            if shared.step.load(Ordering::Relaxed) == step && !shared.pending.swap(true, Ordering::Relaxed) {
                wake(0,0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_is_stable_across_quantized_vblank_and_late_wakes() {
        let (hz, p) = (10_000_000, 166_667);
        for step in [1, 2] {
            let span = p * i64::from(step);
            let mut clock = RefreshClock::default();
            let mut now = 10 * hz;
            let start = now + 30_000;
            for i in 0..300 {
                let edge = 10 * hz + i * span;
                let vblank = if i % 2 == 0 { edge + 110 } else { edge - p - 110 };
                let timing = Timing {
                    vblank,
                    period: p,
                    hz: 60.,
                    ..Timing::default()
                };
                let due = clock.next(&timing, now, hz, step).unwrap();
                if i > 0 {
                    assert!(due - clock.wake >= span * 94 / 100);
                }
                if !(70..82).contains(&i) {
                    assert!((due - start - i * span).abs() < 200);
                }
                clock.wake = due + if i == 70 { 60_000 } else { 0 };
                now = clock.wake;
            }
            let stale = Timing {
                vblank: now - 4 * p,
                period: p,
                hz: 60.,
                ..Timing::default()
            };
            assert!(clock.next(&stale, now, hz, step).is_none());
            now += span * 17;
            let new = Timing {
                vblank: now + p,
                period: p,
                hz: 60.,
                ..Timing::default()
            };
            let due = clock.next(&new, now, hz, step).unwrap();
            assert!((now..=now + p).contains(&due));
        }
    }

    #[test]
    #[ignore = "timing diagnostic on an active desktop"]
    fn profile_aligned_ticker() {
        let (tx, rx) = std::sync::mpsc::channel();
        let Some(ticker) = Ticker::spawn(move |_,_| {
            let _ = tx.send(qpc());
        }) else {
            return;
        };
        let step = divisor(ticker.hz().unwrap(), 60.).unwrap_or(1);
        ticker.align_output(true);
        ticker.set_step(step);
        let mut times = Vec::new();
        for index in 0..601 {
            let now = rx.recv_timeout(Duration::from_secs(1)).unwrap();
            ticker.ack();
            times.push(now);
            if index % 300 == 0 {
                if let Some(t) = timing() {
                    eprintln!(
                        "At {index} ticker qpc={now} DWM refresh={} dx_refresh={} vblank={} period={}",
                        t.refresh, t.dx_refresh, t.vblank, t.period
                    );
                }
            }
        }
        ticker.set_step(0);
        let scale = 1e3 / qpc_frequency() as f64;
        let mut gaps: Vec<_> = times.windows(2).map(|x| (x[1] - x[0]) as f64 * scale).collect();
        gaps.sort_by(f64::total_cmp);
        eprintln!(
            "600 aligned ticker intervals, ms min {:.3} median {:.3} P99 {:.3} max {:.3}",
            gaps[0], gaps[300], gaps[594], gaps[599]
        );
        std::thread::sleep(Duration::from_millis(70));
        ticker.ack();
        assert!(rx.recv_timeout(Duration::from_millis(100)).is_err());
    }

    #[test]
    fn querying_an_active_timer_loop_recovers_the_display_rate_while_parked() {
        let Some(ticker) = Ticker::spawn(|_,_| {}) else { return };
        let Some(display) = timing() else { return };
        ticker.shared.millihertz.store(0, Ordering::Relaxed);
        ticker.parked_probe.store(qpc() - 2 * qpc_frequency(), Ordering::Relaxed);
        assert!((ticker.hz().unwrap() - display.hz).abs() < 0.002);
        assert_eq!(ticker.shared.step.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn frame_caps_lock_to_a_whole_number_of_refreshes() {
        assert_eq!(divisor(60.0, 30.0), Some(2));
        assert_eq!(divisor(59.94, 30.0), Some(2));
        assert_eq!(divisor(59.94, 60.0), Some(1));
        assert_eq!(divisor(60.0, 60.0), Some(1));
        assert_eq!(divisor(120.0, 30.0), Some(4));
        assert_eq!(divisor(60.0, 20.0), Some(3));
        // Sınır aşılmaz: tam bölmeyen hızlarda bir alttaki tam bölüme inilir.
        assert_eq!(divisor(144.0, 30.0), Some(5)); // 28,8 kare
        assert_eq!(divisor(165.0, 30.0), Some(6)); // 27,5 kare
        assert_eq!(divisor(75.0, 30.0), Some(3)); // 25 kare
        assert_eq!(divisor(50.0, 30.0), Some(2)); // 25 kare
                                                  // Ekran hızı sınıra hiç uymuyorsa zamanlayıcıya dönülür.
        assert_eq!(divisor(60.0, 45.0), None);
        assert_eq!(divisor(60.0, 50.0), None);
        assert_eq!(divisor(0.0, 30.0), None);
        assert_eq!(divisor(f32::NAN, 30.0), None);
        assert_eq!(divisor(60.0, 0.0), None);
    }

    #[test]
    fn compositor_timing_is_plausible() {
        // Oturumda bir ekran varsa yenileme hızı 20-1000 Hz arasında olmalı.
        if let Some(t) = timing() {
            assert!(t.hz > 20.0 && t.hz < 1000.0, "yenileme hızı {}", t.hz);
            assert!(t.period > 0);
            let seconds = t.period as f64 / qpc_frequency() as f64;
            assert!(
                (seconds - 1.0 / t.hz as f64).abs() < 0.002,
                "süre {seconds} sn, hız {} Hz",
                t.hz
            );
        }
    }

    #[test]
    fn ticker_reports_every_nth_refresh() {
        // Bileştirici yoksa (ekransız oturum) sınanacak bir şey de yoktur.
        let hits = Arc::new(AtomicU32::new(0));
        let seen = hits.clone();
        let Some(ticker) = Ticker::spawn(move |_,_| {
            seen.fetch_add(1, Ordering::Relaxed);
        }) else {
            return;
        };
        let Some(hz) = ticker.hz() else { return };
        ticker.set_step(2);
        let started = Instant::now();
        // Haberler işlendikçe onaylanır; yoksa yenisi gönderilmez.
        while started.elapsed() < Duration::from_millis(1500) {
            ticker.ack();
            std::thread::sleep(Duration::from_millis(2));
        }
        let got = hits.load(Ordering::Relaxed) as f32;
        if !ticker.healthy() {
            return;
        }
        let expected = hz / 2.0 * 1.5;
        assert!(
            got > expected * 0.8 && got < expected * 1.2,
            "{got} haber geldi, beklenen yaklaşık {expected}"
        );
        // Durdurulunca haber gelmez.
        ticker.set_step(0);
        std::thread::sleep(Duration::from_millis(100));
        ticker.ack();
        let before = hits.load(Ordering::Relaxed);
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(hits.load(Ordering::Relaxed), before);
    }
}
