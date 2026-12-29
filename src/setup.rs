//! Stable numeric codes passed from the tray process to the settings window.
//! Keep the diagnostics free of device identifiers and raw USB errors.
pub const READY: usize = 2;
pub const SERVICE: usize = 4;
pub const NO_DEVICE: usize = 5;
pub const MULTIPLE: usize = 6;
pub const TRUST: usize = 7;
pub const DEVELOPER: usize = 8;
pub const HID: usize = 9;
pub const WRONG_MODEL: usize = 10;

pub fn hint(stage: usize) -> &'static str {
    match stage {
        READY => "USB input is ready.",
        SERVICE => "Check Apple Mobile Device Service on Windows.",
        NO_DEVICE => "Connect one iPad over USB and unlock it.",
        MULTIPLE => "Disconnect other Apple USB devices.",
        TRUST => "Unlock your iPad and trust this computer.",
        DEVELOPER => "Check Developer Mode and the developer image.",
        HID => "Check iPadOS compatibility and restart the connection.",
        WRONG_MODEL => "Connected device is not an iPad.",

        _ => "Connect one trusted iPad with a USB data cable.",
    }
}
