//! Notification area controls for the stand-alone Moonveil Cove wallpaper.
//! All Explorer callbacks run on the tray thread. The renderer receives only
//! commands through its event-loop proxy.
use std::cell::Cell;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetDoubleClickTime, RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    MOD_SHIFT,
};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayCmd {
    OutputTick,
    OpenControls,
    EnsureWallpaper,
    SnapHome,
    HoldView,
    TogglePause,
    Live,
    ToggleLive,
    Reef,
    SetReef(crate::scene::Reef),
    Glow,
    Garden,
    Life,
    ToggleWallpaper,
    Fullscreen,
    Labels,
    Panel,
    TimeOfDay,
    Demo,
    Screenshot,
    Autostart,
    /// Dil (`lang::choice_code`: 0 Windows'un dili, öteki değerler dil sırası + 1).
    Language(u8),
    /// Akvaryumun gösterileceği ekran (`screens::Choice::code`: 255 hepsi, ötekiler ekran numarası).
    Screen(u8),
    /// Windows ekran düzeninin değiştiğini bildirdi (ekran takıldı, çıkarıldı, çözünürlük değişti).
    DisplaysChanged,
    Quit,
}

/// Menüdeki onay işaretleri için uygulamanın durumu.
pub const F_PAUSED: u32 = 128;
const F_PAUSE_KEY: u32 = 1 << 23;
const PAUSE_HOTKEY: i32 = 0x4D56;
pub const F_LIFE: u32 = 64;
pub const F_GLOW: u32 = 16;
pub const F_GARDEN: u32 = 32;
pub const F_REEF_SHIFT: u32 = 20;
pub const F_WALLPAPER: u32 = 1;
pub const F_HELD: u32 = 1 << 24;
pub const F_PANEL: u32 = 2;
pub const F_DEMO: u32 = 4;
pub const F_AUTOSTART: u32 = 8;
/// Seçili dilin kodu bayrakların 16-19. bitlerinde durur (0 = Windows'un dili).
pub const F_LANG_SHIFT: u32 = 16;
/// Seçili ekranın kodu bayrakların 8-15. bitlerinde durur.
pub const F_SCREEN_SHIFT: u32 = 8;

const WM_TRAY: u32 = WM_APP + 1;
const WM_CONTROLS: u32 = WM_APP + 2;
const TRAY_CLASS: &str = "MoonveilCoveTray";
const TITLE: &str = "Moonveil Cove";
const OPEN_MENU: usize = 41;
const RETRY_PAUSE: usize = 42;

/// The desktop shortcut should open the existing aquarium instead of starting a second GPU session.
// Reserve the normal wallpaper launch while shaders and the tray load.
// A second click during that interval must not start a second renderer.
pub struct WallpaperLaunch(windows_sys::Win32::Foundation::HANDLE);
impl Drop for WallpaperLaunch {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                windows_sys::Win32::Foundation::CloseHandle(self.0);
            }
        }
    }
}
pub fn claim_wallpaper(controls: bool, swim: bool) -> Option<WallpaperLaunch> {
    use windows_sys::Win32::{
        Foundation::{GetLastError, ERROR_ALREADY_EXISTS},
        System::Threading::CreateMutexW,
    };
    unsafe {
        let handle = CreateMutexW(
            null(),
            0,
            wide(r"Local\MoonveilCoveWallpaperLaunch").as_ptr(),
        );
        let loading = !handle.is_null() && GetLastError() == ERROR_ALREADY_EXISTS;
        let guard = WallpaperLaunch(handle);
        if notify_existing(controls, swim) || loading {
            None
        } else {
            Some(guard)
        }
    }
}
fn notify_existing(controls: bool, swim: bool) -> bool {
    unsafe {
        let mut hwnd = FindWindowW(wide(TRAY_CLASS).as_ptr(), wide(TITLE).as_ptr());
        if hwnd.is_null() {
            // Preserve a Swim or Controls shortcut clicked during startup.
            hwnd = FindWindowW(wide(crate::cove::loading::DESKTOP_CLASS).as_ptr(), wide(TITLE).as_ptr());
        }
        if hwnd.is_null() {
            return false;
        }
        PostMessageW(
            hwnd,
            WM_CONTROLS,
            if swim { 2 } else { controls as usize },
            0,
        ) != 0
    }
}

struct State {
    send: Box<dyn Fn(TrayCmd) + Send>,
    flags: Arc<AtomicU32>,
    nid: NOTIFYICONDATAW,
    taskbar_created: u32,
    pause_key: Cell<bool>,
    retries: Cell<u8>,
    swallow_up: Cell<bool>,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

unsafe fn build_menu(flags: u32) -> HMENU {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return menu;
    }
    let item = |id, label: &str, checked| {
        AppendMenuW(
            menu,
            MF_STRING | if checked { MF_CHECKED } else { MF_UNCHECKED },
            id,
            wide(label).as_ptr(),
        );
    };
    item(2, "Swim", flags & F_WALLPAPER == 0);
    item(1, "Keep current view", flags & F_HELD != 0);
    item(16, "Snap home and drift", false);
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    item(3, "Controls", false);
    item(
        4,
        if flags & F_PANEL != 0 {
            "Hide dock"
        } else {
            "Show dock"
        },
        flags & F_PANEL != 0,
    );
    let pause = if flags & F_PAUSED != 0 {
        "Resume"
    } else {
        "Pause"
    };
    let key = if flags & F_PAUSE_KEY != 0 {
        "\tCtrl+Alt+Shift+P"
    } else {
        ""
    };
    item(15, &format!("{pause}{key}"), flags & F_PAUSED != 0);
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    item(6, "Demo fish (off uses PC processes)", flags & F_DEMO != 0);
    item(13, "Glow", flags & F_GLOW != 0);
    item(5, "Cycle time of day", false);
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    item(9, "Exit cove", false);
    menu
}

fn command_for(id: i32) -> Option<TrayCmd> {
    Some(match id {
        1 => TrayCmd::HoldView,
        16 => TrayCmd::SnapHome,
        2 => TrayCmd::Fullscreen,
        3 => TrayCmd::OpenControls,
        4 => TrayCmd::Panel,
        5 => TrayCmd::TimeOfDay,
        6 => TrayCmd::Demo,
        9 => TrayCmd::Quit,
        13 => TrayCmd::Glow,
        15 => TrayCmd::TogglePause,
        _ => return None,
    })
}

fn launch_command(wparam: WPARAM) -> TrayCmd {
    match wparam {
        2 => TrayCmd::Fullscreen,
        1 => TrayCmd::OpenControls,
        _ => TrayCmd::EnsureWallpaper,
    }
}

unsafe fn register_pause(hwnd: HWND) -> bool {
    RegisterHotKey(
        hwnd,
        PAUSE_HOTKEY,
        MOD_ALT | MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
        b'P' as u32,
    ) != 0
}

unsafe fn show_menu(hwnd: HWND, st: &State) {
    KillTimer(hwnd, OPEN_MENU);
    if !st.pause_key.get() && register_pause(hwnd) {
        st.pause_key.set(true);
        KillTimer(hwnd, RETRY_PAUSE);
    }
    let flags = st.flags.load(Ordering::Relaxed) | if st.pause_key.get() { F_PAUSE_KEY } else { 0 };
    let menu = build_menu(flags);
    if menu.is_null() {
        return;
    }
    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    let id = TrackPopupMenu(
        menu,
        TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
        pt.x,
        pt.y,
        0,
        hwnd,
        null(),
    );
    PostMessageW(hwnd, WM_NULL, 0, 0);
    DestroyMenu(menu);
    if let Some(c) = command_for(id) {
        (st.send)(c);
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let st = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const State;
    if !st.is_null() {
        let st = &*st;
        if msg == WM_HOTKEY && st.pause_key.get() && wparam == PAUSE_HOTKEY as usize {
            (st.send)(TrayCmd::TogglePause);
            return 0;
        }
        if msg == WM_CONTROLS {
            (st.send)(launch_command(wparam));
            return 0;
        }
        if msg == WM_TIMER && wparam == RETRY_PAUSE {
            // The prior wallpaper may still own the shortcut during the handoff.
            let retries = st.retries.get().saturating_sub(1);
            st.retries.set(retries);
            if !st.pause_key.get() && register_pause(hwnd) {
                st.pause_key.set(true);
                eprintln!("Moonveil Cove pause shortcut acquired");
            }
            if st.pause_key.get() || retries == 0 {
                KillTimer(hwnd, RETRY_PAUSE);
            }
            return 0;
        }
        if msg == WM_TIMER && wparam == OPEN_MENU {
            show_menu(hwnd, st);
            return 0;
        }
        if msg == WM_TRAY {
            match lparam as u32 {
                WM_RBUTTONUP | WM_CONTEXTMENU => show_menu(hwnd, st),
                // Do not open a modal menu between a double-click's two presses.
                WM_LBUTTONDOWN => st.swallow_up.set(false),
                WM_LBUTTONUP if !st.swallow_up.replace(false) => {
                    if SetTimer(hwnd, OPEN_MENU, GetDoubleClickTime(), None) == 0 {
                        show_menu(hwnd, st);
                    }
                }
                WM_LBUTTONDBLCLK => {
                    KillTimer(hwnd, OPEN_MENU);
                    st.swallow_up.set(true);
                    (st.send)(TrayCmd::Fullscreen);
                }
                _ => {}
            }
            return 0;
        }
        // Ekran takıldı, çıkarıldı ya da çözünürlük değişti: duvar kâğıdı yeniden yerleşsin.
        if msg == WM_DISPLAYCHANGE {
            (st.send)(TrayCmd::DisplaysChanged);
        }
        // Gezgin yeniden başlarsa simge kaybolur; yeniden eklenir.
        if msg == st.taskbar_created && msg != 0 {
            Shell_NotifyIconW(NIM_ADD, &st.nid);
            return 0;
        }
        if msg == WM_DESTROY {
            if st.pause_key.replace(false) {
                UnregisterHotKey(hwnd, PAUSE_HOTKEY);
            }
            Shell_NotifyIconW(NIM_DELETE, &st.nid);
            PostQuitMessage(0);
            return 0;
        }
    }
    if msg == WM_CLOSE {
        DestroyWindow(hwnd);
        return 0;
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

pub struct Tray {
    hwnd: isize,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Tray {
    /// Simgeyi oluşturur. `send`, menüden bir komut seçildiğinde simgenin iş parçacığında çağrılır.
    pub fn spawn(flags: Arc<AtomicU32>, send: Box<dyn Fn(TrayCmd) + Send>) -> Option<Tray> {
        let (tx, rx) = std::sync::mpsc::channel::<isize>();
        let thread = std::thread::Builder::new()
            .name("tray".into())
            .spawn(move || unsafe {
                let hinst = GetModuleHandleW(null());
                let class = wide(TRAY_CLASS);
                let wc = WNDCLASSW {
                    style: 0,
                    lpfnWndProc: Some(wndproc),
                    cbClsExtra: 0,
                    cbWndExtra: 0,
                    hInstance: hinst,
                    hIcon: null_mut(),
                    hCursor: null_mut(),
                    hbrBackground: null_mut(),
                    lpszMenuName: null(),
                    lpszClassName: class.as_ptr(),
                };
                RegisterClassW(&wc);
                let hwnd = CreateWindowExW(
                    0,
                    class.as_ptr(),
                    wide(TITLE).as_ptr(),
                    WS_OVERLAPPED,
                    0,
                    0,
                    0,
                    0,
                    null_mut(),
                    null_mut(),
                    hinst,
                    null(),
                );
                if hwnd.is_null() {
                    let _ = tx.send(0);
                    return;
                }

                // Simge: 32×32, BGRA, yukarıdan aşağı.
                let rgba = super::icon_rgba(32);
                let mut bgra = rgba.clone();
                for p in bgra.chunks_exact_mut(4) {
                    p.swap(0, 2);
                }
                let mask = vec![0u8; 32 * 4];
                let icon = CreateIcon(hinst, 32, 32, 1, 32, mask.as_ptr(), bgra.as_ptr());

                let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = hwnd;
                nid.uID = 1;
                nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
                nid.uCallbackMessage = WM_TRAY;
                nid.hIcon = icon;
                // İpucu yalnızca uygulamanın adıdır: dil değişse de doğru kalır.
                let tip = wide(TITLE);
                for (i, c) in tip.iter().take(127).enumerate() {
                    nid.szTip[i] = *c;
                }
                let pause_key = register_pause(hwnd);
                if !pause_key {
                    SetTimer(hwnd, RETRY_PAUSE, 3000, None);
                }
                eprintln!("Moonveil Cove pause shortcut registered={pause_key}");
                let state = Box::new(State {
                    send,
                    flags,
                    nid,
                    pause_key: Cell::new(pause_key),
                    retries: Cell::new(20),
                    swallow_up: Cell::new(false),
                    taskbar_created: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
                });
                let ptr = Box::into_raw(state);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, ptr as isize);
                let added = Shell_NotifyIconW(NIM_ADD, &(*ptr).nid) != 0;
                note!(
                    "bildirim alanı simgesi: {}",
                    "notification-area icon: {}",
                    if added {
                        crate::sys::tr("eklendi", "added")
                    } else {
                        crate::sys::tr("eklenemedi", "could not be added")
                    }
                );
                let _ = tx.send(hwnd as isize);

                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Box::from_raw(ptr));
                if !icon.is_null() {
                    DestroyIcon(icon);
                }
            })
            .ok()?;
        match rx.recv_timeout(std::time::Duration::from_secs(3)) {
            Ok(h) if h != 0 => Some(Tray {
                hwnd: h,
                thread: Some(thread),
            }),
            _ => None,
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        unsafe { PostMessageW(self.hwnd as HWND, WM_CLOSE, 0, 0) };
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn text(menu: HMENU, item: u32) -> String {
        let mut buf = [0u16; 128];
        let n =
            unsafe { GetMenuStringW(menu, item, buf.as_mut_ptr(), buf.len() as i32, MF_BYCOMMAND) };
        String::from_utf16_lossy(&buf[..n.max(0) as usize])
    }

    #[test]
    fn cove_tray_and_relaunch_commands() {
        for (id, cmd) in [
            (2, TrayCmd::Fullscreen),
            (1, TrayCmd::HoldView),
            (16, TrayCmd::SnapHome),
            (3, TrayCmd::OpenControls),
            (4, TrayCmd::Panel),
            (5, TrayCmd::TimeOfDay),
            (6, TrayCmd::Demo),
            (13, TrayCmd::Glow),
            (15, TrayCmd::TogglePause),
            (9, TrayCmd::Quit),
        ] {
            assert_eq!(command_for(id), Some(cmd));
        }
        assert_eq!(command_for(0), None);
        assert_eq!(launch_command(0), TrayCmd::EnsureWallpaper);
        assert_eq!(launch_command(1), TrayCmd::OpenControls);
        assert_eq!(launch_command(2), TrayCmd::Fullscreen);
    }

    #[test]
    fn cove_tray_reflects_the_viewer() {
        unsafe {
            let all = F_HELD | F_WALLPAPER | F_PANEL | F_PAUSED | F_DEMO | F_GLOW | F_PAUSE_KEY;
            for flags in [0, all] {
                let menu = build_menu(flags);
                assert!(!menu.is_null());
                assert_eq!(GetMenuItemCount(menu), 13);
                assert_eq!(text(menu, 2), "Swim");
                assert_eq!(text(menu, 1), "Keep current view");
                assert_eq!(text(menu, 16), "Snap home and drift");
                assert_eq!(
                    text(menu, 4),
                    if flags == 0 { "Show dock" } else { "Hide dock" }
                );
                assert_eq!(
                    text(menu, 15),
                    if flags == 0 {
                        "Pause"
                    } else {
                        "Resume\tCtrl+Alt+Shift+P"
                    }
                );
                assert_eq!(text(menu, 9), "Exit cove");
                for id in [1, 2, 4, 6, 13, 15] {
                    assert_eq!(
                        GetMenuState(menu, id, MF_BYCOMMAND) & MF_CHECKED != 0,
                        (id == 2) ^ (flags != 0)
                    );
                }
                DestroyMenu(menu);
            }
        }
    }
}
