use std::{
    cell::RefCell,
    ptr::null_mut,
    sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst},
};
use tokio::sync::mpsc::Sender;
use windows_sys::Win32::{
    Foundation::*,
    System::{LibraryLoader::GetModuleHandleW, SystemInformation::GetTickCount64},
    UI::{HiDpi::*, Input::KeyboardAndMouse::GetAsyncKeyState, Shell::*, WindowsAndMessaging::*},
};
static ONBOARDING: AtomicBool = AtomicBool::new(false);
pub static STOP: AtomicBool = AtomicBool::new(false);
pub static HEART: AtomicU64 = AtomicU64::new(0);
pub(crate) static HIDE_KEYBOARD: AtomicBool = AtomicBool::new(true);
pub(crate) static PAUSE: AtomicBool = AtomicBool::new(false);
pub fn alive() {
    HEART.store(unsafe { GetTickCount64() }, SeqCst)
}
fn ready() -> bool {
    let t = HEART.load(SeqCst);
    t != 0
        && unsafe { GetTickCount64() }.saturating_sub(t) < 550
        && !ONBOARDING.load(SeqCst)
        && !PAUSE.load(SeqCst)
        && !STOP.load(SeqCst)
}
#[derive(Clone, Copy, Debug)]
pub enum Event {
    Point(f64, f64, u8),
    Key([u8; 30]),
    Wheel(f64),
    Leave,
}
include!("config.rs");
impl Config {
    fn edge_distance(self, x: i32, y: i32, w: i32, h: i32) -> Option<i32> {
        let d = match self.edge {
            0 if (0..h).contains(&y) => w - 1 - x,
            1 if (0..h).contains(&y) => x,
            2 if (0..w).contains(&x) => h - 1 - y,
            3 if (0..w).contains(&x) => y,
            _ => return None,
        };
        (d >= -128).then_some(d)
    }
    fn back(self, x: f64, y: f64) -> bool {
        match self.edge {
            0 => x < 0.,
            1 => x > 1.,
            2 => y < 0.,
            _ => y > 1.,
        }
    }
}
struct State {
    tx: Sender<Event>,
    cfg: Config,
    active: bool,
    x: f64,
    y: f64,
    buttons: u8,
    keys: [u8; 30],
    caps: CapsLock,
    anchor: POINT,
    armed: bool,
    window: HWND,
    entered: u64,
    returned: u64,
    pushing: f64,
}
thread_local! {static STATE:RefCell<Option<State>>=const{RefCell::new(None)};}
fn with_state(f: impl FnOnce(&mut State) -> bool) -> bool {
    STATE.with(|s| {
        s.try_borrow_mut()
            .is_ok_and(|mut v| v.as_mut().is_some_and(f))
    })
}
// Keep physical states separate so releasing Ctrl while Win is held
// does not send a premature Command release. HID usages E0..E7 share byte 28.
// The CoreDevice keyboard does not reliably latch HID Caps Lock. Keep
// the iPad latch independent of Windows and translate only plain letters.
#[derive(Default)]
struct CapsLock {
    enabled: bool,
    held: bool,
}
impl CapsLock {
    fn press(&mut self, down: bool) {
        if down && !self.held {
            self.enabled = !self.enabled;
        }
        self.held = down;
    }

    fn apply(&self, mut keys: [u8; 30], pressed: Option<u8>) -> [u8; 30] {
        const SHIFT: u8 = 0x22;
        // HID 4..=29 are the standard A-Z positions. Do not shift numbers,
        // punctuation or shortcuts using Control, Option or Command.
        let letters = u32::from_le_bytes(keys[..4].try_into().unwrap()) & 0x3fff_fff0;
        let other_key = pressed.is_some_and(|u| (30..224).contains(&u));
        if self.enabled && letters != 0 && !other_key && keys[28] & !SHIFT == 0 {
            keys[28] = if keys[28] & SHIFT == 0 { 2 } else { 0 };
        }
        keys
    }
}
fn ipad_keys(mut keys: [u8; 30], map_ctrl: bool) -> [u8; 30] {
    if !map_ctrl {
        return keys;
    }
    let ctrl = keys[28] & 0x11;
    keys[28] = (keys[28] & !0x11) | (ctrl << 3);
    keys
}
fn usage(scan: u32, ext: bool) -> u8 {
    if ext {
        return match scan {
            28 => 88,
            29 => 228,
            53 => 84,
            56 => 230,
            71 => 74,
            72 => 82,
            73 => 75,
            75 => 80,
            77 => 79,
            79 => 77,
            80 => 81,
            81 => 78,
            82 => 73,
            83 => 76,
            91 => 227,
            92 => 231,
            93 => 101,
            _ => 0,
        };
    }
    const MAP: &[u8] = &[
        0, 41, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 45, 46, 42, 43, 20, 26, 8, 21, 23, 28, 24,
        12, 18, 19, 47, 48, 40, 224, 4, 22, 7, 9, 10, 11, 13, 14, 15, 51, 52, 53, 225, 49, 29, 27,
        6, 25, 5, 17, 16, 54, 55, 56, 229, 85, 226, 44, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67,
        83, 71, 95, 96, 97, 86, 92, 93, 94, 87, 89, 90, 91, 98, 99, 0, 0, 100, 68, 69,
    ];
    MAP.get(scan as usize).copied().unwrap_or(0)
}
fn size() -> (i32, i32) {
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}
impl State {
    fn leave(&mut self) {
        if self.active {
            self.active = false;
            self.returned = unsafe { GetTickCount64() };
            unsafe {
                ShowWindow(self.window, SW_HIDE);
                panel::arrow();
            }
            self.armed = false;
            self.keys.fill(0);
            self.caps.press(false);
            self.buttons = 0;
            if self.tx.try_send(Event::Leave).is_err() {
                HEART.store(0, SeqCst);
            }
            let (w, h) = size();
            let x = (self.x * (w - 1) as f64) as i32;
            let y = (self.y * (h - 1) as f64) as i32;
            let (x, y) = match self.cfg.edge {
                0 => (w - 12, y),
                1 => (11, y),
                2 => (x, h - 12),
                _ => (x, 11),
            };
            unsafe {
                SetCursorPos(x, y);
            }
        }
    }
    fn emit(&mut self, e: Event) -> bool {
        if self.tx.try_send(e).is_err() {
            self.leave();
            HEART.store(0, SeqCst);
            return false;
        }
        true
    }
    fn key(&mut self, k: &KBDLLHOOKSTRUCT) -> bool {
        if !self.active {
            return false;
        }
        if !ready() {
            self.leave();
            return false;
        }
        if k.vkCode == 123 {
            self.leave();
            PAUSE.store(true, SeqCst);
            return true;
        }
        let u = usage(k.scanCode, k.flags & 1 != 0);
        if u == 57 || k.vkCode == 0x14 {
            self.caps.press(k.flags & LLKHF_UP == 0);
            return true;
        }
        if u == 0 {
            return true;
        }
        let i = (u / 8) as usize;
        let bit = 1 << (u % 8);
        let old = self.keys[i];
        if k.flags & 128 != 0 {
            self.keys[i] &= !bit
        } else {
            self.keys[i] |= bit
        }
        if old != self.keys[i] {
            self.emit(Event::Key(self.caps.apply(
                ipad_keys(self.keys, self.cfg.ctrl_command),
                (k.flags & LLKHF_UP == 0).then_some(u),
            )));
        }
        true
    }
    fn advance(&mut self, dx: i32, dy: i32, age: u64) -> bool {
        let x = self.x + dx as f64 * self.cfg.speed / self.cfg.width;
        let y = self.y + dy as f64 * self.cfg.speed / self.cfg.height;
        self.x = x.clamp(0., 1.);
        self.y = y.clamp(0., 1.);
        if self.cfg.back(x, y) && age >= 65 {
            self.pushing += match self.cfg.edge {
                0 | 1 => (x - self.x).abs() * self.cfg.width / self.cfg.speed,
                _ => (y - self.y).abs() * self.cfg.height / self.cfg.speed,
            };
        } else if (self.cfg.edge < 2 && dx != 0) || (self.cfg.edge >= 2 && dy != 0) {
            self.pushing = 0.;
        }
        self.buttons == 0 && self.pushing >= 3.
    }
    fn mouse(&mut self, m: u32, p: &MSLLHOOKSTRUCT) -> bool {
        if panel::menu_active() {
            return false;
        }
        if !ready() {
            self.leave();
            self.armed = false;
            return false;
        }
        // Wheel utilities can re-emit physical detents as injected messages.
        // Only motion can trigger a handoff. Never accept synthetic motion.
        if p.flags & LLMHF_INJECTED != 0 && !(self.active && m == WM_MOUSEWHEEL) {
            return false;
        }
        if !self.active {
            if m != WM_MOUSEMOVE {
                return false;
            }
            let (w, h) = size();
            let (x, y) = (p.pt.x, p.pt.y);
            // Low-level events can land just short of the final pixel or
            // beyond it. Only reject coordinates outside the parallel span.
            let Some(distance) = self.cfg.edge_distance(x, y, w, h) else {
                return false;
            };
            let elapsed = unsafe { GetTickCount64() }.saturating_sub(self.returned);
            if distance > 3 || self.returned == 0 || elapsed >= 40 {
                self.armed = true;
            }
            if distance > 2 || !self.armed {
                return false;
            }
            let (x, y) = (x.clamp(0, w - 1), y.clamp(0, h - 1));
            if (1..=254).any(|v| unsafe { GetAsyncKeyState(v) } < 0) {
                return false;
            }
            self.x = x as f64 / (w - 1).max(1) as f64;
            self.y = y as f64 / (h - 1).max(1) as f64;
            match self.cfg.edge {
                0 => self.x = 0.018,
                1 => self.x = 0.982,
                2 => self.y = 0.018,
                _ => self.y = 0.982,
            }
            // A local cursorless parking window avoids changing Windows cursor settings.
            self.anchor = POINT { x: w / 2, y: h / 2 };
            self.entered = unsafe { GetTickCount64() };
            self.pushing = 0.;
            unsafe {
                SetWindowPos(
                    self.window,
                    HWND_TOPMOST,
                    self.anchor.x - 16,
                    self.anchor.y - 16,
                    32,
                    32,
                    SWP_SHOWWINDOW | SWP_NOACTIVATE,
                );
                if SetCursorPos(self.anchor.x, self.anchor.y) == 0 {
                    ShowWindow(self.window, SW_HIDE);
                    panel::arrow();
                    return false;
                }
            }
            self.active = true;
        } else {
            match m {
                WM_MOUSEMOVE => {
                    // The proposed Windows position is relative to the actual cursor
                    // before this hook. Skip queued samples from the handoff warp.
                    #[cfg(test)]
                    let origin = self.anchor;
                    #[cfg(not(test))]
                    let mut origin = self.anchor;
                    #[cfg(not(test))]
                    if unsafe { GetCursorPos(&mut origin) } == 0 {
                        self.leave();
                        return false;
                    }
                    let age = unsafe { GetTickCount64() }.saturating_sub(self.entered);

                    let dx = p.pt.x - origin.x;
                    let dy = p.pt.y - origin.y;
                    if age < 45 && (dx.abs() > 160 || dy.abs() > 160) {
                        return true;
                    }
                    if self.advance(dx, dy, age) {
                        self.leave();
                        return true;
                    }
                }
                WM_LBUTTONDOWN => self.buttons |= 1,
                WM_LBUTTONUP => self.buttons &= !1,
                WM_RBUTTONDOWN => self.buttons |= 2,
                WM_RBUTTONUP => self.buttons &= !2,
                WM_MBUTTONDOWN => self.buttons |= 4,
                WM_MBUTTONUP => self.buttons &= !4,
                WM_MOUSEWHEEL => {
                    return self.emit(Event::Wheel(
                        ((p.mouseData >> 16) as i16) as f64 / 120.
                            * self.cfg.scroll
                            * if self.cfg.reverse { -36. } else { 36. },
                    ));
                }
                _ => return true,
            }
        }
        self.emit(Event::Point(self.x, self.y, self.buttons))
    }
}
unsafe extern "system" fn mouse_hook(n: i32, w: usize, l: isize) -> isize {
    unsafe {
        if n == 0 && with_state(|s| s.mouse(w as u32, &*(l as *const MSLLHOOKSTRUCT))) {
            1
        } else {
            CallNextHookEx(null_mut(), n, w, l)
        }
    }
}
unsafe extern "system" fn key_hook(n: i32, w: usize, l: isize) -> isize {
    unsafe {
        if n == 0 && with_state(|s| s.key(&*(l as *const KBDLLHOOKSTRUCT))) {
            1
        } else {
            CallNextHookEx(null_mut(), n, w, l)
        }
    }
}
unsafe extern "system" fn window(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    unsafe {
        match msg {
            WM_MEASUREITEM | WM_DRAWITEM if w == 0 && l != 0 && panel::menu_active() => {
                panel::paint(msg, l)
            }
            WM_SETCURSOR => {
                if panel::menu_active() || IsWindowVisible(hwnd) == 0 {
                    panel::arrow();
                } else {
                    SetCursor(null_mut());
                }
                1
            }
            0x8051 => {
                if w == 4 {
                    ONBOARDING.store(false, SeqCst);
                }
                if w == 3 {
                    return crate::LAST_STAGE.load(SeqCst) as isize;
                }
                if w == 5 {
                    crate::RETRY.notify_one();
                    return 1;
                }
                if w == 1 {
                    PAUSE.fetch_xor(true, SeqCst);
                }
                if w == 2
                    && let Some(cfg) = Config::load()
                {
                    with_state(|s| {
                        HIDE_KEYBOARD.store(cfg.hide_keyboard, SeqCst);
                        s.cfg = cfg;
                        s.armed = false;
                        false
                    });
                }
                if PAUSE.load(SeqCst) {
                    1
                } else if ready() {
                    2
                } else {
                    3
                }
            }
            WM_APP => {
                match l as u32 {
                    WM_LBUTTONUP => {
                        panel::open();
                    }
                    WM_RBUTTONUP | WM_CONTEXTMENU => panel::menu(hwnd),
                    _ => {}
                }
                0
            }
            WM_TIMER => {
                if !ready() {
                    with_state(|s| {
                        s.leave();
                        false
                    });
                }
                if STOP.load(SeqCst) {
                    PostQuitMessage(0);
                }
                0
            }
            WM_CLOSE | WM_DESTROY => {
                STOP.store(true, SeqCst);
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }
}
pub fn run(tx: Sender<Event>, cfg: Config, enable_sync: bool) -> bool {
    unsafe {
        ONBOARDING.store(
            enable_sync
                && std::env::current_exe().is_ok_and(|exe| {
                    exe.with_file_name("installed.flag").exists()
                        && !exe.with_file_name("setup.done").exists()
                }),
            SeqCst,
        );
        HIDE_KEYBOARD.store(cfg.hide_keyboard, SeqCst);
        PAUSE.store(cfg.start_paused, SeqCst);
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance = GetModuleHandleW(null_mut());
        let name = windows_sys::w!("iPadUsbControl");
        let old = FindWindowW(name, null_mut());
        if !old.is_null() {
            PostMessageW(old, WM_APP, 0, WM_LBUTTONUP as isize);
            return false;
        }
        let cls = WNDCLASSW {
            lpfnWndProc: Some(window),
            hInstance: instance,
            lpszClassName: name,
            ..Default::default()
        };
        if RegisterClassW(&cls) == 0 {
            return false;
        }
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            name,
            name,
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if hwnd.is_null() {
            return false;
        }
        SetLayeredWindowAttributes(hwnd, 0, 1, LWA_ALPHA);
        let png = include_bytes!("../installer/tray.png");
        let logo = CreateIconFromResourceEx(
            png.as_ptr(),
            png.len() as u32,
            1,
            0x30000,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_DEFAULTCOLOR,
        );
        let mut icon = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: WM_APP,
            hIcon: if logo.is_null() {
                LoadIconW(null_mut(), IDI_APPLICATION)
            } else {
                logo
            },
            ..Default::default()
        };
        let mut last = 0;
        let mut msg = MSG::default();
        STATE.with(|v| {
            *v.borrow_mut() = Some(State {
                tx,
                cfg,
                active: false,
                x: 0.,
                y: 0.,
                buttons: 0,
                keys: [0; 30],
                caps: CapsLock::default(),
                anchor: POINT::default(),
                armed: false,
                window: hwnd,
                entered: 0,
                returned: 0,
                pushing: 0.,
            })
        });
        let k = SetWindowsHookExW(WH_KEYBOARD_LL, Some(key_hook), instance, 0);
        let m = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), instance, 0);
        let ok = !k.is_null() && !m.is_null() && SetTimer(hwnd, 1, 75, None) != 0;
        let sync = (ok && enable_sync).then(|| std::thread::spawn(crate::bridge::supervise));
        if ok {
            if std::env::args().nth(1).is_none() {
                panel::open();
            }
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                DispatchMessageW(&msg);
                let state = if PAUSE.load(SeqCst) {
                    1
                } else if ready() {
                    2
                } else {
                    3
                };
                if state != last {
                    let status = match state {
                        1 => "Paused",
                        2 => "Ready",
                        _ => "Waiting for USB",
                    };
                    let tip = format!(
                        "Verge Cursor - {status}. Click to open. Right-click for menu. F12 returns."
                    );
                    icon.szTip.fill(0);
                    for (d, c) in icon.szTip.iter_mut().zip(tip.encode_utf16()) {
                        *d = c;
                    }
                    if Shell_NotifyIconW(if last == 0 { NIM_ADD } else { NIM_MODIFY }, &icon) == 0 {
                        break;
                    }
                    last = state;
                }
            }
        }
        STOP.store(true, SeqCst);
        with_state(|s| {
            s.leave();
            false
        });
        UnhookWindowsHookEx(k);
        UnhookWindowsHookEx(m);
        Shell_NotifyIconW(NIM_DELETE, &icon);
        if !logo.is_null() {
            DestroyIcon(logo);
        }
        DestroyWindow(hwnd);
        if let Some(handle) = sync {
            let _ = handle.join();
        }
        ok && last != 0
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn synthetic_input() {
        let (tx, mut rx) = tokio::sync::mpsc::channel(8);
        let mut state = State {
            tx,
            cfg: Config {
                edge: 0,
                speed: 1.,
                scroll: 1.,
                reverse: false,
                start_paused: false,
                pause_sharing: false,
                ctrl_command: true,
                hide_keyboard: true,
                volume: 100,
                audio: true,
                clipboard: true,
                width: 1000.,
                height: 1000.,
            },
            active: true,
            x: 0.5,
            y: 0.5,
            buttons: 0,
            keys: [0; 30],
            caps: CapsLock::default(),
            anchor: POINT { x: 100, y: 200 },
            armed: false,
            window: null_mut(),
            entered: 0,
            returned: 0,
            pushing: 0.,
        };
        alive();
        let p = MSLLHOOKSTRUCT {
            pt: POINT { x: 125, y: 160 },
            ..Default::default()
        };
        for msg in [WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_LBUTTONUP] {
            assert!(state.mouse(msg, &p));
        }
        for expected in [(0.5, 0.5, 1), (0.525, 0.46, 1), (0.525, 0.46, 0)] {
            let Event::Point(x, y, b) = rx.try_recv().unwrap() else {
                panic!()
            };
            assert_eq!((x, y, b), expected)
        }
        for (msg, expected) in [
            (WM_RBUTTONDOWN, 2),
            (WM_LBUTTONDOWN, 3),
            (WM_LBUTTONUP, 2),
            (WM_RBUTTONUP, 0),
            (WM_MBUTTONDOWN, 4),
            (WM_MBUTTONUP, 0),
        ] {
            assert!(state.mouse(msg, &p));
            let Event::Point(_, _, b) = rx.try_recv().unwrap() else {
                panic!()
            };
            assert_eq!(b, expected);
        }
        for (flags, delta) in [(0, 120i16), (LLMHF_INJECTED, -120), (0, 30)] {
            let sample = MSLLHOOKSTRUCT {
                flags,
                mouseData: (delta as u32) << 16,
                ..Default::default()
            };
            assert!(state.mouse(WM_MOUSEWHEEL, &sample));
            let Event::Wheel(distance) = rx.try_recv().unwrap() else {
                panic!()
            };
            assert_eq!(distance, delta as f64 / 120. * 36.);
        }
        for (scan, flags) in [(42, 0), (30, 0), (30, 128), (42, 128)] {
            assert!(state.key(&KBDLLHOOKSTRUCT {
                scanCode: scan,
                flags,
                ..Default::default()
            }));
        }
        for (shift, a) in [(2, 0), (2, 16), (2, 0), (0, 0)] {
            let Event::Key(bitmap) = rx.try_recv().unwrap() else {
                panic!()
            };
            assert_eq!((bitmap[28], bitmap[0]), (shift, a));
        }
        state.x = 0.01;
        assert!(!state.advance(-80, 0, 55)); // settling period
        assert!(!state.advance(-2, 0, 250)); // edge jitter
        assert!(!state.advance(20, 0, 260)); // inward motion clears pressure
        assert!(state.advance(-40, 0, 300));
        HEART.store(0, SeqCst);
        assert!(!ready());
    }
    #[test]
    fn ctrl_as_command() {
        for (ext, expected) in [(false, 0x08), (true, 0x80)] {
            for scan in [46, 47, 45, 30, 44, 33] {
                let mut k = [0u8; 30];
                let u = usage(scan, false);
                k[(u / 8) as usize] |= 1 << (u % 8);
                k[28] = (1 << (usage(29, ext) - 224)) | 2;
                assert_eq!(ipad_keys(k, false), k);
                let out = ipad_keys(k, true);
                assert_eq!(out[28], expected | 2);
                assert_eq!(&out[..28], &k[..28]);
                k[28] = expected | 2;
                assert_eq!(ipad_keys(k, true), out);
            }
        }
    }
    #[test]
    fn caps_lock_ignores_repeat_and_preserves_shortcuts() {
        assert_eq!(usage(58, false), 57);
        let mut caps = CapsLock::default();
        caps.press(true);
        caps.press(true);
        caps.press(false);
        let mut keys = [0; 30];
        for u in 4..=29 {
            keys.fill(0);
            keys[u / 8] |= 1 << (u % 8);
            for (mods, expected) in [(0, 2), (2, 0), (32, 0), (8, 8), (4, 4), (1, 1), (10, 10)] {
                keys[28] = mods;
                assert_eq!(caps.apply(keys, Some(u as u8))[28], expected);
            }
        }
        keys.fill(0);
        keys[3] = 64; // 1
        assert_eq!(caps.apply(keys, Some(30)), keys);
        keys[0] = 16;
        assert_eq!(caps.apply(keys, Some(30)), keys); // overlapping A and 1
        caps.press(true);
        assert_eq!(caps.apply(keys, Some(4)), keys);
    }
    #[test]
    fn caps_lock_orders_shift_across_fast_taps_and_overlapping_keys() {
        use crate::hid::shift_transition;
        let mut caps = CapsLock::default();
        caps.press(true);
        caps.press(false);
        let mut previous = [0; 30];
        for _ in 0..100 {
            // A down/up, A down, B down, A up, B up.
            for bits in [16, 0, 16, 48, 32, 0] {
                let mut physical = [0; 30];
                physical[0] = bits;
                let next = caps.apply(physical, None);
                let mid = shift_transition(previous, next);
                if previous[0] == 0 || bits == 0 {
                    let mut shift = [0; 30];
                    shift[28] = 2;
                    assert_eq!(mid, Some(shift));
                } else {
                    assert_eq!(mid, None);
                }
                assert_eq!(next[28], if bits != 0 { 2 } else { 0 });
                previous = next;
            }
        }
        assert_eq!(previous, [0; 30]);
    }

    #[test]
    fn mapping() {
        assert_eq!(usage(30, false), 4);
        assert_eq!(usage(42, false), 225);
        assert_eq!(usage(91, true), 227);
        assert_eq!(usage(75, true), 80);
    }
    #[test]
    fn edges() {
        for edge in 0..4 {
            let c = Config {
                edge,
                speed: 1.,
                scroll: 1.,
                reverse: false,
                start_paused: false,
                pause_sharing: false,
                ctrl_command: true,
                hide_keyboard: true,
                volume: 100,
                audio: true,
                clipboard: true,
                width: 1366.,
                height: 1024.,
            };
            for d in [-5, 0, 1, 50] {
                let (x, y) = [(1919 - d, 540), (d, 540), (960, 1079 - d), (960, d)][edge as usize];
                assert_eq!(c.edge_distance(x, y, 1920, 1080), Some(d));
            }
            assert!(!c.back(0.5, 0.5));
            let (x, y) = [(-0.1, 0.5), (1.1, 0.5), (0.5, -0.1), (0.5, 1.1)][edge as usize];
            assert!(c.back(x, y));
        }
    }
}

mod panel;
