//! The functions the USB port offers, which init sets up as
//! `sys.usb.config` asks: adb while the recovery waits, with files over MTP
//! beside it while file transfer is on.

use crate::{kmsg, prop, set_prop, wait_prop};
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
    // 「adb 关、文件传输开」时仍然用 mtp,adb：这台机的 init 不认单独的 "mtp"
    // 配置，切过去 sys.usb.state 会停在 none，电脑什么也看不到（2026-12-14 真机：
    // `the port did not take mtp (adb off): sys.usb.state is Some("none") after 5000 ms`）。
    // adb 那一半改成停掉 adbd 来关，端口不动，也不用重新枚举。
    match (ADB.load(Ordering::Relaxed), MTP.load(Ordering::Relaxed)) {
        (_, true) => "mtp,adb",
        (true, false) => "adb",
        (false, false) => "none",
    }
}

/// 停掉或拉起 adbd（端口配置不变）：关 adb 时让 adb 那一半真的不干活。
fn adbd(on: bool, timeout: Duration) -> Result<()> {
    let want = if on { "running" } else { "stopped" };
    if matches!(prop("init.svc.adbd").as_deref(), Some(s) if s == want) {
        return Ok(());
    }
    set_prop(if on { "ctl.start" } else { "ctl.stop" }, "adbd")?;
    let start = Instant::now();
    while !matches!(prop("init.svc.adbd").as_deref(), Some(s) if s == want) {
        ensure!(start.elapsed() < timeout, "adbd did not become {want} within {} ms", timeout.as_millis());
        thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}

/// adb 是否打开：关掉后端口只留文件传输（2026-12-12）。
static ADB: AtomicBool = AtomicBool::new(true);
/// adb 开关存在这里，重启后照旧。
const METADATA: &str = "/metadata";
const KEPT: &str = "/metadata/skyward/adb";

/// 上次存下的 adb 开关（没有就当开着）。
pub fn kept_adb() -> bool {
    std::fs::read_to_string(KEPT).map(|s| s.trim() != "0").unwrap_or(true)
}

/// 打开或关掉 adb，并存下来，重启后照旧。
///
/// /metadata 平时是只读挂着的，写这一份之前要把它挂成可写，写完立刻挂回去 ——
/// 不等它的话，写会以 `Read-only file system (os error 30)` 失败（2026-12-14 真机）。
/// 写失败时内存里的开关退回原值，免得页面说关着、内部按开着去切端口。
pub fn set_adb(on: bool) -> Result<()> {
    let was = ADB.swap(on, Ordering::Relaxed);
    let wrote = (|| -> Result<()> {
        skyward_block::mount::remount_writable(std::path::Path::new(METADATA), true).context("make /metadata writable")?;
        let write = (|| -> Result<()> {
            if let Some(dir) = std::path::Path::new(KEPT).parent() {
                std::fs::create_dir_all(dir).with_context(|| format!("make {}", dir.display()))?;
            }
            std::fs::write(KEPT, if on { "1\n" } else { "0\n" }).with_context(|| format!("write {KEPT}"))
        })();
        let back = skyward_block::mount::remount_writable(std::path::Path::new(METADATA), false);
        write?;
        back
    })();
    if let Err(e) = wrote {
        ADB.store(was, Ordering::Relaxed);
        return Err(e);
    }
    // 端口上 adb 的那一半：只停/起 adbd，不换 USB 配置（关 adb 也不动文件传输）。
    if let Err(e) = adbd(on, Duration::from_secs(3)) {
        let _ = kmsg(&format!("adbd was not {}: {e:#}", if on { "started" } else { "stopped" }));
        return Err(e);
    }
    Ok(())
}

/// Whether MTP goes beside adb while the port rests: from when its function
/// has its descriptors until it goes.
pub fn set_mtp(on: bool) {
    MTP.store(on, Ordering::Relaxed);
}

/// Ask init for `config` and wait until it is in place. Going to "none"
/// also waits for adbd to be gone, so its function is free.
///
/// 带 adb 的配置到位之后还要确认 adbd 真在跑：关掉再打开 adb 时，init 会把
/// `sys.usb.state` 设成 `mtp,adb` 却没把 adbd 拉起来，电脑端就一直等不到设备
/// （2026-12-14 真机：开关能按，关掉后打不回来）。
pub fn set(config: &str, timeout: Duration) -> Result<()> {
    set_prop("sys.usb.config", config)?;
    wait_prop("sys.usb.state", config, timeout)?;
    if config.contains("adb") && ADB.load(Ordering::Relaxed) && !matches!(prop("init.svc.adbd").as_deref(), Some("running")) {
        set_prop("ctl.start", "adbd")?;
        let start = Instant::now();
        while !matches!(prop("init.svc.adbd").as_deref(), Some("running")) {
            ensure!(start.elapsed() < timeout, "adbd did not start within {} ms after the port took {config}", timeout.as_millis());
            thread::sleep(Duration::from_millis(20));
        }
    }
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
/// 把端口重新配成它该有的样子，让电脑重新枚举一次。
///
/// 开机时 init 配的那次，Windows 有时接不住：设备在总线上、`sys.usb.state` 也对，
/// 但 adb 端永远等不到，非要在页面上把 adb 关一下再打开（那正好是一次重新枚举）
/// 才会连上（2026-12-14 真机）。这里就替那一手，只在端口该有 adb 的时候做。
/// 返回是否真的重配了一次。
pub fn ensure(timeout: Duration) -> Result<bool> {
    let wanted = resting();
    if !wanted.contains("adb") {
        return Ok(false);
    }
    let (state, adbd) = (prop("sys.usb.state"), prop("init.svc.adbd"));
    kmsg(&format!("the port is {state:?} with adbd {adbd:?}; it is taken back to {wanted}"))?;
    set("none", timeout)?;
    set(wanted, timeout)?;
    kmsg(&format!("the port is {wanted} again, adbd {:?}", prop("init.svc.adbd")))?;
    Ok(true)
}

pub fn switch(config: &str, timeout: Duration) -> Result<()> {
    // 已经就是这个配置时不再走一遍 "none"：那会让电脑把设备当成拔掉又插上，
    // Windows 有时接不回新的配置，设备就整个消失（2026-12-14 的日志：
    // 35.5 s 的 "the computer let the function go" 之后再没有 "configured"）。
    if prop("sys.usb.state").as_deref() == Some(config) {
        return Ok(());
    }
    set("none", timeout)?;
    set(config, timeout)
}
