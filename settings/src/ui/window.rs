use eframe::NativeOptions;
use eframe::egui::ViewportBuilder;

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use window_vibrancy::apply_acrylic;
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    UI::{
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::{
            GWL_STYLE, GetWindowLongW, STYLESTRUCT, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
            SWP_NOSIZE, SWP_NOZORDER, SetWindowLongW, SetWindowPos, WM_NCDESTROY, WM_STYLECHANGING,
            WS_CAPTION,
        },
    },
};
use windows_sys::Win32::{Graphics::Dwm::DwmExtendFrameIntoClientArea, UI::Controls::MARGINS};

pub fn inset(width: f32) -> f32 {
    if width < 500. { 18. } else { 26. }
}
pub fn bar_height(width: f32) -> f32 {
    2. * inset(width) + BUTTON_SIZE
}
pub const BUTTON_SIZE: f32 = 32.;

const STEP: f32 = 40.;
pub fn add_offset(width: f32) -> f32 {
    bar_height(width) / 2. + 3. * STEP
}

// winit reapplies the caption style on state changes, even for undecorated
// windows. Keep the resize frame and system menu, but let Jade draw the caption.
unsafe extern "system" fn caption_filter(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    id: usize,
    _: usize,
) -> LRESULT {
    if msg == windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 82 {
        SETTINGS_REQUEST.store(true, std::sync::atomic::Ordering::Relaxed);
        return 0;
    }
    if msg == WM_STYLECHANGING && w as i32 == GWL_STYLE && l != 0 {
        // Windows supplies a writable STYLESTRUCT for the duration of this message.
        unsafe {
            (*(l as *mut STYLESTRUCT)).styleNew &= !WS_CAPTION;
        }
    } else if msg == WM_NCDESTROY {
        unsafe {
            RemoveWindowSubclass(hwnd, Some(caption_filter), id);
        }
    }
    unsafe { DefSubclassProc(hwnd, msg, w, l) }
}

static SETTINGS_REQUEST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn settings_requested() -> bool {
    SETTINGS_REQUEST.swap(false, std::sync::atomic::Ordering::Relaxed)
}
fn hide_caption(hwnd: HWND) {
    // Called on the owning thread during window creation.
    unsafe {
        SetWindowSubclass(hwnd, Some(caption_filter), 1, 0);
        let style = GetWindowLongW(hwnd, GWL_STYLE);
        SetWindowLongW(hwnd, GWL_STYLE, style & !(WS_CAPTION as i32));
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
        );
    }
}

pub fn create_window_options() -> NativeOptions {
    NativeOptions {
        viewport: ViewportBuilder::default()
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../../../installer/tray.png"))
                    .expect("embedded Verge icon"),
            )
            .with_transparent(true)
            .with_decorations(false)
            .with_inner_size([536.0, 522.0])
            .with_min_inner_size([492.0, 510.0]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    }
}

pub fn apply_backdrop(context: &eframe::CreationContext<'_>) -> bool {
    let Ok(handle) = context.window_handle() else {
        return false;
    };

    let RawWindowHandle::Win32(window) = handle.as_raw() else {
        return false;
    };

    hide_caption(window.hwnd.get() as _);
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
    };
    let corner = DWMWCP_ROUND;
    unsafe {
        DwmSetWindowAttribute(
            window.hwnd.get() as _,
            DWMWA_WINDOW_CORNER_PREFERENCE as _,
            (&corner as *const i32).cast(),
            std::mem::size_of_val(&corner) as _,
        );
    }
    let margins = MARGINS {
        cxLeftWidth: -1,
        cxRightWidth: -1,
        cyTopHeight: -1,
        cyBottomHeight: -1,
    };

    let result = unsafe { DwmExtendFrameIntoClientArea(window.hwnd.get() as _, &margins) };

    if result < 0 {
        return false;
    }

    apply_acrylic(context, Some((128, 128, 128, 160))).is_ok()
}

use eframe::egui::{self, CursorIcon, ResizeDirection as Edge, ViewportCommand as Cmd, pos2, vec2};

pub fn title_bar(ui: &egui::Ui, bounds: egui::Rect, drag_end: f32) {
    let ctx = ui.ctx();
    let (pointer, pressed, click, double, max) = ui.input(|i| {
        (
            i.pointer.interact_pos(),
            i.pointer.primary_pressed(),
            i.pointer.primary_clicked(),
            i.pointer
                .button_double_clicked(egui::PointerButton::Primary),
            i.viewport().maximized.unwrap_or(false),
        )
    });
    let resize = pointer.filter(|_| !max).and_then(|p| {
        let x = p.x - bounds.left();
        let y = p.y - bounds.top();
        let w = bounds.width() - x;
        let h = bounds.height() - y;
        if x < 9. && y < 9. {
            Some((Edge::NorthWest, CursorIcon::ResizeNwSe))
        } else if w < 9. && y < 9. {
            Some((Edge::NorthEast, CursorIcon::ResizeNeSw))
        } else if x < 9. && h < 9. {
            Some((Edge::SouthWest, CursorIcon::ResizeNeSw))
        } else if w < 9. && h < 9. {
            Some((Edge::SouthEast, CursorIcon::ResizeNwSe))
        } else if x < 5. {
            Some((Edge::West, CursorIcon::ResizeHorizontal))
        } else if w < 5. {
            Some((Edge::East, CursorIcon::ResizeHorizontal))
        } else if y < 5. {
            Some((Edge::North, CursorIcon::ResizeVertical))
        } else if h < 5. {
            Some((Edge::South, CursorIcon::ResizeVertical))
        } else {
            None
        }
    });
    if let Some((edge, cursor)) = resize {
        ctx.set_cursor_icon(cursor);
        if pressed {
            ctx.send_viewport_cmd(Cmd::BeginResize(edge));
        }
    }
    let y = bounds.top() + bar_height(bounds.width()) / 2.;
    let pen = ui.painter();
    if resize.is_none()
        && pointer
            .is_some_and(|p| p.x < drag_end && p.y < bounds.top() + bar_height(bounds.width()))
    {
        if double {
            ctx.send_viewport_cmd(Cmd::Maximized(!max));
        } else if pressed {
            ctx.send_viewport_cmd(Cmd::StartDrag);
        }
    }
    for n in 0..3 {
        let c = pos2(
            bounds.right() - inset(bounds.width()) - BUTTON_SIZE / 2. - n as f32 * STEP,
            y,
        );
        let rect = egui::Rect::from_center_size(c, egui::Vec2::splat(BUTTON_SIZE));
        let hot = resize.is_none() && pointer.is_some_and(|p| rect.contains(p));
        if hot {
            pen.rect_filled(
                rect,
                6.,
                if n == 0 {
                    egui::Color32::from_gray(65)
                } else {
                    super::theme::palette(ui).line
                },
            );
            if click {
                ctx.send_viewport_cmd(match n {
                    0 => Cmd::Close,
                    1 => Cmd::Maximized(!max),
                    _ => Cmd::Minimized(true),
                });
            }
        }
        let colors = super::theme::palette(ui);
        let stroke = (
            1.2,
            if hot && n == 0 {
                egui::Color32::WHITE
            } else {
                colors.muted
            },
        );
        match n {
            0 => {
                for d in [vec2(4.5, 4.5), vec2(4.5, -4.5)] {
                    pen.line_segment([c - d, c + d], stroke);
                }
            }
            1 => {
                let r = egui::Rect::from_center_size(c, vec2(10., 10.));
                if max {
                    pen.rect_stroke(
                        egui::Rect::from_min_max(r.min + vec2(0., 2.), r.max - vec2(2., 0.)),
                        1.,
                        stroke,
                        egui::StrokeKind::Middle,
                    );
                    pen.add(egui::Shape::line(
                        vec![r.min + vec2(2., 0.), r.right_top(), r.max - vec2(0., 2.)],
                        stroke,
                    ));
                } else {
                    pen.rect_stroke(r, 1., stroke, egui::StrokeKind::Middle);
                }
            }
            _ => {
                pen.line_segment([c - vec2(5., 0.), c + vec2(5., 0.)], stroke);
            }
        }
    }
}

#[cfg(test)]
#[test]
fn native_caption_stays_hidden_after_style_changes() {
    use std::ptr::null_mut;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, WS_OVERLAPPEDWINDOW, WS_THICKFRAME,
    };
    let class: Vec<_> = "STATIC".encode_utf16().chain([0]).collect();
    // A hidden test window exercises real WM_STYLECHANGING notifications.
    unsafe {
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            std::ptr::null(),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            640,
            460,
            null_mut(),
            null_mut(),
            null_mut(),
            std::ptr::null(),
        );
        assert!(!hwnd.is_null());
        hide_caption(hwnd);
        let first = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        SetWindowLongW(hwnd, GWL_STYLE, WS_OVERLAPPEDWINDOW as i32);
        let second = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        DestroyWindow(hwnd);
        for style in [first, second] {
            assert_eq!(style & WS_CAPTION, 0);
            assert_ne!(style & WS_THICKFRAME, 0);
        }
    }
}
