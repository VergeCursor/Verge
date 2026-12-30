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

pub const DISCOVERY: usize = 11;
pub const SESSION: usize = 12;
pub const MOUSE_BUSY: usize = 13;
pub const KEYBOARD: usize = 14;
pub const GESTURES: usize = 15;
pub const REGISTER: usize = 16;
pub const VERIFY: usize = 17;

pub fn hint(stage: usize) -> &'static str {
    match stage {
        READY => "USB input is ready.",
        SERVICE => "Check Apple Mobile Device Service on Windows.",
        NO_DEVICE => "Connect one iPad over USB and unlock it.",
        MULTIPLE => "Disconnect other Apple USB devices.",
        TRUST => "Unlock your iPad and trust this computer.",
        DEVELOPER => "Check Developer Mode and the USB tunnel.",
        HID => "iPadOS did not advertise Universal HID.",
        DISCOVERY => "Could not list services inside the USB tunnel.",
        SESSION => "The iPad input service did not respond.",
        MOUSE_BUSY => "Close other input tools and restart the iPad.",
        KEYBOARD => "The required keyboard interface is missing.",
        GESTURES => "The required gesture interface is missing.",
        REGISTER => "The iPad did not accept the virtual mouse.",
        VERIFY => "The virtual mouse did not stay connected.",
        WRONG_MODEL => "Connected device is not an iPad.",

        _ => "Connect one trusted iPad with a USB data cable.",
    }
}
