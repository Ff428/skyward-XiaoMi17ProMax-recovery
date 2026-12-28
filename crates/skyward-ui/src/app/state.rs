//! What the pages show and the user changes, all in one place.

use super::*;
use super::wlan::Field;

/// How fast the phone is let to charge, as the charge page offers it: which of
/// Xiaomi's programs the recovery starts. Those programs are started as the
/// recovery comes up and what they tell the kernel cannot be taken back while
/// the cable is in, so a step chosen on the page reaches the phone at the next
/// start of the recovery.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChargeMode {
    /// Neither program: the kernel holds the charge at the ceiling it sets for
    /// a battery it has not been told passed its check.
    #[default]
    Plain,
    /// Xiaomi's charging service, which passes on the battery's check: the
    /// ceiling lifts, and the charge draws what a plain power delivery
    /// connection gives.
    Fast,
    /// That service and Xiaomi's secret keeper, which has the charger
    /// verified: the protocol goes on to the adjustable kind, and the charge
    /// draws what the charger can give.
    Fastest,
}

impl ChargeMode {
    /// The steps, in the order the page offers them.
    pub const ALL: [ChargeMode; 3] = [ChargeMode::Plain, ChargeMode::Fast, ChargeMode::Fastest];

    /// The name it is kept by in the settings file, so a later version that
    /// lists the steps otherwise reads it the same.
    pub fn name(self) -> &'static str {
        match self {
            ChargeMode::Plain => "plain",
            ChargeMode::Fast => "fast",
            ChargeMode::Fastest => "fastest",
        }
    }

    /// The step a settings file names, where it names one this version has.
    pub fn named(name: &str) -> Option<ChargeMode> {
        ChargeMode::ALL.into_iter().find(|mode| mode.name() == name)
    }

    /// Whether Xiaomi's charging service is started for it.
    pub fn charging_service(self) -> bool {
        matches!(self, ChargeMode::Fast | ChargeMode::Fastest)
    }

    /// Whether Xiaomi's secret keeper is started for it.
    pub fn secret_keeper(self) -> bool {
        matches!(self, ChargeMode::Fastest)
    }

    /// The step below this one, where there is one: what the thermal guard
    /// chooses when the battery gets too warm.
    pub fn stepped_down(self) -> Option<ChargeMode> {
        match self {
            ChargeMode::Plain => None,
            ChargeMode::Fast => Some(ChargeMode::Plain),
            ChargeMode::Fastest => Some(ChargeMode::Fast),
        }
    }

    /// Whether a charge at this step is fast enough for its warmth to be worth
    /// watching: the plain step starts neither of Xiaomi's programs, and what
    /// it draws cannot warm the battery enough to matter, so the thermal guard
    /// is neither offered nor obeyed there.
    pub fn guarded(self) -> bool {
        !matches!(self, ChargeMode::Plain)
    }
}

/// The least and the most the battery's temperature may be limited to, in whole
/// degrees Celsius, and where the slider starts.
pub const THERMAL_LIMIT_LEAST: u8 = 40;
pub const THERMAL_LIMIT_MOST: u8 = 55;
pub const THERMAL_LIMIT_DEFAULT: u8 = 45;

/// The folder served to the network the phone is on: not served, served and
/// where, or why it could not be served.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Serving {
    #[default]
    Off,
    Running {
        /// The address a browser on the same network opens. `None` while no
        /// network is joined: the port is open but nothing can reach it yet,
        /// and a made-up address (`http://<phone>:8080/`) read as if it were
        /// one (2026-11-25).
        at: Option<String>,
        /// How many requests it has answered, so the page shows it is alive.
        served: u64,
    },
    Failed(String),
}

/// How a download asked for on the download page stands.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Fetch {
    /// Nothing asked for yet.
    #[default]
    Idle,
    /// How many bytes have come, and how many the server named where it did.
    Running { done: u64, total: Option<u64> },
    Done { path: String, bytes: u64 },
    Failed(String),
    Stopped,
}

/// 应用管理看的是用户装的应用，还是系统分区里的。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppsScope {
    User,
    System,
}

/// 一份留在机主存储里的 vbmeta 备份，页面上按这个列出。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VbmetaKept {
    pub path: String,
    pub name: String,
    pub bytes: u64,
    pub rollback_index: u64,
    pub slot: String,
}

/// 拼音输入：开没开、正在打的串、候选翻到第几页。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pinyin {
    /// 中文模式开着（键盘上那条的「中/EN」键切）。
    pub on: bool,
    /// 正在打的拼音，全是小写字母。
    pub composing: String,
    /// 候选翻到第几页，从 0 起。
    pub page: usize,
}

impl Default for Pinyin {
    /// 默认就是中文：页面本来就是中文的，一进输入框就能打拼音。以前默认关着，
    /// 而那条只在开着时才画，于是「中/EN」这个开关永远没机会按到 —— v82 的
    /// 键盘上方什么都没有，就是这个（2026-11-21）。
    fn default() -> Self {
        Pinyin { on: true, composing: String::new(), page: 0 }
    }
}

/// 录屏这一页和状态栏要的东西：在不在录、从什么时候起、写哪个文件，
/// 以及录成多大、多清楚、多少帧。
#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    /// 正在录。
    pub on: bool,
    /// 这一段开始的时间，毫秒。
    pub since: u64,
    /// 写进去的文件，显示用。
    pub file: String,
    /// 规格，如 `1080×2400 · 30 帧`。
    pub spec: String,
    /// 已录多久，形如 `0:42`；由 `tick` 每秒换一次。
    pub elapsed: String,
    /// 写进文件的帧数，收尾时由外面报回来。
    pub frames: u64,
    /// 分辨率，[`crate::record::SCALES`] 里的第几个。
    pub scale: usize,
    /// 画质，[`crate::record::QUALITIES`] 里的第几个。
    pub quality: usize,
    /// 帧率，[`crate::record::RATES`] 里的第几个。
    pub fps: usize,
    /// 计时胶囊摆在哪儿：左上角的 dp 坐标，`None` 是默认的右上角。拖过一次
    /// 就记住，下一段还从这儿开始。
    pub pill: Option<(f32, f32)>,
    /// 按了暂停，这一段停在那儿。
    pub paused: bool,
    /// 停下的时刻，毫秒。
    pub paused_at: u64,
    /// 这一段一共停了多久，毫秒：已录时长要把它减掉。
    pub held: u64,
    /// 录屏时显示触控白点：手指按下去的位置画一枚白点、松手后淡出，像
    /// 小米系统录屏的触控点（2026-12-28）。
    pub show_touch: bool,
}

impl Default for Record {
    /// 一上来是标准档：面板的一半、中等画质、30 帧 —— 编码有富余，画面真在动。
    fn default() -> Self {
        Record {
            on: false,
            since: 0,
            file: String::new(),
            spec: String::new(),
            elapsed: String::new(),
            frames: 0,
            scale: crate::record::DEFAULT_SCALE,
            quality: crate::record::DEFAULT_QUALITY,
            fps: crate::record::DEFAULT_FPS,
            pill: None,
            paused: false,
            paused_at: 0,
            held: 0,
            show_touch: false,
        }
    }
}

/// 录屏页上那三条能改的：分辨率、画质、帧率。容器只有 MP4，没得选。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordSetting {
    Scale,
    Quality,
    Fps,
}

/// 记住的一张网：名字、SSID 与保护方式；密码不在这里，后台拿名单里的它去连。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedWlan {
    pub ssid: Vec<u8>,
    pub name: String,
    pub security: Security,
}

/// 搜索框找的是哪一类东西：整台机器的功能，还是某一页里的条目。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchScope {
    Features,
    Apps,
    Modules,
    /// 文件管理顶栏那一枚放大镜：在当前那个文件夹里按名字找（2026-11-24）。
    Files,
}

/// One module the phone's own system would load: KernelSU's and Magisk's keep
/// them the same way, a folder each with a `module.prop` beside it, and a
/// `disable` file inside a folder that is switched off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleRow {
    /// The folder's name, which is how the module is known.
    pub id: String,
    pub name: String,
    /// What module.prop says of it: its version and who made it.
    pub note: String,
    /// Its own words about what it does.
    pub about: String,
    pub enabled: bool,
    /// Marked to be removed the next time the phone starts.
    pub removing: bool,
}

/// 一份分区镜像备份，页面上按这个列出。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageCopy {
    /// 文件名里的分区名。
    pub partition: String,
    /// 文件名，`.img` 一起。
    pub file: String,
    pub size: u64,
    /// 旁边那份校验说的值；没有那份文件时为空，写回时就不核对。
    pub sha256: Option<String>,
    /// 写下来的时间，按秒；读不到时为 0。
    pub made: i64,
}

/// Choices the pages show and the user changes, and where installing
/// stands.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    /// The language the pages speak.
    pub lang: Lang,
    /// The language was chosen on the language page, now or at an earlier
    /// start, where otherwise it is the one the system names.
    pub language_chosen: bool,
    pub dark: bool,
    /// 主题：0 亮、1 暗、2 柔光、3 暗光（2026-11-28）。
    pub theme: u8,
    /// 界面风格：经典（原有四套主题）或 Madrid（madrid 风格配色，2026-12-28）。
    pub skin: crate::theme::Skin,
    /// Madrid 皮肤的底色方案（曜石/石墨/极夜/晨雾），2026-12-28。
    pub madrid_theme: crate::theme::MadridKind,
    /// Madrid 皮肤的强调色（跟随配色或八种预设之一），2026-12-28。
    pub madrid_accent: crate::theme::MadridAccent,
    /// Madrid 皮肤按时间自动切换昼夜（07:00–19:00 晨雾，其余曜石），2026-12-28。
    pub madrid_night: bool,
    /// Madrid 皮肤的首页内置壁纸：0 无、1 山脊、2 轨道、3 点阵（2026-12-28）。
    pub madrid_wallpaper: u8,
    /// Madrid 首页的工具格（最多 8 条，可排序、可换；出厂是 MADRID_TOOLS）。
    pub madrid_tools: Vec<Entry>,
    /// Madrid 首页的三张行动卡（最多 3 条，可排序、可换；出厂是 MADRID_ACTIONS）。
    pub madrid_actions: Vec<Entry>,
    /// Madrid 首页编辑页里拎着的那一条：`(0 行动卡 / 1 工具格, 条目)`。
    pub madrid_pick: Option<(u8, Entry)>,
    /// 自定义的强调色（R,G,B）；没有就用主题自带的（2026-11-28）。
    pub accent: Option<(u8, u8, u8)>,
    /// 自定义的背景色（R,G,B）；没有就用主题自带的（2026-11-28）。
    pub background: Option<(u8, u8, u8)>,
    /// 主题颜色页那几块开着没有：壁纸那一块的滑杆、强调色、页面背景、
    /// 磁贴底色（2026-11-28 主人要求可折叠）。
    pub palette_open: [bool; 4],
    /// 控制中心磁贴的底色（R,G,B）；没有就用主题自带的（2026-11-28）。
    pub tile_tint: Option<(u8, u8, u8)>,
    pub wallpaper_dim: f32,
    /// 壁纸缩放：1.0 刚好铺满，越大越放大（2026-11-28）。
    pub wallpaper_zoom: f32,
    /// 取原图哪一块：0..1，0.5 居中（2026-11-28）。
    pub wallpaper_pan_x: f32,
    pub wallpaper_pan_y: f32,
    /// 前景有多实：0 全透（只剩壁纸），1 全不透明。页面上的字压在壁纸
    /// 那一层薄纱上，太薄了字就压不住，所以这一根交给主人自己定
    /// （2026-11-28）。
    pub foreground: f32,
    /// 自己指定的壁纸文件夹：里面的图都拿来当壁纸（2026-11-28）。
    pub wallpaper_dir: String,
    /// 那个文件夹里找出来的图，存的是完整路径。
    pub wallpaper_dir_files: Vec<String>,
    /// 列那个文件夹时出的错，没有就是 `None`。
    pub wallpaper_dir_note: Option<String>,
    /// 选的是哪个文件（有它就压过内置那四张）。
    pub wallpaper_file: Option<String>,
    /// 输路径那一页的草稿。
    pub wallpaper_dir_edit: String,
    /// 解码好的壁纸，跟 `wallpaper` 对上才算数。
    pub wallpaper_paper: Option<crate::wallpaper::Wallpaper>,
    /// 原图（按屏幕大小铺满、还没缩放/平移过的）：缩放与平移滑杆每动一下
    /// 都从它重新采一次，不能在已经缩放过的图上再缩一次（2026-11-28）。
    pub wallpaper_original: Option<crate::wallpaper::Wallpaper>,
    /// 挑壁纸页那几张缩略图，每张只解一次（2026-11-28）。
    pub wallpaper_thumbs: std::collections::BTreeMap<usize, crate::wallpaper::Wallpaper>,
    pub brightness: f32,
    /// 手指还按在亮度滑杆上时，面板照旧停在这个值上：拖动的那几十帧一次也
    /// 不写背光，抬手才写最终值（2026-12-12：每帧写面板会爆闪，两端还会出
    /// 黑直角）。
    pub brightness_held: Option<f32>,
    /// How long the screen stays on with nothing touched, by its place in
    /// [`SCREEN_OFF`].
    pub screen_off: usize,
    /// The clock and the times on the pages keep the time zone the
    /// installed system is set to, where that is known.
    pub follow_system_zone: bool,
    /// The time zone chosen on its pages, by its place in [`TIME_ZONES`],
    /// which the clock keeps while the system's is not followed or not
    /// known.
    pub time_zone: usize,
    /// The time zone the installed system is set to, as far as it is
    /// known: read from the data partition once it opens, and until then
    /// the one read at an earlier start, or the one the system is built to
    /// start in.
    pub system_zone: Option<SystemZone>,
    /// The time, in Unix seconds and to the minute, at which the time zone
    /// pages tell how far each zone is from UTC.
    pub now: i64,
    pub vibrate: bool,
    /// 上一次解出来的锁屏是哪一种（图案 / 数字 / 混合），存在 /metadata 上，
    /// 这次起来先用它画键盘：不然一台混合密码的机器每次都先弹数字键盘，
    /// 等锁类型读出来再换成 26 键（2026-12-02 用户报）。
    pub lock_hint: Option<crate::app::decrypt::Keys>,
    /// How strongly the motor taps, from 0 at the slider's left end to 1
    /// at its right.
    pub vibration: f32,
    /// A computer connected over USB is offered internal storage.
    pub file_transfer: bool,
    /// 首页条目的自定义名字：`Entry::id()` → 名字；没在里面的用页面自带的名字。
    pub entry_names: std::collections::BTreeMap<String, String>,
    /// 首页顶上那个大字；空着就是 Skyward。
    pub home_title: String,
    /// 改它的时候输入框里的字（2026-11-27）。
    pub home_title_edit: String,
    /// 存储里的布局文件；还没读过是 `None`。
    pub layouts: Option<Result<Vec<crate::layout::File>, String>>,
    /// 挑布局位置时正在看的目录，以及这是在挑导出位置（真）还是挑要导入
    /// 的文件（假）（2026-11-27）。
    pub layout_dir: Folder,
    pub layout_exporting: bool,
    /// 「其他」摆在分组之间的哪个位置：`None` 是末尾（老设置就是这样）。
    /// 它在首页与排序页都能上下挪，但不能删：删掉的分组的条目都落到这里。
    pub home_rest_at: Option<usize>,
    /// 正在改名的那一条，以及名字页输入框里的字（2026-11-27）。
    pub entry_edit: Option<Entry>,
    pub entry_name: String,
    /// 文件传输的服务此刻是否真的在跑：首页开关只说要什么，这一项说实际。
    /// 由 ui.rs 每轮写回（2026-11-27）。
    pub transfer_running: bool,
    /// 文件传输的服务此刻是否真的在跑：开关只说要什么，这一项说实际。
    /// 由 ui.rs 每轮写回（2026-11-28）。
    pub reboot: usize,
    /// What the wipe page has chosen, by place in [`WIPES`].
    pub wipe: [bool; WIPES.len()],
    /// What each part of the wipe page takes, as measured on the data
    /// partition, beside the part's name (0.6.1).
    pub wipe_sizes: [Option<u64>; WIPES.len()],
    /// What a factory reset that keeps the users' files leaves of internal
    /// storage (0.6.1).
    pub wipe_keep: Keep,
    /// A reset that keeps the users' files keeps the second system too.
    pub keep_systems: bool,
    /// Erasing internal storage on its own leaves the backups in it.
    pub keep_backups: bool,
    /// The phone has a cache partition, which the wipe page then offers.
    pub cache_partition: bool,
    /// How many folders of its own the phone keeps logs in on the data
    /// partition, which erasing the logs takes in.
    pub phone_logs: usize,
    pub pattern: Vec<usize>,
    /// How far the swipe-to-confirm knob is dragged, 0 to 1.
    pub confirm: f32,
    pub install: Install,
    /// Where the package being installed comes from.
    pub source: Source,
    /// The name of the file being installed, when it is one on the phone.
    pub package_name: Option<String>,
    /// 正在等确认、或正在解开的那个模块包的路径。模块不进 installer
    /// 那套流程（它的 update-binary 是给 Magisk 跑的），但确认页上的
    /// 滑条与它记着的这个路径，让「滑过才装」和刷机包一样（2026-12-12）。
    pub module_zip: Option<String>,
    /// How far the bar on the installing page is drawn, 0 to 1: it follows
    /// what the installer reports a moment behind rather than jumping to
    /// it, so that a count written every thirty seconds still reads as one
    /// long job (2026-11-20).
    pub install_share: f32,
    /// The bytes a second the install is going at, as its reports tell.
    pub install_rate: f32,
    /// What update_engine is doing, its latest lines, the newest last: the
    /// page shows them under the bar and lets the older ones go up out of
    /// sight, so a nine-gigabyte package reads as work still going on.
    pub install_log: Vec<String>,
    /// What became of the phone's root as the update was installed: put
    /// back into the boot image it wrote, left for its own manager to
    /// patch, or missed (2026-11-20).
    pub root: Option<skyward_install::root::Rooted>,
    /// What the install script last run showed, its latest lines.
    pub script_output: Vec<String>,
    /// A zip's install script runs only if the zip was signed with one of
    /// the phone's update keys.
    pub check_signature: bool,
    /// The phone keeps its recovery in a partition of each slot, which the
    /// install page then offers to keep Skyward in.
    pub recovery_partitions: bool,
    /// Skyward goes back into the recovery partitions an install writes
    /// over.
    pub keep_recovery: bool,
    /// 装东西之前至少要有的电量，百分比；电池低于它就不开始。
    pub min_battery: u8,
    /// How Skyward went back into the recovery partitions the install
    /// wrote over, where it did.
    pub reflash: Option<Reflash>,
    /// The mount page's partitions, as the runtime last read them, or why
    /// it could not.
    pub mounts: Result<Vec<MountRow>, String>,
    /// `by-name` 里的分区，名字与大小；还没读回来时是 `None`，读失败是
    /// `Some(Err)`，页上把原因写出来。
    pub partitions: Option<Result<Vec<(String, u64)>, String>>,
    /// 分区页上选中的那个分区，按它在分区表里的位置。
    pub dump_pick: Option<usize>,
    /// 备份文件夹里已有的分区镜像，新的在前。
    pub image_copies: Option<Result<Vec<ImageCopy>, String>>,
    /// 镜像页上选中的那份，按它在清单里的位置。
    pub image_pick: Option<usize>,
    /// 对选中的那份做什么：写回还是删除。
    pub image_action: ImageAction,
    pub mount_failure: Option<MountFailure>,
    /// Which of [`BACKUP_PARTS`] a backup takes.
    pub backup: [bool; 4],
    /// Where a backup goes.
    pub backup_to: Place,
    /// 这一次备份叫什么：空着就按开备份的时间起名（2026-12-12）。
    pub backup_name: String,
    /// 这一次备份的注释：留空就不带（0.6.1）。
    pub backup_note: String,
    pub compress: bool,
    pub verify: bool,
    /// The backups found, newest first, those that cannot be read last.
    pub backups: Vec<BackupEntry>,
    /// The backup the restore page shows, as it was found, and which of its
    /// parts to restore.
    pub restore: Option<(BackupEntry, [bool; 4])>,
    /// Backing up or restoring under way, or how it last ended.
    pub backup_job: Option<BackupJob>,
    /// Which logs to export: the recovery's, the kernel's, logcat's, and
    /// the records the kernel kept across the last start (2026-12-14).
    pub logs: [bool; 4],
    /// Where the logs go: 0 for the temporary folder, 1 for internal
    /// storage.
    pub logs_to: usize,
    /// What the phone's boot control holds of the slots, as the runtime
    /// last read it for the slot or reboot page, or why it could not.
    pub boot_slots: Option<Result<BootSlots, String>>,
    /// The slot picked on the slot page to start next; with none picked,
    /// the page shows the one the boot control starts next.
    pub next_slot: Option<Slot>,
    /// The phone has what a second system needs: boot and init_boot
    /// partitions in both slots, which a switch writes, and recovery
    /// partitions apart from them, which keep Skyward through it.
    pub dual_boot: bool,
    /// Whether this build offers to update itself, as its device says.
    pub updates: bool,
    /// The modules installed for the phone's own system, read when the page
    /// opens: the folder each sits in, what its module.prop says of it, and
    /// whether it is switched on.
    pub modules: Option<Result<Vec<ModuleRow>, String>>,
    /// The module the detail page shows, by its place in the list.
    pub module_at: Option<usize>,
    /// The apps installed in the data partition, read when the page opens.
    pub apps: Option<Result<Vec<crate::app::dataapp::DataApp>, String>>,
    /// The app the detail page shows, by its place in the list.
    pub app_at: Option<usize>,
    /// 从系统应用页点进详情时记的是它的下标（同步自 Ff428，2026-11-28）。
    pub sys_at: Option<usize>,
    /// Each app's icon as pixels ready to draw: width, height and RGBA, the
    /// same order as `apps`.
    pub app_icons: Vec<(u32, u32, Vec<u8>)>,
    /// 模块管理这一页看到的第几屏。
    pub module_page: usize,
    /// 应用管理这一页看到的第几屏（一屏装不下一百多个应用）。
    pub app_page: usize,
    /// 应用管理当前显示哪一类：用户应用或系统应用。
    pub apps_scope: AppsScope,
    /// 系统分区的预装应用，只读页用；没有读过就是 None。
    pub sys_apps: Option<Vec<crate::app::dataapp::DataApp>>,
    /// 只读页看到第几屏。
    pub sys_page: usize,
    /// 系统应用详情页显示的是哪一个：有了它，详情页就从系统应用里取，
    /// 没有就从用户应用里取。
    pub app_disabled: Option<std::collections::BTreeMap<String, bool>>,
    /// 系统停止/启用的请求排着队，下次系统启动后执行。
    pub app_state_queued: std::collections::BTreeMap<String, bool>,
    /// 槽位是从「当前运行的系统」推出来的，不是问启动控制问到的：那一刻
    /// 它没起来，页面得说明白（2026-11-23）。
    pub slot_from_running: bool,
    /// 点过多少次翻页：用来判断点击到底有没有进来。
    pub app_page_taps: u32,
    /// 进过多少次应用管理这一页。
    pub app_arrivals: u32,
    /// 上一次落在翻页键上的点击：坐标与方向，用来核对是不是点错了键。
    pub page_tap: Option<(f32, f32, i32)>,
    /// 点在翻页那一条带上却没命中任何控件时的坐标。
    pub page_miss: Option<(f32, f32)>,
    /// 点在翻页带上却没命中时记下的意图：右半边 +1，左半边 -1。等翻页键画出来再执行。
    pub page_pending: Option<i32>,
    /// 最近一次画出来的总页数（用于核对翻页键是否已经在画面上）。
    pub pages_shown: usize
,
    /// 应用管理里等确认卸载的那个应用。
    pub app_confirm: Option<usize>,
    /// 模块管理里等确认卸载的那个模块。
    pub module_confirm: Option<usize>,
    /// A copy or a move waiting to be told where it goes: the phone or the
    /// drive, asked before the folder it lands in is walked to.
    pub place_ask: Option<crate::app::FileOp>,
    /// The systems, as the runtime last read them, or why it could not;
    /// none until it has.
    pub systems: Option<Result<Overview, String>>,
    /// The system picked on the systems page to start next; with none
    /// picked, the page shows the one that starts.
    pub system_pick: Option<Who>,
    /// Work on the systems under way.
    pub systems_work: Option<SystemsWork>,
    /// Why the second system's start stopped, as its first program told
    /// it, which the systems page shows.
    pub system_notice: Option<String>,
    /// Where the data partition stands, and what is typed at the screen
    /// lock its users' own files wait on.
    pub data: Data,
    /// Until when the secure hardware holds off further tries at the screen
    /// lock, on the runtime's own clock in milliseconds, and how many
    /// seconds of that wait are left to show (0.6.1).
    pub hold_off: Option<u64>,
    pub hold_off_left: u64,
    /// How far the ring about the decrypt page's sign has turned, 0 to 1.
    pub data_phase: f32,
    /// How far opening the data partition has come, 0 to 1, as the work last
    /// reported it. The bar on the page runs toward it and never past it by
    /// much, so that it cannot promise work that is not done.
    pub data_reported: f32,
    /// Where that bar stands, 0 to 1: it only ever moves forward.
    pub data_progress: f32,
    /// Whether the phone's own parts -- its partitions, its drivers and its
    /// services -- are up. The decrypt page says it waits for them until they
    /// are, rather than that it is at the partition.
    pub prepared: bool,
    pub code: String,
    /// What is typed in the search field.
    pub search: String,
    /// 搜索页在找什么：功能，还是应用、模块列表里的条目。
    pub search_scope: SearchScope,
    /// 搜索页与终端页的键盘摆着没有：点输入区摆出来，按键盘上的「搜索」
    /// /「回车」收回去，手指上下划一把也收回去。收起来时整页都让给内容，
    /// 手指滚得动（2026-11-30 用户报：文件搜索页键盘一直占着下半屏；
    /// 后来说「划动屏幕，键盘要收回去」「搜索界面和终端都这样呼出键盘」）。
    pub keys_up: bool,
    /// The on-screen keyboard's layer.
    pub layer: Layer,
    /// 英文键盘的大写锁定：快速双击 Shift 打开，再按一次 Shift、切到中文
    /// 或换页时关掉。锁着时字母一直大写，键面停在大写层。
    pub caps_lock: bool,
    /// 拼音输入的状态，键盘上方那条读它。
    pub pinyin: Pinyin,
    /// 录屏的状态，页面与状态栏读它。
    pub record: Record,
    /// 控制中心摆着哪些磁贴，按摆的顺序；没存过时是 [`DEFAULT`] 那十二个。
    pub tiles: Vec<Tile>,
    /// The key of the on-screen keyboard, or the choice of a list open over
    /// the page, a finger holds down.
    pub held: Option<Action>,
    /// The folder the file manager shows.
    pub files: Folder,
    /// The folder the OTG page shows.
    pub otg: Folder,
    /// The screen lock is about to be kept, and the risk of keeping it is
    /// shown before it is.
    pub asking_remember: bool,
    /// The entry the file page shows was opened on the OTG page, so its path
    /// is measured from the top of the drive rather than the owner's storage.
    pub file_on_drive: bool,
    /// The date the lock screen shows under the clock, as the phone's own
    /// lock screen shows it.
    pub date: String,
    /// The order the file manager shows entries in, kept between starts.
    /// 排序那一组收进了面板里：面板开着没有（2026-11-24）。
    pub sort_panel: bool,
    pub sort: SortKey,
    pub sort_desc: bool,
    pub folders_first: bool,
    /// The folder of internal storage a file to install is chosen in, its
    /// path from the top of the storage.
    pub storage: Folder,
    /// The USB drive plugged in, as the runtime last found it, and the
    /// folder of it a file to install is chosen in, its path from the top
    /// of the drive.
    pub usb_drive: Option<UsbDrive>,
    pub drive: Folder,
    /// The entry the file page describes.
    pub file: Option<FileRow>,
    pub fastboot: Fastboot,
    pub erase: Erase,
    pub asked: Asked,
    /// The entry picked to copy or move, while a folder for it is looked
    /// for.
    pub clip: Option<Clip>,
    /// What is typed as an entry's new name.
    pub new_name: String,
    /// 名字页这一次是给谁起名：文件/文件夹改名、新建文件夹、还是备份命名
    /// （2026-12-12，三个入口共用一页输入）。
    pub naming: Naming,
    /// 新建文件夹时打进去的名字。
    pub folder_name: String,
    /// 认不出是什么的镜像：它在这一台上的完整路径，等着挑一个分区写进去。
    pub raw_image: Option<String>,
    /// The text file the editor page shows, as typed so far.
    pub editor: Option<Editor>,
    /// Deleting the entry the file page shows, or the backup the restore
    /// page shows, was asked for; a swipe confirms it.
    pub asking_delete: bool,
    /// The picture the phone shows for its owner, and the name it gives
    /// itself: both are on the encrypted data partition, so they come once it
    /// is open, and the home page shows a row of them once they do.
    pub avatar: Option<crate::avatar::Avatar>,
    pub device_name: Option<String>,
    /// The file manager is choosing several entries: the names it has chosen,
    /// in the folder it shows.
    pub choosing: bool,
    pub chosen: std::collections::BTreeSet<String>,
    /// Deleting the entries chosen was asked for: their full paths, waiting on
    /// the swipe that confirms it.
    pub asking_many: Option<Vec<String>>,
    /// A copy or move waiting on what to do with the names taken where it
    /// goes, and those names.
    pub clash: Option<(Clip, String, Vec<String>)>,
    /// Work on files under way, or how it last ended.
    pub job: Option<FileJob>,
    /// Giving the data partition's files their SELinux labels under way, or
    /// how it last ended.
    pub relabel: Option<RelabelJob>,
    /// The filesystem page's partitions, as the runtime last read them, or
    /// why it could not; none until it has.
    pub filesystems: Option<Result<Vec<FsRow>, String>>,
    /// Which of them the page for one shows, and what it is to do to it:
    /// a repair, which leaves what it holds as it is, until another is
    /// chosen.
    pub fs_chosen: usize,
    pub fs_action: FsAction,
    /// Work on whole partitions under way, or how it last ended.
    pub part_work: Option<PartWork>,
    /// Where an update the system installed stands, as the runtime last
    /// read it.
    pub update: Standing,
    /// What the runtime last read from the charger: the power it delivers,
    /// the protocol it negotiated, and the most it has given this charge.
    pub charge: ChargeNow,
    /// The battery's temperature in tenths of a degree, as the charge page
    /// last read it, which the battery card shows.
    pub battery_temp: Option<i32>,
    /// Whether the kernel's own node says the battery passed its check, which
    /// is what decides the current the charge may draw.
    pub fast_charge_kernel: bool,
    /// How fast the phone is let to charge, as the page offers it.
    pub charge_mode: ChargeMode,
    /// Whether the charge is stepped down when the battery gets too warm, and
    /// how warm is too warm in whole degrees Celsius.
    pub thermal_guard: bool,
    pub thermal_limit: u8,
    /// The WLAN, as the runtime last told it; none on a phone whose WLAN the
    /// recovery does not bring up.
    pub wlan: Option<Wlan>,
    /// Whether the screen lock that opened the user's files is kept for the
    /// starts that follow, so the decrypt page needs nothing typed.
    pub remember: bool,
    /// The folder served to the network, where it is served and how many
    /// requests it has answered; and whether it is being chosen, the file
    /// manager shown for it.
    pub serving: Serving,
    pub picking: bool,
    /// Both of verified boot's checks in the slot the phone runs from, as
    /// read, as the page has turned them before the swipe, and what the last
    /// write said.
    pub avb: Option<Result<(bool, bool), String>>,
    pub avb_pending: Option<(bool, bool)>,
    pub avb_notice: Option<String>,
    /// 存下来的 vbmeta 备份，新的在前。
    pub vbmeta_kept: Option<Result<Vec<VbmetaKept>, String>>,
    /// 备份、列出、写回之后的一句话。
    pub vbmeta_note: Option<String>,
    /// 选中要写回的是第几份。
    pub vbmeta_choice: Option<usize>,
    /// The address typed on the download page, how its download stands, and
    /// where the page another device types an address for it is.
    pub fetch_url: String,
    pub fetch: Fetch,
    pub fetch_portal: Option<String>,
    /// Whether the WLAN opens as the recovery starts, and whether the
    /// password of the network joined last is kept with the network itself.
    pub wlan_auto: bool,
    pub wlan_keep: bool,
    /// 记住的那些网（/metadata 里那份名单，最近用过的在前）：密码留在后台，
    /// 页面上只有名字与保护方式（2026-11-24）。到了有其中一张的地方，点一下
    /// 就用记住的密码连它。
    pub wlan_saved: Vec<SavedWlan>,
    /// The network the password page is for, and what is typed there.
    pub joining: Option<Network>,
    /// The network the details page is of, as it was found.
    pub details: Option<Network>,
    /// The network the page that adds one is adding.
    pub adding: Option<Adding>,
    /// The password typed on the password page or the page that adds a
    /// network, and whether it shows.
    pub password: String,
    pub show_password: bool,
    /// 手动 IP：勾了就用 `static_ip` 那一组，不勾就问 DHCP（2026-11-29）。
    pub static_on: bool,
    pub static_ip: crate::settings::StaticV4,
    /// 手动 IP 页上正在打的那一格。
    pub static_field: Field,
    /// 自己建的首页分组，想建几个建几个。
    pub home_sections: Vec<Section>,
    /// 单独放在首页最上面的条目（不进任何分组）。
    pub home_top: Vec<Entry>,
    /// 没进任何分组、也不置顶的条目，落在首页最下面的「其他」里。
    pub home_rest: Vec<Entry>,
    /// 「其他」在首页折起来了，以及它的名字（空着用「其他」）。
    /// 排序页上正被拎着的那一条，以及它跟到哪儿（页面坐标里那一行的顶）。
    /// 画的时候它从列表里拿掉、单独画在手指底下（2026-11-28）。
    pub home_drag: Option<(Entry, f32)>,
    /// 排序页上一栏刚挪过：它在画面上第几个、还要从多少行外滑回来。
    /// 每 16 ms 衰减一半，滑到位就清掉（2026-11-28，照系统设置的观感）。
    /// 手动 IP 页上填的值（地址、掩码、网关、DNS），以及键盘现在进哪一格。
    /// 手动 IP 现在生效，而不是 DHCP。2026-11-27。
    /// 自己建的首页分组，想建几个建几个。2026-11-27。
    pub home_rest_collapsed: bool,
    /// 记住每一栏打开还是折着：开着就按上次的来，关掉就每次起来全折起
    /// （同步自 Ff428，2026-11-28）。
    pub home_keep_open: bool,
    pub home_rest_name: String,
    /// 排序页拎着的那一条。
    pub home_pick: Option<Entry>,
    /// 按住拖起来的那一条，和它现在画在整页的哪个 y（同步自 Ff428，
    /// 2026-11-28）。
    pub home_slide: Option<(usize, f32)>,
    /// 排序页上正被拎着的那一栏：画它的标题条时点亮，让人看得见手上有东西
    /// （2026-12-02 用户：长按拖动「没有效果」——其实是抓到了，只是没有任何
    /// 动静，直到跨过邻居才换位）。
    pub home_grab: Option<usize>,
    /// 正在改名/新建的那个分组：`None` 是新建。
    pub section_edit: Option<usize>,
    /// 二级页正在看的那一栏。
    pub section_view: Option<usize>,
    /// 改名页上打的字，与挑的图标。
    pub section_name: String,
    pub section_icon: crate::icons::Icon,
    /// 正在给栏目图标挑的颜色（2026-11-28）。
    pub section_icon_color: Option<(u8, u8, u8)>,
    /// 名字页改的是「其他」而不是某个分组（它不能删）。2026-11-27。
    pub section_rest: bool,
    pub update_server: bool,
    pub check: Check,
    pub have: Have,
    /// Downloading the newest system's full package, or how that last
    /// ended.
    pub download: Option<DownloadJob>,
    pub skyward_check: SkywardCheck,
    /// Updating Skyward, or how that last ended.
    pub skyward_job: Option<SkywardJob>,
    /// How fast data went over the network joined in the last second.
    pub traffic: Traffic,
    /// KernelSU 的现状：打开页时读一次，读不到时是为什么。
    pub kernel_su: Option<Result<KernelSuStatus, String>>,
    /// 页上选中的 KMI，按它在列表里的位置。
    pub kernel_su_kmi: Option<usize>,
    /// 写入 KernelSU 走到哪一步、结果如何。
    pub kernel_su_job: Option<KernelSuJob>,
    /// 本地选的内核模块（.ko）路径，没有就用 KMI 自带的。
    pub kernel_su_ko: Option<String>,
    /// Magisk 的现状。
    pub magisk: Option<Result<MagiskStatus, String>>,
    /// 写入 Magisk 走到哪一步、结果如何。
    pub magisk_job: Option<KernelSuJob>,
    /// 正在下的这一份：已下字节、总字节（不知道时 None）、每秒字节。
    pub root_bytes: Option<(u64, Option<u64>, u64)>,
    /// 在线最新的 KernelSU 与 Magisk 版本号。
    pub latest_kernelsu: Option<String>,
    pub latest_magisk: Option<String>,
}

/// 放壁纸的文件夹：往这儿丢 jpg/png，挑壁纸那一页就能选到
/// （2026-11-28 主人指定）。
///
/// recovery 里**没有 emulated 存储**：`/storage/emulated/0` 那个 FUSE 视图是
/// Android 起来之后才建的，recovery 只把 userdata 直接挂在 `/sdcard`
/// （这台机上 `/dev/block/dm-9`）。同一个文件夹因此有三个写法，按顺序取第一个
/// 存在的那个 —— 2026-11-29 真机：`/sdcard/Skyward` 里躺着 5 张图，而按老常量
/// 去读 `/storage/emulated/0/Skyward` 只会拿到 `ENOENT`。
pub const WALLPAPER_DIRS: [&str; 3] = [
    "/sdcard/Skyward",
    "/storage/emulated/0/Skyward",
    "/data/media/0/Skyward",
];

/// 这一台上真能读的那个默认文件夹。一个都还没挂上就按第一个算 ——
/// `/sdcard` 是挂载点本身，挂上来就有了。
pub fn default_wallpaper_dir() -> String {
    WALLPAPER_DIRS
        .iter()
        .find(|dir| std::path::Path::new(dir).is_dir())
        .copied()
        .unwrap_or(WALLPAPER_DIRS[0])
        .to_string()
}

impl Default for State {
    fn default() -> Self {
        State {
            lang: Lang::Hans,
            language_chosen: false,
            dark: false,
            theme: 0,
            skin: crate::theme::Skin::Classic,
            madrid_theme: crate::theme::MadridKind::Obsidian,
            madrid_accent: crate::theme::MadridAccent::Theme,
            madrid_night: false,
            madrid_wallpaper: 0,
            madrid_tools: crate::app::MADRID_TOOLS.to_vec(),
            madrid_actions: crate::app::MADRID_ACTIONS.to_vec(),
            madrid_pick: None,
            accent: None,
            background: None,
            palette_open: [false; 4],
            tile_tint: None,
            wallpaper_dim: 0.35,
            wallpaper_zoom: 1.0,
            wallpaper_pan_x: 0.5,
            wallpaper_pan_y: 0.5,
            foreground: 0.8,
            // 主人指定的壁纸文件夹：往这里丢图就能选（2026-11-28）。
            wallpaper_dir: default_wallpaper_dir(),
            wallpaper_dir_files: Vec::new(),
            wallpaper_dir_note: None,
            wallpaper_file: None,
            wallpaper_dir_edit: String::new(),
            wallpaper_paper: None,
            wallpaper_original: None,
            wallpaper_thumbs: Default::default(),
            brightness: SLIDER_START,
            brightness_held: None,
            // Two minutes.
            screen_off: 3,
            follow_system_zone: true,
            time_zone: listed(FIRST_ZONE).expect("the first zone is one listed"),
            system_zone: None,
            now: 0,
            vibrate: true,
            lock_hint: None,
            // The default tap is 0.7 of the full strength: at the slider's
            // own start the motor is barely felt on this phone (2026-11-13).
            entry_names: std::collections::BTreeMap::new(),
            home_title: String::new(),
            home_title_edit: String::new(),
            layouts: None,
            layout_dir: Folder::new("/sdcard"),
            layout_exporting: true,
            home_rest_at: None,
            entry_edit: None,
            entry_name: String::new(),
            transfer_running: false,
            vibration: 0.7,
            file_transfer: true,
            reboot: 0,
            wipe: [false; WIPES.len()],
            wipe_sizes: [None; WIPES.len()],
            wipe_keep: Keep::Nothing,
            keep_systems: false,
            keep_backups: false,
            cache_partition: false,
            phone_logs: 0,
            pattern: Vec::new(),
            confirm: 0.0,
            install: Install::Idle,
            source: Source::Computer,
            package_name: None,
            module_zip: None,
            install_share: 0.0,
            install_rate: 0.0,
            install_log: Vec::new(),
            root: None,
            script_output: Vec::new(),
            check_signature: false,
            recovery_partitions: false,
            keep_recovery: true,
            min_battery: 15,
            reflash: None,
            mounts: Ok(Vec::new()),
            partitions: None,
            dump_pick: None,
            image_copies: None,
            image_pick: None,
            image_action: ImageAction::Restore,
            mount_failure: None,
            backup: [true, true, false, true],
            backup_to: Place::Storage,
            backup_name: String::new(),
            backup_note: String::new(),
            compress: false,
            verify: true,
            backups: Vec::new(),
            restore: None,
            backup_job: None,
            logs: [true, true, true, true],
            logs_to: 0,
            boot_slots: None,
            next_slot: None,
            dual_boot: false,
            updates: true,
            modules: None,
            module_at: None,
            apps: None,
            app_at: None,
            sys_at: None,
            app_icons: Vec::new(),
            module_page: 0,
            app_page: 0,
            apps_scope: AppsScope::User,
            sys_apps: None,
            sys_page: 0,
            app_disabled: None,
            app_state_queued: std::collections::BTreeMap::new(),
            slot_from_running: false,
            app_page_taps: 0,
            app_arrivals: 0,
            page_tap: None,
            page_miss: None,
            page_pending: None,
            pages_shown: 0,
            app_confirm: None,
            module_confirm: None,
            place_ask: None,
            systems: None,
            system_pick: None,
            systems_work: None,
            system_notice: None,
            data: Data::Closed,
            hold_off: None,
            hold_off_left: 0,
            data_phase: 0.0,
            data_reported: 0.0,
            data_progress: 0.0,
            prepared: false,
            code: String::new(),
            search: String::new(),
            search_scope: SearchScope::Features,
            // 默认摆着：从首页搜索条飘进来就是来打字的。
            keys_up: true,
            layer: Layer::Letters,
            caps_lock: false,
            pinyin: Pinyin::default(),
            record: Record::default(),
            tiles: DEFAULT.to_vec(),
            held: None,
            files: Folder::new("/"),
            otg: Folder::new(""),
            asking_remember: false,
            file_on_drive: false,
            date: String::new(),
            sort_panel: false,
            sort: SortKey::Name,
            sort_desc: false,
            folders_first: true,
            storage: Folder::new(""),
            usb_drive: None,
            drive: Folder::new(""),
            file: None,
            fastboot: Fastboot { running: false, link: UsbLink::Unplugged },
            erase: Erase::default(),
            asked: Asked::default(),
            clip: None,
            new_name: String::new(),
            naming: Naming::Entry,
            folder_name: String::new(),
            raw_image: None,
            editor: None,
            asking_delete: false,
            avatar: None,
            device_name: None,
            choosing: false,
            chosen: std::collections::BTreeSet::new(),
            asking_many: None,
            clash: None,
            job: None,
            relabel: None,
            filesystems: None,
            fs_chosen: 0,
            fs_action: FsAction::Repair,
            part_work: None,
            update: Standing::None,
            charge: ChargeNow::default(),
            battery_temp: None,
            fast_charge_kernel: false,
            charge_mode: ChargeMode::default(),
            thermal_guard: true,
            thermal_limit: THERMAL_LIMIT_DEFAULT,
            wlan: None,
            remember: false,
            serving: Serving::Off,
            picking: false,
            avb: None,
            avb_pending: None,
            avb_notice: None,
            vbmeta_kept: None,
            vbmeta_note: None,
            vbmeta_choice: None,
            fetch_url: String::new(),
            fetch: Fetch::Idle,
            fetch_portal: None,
            wlan_auto: false,
            wlan_keep: true,
            wlan_saved: Vec::new(),
            joining: None,
            details: None,
            adding: None,
            password: String::new(),
            show_password: false,
            static_on: false,
            static_ip: crate::settings::StaticV4::default(),
            static_field: Field::Address,
            home_sections: Vec::new(),
            home_top: Vec::new(),
            home_rest: crate::app::home::default_rest(),
            home_drag: None,
            home_slide: None,
            home_grab: None,
            home_rest_collapsed: false,
            home_keep_open: false,
            home_rest_name: String::new(),
            home_pick: None,
            section_edit: None,
            section_view: None,
            section_name: String::new(),
            section_icon: crate::icons::Icon::Layers,
section_icon_color: None,
            section_rest: false,
            update_server: false,
            check: Check::Idle,
            have: Have::Nothing,
            download: None,
            skyward_check: SkywardCheck::Idle,
            skyward_job: None,
            traffic: Traffic::default(),
            kernel_su: None,
            kernel_su_kmi: None,
            kernel_su_job: None,
            kernel_su_ko: None,
            magisk: None,
            magisk_job: None,
            root_bytes: None,
            latest_kernelsu: None,
            latest_magisk: None,
        }
    }
}

impl State {
    /// The key of the on-screen keyboard a finger holds down.
    /// 拼音候选的全部、每一页几个、当前页（已经夹在范围内）。
    pub fn pinyin_view(&self) -> (Vec<crate::pinyin::Pick>, usize) {
        let picks = crate::pinyin::options(&self.pinyin.composing);
        let per = crate::pinyin::PER_PAGE;
        let pages = picks.len().div_ceil(per).max(1);
        (picks, pages)
    }

    /// 这一页要显示的候选，最多 `PER_PAGE` 个。
    pub fn pinyin_page(&self) -> Vec<String> {
        let (picks, pages) = self.pinyin_view();
        let per = crate::pinyin::PER_PAGE;
        let at = self.pinyin.page.min(pages - 1);
        picks.iter().skip(at * per).take(per).map(|p| p.text.clone()).collect()
    }

    pub fn key_held(&self) -> Option<Cap> {
        match self.held {
            Some(Action::Type(cap)) => Some(cap),
            _ => None,
        }
    }

    /// The folder the list on page `screen` shows: the file manager's, or
    /// a place's to choose a file to install in.
    pub fn folder(&self, screen: Screen) -> &Folder {
        match screen {
            Screen::Files => &self.files,
            Screen::FilesOtg => &self.otg,
            Screen::Choose(Place::Storage) => &self.storage,
            Screen::Choose(Place::UsbDrive) => &self.drive,
            Screen::LayoutBrowse => &self.layout_dir,
            other => unreachable!("{other:?} lists no folder"),
        }
    }

    pub(super) fn folder_mut(&mut self, screen: Screen) -> &mut Folder {
        match screen {
            Screen::Files => &mut self.files,
            Screen::FilesOtg => &mut self.otg,
            Screen::Choose(Place::Storage) => &mut self.storage,
            Screen::Choose(Place::UsbDrive) => &mut self.drive,
            Screen::LayoutBrowse => &mut self.layout_dir,
            other => unreachable!("{other:?} lists no folder"),
        }
    }

    /// Whether the files of `place` can be read: internal storage once it
    /// is open, a USB drive once the runtime shows it.
    /// The folder the page shows, as the phone knows it: the OTG page keeps
    /// the folder it shows from the top of the drive, and the file manager the
    /// whole of the path.
    pub fn folder_here(&self, screen: Screen) -> String {
        match screen {
            Screen::FilesOtg => {
                let at = self.otg.path.trim_matches('/');
                match at.is_empty() {
                    true => super::USB_DRIVE.to_string(),
                    false => format!("{}/{}", super::USB_DRIVE, at),
                }
            }
            // A page that lists no folder has nothing to paste into.
            other => match other {
                Screen::Files => self.files.path.clone(),
                Screen::Choose(Place::Storage) => self.storage.path.clone(),
                Screen::Choose(Place::UsbDrive) => self.drive.path.clone(),
                _ => String::new(),
            },
        }
    }

    pub fn place_open(&self, place: Place) -> bool {
        match place {
            Place::Storage => self.data.storage_open(),
            Place::UsbDrive => self.usb_drive == Some(UsbDrive::Shown),
        }
    }

    /// Whether a network is joined and has given an address.
    pub fn online(&self) -> bool {
        matches!(&self.wlan, Some(Wlan { joined: Some(j), .. }) if matches!(j.stage, Joining::Connected(_)))
    }

    /// The newest system the update server told of.
    pub fn newest(&self) -> Option<&Release> {
        match &self.check {
            Check::Answered(Some(r)) => Some(r),
            _ => None,
        }
    }

    /// Whether the full package is being downloaded.
    pub fn downloading(&self) -> bool {
        self.download.as_ref().is_some_and(|d| d.outcome.is_none())
    }

    /// Skyward's newest release, as GitHub told of it.
    pub fn skyward_newest(&self) -> Option<&Newest> {
        match &self.skyward_check {
            SkywardCheck::Answered(n) => Some(n),
            _ => None,
        }
    }

    /// Whether Skyward is being updated.
    pub fn updating_skyward(&self) -> bool {
        self.skyward_job.as_ref().is_some_and(|j| j.outcome.is_none())
    }

    /// Whether the phone has the page `screen`: the WLAN page where the
    /// recovery brings the phone's WLAN up, and updating Skyward where the
    /// phone also keeps its recovery in a partition of each slot.
    /// The apps read for the page, or why they could not be.
    pub fn set_apps(&mut self, list: Result<Vec<crate::app::dataapp::DataApp>, String>) {
        self.apps = Some(list);
    }

    /// The modules read for the page, or why they could not be.
    pub fn set_modules(&mut self, rows: Result<Vec<ModuleRow>, String>) {
        self.modules = Some(rows);
    }

    pub fn offers(&self, screen: Screen) -> bool {
        match screen {
            Screen::Wlan => self.wlan.is_some(),
            Screen::SkywardUpdate => self.updates && self.wlan.is_some() && self.recovery_partitions,
            Screen::Systems => self.dual_boot,
            _ => true,
        }
    }
}
