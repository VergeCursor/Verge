use crate::{STOP, SeqCst};
use std::{
    io,
    os::windows::process::CommandExt,
    process::{Child, Command, Stdio},
    thread,
    time::Duration,
};
fn launch() -> io::Result<Child> {
    let exe = std::env::current_exe()?;
    let root = exe
        .parent()
        .and_then(|p| p.parent())
        .ok_or(io::ErrorKind::NotFound)?;
    let bundled = root.join("runtime/python.exe");
    let python = if bundled.is_file() {
        bundled
    } else {
        root.join(".venv/Scripts/python.exe")
    };
    Command::new(python)
        .arg("-B")
        .arg(root.join("bridge.py"))
        .current_dir(root)
        .creation_flags(0x08000000)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
}
fn enabled() -> bool {
    crate::input::Config::load()
        .is_some_and(|cfg| cfg.sharing_enabled(crate::input::PAUSE.load(SeqCst)))
}
// Closing our end of stdin signals shutdown even when Windows terminates the parent.
pub fn supervise() {
    while !STOP.load(SeqCst) {
        if !enabled() {
            thread::sleep(Duration::from_millis(500));
            continue;
        }
        if let Ok(mut child) = launch() {
            while !STOP.load(SeqCst) && matches!(child.try_wait(), Ok(None)) && enabled() {
                thread::sleep(Duration::from_millis(500));
            }
            drop(child.stdin.take());
            for _ in 0..70 {
                if matches!(child.try_wait(), Ok(Some(_))) {
                    break;
                }
                thread::sleep(Duration::from_millis(100));
            }
            if matches!(child.try_wait(), Ok(None)) {
                let _ = child.kill();
            }
            let _ = child.wait();
            if !enabled() {
                continue;
            }
        }
        for _ in 0..20 {
            if STOP.load(SeqCst) {
                return;
            }
            thread::sleep(Duration::from_millis(250));
        }
    }
}
