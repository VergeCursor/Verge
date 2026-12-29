use super::*;

pub(super) fn open() {
    show(false);
}

fn show(settings: bool) {
    unsafe {
        let old = FindWindowW(null_mut(), windows_sys::w!("Verge Cursor"));
        if !old.is_null() {
            if settings {
                PostMessageW(old, WM_APP + 82, 0, 0);
            }
            if IsIconic(old) != 0 {
                ShowWindow(old, SW_RESTORE);
            }
            SetForegroundWindow(old);
            return;
        }
    }
    if let Ok(p) = std::env::current_exe() {
        let mut cmd = std::process::Command::new(p.with_file_name("ipad-settings.exe"));
        if settings {
            cmd.arg("--settings");
        }
        let _ = cmd.spawn();
    }
}

const OPEN: usize = 1;
const TOGGLE: usize = 2;
const SETTINGS: usize = 3;
const QUIT: usize = 4;

pub(super) fn menu(hwnd: HWND) {
    unsafe {
        if menu_active() {
            return;
        }
        let mut pt = POINT::default();
        if GetCursorPos(&mut pt) == 0 {
            return;
        }
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        let light = std::env::current_exe()
            .ok()
            .and_then(|p| std::fs::read_to_string(p.with_file_name("appearance.conf")).ok())
            .is_some_and(|s| s.trim() == "Light");
        let theme = Theme {
            light,
            dpi: GetDpiForSystem(),
            paused: PAUSE.load(SeqCst),
        };
        THEME.set(Some(theme));
        let brush = CreateSolidBrush(theme.background());
        let info = MENUINFO {
            cbSize: size_of::<MENUINFO>() as u32,
            fMask: MIM_BACKGROUND,
            hbrBack: brush,
            ..Default::default()
        };
        SetMenuInfo(menu, &info);
        for id in OPEN..=QUIT {
            let (label, _) = theme.item(id);
            AppendMenuW(menu, MF_STRING, id, label);
            let style = MENUITEMINFOW {
                cbSize: size_of::<MENUITEMINFOW>() as u32,
                fMask: MIIM_FTYPE,
                fType: MFT_OWNERDRAW,
                ..Default::default()
            };
            SetMenuItemInfoW(menu, id as u32, 0, &style);
        }
        arrow();
        SetForegroundWindow(hwnd);
        // Windows draws its own light frame outside owner-drawn menu items.
        // Limit the frame override to this thread and this popup's lifetime.
        let hook = SetWindowsHookExW(
            WH_CALLWNDPROC,
            Some(on_menu_create),
            null_mut(),
            GetCurrentThreadId(),
        );
        let action = TrackPopupMenu(
            menu,
            TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
            pt.x,
            pt.y,
            0,
            hwnd,
            null_mut(),
        );
        if !hook.is_null() {
            UnhookWindowsHookEx(hook);
        }
        DestroyMenu(menu);
        THEME.set(None);
        DeleteObject(brush);
        PostMessageW(hwnd, WM_NULL, 0, 0);
        match action as usize {
            OPEN => open(),
            SETTINGS => show(true),
            TOGGLE => {
                SendMessageW(hwnd, 0x8051, 1, 0);
            }
            QUIT => {
                PostMessageW(hwnd, WM_CLOSE, 0, 0);
            }
            _ => {}
        }
    }
}

use windows_sys::{
    Win32::{
        Graphics::Gdi::*,
        UI::Controls::{DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_SELECTED},
    },
    w,
};
#[derive(Clone, Copy)]
struct Theme {
    light: bool,
    dpi: u32,
    paused: bool,
}
thread_local! {static THEME: std::cell::Cell<Option<Theme>> = const {std::cell::Cell::new(None)};}
pub(super) fn menu_active() -> bool {
    THEME.get().is_some()
}
pub(super) fn arrow() {
    unsafe {
        SetCursor(LoadCursorW(null_mut(), IDC_ARROW));
    }
}
impl Theme {
    fn background(self) -> u32 {
        if self.light { 0xfafafa } else { 0x151515 }
    }
    fn item(self, id: usize) -> (*const u16, *const u16) {
        match id {
            OPEN => (w!("&Open Verge Cursor"), w!("\u{e8a7}")),
            TOGGLE if self.paused => (w!("&Resume"), w!("\u{e768}")),
            TOGGLE => (w!("&Pause"), w!("\u{e769}")),
            SETTINGS => (w!("&Settings"), w!("\u{e713}")),
            _ => (w!("&Quit"), w!("\u{e7e8}")),
        }
    }
}
// TrackPopupMenu dispatches these synchronously on the hook thread.
pub(super) unsafe fn paint(msg: u32, l: isize) -> isize {
    let Some(theme) = THEME.get() else { return 0 };
    let px = |n: i32| n * theme.dpi as i32 / 96;
    unsafe {
        if msg == WM_MEASUREITEM {
            let m = &mut *(l as *mut MEASUREITEMSTRUCT);
            m.itemWidth = px(178) as u32;
            m.itemHeight = px(if m.itemID as usize == QUIT { 41 } else { 35 }) as u32;
            return 1;
        }
        let d = &*(l as *const DRAWITEMSTRUCT);
        let dc = d.hDC;
        let saved = SaveDC(dc);
        if saved == 0 {
            return 0;
        }
        let id = d.itemID as usize;
        let mut r = d.rcItem;
        let brush = GetStockObject(DC_BRUSH);
        SelectObject(dc, brush);
        SelectObject(dc, GetStockObject(NULL_PEN));
        SetDCBrushColor(dc, theme.background());
        FillRect(dc, &r, brush);
        if id == QUIT {
            SetDCBrushColor(dc, if theme.light { 0xdddddd } else { 0x383838 });
            Rectangle(
                dc,
                r.left + px(14),
                r.top + px(3),
                r.right - px(14),
                r.top + px(3) + 2,
            );
            r.top += px(6);
        }
        let selected = d.itemState & ODS_SELECTED != 0;
        let ink = if theme.light { 0x111111 } else { 0xf8f8f8 };
        if selected {
            SetDCBrushColor(dc, if theme.light { 0xeaeaea } else { 0x292929 });
            RoundRect(
                dc,
                r.left + px(5),
                r.top + px(2),
                r.right - px(5),
                r.bottom - px(2),
                px(16),
                px(16),
            );
        }
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, ink);
        let (label, icon) = theme.item(id);
        for (face, text, offset) in [
            (w!("Segoe MDL2 Assets"), icon, 15),
            (w!("Segoe UI"), label, 41),
        ] {
            let font = CreateFontW(-px(13), 0, 0, 0, 400, 0, 0, 0, 0, 0, 0, 0, 0, face);
            let old = SelectObject(dc, font);
            r.left = d.rcItem.left + px(offset);
            DrawTextW(
                dc,
                text,
                -1,
                &mut r,
                DT_VCENTER | DT_SINGLELINE | DT_HIDEPREFIX,
            );
            SelectObject(dc, old);
            DeleteObject(font);
        }
        RestoreDC(dc, saved);
        1
    }
}

use windows_sys::Win32::{Graphics::Dwm::*, System::Threading::GetCurrentThreadId};

unsafe extern "system" fn on_menu_create(code: i32, w: usize, l: isize) -> isize {
    unsafe {
        if code >= 0 && l != 0 {
            let msg = &*(l as *const CWPSTRUCT);
            // #32768 is the system popup menu class.
            if msg.message == WM_CREATE
                && GetClassLongW(msg.hwnd, GCW_ATOM) == 32768
                && menu_active()
            {
                SetWindowSubclass(msg.hwnd, Some(menu_frame), 1, 0);
                let color = DWMWA_COLOR_NONE;
                DwmSetWindowAttribute(
                    msg.hwnd,
                    DWMWA_BORDER_COLOR as u32,
                    (&color as *const u32).cast(),
                    size_of::<u32>() as u32,
                );
            }
        }
        CallNextHookEx(null_mut(), code, w, l)
    }
}

unsafe extern "system" fn menu_frame(
    hwnd: HWND,
    msg: u32,
    w: usize,
    l: isize,
    id: usize,
    _data: usize,
) -> isize {
    unsafe {
        if msg == WM_NCDESTROY {
            RemoveWindowSubclass(hwnd, Some(menu_frame), id);
        }
        if msg == WM_NCPAINT
            && let Some(theme) = THEME.get()
        {
            let mut bounds = RECT::default();
            let mut client = RECT::default();
            let mut origin = POINT::default();
            if GetWindowRect(hwnd, &mut bounds) != 0
                && GetClientRect(hwnd, &mut client) != 0
                && ClientToScreen(hwnd, &mut origin) != 0
            {
                let dc = GetWindowDC(hwnd);
                if !dc.is_null() {
                    let x = origin.x - bounds.left;
                    let y = origin.y - bounds.top;
                    ExcludeClipRect(dc, x, y, x + client.right, y + client.bottom);
                    let frame = RECT {
                        left: 0,
                        top: 0,
                        right: bounds.right - bounds.left,
                        bottom: bounds.bottom - bounds.top,
                    };
                    SetDCBrushColor(dc, theme.background());
                    FillRect(dc, &frame, GetStockObject(DC_BRUSH));
                    ReleaseDC(hwnd, dc);
                    return 0;
                }
            }
        }
        DefSubclassProc(hwnd, msg, w, l)
    }
}
