//! One startup, several concurrent jobs. Only completed work moves the bar.
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Instant;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Step {
    Display,
    Models,
    Reefs,
    Routes,
    Sand,
    Shoals,
    Terrain,
    Water,
    Light,
    Giants,
    Fish,
    Upload,
    Geometry,
    Life,
    Frame,
}

// Weights are a share of the work, not a timer. Pick the first unfinished
// job as the status even when the jobs finish in a different order.
const TASKS: &[(Step, u32, &str)] = &[
    (Step::Display, 4, "Opening the aquarium"),
    (Step::Models, 8, "Painting the fish"),
    (Step::Giants, 5, "Welcoming the giants"),
    (Step::Reefs, 14, "Growing seven reefs"),
    (Step::Routes, 6, "Mapping the swim routes"),
    (Step::Sand, 6, "Shaping the seabed"),
    (Step::Shoals, 5, "Finding room for the schools"),
    (Step::Water, 6, "Drawing the waves"),
    (Step::Light, 6, "Bending the light"),
    (Step::Fish, 7, "Bringing the fish to life"),
    (Step::Terrain, 14, "Lighting the reefs"),
    (Step::Upload, 7, "Sending the reefs to the GPU"),
    (Step::Geometry, 4, "Tracing the reef contours"),
    (Step::Life, 3, "Preparing the first shoal"),
    (Step::Frame, 5, "Drawing the first view"),
];

static DONE: AtomicU32 = AtomicU32::new(0);
static CANCEL: AtomicBool = AtomicBool::new(false);
static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

pub(crate) fn complete(step: Step) {
    DONE.fetch_or(1 << (step as u32), Ordering::Relaxed);
    if std::env::var_os("COVE_PROFILE").is_some() {
        eprintln!(
            "Load {step:?} {:.3}s",
            START.get_or_init(Instant::now).elapsed().as_secs_f64()
        );
    }
}

fn status(mask: u32) -> (f32, &'static str) {
    let mut percent = 0;
    let mut next = None;
    for &(step, weight, label) in TASKS {
        if mask & (1 << (step as u32)) != 0 {
            percent += weight;
        } else if next.is_none() {
            next = Some(if crate::island::requested() {
                match step {
                    Step::Display => "Starting Moonveil Shoals",
                    Step::Models => "Building the islands and temple sites",
                    Step::Giants => "Mapping the coastline",
                    Step::Reefs => "Growing forests and meadows",
                    Step::Routes => "Carving flooded passages",
                    Step::Terrain => "Lighting the cliffs",
                    Step::Upload => "Sending the island to the GPU",
                    _ => label,
                }
            } else { label });
        }
    }
    (
        percent as f32 / 100.0,
        next.unwrap_or("Welcome to Moonveil"),
    )
}

use super::loading_art::{Art, HEIGHT, WIDTH};
use std::ptr::{null, null_mut};
use std::thread::JoinHandle;
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::WindowsAndMessaging::*,
};

static STOP: AtomicBool = AtomicBool::new(false);
static REQUEST: AtomicU32 = AtomicU32::new(0);
pub(crate) const DESKTOP_CLASS: &str = "MoonveilCoveWallpaperLoading";
const INTENT: u32 = WM_APP + 2;

pub(crate) struct Splash(Option<JoinHandle<()>>);

impl Splash {
    pub fn start(wallpaper: bool, diagnostic: bool) -> Self {
        if diagnostic && !std::env::args().any(|a| a == "--show-loading") {
            return Self(None);
        }
        let _ = START.set(Instant::now());
        let thread = std::thread::Builder::new()
            .name("Cove loading screen".into())
            .spawn(move || unsafe { show(wallpaper) });
        Self(thread.ok())
    }

    pub fn ready(&self) {
        complete(Step::Frame);
    }
}

impl Drop for Splash {
    fn drop(&mut self) {
        if let Some(thread) = self.0.take() {
            STOP.store(true, Ordering::Release);
            let _ = thread.join();
        }
    }
}

pub(crate) fn cancelled() -> bool {
    CANCEL.load(Ordering::Acquire)
}

pub(super) fn checkpoint() -> Result<(), String> {
    if cancelled() {
        Err("Launch cancelled".into())
    } else {
        Ok(())
    }
}

pub(super) fn intent() -> u32 {
    REQUEST.load(Ordering::Acquire)
}

fn over_close(x: i32, y: i32, w: i32, h: i32) -> bool {
    w > 0 && h > 0 && (x * WIDTH / w - 678).abs() <= 20 && (y * HEIGHT / h - 40).abs() <= 20
}

unsafe extern "system" fn messages(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        INTENT if w == 1 || w == 2 => REQUEST.store(w as u32, Ordering::Release),
        WM_CLOSE | WM_LBUTTONUP | WM_KEYDOWN => {
            let mut rect: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rect);
            if msg == WM_CLOSE
                || msg == WM_KEYDOWN && w == 27
                || msg == WM_LBUTTONUP
                    && over_close(
                        l as i16 as i32,
                        (l >> 16) as i16 as i32,
                        rect.right,
                        rect.bottom,
                    )
            {
                if !STOP.load(Ordering::Acquire) {
                    CANCEL.store(true, Ordering::Release);
                }
                DestroyWindow(hwnd);
            }
        }
        WM_ERASEBKGND => return 1,
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(hwnd, msg, w, l),
    }
    0
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

// This thread owns both the window and its pump. The renderer may be blocked
// inside a graphics driver, so drawing here must never wait on a GPU or winit.
unsafe fn show(wallpaper: bool) {
    let instance = GetModuleHandleW(null());
    let class = wide(if wallpaper {
        DESKTOP_CLASS
    } else {
        "MoonveilCoveLoading"
    });
    let wc = WNDCLASSW {
        lpfnWndProc: Some(messages),
        hInstance: instance,
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        lpszClassName: class.as_ptr(),
        ..std::mem::zeroed()
    };
    if RegisterClassW(&wc) == 0 {
        return;
    }
    let mut work: RECT = std::mem::zeroed();
    if SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut work as *mut RECT).cast(), 0) == 0 {
        work.right = GetSystemMetrics(SM_CXSCREEN);
        work.bottom = GetSystemMetrics(SM_CYSCREEN);
    }
    let (aw, ah) = (work.right - work.left, work.bottom - work.top);
    let dc = GetDC(null_mut());
    let dpi = GetDeviceCaps(dc, LOGPIXELSX as i32).max(96);
    ReleaseDC(null_mut(), dc);
    let scale = (dpi as f32 / 96.)
        .min(aw as f32 * 0.92 / WIDTH as f32)
        .min(ah as f32 * 0.92 / HEIGHT as f32);
    let (width, height) = (
        (WIDTH as f32 * scale) as i32,
        (HEIGHT as f32 * scale) as i32,
    );
    let style = if wallpaper {
        WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW
    } else {
        WS_EX_APPWINDOW
    };
    let hwnd = CreateWindowExW(
        style,
        class.as_ptr(),
        wide(if crate::island::requested() {"Moonveil Shoals"}else{"Moonveil Cove"}).as_ptr(),
        WS_POPUP,
        work.left + (aw - width) / 2,
        work.top + (ah - height) / 2,
        width,
        height,
        null_mut(),
        null_mut(),
        instance,
        null(),
    );
    if hwnd.is_null() || SetTimer(hwnd, 1, 33, None) == 0 {
        if !hwnd.is_null() {
            DestroyWindow(hwnd);
        }
        return;
    }
    let mut art = Art::new();
    let start = Instant::now();
    let mut info: BITMAPINFO = std::mem::zeroed();
    info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = WIDTH;
    info.bmiHeader.biHeight = -HEIGHT;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    let mut msg: MSG = std::mem::zeroed();
    let mut bar = 0.0_f32;
    let mut frames = 0;
    let trace = std::env::var_os("COVE_PROFILE").is_some();
    ShowWindow(
        hwnd,
        if wallpaper {
            SW_SHOWNOACTIVATE
        } else {
            SW_SHOW
        },
    );
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        if msg.hwnd != hwnd || !matches!(msg.message, WM_TIMER | WM_PAINT) {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
            continue;
        }
        let stopping = STOP.load(Ordering::Acquire);
        let (goal, label) = status(DONE.load(Ordering::Relaxed));
        bar = if goal == 1. || goal - bar < 0.002 {
            goal
        } else {
            bar + (goal - bar) * 0.26
        };
        let pixels = art.draw(bar, label, start.elapsed().as_secs_f32());
        let mut ps: PAINTSTRUCT = std::mem::zeroed();
        InvalidateRect(hwnd, null(), 0);
        let dc = BeginPaint(hwnd, &mut ps);
        SetStretchBltMode(dc, HALFTONE);
        SetBrushOrgEx(dc, 0, 0, null_mut());
        StretchDIBits(
            dc,
            0,
            0,
            width,
            height,
            0,
            0,
            WIDTH,
            HEIGHT,
            pixels.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
        EndPaint(hwnd, &ps);
        if frames == 0 && trace {
            eprintln!(
                "Loading screen visible {:.3}s",
                START.get().unwrap().elapsed().as_secs_f64()
            );
        }
        frames += 1;
        if stopping {
            DestroyWindow(hwnd);
            break;
        }
    }
    if trace {
        eprintln!("Loading screen {frames} frames, cancelled={}", cancelled());
    }
    UnregisterClassW(class.as_ptr(), instance);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn early_and_late_completions_count_once() {
        let mut mask = 0;
        let mut previous = 0.;
        for &(step, _, _) in TASKS.iter().rev() {
            mask |= 1 << (step as u32);
            let (progress, _) = status(mask);
            assert!(progress > previous && progress <= 1.);
            previous = progress;
        }
        assert_eq!(previous, 1.);
        assert_eq!(status(0).0, 0.);
        assert!(status(mask & !(1 << Step::Frame as u32)).0 < 1.);
    }
    #[test]
    fn close_hit_box_scales_to_the_display() {
        for n in [1, 2, 3] {
            assert!(over_close(678 * n, 40 * n, WIDTH * n, HEIGHT * n));
            assert!(!over_close(640 * n, 40 * n, WIDTH * n, HEIGHT * n));
        }
        assert!(!over_close(0, 0, 0, 0));
    }
}
