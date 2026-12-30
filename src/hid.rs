use super::Result;
use idevice::{
    ReadWrite, RemoteXpcClient, xpc,
    xpc::{Dictionary, XPCObject as X},
};

pub const MOUSE: u64 = 0x702;
pub const KEYS: u64 = 0x200;
const EXTERNAL_KEYS: u64 = 0x100002001;
pub fn check_surfaces(before: &[(u64, String)]) -> std::result::Result<bool, usize> {
    if before.iter().any(|s| s.0 == MOUSE) {
        return Err(crate::setup::MOUSE_BUSY);
    }
    if !before
        .iter()
        .any(|s| s.0 == KEYS && s.1 == "CoreDevice keyboard")
    {
        return Err(crate::setup::KEYBOARD);
    }
    // iPad13,18 on 26.7.3 exposes Universal HID without the gesture device.
    // Gesture reports must never be sent to a missing interface.
    Ok(before.iter().any(|s| s.0 == crate::GESTURE))
}

pub struct Hid {
    pub client: RemoteXpcClient<Box<dyn ReadWrite>>,
    keyboard_owned: bool,
    pub gestures: bool,
}

fn request(payload: X) -> X {
    xpc!({"messageType":"Request","featureIdentifier":"com.apple.coredevice.feature.remote.universalhidservice","payload":payload})
}
impl Hid {
    pub async fn list(&mut self) -> Result<Vec<(u64, String)>> {
        self.client
            .send_object(
                request(xpc!({"connectedServices": X::Dictionary(Dictionary::new())})),
                true,
            )
            .await?;
        let v = self.client.recv().await?;
        let services = v
            .as_dictionary()
            .and_then(|d| d.get("connectedServices"))
            .and_then(|v| v.as_array())
            .ok_or("Missing surfaces")?;
        Ok(services
            .iter()
            .filter_map(|s| {
                let d = s.as_dictionary()?;
                Some((
                    d.get("_ServiceID")?.as_unsigned_integer()?,
                    d.get("Product")?.as_string()?.to_owned(),
                ))
            })
            .collect())
    }
}

impl Hid {
    pub fn new(client: RemoteXpcClient<Box<dyn ReadWrite>>) -> Self {
        Self {
            client,
            keyboard_owned: false,
            gestures: false,
        }
    }
    async fn create_service(
        &mut self,
        id: u64,
        product: &str,
        usage: u64,
        vid: i64,
        pid: i64,
        desc: Vec<u8>,
    ) -> Result<bool> {
        let usage_i = usage as i64;
        let create = xpc!({"createService":{"_0":{
            "_ServiceID":id,"PrimaryUsage":usage,"PrimaryUsagePage":1u64,"Product":product,"ProductID":pid,"VendorID":vid,
            "DeviceUsagePairs":[{"DeviceUsage":usage_i,"DeviceUsagePage":1i64}],
            "_CoreDevice_codablePropertyStorage":{
                "Manufacturer":{"string":"Verge Cursor"},"Product":{"string":product},"Transport":{"string":"USB"},
                "ProductID":{"int":pid},"VendorID":{"int":vid},"PrimaryUsage":{"int":usage_i},"PrimaryUsagePage":{"int":1i64},
                "UniversalControlVirtualService":{"bool":true},"ReportDescriptor":{"data":desc},"_ServiceID":{"uint":id},
                "DeviceUsagePairs":{"array":[{"dictionary":{"DeviceUsage":{"int":usage_i},"DeviceUsagePage":{"int":1i64}}}]}
            }
        }}});
        self.client.send_object(request(create), true).await?;
        let reply = self.client.recv().await?;
        Ok(reply
            .as_dictionary()
            .and_then(|d| d.get("serviceID"))
            .and_then(|v| v.as_unsigned_integer())
            == Some(id))
    }
    // Registration signals hardware keyboard presence. Keep sending key
    // reports on KEYS, which is ready even while iPadOS attaches the device.
    pub async fn register_keyboard(&mut self) -> Result<()> {
        if self.keyboard_owned || self.list().await?.iter().any(|s| s.0 == EXTERNAL_KEYS) {
            return Ok(());
        }
        let desc = vec![
            5, 1, 9, 6, 161, 1, 5, 7, 25, 224, 41, 231, 21, 0, 37, 1, 149, 8, 117, 1, 129, 2, 149,
            1, 117, 8, 129, 1, 5, 7, 25, 0, 41, 255, 21, 0, 38, 255, 0, 149, 6, 117, 8, 129, 0, 5,
            8, 25, 1, 41, 5, 21, 0, 37, 1, 149, 5, 117, 1, 145, 2, 149, 1, 117, 3, 145, 1, 192,
        ];
        self.keyboard_owned = self
            .create_service(EXTERNAL_KEYS, "Verge Keyboard", 6, 0x05ac, 0x0250, desc)
            .await?;
        Ok(())
    }
    pub async fn remove_keyboard(&mut self) -> Result<()> {
        if self.keyboard_owned {
            self.client
                .send_object(request(xpc!({"removeService":{"_0":EXTERNAL_KEYS}})), false)
                .await?;
            self.keyboard_owned = false;
        }
        Ok(())
    }
    pub async fn attach(&mut self) -> Result<()> {
        // Standard three-button mouse descriptor for registration. CoreDevice
        // expects UniversalHID report 19 for motion, not a boot mouse packet.
        let desc: Vec<u8> = vec![
            5, 1, 9, 2, 161, 1, 9, 1, 161, 0, 5, 9, 25, 1, 41, 3, 21, 0, 37, 1, 149, 3, 117, 1,
            129, 2, 149, 1, 117, 5, 129, 3, 5, 1, 9, 48, 9, 49, 9, 56, 21, 129, 37, 127, 117, 8,
            149, 3, 129, 6, 192, 192,
        ];
        if !self
            .create_service(MOUSE, "iPad USB Mouse", 2, 0, 1, desc)
            .await?
        {
            return Err("Mouse registration refused".into());
        }
        // A successful create reply can precede publication in connectedServices.
        // Poll this same session instead of immediately dropping and recreating it.
        crate::SETUP.store(crate::setup::VERIFY, crate::SeqCst);
        for delay in [100, 150, 250, 400, 600, 800] {
            tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
            if self.present().await? {
                return Ok(());
            }
        }
        Err("Mouse not visible after registration".into())
    }
    pub async fn present(&mut self) -> Result<bool> {
        Ok(self
            .list()
            .await?
            .iter()
            .any(|s| s.0 == MOUSE && s.1 == "CD-iPad USB Mouse"))
    }
    pub async fn detach(&mut self) -> Result<()> {
        self.remove_keyboard().await?;
        self.client
            .send_object(request(xpc!({"removeService":{"_0":MOUSE}})), false)
            .await?;
        if self.present().await? {
            return Err("Remove failed".into());
        }
        Ok(())
    }
    pub async fn send(&mut self, id: u64, data: Vec<u8>) -> Result<()> {
        // A stalled USB writer must not block reconnection or hold keys indefinitely.
        tokio::time::timeout(
            std::time::Duration::from_millis(250),
            self.client
                .send_object(request(xpc!({"send":{"_0":data,"_1":id}})), false),
        )
        .await??;
        Ok(())
    }
}
fn timestamp() -> [u8; 8] {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let ns = START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_nanos();
    ((ns * 24 / 1000 + 1) as u64).to_le_bytes()
}
pub fn point(x: f64, y: f64, b: u8) -> Vec<u8> {
    let mut v = vec![19];
    for n in [x, y] {
        v.extend(((n.clamp(0., 1.) * 65536.).round() as i32).to_le_bytes());
    }
    v.extend([b, 0]);
    v.extend(timestamp());
    v
}
/// Caps Lock can change Shift and a printable key in one event. Send the
/// modifier first on key-down and last on key-up, like a physical keyboard.
/// Split here, after the input queue, so a single tap cannot enqueue twice.
pub fn shift_transition(previous: [u8; 30], next: [u8; 30]) -> Option<[u8; 30]> {
    const SHIFT: u8 = 0x22;
    if (previous[28] ^ next[28]) & SHIFT == 0 || previous[..28] == next[..28] {
        return None;
    }
    let mut intermediate = previous;
    if next[..28]
        .iter()
        .zip(previous)
        .any(|(&new, old)| new & !old != 0)
    {
        intermediate[28] = next[28];
    } else {
        intermediate[..28].copy_from_slice(&next[..28]);
    }
    Some(intermediate)
}

pub fn keys(bitmap: &[u8; 30]) -> Vec<u8> {
    let mut v = vec![1];
    v.extend(bitmap);
    v.extend(timestamp());
    v
}
pub fn scroll(phase: u8, dy: i8) -> Vec<u8> {
    let mut v = vec![7, phase, 0, 0, dy as u8, 0, 0, 0, 0];
    v.extend((i32::from(dy) * 65536 / 40).to_le_bytes());
    v.extend(timestamp());
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formats() {
        assert_eq!(
            &point(0.5, 0.25, 1)[..11],
            &[19, 0, 128, 0, 0, 0, 64, 0, 0, 1, 0]
        );
        assert_eq!(point(0., 0., 0).len(), 19);
        assert_eq!(scroll(2, -25).len(), 21);
        assert_eq!(&scroll(2, -25)[..5], &[7, 2, 0, 0, 231]);
        assert_eq!(&scroll(1, -1)[9..13], &(-1638i32).to_le_bytes());
        assert_eq!(keys(&[0; 30]).len(), 39);
    }
}

#[test]
fn setup_reports_missing_interfaces_separately() {
    let mut services = vec![];
    assert_eq!(check_surfaces(&services), Err(crate::setup::KEYBOARD));
    services.push((KEYS, "CoreDevice keyboard".to_owned()));
    assert_eq!(check_surfaces(&services), Ok(false));
    services.push((crate::GESTURE, "Gesture".to_owned()));
    assert_eq!(check_surfaces(&services), Ok(true));
    services.push((MOUSE, "Other".to_owned()));
    assert_eq!(check_surfaces(&services), Err(crate::setup::MOUSE_BUSY));
}
