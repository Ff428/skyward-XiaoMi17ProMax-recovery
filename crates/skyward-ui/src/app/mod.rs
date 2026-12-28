//! The recovery's pages as one machine: what it holds, what touches, keys
//! and the clock do to it, and what it asks of the runtime in return. Each
//! page's own types, methods and tests are in the module named for it.

use crate::canvas::{Canvas, Run};
use crate::charge;
use crate::color::Rgba;
use crate::editor::{self, Editor};
use crate::files::{self, FileType};
use crate::fling::{Fling, Tracker};
use crate::fmt;
use crate::focus::{self, Group, Spot, Stop};
use crate::font::Fonts;
use crate::geom::Rect;
use crate::glow::{self, GlowClock};
use crate::lang::{Lang, Text};
use crate::motion::{self, Spring};
use crate::pages::{self, Band, Ctx};
use crate::sprite::{Blurs, Sprite};
use crate::search;
use crate::settings::Settings;
use crate::term::{self, Term, TermKey};
use crate::theme::Theme;
use crate::tr;
use crate::widgets::{self, Bar, Bolt, Cap, Layer, WlanMark};
use skyward_info::DeviceInfo;
use skyward_install::{Event, ImageKind, Outcome, Reflash, Refusal, Stage, Step};
use skyward_net::download::{Failure, Progress};
use skyward_net::github::{Build, Newest};
use skyward_net::release::{Release, Unanswered};
use skyward_net::supplicant::Security;
use skyward_net::wlan::{Bands, Joined, Network, Power, Stage as Joining, Traffic, Wlan};
use skyward_systems::{Overview, Who};
use skyward_vab::{BootSlots, Hold, Slot, SnapshotState, Standing};

mod act;
mod backup;
mod charging;
mod decrypt;
mod draw;
mod entry;
mod filesystem;
mod frame;
mod home;
mod input;
mod modules;
pub mod dataapp;
mod dataapp_list;
mod install;
mod kernel_su;
mod keys;
mod manager;
mod magisk;
mod mount;
mod nav;
mod partitions;
mod power;
mod prefs;
mod reboot;
mod relabel;
mod scroll;
mod skyward;
mod state;
mod systems;
mod terminal;
#[cfg(test)]
mod testing;
#[cfg(test)]
mod ime_tests;
mod tiles;
mod update;
mod wipe;
mod wlan;

pub use backup::*;
pub use charging::*;
pub use decrypt::*;
pub use entry::*;
pub use filesystem::*;
pub use frame::*;
pub use home::*;
pub use install::*;
pub use kernel_su::*;
pub use manager::*;
pub use magisk::*;
pub use mount::*;
pub use partitions::*;
pub use prefs::*;
pub use reboot::*;
pub use relabel::*;
pub use skyward::*;
pub use state::*;


pub use systems::*;
pub use terminal::*;
pub use tiles::{DEFAULT, TILES, Tile, from_ids, to_text};
pub use update::*;
pub use wipe::*;
pub use wlan::*;

/// The pages of the recovery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Decrypt,
    Home,
    Settings,
    /// 首页排序：一条条拖动/上下调顺序（2026-11-27）。
    HomeOrder,
    /// 给分组起名字（新建或改名）。2026-11-27。
    HomeSection,
    /// 给分组挑一个图标（全部图标里选）。
    HomeIcon,
    /// 给首页的某一条改名（2026-11-27）。
    EntryName,
    /// 改首页顶上那个大字（默认是 Skyward）。2026-11-27。
    HomeTitle,
    /// 布局导出成文件、从文件导入（2026-11-27）。
    Layout,
    /// 挑布局的位置：导出时挑一个目录，导入时挑一个文件（2026-11-27）。
    LayoutBrowse,
    /// 自定义强调色（2026-11-28）。
    Accent,
    /// 界面风格：经典 / Madrid 皮肤，以及 Madrid 的底色、强调色（2026-12-28）。
    UiStyle,
    /// Madrid 皮肤的内置壁纸：无 / 山脊 / 轨道 / 点阵（2026-12-28）。
    UiWallpaper,
    /// Madrid 皮肤首页的编辑页：选/排三张行动卡与八个工具格（2026-12-28）。
    MadridEdit,
    /// 全部功能：一张表列出所有首页条目，点一条直接打开（2026-12-28）。
    AllEntries,
    /// 挑一张内置壁纸（2026-11-28）。
    WallpaperBrowse,
    /// 填一个壁纸文件夹：里面的图都能当壁纸（2026-11-28）。
    WallpaperFolder,
    /// 某一栏自己的页面：栏里条目排序、往里移、移出去、改名删除。
    HomeSectionView,
    Reboot,
    Wipe,
    /// Mounting and unmounting the slot's partitions.
    Mount,
    Install,
    /// A place's folders and the files in them that can be installed, to
    /// choose one.
    Choose(Place),
    /// Installing a package, which the computer sends with `adb sideload`
    /// or which is a file chosen in a place, and how it went.
    Installing,
    About,
    Specs,
    /// How long the screen stays on with nothing touched.
    ScreenOff,
    /// Finding a feature or partition by name, typed on the screen's own
    /// keyboard.
    /// 文件传输：内部存储交给电脑的那一个开关（2026-11-27，首页点进来）。
    FileTransfer,
    Search,
    Backup,
    /// The backups found, to restore one.
    Restore,
    /// One backup, and what to restore from it.
    RestoreBackup,
    /// Backing up or restoring under way, and how it ended.
    BackupJob,
    /// The modules installed for the phone's own system (KernelSU's and
    /// Magisk's), and whether each is switched on.
    Modules,
    /// 被停用过的系统应用：从这里一键启用（同步自 Ff428，2026-11-28）。
    StoppedApps,
    /// One module: what it is, and what can be done with it.
    ModuleInfo,
    /// The apps installed in the phone's data partition, newest first.
    DataApps,
    /// 系统分区里的预装应用：只看，不能动。
    SystemApps,
    /// One of them: what it is, and a way to take it off.
    DataAppInfo,
    Files,
    /// The files on the OTG drive, all of them.
    FilesOtg,
    /// One file, and what can be done with it.
    FileInfo,
    /// The permission bits of the entry the file page shows, a switch each.
    Permissions,
    /// A text file, changed on the screen's keyboard and then saved.
    Editor,
    Terminal,
    /// Giving the data partition's files the SELinux labels the installed
    /// system's rules give them: what it does and a swipe to start, then
    /// how far it has come and how it ended.
    Relabel,
    /// The partitions whose filesystems can be repaired or made afresh as
    /// another.
    Filesystems,
    /// One of them: what it holds, and what to do to it, with a swipe to
    /// do it.
    Filesystem,
    /// Work on whole partitions under way, and how it ended: the
    /// filesystem page's, or what the system asked for before the recovery
    /// started.
    PartWork,
    Language,
    TimeZone,
    /// The time zones of one part of the world, from the one furthest
    /// behind UTC to the one furthest ahead.
    TimeZones(Region),
    /// Saving the logs, as a bug report asks for them.
    Logs,
    /// Where an update the system installed stands, and merging it into
    /// the slot it went to.
    Update,
    /// The files of a folder served to a browser on the network the phone is
    /// on, so a computer moves them in and out without a cable.
    Serve,
    /// A file taken from an address typed on the page's keyboard, or handed
    /// over by a page another device opens.
    Fetch,
    /// What the charger is doing, how fast the phone is let to charge, and how
    /// warm the battery may get before the step is dropped.
    Charge,
    /// Verified boot's two checks in the slot the phone runs from, turned on
    /// or off with a swipe.
    Avb,
    /// Root 自己的页：装了哪个、模块，以及两张在线写入卡。
    Root,
    /// KernelSU 的素材、要写的 KMI，以及写进当前槽的 boot 镜像。
    KernelSu,
    /// KernelSU 页要写的那个 KMI。
    KernelSuKmi,
    /// Magisk 的启动补丁器，以及写进当前槽的 boot 镜像。
    Magisk,
    /// Skyward's newest release, and updating to it: its build for the
    /// phone downloaded and written into the recovery partitions.
    SkywardUpdate,
    /// Skyward's own licence.
    License,
    /// The interface typeface and the terms it is used under.
    FontLicense,
    /// Which slot the phone starts from next.
    Slot,
    /// The installed system and the one Skyward installed beside it: which
    /// of them starts, switching between them, and taking the other away.
    Systems,
    /// The phone's own fastbootd serving the computer's fastboot, and where
    /// to go from it. Its only page, worked with the keys: the partitions
    /// the touchscreen runs from are left out while fastbootd rewrites
    /// super.
    Fastboot,
    /// Erasing what the system asked to erase before the recovery started,
    /// all user data or the cache alone: how far it has come, and where to
    /// go if it stops.
    Erase,
    /// The system could not start Android and asks whether to erase all
    /// user data, which may be what keeps it from starting.
    CantStart,
    /// Something the system asked of the recovery that it does not do.
    Unhandled,
    /// A new name for the entry the file page shows, typed on the screen's
    /// keyboard.
    Rename,
    /// 认不出是什么的镜像写进哪个分区：`by-name` 里的分区挨个挑一个。
    PickPartition,
    /// The folder an entry is copied or moved to already holds that name;
    /// what to do is the user's to choose.
    Clash,
    /// Copying, moving or deleting under way, and how it ended.
    FileJob,
    /// The WLAN switch, the network chosen and how joining it goes, and
    /// the networks in range.
    Wlan,
    /// The password of the network chosen, typed on the screen's keyboard.
    WlanPassword,
    /// The network joined, and the address and the rest it gave.
    WlanNetwork,
    /// A network added by hand: its name, how it is protected and its
    /// password, typed on the screen's keyboard.
    WlanAdd,
    /// 手动 IP：地址、掩码、网关、DNS 四格，和「用这组 / 自动获取」两个选择
    /// （2026-11-29 加回来）。
    WlanStatic,
    /// 任务：安装进行到哪一步、安装脚本最后说了什么、系统更新在下什么。
    Tasks,
    /// 分区管理：`by-name` 里每个分区的名字与大小，同一条路上的导出与写回。
    Partitions,
    /// 分区镜像：把一个分区原样导出成 `.img`，把已有的镜像整份核对后写回，
    /// 或者删掉。
    ImageBackup,
    /// 关机：先说清楚手上没做完的活会被切断，再滑到底关机。
    Shutdown,
    /// 录屏：开始、停止，以及这一段写在哪。
    Record,
}

/// 镜像页上对选中的那份镜像做的事。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageAction {
    /// 整份核对过再写回它的分区。
    Restore,
    /// 删掉这份镜像。
    Delete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirm {
    Reboot,
    Wipe,
    Flash,
    Backup,
    Restore,
    /// Start next from the slot chosen on the slot page.
    Slot,
    /// Erase all user data, as the system offered when it could not start.
    FactoryReset,
    /// Delete the entry the file page shows.
    DeleteEntry,
    /// Delete the backup the restore page shows.
    DeleteBackup,
    /// Write the image chosen on the image page back into its partition.
    ImageRestore,
    /// Delete the image chosen on the image page.
    ImageDelete,
    /// 卸载应用管理里选中的那个应用。
    DeleteApp,
    /// 卸载模块管理里选中的那个模块。
    DeleteModule,
    /// 把确认页上那个 Magisk / KernelSU 模块装进 /data/adb/modules。
    InstallModule,
    /// Keep the screen lock for the starts that follow, with the risk of it
    /// said first.
    KeepLock,
    /// Write the verified boot checks the avb page has turned.
    Avb,
    /// 把 KMI 写进当前槽的 boot 镜像。
    KernelSu,
    /// 把 Magisk 写进当前槽的 boot 镜像。
    Magisk,
    /// Install the update that waits to be agreed to.
    Install,
    /// Install an update that erases all user data after it.
    InstallWipe,
    /// Run the install script of the zip that waits to be agreed to.
    RunScript,
    /// Merge the update that waits in the slot the phone runs from.
    Merge,
    /// Give up an update that would not merge, so the slot starts from its
    /// own partitions again.
    GiveUp,
    /// Give the data partition's files the SELinux labels the installed
    /// system's rules give them.
    Relabel,
    /// Do to the partition the filesystem page shows what it chose.
    Filesystem,
    /// Switch to the system picked on the systems page, and restart into
    /// it.
    SwitchSystem,
    /// Take the other system away.
    RemoveSystem,
    /// Install the system the installer holds with the room chosen.
    InstallSystem,
    /// 写回一份 vbmeta 备份的滑动确认。
    Vbmeta,
    /// 关机页的滑动确认：切断电源，没做完的活就此停下。
    Shutdown,
}

/// What a control does when touched.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Open(Screen),
    /// Change what the file manager sorts by, how, and whether folders stay on
    /// top.
    CycleSort,
    /// 排序的面板开着没有：四枚圆钮里那一枚只开关它（2026-11-24）。
    SortPanel(bool),
    /// 面板里点的那一项，按它排。
    SortTo(SortKey),
    /// 面板里点的那一边：升序还是降序。
    SortDesc(bool),
    /// 从文件管理顶栏那一枚圆钮搜文件。
    SearchFiles,
    /// 搜索结果里点中的那个文件：先回文件管理，再按它打开／进去。
    SearchFileOpen(usize),
    ToggleSortOrder,
    ToggleFoldersFirst,
    /// Turn one of verified boot's checks: `false` is dm-verity, `true` is
    /// the bootloader's own verification.
    Avb(bool),
    /// 备份当前槽的 vbmeta。
    VbmetaDump,
    /// 选中要写回的那一份。
    VbmetaPick(usize),
    /// Start the download the address typed is of, and stop the one under way.
    FetchStart,
    FetchStop,
    /// Take the address from a small file a computer put in Downloads.
    FetchFromFile,
    /// Start serving the folder the file manager shows, or stop.
    ServeToggle,
    /// Choose the folder served: the file manager's, which is opened for it,
    /// and this is the bar it is taken from.
    ServePick,
    ServeUseHere,
    /// Leave the decrypt page for the page it was opened from; the page
    /// the recovery started on, for the home page without keeping it
    /// behind.
    Skip,
    /// Try opening the data partition again, after it did not open.
    OpenData,
    Back,
    /// 主题：0 亮、1 暗、2 玻璃（2026-11-28）。
    Theme(u8),
    /// 切换界面风格：经典 / Madrid（2026-12-28）。
    Skin(crate::theme::Skin),
    /// Madrid 皮肤的底色方案（2026-12-28）。
    MadridKind(crate::theme::MadridKind),
    /// Madrid 皮肤的强调色（2026-12-28）。
    MadridAccent(crate::theme::MadridAccent),
    /// Madrid 皮肤的内置壁纸：0 无、1 山脊、2 轨道、3 点阵（2026-12-28）。
    MadridWallpaper(u8),
    /// 把强调色恢复成主题自带的那个。
    AccentReset,
    /// 把背景色恢复成主题自带的那个。
    BackgroundReset,
    /// 展开/收起主题颜色页的一组颜色卡：0 强调色、1 页面背景、2 磁贴底色
    /// （2026-11-28）。
    FoldPalette(usize),
    /// 磁贴底色回到主题自带的（2026-11-28）。
    TileReset,
    /// 挑壁纸：点一张内置的就换上，或者去掉（2026-11-28）。
    WallpaperPick,
    /// 改壁纸文件夹那个路径（2026-11-28）。
    EditWallpaperDir,
    /// 路径填完了，存下来并去列目录（2026-11-28）。
    WallpaperDirDone,
    /// 用文件夹里的第几张（2026-11-28）。
    WallpaperFile(usize),
    WallpaperClear,
    Toggle(Switch),
    RebootTarget(usize),
    /// Choose or leave out what the wipe page erases.
    WipeItem(Wipe),
    /// A slider's track: touching or dragging it sets the slider's level.
    Slider(Slider),
    /// Mount or unmount the mount page's partition at this index.
    MountToggle(usize),
    /// A swipe-to-confirm track; dragging the knob to the far end confirms.
    Confirm(Confirm),
    /// The pattern grid on the unlock page.
    Pattern,
    /// Start receiving a package over USB.
    Sideload,
    /// Send the image to one of the partitions it fits.
    FlashPartition(usize),
    /// Send the image to these slots.
    FlashSlots(Pick),
    /// Leave the recovery for this target at once.
    RebootTo(Target),
    /// Stop fastboot and bring the recovery's own pages up, without
    /// restarting.
    EnterRecovery,
    /// Leave what the system asked of the recovery for the recovery's own
    /// pages.
    Dismiss,
    /// Keep the screen on for this choice in [`SCREEN_OFF`].
    ScreenOff(usize),
    /// Keep the time zone at this place in [`TIME_ZONES`].
    TimeZone(usize),
    /// Speak this language.
    Language(Lang),
    /// 开始或停止录屏；正在录就停。
    Record,
    /// 换录音的那一档：分辨率、画质、帧率，点一下换下一档。
    RecordSetting(RecordSetting),
    /// 录屏页「显示触控白点」开关（2026-12-28）。
    RecordTouch,
    /// Tick or untick a part of the backup, by its place in
    /// [`BACKUP_PARTS`].
    BackupPart(usize),
    /// Choose the partition on the image page to export, by its place in the
    /// partition table.
    PickDump(usize),
    /// Export the partition chosen into the folder the images live in.
    DumpNow,
    /// Choose one of the images kept, by its place in the list.
    ImagePick(usize),
    /// Do this with the image chosen.
    ImageAction(ImageAction),
    /// Read the images kept again: one copied in over a cable shows here
    /// without leaving the page.
    ImageRefresh,
    /// Send the backup to this place.
    BackupTo(Place),
    /// Open a backup found, by its place in the list, to restore it.
    OpenBackup(usize),
    /// Tick or untick a part of the backup being restored.
    RestorePart(usize),
    /// Stop backing up, or checking a backup before it is restored.
    StopBackup,
    /// Tick or untick a log to export: the recovery's, the kernel's.
    LogPart(usize),
    /// Save the logs to the temporary folder, or to internal storage.
    LogsTo(usize),
    /// Save the logs ticked where they are to go.
    ExportLogs,
    /// Pick this slot to start next; a swipe then switches to it.
    PickSlot(Slot),
    /// Pick this system to start next; a swipe then switches to it.
    PickSystem(Who),
    /// Give the root of the system being installed the size at this place
    /// in those offered.
    SystemSize(usize),
    /// A key of the on-screen keyboard.
    Type(Cap),
    /// A key of the row above the keyboard, the terminal's or the editor's.
    TermKey(TermKey),
    /// Empty the search field.
    ClearSearch,
    /// 搜索页、终端页把键盘摆出来（点了输入区），或者收回去（按了键盘上的
    /// 「搜索」/「回车」，或手指上下划了一把）。收起来整页让给内容，手指
    /// 滚得动（2026-11-30）。
    Keys(bool),
    /// Leave the search, by the round button beside its field.
    CloseSearch,
    /// Open the file manager's entry at this place in the folder: a folder
    /// to look in, a text file to edit, or what can be done with any other.
    OpenEntry(usize),
    /// Copy or move the entry the file page shows onto the OTG drive, or off
    /// it onto the owner's storage.
    ToDrive(FileOp),
    ToPhone(FileOp),
    /// Ask where a copy or a move goes: the phone's own storage or the drive.
    AskPlace(FileOp),
    /// Switch a module on or off, by its place in the list the page shows.
    ModuleToggle(usize),
    /// Mark the module at this place in the list to go at the next start, or
    /// take that mark off.
    ModuleRemove(usize),
    /// Install the zip the file page shows as a module.
    InstallAsModule,
    /// Open the module at this place in the list.
    ModuleOpen(usize),
    /// 选 KernelSU 列表里这个位置的 KMI 来写。
    KernelSuKmi(usize),
    /// 用 KMI 自带的内核模块，不用本地选的。
    KernelSuModuleBuiltIn,
    /// 把备份的 KernelSU 原厂 boot 写回去。
    RestoreKernelSu,
    /// 把备份的 Magisk 原厂 boot 写回去。
    RestoreMagisk,
    /// 模块管理翻一屏：负数往回。
    ModulePage(i32),
    /// 只读的系统应用页翻一屏。
    SysPage(i32),
    /// 打开系统应用页上的这一个：与用户应用一样看详情、导出安装包，
    /// 只是不能卸载（2026-11-19）。
    SysAppOpen(usize),
    /// 把系统应用的安装包导出到内部存储。
    SysAppExport(usize),
    /// 停用系统应用：recovery 里改不了系统的包管理器状态，所以把这条
    /// 请求记下来，由系统启动后自己执行（2026-11-23）。
    /// 已停用列表里的第几条：把它启用回来。
    StoppedEnable(usize),
    SysAppDisable(usize),
    /// 启用系统应用，走同一条路。
    SysAppEnable(usize),
    /// 应用管理换个范围看：用户应用或系统应用。
    AppScope(AppsScope),
    /// 应用管理翻一屏：负数往回。
    AppPage(i32),
    /// 打开搜索页，这一次找的是应用。
    SearchApps,
    /// 打开搜索页，这一次找的是模块。
    SearchModules,
    /// Open the data app at this place in the list.
    DataAppOpen(usize),
    /// Take the data app at this place in the list off the phone.
    DataAppRemove(usize),
    /// Put the question away without doing anything.
    DismissPlace,
    /// Look at the files on the OTG drive.
    FilesOtg,
    /// 一步跳到 `/sdcard`（就是 `/data/media/0`）：手机自己的
    /// 下载、截图、相册都在那儿，不用先回根目录再点 sdcard。
    FilesSdCard,
    /// Open the OTG entry at this place.
    OpenOtgEntry(usize),
    /// Open the terminal in the folder the file manager shows.
    TerminalHere,
    /// Open the entry at this place in a place's folder: a folder to look
    /// in, or the file to install.
    ChooseEntry(usize),
    /// Go up to the folder this many levels below the top of the list
    /// shown, by its place in the path shown over the list.
    OpenAncestor(usize),
    /// Pick the entry the file page shows to copy or move, and look for
    /// where it goes.
    PickEntry(FileOp),
    /// Copy or move the entry picked into the folder shown.
    Paste,
    /// Put the entry picked down again.
    Unpick,
    /// Give the entry the file page shows a new name.
    RenameEntry,
    /// Open the file the file page shows to edit it.
    EditEntry,
    /// Install the file the file page shows.
    InstallEntry,
    /// Write the file the editor page shows as it now stands.
    SaveText,
    /// Open the page of the permissions of the entry the file page shows.
    OpenPermissions,
    /// Turn this permission bit of the entry the file page shows on or off.
    ModeBit(u32),
    /// Ask to delete the entry the file page shows, or the backup the
    /// restore page shows; a swipe then confirms.
    AskDelete,
    /// Put the asking away, leaving the entry as it was.
    CancelDelete,
    /// Start choosing several entries of the folder shown, or stop.
    ChooseMany(bool),
    /// Tick or untick the entry at this place in the folder shown.
    ChooseEntryAt(usize),
    /// Tick or untick every entry of the folder shown.
    ChooseAll,
    /// Copy or move the entries chosen into the folder shown.
    PasteChosen(FileOp),
    /// Ask to delete the entries chosen; a swipe then confirms.
    AskDeleteChosen,
    /// How to go on when a name is taken where an entry goes.
    Resolve(ClashChoice),
    /// Stop giving the data partition's files their labels.
    StopRelabel,
    /// Open the page of the filesystem page's partition at this place.
    OpenFilesystem(usize),
    /// Choose what to do to the partition that page shows.
    ChooseFs(FsChoice),
    /// Stop copying, moving or deleting.
    StopJob,
    /// Join the network at this place in the list of those in range, or
    /// open the page of the one joined.
    JoinNetwork(usize),
    /// Open the details of the network at this place in the list of those
    /// in range.
    NetworkDetails(usize),
    /// The network chosen: its password again once refused, its details
    /// otherwise.
    OpenJoined,
    /// Leave the network joined, and forget it.
    LeaveNetwork,
    /// Look for the networks in range again.
    Rescan,
    /// Open the page that adds a network by hand.
    AddNetwork,
    /// 记住的名单里第几张：用记住的密码直接连它，不管此刻扫没扫到。
    JoinKept(usize),
    /// 从记住的名单里丢掉第几张。
    ForgetKept(usize),
    /// 记住的名单里第几张的详情：在那里可以删掉它。
    KeptDetails(usize),
    /// Type into this field of the page that adds a network.
    TypeInto(Field),
    /// Open the protections a network added by hand can have.
    ChooseSecurity,
    /// Take this protection, and close the list.
    PickSecurity(Security),
    /// Close the list open over the page, choosing nothing.
    CloseChoices,
    /// 打开手动 IP 页：地址、掩码、网关、DNS 四个格子。2026-11-29。
    OpenWlanStatic,
    /// 按页上填的那组地址连（不再问 DHCP）。
    ApplyStatic,
    /// 改回 DHCP。
    UseDhcp,
    /// Ask the update server for the newest system.
    /// 打开手动 IP 页：地址、掩码、网关、DNS 四个格子。2026-11-27。
    /// 按页上填的那组地址连（不再问 DHCP）。
    /// 改回 DHCP。
    /// 首页排序页：拎起这一条（再点一次放下）。2026-11-27。
    HomePick(Entry),
    /// 把拎着的那条放到这一条之前。
    HomePlace(Entry),
    /// 把拎着的那条放到某一栏的末尾：`None` 是「其他」。
    HomeToSection(Option<usize>),
    /// 把拎着的那条单独放到首页最上面（不进任何分组）。
    HomeToTop,
    /// 打开某一栏的二级页。
    HomeOpenSection(usize),
    /// 把「其他」里的这一条直接收进正在看的这一栏。
    HomeAdopt(Entry),
    /// 新建一栏（先起名字）。
    HomeNewSection,
    /// 改某一栏的名字，顺带能删它。
    HomeEditSection(usize),
    /// 改「其他」的名字（它不能删）。
    HomeRenameRest,
    /// 删掉某一栏，里面的条目回到「其他」。
    HomeDeleteSection(usize),
    /// 把某一栏往上/下挪一格。
    HomeShiftSection { at: usize, up: bool },
    /// 把「其他」在各栏之间往上/下挪一格：它不能删，只能挪（2026-11-27）。
    HomeShiftRest { up: bool },
    /// 折叠/展开某一栏；以及「其他」；以及全部。
    HomeFoldSection(usize),
    HomeFoldRest,
    /// 名字页的「完成」。
    HomeSectionDone,
    /// 给首页的某一条改名：进它自己的名字页。2026-11-27。
    EntryRename(Entry),
    /// 名字页的「完成」，以及改回默认名字。
    EntryNameDone,
    EntryNameReset,
    /// 改首页顶上那个大字（2026-11-27）。
    EditHomeTitle,
    HomeTitleDone,
    /// 把现在这一份布局写成文件；以及从存储里第几个文件导入（2026-11-27）。
    ExportLayout,
    ImportLayout(usize),
    /// 挑位置：进导出用的目录浏览、进导入用的文件浏览、上一层、进一层、
    /// 就在这一层导出、导入这个文件（2026-11-27）。
    LayoutBrowseExport,
    LayoutBrowseImport,
    LayoutUp,
    LayoutEnter(usize),
    LayoutExportHere,
    LayoutPick(usize),
    /// 挑中第几个图标（`icons::ALL` 的下标）。
    HomePickIcon(usize),
    /// 给栏目图标挑一个预设色，或用主题自带的（2026-11-28）。
    HomePickIconColor(Option<(u8, u8, u8)>),
    /// 首页恢复默认（分组清空、条目回默认顺序）。
    HomeReset,
    /// Madrid 首页编辑：拎起某一列的一条（再点一次放下）；`0` 行动卡、`1` 工具格。
    MadridPick(u8, Entry),
    /// 把拎着的那条放到同列这一条之前。
    MadridPlace(u8, Entry),
    /// 把这一条加到某一列的末尾（满了或已经在了就不动）。
    MadridAdd(u8, Entry),
    /// 把这一条从某一列里移除。
    MadridRemove(u8, Entry),
    /// Madrid 首页的行动卡与工具格恢复出厂。
    MadridHomeReset,
    /// 快捷面板「切换主题」：亮/暗对调（经典 0↔1，Madrid 晨雾↔曜石，2026-12-28）。
    ToggleTheme,
    CheckUpdate,
    /// Download the newest system's full package, or carry on downloading
    /// it.
    Download,
    StopDownload,
    /// Install the full package downloaded.
    InstallDownloaded,
    /// Ask GitHub for Skyward's newest release.
    CheckSkyward,
    /// Download the newest release's build for the phone and write it into
    /// the recovery partitions.
    UpdateSkyward,
    /// Stop downloading the build.
    StopSkywardUpdate,
    /// 删掉存储里的这一份布局（索引见 `State::layouts`）。
    DeleteLayout(usize),
    /// 文件管理：在跟前的这个文件夹里新建一个文件夹（先起名字）。
    NewFolder,
    /// 文件管理：新建一个空文本文件，建好直接进编辑器。
    NewTextFile,
    /// 设置页：把 recovery / kernel / logcat 三份现场打成 zip 交到存储。
    ExportLive,
    /// 锁屏图案解不开时改用它：按密码输入（锁屏降级）。
    LockFallback,
    /// 原始镜像那一页：手选一个分区写进去。
    AskWriteRawPartition,
    /// 认不出是什么的镜像：挑中的那个分区（按分区表里的位置）。
    PickRawPartition(usize),
    /// 设置页、备份页：给某个东西起名字（文件夹、备份）。
    NameDone,
    /// 安装页：电量门槛往上跳一档（15 → 20 → 30 → 50 → 15）。
    BatteryFloor,
    /// 备份页：给这一次备份起个名字（空着就按开始的时间）。
    NameBackup,
    /// 备份页：名字改回按时间自动起。
    NameAuto,
    /// 备份页：给这一次备份写一句注释（0.6.1）。
    NoteBackup,
    /// 备份页：注释清空。
    NoteAuto,
    /// 擦除页：恢复出厂设置保留什么，或只擦内部存储时留不留备份（0.6.1）。
    WipeKeep(Keep),
    /// A control whose work is not wired up yet; touching it says so.
    Unavailable(&'static str),
}

/// One finger, in screen pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch {
    Down(f32, f32),
    Move(f32, f32),
    Up,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Power,
    VolumeUp,
    VolumeDown,
    Back,
}

/// Where a screenshot went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shot {
    /// Into the gallery's screenshots, in the owner's shared storage.
    Album,
    /// Into the recovery's own memory, to go into the gallery's once the
    /// owner's storage opens.
    Held,
}

/// Work the runtime carries out on the UI's behalf.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// 手动 IP：按这一组地址配网卡（2026-11-29）。
    WlanStatic { address: String, mask: String, gateway: String, dns: String },
    /// 改回 DHCP。
    WlanDhcp,
    Reboot(Target),
    /// A short tap of the vibration motor.
    Haptic,
    /// The motor's two quick ticks as the power key turns the screen off,
    /// as strong as the phone's own system plays them whatever the
    /// vibration settings say.
    Ticks,
    /// Save what the panel shows as a picture: into the gallery's
    /// screenshots in the owner's shared storage where `storage` says it is
    /// open, and otherwise held until it is, telling how it went with
    /// [`App::screenshot_saved`].
    Screenshot { storage: bool },
    /// Offer internal storage to a computer over USB, or stop.
    FileTransfer(bool),
    /// 把布局写进存储，读回存储里的布局，以及从某一条路径导入。
    ExportLayout,
    ReadLayouts,
    ImportLayout { path: String },
    /// 删掉 `path` 这一份布局，然后重新列一遍。
    DeleteLayout { path: String },
    /// 把布局写到指定的那个目录里。
    ExportLayoutTo { path: String },
    /// Start receiving a package over USB.
    Sideload,
    /// 把三份现场打成 zip 交到内部存储（或临时目录）。
    ExportLiveLogs { storage: bool },
    /// 在 `into` 里建一个文件夹，名字按 `name`，被占了往后加序号。
    MakeFolder { into: String, name: String },
    /// 在 `into` 里建一个空文本文件 `name`，建好交给编辑器打开。
    NewTextFile { into: String, name: String },
    /// 把 `path` 这个镜像原样写进 `partition`。
    WriteRawImage { path: String, partition: String },
    /// Start installing the file at this path from the top of a place,
    /// telling how it goes as [`Effect::Sideload`] does.
    /// 把 `from` 这个目录（或文件）里的安装包导到内部存储，起名 `name`
    /// （同步自 Ff428，2026-11-28）。
    ExportApk { from: String, name: String },
    InstallFile(Place, String),
    /// Start installing the file at this full path, opened in the file
    /// manager, telling how it goes as [`Effect::Sideload`] does.
    InstallPath(String),
    /// 把确认过的 Magisk / KernelSU 模块解进 /data/adb/modules，路径是
    /// 那个 zip。模块不走 installer 那套流程，由运行时自己做，边做边报
    /// 进度（2026-12-12）。
    InstallModule(String),
    /// Write the image the installer holds to `partition` in the slots
    /// `pick` means.
    Flash { partition: &'static str, pick: Pick },
    /// Stop waiting for the computer, for where an image goes, or for an
    /// update to be agreed to.
    Cancel,
    /// Read the slot's partitions for the mount page, which has just opened.
    ReadMounts,
    /// Read `by-name` for the partitions page and the image page: each
    /// partition's name and size.
    ReadPartitions,
    /// Export the partition `name` into the image at this path.
    DumpImage { name: String, path: String },
    /// List the images kept where this start can read them: internal storage
    /// and a USB drive.
    FindImages { storage: bool, usb: bool },
    /// Write the image `file` from `place` back into `partition`, checked
    /// whole against `sha256` first where one is kept beside it.
    RestoreImage { place: Place, file: String, partition: String, sha256: Option<String> },
    /// Delete the image `file` from `place`.
    DeleteImageBackup { place: Place, file: String },
    /// Read the charger again, so the page shows what it is delivering now.
    ChargeWatch,
    /// The charge step chosen on the charge page, kept for the next start of
    /// the recovery: it decides which of Xiaomi's programs run then.
    ChargeStep(ChargeMode),
    /// Read the modules installed for the phone's own system.
    ReadModules,
    /// Have the module in this folder switched on or off: the folder's name,
    /// and whether it is to be on.
    ModuleSwitch(String, bool),
    /// Have the module in this folder removed at the next start, or keep it:
    /// the folder's name, and whether it is to go.
    ModuleRemove(String, bool),
    /// 读 KernelSU 与手机的现状，用 [`App::set_kernel_su`] 告知。
    ReadKernelSu,
    /// 把 KMI 写进当前槽的 boot 镜像，用 [`App::kernel_su_started`]、
    /// [`App::kernel_su_progress`]、[`App::kernel_su_ended`] 告知过程。
    InstallKernelSu { kmi: String, module: Option<String> },
    /// 把 KernelSU 换掉的 boot 镜像写回去，过程同安装。
    RestoreKernelSu,
    /// 读 Magisk 与手机的现状，用 [`App::set_magisk`] 告知。
    ReadMagisk,
    /// 把 Magisk 写进当前槽的 boot 镜像，用 [`App::magisk_started`]、
    /// [`App::magisk_progress`]、[`App::magisk_ended`] 告知过程。
    InstallMagisk,
    /// 把 Magisk 换掉的 boot 镜像写回去，过程同安装。
    RestoreMagisk,
    /// 手指把卡滑回去：正在下的这一份停下，已写出去的不管。
    CancelRoot { magisk: bool },
    /// 问一下 GitHub 上 KernelSU 与 Magisk 的最新版本号。
    ReadRootLatest,
    /// Read the apps installed in the data partition.
    ReadDataApps,
    /// 读系统分区里的预装应用（只读页用）。
    ReadSystemApps,
    /// Take the app in this `/data/app` folder off, package and folder.
    DataAppRemove(String, String),
    /// 读系统应用的停用/启用状态（系统启动后由它自己写回），写进
    /// [`App::set_app_disabled`]。
    ReadAppStates,
    /// 记下「停用/启用这个包」的请求，等系统启动后执行；带包名与是否停用。
    QueueAppState { package: String, disable: bool },
    /// Read what the boot control holds of the slots, telling it with
    /// [`App::set_boot_slots`].
    ReadSlots,
    /// Have the bootloader start this slot next, telling how it went with
    /// [`App::slot_switched`].
    SetSlot(Slot),
    /// Read the systems for the systems page, telling them with
    /// [`App::set_systems`].
    ReadSystems,
    /// Write this system's boot set into the boot partitions and restart
    /// into it, telling of a switch that did not go with
    /// [`App::systems_work_failed`].
    SwitchSystem(Who),
    /// Take the other system away, telling how it went with
    /// [`App::set_systems`] or [`App::systems_work_failed`].
    RemoveSystem,
    /// Install the system the installer holds with a root of `size` bytes.
    InstallSystem { size: u64 },
    /// Mount the slot's partition with this base name, such as `system`.
    Mount(String),
    /// Unmount the slot's partition with this base name.
    Unmount(String),
    /// List the folder at this path for the file manager.
    ReadDir(String),
    /// List the folder at this path from the top of a place, to choose a
    /// file to install in, telling what it holds with [`App::set_place`].
    ReadPlace(Place, String),
    /// Open the data partition as far as it opens with nothing a user
    /// knows, telling what waits with [`App::data_waiting`] or why it did
    /// not open with [`App::data_failed`].
    OpenData,
    /// Open the own files of `user` with what they entered at their screen
    /// lock, telling what still waits with [`App::data_waiting`] or why it
    /// did not open with [`App::unlock_failed`].
    Unlock { user: u32, code: String },
    /// Hand the USB port back from fastboot to adb, bring up what the
    /// recovery runs from the slot's partitions, then show its pages with
    /// [`App::enter_recovery`].
    EnterRecovery,
    /// Erase user data as a factory reset does, `keep` saying what of the
    /// owner's internal storage stays and `systems` whether the second
    /// system does, telling how it goes with [`App::erase_at`] and
    /// [`App::erase_ended`].
    FactoryReset { keep: Keep, systems: bool, asked: bool },
    /// Erase what the wipe page has chosen, telling how it goes with
    /// [`App::erase_at`], [`App::erase_progress`] and [`App::erase_ended`];
    /// `keep_backups` leaves the backups in internal storage when it goes.
    Wipe { chosen: Vec<Wipe>, keep_backups: bool },
    /// Measure what each part of the data partition takes for the wipe
    /// page, telling it with [`App::wipe_measured`] (0.6.1).
    MeasureWipe,
    /// Install the update held for the user to agree to.
    Install,
    /// Forget what the system asked of the recovery, so that the next start
    /// goes where its reboot reason says.
    Dismiss,
    /// Start a shell for the terminal page in this folder, on a screen of
    /// the size [`App::term_size`] gives, telling of it with
    /// [`App::term_started`].
    StartShell(String),
    /// Have the terminal page's shell go to this folder if it waits for a
    /// command; one running a command is left to it, and [`App::report`]
    /// says so.
    ShellTo(String),
    /// Send these bytes to the shell, as typed.
    TermInput(Vec<u8>),
    /// Copy or move an entry into a folder; with no choice made yet, a name
    /// taken there is told with [`App::file_clash`] instead of going on.
    Paste { op: FileOp, path: String, into: String, clash: Option<ClashChoice> },
    /// Copy or move these, or delete them.
    PasteMany { op: FileOp, paths: Vec<String>, into: String, clash: Option<ClashChoice> },
    DeleteMany(Vec<String>),
    /// Read the folder at this path on the OTG drive.
    ReadOtg(String),
    /// Give an entry a new name; how it went comes back with
    /// [`App::renamed`].
    Rename { path: String, name: String },
    /// Give an entry these permission bits; how it went comes back with
    /// [`App::mode_set`].
    SetMode { path: String, mode: u32 },
    /// Read the file at this path to edit it, as much as
    /// [`editor::MAX_BYTES`] and one byte more, telling what it holds with
    /// [`App::text_opened`].
    OpenText(String),
    /// Write `text` as the contents of the file at `path`, which keeps what
    /// it has beside them; how it went comes back with
    /// [`App::text_saved`].
    SaveText { path: String, text: String },
    /// Delete an entry, folders whole.
    Delete(String),
    /// Stop the work on files under way.
    StopJob,
    /// Give the data partition's files the SELinux labels the installed
    /// system's rules give them, telling how it goes with
    /// [`App::relabel_started`], [`App::relabel_progress`] and
    /// [`App::relabel_ended`].
    Relabel,
    /// Stop giving the data partition's files their labels.
    StopRelabel,
    /// Read the partitions for the filesystem page, which has just opened,
    /// telling them with [`App::set_filesystems`].
    ReadFilesystems,
    /// Do `action` to the filesystem page's partition by its name, telling
    /// how it goes with [`App::part_work_started`], [`App::part_listed`],
    /// [`App::part_at`], [`App::part_ended`] and [`App::part_work_ended`];
    /// making the data partition afresh as another filesystem is a factory
    /// reset, which tells as erasing tells.
    Filesystem { name: String, action: FsAction },
    /// Save the logs chosen, the recovery's own and the kernel's, into a
    /// folder of their own in internal storage or the temporary folder,
    /// saying where with [`App::report`].
    ExportLogs { recovery: bool, kernel: bool, system: bool, last_start: bool, storage: bool },
    /// 把选中的内置壁纸按屏幕大小算出来（2026-11-28）。
    ReadWallpaper,
    /// 去掉壁纸：连解锁页那份持久化副本一起删掉（2026-11-29）。
    ClearWallpaper,
    /// 列一遍主人指定的壁纸文件夹里的图（2026-11-28）。
    ListWallpapers,
    /// Back up the parts ticked, by their place in [`BACKUP_PARTS`], into
    /// a folder of their own in `place`, telling how it goes with
    /// [`App::backup_started`], [`App::backup_plan`], [`App::backup_at`]
    /// and [`App::backup_ended`].
    Backup { parts: [bool; 4], place: Place, compress: bool, verify: bool, name: Option<String>, note: Option<String> },
    /// Restore the parts ticked of the backup in the folder `name` of
    /// `place`, telling how it goes as a backup does.
    Restore { place: Place, name: String, parts: [bool; 4] },
    /// Look for backups in the places that can be read, telling what is
    /// found with [`App::set_backups`].
    FindBackups { storage: bool, usb: bool },
    /// Delete the backup in the folder `name` of `place`, telling how it
    /// went with [`App::backup_deleted`].
    DeleteBackup { place: Place, name: String },
    /// Stop the backup under way, or the check before a restore.
    StopBackup,
    /// Read where the update stands, telling it with [`App::set_update`].
    ReadUpdate,
    /// Turn the WLAN on or off; how it stands comes back with
    /// [`App::set_wlan`].
    /// Keep the screen lock that opens the user's files, or stop keeping it.
    Remember(bool),
    /// Serve the folder the file manager shows on the network, or stop.
    Serve(bool),
    /// Take `url` into Downloads, and stop the one under way.
    Fetch(String),
    StopFetch,
    /// Keep the file manager's order for the starts that follow.
    KeepSort(SortKey, bool, bool),
    /// 把控制中心的摆法留着，给下一次启动用（2026-11-22）。
    KeepTiles(Vec<Tile>),
    /// Read verified boot's checks in the slot the phone runs from.
    AvbRead,
    /// Write both checks as the page has them.
    AvbSet(bool, bool),
    /// 把当前槽的 vbmeta 存一份到 `/sdcard/Skyward/vbmeta`。
    VbmetaDump,
    /// 列出存下来的每一份。
    VbmetaList,
    /// 把这一份写回去。
    VbmetaPutBack(String),
    Wlan(bool),
    /// Keep the WLAN open as the recovery starts, or stop keeping it so.
    WlanAuto(bool),
    /// Keep the password of the network joined last, or forget it.
    WlanKeep(bool),
    ScanWlan,
    JoinWlan { ssid: Vec<u8>, name: String, security: Security, password: Secret },
    /// 连名单里记住的那一张：密码不在页面上，从 /metadata 那份名单里取。
    JoinKept { ssid: Vec<u8>, name: String, security: Security },
    /// 把记住的那一张从名单里删掉（密码一起）。
    ForgetKept { ssid: Vec<u8> },
    LeaveWlan,
    /// 改回 DHCP。
    /// Ask the update server for the newest system, telling what it
    /// answered with [`App::update_checked`].
    CheckUpdate,
    /// Download `release`'s full package into [`DOWNLOADS`], telling how it
    /// goes with [`App::download_progress`] and [`App::download_ended`].
    Download(Release),
    StopDownload,
    /// Ask GitHub for Skyward's newest release, telling what it answered
    /// with [`App::skyward_checked`].
    CheckSkyward,
    /// Download `build` and write it into the recovery partitions, telling
    /// how it goes with [`App::skyward_progress`] and
    /// [`App::skyward_ended`].
    UpdateSkyward(Build),
    StopSkywardUpdate,
    /// 开始录屏：文件和目录由拿到它的那一层建好。
    RecordStart,
    /// 停止录屏，把文件收好。
    RecordStop,
    /// 暂停或继续这一段：胶囊上的红点按一下。
    RecordPause(bool),
    /// Merge the update that waits in the slot the phone runs from,
    /// telling how it goes with [`App::set_update`].
    Merge,
    /// Give up an update that would not merge, so the slot starts from its
    /// own partitions again, telling how it goes with
    /// [`App::update_given_up`].
    GiveUp,
}

enum Drag {
    Idle,
    /// Finger down and not yet past the touch slop. `edge` is set when the
    /// press began at a screen edge (true for the left one).
    /// `at` is when it came down: held long enough over an entry of the file
    /// manager, it opens what can be done with that entry.
    Press { x: f32, y: f32, action: Option<Action>, edge: Option<bool>, at: u64 },
    /// A press held long enough to have done its work; nothing it does
    /// counts until it lifts.
    Held,
    Scroll { last: f32 },
    /// Swiping in from a screen edge, the finger now `x` across; the cue
    /// keeps to height `cy`, set by where the swipe began. Past the
    /// threshold, lifting goes back.
    Edge { start: f32, from_left: bool, armed: bool, x: f32, cy: f32 },
    Slider(Slider, Rect),
    /// Pulling the control centre: where it began, and how far out it was then.
    Shade { start: f32, from: f32 },
    Confirm { which: Confirm, track: Rect, grab: f32 },
    /// Scrolling a terminal's screen back through what the shell wrote, or
    /// the editor's text, `carry` being the part of a row not yet scrolled.
    History { last: f32, carry: f32, pitch: f32 },
    Pattern,
    /// A finger that landed just after the panel lit; nothing it does
    /// counts until it lifts.
    Waking,
    /// 拖着录屏的计时胶囊走：`grab` 是按下时手指在胶囊里的位置，`moved` 记
    /// 这一次是不是真的挪过（挪过就不算按了按钮），`dot` 是按下时落在暂停的
    /// 那一下上，`stop` 是落在右边的结束方块上。
    RecordPill { grab: (f32, f32), moved: bool, dot: bool, stop: bool },
    /// 一屏一页的列表（应用管理、系统应用、模块管理）上手指上下滑了一页：
    /// 这一次按下的其余动作都不再管，翻页已经发生。
    Pager,
    /// 手指在候选条上左右滑：`x0` 是落点，`step` 是已经翻过的格数（向左为正），
    /// `tap` 是落点正对的那个候选 —— 滑过就不再算点它（2026-11-23，候选条上
    /// 没有箭头了，翻页靠滑）。
    Candidates { x0: f32, y0: f32, step: i32, tap: Option<usize> },
    /// 编辑态下拎着一枚磁贴走：拎的是哪一枚、手指现在在哪儿、它原来在第几格。
    TileDrag(TileDrag),
    /// 排序页上长按拎起来的一条：它在哪一列、那一列第一行的顶与行距，手指
    /// 现在指着第几格就把它挪到第几格（2026-11-28）。
    EntryDrag(EntryDrag),
    /// 排序页上长按拎起来的一栏：手指过哪一栏，它就跟那一栏换位（2026-12-02）。
    SectionDrag(SectionDrag),
}

/// 录屏那枚胶囊上一帧画在哪儿：整枚、左边暂停/继续那一下、右边结束那一下。
/// 手指按下时按这几个矩形认，拖动只认整枚。
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pill {
    pub body: Rect,
    pub dot: Rect,
    pub stop: Rect,
}

/// Where the keys are on a page.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Focus {
    /// Nowhere yet: the first control in view lights once the keys work
    /// the page.
    Unset,
    /// On no control, none showing where the keys scrolled the page.
    Off,
    /// On this control, as it was when the page was last drawn.
    On(Spot),
}

/// A button held down, and what holding it does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Press {
    /// A volume key, moving the light down the page or up it, and again at
    /// `next`.
    Volume { down: bool, next: u64 },
    /// The power key on the control lit, from `at`, which it works as it
    /// comes up; held long enough over an entry of the file manager, it
    /// opens what can be done with the entry, as a long press does.
    Power { spot: Spot, at: u64 },
    /// The power key on a swipe-to-confirm control, whose knob slides along
    /// its track at `track` from `at` while the key is held; let go once
    /// it has slid far enough, the control confirms.
    Slide { which: Confirm, track: Rect, at: u64 },
    /// 屏亮着、又没按在任何控件上时按住电源键：按住够久就呼出重启菜单，
    /// 早点松手还是息屏（2026-11-23 用户要的「长按关机键出重启菜单」）。
    PowerHold { at: u64 },
    /// Done with: nothing more comes of it until it is let go.
    Spent,
}

const TOAST_MS: u64 = 2000;
/// How long a text field's cursor shows and then hides, as the stock
/// fields blink it.
const BLINK_MS: u64 = 500;
/// The spring the home page's search bar moves to the search page's field
/// on, and back: critically damped, fitted to frames of the stock settings
/// on a Xiaomi 17 Ultra.
const MORPH_PERIOD: f32 = 0.292;
/// Along the move, from 0 at the home page to 1 at the search page: where
/// the large title has faded away, and the stretch over which the button
/// leaving the search comes in.
const MORPH_TITLE_GONE: f32 = 0.6;
const MORPH_CANCEL: (f32, f32) = (0.45, 0.95);
/// How blurred that button is as it starts to show, in dp.
const MORPH_CANCEL_BLUR_DP: f32 = 8.0;
/// When what the search page shows under its field comes in after the move
/// starts, and how long it takes, in ms.
const MORPH_BODY_MS: (u64, u64) = (380, 120);
/// A row a finger lands on starts darkening this long after, as the stock
/// settings' rows do; a finger moving on before then scrolls the page, and
/// the row never shows pressed.
const ROW_PRESS_DELAY_MS: u64 = 90;
/// The spring a row held down darkens on, and fades back on once let go:
/// critically damped, fitted to frames of the stock settings on a Xiaomi
/// 17 Ultra.
const ROW_PRESS_PERIOD: f32 = 0.18;
/// A row let go before it showed pressed shows pressed from the lift this
/// long, as Android shows a quick tap.
const QUICK_TAP_MS: u64 = 64;
/// A page opening slides in on a critically damped spring of this period,
/// set off already moving this fast, in screen widths a second; a page
/// going back slides off on a spring of this period, from rest. Both fitted
/// to frames of the stock settings on a Xiaomi 17 Ultra.
/// 控制中心底部那张「设备状态」卡：高度与滑条到它的间隔。
const STATE_CARD_H: f32 = 72.0;
const STATE_CARD_GAP: f32 = 14.0;
const OPEN_PERIOD: f32 = 0.37;
const OPEN_SPEED: f32 = 2.94;
const BACK_PERIOD: f32 = 0.393;
/// While a page in front covers it wholly, the page behind stands this far
/// left, in screen widths, darkened this much.
const BEHIND_SHIFT: f32 = 0.25;
const BEHIND_DIM: f32 = 0.47;
/// The most lines of what an install script shows that its page keeps,
/// the latest; the log keeps them all.
const SCRIPT_LINES: usize = 500;
/// The lines under the bar while a package is written that the page keeps:
/// what update_engine is doing now, and the three things before it.
const INSTALL_LINES: usize = 4;
/// How long a finger rests on an entry before it counts as held, as the
/// system's long press does.
const LONG_PRESS_MS: u64 = 400;
/// A finger lifted slower than this, in dp per second, leaves the page
/// where it is.
const MIN_FLING_DP: f32 = 50.0;
/// The fastest a page starts gliding, in dp per second.
const MAX_FLING_DP: f32 = 8000.0;
/// A glide running into a page's end faster than this, in dp per second,
/// swings out on the slower spring.
const HARD_BOUNCE_DP: f32 = 1667.0;
/// Scroll, in dp, over which a large title fades out.
const TITLE_FADE_DP: f32 = 20.0;
/// Blur, in dp, of a title faded out completely.
const TITLE_BLUR_DP: f32 = 25.0 / 3.0;
/// A search bar folding away: its icon and words fade out over the first
/// this many dp of the fold, then the bar over as many more, gone however
/// faint once its foot reaches its top. A page let go with the bar folded
/// this share of the way or further settles folded, and unfolded short of
/// it, on a critically damped spring of this period set off from rest.
/// Fitted to frames of the stock settings on a Xiaomi 17 Ultra.
const FOLD_FADE_DP: f32 = 26.0;
const FOLD_SETTLE: f32 = 0.5;
const FOLD_PERIOD: f32 = 0.354;
/// How far, in dp, a swipe from an edge has to come in to go back.
const BACK_SWIPE_DP: f32 = 56.0;
/// The back cue sits this far, in dp, above where the finger came down,
/// and stays at that height however the finger then wanders.
const CUE_LIFT_DP: f32 = 9.0;
/// On the About page, where the wordmark's area ends, in dp from the top:
/// the version has faded out by the time it passes under the bar.
const ABOUT_LOGO_DP: f32 = 160.0;
/// Scroll, in dp, over which the wordmark then shrinks and fades.
const ABOUT_LOGO_FADE_DP: f32 = 40.0;
/// Scroll, in dp, over which the About page's field fades out; the field's
/// discs sit in the band this far below the bar.
const ABOUT_FIELD_DP: f32 = 389.0;
/// The field is worked out every this many pixels and filled in between.
const FIELD_CELL: usize = 24;
/// Before the panel goes off it stays dim this long, in milliseconds, or
/// a fifth of the screen-off time when that is shorter.
const DIM_MS: u64 = 7000;
/// The dim level is this much below the brightness set, no brighter than
/// the ceiling, and never under the slider's floor unless the brightness
/// set is.
const DIM_DROP: f32 = 0.04;
const DIM_CEILING: f32 = 0.05;
/// The lowest brightness the slider sets.
const MIN_BRIGHTNESS: f32 = 0.02;
/// How much of a slider's span a volume key moves it.
const SLIDER_STEP: f32 = 0.1;
/// Where both sliders start: one step of the keys from their left end.
pub const SLIDER_START: f32 = SLIDER_STEP;
/// While the backlight eases, it steps once a frame of a 120 Hz panel.
const BACKLIGHT_STEP_MS: u64 = 8;
/// Just after the panel lights, a touch or key only keeps it awake: the
/// second tap of a wake habit, or the hand reaching for a phone whose
/// screen an install just lit, should not act. Android's double-tap window.
/// 150 ms：400 ms 会把「亮了就直接长滑解锁」那一整根手指吞掉（2026-11-23）。
const WAKE_GUARD_MS: u64 = 150;

/// 唤醒那一下被守卫吞掉的手指，接着滑动超过这个距离（dp）就补一条按下，
/// 让它变成一次正常的滑动 —— 否则息屏很久之后的第一下手势永远白做。
const WAKE_DRAG_DP: f32 = 12.0;
/// A volume key held this long moves the light again, then once every
/// [`REPEAT_MS`], as the system repeats a key held.
const REPEAT_DELAY_MS: u64 = 400;
const REPEAT_MS: u64 = 50;
/// The power key and volume down pressed within this long of each other
/// take a screenshot, as the system's key combination does; the first of
/// the two waits this long, or until it is let go, before it does what it
/// does alone.
const CHORD_MS: u64 = 150;

/// How long the ring about the sign on the decrypt page takes to turn once.
const RING_MS: u64 = 1500;

/// How often the page showing an install redraws while one is writing, so
/// that the bar under it moves rather than jumping (2026-11-20).
const INSTALL_FRAME_MS: u64 = 100;

/// How much of the bar on the decrypt page a millisecond of waiting puts in: it
/// runs its whole length in about two and a half seconds -- about as long as
/// the phone's own parts take to come up -- and waits there, full, until the
/// opening is done. What it says is how long the page has been at the work, not
/// how much of the work is behind, so a page that is waiting is never shown
/// standing still.
///
/// It was 0.00017, which filled the bar in about six seconds, for parts that
/// took 5.5 s to come up. The directory was made to start again by hand rather
/// than through init's restart, which took 3.6 s out of that, and the bar was
/// left filling for a wait that no longer existed: it was a little over a third
/// of the way along when the page went (2026-11-15).
/// How far along its track the knob of a swipe-to-confirm control has to
/// be let go to confirm.
const SLID: f32 = 0.9;
/// How long the power key held takes the knob the whole way along.
const SLIDE_MS: u64 = 700;
/// The response, in seconds, of the spring the page scrolls on to show
/// the control the keys moved to.
const SEEK_PERIOD: f32 = 0.35;
/// How strongly the light tints the control the keys are on, and the one
/// the power key is held down on.
const LIGHT_ALPHA: u8 = 36;
const LIGHT_HELD_ALPHA: u8 = 72;
/// How far past the screen, in screens, a long list keeps its rows drawn.
const NEAR_SCREENS: f32 = 0.5;

/// How the screen's content goes dark as the panel goes off, and comes up
/// as it lights, as the phone's own system moves it: to black in 365 ms
/// slowing as the cube of the time left, from black over 520 ms slowing as
/// its square.
const DARKEN: Ease = Ease::Out(365, 3);
const BRIGHTEN: Ease = Ease::Out(520, 2);
/// The charging screen comes over the page as the phone's own does, over
/// 420 ms slowing as the square of the time left, shows this long from
/// when the cable went in, and goes in 300 ms.
const CHARGE_SHOW: Ease = Ease::Out(420, 2);
const CHARGE_HIDE: Ease = Ease::Out(300, 2);
const CHARGE_MS: u64 = 4000;

/// How a part of the screen eases between shown and hidden.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ease {
    /// A critically damped spring of this period, in seconds.
    Spring(f32),
    /// A straight run over this many milliseconds.
    Linear(u64),
    /// A run over this many milliseconds that slows to a stop, what is
    /// left of the way going as this power of the time left.
    Out(u64, i32),
}

impl Ease {
    fn progress(self, ms: u64) -> f32 {
        match self {
            Ease::Spring(period) => motion::settle(ms, period),
            Ease::Linear(span) => (ms as f32 / span as f32).min(1.0),
            Ease::Out(span, power) => 1.0 - (1.0 - (ms as f32 / span as f32).min(1.0)).powi(power),
        }
    }
}

/// The charging screen: when the cable went in, how far it shows over the
/// page, and whether the panel was dark then and goes dark again after.
struct Charging {
    since: u64,
    shown: Fade,
    dark_after: bool,
}

/// A part of the screen fading in or out: where it is headed, since when,
/// how far in it was then, and how it eases each way.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Fade {
    on: bool,
    since: u64,
    from: f32,
    show: Ease,
    hide: Ease,
}

impl Fade {
    fn hidden(show: Ease, hide: Ease) -> Fade {
        Fade { on: false, since: 0, from: 0.0, show, hide }
    }

    fn shown(show: Ease, hide: Ease) -> Fade {
        Fade { on: true, since: 0, from: 1.0, show, hide }
    }

    /// How far in, 0 to 1, at `now`.
    fn level(&self, now: u64) -> f32 {
        let (target, ease) = if self.on { (1.0, self.show) } else { (0.0, self.hide) };
        self.from + (target - self.from) * ease.progress(now.saturating_sub(self.since))
    }

    fn set(&mut self, on: bool, now: u64) {
        if on != self.on {
            self.from = self.level(now);
            self.since = now;
            self.on = on;
        }
    }

    /// Stand fully in or out at once.
    fn jump(&mut self, on: bool) {
        self.on = on;
        self.from = if on { 1.0 } else { 0.0 };
    }

    fn moving(&self, now: u64) -> bool {
        self.level(now) != if self.on { 1.0 } else { 0.0 }
    }
}

/// How the bar's title comes and goes: sharpening in on a spring and
/// blurring away on a quicker one, or on the About page, fading in a
/// straight line together with the bar.
fn title_fade(hero: bool) -> Fade {
    if hero {
        Fade::hidden(Ease::Linear(150), Ease::Linear(150))
    } else {
        Fade::hidden(Ease::Spring(0.3), Ease::Spring(0.15))
    }
}

fn bar_fade(hero: bool) -> Fade {
    if hero {
        Fade::hidden(Ease::Linear(150), Ease::Linear(150))
    } else {
        Fade::hidden(Ease::Linear(100), Ease::Linear(100))
    }
}

/// The panel at full brightness: it dims over half a second and comes
/// back quickly when touched.
fn full_brightness() -> Fade {
    Fade::shown(Ease::Linear(150), Ease::Linear(500))
}

/// The level the panel dims to shortly before it goes off, for the
/// brightness set.
fn dim_level(full: f32) -> f32 {
    (full - DIM_DROP).clamp(MIN_BRIGHTNESS, DIM_CEILING).min(full)
}

/// How long the panel stays dim before going off, for a screen-off time.
fn dim_span(after: u64) -> u64 {
    DIM_MS.min(after / 5)
}

/// Where a pinned strip shows on a page scrolled to `offset`: with the page,
/// or just under the bar once the page has carried it that far.
fn pinned_top(t: &Theme, p: &Pinned, offset: f32) -> f32 {
    (p.top - offset).max(widgets::bar_bottom(t))
}

/// Whether `r` reaches into the band of the screen from `top` to `bottom`.
fn within(r: Rect, (top, bottom): (f32, f32)) -> bool {
    r.y < bottom && r.y + r.h > top
}

/// Lay the sprite `blurs` keeps, moved by (`dx`, `dy`), in `color` at
/// `level` of its strength, blurred by `blur` pixels.
fn draw_faded(out: &mut Canvas, blurs: &mut Blurs, dx: f32, dy: f32, color: Rgba, level: f32, blur: f32) {
    if level > 0.0 {
        blurs.get(blur).draw(out, dx, dy, color, level);
    }
}

/// The home page's search bar moving up to become the search page's
/// field, or back down, as the stock settings move it: the home page's
/// content goes at once on the way up and comes along under the bar on
/// the way down; the large title fades and blurs as it goes up with the
/// bar; the button leaving the search fades and sharpens in; the keyboard
/// rises with the bar; and what the search page shows under its field
/// comes in last.
struct Morph {
    /// Up to the search page.
    into: bool,
    /// How far along it is, from 0 at the home page to 1 at the search
    /// page, as a spring in thousandths settling on the end it goes to.
    spring: Spring,
    start: u64,
    /// How far the home page was scrolled, where its bar stood.
    scroll: f32,
    /// The search page's keyboard, and where it rests.
    keyboard: Option<(Canvas, i32)>,
    /// What the search page shows between its field and the keyboard, and
    /// where.
    body: Option<(Canvas, i32)>,
    /// The home page's large title, and the button's disc and cross.
    title: Option<Blurs>,
    cancel: Option<(Blurs, Blurs)>,
}

impl Morph {
    /// How far along it is at `now`, and whether it has settled.
    fn at(&self, now: u64) -> (f32, bool) {
        let (x, done) = self.spring.at(now);
        (if self.into { 1.0 } else { 0.0 } + x / 1000.0, done)
    }
}

/// A row of the page under a finger, darkening behind its words and icon:
/// where it lies on the page, when it starts darkening, and when it starts
/// fading back.
#[derive(Clone, Copy, Debug, PartialEq)]
struct RowPress {
    rect: Rect,
    rise: u64,
    fall: Option<u64>,
}

impl RowPress {
    /// How dark the row is at `now`, from 0 to 1.
    fn level(&self, now: u64) -> f32 {
        if now < self.rise {
            return 0.0;
        }
        let up = |t: u64| motion::settle(t - self.rise, ROW_PRESS_PERIOD);
        match self.fall {
            Some(fall) if now >= fall => up(fall) * (1.0 - motion::settle(now - fall, ROW_PRESS_PERIOD)),
            _ => up(now),
        }
    }

    /// Whether it has faded back after being let go.
    fn gone(&self, now: u64) -> bool {
        self.fall.is_some_and(|fall| now >= fall && motion::settle(now - fall, ROW_PRESS_PERIOD) == 1.0)
    }

    /// Whether it is darkening or fading back at `now`.
    fn changing(&self, now: u64) -> bool {
        let dark = self.fall.is_none() && now >= self.rise && motion::settle(now - self.rise, ROW_PRESS_PERIOD) == 1.0;
        now >= self.rise && !dark && !self.gone(now)
    }

    /// The finger lifted at `now`: a row that had not shown pressed yet
    /// shows it a moment.
    fn lift(&mut self, now: u64) {
        if now < self.rise {
            self.rise = now;
            self.fall = Some(now + QUICK_TAP_MS);
        } else {
            self.fall = Some(now);
        }
    }
}

/// How a page showed on a frame: how far scrolled, and how far past an end
/// with that; how far its bar and the bar's title had come in; where the
/// keys' light was; whether the cursor showed; how dark the row a finger
/// held was; and the button a finger held.
#[derive(Clone, Copy, Debug, PartialEq)]
struct View {
    scroll: f32,
    offset: f32,
    bar: f32,
    title: f32,
    light: Option<(Group, Rect, f32, Rgba)>,
    caret: bool,
    row: f32,
    pressing: Option<Action>,
}

/// A page sliding over another as it opens or goes back, as the stock
/// settings slide them. A page opened comes in from the right edge over
/// the page it opens from, which shifts a quarter of the way left and
/// darkens; going back, the page left slides off to the right over the
/// page gone back to, which comes back from the left and brightens. The
/// page in front has its left corners rounded as the screen's are.
struct Turn {
    /// Going back: the page in front is the page left; else the page
    /// opened.
    back: bool,
    /// The page left, as it last showed.
    left: Canvas,
    /// How far from the left edge the page in front stands, in thousandths
    /// of the screen's width, as a spring settling where it goes; set off
    /// on the first frame of the slide.
    spring: Option<Spring>,
}

/// Whether a control is a row: as wide as the cards it lies on.
fn row_wide(t: &Theme, r: Rect) -> bool {
    let m = &t.m;
    (r.x - m.margin).abs() < 0.5 && (r.w - (m.w as f32 - m.margin * 2.0)).abs() < 0.5
}

/// The whole pixels of the page's `canvas` a held row's `rect` covers:
/// left, top, width and height.
fn row_part(r: Rect, canvas: &Canvas) -> (u32, u32, u32, u32) {
    let (x0, y0) = (r.x.floor().max(0.0) as u32, r.y.floor().max(0.0) as u32);
    let (x1, y1) = (((r.x + r.w).ceil() as u32).min(canvas.w), ((r.y + r.h).ceil() as u32).min(canvas.h));
    (x0, y0, x1 - x0, y1 - y0)
}

/// The keyboard at the foot of a typing page's `frame`, and where it rests.
fn keyboard_strip(t: &Theme, frame: &Frame) -> (Canvas, i32) {
    let top = (t.m.h as f32 - widgets::keyboard_height(t)).floor() as i32;
    let mut strip = Canvas::new(frame.canvas.w, (frame.canvas.h as i32 - top).max(0) as u32);
    strip.put_rows(&frame.canvas, top, frame.canvas.h as i32, 0);
    (strip, top)
}

/// How far the control centre has to be pulled, in dp, for it to stay open
/// once let go, and how long its settling takes.
const SHADE_PULL_DP: f32 = 240.0;
const SHADE_PERIOD: f32 = 0.45;
/// The share of the pull past which letting go opens the sheet.
const SHADE_KEEPS: f32 = 0.36;
/// How tall the control centre's sheet is, in dp, at full pull: the row the
/// time and the date share, the device's card, the round tiles, the two
/// capsules, a little air under them, and the rounded foot with the grabber.
///
/// 摆几枚由用户说了算，所以这高度按行数算，不再是个定数（2026-11-22）：
/// 只摆四枚就只占一行，面板跟着收，底下不留一大片空。编辑时滑条下面还
/// 多摆一段「添加磁贴」，`editing` 一起算进来。
fn shade_height(t: &Theme, tiles: &[Tile], editing: bool) -> f32 {
    let m = &t.m;
    let rows = tiles.len().div_ceil(4);
    // 一行：圆钮 54 + 名字 10 + 底下留 16；行与行之间再空 8。
    let tile_h = m.dp(54.0) + m.dp(10.0) + m.dp(16.0);
    let gap = m.dp(8.0);
    // 104 是时间那一行占的，12 是磁贴到滑条的空，46 是滑条，
    // 14 + STATE_CARD_H 是滑条底下那张「设备状态」卡，50 是卡片到圆脚。
    let mut tall = m.dp(104.0)
        + rows as f32 * (tile_h + gap)
        + m.dp(12.0)
        + m.dp(46.0)
        + m.dp(STATE_CARD_GAP)
        + m.dp(STATE_CARD_H)
        + m.dp(50.0);
    if !editing {
        return tall;
    }
    // 编辑时滑条底下：候选按「开关与动作」和「页面」分两段，每段一行标题，
    // 段里一排七个（2026-11-28）。
    let left = Tile::left(tiles);
    tall += candidate_height(t, &left) + m.dp(22.0);
    tall
}

/// 「添加磁贴」那一段占多高：没有候选时只有一句话，有候选时每段一行标题
/// 加若干排小圆钮。
fn candidate_height(t: &Theme, left: &[Tile]) -> f32 {
    let m = &t.m;
    if left.is_empty() {
        return m.dp(36.0);
    }
    let pitch = m.dp(30.0) + m.dp(20.0);
    let mut tall = 0.0;
    for part in [true, false] {
        let count = left.iter().filter(|tile| tile.screen().is_none() == part).count();
        if count == 0 {
            continue;
        }
        tall += m.dp(46.0) + count.div_ceil(7) as f32 * pitch - m.dp(6.0);
    }
    tall
}

/// What a finger can press in the control centre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShadeHit {
    /// 摆着的某一枚磁贴，按 [`Tile`] 认。
    Tile(Tile),
    /// 编辑时圆钮右上角那个叉：把这枚拿下来。
    TileRemove(Tile),
    /// 「添加磁贴」里的一枚：把它摆上去。
    TileAdd(Tile),
    /// 编辑完，收起来。
    TilesDone,
    /// 时间行最右端那支笔：进编辑态。磁贴不再靠长按，就这一处入口。
    TilesEdit,
    Brightness,
    Vibration,
    /// 时间行那支笔左边固定的「切换主题」：经典 ↔ 当前(Madrid) 皮肤（2026-12-28）。
    ThemeToggle,
}

/// 控制中心那一格格磁贴的位置：格宽、圆钮直径、一格多高、第一排的顶。
///
/// 画和接手指都用它算，两处才对得上（2026-11-19 那回命中矩形全落在第一行，
/// 就是各算各的）。
#[derive(Clone, Copy, Debug, PartialEq)]
struct TileGrid {
    left: f32,
    top: f32,
    cell: f32,
    dia: f32,
    row_h: f32,
}

impl TileGrid {
    /// 面板拉开到 `sheet_top` 处时，磁贴从哪儿排起。
    fn of(t: &Theme, sheet_top: f32) -> Self {
        let m = &t.m;
        let dia = m.dp(54.0);
        TileGrid {
            left: m.margin,
            top: sheet_top + m.dp(104.0),
            cell: (m.w as f32 - m.margin * 2.0) / 4.0,
            dia: dia.min((m.w as f32 - m.margin * 2.0) / 4.0 - m.dp(8.0)),
            row_h: dia + m.dp(10.0) + m.dp(16.0),
        }
    }

    /// 第 `i` 枚磁贴圆钮的中心。
    fn centre(&self, i: usize) -> (f32, f32) {
        let (col, line) = (i % 4, i / 4);
        (self.left + self.cell * (col as f32 + 0.5), self.top + line as f32 * self.row_h + self.dia / 2.0)
    }

    /// 第 `i` 枚磁贴接手指的那一块（含行距，免得行与行之间漏一条缝）。
    fn rect(&self, i: usize) -> Rect {
        let (col, line) = (i % 4, i / 4);
        Rect::new(self.left + col as f32 * self.cell, self.top + line as f32 * self.row_h, self.cell, self.row_h)
    }

    /// 屏幕上这一点最靠近 `n` 枚里的第几格。
    fn slot(&self, x: f32, y: f32, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        let col = (((x - self.left) / self.cell).floor().max(0.0) as usize).min(3);
        let line = ((y - self.top) / self.row_h).floor().max(0.0) as usize;
        (line * 4 + col).min(n - 1)
    }
}

/// 排序页上的那一列：单独摆在最上面的、某一栏、还是「其他」。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OrderList {
    Top,
    Section(usize),
    Rest,
}

/// 拖动时隔多久才算下一次（触摸比屏幕快，全接就掉帧）与震动冷却。
const DRAG_STEP_MS: u64 = 16;
const HAPTIC_STEP_MS: u64 = 80;

/// 手指拎着的一条：哪一条，整页第一行的顶与行距，整页一共几行。行高一样，
/// 所以几何只记一份；指尖落在第几行，就把它挪到那一行——那一行在哪一栏，
/// 它就跟到哪一栏（2026-11-28，跨栏拖动）。
#[derive(Clone, Copy, Debug, PartialEq)]
struct EntryDrag {
    entry: Entry,
    /// 一条普通行的高度（判断「最后一行过了中线」用）。
    row_h: f32,
    /// 整页一共几行。
    total: usize,
}

/// 手指拎着的一栏：它此刻在第几位。换位时整栏上下一格一格地让，页面按
/// `home_slide` 从旧位置滑到新位置（2026-12-02 用户要的「分组长按上下排序」）。
#[derive(Clone, Copy, Debug, PartialEq)]
struct SectionDrag {
    at: usize,
}



/// 手指拖着的那一枚磁贴：它自己，和手指现在在哪儿。
#[derive(Clone, Copy, Debug, PartialEq)]
struct TileDrag {
    tile: Tile,
    x: f32,
    y: f32,
}

/// What a locked screen holds: when the panel went dark, and how far the knob
/// has been slid along.
struct Lock {
    drag: f32,
    /// Whether the finger went down on the knob rather than elsewhere.
    held: bool,
}

/// How much of the track the knob must reach for the lock to give way.
const UNLOCK_AT: f32 = 0.96;

/// How long the power key is held on the lock for the reboot page to open.
/// 1 s（2026-11-23 用户定的：1.2 s 太久，800 ms 又太急）。
const POWER_HOLD_MS: u64 = 1000;

/// How close together two taps on the dark panel have to be for it to light.
const DOUBLE_TAP_MS: u64 = 600;

/// What the decrypt page does once the bar on it has run its length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DataAfter {
    /// The partition is open: the page says so, with the way on to the menu.
    Open,
    /// The partition is open and the page is done with: the menu shows.
    Home,
}

/// How long the bar's last length may take before the page does what it is
/// for whether or not the bar got there: a page left waiting on a bar is a
/// page that never gets in.
const LAST_LEN_MS: u64 = 700;

/// 录屏触控白点的位置与状态（2026-12-28）。
#[derive(Clone, Copy)]
pub(super) struct TouchDot {
    pub x: f32,
    pub y: f32,
    /// 按下去或松开的时刻（单调毫秒）。
    pub at: u64,
    /// 手指还按着。
    pub down: bool,
}

pub struct App {
    /// The two answers the place question offers, where they were drawn.
    pub(super) place_hits: Vec<(crate::geom::Rect, Action)>,
    pub state: State,
    /// The pages open, the one shown last: each with how far it is
    /// scrolled and where the keys are on it.
    stack: Vec<(Screen, f32, Focus)>,
    /// The lock over the page once the panel went dark, until its knob is slid
    /// along; and when the power key went down on it.
    lock: Option<Lock>,
    lock_press: Option<u64>,
    /// Where the lock's knob was last drawn, which is where a finger finds it,
    /// and when the dark panel was last tapped.
    lock_rect: Option<Rect>,
    tap_at: Option<u64>,
    /// The control centre: how far it is pulled out, the pull it settles from,
    /// the finger that started it, and what can be pressed on it.
    /// The card asking to delete, and the swipe on it, as last drawn: a finger
    /// finds them where they are, not where the page has scrolled to.
    asking: Option<(Rect, Confirm)>,
    asking_track: Option<Rect>,
    /// 录屏的计时胶囊、左边暂停/继续那一下、右边结束那一下，按上一帧画出来
    /// 的位置：手指按下去要找的是画在屏幕上的那一枚，不是再算一遍。
    record_pill: Option<Pill>,
    /// 录屏触控白点：手指当前（或最后）的位置与时刻（单调毫秒）；松手后按
    /// 时刻淡出（2026-12-28）。
    touch_dot: Option<TouchDot>,
    shade: f32,
    /// Where a finger that came down near the top edge started: it becomes a
    /// pull only once it moves down, so a tap up there still reaches the page.
    shade_from: Option<f32>,
    shade_settle: Option<(u64, f32, f32, f32, f32)>,
    shade_last: Option<(u64, f32)>,
    shade_speed: f32,
    shade_press: Option<(ShadeHit, f32)>,
    shade_hits: Vec<(Rect, ShadeHit)>,
    /// 控制中心进了编辑态没有：时间行最右端那枚笔按下去进，勾按下去出；
    /// 面板收起来也一起出（2026-11-22）。
    shade_editing: bool,
    /// 编辑态下拎着的那一枚磁贴。
    shade_drag: Option<TileDrag>,
    /// 排序页拖动：上一次真的受理的时刻、上一次震动的时刻（2026-11-28）。
    drag_at: Option<u64>,
    /// 英文键盘上一次单击 Shift 的时刻：两次相隔够近就锁住大写。
    shift_at: Option<u64>,
    /// 拖动时手指最后落在屏幕的哪一行上（松手时用它放）。
    drag_y: f32,
    haptic_at: Option<u64>,
    /// When to take the screenshot a tile asked for, once the page under the
    /// sheet has been drawn without it.
    shot_when: Option<u64>,
    frame: Option<Frame>,
    /// The controls of the page drawn, in the order the keys go through
    /// them.
    spots: Option<Vec<Spot>>,
    /// The keys are working the pages: the control they are on is lit. A
    /// touch puts the light out, and a volume key brings it back.
    keys: bool,
    /// The button held down, and what holding it does.
    button: Option<(Key, Press)>,
    /// The first of the power key and volume down gone down, waiting for
    /// the other to take a screenshot, and when it went down.
    chord: Option<(Key, u64)>,
    /// The page scrolling of its own accord, to show the control the keys
    /// moved to or to fold its search bar whole or not at all: where it
    /// comes to rest, and the spring taking it there.
    seek: Option<(f32, Spring)>,
    /// A swipe-to-confirm control whose knob the power key moved, to draw
    /// again with the page.
    knob: Option<(Confirm, Rect)>,
    /// The slider lit takes the volume keys, until the power key lets it
    /// go.
    adjusting: bool,
    /// How tall the page was when last drawn: one being drawn again, as
    /// work under way tells how far it has come, scrolls as far meanwhile.
    height: f32,
    /// The rows of the page's long list drawn so far, by their place in it;
    /// those far off screen are let go, their canvases kept spare for the
    /// next rows to be drawn on.
    drawn: Vec<(usize, Canvas)>,
    spare: Vec<Canvas>,
    /// The current page's large and bar titles, for their words and the
    /// theme, with their blurred versions as they are needed. A page can
    /// change its title in place, as work on files does once it ends.
    titles: Option<((std::borrow::Cow<'static, str>, u8), Blurs, Blurs)>,
    /// The icon and words of the current page's folding search bar, for
    /// its words and the theme.
    search_words: Option<((&'static str, bool), Canvas)>,
    /// The `<` chip for the theme (dark or not), and where it goes.
    chip: Option<(bool, u8, Canvas, i32, i32)>,
    /// 拖着一条排序时手指最后落在哪（屏幕坐标），松手要用它。
    /// The chip behind the round button at the right end of the bar, as
    /// for `<`.
    button_chip: Option<(bool, u8, Canvas, i32, i32)>,
    /// 页面自己画在标题旁那几枚圆钮的命中框（屏幕坐标，每帧重算）：
    /// 文件管理那四枚（排序、多选、U 盘、搜索）。
    bar_chip_rects: Vec<(Rect, Action)>,
    /// The folder the terminal page's shell last started in, where Enter
    /// starts it again once it has ended.
    shell_folder: String,
    /// When leaving the editor with its changes unsaved was last warned
    /// of: going back again while the warning shows leaves without them.
    unsaved_warned: Option<u64>,
    /// The About page field's dither, made for the screen once.
    dither: Option<glow::Dither>,
    toast: Option<(String, u64)>,
    drag: Drag,
    /// The step of the strength slider the motor was last played at while a
    /// finger drags it: a step crossed is a tap, so that the strength is felt
    /// as it is set rather than only once the finger is lifted (2026-11-19).
    vibe_step: i32,
    tracker: Tracker,
    /// The page gliding on after a flick.
    fling: Option<Fling>,
    /// A terminal's screen or the editor's text gliding on after a flick:
    /// the glide, a row's height, and how many rows it has scrolled so far.
    glide: Option<(Fling, f32, isize)>,
    /// How far a dragging finger has pulled the page past an end:
    /// negative past the top, positive past the bottom.
    pull: f32,
    /// When the decrypt page started waiting for the partition: the bar's
    /// sweep runs from here, and a fresh opening starts it afresh rather
    /// than carrying on from the last one.
    data_started: Option<u64>,
    /// When the bar on that page last moved, from which it steps on.
    data_moved: u64,
    /// The bytes the install last reported written, and when: what comes
    /// after goes at the pace between the two.
    install_seen: (u64, u64),
    /// The partition is open and the bar is running its last length: the page
    /// stays until the bar is full, then does what is asked of it, or it would
    /// leave with the bar part way.
    data_finish: Option<DataAfter>,
    /// When that last length began: a bar that stops moving for any reason
    /// still leaves the page in the end, so that the page can never be left
    /// standing on a partition that is already open.
    data_finish_at: Option<u64>,
    /// Where the bar stood when that last length began: the length is run
    /// from there, so that a bar part way up fills as the page leaves
    /// instead of arriving at the end in a jump (2026-11-19).
    data_finish_from: f32,
    /// The user whose screen lock is being tried behind the lock kept from
    /// before, and the control that lock is answered with: put back where the
    /// attempt fails, so the page asks for it again rather than waiting on a
    /// job that has ended.
    data_back: Option<(u32, Keys)>,
    /// The page springing back after being pulled or thrown past an end.
    bounce: Option<Spring>,
    /// The back cue shrinking away after a swipe that did not go back:
    /// its edge, where it sits, and its depth.
    cue: Option<(bool, f32, Spring)>,
    title: Fade,
    bar: Fade,
    /// A page was put up, or the file manager's folder changed: once it is
    /// rendered, the bar and its title stand as its scroll has them,
    /// without easing in or out.
    snap: bool,
    /// The About page's moving field, while that page shows.
    glow: Option<GlowClock>,
    /// The terminal page's shell, from when it is first opened; it goes on
    /// while other pages show.
    term: Option<Term>,
    display_on: bool,
    /// When the screen was last touched or a key pressed; set on the first
    /// tick, so the time before the UI started does not count.
    active: Option<u64>,
    /// When the panel last lit from dark, for the brief guard that keeps a
    /// stray touch or key from acting on a page just put up.
    woke_at: Option<u64>,
    /// 唤醒时被守卫吞掉的那一根手指落下的地方：它要是接着滑，就补一条按下，
    /// 让这一下变成滑动（`WAKE_DRAG_DP`，2026-11-23）。
    waking: Option<(f32, f32)>,
    /// The panel at full brightness, or easing to the dim level it takes
    /// shortly before going off.
    bright: Fade,
    /// The screen's content against black: it goes dark as the panel goes
    /// off, under the backlight held then, and comes up as the panel lights.
    curtain: Fade,
    darkening: Option<f32>,
    /// The charging screen, from when a cable goes in until it has gone,
    /// with the level and what the charger does drawn for it, and the
    /// screen it is drawn on while it comes or goes over the page.
    charging: Option<Charging>,
    charge_art: Option<charge::Art>,
    charge_canvas: Option<Canvas>,
    /// While a text field's cursor is up: the page, how many edits had
    /// been typed, and when it came up whole on them. It shows for the
    /// first half of each blink from then on, so it is whole again at each
    /// edit and on each page it comes up on.
    blink: Option<(Screen, u64, u64)>,
    /// Edits typed into any text field so far.
    edits: u64,
    /// Whether the frame last composed showed the cursor.
    caret_shown: bool,
    /// The home page's search bar on its way to the search page's field,
    /// or back.
    morph: Option<Morph>,
    /// The row a finger holds down, or let go of while it fades back, and
    /// the part of the page it lies on as drawn and as drawn held down.
    row_press: Option<RowPress>,
    row_art: Option<(Canvas, Canvas)>,
    /// 排序页拖动时每一行在页面坐标里的顶，按 y 升序（拎起来那一刻取的，
    /// 拖动时槽位不变，所以一整趟都按它算落点）。
    drag_edges: Vec<f32>,
    /// 排序页上每一栏标题的位置：第几位、顶、底（页面坐标）。拎着一栏走时，
    /// 手指落在哪一段就换到哪一位（2026-12-02）。
    section_slots: Vec<(usize, f32, f32)>,
    /// 那一栏开始滑的时刻：按时间收，不按帧数收。
    home_slide_at: Option<u64>,
    /// How the page showed on the last frame, while it can be drawn so
    /// again: until it is rendered anew.
    shown: Option<View>,
    /// A page sliding in over the page left, or off over the page gone
    /// back to.
    turn: Option<Turn>,
    /// While a page slides: the page shown drawn on its own, and how it
    /// showed, to slide it again as it was while it shows the same.
    layer: Option<(View, Canvas)>,
    /// Bands of rows of the page drawn that show what has changed since,
    /// to draw again.
    stale: Vec<(u32, u32)>,
    /// How many columns from the left edge of the page's rows drawn are
    /// drawn; a page opened is drawn across as it slides in.
    cols: u32,
    /// The canvas the last page left was drawn on, to draw the next on.
    backdrop: Option<Canvas>,
    /// How round the screen's corners are, in pixels.
    corners: f32,
    dirty: bool,
    w: u32,
    h: u32,
    px_per_dp: f32,
}

impl App {
    pub fn new(start: Screen, w: u32, h: u32, px_per_dp: f32) -> Self {
        App {
            state: State::default(),
            stack: vec![(start, 0.0, Focus::Unset)],
            lock: None,
            lock_press: None,
            lock_rect: None,
            tap_at: None,
            asking: None,
            asking_track: None,
            record_pill: None,
            touch_dot: None,
            place_hits: Vec::new(),
            shade: 0.0,
            shade_from: None,
            shade_settle: None,
            shade_last: None,
            shade_speed: 0.0,
            shade_press: None,
            shade_hits: Vec::new(),
            shade_editing: false,
            shade_drag: None,
            drag_at: None,
            shift_at: None,
            drag_y: 0.0,
            haptic_at: None,
            shot_when: None,
            frame: None,
            spots: None,
            // The touchscreen may run from the partitions fastboot leaves
            // out, so its page starts worked with the keys.
            keys: start == Screen::Fastboot,
            button: None,
            chord: None,
            seek: None,
            knob: None,
            adjusting: false,
            height: 0.0,
            drawn: Vec::new(),
            spare: Vec::new(),
            titles: None,
            search_words: None,
            chip: None,
            button_chip: None,
            bar_chip_rects: Vec::new(),
            shell_folder: "/".into(),
            unsaved_warned: None,
            dither: None,
            toast: None,
            drag: Drag::Idle,
            vibe_step: -1,
            tracker: Tracker::default(),
            fling: None,
            glide: None,
            pull: 0.0,
            data_started: None,
            data_moved: 0,
            install_seen: (0, 0),
            data_finish: None,
            data_finish_at: None,
            data_finish_from: 0.0,
            data_back: None,
            bounce: None,
            cue: None,
            title: title_fade(start == Screen::About),
            bar: bar_fade(start == Screen::About),
            snap: false,
            glow: None,
            term: None,
            display_on: true,
            active: None,
            woke_at: None,
            waking: None,
            bright: full_brightness(),
            curtain: Fade::shown(BRIGHTEN, DARKEN),
            darkening: None,
            charging: None,
            charge_art: None,
            charge_canvas: None,
            blink: None,
            edits: 0,
            caret_shown: false,
            morph: None,
            row_press: None,
            row_art: None,
            drag_edges: Vec::new(),
            section_slots: Vec::new(),
            home_slide_at: None,
            shown: None,
            turn: None,
            layer: None,
            stale: Vec::new(),
            cols: 0,
            backdrop: None,
            corners: 0.0,
            dirty: true,
            w,
            h,
            px_per_dp,
        }
    }

    /// The screen's corners are rounded to `radius` pixels: so are the
    /// leading corners of a page sliding over another.
    pub fn set_screen_corners(&mut self, radius: f32) {
        self.corners = radius;
    }

    /// 面板的宽高，像素（2026-11-28）。
    pub fn panel_size(&self) -> (u32, u32) {
        (self.w, self.h)
    }

    /// Madrid 皮肤此刻该用哪套底色：自动夜间开着就按小时切，否则用选中的
    /// 方案。07:00–19:00 是晨雾（浅色），其余是曜石（深色），时区跟时钟一致。
    pub fn madrid_kind_now(&self) -> crate::theme::MadridKind {
        if !self.state.madrid_night {
            return self.state.madrid_theme;
        }
        let hour: u32 = crate::fmt::clock(self.state.now, self.state.zone())
            .get(..2)
            .and_then(|hour| hour.parse().ok())
            .unwrap_or(12);
        if (7..19).contains(&hour) { crate::theme::MadridKind::Dawn } else { crate::theme::MadridKind::Obsidian }
    }

    pub fn theme(&self) -> Theme {
        // Madrid 皮肤：用 madrid 的四套底色 + 八种强调色（2026-12-28）。
        // 自动夜间打开时按所选时区的小时切：07:00–19:00 晨雾，其余曜石。
        // 经典皮肤继续走下面的原有逻辑（四套主题、自定义配色、壁纸）。
        if self.state.skin == crate::theme::Skin::Madrid {
            let kind = self.madrid_kind_now();
            let mut theme = Theme::madrid(kind, self.w, self.h, self.px_per_dp);
            if let Some(color) = self.state.madrid_accent.color(kind.dark()) {
                theme.pal.accent = color;
            }
            return theme;
        }
        let mut theme = match self.state.theme {
            1 => Theme::dark(self.w, self.h, self.px_per_dp),
            2 => Theme::glass(self.w, self.h, self.px_per_dp),
            3 => Theme::dusk(self.w, self.h, self.px_per_dp),
            _ => Theme::light(self.w, self.h, self.px_per_dp),
        };
        // 主人自己起的颜色盖在主题自带的强调色上；只换这一个色，其余
        // 底色、文字、卡片都还按主题来（2026-11-28）。
        if let Some((r, g, b)) = self.state.accent {
            theme.pal.accent = crate::color::Rgba::rgb(r, g, b);
            theme.pal.badge = crate::color::Rgba::rgb(r, g, b).with_alpha(38);
        }
        // 底色换掉后，卡片与墨色跟着按亮度重算：底色深了用浅字、卡片提亮；
        // 底色浅了用深字、卡片压暗一点，否则字和卡片都会糊在背景里
        // （2026-11-28）。自定义底色与壁纸走同一条路。
        // 「页面背景」只管卡片底（见本函数末尾），不再 recolour 整页底色与墨色 ——
        // 否则整页都会跟着变成这个色（2026-12-12 用户：只改卡片，别控制整页）。
        // 壁纸：底下铺图，上面盖一层主人自己定厚薄的前景。页面自己不留底色，
        // 大标题、分区名、主题名这些直接画在页面上的字压的就是「壁纸 + 前景」
        // 这一层，所以墨色与卡片都按这一层的实际颜色重算——浅色、柔光压在
        // 深壁纸上也不会糊（2026-11-28 真机截图）。
        if let Some(paper) = self.state.wallpaper_paper.as_ref() {
            let fg = self.state.foreground.clamp(0.0, 1.0);
            let under = crate::wallpaper::shade_of(paper, self.state.wallpaper_dim);
            let base = theme.pal.bg;
            let page = crate::color::mix(under, base, fg);
            theme.veil = base.with_alpha((fg * 255.0).round() as u8);
            Self::recolour(&mut theme, page);
            // 页面这一层不留底色：图与薄纱已经铺在 `compose` 那一层上了。
            theme.pal.bg = theme.pal.bg.with_alpha(0);
            // 卡片跟着前景一起透，字照样压得住。
            let c = theme.pal.card;
            theme.pal.card = crate::color::Rgba { r: c.r, g: c.g, b: c.b, a: (fg * 255.0).round() as u8 };
            // 「关于本机」那几张卡片走的是 `hero.card`，它是 `recolour` 按不透明
            // 页面色算出来的：前景调薄了它还是实的，看着没跟着走（上游 v0.5.18，
            // 2026-11-29 主人报的同一件事）。同样按前景定厚薄，保留它原来的 alpha。
            let h = theme.hero.card;
            theme.hero.card = crate::color::Rgba { r: h.r, g: h.g, b: h.b, a: (f32::from(h.a) * fg).round() as u8 };
            let q = theme.pal.search;
            theme.pal.search = crate::color::Rgba { r: q.r, g: q.g, b: q.b, a: (fg * 230.0).round() as u8 };
            // 滑动确认条用的是 `badge` / `danger_soft`：这两个原来是不透明的，
            // 前景调薄了它还是实的，看起来没跟着走（2026-11-29 主人）。
            // 按各自原来的透明度乘以前景，强调色自带的半透明也保持。
            let badge = theme.pal.badge;
            theme.pal.badge = crate::color::Rgba { r: badge.r, g: badge.g, b: badge.b, a: (f32::from(badge.a) * fg).round() as u8 };
            let soft = theme.pal.danger_soft;
            theme.pal.danger_soft = crate::color::Rgba { r: soft.r, g: soft.g, b: soft.b, a: (f32::from(soft.a) * fg).round() as u8 };
        }
        // 用户要的（2026-12-12）：「页面背景」调的是那些行/卡片的半透明底色
        // （pal.card），不是整页那层。放在最后 —— 壁纸那一段会用 recolour 把
        // card 重算一遍，得在那之后再盖回去；透明度保持那一段算好的（随前景）。
        if let Some((r, g, b)) = self.state.background {
            let (ca, ha) = (theme.pal.card.a, theme.hero.card.a);
            theme.pal.card = crate::color::Rgba::rgb(r, g, b).with_alpha(ca);
            theme.hero.card = crate::color::Rgba::rgb(r, g, b).with_alpha(ha);
        }
        theme
    }

    /// 底色换成 `bg` 之后，卡片与墨色都按它的明暗重算：底色深了用浅字、卡片
    /// 提亮；底色浅了用深字、卡片压白。自定义底色与壁纸压出来的那层底色走
    /// 的是同一条路（2026-11-28）。
    fn recolour(theme: &mut Theme, bg: crate::color::Rgba) {
        theme.pal.bg = bg;
        theme.hero.card = crate::color::mix(bg, theme.pal.card, 0.75);
        let deep = crate::color::ink_on(bg) == crate::color::Rgba::rgb(250, 250, 255);
        theme.pal.card = if deep {
            crate::color::mix(bg, crate::color::Rgba::rgb(255, 255, 255), 0.10)
        } else {
            crate::color::mix(bg, crate::color::Rgba::rgb(255, 255, 255), 0.85)
        };
        let ink = crate::color::ink_on(bg);
        theme.pal.text = ink;
        theme.pal.info = crate::color::mix(ink, bg, 0.25);
        theme.pal.subtitle = crate::color::mix(ink, bg, 0.45);
        theme.pal.value = crate::color::mix(ink, bg, 0.55);
        theme.pal.section = crate::color::mix(ink, bg, 0.5);
        theme.pal.chevron = crate::color::mix(ink, bg, 0.6);
        theme.pal.search = crate::color::mix(bg, ink, 0.08);
        theme.pal.track = crate::color::mix(bg, ink, 0.10);
        theme.pal.switch_off = crate::color::mix(bg, ink, 0.14);
        theme.pal.outline = crate::color::mix(ink, bg, 0.3);
        theme.pal.spec_label = crate::color::mix(ink, bg, 0.45);
        theme.pal.mono_icon = crate::color::mix(ink, bg, 0.5);
        theme.pal.round = crate::color::mix(bg, ink, 0.06);
        theme.pal.round_mark = crate::color::mix(ink, bg, 0.5);
        theme.pal.updown = crate::color::mix(bg, ink, 0.16);
        theme.pal.popup = crate::color::mix(bg, crate::color::Rgba::rgb(255, 255, 255), 0.9);
        theme.pal.avatar = crate::color::mix(bg, ink, 0.12);
        theme.pal.avatar_glyph = crate::color::mix(ink, bg, 0.2);
        theme.pal.status = ink;
        theme.pal.row_press = ink.with_alpha(30);
        theme.pal.button_press = ink.with_alpha(26);
        theme.hero.title = ink;
        theme.hero.version = ink.with_alpha(153);
        theme.hero.value = crate::color::mix(ink, bg, 0.55);
        theme.hero.chevron = crate::color::mix(ink, bg, 0.6);
    }

    /// Whether a download asked for on the download page is under way, which
    /// the page stops rather than starts.
    pub fn fetching(&self) -> bool {
        matches!(self.state.fetch, Fetch::Running { .. })
    }

    /// 首页顶上那个大字：主人起过名字就用它，没起就是页面自带的（2026-11-27）。
    pub fn home_title(&self) -> &str {
        if self.state.home_title.is_empty() {
            crate::pages::HOME_TITLE
        } else {
            &self.state.home_title
        }
    }

    pub fn screen(&self) -> Screen {
        self.top().0
    }

    fn top(&self) -> &(Screen, f32, Focus) {
        self.stack.last().expect("the page stack always holds a page")
    }

    fn top_mut(&mut self) -> &mut (Screen, f32, Focus) {
        self.stack.last_mut().expect("the page stack always holds a page")
    }

    /// 手指正拎着排序页上的一条走：这一轮只该收输入、画那一帧，别的都等松手。
    pub fn dragging(&self) -> bool {
        matches!(self.drag, Drag::EntryDrag(_))
    }

    /// 当前页滚到哪儿了（页面坐标里第一行的顶）。探针与测试用。
    pub fn scroll_y(&self) -> f32 {
        self.top().1
    }

    /// 把当前页滚到 `y`，不夹取、不做动画：探针在真机上按需跳到某一屏。
    pub fn scroll_to_y(&mut self, y: f32) {
        self.top_mut().1 = y;
        self.refresh();
    }

    /// Whether the panel needs a new frame since the last call.
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    /// 录屏触控白点正在淡出吗：是的话主循环排下一帧，直到它消失。
    fn touch_dot_moving(&self, now: u64) -> bool {
        self.state.record.on
            && self.state.record.show_touch
            && self.touch_dot.is_some_and(|d| !d.down && now.saturating_sub(d.at) <= 260)
    }

    /// Whether an install on the page is writing, or looking at what it
    /// writes, which the bar under it follows.
    fn install_writing(&self) -> bool {
        matches!(
            &self.state.install,
            Install::Updating { stage: Some(_), .. }
                | Install::Merging { .. }
                | Install::Rooting { .. }
                | Install::Flashing { stage: Some(_), .. }
                | Install::Systeming { stage: Some(_), .. }
                | Install::Checking { stage: Some(_), .. }
        )
    }

    /// When time next has to pass through [`App::tick`]: at once while
    /// something on the lit screen moves on its own, a frame on while the
    /// backlight eases, else when a shown message should disappear or the
    /// panel should dim or go off.
    pub fn deadline(&self, now: u64) -> Option<u64> {
        let sliding = matches!(self.button, Some((_, Press::Slide { .. }))) && self.state.confirm < 1.0;
        // 手指按在滑杆上时每帧都要重画：只标脏不排帧的话，主循环会一直等到
        // 下一个触摸事件才画，滑杆看着就是「跟一下、停一下」
        // （2026-11-28 真机反馈）。
        let dragging_slider = matches!(self.drag, Drag::Slider(..));
        let moving = self.display_on
            && (dragging_slider
                || self.fling.is_some()
                || self.glide.is_some()
                || self.bounce.is_some()
                || self.seek.is_some()
                || sliding
                || self.cue.is_some()
                || self.title.moving(now)
                || self.bar.moving(now)
                || self.morph.is_some()
                || self.turn.is_some()
                || self.row_press.is_some_and(|p| p.changing(now) || p.gone(now))
                || self.turning()
                || self.shade_busy()
                || self.shot_when.is_some()
                || self.touch_dot_moving(now)
                || self.glowing());
        // The content going dark or coming up, and the charging screen's
        // tide, move a frame at a time while the panel is lit.
        let lit = self.panel(now).is_some();
        if moving || (lit && (self.curtain.moving(now) || self.charging.is_some())) {
            return Some(0);
        }
        let darkens = self.row_press.map(|p| p.rise).filter(|&rise| rise > now);
        let easing = self.bright.moving(now).then_some(now + BACKLIGHT_STEP_MS);
        // An install writes for minutes, and the bar under it follows what it
        // reports a moment behind: a page looked at once a second shows that
        // as a bar that jumps. A tenth of a second is enough for the eye, and
        // costs nothing while the page is the only thing on screen
        // (2026-11-20).
        if self.display_on && self.install_writing() {
            return Some(now + INSTALL_FRAME_MS);
        }
        // 排序页那一栏正滑回来、分区那一屏正滑进来：每 16 ms 要一帧。
        if self.state.home_slide.is_some() {
            return Some(now + 16);
        }
        let held = match self.drag {
            // 长按有下文的那几下：条目（排序页）、条目（文件管理）、一栏（排序页）。
            Drag::Press { action: Some(Action::OpenEntry(_) | Action::HomePick(_) | Action::HomeOpenSection(_)), at, .. } => {
                Some(at + LONG_PRESS_MS)
            }
            _ => None,
        };
        let repeat = match self.button {
            Some((_, Press::PowerHold { at })) => Some(at + POWER_HOLD_MS),
            Some((_, Press::Volume { next, .. })) => Some(next),
            Some((_, Press::Power { spot: Spot { stop: Stop::Hit(Action::OpenEntry(_)), .. }, at })) => Some(at + LONG_PRESS_MS),
            _ => None,
        };
        let blink = self.blink_at(now).filter(|_| self.display_on).map(|(_, next)| next);
        let chord = self.chord.map(|(_, at)| at + CHORD_MS);
        // A wait the secure hardware keeps counts down a second at a time
        // (0.6.1).
        let holding = self.state.hold_off.map(|until| (now + 1000).min(until.max(now + 1)));
        [self.toast.as_ref().map(|t| t.1), easing, self.idle_due(), held, repeat, blink, darkens, chord, holding].into_iter().flatten().min()
    }

    /// Whether the ring about the sign on the decrypt page is turning, which
    /// asks the loop for a frame every turn rather than a second apart.
    fn turning(&self) -> bool {
        self.display_on
            && self.screen() == Screen::Decrypt
            && (self.data_finish.is_some() || matches!(self.state.data, Data::Closed | Data::Opening))
    }

    /// Step the bar on the decrypt page on toward the end: one sweep from
    /// the moment the page starts waiting to the moment the partition is
    /// open. The work reports its own stages, and the sweep keeps moving
    /// past them rather than stopping on each one, so that the bar reads as
    /// one job instead of three (2026-11-19).
    fn step_data_bar(&mut self, now: u64) {
        /// How long the sweep takes to cover most of its length: the work
        /// behind it is seconds, and a bar that crawls reads as a phone that
        /// stopped.
        const SWEEP_S: f32 = 1.0;
        /// The rest of the length, run out over the wait of a slow opening,
        /// so that the bar keeps moving without ever claiming the end.
        const TAIL_S: f32 = 6.0;
        /// How long the last length takes once the partition is open: a pace
        /// the eye follows, where a bar that jumps to the end reads as a page
        /// that was never doing anything.
        const LAST_S: f32 = 0.55;
        let last = std::mem::replace(&mut self.data_moved, now);
        let dt = (now.saturating_sub(last) as f32 / 1000.0).clamp(0.0, 0.25);
        let here = self.state.data_progress;
        if self.data_finish.is_some() {
            // Its last length runs from wherever the sweep had got to, at a
            // pace of its own: the bar fills as the page is about to leave.
            let at = *self.data_finish_at.get_or_insert(now);
            let k = (now.saturating_sub(at) as f32 / (LAST_S * 1000.0)).clamp(0.0, 1.0);
            let eased = k * k * (3.0 - 2.0 * k);
            let from = self.data_finish_from.min(here);
            self.state.data_progress = from + (1.0 - from) * eased;
            return;
        }
        let started = *self.data_started.get_or_insert(now);
        let t = now.saturating_sub(started) as f32 / 1000.0;
        // One sweep: most of it in the first seconds, the last of it easing
        // out over however long the work takes.
        let sweep = 0.86 * (1.0 - (-t / SWEEP_S).exp()) + 0.134 * (1.0 - (-t / TAIL_S).exp());
        // What the work itself reported is a floor, never a ceiling: a page
        // that waits on a stage it has already passed still moves.
        let want = sweep.max(self.state.data_reported).min(0.994);
        if want <= here {
            return;
        }
        let ease = 1.0 - (-dt / 0.15).exp();
        self.state.data_progress = (here + (want - here) * ease).min(want);
    }

    /// Step the bar on the installing page on toward what update_engine last
    /// said it had written. It says so about every thirty seconds, so the bar
    /// eases toward each count instead of jumping to it, and creeps onward
    /// while no count comes: a bar that stands still for half a minute reads
    /// as a page that stopped (2026-11-20).
    fn step_install_bar(&mut self, now: u64) {
        /// The least the bar moves a second while a count is waited on.
        const CREEP: f32 = 0.0015;
        /// How far past the last count the bar may run before the next one
        /// comes, at the pace the counts have come at: no more than three
        /// percent, so that a count that fails to come cannot leave the bar
        /// far ahead of the work.
        const SLACK: f32 = 0.03;
        let writing = match &self.state.install {
            Install::Updating { stage: Some(Stage::Writing { done, total }), .. } if *total > 0 => Some((*done, *total)),
            _ => None,
        };
        let Some((done, total)) = writing else { return };
        let target = (done as f32 / total as f32).clamp(0.0, 1.0);
        let (seen, at) = self.install_seen;
        // The first turn has no turn behind it to measure against.
        let dt = if at == 0 { 0.016 } else { (now.saturating_sub(at) as f32 / 1000.0).clamp(0.0, 5.0) };
        if done > seen {
            // The first count seen is not a pace: the pace is worked out from
            // the one after it (2026-11-20).
            if at != 0 && dt >= 0.2 {
                let rate = (done - seen) as f32 / dt;
                self.state.install_rate =
                    if self.state.install_rate > 0.0 { self.state.install_rate * 0.6 + rate * 0.4 } else { rate };
            }
            self.install_seen = (done, now);
        }
        let here = self.state.install_share;
        // A step that starts again, as the write is followed by the read
        // back, puts the bar back where that step is.
        if target + 0.001 < here {
            self.state.install_share = target;
            self.dirty = true;
            return;
        }
        // The counts come half a minute apart, and a bar that stands still
        // that long reads as a page that stopped: it goes on from the last
        // count at the pace the counts have been coming at, and never more
        // than a little ahead of it (2026-11-20).
        let since = now.saturating_sub(at) as f32 / 1000.0;
        let pace = self.state.install_rate / total as f32;
        let ceiling = (target + (pace * since).min(SLACK) + 0.001).min(0.999);
        if here >= ceiling {
            return;
        }
        let ease = 1.0 - (-dt.max(0.016) / 0.5).exp();
        let step = ((ceiling - here) * ease).max(dt * CREEP);
        self.state.install_share = (here + step).min(ceiling);
        self.dirty = true;
    }

    /// Whether the lock is over the page, waiting for the knob: the panel must
    /// keep its touch controller awake then, or the taps that would light it
    /// are never reported.
    pub fn locked(&self) -> bool {
        self.lock.is_some()
    }

    /// Whether the control centre is out, on its way out or being pulled, which
    /// the loop asks for a frame a turn while.
    pub fn shade_busy(&self) -> bool {
        self.shade > 0.0 || self.shade_settle.is_some() || matches!(self.drag, Drag::Shade { .. })
    }

    /// Whether a text field's cursor shows at `now`, and when it next turns;
    /// `None` while no cursor is up.
    fn blink_at(&self, now: u64) -> Option<(bool, u64)> {
        let (_, _, since) = self.blink?;
        let n = now.saturating_sub(since) / BLINK_MS;
        Some((n.is_multiple_of(2), since + (n + 1) * BLINK_MS))
    }

    /// When sitting idle next changes the lit panel: when it dims, or once
    /// it is dimming, when it goes off.
    fn idle_due(&self) -> Option<u64> {
        let (active, after) = (self.active?, SCREEN_OFF[self.state.screen_off]?);
        if !self.display_on {
            return None;
        }
        Some(if self.bright.on { active + after - dim_span(after) } else { active + after })
    }

    /// Let time pass: the panel dims and goes off once left alone long
    /// enough, a gliding page moves on, a page past its end springs back,
    /// the bar and its title follow the scroll, and a message past its
    /// deadline goes away.
    pub fn tick(&mut self, now: u64) -> Vec<Effect> {
        let mut fx = Vec::new();
        // How much of the secure hardware's wait is left, once a second:
        // the decrypt page shows it and takes nothing until it is over
        // (0.6.1).
        if let Some(until) = self.state.hold_off {
            let left = until.saturating_sub(now).div_ceil(1000);
            if left == 0 {
                self.state.hold_off = None;
                self.state.hold_off_left = 0;
                self.dirty = true;
            } else if left != self.state.hold_off_left {
                self.state.hold_off_left = left;
                self.dirty = true;
            }
        }
        // 电源键按住够久：呼出重启菜单，屏幕也因此亮着。
        if let Some((_, Press::PowerHold { at })) = self.button
            && now.saturating_sub(at) >= POWER_HOLD_MS
        {
            self.button = None;
            if self.lock.is_none() {
                self.open(Screen::Reboot);
                self.refresh();
                fx.push(Effect::Haptic);
            }
            self.dirty = true;
        }
        // 面板收到底了，编辑态也一起完：把面板拖回顶部走的是 `Drag::Shade`，
        // 不经过 `close_shade`，标记留在这儿，下次下拉就被它挡住
        // （2026-11-22 修）。
        if self.shade <= 0.0 && (self.shade_editing || self.shade_drag.is_some()) {
            self.shade_editing = false;
            self.shade_drag = None;
            self.dirty = true;
        }
        // The control centre, let go, settles into place in one move, easing
        // out rather than swinging about where it is headed for.
        if let Some((at, from, _speed, period, target)) = self.shade_settle {
            let t = now.saturating_sub(at) as f32 / 1000.0;
            let k = (t / period).clamp(0.0, 1.0);
            // 0.45 秒的缓起缓停：看得清滑动过程又不拖沓（1.8 秒太慢，0.32 秒
            // ease-out 又像一下跳过去，2026-12-28）。
            let eased = k * k * (3.0 - 2.0 * k);
            self.shade = ((target + from * (1.0 - eased)) / SHADE_PULL_DP).clamp(0.0, 1.0);
            if k >= 1.0 {
                self.shade_settle = None;
                self.shade = (target / SHADE_PULL_DP).clamp(0.0, 1.0);
            }
            self.dirty = true;
        }
        // 录屏时每秒换一次已录时长：页面和状态栏都读这一个串，免得两处各算
        // 一遍（2026-11-21）。暂停的那一段不算进去，停着的时候秒数不动。
        if self.state.record.on {
            let (since, held, paused_at, paused) = {
                let r = &self.state.record;
                (r.since, r.held, r.paused_at, r.paused)
            };
            let up_to = if paused { paused_at } else { now };
            let secs = up_to.saturating_sub(since).saturating_sub(held) / 1000;
            let text = format!("{}:{:02}", secs / 60, secs % 60);
            if text != self.state.record.elapsed {
                self.state.record.elapsed = text;
                self.dirty = true;
            }
        }
        // The installing page's bar follows what update_engine reports it
        // has written, at a pace the eye follows rather than in the jumps of
        // thirty seconds it reports them in (2026-11-20).
        if self.display_on {
            self.step_install_bar(now);
        }
        // The decrypt page while the partition is being opened, and while it
        // waits for the phone's own parts to come up: its ring turns every
        // frame, and the bar under it steps on toward the work's own stages.
        // With the partition open the page stays a moment longer, until the
        // bar has run its last length, so that it is never left part full.
        let decrypting = self.screen() == Screen::Decrypt
            && matches!(self.state.data, Data::Closed | Data::Opening)
            && self.display_on;
        let finishing = self.data_finish.is_some() && self.screen() == Screen::Decrypt && self.display_on;
        if decrypting || finishing {
            self.state.data_phase = (now % RING_MS) as f32 / RING_MS as f32;
            if decrypting {
                self.data_started.get_or_insert(now);
            }
            self.step_data_bar(now);
            let mut leaving = None;
            if let Some(after) = self.data_finish {
                let at = *self.data_finish_at.get_or_insert(now);
                // The bar's last length, and no longer than that: whatever
                // stops the bar, the page still does what it is for. A page
                // waiting for a bar that no longer moves is the one thing it
                // must never be left doing (2026-11-19).
                // The page goes with the frame it last showed, so it goes only
                // once that frame is back: the one let go for the ring to turn
                // is drawn again by the turn's own draw (2026-11-19).
                if (self.state.data_progress >= 0.999 || now.saturating_sub(at) >= LAST_LEN_MS) && self.frame.is_some() {
                    self.data_finish = None;
                    self.data_finish_at = None;
                    leaving = Some(after);
                }
            }
            match leaving {
                Some(DataAfter::Open) => {
                    self.state.data = Data::Open;
                    self.state.code.clear();
                    self.refresh();
                }
                Some(DataAfter::Home) => self.leave_decrypt(),
                None => {
                    // The frame drawn is the page as it stood: without letting
                    // it go, the ring is drawn once and never turns again. It
                    // is let go only while the page stays; leaving takes it.
                    self.frame = None;
                    self.dirty = true;
                }
            }
        } else if !matches!(self.state.data, Data::Closed | Data::Opening | Data::Locked { .. }) {
            // Nothing is opening the partition any more: the next page that
            // opens it starts the sweep afresh. A page left off the screen
            // while it still opens keeps its start, so that the bar goes on
            // from where it was rather than crawling up behind the work; a
            // page asking for a screen lock keeps it too, so that the bar
            // does not stand still while what was typed opens the files
            // behind it (2026-11-19).
            self.data_started = None;
        }
        // The key waiting for its partner in a screenshot, left alone long
        // enough, does what it does alone.
        // The sheet goes first, and the shot is taken a few frames later, once
        // the page under it has been drawn: taken at once, the sheet would be
        // in it.
        if let Some(at) = self.shot_when
            && now >= at
        {
            self.shot_when = None;
            fx.push(Effect::Screenshot { storage: self.state.place_open(Place::Storage) });
        }
        // 落空的翻页意图：列表一到就补这一下（点击发生时按键还没画出来）。
        if let Some(by) = self.state.page_pending.take()
            && matches!(self.screen(), Screen::DataApps | Screen::Modules) && matches!(&self.state.apps, Some(Ok(_))) {
                let action = match self.screen() {
                    Screen::DataApps => Action::AppPage(by),
                    _ => Action::ModulePage(by),
                };
                fx.extend(self.act(action, now));
            }
        if self.chord.is_some_and(|(_, at)| now >= at + CHORD_MS) {
            fx.extend(self.let_chord_go(now));
        }
        // 排序页上按住一条：拎起来，之后跟着手指上下走（同步自 Ff428，
        // 2026-11-28）。
        if let Drag::Press { action: Some(Action::HomePick(entry)), at, .. } = self.drag
            && now >= at + LONG_PRESS_MS
        {
            match self.lift_entry(entry) {
                Some(lifted) => {
                    // 刚拎起来时先不画浮动卡：这一行还在原位，一出现就少一行，
                    // 下面的行会「跳」一下。等第一次真的移动了再画。
                    self.drag = Drag::EntryDrag(lifted);
                    fx.push(Effect::Haptic);
                    self.refresh();
                }
                None => self.drag = Drag::Held,
            }
        }
        // 排序页上按住一栏的标题：拎起来，手指过哪一栏就跟哪一栏换位
        // （2026-12-02 用户要的「分组长按上下排序」，与拎条目同一套手感：
        // 换一格震一下、整栏从旧位置滑过来）。
        if let Drag::Press { action: Some(Action::HomeOpenSection(i) | Action::HomeToSection(Some(i))), at, .. } = self.drag
            && now >= at + LONG_PRESS_MS
        {
            self.materialize_home();
            if i < self.state.home_sections.len() {
                // 手上拎着一条也照样能拎起一栏（2026-12-02）。这里先不把那条放
                // 下：放下会让「单独放在首页」那块少一行、整排栏目往上跳，拖动
                // 判位置的参照系跟着错位（手指还按在旧位置、判断却按新布局算），
                // 真机上就是「拎着一条再拖栏，栏不换位」。等松手再放下（见
                // input.rs 的 SectionDrag Up）。
                self.state.home_grab = Some(i);
                self.drag = Drag::SectionDrag(SectionDrag { at: i });
                self.drag_at = None;
                // 长按这一刻把各栏标题的物理位置拍下来，整段拖动都用这张快照
                // 判「手指停在第几栏」，换位后栏怎么重排都不影响（2026-12-02）。
                self.section_slots = self.capture_section_slots();
                fx.push(Effect::Haptic);
                self.refresh();
            } else {
                self.drag = Drag::Held;
            }
        }
        // An entry of the file manager held long enough, under a finger or
        // the power key, opens what can be done with it, a folder as much as
        // a file, with a tap of the motor. 在文件管理里长按直接进多选，并把这
        // 一条勾上：挑好几个文件不用先去点顶上那枚圆钮（2026-12-12）。
        if let Drag::Press { action: Some(Action::OpenEntry(i)), at, .. } = self.drag
            && now >= at + LONG_PRESS_MS
        {
            self.drag = Drag::Held;
            if matches!(self.screen(), Screen::Files | Screen::FilesOtg) {
                let name = self.state.folder(self.screen()).entries.as_ref().ok().and_then(|e| e.get(i)).map(|e| e.name.clone());
                if let Some(name) = name {
                    self.state.choosing = true;
                    self.state.chosen.insert(name);
                    self.refresh();
                    fx.push(Effect::Haptic);
                }
            } else {
                fx.extend(self.held_entry(i));
            }
        }
        // 那一栏滑回自己的位置：按时间收。以前每帧乘 0.42，60 帧下四帧就到了，
        // 看着是「一下跳过去」；现在 τ≈70 ms，二百多毫秒滑完（2026-12-02）。
        if let Some((slot, slide)) = self.state.home_slide {
            let dt = self.home_slide_at.map_or(16.0, |at| now.saturating_sub(at) as f32).clamp(1.0, 48.0);
            self.home_slide_at = Some(now);
            let next = slide * (-dt / 70.0).exp();
            self.state.home_slide = if next.abs() < 0.06 { None } else { Some((slot, next)) };
            self.refresh();
        }
        // 模块长按 = 标记下次启动时移除（再长按一次取消），和 KSU 的做法一致。
        if let Drag::Press { action: Some(Action::ModuleToggle(i)), at, .. } = self.drag
            && now >= at + LONG_PRESS_MS
        {
            self.drag = Drag::Held;
            fx.push(Effect::Haptic);
            fx.extend(self.act(Action::ModuleRemove(i), now));
        }
        if let Some((key, Press::Power { spot: Spot { stop: Stop::Hit(Action::OpenEntry(i)), .. }, at })) = self.button
            && now >= at + LONG_PRESS_MS
        {
            self.button = Some((key, Press::Spent));
            fx.extend(self.held_entry(i));
        }
        let active = *self.active.get_or_insert(now);
        if let (true, Some(after)) = (self.display_on, SCREEN_OFF[self.state.screen_off]) {
            let idle = now.saturating_sub(active);
            if idle >= after {
                self.sleep(now);
            } else if idle >= after - dim_span(after) {
                self.bright.set(false, now);
            }
        }
        // The charging screen goes once it has shown long enough: on a
        // panel lit for it, with the panel, else for the page.
        if self.display_on && self.charging.as_ref().is_some_and(|c| c.shown.on && now >= c.since + CHARGE_MS) {
            let c = self.charging.as_mut().expect("the charging screen shows");
            if c.dark_after {
                self.sleep(now);
            } else {
                c.shown.set(false, now);
            }
        }
        if self.charging.as_ref().is_some_and(|c| !c.shown.on && !c.shown.moving(now)) {
            self.end_charging();
        }
        // Once the content is dark, the panel is off, and what showed goes
        // with it.
        if !self.display_on && self.darkening.is_some() && self.curtain.level(now) <= 0.0 {
            self.darkening = None;
            self.end_charging();
        }
        if self.curtain.moving(now) || self.charging.is_some() {
            self.dirty = true;
        }
        if self.toast.as_ref().is_some_and(|m| now >= m.1) {
            self.toast = None;
            self.dirty = true;
        }
        if self.blink_at(now).is_some_and(|(on, _)| on != self.caret_shown) || self.morph.is_some() || self.turn.is_some() {
            self.dirty = true;
        }
        if let Some(p) = self.row_press {
            if p.gone(now) {
                self.row_press = None;
                self.row_art = None;
                self.dirty = true;
            } else if p.changing(now) {
                self.dirty = true;
            }
        }
        if let Some(fling) = self.fling {
            let (y, done) = fling.at(now);
            let next = y.clamp(0.0, self.max_scroll());
            let top = self.top_mut();
            if next != top.1 {
                top.1 = next;
                self.dirty = true;
            }
            if next != y {
                // The glide ran into an end: the speed it had left throws
                // the page past it, and it springs back.
                let speed = fling.velocity(now);
                let period = if speed.abs() <= self.theme().m.dp(HARD_BOUNCE_DP) { 0.4 } else { 0.55 };
                self.bounce = Some(Spring::new(now, 0.0, speed, period));
                self.fling = None;
            } else if done {
                self.fling = None;
                self.settle_fold(now);
            }
        }
        if let Some((glide, pitch, scrolled)) = self.glide {
            let (y, done) = glide.at(now);
            let rows = (y / pitch).trunc() as isize;
            if rows != scrolled {
                self.scroll_rows(rows - scrolled);
            }
            self.glide = if done { None } else { Some((glide, pitch, rows)) };
        }
        if let Some(b) = self.bounce {
            self.dirty = true;
            if b.at(now).1 {
                self.bounce = None;
            }
        }
        if let Some((target, spring)) = self.seek {
            let (off, done) = spring.at(now);
            let at = if done { target } else { (target + off).clamp(0.0, self.max_scroll()) };
            let top = self.top_mut();
            if top.1 != at {
                top.1 = at;
                self.dirty = true;
            }
            if done {
                self.seek = None;
            }
        }
        // The power key held on a swipe-to-confirm control slides its knob.
        if let Some((_, Press::Slide { which, track, at })) = self.button {
            let along = (now.saturating_sub(at) as f32 / SLIDE_MS as f32).min(1.0);
            if along != self.state.confirm {
                self.state.confirm = along;
                self.knob = Some((which, track));
                self.dirty = true;
            }
        }
        // A volume key held moves the light on and on, once the page it
        // last moved on has been drawn.
        if let Some((key, Press::Volume { down, next })) = self.button
            && now >= next
            && self.frame.is_some()
        {
            self.button = Some((key, Press::Volume { down, next: now + REPEAT_MS }));
            fx.extend(self.volume(down, now));
        }
        if let Some((_, _, s)) = self.cue {
            self.dirty = true;
            if s.at(now).1 {
                self.cue = None;
            }
        }
        if self.screen() == Screen::About {
            let look = self.theme().hero.glow;
            match &mut self.glow {
                Some(g) if std::ptr::eq(g.look(), look) => g.advance(now),
                _ => self.glow = Some(GlowClock::new(look, now)),
            }
            if self.glowing() {
                self.dirty = true;
            }
        }
        self.follow_scroll(now);
        fx
    }

    /// Whether the About page's field is on screen, moving.
    fn glowing(&self) -> bool {
        self.glow.is_some() && self.display_on && self.top().1 < self.theme().m.dp(ABOUT_FIELD_DP)
    }

    /// Whether the bar's title and the bar belong over the rendered page
    /// where it is scrolled: the title once the large one has faded, the bar
    /// once the content slides under it. On the About page both come once
    /// the version has faded out.
    fn bar_wanted(&self) -> Option<(bool, bool)> {
        let fr = self.frame.as_ref()?;
        let t = self.theme();
        let scroll = self.top().1;
        Some(if fr.hero.is_some() {
            let gone = scroll >= t.m.dp(ABOUT_LOGO_DP) - widgets::bar_bottom(&t);
            (gone, gone)
        } else {
            let under = (fr.content_top - widgets::bar_bottom(&t) - t.m.dp(20.0)).max(0.0);
            (fr.header && fr.title_lift(scroll) >= t.m.dp(TITLE_FADE_DP), scroll > under)
        })
    }

    /// Bring the bar and its title in or out as the page scrolls.
    fn follow_scroll(&mut self, now: u64) {
        let Some((title, bar)) = self.bar_wanted() else { return };
        self.title.set(title, now);
        self.bar.set(bar, now);
        if self.title.moving(now) || self.bar.moving(now) {
            self.dirty = true;
        }
    }

    /// How far past its end the page shows at `now`: negative past the
    /// top, positive past the bottom.
    fn overscroll(&self, now: u64) -> f32 {
        if self.pull != 0.0 {
            motion::rubber(self.pull, self.h as f32)
        } else {
            self.bounce.map_or(0.0, |b| b.at(now).0)
        }
    }

    /// Something laid over the page changed (the clock): compose again.
    pub fn redraw(&mut self) {
        self.dirty = true;
    }

    /// The settings the pages show, as they are kept between starts.
    pub fn settings(&self) -> Settings {
        Settings::of(&self.state)
    }

    /// 排序页上这一条现在在哪一列、第几格。
    fn order_place(&self, entry: Entry) -> (OrderList, usize) {
        if let Some(at) = self.state.home_top.iter().position(|e| *e == entry) {
            return (OrderList::Top, at);
        }
        for (i, section) in self.state.home_sections.iter().enumerate() {
            if let Some(at) = section.entries.iter().position(|e| *e == entry) {
                return (OrderList::Section(i), at);
            }
        }
        (OrderList::Rest, self.state.home_rest.iter().position(|e| *e == entry).unwrap_or(0))
    }

    /// 整页从上到下每一行在哪一栏、第几格：顶置 → 各栏（「其他」插在它
    /// 说的那个位置）→「其他」。排行顺序与 `pages::home_order` 画的顺序一致。
    fn order_rows(&self) -> Vec<(OrderList, usize)> {
        let mut rows = Vec::new();
        for k in 0..self.state.home_top.len() {
            rows.push((OrderList::Top, k));
        }
        let len = self.state.home_sections.len();
        let rest_at = self.state.home_rest_at.unwrap_or(len).min(len);
        for (i, section) in self.state.home_sections.iter().enumerate() {
            if i == rest_at {
                rows.extend((0..self.state.home_rest.len()).map(|k| (OrderList::Rest, k)));
            }
            rows.extend((0..section.entries.len()).map(|k| (OrderList::Section(i), k)));
        }
        if rest_at >= len {
            rows.extend((0..self.state.home_rest.len()).map(|k| (OrderList::Rest, k)));
        }
        rows
    }

    /// 长按之后把这一条拎起来：整页第一行的顶、行距、行数，全取这一帧画出来
    /// 的命中框，不再另算一遍（免得「画在那儿、拖不动」）。第一次用的时候
    /// 分组还只在显示层，先落进 state 再拎。
    fn lift_entry(&mut self, entry: Entry) -> Option<EntryDrag> {
        self.materialize_home();
        let (edges, row_h) = {
            let frame = self.frame.as_ref()?;
            let mut edges: Vec<f32> = frame
                .hits
                .iter()
                .filter(|h| matches!(h.action, Action::HomePick(_)))
                .map(|h| h.rect.y)
                .collect();
            let row_h = frame
                .hits
                .iter()
                .find(|h| matches!(h.action, Action::HomePick(_)))
                .map_or(0.0, |h| h.rect.h);
            edges.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            (edges, row_h)
        };
        let total = edges.len();
        if total == 0 || row_h <= 0.0 {
            return None;
        }
        self.drag_edges = edges;
        if !self.order_rows().iter().any(|(list, at)| self.order_entry(*list, *at) == Some(entry)) {
            return None;
        }
        Some(EntryDrag { entry, row_h, total })
    }

    /// 某一栏里第 `at` 格是哪一条。
    fn order_entry(&self, list: OrderList, at: usize) -> Option<Entry> {
        match list {
            OrderList::Top => self.state.home_top.get(at).copied(),
            OrderList::Section(i) => self.state.home_sections.get(i)?.entries.get(at).copied(),
            OrderList::Rest => self.state.home_rest.get(at).copied(),
        }
    }

    /// 手指在 `y`（屏幕坐标）这一处，把拎着的那一条放到它该去的地方：跑到第一
    /// 行上面就是顶置；否则落进手指下那一行的位置（那一行往后让一格，看着就是
    /// 「压在这一行上面」）；到了最后一行的中线以下就是整页最底下。
    /// 松手时也调它一遍 —— 最后一个 Move 可能被节流丢掉，落下时用的是上一次
    /// 的位置（2026-11-28）。
    fn settle_drag(&mut self, drag: EntryDrag, y: f32) -> bool {
        let page_y = y + self.top().1;
        let total = drag.total.max(1);
        let edges = std::mem::take(&mut self.drag_edges);
        if edges.is_empty() {
            return false;
        }
        let moved = if page_y < edges[0] {
            // 第一行上面：那是「单独放在首页」那一段。
            self.move_entry_to_top(drag.entry)
        } else if page_y >= edges[edges.len() - 1] + drag.row_h * 0.5 {
            // 最后一行过了中线：整页最底下。
            self.move_entry_to_end(drag.entry)
        } else {
            // 手指落在哪一行上，就顶掉它那一格（行顶是按这一帧的真实位置取的，
            // 栏头的高度也算在内，不会一格一格地偏）。
            let at = (edges.partition_point(|&top| top <= page_y) - 1).min(total - 1);
            self.move_entry_to_row(drag.entry, at)
        };
        self.drag_edges = edges;
        moved
    }

    /// 从当前这一帧的命中表里取各栏标题的几何（页面坐标）。
    fn capture_section_slots(&self) -> Vec<(usize, f32, f32)> {
        let Some(frame) = self.frame.as_ref() else { return Vec::new() };
        let mut slots: Vec<(usize, f32, f32)> = frame
            .hits
            .iter()
            .filter_map(|h| match h.action {
                Action::HomeOpenSection(i) | Action::HomeToSection(Some(i)) => Some((i, h.rect.y, h.rect.y + h.rect.h)),
                _ => None,
            })
            .collect();
        slots.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        slots.dedup_by_key(|slot| slot.0);
        slots
    }

    /// 排序页上手指在页面 `page_y` 处指着第几栏：按最近的一栏标题算。
    /// 栏高不一样（展开的栏带一排条目），所以记的是每一栏标题的位置，不是
    /// 「第几格乘行距」。
    ///
    /// 拖动全程用长按那一刻定下的槽位快照（`section_slots`），不再每帧从
    /// 重排后的帧重建 —— 换过位之后各栏高矮不同会整体重排，手指明明停在第
    /// 2 栏，最近栏却算成第 3 栏，栏就一路滑到最底（2026-12-02 用户报的
    /// 「拖动换位没效果 / 乱跑到最后」）。快照在长按开始时取一次，松手清掉。
    fn section_at(&mut self, page_y: f32) -> Option<usize> {
        if self.section_slots.is_empty() {
            self.section_slots = self.capture_section_slots();
        }
        if self.section_slots.is_empty() {
            return None;
        }
        let mut best: Option<(usize, f32)> = None;
        for &(i, top, bottom) in &self.section_slots {
            let away = if page_y < top {
                top - page_y
            } else if page_y > bottom {
                page_y - bottom
            } else {
                0.0
            };
            if best.is_none_or(|(_, was)| away < was) {
                best = Some((i, away));
            }
        }
        best.map(|(i, _)| i)
    }

    /// 把第 `from` 栏挪到第 `to` 位，其余各栏让位；「其他」跟着改自己的位置。
    fn move_section(&mut self, from: usize, to: usize) -> bool {
        let len = self.state.home_sections.len();
        if from >= len || to >= len || from == to {
            return false;
        }
        let section = self.state.home_sections.remove(from);
        self.state.home_sections.insert(to, section);
        if let Some(rest) = self.state.home_rest_at {
            let moved = if from < rest && to >= rest {
                rest - 1
            } else if from > rest && to <= rest {
                rest + 1
            } else {
                rest
            };
            self.state.home_rest_at = Some(moved.min(len));
        }
        if self.state.section_view == Some(from) {
            self.state.section_view = Some(to);
        }
        if self.state.home_grab == Some(from) {
            self.state.home_grab = Some(to);
        }
        // 槽位快照（`section_slots`）不能在这里清：它是拖动开始时按物理位置
        // 定下的参照系，手指停在第几栏就换到第几栏，跟栏被挪走后怎么重排无关。
        // 以前每换一次就清、下一帧从重排后的帧重建，手指明明还在第 2 栏却被算
        // 成第 3 栏，一栏就从第 1 位被拖到最底（2026-12-02 用户报的）。
        // 快照在长按开始取、松手清。
        // 从原来的位置滑到新的位置，不是一下跳过去。
        self.state.home_slide = Some((to, if to < from { 3.2 } else { -3.2 }));
        true
    }

    /// 拎到「单独放在首页」那一段：放进顶置的第一格。
    ///
    /// 不能走 `move_entry_to_row(.., 0)` —— 「顶置还是空的」时候整页第 0 行是
    /// 第一栏的第一条，那样会落进那一栏，看着就像没生效（2026-11-28）。
    fn move_entry_to_top(&mut self, entry: Entry) -> bool {
        let (list, at) = self.order_place(entry);
        if list == OrderList::Top && at == 0 {
            return false;
        }
        detach(&mut self.state.home_sections, &mut self.state.home_top, &mut self.state.home_rest, entry);
        self.state.home_top.insert(0, entry);
        true
    }

    /// 把拎着的那一条挪到整页的第 `flat` 行：那一条往后让一格，它占那一格。
    fn move_entry_to_row(&mut self, entry: Entry, flat: usize) -> bool {
        let plan = self.order_rows();
        let Some(&(target, _)) = plan.get(flat.min(plan.len().saturating_sub(1))) else {
            return false;
        };
        let (from_list, from) = self.order_place(entry);
        // 目标栏里排在它前面、又不是它自己的有几条 —— 就是摘掉自己之后该插的位置。
        let at = plan[..flat.min(plan.len())]
            .iter()
            .filter(|(list, idx)| *list == target && !(*list == from_list && *idx == from))
            .count();
        self.put_entry(entry, target, at)
    }

    /// 放到整页的最底下：最后一栏的末尾。
    fn move_entry_to_end(&mut self, entry: Entry) -> bool {
        let plan = self.order_rows();
        let Some(&(target, _)) = plan.last() else {
            return false;
        };
        let (from_list, from) = self.order_place(entry);
        let at = plan
            .iter()
            .filter(|(list, idx)| *list == target && !(*list == from_list && *idx == from))
            .count();
        self.put_entry(entry, target, at)
    }

    /// 把一条从它现在的位置摘下来，插进 `target` 这个列表的第 `at` 格
    /// （`at` 是摘掉自己之后的位置）。真的挪动了才返回 true。
    fn put_entry(&mut self, entry: Entry, target: OrderList, at: usize) -> bool {
        let was = self.order_flat();
        let (from_list, from) = self.order_place(entry);
        match from_list {
            OrderList::Top => {
                self.state.home_top.remove(from);
            }
            OrderList::Section(i) => {
                if let Some(section) = self.state.home_sections.get_mut(i) {
                    section.entries.remove(from);
                }
            }
            OrderList::Rest => {
                self.state.home_rest.remove(from);
            }
        }
        match target {
            OrderList::Top => {
                let n = self.state.home_top.len();
                self.state.home_top.insert(at.min(n), entry);
            }
            OrderList::Section(i) => match self.state.home_sections.get_mut(i) {
                Some(section) => {
                    let n = section.entries.len();
                    section.entries.insert(at.min(n), entry);
                }
                None => self.state.home_rest.push(entry),
            },
            OrderList::Rest => {
                let n = self.state.home_rest.len();
                self.state.home_rest.insert(at.min(n), entry);
            }
        }
        was != self.order_flat()
    }

    /// 整页从上到下每一条的顺序：只用来判断「有没有真的挪动」。
    fn order_flat(&self) -> Vec<Entry> {
        self.order_rows().iter().filter_map(|(list, at)| self.order_entry(*list, *at)).collect()
    }

    /// Take the settings `kept` from the starts before, and speak the
    /// language chosen then, or else the one the system `named`, or else
    /// the one the pages last spoke.
    pub fn take_settings(&mut self, kept: Option<&Settings>, named: Option<Lang>) {
        if let Some(kept) = kept {
            kept.apply(&mut self.state);
        }
        if !self.state.language_chosen
            && let Some(lang) = named.or(kept.and_then(Settings::spoken))
        {
            self.state.lang = lang;
        }
        // 上一版的出厂摆法（一栏「刷机与备份」+ 其余全在「其他」）换成这一版
        // 的四栏；自己分过组、改过名的一律不动（2026-11-28）。
        home::upgrade(&mut self.state);
        // 「首页分组展开」关掉：不用记，每次起来都是全折起（2026-11-28 用户的
        // 意思：开着才按上次的来，关掉就一律收起）。
        if !self.state.home_keep_open {
            for section in &mut self.state.home_sections {
                section.collapsed = true;
            }
            self.state.home_rest_collapsed = true;
        }
        // 「首页分组展开」关掉：不用记，每次起来都是全折起（同步自 Ff428，
        // 2026-11-28。开着才按上次的来）。
        if !self.state.home_keep_open {
            for section in &mut self.state.home_sections {
                section.collapsed = true;
            }
            self.state.home_rest_collapsed = true;
        }
        self.refresh();
    }

    /// The page's readings changed (battery, storage): render it again.
    pub fn refresh(&mut self) {
        self.frame = None;
        self.stale.clear();
        self.spots = None;
        self.knob = None;
        self.row_art = None;
        self.shown = None;
        self.layer = None;
        self.spare.extend(self.drawn.drain(..).map(|(_, c)| c));
        self.dirty = true;
    }

    /// 编辑首页「拎起 / 放下」后只重画顶部这一条带：版式没变（行数与高度固定，
    /// 见 `pages::madrid_edit`），下面的候选列表与页脚照旧用缓存的帧（V6.1）。
    pub(super) fn refresh_edit_top(&mut self) {
        let end = (self.h as f32 * 1.3) as u32;
        self.refresh_rows(0, end);
    }

    /// 这一页的画布会不会画到电池读数（电量 / 充电状态 / 健康 / 温度）。
    /// 电池每秒读数抖动时只有这些页面需要整页重画；其它页面（比如编辑首页）
    /// 缓存的帧照用，只重画状态栏，省掉每秒一次 30–50 ms 的整页重排（V6.1）。
    pub fn page_reads_battery(&self) -> bool {
        matches!(
            self.screen(),
            Screen::Home
                | Screen::About
                | Screen::Specs
                | Screen::Charge
                | Screen::Install
                | Screen::Update
                | Screen::SkywardUpdate
                | Screen::Reboot
        )
    }

    /// What the page shows changed only in rows `first..end`: draw those
    /// again, and the rest stays as drawn.
    fn refresh_rows(&mut self, first: u32, end: u32) {
        if self.frame.is_none() {
            return;
        }
        self.stale.push((first, end));
        self.spots = None;
        self.shown = None;
        self.layer = None;
        self.dirty = true;
    }
}

#[cfg(test)]
mod align_tests {
    //! 翻页按钮与标题的竖直位置：用像素量，不靠眼睛。

    use super::testing::*;
    use super::{Action, App, Effect, Screen};

    #[test]
    fn 翻页与标题在同一条水平线上() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::DataApps, W, H, PPD);
        let apps: Vec<super::dataapp::DataApp> = (0..25)
            .map(|k| super::dataapp::DataApp {
                package: format!("com.example.app{k}"),
                dir: format!("/data/app/~~x/com.example.app{k}-y"),
                label: format!("应用 {k}"),
                version: String::new(),
                installed: 0,
                updated: 0,
                size: 0,
                icon: Vec::new(),
                system: false,
            })
            .collect();
        app.state.apps = Some(Ok(apps));
        let frame = app.frame(&f, &i);
        let next = frame.hits.iter().find(|h| h.action == Action::AppPage(1)).expect("a next pill").rect;
        let t = app.theme();
        let sprite = crate::widgets::big_title(&t, &f, "应用管理");
        let mut first = None;
        let mut last = 0;
        for row in 0..sprite.h as usize {
            let covered = (0..sprite.w as usize).any(|col| sprite.cov[row * sprite.w as usize + col] > 8);
            if covered {
                first.get_or_insert(row);
                last = row;
            }
        }
        let ink = sprite.y + (first.unwrap_or(0) as f32 + last as f32) / 2.0;
        let pill = next.centre().1;
        println!("标题墨迹中心 {ink:.1}，翻页按钮中心 {pill:.1}，差 {:.1}", pill - ink);
        assert!((pill - ink).abs() <= 6.0, "翻页与标题应当在同一条水平线上，差 {:.1}px", pill - ink);
    }

    #[test]
    fn 点一次下一页就翻一页() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::DataApps, W, H, PPD);
        let apps: Vec<super::dataapp::DataApp> = (0..25)
            .map(|k| super::dataapp::DataApp {
                package: format!("com.example.app{k}"),
                dir: format!("/data/app/~~x/com.example.app{k}-y"),
                label: format!("应用 {k}"),
                version: String::new(),
                installed: 0,
                updated: 0,
                size: 0,
                icon: Vec::new(),
                system: false,
            })
            .collect();
        app.state.apps = Some(Ok(apps));
        for want in [1usize, 2] {
            tap(&mut app, &f, &i, Action::AppPage(1));
            assert_eq!(app.state.app_page, want, "点一次翻一页");
        }
    }

    #[test]
    fn 三个翻页控件不互相压住() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::DataApps, W, H, PPD);
        let apps: Vec<super::dataapp::DataApp> = (0..90)
            .map(|k| super::dataapp::DataApp {
                package: format!("com.example.app{k}"),
                dir: format!("/data/app/~~x/com.example.app{k}-y"),
                label: format!("应用 {k}"),
                version: String::new(),
                installed: 0,
                updated: 0,
                size: 0,
                icon: Vec::new(),
                system: false,
            })
            .collect();
        app.state.apps = Some(Ok(apps));
        app.state.app_page = 4;
        let fr = app.frame(&f, &i);
        let prev = fr.hits.iter().find(|h| h.action == Action::AppPage(-1)).expect("prev").rect;
        let next = fr.hits.iter().find(|h| h.action == Action::AppPage(1)).expect("next").rect;
        let t = app.theme();
        println!("m.w={} margin={:.1} 上一页 {:?}  下一页 {:?}", t.m.w, t.m.margin, prev, next);
        assert!(prev.x + prev.w < next.x, "上一页不能压到下一页：{:?} / {:?}", prev, next);
    }

    #[test]
    fn 翻页按钮的位置不随页码变() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::DataApps, W, H, PPD);
        let apps: Vec<super::dataapp::DataApp> = (0..30)
            .map(|k| super::dataapp::DataApp {
                package: format!("com.example.app{k}"),
                dir: format!("/data/app/~~x/com.example.app{k}-y"),
                label: format!("应用 {k}"),
                version: String::new(),
                installed: 0,
                updated: 0,
                size: 0,
                icon: Vec::new(),
                system: false,
            })
            .collect();
        app.state.apps = Some(Ok(apps));
        let first = app.frame(&f, &i).hits.iter().find(|h| h.action == Action::AppPage(1)).expect("next on page 1").rect;
        app.state.app_page = 1;
        let second = app.frame(&f, &i).hits.iter().find(|h| h.action == Action::AppPage(1)).expect("next on page 2").rect;
        assert_eq!(first, second, "「下一页」不能在翻页后挪位置");

        // 模块页同样。
        let mut m = App::new(Screen::Modules, W, H, PPD);
        let mods: Vec<super::ModuleRow> = (0..20)
            .map(|k| super::ModuleRow {
                id: format!("m{k}"),
                name: format!("模块 {k}"),
                note: "v1".into(),
                about: String::new(),
                enabled: true,
                removing: false,
            })
            .collect();
        m.state.modules = Some(Ok(mods));
        let a = m.frame(&f, &i).hits.iter().find(|h| h.action == Action::ModulePage(1)).expect("next on page 1").rect;
        m.state.module_page = 1;
        let b = m.frame(&f, &i).hits.iter().find(|h| h.action == Action::ModulePage(1)).expect("next on page 2").rect;
        assert_eq!(a, b, "模块页的「下一页」也不能挪位置");
    }

    #[test]
    fn 模块页的翻页也在标题那条线上() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Modules, W, H, PPD);
        let mods: Vec<super::ModuleRow> = (0..16)
            .map(|k| super::ModuleRow {
                id: format!("m{k}"),
                name: format!("模块 {k}"),
                note: "v1.0".into(),
                about: String::new(),
                enabled: true,
                removing: false,
            })
            .collect();
        app.state.modules = Some(Ok(mods));
        let frame = app.frame(&f, &i);
        let next = frame.hits.iter().find(|h| h.action == Action::ModulePage(1)).expect("a next pill").rect;
        let t = app.theme();
        let sprite = crate::widgets::big_title(&t, &f, "模块管理");
        let mut first = None;
        let mut last = 0;
        for row in 0..sprite.h as usize {
            let covered = (0..sprite.w as usize).any(|col| sprite.cov[row * sprite.w as usize + col] > 8);
            if covered {
                first.get_or_insert(row);
                last = row;
            }
        }
        let ink = sprite.y + (first.unwrap_or(0) as f32 + last as f32) / 2.0;
        let pill = next.centre().1;
        println!("模块页：标题墨迹中心 {ink:.1}，翻页按钮中心 {pill:.1}，差 {:.1}", pill - ink);
        assert!((pill - ink).abs() <= 6.0, "模块页的翻页也应当在标题那条线上，差 {:.1}px", pill - ink);
    }

    /// 系统应用点得开：详情页给的是导出安装包，不是卸载（分区只读）。
    #[test]
    fn 系统应用点得开详情并能导出安装包() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::SystemApps, W, H, PPD);
        app.set_sys_apps(vec![super::dataapp::DataApp {
            package: "com.android.settings".into(),
            dir: "/mnt/system/system/priv-app/Settings".into(),
            label: "com.android.settings".into(),
            version: String::new(),
            installed: 0,
            updated: 0,
            size: 4096,
            icon: Vec::new(),
            system: true,
        }]);
        assert_eq!(tap(&mut app, &f, &i, Action::SysAppOpen(0)), vec![Effect::ReadAppStates], "进系统应用详情要读一次它的停用状态");
        assert_eq!(app.screen(), Screen::DataAppInfo, "点一行进的是详情");
        let page = app.frame(&f, &i);
        let export = Action::SysAppExport(0);
        assert!(page.hits.iter().any(|h| h.action == export), "详情里有导出");
        assert!(
            page.hits.iter().all(|h| !matches!(h.action, Action::DataAppRemove(_) | Action::DataAppOpen(_))),
            "系统应用不从这里卸"
        );
        assert_eq!(
            tap(&mut app, &f, &i, export),
            vec![Effect::ExportApk { from: "/mnt/system/system/priv-app/Settings".into(), name: "com.android.settings".into() }]
        );
    }
}
