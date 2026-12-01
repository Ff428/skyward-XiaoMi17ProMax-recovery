//! The phone's readings taken on a thread of their own, so the screen keeps
//! up: the battery's driver takes milliseconds to answer each read.

use anyhow::{Context, Result};
use skyward_config::DeviceConfig;
use skyward_info::{Battery, DeviceInfo};
use skyward_ui::app::ChargeNow;
use skyward_sys::worker::{self, Told};
use skyward_vab::SnapshotState;
use std::os::fd::RawFd;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

/// The battery is read this often, and at once when asked; all the
/// readings every so many times instead, and every time while the update's
/// state is not yet known.
const BATTERY_EVERY: Duration = Duration::from_secs(1);
const ALL_EVERY: Duration = Duration::from_secs(30);

/// 上一次全量没读到存储的空余（`/data` 的 `statvfs`）时，隔这么久再采一遍，
/// 最多再试 `STORAGE_TRIES` 次。
///
/// `/data` 是解密页挂上去的，而读数线程比它早：启动时第一次全量拿到的
/// `storage.free` 是 `None`，设备卡上「可用空间」那一格就一直空着，要等
/// 三十秒后的下一次全量（2026-12-01 用户报）。现在解密完成时叫一次全量，
/// 另外这里按 `STORAGE_EVERY` 重试兜底。
///
/// 这也是两个全量之间最短的间隔：`ask()` 由 udev 事件与充电器的轮询叫着，
/// 启动那几秒模块一个接一个加载，一秒能叫十几次 —— 按循环次数算间隔的话
/// 全量就会连着跑（2026-12-01 实测一秒采了十八次，存储的重试也在那一秒里
/// 耗光了）。
const STORAGE_EVERY: Duration = Duration::from_millis(400);
const STORAGE_TRIES: u32 = 20;

/// What the charger was doing as the readings thread read it: `None` where
/// nothing is plugged in. Reading it walks the charger's and the battery's own
/// nodes, which take milliseconds to answer, so it is taken on this thread
/// rather than where the page is drawn.
pub type Charge = Option<ChargeNow>;

pub enum Reading {
    /// The battery, what the charger is doing, and when reading them started.
    Battery(Result<Option<Battery>>, Charge, Instant),
    /// All the readings, and when taking them started.
    All(Box<Result<DeviceInfo>>, Instant),
}

pub struct Readings {
    taken: Told<Reading>,
    /// `true` 是「连存储、分区这些一起读」，`false` 只读电池与充电器。
    asks: Sender<bool>,
}

impl Readings {
    /// Start taking the readings of the phone `cfg` describes, the first a
    /// second from now. The thread ends once the screen lets them go.
    pub fn start(cfg: &DeviceConfig) -> Result<Readings> {
        let (tell, taken) = worker::telling().context("make the readings' wake pipe")?;
        let (asks, asked) = mpsc::channel::<bool>();
        let cfg = cfg.clone();
        thread::Builder::new()
            .name("readings".into())
            .spawn(move || {
                // All of them are taken at once first, and once a second while
                // the update's state cannot be read: /metadata is mounted by
                // the work behind the screen, and a page that said the state
                // was unreadable for half a minute after it became readable
                // would be saying something that is no longer true.
                let mut full_next = true;
                // 上一次全量的时刻；起点往前推一个周期，第一轮就采。
                let mut last_all = Instant::now() - ALL_EVERY;
                // 有人在等存储的空余（`ask_all`），还没轮到采。
                let mut all_pending = false;
                // 上一次全量没读到存储的空余时，还剩几次重试。
                let mut storage_left = STORAGE_TRIES;
                loop {
                    let all = match asked.recv_timeout(BATTERY_EVERY) {
                        Ok(all) => {
                            let mut all = all;
                            while let Ok(more) = asked.try_recv() {
                                all |= more;
                            }
                            all
                        }
                        Err(RecvTimeoutError::Timeout) => false,
                        Err(RecvTimeoutError::Disconnected) => return,
                    };
                    if all {
                        all_pending = true;
                    }
                    let since = last_all.elapsed();
                    let full = if since >= ALL_EVERY {
                        true
                    } else if all_pending || storage_left > 0 {
                        // 存储还空着（`/data` 是解密页挂上去的，读数线程比它
                        // 早）：隔 `STORAGE_EVERY` 再采，直到读到为止。
                        since >= STORAGE_EVERY
                    } else {
                        // 快照状态还没读到：一秒一次，直到读到了再回到三十秒。
                        full_next && since >= STORAGE_EVERY
                    };
                    let at = Instant::now();
                    let reading = if full {
                        let read = skyward_info::collect(&cfg);
                        full_next = !matches!(&read, Ok(info) if info.snapshot != SnapshotState::Unknown);
                        let no_room = !matches!(&read, Ok(info) if info.storage.free.is_some());
                        storage_left = if no_room { storage_left.saturating_sub(1) } else { 0 };
                        all_pending = false;
                        last_all = Instant::now();
                        Reading::All(Box::new(read), at)
                    } else {
                        // The battery is read before the charger, since reading
                        // it is what has the kernel bring the charger's own
                        // nodes up to date: read first, the charger answered
                        // with the figures it had before the cable went in.
                        let battery = skyward_info::battery_now();
                        let charge = crate::charge::reading();
                        Reading::Battery(battery, charge, at)
                    };
                    if !tell.tell(reading) {
                        return;
                    }
                }
            })
            .context("start the readings thread")?;
        Ok(Readings { taken, asks })
    }

    /// Readable while readings wait.
    pub fn fd(&self) -> RawFd {
        self.taken.fd()
    }

    /// Read the battery at once.
    pub fn ask(&self) {
        self.asks.send(false).expect("the readings thread runs while its readings are taken");
    }

    /// Read everything at once, the storage and the partitions included.
    /// 解密页把 `/data` 挂上之后叫这一次：存储的空余只有挂上之后才读得到，
    /// 否则设备卡上那一格要等三十秒（2026-12-01）。
    pub fn ask_all(&self) {
        self.asks.send(true).expect("the readings thread runs while its readings are taken");
    }

    /// The readings taken since the last call.
    pub fn taken(&self) -> Vec<Reading> {
        self.taken.take()
    }
}
