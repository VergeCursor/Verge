#![windows_subsystem = "windows"]
mod ui {
    pub mod glass;
    pub mod theme;
    pub mod window;
}
mod config;
mod guide;
#[path = "../../src/setup.rs"]
mod setup;
use config::Config;
use eframe::egui::{self, *};
use std::sync::Arc;
use ui::{glass::*, theme::*, window};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, SMTO_ABORTIFHUNG, SendMessageTimeoutW,
};
fn controller(op: usize) -> usize {
    unsafe {
        let h = FindWindowW(windows_sys::w!("iPadUsbControl"), std::ptr::null());
        if h.is_null() {
            return 0;
        }
        let mut v = 0;
        SendMessageTimeoutW(h, 0x8051, op, 0, SMTO_ABORTIFHUNG, 150, &mut v);
        v
    }
}
struct App {
    guide: guide::Guide,
    glass: Arc<GlassRenderer>,
    backdrop: bool,
    buttons: [MagneticGlass; 12],
    tab: usize,
    light: bool,
    installed: bool,
    preview: bool,
    cfg: Config,
    failed: bool,
    dirty: bool,
    last: std::time::Instant,
    status: usize,
}
fn text(ui: &Ui, x: f32, y: f32, label: &str, n: f32, color: Color32) {
    ui.painter().text(
        pos2(x, y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(n),
        color,
    );
}
fn slider(ui: &Ui, x: f32, r: f32, y: f32, label: &str, v: &mut f64) {
    let colors = palette(ui);
    let volume = label == "iPad volume";
    text(ui, x, y, label, 14., colors.text);
    let rail = (x + 145.)..=(r - 63.);
    let area = Rect::from_min_max(
        pos2(*rail.start() - 6., y - 15.),
        pos2(*rail.end() + 6., y + 15.),
    );
    let a = ui
        .interact(area, ui.scope_id().with(label), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::PointingHand);
    if a.double_clicked() {
        *v = 1.
    } else if let Some(p) = a.interact_pointer_pos() {
        *v = if volume {
            egui::remap_clamp(p.x, rail.clone(), 0.0..=100.).round() as f64 / 100.
        } else {
            (egui::remap_clamp(p.x, rail.clone(), 1.0..=30.).round() as f64) / 10.
        };
    }
    let xx = egui::remap_clamp(
        *v as f32,
        if volume { 0.0..=1. } else { 0.1..=3. },
        rail.clone(),
    );
    let hot = a.hovered() || a.dragged();
    ui.painter().hline(rail.clone(), y, (1., colors.line));
    ui.painter()
        .hline(*rail.start()..=xx, y, (1., colors.muted));
    ui.painter().circle_filled(
        pos2(xx, y),
        if hot { 4. } else { 3. },
        if hot { colors.text } else { colors.muted },
    );
    let display = if volume {
        format!("{:.0}%", *v * 100.)
    } else {
        format!("{:.1}×", v)
    };
    text(ui, r - 48., y, &display, 13., colors.accent);
}
impl eframe::App for App {
    fn clear_color(&self, _: &Visuals) -> [f32; 4] {
        if self.light {
            [0.89, 0.89, 0.89, if self.backdrop { 0.95 } else { 1. }]
        } else if self.backdrop {
            [0.006, 0.006, 0.006, 0.86]
        } else {
            [0.006, 0.006, 0.006, 1.]
        }
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let colors = palette(ui);
        if !self.preview && self.last.elapsed().as_millis() > 400 {
            if !self.dirty
                && !ui.input(|i| i.pointer.primary_down())
                && let Some(current) = Config::load()
            {
                self.cfg.volume = current.volume;
            }
            self.status = controller(0);
            self.last = std::time::Instant::now();
        }
        if self.status == 0 {
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(450));
        if window::settings_requested() {
            self.tab = 2;
        }
        let old = self.cfg;
        let b = ui.available_rect_before_wrap();
        let w = b.width();
        let x = window::inset(w);
        let r = w - x;
        let y = window::bar_height(w) / 2.;
        let wordmark = ui.painter().text(
            pos2(x, y + 4.),
            Align2::LEFT_CENTER,
            "verge.",
            FontId::new(32., FontFamily::Name("logo".into())),
            colors.text,
        );
        text(
            ui,
            wordmark.right() + 18.,
            y,
            match self.status {
                _ if self.guide.visible => "USB   /   Setup",
                1 => "USB   /   Paused",
                2 => "USB   /   Connected",
                _ => "USB   /   Waiting",
            },
            12.,
            colors.muted,
        );
        let bx = w - window::add_offset(w);
        window::title_bar(ui, b, bx - 21.);
        if self.guide.visible {
            ui.painter().hline(x..=r, y * 2., (1., colors.line));
            self.setup_page(ui, x, r, y * 2.);
            return;
        }
        let action = if self.status == 1 { "Resume" } else { "Pause" };
        if self.buttons[0]
            .button(
                ui,
                &self.glass,
                Rect::from_center_size(pos2(bx, y), Vec2::splat(32.)),
                action,
                false,
            )
            .on_hover_text(action)
            .clicked()
        {
            if self.preview {
                self.status = if self.status == 1 { 3 } else { 1 };
            } else {
                self.status = controller(1);
            }
        }
        let top = y * 2.;
        ui.painter().hline(x..=r, top, (1., colors.line));
        let gap = 10.;
        let width = (r - x - 2. * gap) / 3.;
        for (i, label) in ["Pointer", "Sharing", "App settings"].iter().enumerate() {
            let rect = Rect::from_min_size(
                pos2(x + i as f32 * (width + gap), top + 15.),
                vec2(width, 34.),
            );
            if self.buttons[i + 7]
                .button(ui, &self.glass, rect, label, self.tab == i)
                .clicked()
            {
                self.tab = i;
            }
        }
        let top = top + 59.;
        match self.tab {
            0 => {
                text(ui, x, top + 32., "iPad position", 20., colors.text);
                let portrait = self.cfg.height > self.cfg.width;
                if self.buttons[5]
                    .button(
                        ui,
                        &self.glass,
                        Rect::from_center_size(pos2(r - 55., top + 32.), vec2(110., 30.)),
                        if portrait { "Portrait" } else { "Landscape" },
                        false,
                    )
                    .on_hover_text("Swap the movement axes for device orientation")
                    .clicked()
                {
                    std::mem::swap(&mut self.cfg.width, &mut self.cfg.height);
                }
                let width = (r - x - 36.) / 4.;
                for (i, label) in ["Left", "Top", "Right", "Bottom"].iter().enumerate() {
                    let edge = [1, 3, 0, 2][i];
                    let selected = self.cfg.edge == edge;
                    let rect = Rect::from_center_size(
                        pos2(x + width / 2. + i as f32 * (width + 12.), top + 83.),
                        vec2(width, 34.),
                    );
                    if self.buttons[i + 1]
                        .button(ui, &self.glass, rect, label, selected)
                        .clicked()
                    {
                        self.cfg.edge = edge;
                    }
                    if selected {
                        ui.painter().hline(
                            rect.center().x - 12.0..=rect.center().x + 12.,
                            rect.bottom() + 5.,
                            (1.5, colors.text),
                        );
                    }
                }
                slider(ui, x, r, top + 145., "Cursor speed", &mut self.cfg.speed);
                slider(ui, x, r, top + 188., "Scroll speed", &mut self.cfg.scroll);

                toggle(
                    ui,
                    x,
                    r,
                    top + 233.,
                    "Reverse scrolling",
                    &mut self.cfg.reverse,
                    true,
                );
                text(
                    ui,
                    x,
                    top + 281.,
                    "F12 returns to Windows",
                    13.,
                    colors.muted,
                );
                if self.buttons[6]
                    .button(
                        ui,
                        &self.glass,
                        Rect::from_center_size(pos2(r - 59., top + 281.), vec2(118., 32.)),
                        "Reset pointer",
                        false,
                    )
                    .clicked()
                {
                    self.cfg = Config {
                        edge: 0,
                        speed: 1.,
                        scroll: 1.,
                        reverse: false,
                        width: 1366.,
                        height: 1024.,
                        ..self.cfg
                    };
                }
            }
            1 => {
                text(ui, x, top + 32., "Clipboard", 20., colors.text);
                toggle(
                    ui,
                    x,
                    r,
                    top + 69.,
                    "Share copied items both ways",
                    &mut self.cfg.clipboard,
                    self.installed,
                );
                text(
                    ui,
                    x,
                    top + 97.,
                    if self.cfg.pause_sharing {
                        "Includes sensitive text. Pausing input stops sharing."
                    } else {
                        "Includes sensitive text. Sharing stays on while input is paused."
                    },
                    13.,
                    colors.muted,
                );
                ui.painter().hline(x..=r, top + 122., (1., colors.line));
                text(ui, x, top + 151., "Audio", 20., colors.text);
                toggle(
                    ui,
                    x,
                    r,
                    top + 187.,
                    "Play through Windows",
                    &mut self.cfg.audio,
                    self.installed,
                );
                let mut gain = self.cfg.volume as f64 / 100.;
                slider(ui, x, r, top + 227., "iPad volume", &mut gain);
                self.cfg.volume = (gain * 100.).round() as u8;
                text(
                    ui,
                    x,
                    top + 262.,
                    "Keep the iPad speaker at zero. Volume buttons can briefly",
                    13.,
                    colors.muted,
                );
                text(
                    ui,
                    x,
                    top + 282.,
                    "play sound aloud before the app lowers it again.",
                    13.,
                    colors.muted,
                );
            }
            _ => {
                text(ui, x, top + 31., "Appearance", 14., colors.text);
                for (i, label) in ["Dark", "Light"].iter().enumerate() {
                    let rect = Rect::from_min_size(
                        pos2(r - 140. + i as f32 * 74., top + 17.),
                        vec2(66., 28.),
                    );
                    if self.buttons[10 + i]
                        .button(ui, &self.glass, rect, label, self.light == (i == 1))
                        .clicked()
                    {
                        self.light = i == 1;
                        ui.ctx().set_theme(if self.light {
                            Theme::Light
                        } else {
                            Theme::Dark
                        });
                        if !self.preview {
                            self.failed = std::fs::write(asset("appearance.conf"), label).is_err();
                        }
                    }
                }
                ui.painter().hline(x..=r, top + 59., (1., colors.line));
                toggle(
                    ui,
                    x,
                    r,
                    top + 83.,
                    "Start with input paused",
                    &mut self.cfg.start_paused,
                    true,
                );
                toggle(
                    ui,
                    x,
                    r,
                    top + 114.,
                    "Pause clipboard and audio with input",
                    &mut self.cfg.pause_sharing,
                    true,
                );
                toggle(
                    ui,
                    x,
                    r,
                    top + 145.,
                    "Use Ctrl as Command on iPad",
                    &mut self.cfg.ctrl_command,
                    true,
                );
                toggle(
                    ui,
                    x,
                    r,
                    top + 176.,
                    "Hide iPad on-screen keyboard",
                    &mut self.cfg.hide_keyboard,
                    true,
                );
                if self.cfg.hide_keyboard {
                    text(
                        ui,
                        x,
                        top + 199.,
                        "Blue outline? Check Full Keyboard Access on iPad.",
                        12.,
                        colors.muted,
                    );
                    ui.interact(
                        Rect::from_min_max(pos2(x, top + 191.), pos2(r, top + 212.)),
                        ui.scope_id().with("keyboard_focus_help"),
                        Sense::hover(),
                    ).on_hover_text(
                        "To keep the keyboard hidden without the outline, turn off Full Keyboard Access in iPad Settings > Accessibility > Keyboards & Typing. If you use it for navigation, leave it on and turn off keyboard hiding in Verge instead."
                    );
                }
                ui.painter().hline(x..=r, top + 214., (1., colors.line));
                text(ui, x, top + 236., "Connection", 15., colors.text);
                if self.buttons[1]
                    .button(
                        ui,
                        &self.glass,
                        Rect::from_min_size(pos2(r - 112., top + 220.), vec2(112., 28.)),
                        "Setup guide",
                        false,
                    )
                    .clicked()
                {
                    self.guide.visible = true;
                }
                let help = setup::hint(if self.preview {
                    setup::NO_DEVICE
                } else {
                    controller(3)
                });
                text(ui, x, top + 261., help, 13., colors.text);
                text(
                    ui,
                    x,
                    top + 285.,
                    if self.installed {
                        "Audio and clipboard support installed"
                    } else {
                        "Install sharing with build.ps1 -WithSync"
                    },
                    13.,
                    colors.muted,
                );
            }
        }
        let footer = if self.failed {
            "Could not save settings"
        } else if self.preview {
            "Preview only"
        } else if self.tab == 1 && !self.installed {
            "Install the full build to enable sharing"
        } else if self.status == 3 {
            if self.tab == 2 {
                "Waiting for iPad"
            } else {
                "Waiting for iPad   /   See App settings for help"
            }
        } else if self.status == 1 {
            if self.cfg.sharing_enabled(true) {
                "Input paused   /   Sharing stays on"
            } else if self.cfg.pause_sharing {
                "Input and sharing paused"
            } else {
                "Input paused"
            }
        } else {
            "USB connected"
        };
        ui.painter().hline(x..=r, top + 312., (1., colors.line));
        ui.painter().circle_filled(
            pos2(x + 4., top + 338.),
            3.5,
            if self.status == 2 {
                colors.accent
            } else {
                colors.muted
            },
        );
        text(ui, x + 17., top + 338., footer, 13., colors.muted);
        if self.preview {
            return;
        }
        if old != self.cfg {
            self.dirty = true;
        }
        if self.dirty && !ui.input(|i| i.pointer.primary_down()) {
            self.failed = config::save(self.cfg).is_err();
            if !self.failed {
                controller(2);
            }
            self.dirty = false;
        }
    }
}
fn main() -> eframe::Result<()> {
    let preview = std::env::args().any(|a| a == "--preview");
    eframe::run_native(
        if preview {
            "Verge Cursor Preview"
        } else {
            "Verge Cursor"
        },
        window::create_window_options(),
        Box::new(move |ctx| {
            let light = std::fs::read_to_string(asset("appearance.conf"))
                .is_ok_and(|s| s.trim() == "Light");

            apply_theme(&ctx.egui_ctx, light);
            let mut guide = guide::Guide::default();
            guide.visible = std::env::args().any(|a| a == "--setup")
                || (!preview && asset("installed.flag").is_file() && !asset("setup.done").exists());
            Ok(Box::new(App {
                guide,
                glass: Arc::new(GlassRenderer::new(
                    ctx.gl.as_ref().ok_or("Glow unavailable")?,
                )?),
                backdrop: window::apply_backdrop(ctx),
                buttons: Default::default(),
                cfg: if preview {
                    Config::parse("")
                } else {
                    Config::load()
                }
                .ok_or("Invalid config")?,
                failed: false,
                dirty: false,
                status: if preview { 3 } else { controller(0) },
                preview,
                tab: if std::env::args().any(|a| a == "--settings") {
                    2
                } else {
                    0
                },
                light,
                installed: guide::python().is_file() && asset("..").join("bridge.py").is_file(),
                last: std::time::Instant::now(),
            }))
        }),
    )
}

fn toggle(ui: &Ui, x: f32, r: f32, y: f32, label: &str, value: &mut bool, available: bool) {
    let c = palette(ui);
    let enabled = available || *value;
    let area = Rect::from_min_max(pos2(x, y - 15.), pos2(r, y + 15.));
    let response = ui
        .interact(area, ui.scope_id().with(label), Sense::click())
        .on_hover_cursor(if enabled {
            CursorIcon::PointingHand
        } else {
            CursorIcon::NotAllowed
        });
    if response.clicked() && enabled {
        *value = !*value;
    }
    text(ui, x, y, label, 14., if enabled { c.text } else { c.muted });
    let progress = ui.ctx().animate_bool(response.id, *value);
    ui.painter().rect_filled(
        Rect::from_center_size(pos2(r - 19., y), vec2(38., 21.)),
        11.,
        if *value { c.accent } else { c.line },
    );
    ui.painter().circle_filled(
        pos2(r - 27. + 16. * progress, y),
        7.5,
        if *value {
            if ui.visuals().dark_mode {
                Color32::BLACK
            } else {
                Color32::WHITE
            }
        } else {
            c.muted
        },
    );
}
