#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use idevice::{
    IdeviceService, ReadWrite, RemoteXpcClient,
    core_device_proxy::CoreDeviceProxy,
    lockdown::LockdownClient,
    rsd::RsdHandshake,
    usbmuxd::{Connection, UsbmuxdAddr},
};
use std::time::Duration;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

// Only the current setup stage crosses the settings IPC boundary.
static RETRY: tokio::sync::Notify = tokio::sync::Notify::const_new();
static LAST_STAGE: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(setup::NO_DEVICE);
static SETUP: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(setup::NO_DEVICE);
async fn connect(
    report: Option<&mut String>,
) -> Result<(hid::Hid, idevice::tcp::handle::AdapterHandle)> {
    SETUP.store(setup::SERVICE, SeqCst);
    let addr = UsbmuxdAddr::TcpSocket("127.0.0.1:27015".parse()?);
    let mut mux = addr.connect(1).await?;
    let mut usb = mux
        .get_devices()
        .await?
        .into_iter()
        .filter(|d| matches!(d.connection_type, Connection::Usb));
    SETUP.store(setup::NO_DEVICE, SeqCst);
    let dev = usb.next().ok_or("No USB")?;
    if usb.next().is_some() {
        SETUP.store(setup::MULTIPLE, SeqCst);
        return Err("Ambiguous USB".into());
    }
    let provider = dev.to_provider(addr, "ipad-usb");
    SETUP.store(setup::TRUST, SeqCst);
    let mut lockdown = LockdownClient::connect(&provider).await?;
    let product = lockdown.get_value(Some("ProductType"), None).await?;
    let model = product.as_string().ok_or("Missing model")?;
    if !is_ipad(model) {
        SETUP.store(setup::WRONG_MODEL, SeqCst);
        return Err("Expected an iPad".into());
    }
    let mut report = report;
    if let Some(report) = report.as_mut() {
        report.push_str(&format!("Model: {model}\n"));
        if let Ok(os) = lockdown.get_value(Some("ProductVersion"), None).await
            && let Some(version) = os.as_string()
            && version.len() < 32
            && version.chars().all(|c| c.is_ascii_digit() || c == '.')
        {
            report.push_str(&format!("iPadOS: {version}\n"));
        }
    }
    SETUP.store(setup::DEVELOPER, SeqCst);
    let proxy = CoreDeviceProxy::connect(&provider).await?;
    let port = proxy.tunnel_info().server_rsd_port;
    let mut adapter = proxy.create_software_tunnel()?.to_async_handle();
    SETUP.store(setup::DISCOVERY, SeqCst);
    let rsd = RsdHandshake::new(adapter.connect(port).await?).await?;
    SETUP.store(setup::HID, SeqCst);
    let port = rsd
        .services
        .get("com.apple.coredevice.hid.universalhidservice")
        .ok_or("No HID")?
        .port;
    SETUP.store(setup::SESSION, SeqCst);
    let stream: Box<dyn ReadWrite> = Box::new(adapter.connect(port).await?);
    let mut hid = hid::Hid::new(RemoteXpcClient::new(stream).await?);
    hid.client.do_handshake().await?;
    let surfaces = hid.list().await?;
    if let Some(report) = report {
        report.push_str(&format!(
            "Universal HID: available\nKeyboard ID: {} / Gesture ID: {} / Mouse ID occupied: {}\n",
            surfaces.iter().any(|s| s.0 == KEYS),
            surfaces.iter().any(|s| s.0 == GESTURE),
            surfaces.iter().any(|s| s.0 == MOUSE)
        ));
    }
    hid.gestures = hid::check_surfaces(&surfaces).map_err(|stage| {
        SETUP.store(stage, SeqCst);
        "Input mapping unavailable"
    })?;
    Ok((hid, adapter))
}
async fn diagnose() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONINFORMATION, MB_OK, MessageBoxW};
    let mut report = String::from("Verge USB check (read-only)\n");
    let result = timeout(Duration::from_secs(25), connect(Some(&mut report))).await;
    match result {
        Ok(Ok((hid, _))) if !hid.gestures => report.push_str(
            "Pointer and keyboard setup can proceed.\nNo gesture device. Wheel scrolling is unavailable.\nMouse registration was not attempted.",
        ),
        Ok(Ok(_)) => report.push_str(
            "Input service and interfaces available.\nMouse registration was not attempted.",
        ),
        result => {
            let stage = SETUP.load(SeqCst);
            let outcome = if result.is_err() {
                "Timeout"
            } else {
                "Stopped"
            };
            report.push_str(&format!(
                "{outcome} at USB-{stage:02}\n{}",
                setup::hint(stage)
            ));
        }
    }
    report.push_str("\n\nPress Ctrl+C to copy this report. No serial number is included.");
    let message: Vec<u16> = report.encode_utf16().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            message.as_ptr(),
            windows_sys::w!("Verge Check"),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

async fn inspect() -> Result<()> {
    let (mut hid, _adapter) = connect(None).await?;
    let mut samples = Vec::new();
    for _ in 0..30 {
        let start = Instant::now();
        hid.list().await?;
        samples.push(start.elapsed().as_micros());
    }
    samples.sort_unstable();
    println!(
        "HID list round-trip (microseconds) median {} p95 {}",
        samples[15], samples[28]
    );
    if std::env::args().nth(1).as_deref() == Some("timing") {
        // Exercise the frame scheduler with periodic read-only HID requests.
        let start = Instant::now();
        let mut last = start;
        let mut times = Vec::new();
        let mut ticks = frame_clock(wheel::PERIOD_US);
        for i in 1..=240 {
            if i % 22 == 0 {
                hid.list().await?;
            }
            ticks.recv().await.ok_or("clock stopped")?;
            let now = Instant::now();
            times.push((now - last).as_micros());
            last = now;
        }
        times.sort_unstable();
        println!(
            "Host timer Hz {:.1} median us {} p95 us {}",
            240. / start.elapsed().as_secs_f64(),
            times[120],
            times[227]
        );
    }
    if std::env::args().nth(1).as_deref() == Some("test") {
        hid.attach().await?;
        println!("Mouse attached");
        for i in 0..360 {
            let a = i as f64 * std::f64::consts::TAU / 120.;
            hid.send(
                hid::MOUSE,
                hid::point(0.5 + 0.1 * a.cos(), 0.5 + 0.1 * a.sin(), 0),
            )
            .await?;
            tokio::time::sleep(Duration::from_millis(16)).await;
        }
        hid.detach().await?;
        println!("Mouse removed");
    }
    Ok(())
}
mod hid;

use hid::{Hid, KEYS, MOUSE};
use input::{Event, HEART, STOP};
use std::sync::atomic::Ordering::SeqCst;
use tokio::{
    sync::mpsc::{Receiver, channel},
    time::{Instant, sleep, timeout},
};
mod bridge;
mod input;
mod setup;

async fn process(h: &mut Hid, rx: &mut Receiver<Event>) -> Result<()> {
    let mut pos = (0.5, 0.5, 0);
    let mut active = false;
    let mut sent_keys = [0; 30];
    let mut first_heartbeat = true;
    let mut next = Instant::now();
    let mut pending = None;
    let mut wheel = Wheel::default();
    let mut secondary_down = None;
    let mut ticks = channel::<()>(1).1;
    let mut due = false;

    while !STOP.load(SeqCst) {
        // The hook clears the heartbeat on overflow. Discard that session
        // before any more input is sent, even if the device is responsive.
        if active && HEART.load(SeqCst) == 0 {
            return Err("Input queue overflow".into());
        }
        if Instant::now() >= next {
            // Give the initial probe time to finish before arming the input hooks.
            // Keep the short disconnect watchdog once the pointer can cross.
            let probe_ms = if first_heartbeat { 1500 } else { 350 };
            if !timeout(Duration::from_millis(probe_ms), h.present()).await?? {
                return Err("Mouse missing".into());
            }
            input::alive();
            if first_heartbeat {
                LAST_STAGE.store(
                    if h.gestures {
                        setup::READY
                    } else {
                        setup::BASIC
                    },
                    SeqCst,
                );
                first_heartbeat = false;
            }
            next = Instant::now() + Duration::from_millis(180);
        }
        if wheel.open && (due || ticks.try_recv().is_ok()) {
            due = false;
            if let Some((phase, delta)) = wheel.step() {
                if phase == 1 {
                    h.send(GESTURE, hid::point(pos.0, pos.1, 0)).await?;
                    h.send(GESTURE, hid::scroll(128, 0)).await?;
                }
                h.send(GESTURE, hid::scroll(phase, delta)).await?;
                if phase == 4 {
                    ticks.close();
                }
            }
        }
        let mut event = if let Some(e) = pending.take() {
            e
        } else {
            tokio::select! {
                e=rx.recv()=> match e{Some(e)=>e,None=>break},
                t=ticks.recv(),if wheel.open=>{due=t.is_some();if !due{break}continue},
                _=tokio::time::sleep_until(next)=>continue
            }
        };
        if matches!(event,Event::Point(_,_,b) if b==pos.2) {
            // Preserve all button edges, even with a high-polling-rate mouse.
            for _ in 0..64 {
                let Ok(e) = rx.try_recv() else { break };
                if matches!(e,Event::Point(_,_,b) if b==pos.2) {
                    event = e
                } else {
                    pending = Some(e);
                    break;
                }
            }
        }
        match event {
            Event::Point(x, y, b) => {
                let entering = !active;
                if entering {
                    println!("Entered iPad");
                }
                // Finish the gesture before clicking so the first click is not
                // consumed by inertial scrolling. Keep quick secondary clicks
                // visible for at least one display frame.
                if b & !pos.2 != 0 && wheel.open {
                    if wheel.started {
                        h.send(GESTURE, hid::scroll(4, 0)).await?;
                    }
                    ticks.close();
                    wheel = Wheel::default();
                    due = false;
                }
                if b & 2 == 0
                    && let Some(start) = secondary_down.take()
                {
                    tokio::time::sleep_until(start + Duration::from_millis(20)).await;
                }
                if b & 2 != 0 && pos.2 & 2 == 0 {
                    secondary_down = Some(Instant::now());
                }
                pos = (x, y, b);
                active = true;
                h.send(MOUSE, hid::point(x, y, b)).await?;
                if entering && input::HIDE_KEYBOARD.load(SeqCst) {
                    timeout(Duration::from_millis(350), h.register_keyboard()).await??;
                }
            }
            Event::Key(bitmap) => {
                if let Some(intermediate) = hid::shift_transition(sent_keys, bitmap) {
                    h.send(KEYS, hid::keys(&intermediate)).await?;
                }
                h.send(KEYS, hid::keys(&bitmap)).await?;
                sent_keys = bitmap;
            }
            Event::Wheel(d) => {
                if h.gestures && wheel.push(d) {
                    ticks = frame_clock(wheel::PERIOD_US);
                }
            }
            Event::Leave => {
                secondary_down = None;
                if wheel.open {
                    ticks.close();
                    due = false;
                    if wheel.started {
                        h.send(GESTURE, hid::scroll(4, 0)).await?;
                    }
                }
                wheel = Wheel::default();
                println!("Returned to Windows");
                if sent_keys != [0; 30] {
                    h.send(KEYS, hid::keys(&[0; 30])).await?;
                    sent_keys = [0; 30];
                }
                if active {
                    h.send(MOUSE, hid::point(pos.0, pos.1, 0)).await?;
                    pos.2 = 0;
                    timeout(Duration::from_millis(250), h.remove_keyboard()).await??;
                    active = false;
                }
            }
        }
    }
    if active {
        h.send(MOUSE, hid::point(pos.0, pos.1, 0)).await?;
    }
    Ok(())
}
async fn worker(mut rx: Receiver<Event>) {
    while !STOP.load(SeqCst) {
        if let Ok(Ok((mut hid, _adapter))) = timeout(Duration::from_secs(15), connect(None)).await {
            SETUP.store(setup::REGISTER, SeqCst);
            if matches!(
                timeout(Duration::from_secs(6), hid.attach()).await,
                Ok(Ok(()))
            ) {
                SETUP.store(setup::VERIFY, SeqCst);
                while rx.try_recv().is_ok() {}
                let _ = process(&mut hid, &mut rx).await;
                HEART.store(0, SeqCst);
                LAST_STAGE.store(setup::VERIFY, SeqCst);
                let _ = timeout(Duration::from_millis(500), async {
                    hid.send(KEYS, hid::keys(&[0; 30])).await?;
                    hid.detach().await
                })
                .await;
            }
        }
        if !STOP.load(SeqCst) {
            LAST_STAGE.store(SETUP.load(SeqCst), SeqCst);
            tokio::select! {
                _ = sleep(Duration::from_secs(2)) => {},
                _ = RETRY.notified() => {},
            }
        }
    }
}
fn main() {
    std::panic::set_hook(Box::new(|_| eprintln!("Transport or Windows error")));
    let mode = std::env::args().nth(1).unwrap_or_else(|| "run".into());
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
    if mode == "diagnose" || cfg!(feature = "usb-check") {
        rt.block_on(diagnose());
        return;
    }
    if matches!(mode.as_str(), "run" | "smoke" | "trial") {
        let Some(cfg) = input::Config::load() else {
            eprintln!("Check ipad.conf");
            std::process::exit(2)
        };
        let (tx, rx) = channel(256);
        let enable_sync = mode == "run";
        if !enable_sync {
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(if mode == "trial" { 180 } else { 6 }));
                println!("Heartbeat {}", HEART.load(SeqCst) > 0);
                STOP.store(true, SeqCst);
            });
        }

        let ui = std::thread::spawn(move || {
            let ok = input::run(tx, cfg, enable_sync);
            STOP.store(true, SeqCst);
            ok
        });
        rt.block_on(worker(rx));
        if !ui.join().unwrap_or(false) {
            eprintln!("Cannot install hooks or tray. Is another copy running?");
            std::process::exit(1)
        }
    } else if matches!(mode.as_str(), "inspect" | "test" | "timing") {
        if !matches!(
            rt.block_on(async { timeout(Duration::from_secs(30), inspect()).await }),
            Ok(Ok(()))
        ) {
            eprintln!("{}", setup::hint(SETUP.load(SeqCst)));
            std::process::exit(1)
        }
    } else {
        eprintln!("Use run, inspect, timing, smoke, trial or test");
        std::process::exit(2)
    }
}

mod wheel;
use wheel::Wheel;
const GESTURE: u64 = 0x501;
// Windows uses a high-resolution waitable timer for std thread sleeps.
// Bound the queue to one tick so scheduling stalls never replay a burst.
fn frame_clock(us: u64) -> Receiver<()> {
    let (tx, rx) = channel(1);
    std::thread::spawn(move || {
        let mut next = std::time::Instant::now();
        while !tx.is_closed() {
            next = (next + Duration::from_micros(us))
                .max(std::time::Instant::now() + Duration::from_millis(3));
            std::thread::sleep(next.saturating_duration_since(std::time::Instant::now()));
            let _ = tx.try_send(());
        }
    });
    rx
}

fn is_ipad(model: &str) -> bool {
    model
        .strip_prefix("iPad")
        .and_then(|s| s.split_once(','))
        .is_some_and(|(a, b)| {
            [a, b]
                .iter()
                .all(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
        })
}
#[test]
fn ipad_family_filter() {
    for ok in ["iPad17,3", "iPad13,18", "iPad13,19"] {
        assert!(is_ipad(ok));
    }
    for bad in [
        "iPhone17,3",
        "iPad",
        "iPad,2",
        "iPad3,",
        "iPad2,1,4",
        "iPadTest,3",
    ] {
        assert!(!is_ipad(bad));
    }
}
