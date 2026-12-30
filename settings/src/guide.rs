use super::*;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};

#[derive(Default)]
pub struct Guide {
    pub visible: bool,
    child: Option<Child>,
    result: Option<i32>,
    page: usize,
    reconnect: Option<std::time::Instant>,
}

pub fn python() -> std::path::PathBuf {
    let root = asset("..");
    let bundled = root.join("runtime/python.exe");
    if bundled.is_file() {
        bundled
    } else {
        root.join(".venv/Scripts/python.exe")
    }
}

impl Guide {
    fn prepare(&mut self, action: &str) {
        self.reconnect = None;
        let root = asset("..");
        match Command::new(python())
            .arg("-B")
            .arg(root.join("prepare_ipad.py"))
            .arg(action)
            .current_dir(root)
            .creation_flags(0x08000000)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(child) => self.child = Some(child),
            Err(_) => self.result = Some(15),
        }
    }
    fn poll(&mut self) {
        if let Some(child) = &mut self.child {
            match child.try_wait() {
                Ok(None) => return,
                Ok(Some(code)) => self.result = code.code(),
                Err(_) => self.result = Some(14),
            }
            self.child = None;
            if self.result == Some(0) {
                self.reconnect = Some(std::time::Instant::now());
                controller(5);
            }
        }
    }
}
const RECONNECT_LIMIT: std::time::Duration = std::time::Duration::from_secs(25);

fn reconnect_message(
    stage: usize,
    elapsed: std::time::Duration,
) -> (&'static str, [&'static str; 4], &'static str) {
    if elapsed < RECONNECT_LIMIT {
        return (
            "Connecting input",
            [
                "The developer image is present. Checking the USB tunnel",
                "and the keyboard and pointer services on this iPad.",
                "Keep the iPad unlocked. No cable change is needed.",
                "This check takes up to 25 seconds.",
            ],
            "",
        );
    }
    let (title, suggestion) = match stage {
        setup::DEVELOPER => (
            "USB-08   Tunnel unavailable",
            "Quit other iPad tools, reconnect and retry.",
        ),
        setup::HID => (
            "USB-09   Input service missing",
            "Restart the iPad, unlock it and retry setup.",
        ),
        setup::DISCOVERY => (
            "USB-11   Discovery failed",
            "Quit other iPad tools and reconnect the cable.",
        ),
        setup::SESSION => (
            "USB-12   Input not responding",
            "Unlock the iPad and retry with a direct USB cable.",
        ),
        setup::MOUSE_BUSY => (
            "USB-13   Mouse already in use",
            "Close other input tools before retrying.",
        ),
        setup::KEYBOARD => (
            "USB-14   Keyboard unavailable",
            "Restart the iPad and run setup again.",
        ),
        setup::REGISTER => (
            "USB-16   Mouse setup failed",
            "Close other input tools and retry.",
        ),
        setup::VERIFY => (
            "USB-17   Mouse disconnected",
            "Check the cable and reconnect directly to the PC.",
        ),
        _ => ("Connection unavailable", "Reconnect the iPad and retry."),
    };
    (
        title,
        [
            "The image is present, but input is not ready.",
            setup::hint(stage),
            suggestion,
            "If this repeats, share the USB code and iPadOS version.",
        ],
        "Retry connection",
    )
}

impl App {
    pub fn setup_page(&mut self, ui: &mut Ui, x: f32, r: f32, top: f32) {
        self.guide.poll();
        let colors = palette(ui);
        let stage = if self.preview {
            [
                setup::SERVICE,
                setup::NO_DEVICE,
                setup::TRUST,
                setup::DEVELOPER,
                setup::READY,
            ][self.guide.page]
        } else {
            controller(3)
        };
        if !self.preview
            && self.guide.child.is_none()
            && matches!(
                stage,
                setup::NO_DEVICE
                    | setup::MULTIPLE
                    | setup::WRONG_MODEL
                    | setup::TRUST
                    | setup::BASIC
                    | setup::READY
            )
        {
            self.guide.result = None;
            self.guide.reconnect = None;
        }
        let step = setup_step(stage);
        let width = (r - x - 24.) / 5.;
        for i in 0..5 {
            let left = x + i as f32 * (width + 6.);
            ui.painter().rect_filled(
                Rect::from_min_size(pos2(left, top + 24.), vec2(width, 3.)),
                2.,
                if i <= step {
                    colors.accent
                } else {
                    colors.line
                },
            );
        }
        text(
            ui,
            x,
            top + 58.,
            &format!("SETUP   /   {} OF 5", step + 1),
            12.,
            colors.accent,
        );
        let busy = self.guide.child.is_some();
        let (title, lines, action) = match stage {
            setup::SERVICE => (
                "Install Apple Devices",
                [
                    "Get Apple Devices from the Microsoft Store.",
                    "Open it once, then return here. If already installed,",
                    "restart Apple Mobile Device Service or restart Windows.",
                    "This page updates automatically.",
                ],
                "Get Apple Devices",
            ),
            setup::MULTIPLE => (
                "Connect just one iPad",
                [
                    "Unplug other iPhones and iPads from this computer.",
                    "Leave the iPad you want to control connected.",
                    "We will check again automatically.",
                    "",
                ],
                "",
            ),
            setup::WRONG_MODEL => (
                "Use an iPad",
                [
                    "Disconnect the current Apple device.",
                    "Connect your iPad with a USB data cable.",
                    "Unlock it and keep the screen on.",
                    "",
                ],
                "",
            ),
            setup::NO_DEVICE => (
                "Connect your iPad",
                [
                    "Use a USB cable that supports data, then unlock the iPad.",
                    "Check that it appears in Apple Devices on Windows.",
                    "If it only charges, try another cable or USB port.",
                    "Keep just one Apple mobile device connected.",
                ],
                "",
            ),
            setup::TRUST => (
                "Trust this computer",
                [
                    "Select the iPad in Apple Devices and choose Trust.",
                    "Tap Trust on your iPad and enter your passcode there.",
                    "Only trust a computer you control.",
                    "If no prompt appears, unlock and reconnect the iPad.",
                ],
                "Get Apple Devices",
            ),
            setup::BASIC => (
                "Pointer and keyboard connected",
                [
                    "This iPad does not offer the gesture service.",
                    "Use the touchscreen to scroll. Mouse movement,",
                    "clicks and typing are enabled after setup.",
                    "Press F12 to return to Windows and pause.",
                ],
                "Finish setup",
            ),
            setup::READY => (
                "Your iPad is connected",
                [
                    "Choose the iPad position in Pointer. The default is right.",
                    "Move past that edge of your main display to cross over.",
                    "Press F12 to return to Windows and pause control.",
                    "Clipboard and audio are optional in Sharing.",
                ],
                "Finish setup",
            ),
            _ if busy && self.guide.result != Some(11) => (
                "Checking Developer Mode",
                [
                    "Keep your iPad connected and unlocked.",
                    "Verge asks iPadOS to show the switch if needed.",
                    "Only you can enable it on the iPad.",
                    "",
                ],
                "",
            ),
            _ if busy => (
                "Preparing your iPad",
                [
                    "Keep the iPad connected and unlocked.",
                    "The first download can take several minutes.",
                    "Leave this window open while setup finishes.",
                    "",
                ],
                "",
            ),
            _ => match self.guide.result {
                Some(10) => (
                    "Enable Developer Mode",
                    [
                        "Open Settings > Privacy & Security > Developer Mode.",
                        "This reduces device security. Enable only if you agree.",
                        "Restart, unlock and tap Enable. Enter your passcode.",
                        "Reconnect the iPad and click Check again.",
                    ],
                    "Check again",
                ),
                Some(16) => (
                    "Check the switch on iPad",
                    [
                        "Open Settings > Privacy & Security > Developer Mode.",
                        "Enabling it reduces security. Restart and confirm on iPad.",
                        "Verge could not read the status. Reconnect and retry.",
                        "If this repeats, this version may be unsupported.",
                    ],
                    "Check again",
                ),
                Some(11) => (
                    "Mount the developer image",
                    [
                        "Get the matching image from the DeveloperDiskImage",
                        "repository on GitHub and request signing from Apple.",
                        "This uses your internet connection and device identifiers.",
                        "You may need this step again after an iPad restart.",
                    ],
                    "Download and mount",
                ),
                Some(12) => (
                    "Update iPadOS",
                    [
                        "This setup path requires iPadOS 17 or later.",
                        "Check Settings > General > Software Update.",
                        "Service availability varies by model and OS version.",
                        "",
                    ],
                    "Check again",
                ),
                Some(0) => reconnect_message(
                    stage,
                    self.guide
                        .reconnect
                        .map(|t| t.elapsed())
                        .unwrap_or(RECONNECT_LIMIT),
                ),
                Some(15) => (
                    "Setup files are missing",
                    [
                        "Repair the app using the original installer.",
                        "For a source build, install the optional sync environment.",
                        "Then return here to check the device.",
                        "",
                    ],
                    "Try again",
                ),
                Some(13) | Some(14) => (
                    "Setup needs another try",
                    [
                        "Unlock and reconnect the iPad. Confirm trust and check",
                        "Developer Mode under Settings > Privacy & Security.",
                        "Check internet access. The image may not yet support",
                        "this iPadOS version. No existing image was replaced.",
                    ],
                    "Try again",
                ),
                _ => (
                    "Find Developer Mode",
                    [
                        "New iPads may hide Developer Mode until requested.",
                        "Click below, then open Settings > Privacy & Security.",
                        "Turning it on reduces security and requires a restart.",
                        "This button only checks and reveals the switch.",
                    ],
                    "Show Developer Mode",
                ),
            },
        };
        text(ui, x, top + 103., title, 23., colors.text);
        for (i, line) in lines.iter().enumerate() {
            text(ui, x, top + 153. + i as f32 * 27., line, 14., colors.muted);
        }
        let action = if self.preview && step < 4 {
            "Next preview"
        } else {
            action
        };
        let mut finish = false;
        if !action.is_empty()
            && !busy
            && self.buttons[1]
                .button(
                    ui,
                    &self.glass,
                    Rect::from_min_size(pos2(x, top + 288.), vec2(183., 36.)),
                    action,
                    true,
                )
                .clicked()
        {
            if step == 4 {
                finish = true;
            } else if self.preview {
                self.guide.page += 1;
            } else if step == 0 || step == 2 {
                ui.ctx().open_url(egui::OpenUrl::new_tab(
                    "https://apps.microsoft.com/detail/9np83lwlpz9k",
                ));
            } else {
                if self.guide.result == Some(0) {
                    controller(5);
                }
                self.guide.prepare(if self.guide.result == Some(11) {
                    "mount"
                } else {
                    "check"
                });
            }
        }
        if step != 4
            && !busy
            && self.buttons[2]
                .button(
                    ui,
                    &self.glass,
                    Rect::from_min_size(pos2(r - 135., top + 288.), vec2(135., 36.)),
                    "Open settings",
                    false,
                )
                .clicked()
        {
            finish = true;
        }
        if finish {
            if !self.preview && std::fs::write(asset("setup.done"), "1").is_err() {
                self.failed = true;
            } else {
                if !self.preview {
                    controller(4);
                }
                self.guide = Guide::default();
                self.tab = 0;
                self.failed = false;
            }
        }
        ui.painter().hline(x..=r, top + 354., (1., colors.line));
        text(
            ui,
            x,
            top + 383.,
            if self.failed {
                "Could not save setup. Check folder permissions."
            } else if self.preview {
                "Preview only. No device actions will run."
            } else {
                "Reopen this guide anytime from App settings."
            },
            13.,
            colors.muted,
        );
    }
}

#[test]
fn post_mount_wait_is_bounded_and_reports_the_last_failure() {
    for stage in [
        setup::DEVELOPER,
        setup::HID,
        setup::DISCOVERY,
        setup::SESSION,
        setup::MOUSE_BUSY,
        setup::KEYBOARD,
        setup::REGISTER,
        setup::VERIFY,
    ] {
        let (_, _, action) = reconnect_message(stage, std::time::Duration::ZERO);
        assert!(action.is_empty());
        let (title, lines, action) = reconnect_message(stage, RECONNECT_LIMIT);
        assert!(title.starts_with(&format!("USB-{stage:02}")));
        assert_eq!(lines[1], setup::hint(stage));
        assert_eq!(action, "Retry connection");
    }
}

fn setup_step(stage: usize) -> usize {
    match stage {
        setup::SERVICE => 0,
        setup::NO_DEVICE | setup::MULTIPLE | setup::WRONG_MODEL => 1,
        setup::TRUST => 2,
        setup::READY | setup::BASIC => 4,
        _ => 3,
    }
}
#[test]
fn basic_input_finishes_setup_without_a_gesture_service() {
    assert_eq!(setup_step(setup::READY), 4);
    assert_eq!(setup_step(setup::BASIC), 4);
    assert_eq!(setup_step(setup::REGISTER), 3);
    assert_eq!(setup_step(setup::VERIFY), 3);
}
