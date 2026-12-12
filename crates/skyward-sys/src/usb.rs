//! The functions the USB port offers, which init sets up as
//! `sys.usb.config` asks: adb while the recovery waits, with files over MTP
//! beside it while file transfer is on.

use crate::{prop, set_prop, wait_prop};
use anyhow::{ensure, Context, Result};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

static MTP: AtomicBool = AtomicBool::new(false);

/// The state of the port's gadget controller, where the phone has one.
///
/// The controller goes away while a dual-role port serves an OTG peripheral: a
/// drive plugged into the phone takes the port for itself and the gadget is
/// unregistered. That is nothing attached, not an error.
pub fn gadget_state(controllers: &std::path::Path, controller: Option<&str>) -> Result<Option<String>> {
    let Some(controller) = controller.filter(|name| !name.is_empty()) else { return Ok(None) };
    let path = controllers.join(controller).join("state");
    match std::fs::read_to_string(&path) {
        Ok(state) => Ok(Some(state.trim().to_string())),
        Err(error) if matches!(error.raw_os_error(), Some(libc::ENOENT | libc::ENODEV | libc::ENXIO)) => Ok(None),
        Err(error) => Err(error).with_context(|| format!("read {}", path.display())),
    }
}

/// What the port offers while nothing else has it.
pub fn resting() -> &'static str {
    match (ADB.load(Ordering::Relaxed), MTP.load(Ordering::Relaxed)) {
        (true, true) => "mtp,adb",
        (true, false) => "adb",
        (false, true) => "mtp",
        (false, false) => "none",
    }
}

/// adb 是否打开：关掉后端口只留文件传输（2026-12-12）。
static ADB: AtomicBool = AtomicBool::new(true);
/// adb 开关存在这里，重启后照旧。
const KEPT: &str = "/metadata/skyward/adb";

/// 上次存下的 adb 开关（没有就当开着）。
pub fn kept_adb() -> bool {
    std::fs::read_to_string(KEPT).map(|s| s.trim() != "0").unwrap_or(true)
}

/// 打开或关掉 adb，并存下来，重启后照旧。
pub fn set_adb(on: bool) -> Result<()> {
    ADB.store(on, Ordering::Relaxed);
    if let Some(dir) = std::path::Path::new(KEPT).parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("make {}", dir.display()))?;
    }
    std::fs::write(KEPT, if on { "1\n" } else { "0\n" }).with_context(|| format!("write {KEPT}"))?;
    Ok(())
}

/// Whether MTP goes beside adb while the port rests: from when its function
/// has its descriptors until it goes.
pub fn set_mtp(on: bool) {
    MTP.store(on, Ordering::Relaxed);
}

/// Ask init for `config` and wait until it is in place. Going to "none"
/// also waits for adbd to be gone, so its function is free.
pub fn set(config: &str, timeout: Duration) -> Result<()> {
    set_prop("sys.usb.config", config)?;
    wait_prop("sys.usb.state", config, timeout)?;
    if config == "none" {
        let start = Instant::now();
        while !matches!(prop("init.svc.adbd").as_deref(), None | Some("stopped")) {
            ensure!(start.elapsed() < timeout, "adbd still runs {} ms after the port went to none", timeout.as_millis());
            thread::sleep(Duration::from_millis(10));
        }
    }
    Ok(())
}

/// Hand the port to `config` through "none", which stops the programs
/// serving it and takes every function off; init then sets the port up
/// once the programs behind the new configuration are ready.
pub fn switch(config: &str, timeout: Duration) -> Result<()> {
    set("none", timeout)?;
    set(config, timeout)
}
