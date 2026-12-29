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
        let mut pt = POINT::default();
        if GetCursorPos(&mut pt) == 0 {
            return;
        }
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        let toggle = if PAUSE.load(SeqCst) {
            windows_sys::w!("&Resume")
        } else {
            windows_sys::w!("&Pause")
        };
        AppendMenuW(menu, MF_STRING, OPEN, windows_sys::w!("&Open Verge Cursor"));
        AppendMenuW(menu, MF_STRING, TOGGLE, toggle);
        AppendMenuW(menu, MF_STRING, SETTINGS, windows_sys::w!("&Settings"));
        AppendMenuW(menu, MF_SEPARATOR, 0, null_mut());
        AppendMenuW(menu, MF_STRING, QUIT, windows_sys::w!("&Quit"));
        SetForegroundWindow(hwnd);
        let action = TrackPopupMenu(
            menu,
            TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
            pt.x,
            pt.y,
            0,
            hwnd,
            null_mut(),
        );
        DestroyMenu(menu);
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
