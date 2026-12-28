//! The settings the pages keep from one start of the recovery to the next:
//! the Settings page's, the install page's options, what a backup takes and
//! where it goes, and which logs are exported where. They are kept as JSON,
//! each value as what it means, a language as its locale, a time in seconds,
//! a time zone, a part or a place by its name, so a later version that lists
//! them otherwise reads them the same.

use crate::app::{default_wallpaper_dir, listed, SystemZone, Place, State, SCREEN_OFF, TIME_ZONES, WALLPAPER_DIRS};
use crate::Lang;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// How long settings stand unchanged before they are written, so a slider
/// dragged across the page is written once, after the hand stops.
pub const WAIT_MS: u64 = 2000;

/// The parts a backup takes, by name, in the order of the backup page.
const PARTS: [&str; 4] = ["boot", "system", "data", "modem"];
/// Where a backup goes, by name.
const STORAGE: &str = "storage";
const USB_DRIVE: &str = "usb_drive";
/// The logs exported, and where they go, by name, in the order of the page
/// that exports them.
const LOGS: [&str; 4] = ["recovery", "kernel", "system", "last_start"];
const LOG_PLACES: [&str; 2] = ["temporary", "storage"];

/// 手动指定的 IPv4：地址、掩码、网关，和 DNS（逗号或空格分隔，可空，空则用网关）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StaticV4 {
    pub address: String,
    pub mask: String,
    pub gateway: String,
    pub dns: String,
}

/// The settings as they are kept. A value missing is the one a recovery
/// starts with, and one this version does not know is left out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The language chosen on the language page, as a locale; none while
    /// the pages speak the one the system names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The language the pages last spoke, as a locale, for a start that
    /// names none, as fastboot's does.
    pub spoken: Option<String>,
    pub dark: bool,
    /// 主题号；老设置文件没有这个键，就按 `dark` 推（0 或 1）。
    #[serde(default)]
    pub theme: Option<u8>,
    /// 界面风格：`classic` 或 `madrid`；空/认不出按经典（2026-12-28）。
    #[serde(default)]
    pub skin: String,
    /// Madrid 皮肤的底色方案：`obsidian` 等，见 [`crate::theme::MadridKind`]。
    #[serde(default)]
    pub madrid_theme: String,
    /// Madrid 皮肤的强调色：`theme`（跟随配色）或 `blue` 等。
    #[serde(default)]
    pub madrid_accent: String,
    /// Madrid 皮肤按时间自动切换昼夜。
    #[serde(default)]
    pub madrid_night: bool,
    /// Madrid 皮肤的首页内置壁纸：0 无、1 山脊、2 轨道、3 点阵（2026-12-28）。
    #[serde(default)]
    pub madrid_wallpaper: u8,
    /// 自定义强调色 `[r, g, b]`；没有就用主题自带的。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<[u8; 3]>,
    /// 自定义背景色 `[r, g, b]`；没有就用主题自带的。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<[u8; 3]>,
    /// 磁贴底色 `[r, g, b]`；没有就用主题自带的（2026-11-28）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tile_tint: Option<[u8; 3]>,
    /// 壁纸压暗与模糊的程度，0..1。
    #[serde(default)]
    pub wallpaper_dim: f32,
    /// 壁纸缩放，1.0 起（2026-11-28）。
    #[serde(default)]
    pub wallpaper_zoom: f32,
    #[serde(default)]
    pub wallpaper_pan_x: f32,
    #[serde(default)]
    pub wallpaper_pan_y: f32,
    /// 前景有多实，0..1；老设置文件里没有这一栏，按默认的 0.8 算
    /// （2026-11-28）。
    #[serde(default = "foreground_default")]
    pub foreground: f32,
    /// 壁纸文件夹；空着就用默认那个（2026-11-28）。
    #[serde(default)]
    pub wallpaper_dir: String,
    /// 选的是文件夹里的哪一张（2026-11-28）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wallpaper_file: Option<String>,
    /// The brightness slider's place, from 0 at its left end to 1.
    pub brightness: f32,
    /// How long the screen stays on with nothing touched, in seconds; 0
    /// keeps it on.
    pub screen_off: u64,
    /// The time zone, by its name in the tz database.
    pub time_zone: String,
    /// The clock keeps the time zone the installed system is set to.
    pub follow_system_time_zone: bool,
    /// The time zone the installed system was last set to, by its name in
    /// the tz database, kept for a start that cannot read it yet.
    pub system_time_zone: Option<String>,
    pub vibrate: bool,
    /// The vibration slider's place, from 0 at its left end to 1.
    pub vibration: f32,
    /// A computer connected over USB is offered internal storage.
    pub file_transfer: bool,
    /// How fast the phone is let to charge, by name: plain, fast or fastest.
    pub charge_mode: String,
    /// Whether the charge is stepped down when the battery gets too warm, and
    /// how warm is too warm in whole degrees Celsius.
    pub thermal_guard: bool,
    pub thermal_limit: u8,
    pub install: Install,
    pub backup: Backup,
    pub logs: Logs,
    /// 录屏时显示触控白点（2026-12-28）。
    #[serde(default)]
    pub record_touch: bool,
    /// 自己建的首页分组；空着就是不分栏，全部落在「其他」。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub home_sections: Vec<HomeSection>,
    /// 「其他」在首页折起来了，以及它的名字。
    /// 自己建的首页分组；空着就是不分栏，全部落在「其他」。2026-11-27。
    #[serde(default, skip_serializing_if = "is_false")]
    pub home_rest_collapsed: bool,
    /// 记住分组的展开状态。默认关：每次起来全折起，老文件里没有这一项也按关算
    /// （同步自 Ff428，2026-11-28）。
    #[serde(default)]
    pub home_open: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub home_rest_name: String,
    /// 「其他」摆在分组之间的哪个位置；没有就是末尾。2026-11-27。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home_rest_at: Option<usize>,
    /// 首页顶上那个大字；空着就是 Skyward。2026-11-27。
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub home_title: String,
    /// 首页条目的自定义名字，按 `Entry::id()` 写；没有的用页面自带的名字。
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub entry_names: std::collections::BTreeMap<String, String>,
    /// 单独放在首页最上面的条目。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub home_top: Vec<String>,
    /// 「其他」那一栏的顺序，按 `Entry::id()` 写。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub home_rest: Vec<String>,
    /// 旧版的平铺顺序：只读，读到就搬进 `home_rest`。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub home_order: Vec<String>,
    /// Madrid 首页工具格的条目 id（最多 8 条，按摆放顺序；2026-12-28）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub madrid_tools: Vec<String>,
    /// Madrid 首页三张行动卡的条目 id（最多 3 条，按摆放顺序；2026-12-28）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub madrid_actions: Vec<String>,
    /// 旧版高级页的顺序与隐藏名单：只读，读到就丢掉（页面已去掉，2026-11-27）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub advanced_order: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub advanced_hidden: Vec<String>,
    /// 手动指定的 IPv4：有它就不问 DHCP（2026-11-29 加回来）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wlan_static: Option<StaticV4>,
}

fn foreground_default() -> f32 {
    0.8
}

/// 设置文件里的一栏：名字与条目 id。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HomeSection {
    pub name: String,
    pub entries: Vec<String>,
    /// 栏目图标，按 `Icon::id()` 写；空的按 Layels 处理。
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub icon: String,
    /// 图标颜色 `[r, g, b]`；没有就用主题自带的。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_color: Option<[u8; 3]>,
    /// 在首页折起来了。
    #[serde(default)]
    pub collapsed: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}


/// The install page's options.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Install {
    /// A zip's install script runs only if the zip was signed with one of
    /// the phone's update keys.
    pub check_signature: bool,
    /// Skyward goes back into the recovery partitions an install writes
    /// over.
    pub keep_recovery: bool,
    /// 装东西前至少要有的电量，百分比（2026-12-12）。
    pub min_battery: u8,
}

/// What a backup takes and where it goes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Backup {
    /// The parts it takes: boot, system, data and modem.
    pub parts: Vec<String>,
    /// Where it goes: storage, or usb_drive.
    pub to: String,
    pub compress: bool,
    pub verify: bool,
}

/// Which logs are exported, and where.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Logs {
    /// The logs: recovery and kernel.
    pub kinds: Vec<String>,
    /// Where they go: temporary, or storage.
    pub to: String,
}

impl Default for Settings {
    /// The settings a recovery starts with.
    fn default() -> Self {
        Settings::of(&State::default())
    }
}

impl Default for Install {
    fn default() -> Self {
        Settings::default().install
    }
}

impl Default for Backup {
    fn default() -> Self {
        Settings::default().backup
    }
}

impl Default for Logs {
    fn default() -> Self {
        Settings::default().logs
    }
}

impl Settings {
    /// The settings `state` holds.
    pub fn of(state: &State) -> Settings {
        Settings {
            language: state.language_chosen.then(|| state.lang.tag().to_string()),
            spoken: Some(state.lang.tag().to_string()),
            // `dark` 是主题的影子：写文件时按主题号归一化，避免手工构造的
            // 状态里两份不一致，来回一圈就变了（2026-11-28）。
            dark: state.theme == 1 || state.theme == 3,
            theme: Some(state.theme),
            skin: state.skin.name().to_string(),
            madrid_theme: state.madrid_theme.name().to_string(),
            madrid_accent: state.madrid_accent.name().to_string(),
            madrid_night: state.madrid_night,
            madrid_wallpaper: state.madrid_wallpaper,
            accent: state.accent.map(|(r, g, b)| [r, g, b]),
            background: state.background.map(|(r, g, b)| [r, g, b]),
            tile_tint: state.tile_tint.map(|(r, g, b)| [r, g, b]),
            wallpaper_dim: state.wallpaper_dim,
            wallpaper_zoom: state.wallpaper_zoom,
            wallpaper_pan_x: state.wallpaper_pan_x,
            wallpaper_pan_y: state.wallpaper_pan_y,
            foreground: state.foreground,
            wallpaper_dir: state.wallpaper_dir.clone(),
            wallpaper_file: state.wallpaper_file.clone(),
            wlan_static: state.static_on.then(|| state.static_ip.clone()),
            brightness: state.brightness,
            screen_off: SCREEN_OFF[state.screen_off].map_or(0, |ms| ms / 1000),
            time_zone: TIME_ZONES[state.time_zone].tz.to_string(),
            follow_system_time_zone: state.follow_system_zone,
            system_time_zone: state.system_zone.as_ref().map(|zone| zone.name.clone()),
            vibrate: state.vibrate,
            vibration: state.vibration,
            file_transfer: state.file_transfer,
            charge_mode: state.charge_mode.name().to_string(),
            thermal_guard: state.thermal_guard,
            thermal_limit: state.thermal_limit,
            install: Install { check_signature: state.check_signature, keep_recovery: state.keep_recovery, min_battery: state.min_battery },
            backup: Backup {
                parts: names(&state.backup, &PARTS),
                to: match state.backup_to {
                    Place::Storage => STORAGE,
                    Place::UsbDrive => USB_DRIVE,
                }
                .to_string(),
                compress: state.compress,
                verify: state.verify,
            },
            logs: Logs { kinds: names(&state.logs, &LOGS), to: LOG_PLACES[state.logs_to].to_string() },
            record_touch: state.record.show_touch,
            home_sections: state
                .home_sections
                .iter()
                .map(|section| HomeSection {
                    name: section.name.clone(),
                    entries: section.entries.iter().map(|entry| entry.id().to_string()).collect(),
                    icon: section.icon.id().to_string(),
                    icon_color: section.icon_color.map(|(r, g, b)| [r, g, b]),
                    collapsed: section.collapsed,
                })
                .collect(),
            home_title: state.home_title.clone(),
            entry_names: state.entry_names.clone(),
            home_rest_at: state.home_rest_at.filter(|at| *at < state.home_sections.len()),
            home_rest_collapsed: state.home_rest_collapsed,
            home_open: state.home_keep_open,
            home_rest_name: state.home_rest_name.clone(),
            home_top: state.home_top.iter().map(|entry| entry.id().to_string()).collect(),
            home_rest: if state.home_sections.is_empty() && state.home_top.is_empty() && crate::app::rest_is_default(&state.home_rest) {
                Vec::new()
            } else {
                state.home_rest.iter().map(|entry| entry.id().to_string()).collect()
            },
            home_order: Vec::new(),
            madrid_tools: state.madrid_tools.iter().map(|entry| entry.id().to_string()).collect(),
            madrid_actions: state.madrid_actions.iter().map(|entry| entry.id().to_string()).collect(),
            advanced_order: Vec::new(),
            advanced_hidden: Vec::new(),
        }
    }

    /// Read settings as [`Settings::text`] writes them.
    pub fn read(text: &str) -> Result<Settings> {
        serde_json::from_str(text).context("read the settings")
    }

    /// The settings as their file holds them.
    pub fn text(&self) -> String {
        serde_json::to_string_pretty(self).expect("settings always make JSON") + "\n"
    }

    /// The language chosen on the language page.
    pub fn chosen(&self) -> Option<Lang> {
        self.language.as_deref().and_then(|tag| Lang::for_locale(tag).ok())
    }

    /// The language the pages last spoke.
    pub fn spoken(&self) -> Option<Lang> {
        self.spoken.as_deref().and_then(|tag| Lang::for_locale(tag).ok())
    }

    /// Put the settings into `state`, each that is one the pages can show:
    /// a slider's place between its ends, a time, a time zone, a part or a
    /// place they offer. Any other stays as it is.
    pub fn apply(&self, state: &mut State) {
        if let Some(lang) = self.chosen() {
            state.lang = lang;
            state.language_chosen = true;
        }
        state.theme = self.theme.unwrap_or(if self.dark { 1 } else { 0 }).min(3);
        state.skin = crate::theme::Skin::from_name(&self.skin).unwrap_or_default();
        state.madrid_theme = crate::theme::MadridKind::from_name(&self.madrid_theme).unwrap_or_default();
        state.madrid_accent = crate::theme::MadridAccent::from_name(&self.madrid_accent).unwrap_or_default();
        state.madrid_night = self.madrid_night;
        state.madrid_wallpaper = self.madrid_wallpaper.min(3);
        state.accent = self.accent.map(|[r, g, b]| (r, g, b));
        state.background = self.background.map(|[r, g, b]| (r, g, b));
        state.tile_tint = self.tile_tint.map(|[r, g, b]| (r, g, b));
        if let Some(static_v4) = &self.wlan_static {
            state.static_on = true;
            state.static_ip = static_v4.clone();
        }
        if (0.0..=1.0).contains(&self.wallpaper_dim) {
            state.wallpaper_dim = self.wallpaper_dim;
        }
        if (1.0..=4.0).contains(&self.wallpaper_zoom) {
            state.wallpaper_zoom = self.wallpaper_zoom;
        }
        if (0.0..=1.0).contains(&self.wallpaper_pan_x) {
            state.wallpaper_pan_x = self.wallpaper_pan_x;
        }
        if (0.0..=1.0).contains(&self.wallpaper_pan_y) {
            state.wallpaper_pan_y = self.wallpaper_pan_y;
        }
        if (0.0..=1.0).contains(&self.foreground) {
            state.foreground = self.foreground;
        }
        // 老设置文件里没有这一栏：空着就保留默认的文件夹，别把主人
        // 手上的路径清掉（2026-11-28）。
        if !self.wallpaper_dir.trim().is_empty() {
            let saved = self.wallpaper_dir.trim();
            // 存下来的若是默认那几个写法之一、而这一台上那个位置又不存在
            // （典型是从 `/storage/emulated/0/Skyward` 存下来的，recovery 里
            // 压根没有 emulated 视图），就换回这台真能读的那个；主人自己
            // 敲的别的路径一律照原样留着（2026-11-29）。
            let known = WALLPAPER_DIRS.contains(&saved);
            state.wallpaper_dir = match known && !Path::new(saved).is_dir() {
                true => default_wallpaper_dir(),
                false => saved.to_string(),
            };
        }
        state.wallpaper_file = self.wallpaper_file.clone();
        state.dark = state.theme == 1 || state.theme == 3;
        if (0.0..=1.0).contains(&self.brightness) {
            state.brightness = self.brightness;
        }
        if let Some(at) = SCREEN_OFF.iter().position(|off| off.map_or(0, |ms| ms / 1000) == self.screen_off) {
            state.screen_off = at;
        }
        if let Some(at) = listed(&self.time_zone) {
            state.time_zone = at;
        }
        state.follow_system_zone = self.follow_system_time_zone;
        if let Some(name) = &self.system_time_zone
            && let Ok(zone) = SystemZone::named(name)
        {
            state.system_zone = Some(zone);
        }
        state.vibrate = self.vibrate;
        if (0.0..=1.0).contains(&self.vibration) {
            state.vibration = self.vibration;
        }
        state.file_transfer = self.file_transfer;
        if let Some(mode) = crate::app::ChargeMode::named(&self.charge_mode) {
            state.charge_mode = mode;
        }
        state.thermal_guard = self.thermal_guard;
        if (crate::app::THERMAL_LIMIT_LEAST..=crate::app::THERMAL_LIMIT_MOST).contains(&self.thermal_limit) {
            state.thermal_limit = self.thermal_limit;
        }
        state.check_signature = self.install.check_signature;
        state.keep_recovery = self.install.keep_recovery;
        // 电量门槛只认页上给的那几档，其余按默认 15%（2026-12-12）。
        state.min_battery = match self.install.min_battery {
            15 | 20 | 30 | 50 => self.install.min_battery,
            _ => 15,
        };
        state.backup = picked(&self.backup.parts, &PARTS);
        match self.backup.to.as_str() {
            STORAGE => state.backup_to = Place::Storage,
            USB_DRIVE => state.backup_to = Place::UsbDrive,
            _ => {}
        }
        state.compress = self.backup.compress;
        state.verify = self.backup.verify;
        state.logs = picked(&self.logs.kinds, &LOGS);
        // 老设置文件里只有 recovery 与 kernel 两项：新加的那两项在它里面
        // 一个都没有时按开着算，升上来不会平白少导出两份（2026-12-14）。
        if !self.logs.kinds.iter().any(|k| k == "system" || k == "last_start") {
            state.logs[2] = true;
            state.logs[3] = true;
        }
        if let Some(at) = LOG_PLACES.iter().position(|place| *place == self.logs.to) {
            state.logs_to = at;
        }
        // 首页分栏：文件里有就用它，没有就全落在「其他」；旧版的平铺顺序
        // 搬进「其他」。
        let mut sections: Vec<crate::app::Section> = self
            .home_sections
            .iter()
            .map(|section| crate::app::Section {
                name: section.name.clone(),
                entries: section.entries.iter().filter_map(|id| crate::app::Entry::from_id(id)).collect(),
                icon: crate::icons::Icon::from_id(&section.icon).unwrap_or(crate::icons::Icon::Layers),
                icon_color: section.icon_color.map(|[r, g, b]| (r, g, b)),
                collapsed: section.collapsed,
            })
            .collect();
        let flat = if self.home_rest.is_empty() { &self.home_order } else { &self.home_rest };
        let mut top: Vec<crate::app::Entry> = self.home_top.iter().filter_map(|id| crate::app::Entry::from_id(id)).collect();
        let mut rest: Vec<crate::app::Entry> = flat.iter().filter_map(|id| crate::app::Entry::from_id(id)).collect();
        if sections.is_empty() && top.is_empty() && rest.is_empty() {
            rest = crate::app::DEFAULT_ORDER.to_vec();
        }
        crate::app::normalize(&mut sections, &mut top, &mut rest);
        state.home_sections = sections;
        state.home_top = top;
        state.home_rest = rest;
        state.home_rest_collapsed = self.home_rest_collapsed;
        state.home_keep_open = self.home_open;
        state.home_rest_name = self.home_rest_name.clone();
        state.home_title = self.home_title.clone();
        state.entry_names = self.entry_names.clone();
        state.home_rest_at = self.home_rest_at.filter(|at| *at <= state.home_sections.len());
        // Madrid 首页布局（2026-12-28）：认不出的 id 丢掉、去重、限数；空着用出厂。
        let madrid = |ids: &[String], max: usize, factory: &[crate::app::Entry]| -> Vec<crate::app::Entry> {
            let mut out: Vec<crate::app::Entry> = Vec::new();
            for id in ids {
                if let Some(entry) = crate::app::Entry::from_id(id)
                    && !out.contains(&entry)
                    && out.len() < max
                {
                    out.push(entry);
                }
            }
            if out.is_empty() { factory.to_vec() } else { out }
        };
        state.madrid_tools = madrid(&self.madrid_tools, 8, &crate::app::MADRID_TOOLS);
        state.madrid_actions = madrid(&self.madrid_actions, 3, &crate::app::MADRID_ACTIONS);
        state.record.show_touch = self.record_touch;
    }
}

/// The names of those of `all` that are `ticked`.
fn names(ticked: &[bool], all: &[&str]) -> Vec<String> {
    all.iter().zip(ticked).filter(|&(_, &on)| on).map(|(name, _)| name.to_string()).collect()
}

/// Which of `all` the names `kept` tick.
fn picked<const N: usize>(kept: &[String], all: &[&str; N]) -> [bool; N] {
    all.map(|name| kept.iter().any(|k| k == name))
}

/// What the settings file held as the recovery started.
#[derive(Debug, Clone, PartialEq)]
pub enum Kept {
    Settings(Settings),
    /// No settings: no file, or one that does not read as settings.
    Nothing,
    /// Where the file is could not be read; it is left alone this time.
    Unreadable,
}

impl Kept {
    /// The settings the file held, if it held any.
    pub fn settings(&self) -> Option<&Settings> {
        match self {
            Kept::Settings(settings) => Some(settings),
            Kept::Nothing | Kept::Unreadable => None,
        }
    }
}

/// Keeps the settings file in step with the settings the pages show:
/// what changed goes into it once it has stood unchanged for [`WAIT_MS`].
#[derive(Debug, Clone, PartialEq)]
pub struct Keeper {
    /// What the file holds; none while that is not known, when the file is
    /// left alone.
    holds: Option<Option<Settings>>,
    /// The settings the pages showed when last looked at, and since when;
    /// with no time once writing them failed, until they change.
    standing: Option<(Settings, Option<u64>)>,
}

impl Keeper {
    pub fn new(kept: &Kept) -> Keeper {
        let holds = match kept {
            Kept::Settings(settings) => Some(Some(settings.clone())),
            Kept::Nothing => Some(None),
            Kept::Unreadable => None,
        };
        Keeper { holds, standing: None }
    }

    /// The settings to write at `now`, given those the pages `show`: none
    /// while they are what the file holds, or have stood unchanged for less
    /// than [`WAIT_MS`], or what the file holds is not known.
    pub fn due(&mut self, show: Settings, now: u64) -> Option<Settings> {
        let holds = self.holds.as_ref()?;
        if holds.as_ref() == Some(&show) {
            self.standing = None;
            return None;
        }
        match &self.standing {
            Some((stood, since)) if *stood == show => since.filter(|&since| now >= since + WAIT_MS).map(|_| show),
            _ => {
                self.standing = Some((show, Some(now)));
                None
            }
        }
    }

    /// `settings` are in the file now.
    pub fn written(&mut self, settings: Settings) {
        self.holds = Some(Some(settings));
        self.standing = None;
    }

    /// Writing the settings failed: they are written again once they change.
    pub fn failed(&mut self) {
        if let Some((_, since)) = &mut self.standing {
            *since = None;
        }
    }

    /// The place the file is kept may have been made afresh, as erasing all
    /// data makes it: the settings the pages show are written there again.
    pub fn remade(&mut self) {
        self.holds = Some(None);
        self.standing = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_go_round_through_their_file() {
        let state = State {
            lang: Lang::En,
            language_chosen: true,
            dark: true,
            brightness: 0.7,
            screen_off: 6,
            time_zone: 7,
            vibrate: false,
            vibration: 0.4,
            file_transfer: false,
            check_signature: true,
            keep_recovery: false,
            backup: [false, true, true, false],
            backup_to: Place::UsbDrive,
            compress: true,
            verify: false,
            logs: [false, true, true, false],
            logs_to: 1,
            ..State::default()
        };
        let kept = Settings::read(&Settings::of(&state).text()).unwrap();
        let mut back = State::default();
        kept.apply(&mut back);
        assert_eq!(Settings::of(&back), Settings::of(&state));
        assert_eq!((back.lang, back.screen_off, back.time_zone), (Lang::En, 6, 7));
    }

    #[test]
    fn each_value_is_kept_as_what_it_means() {
        let state = State { screen_off: 3, time_zone: 1, backup: [true, false, false, true], ..State::default() };
        let text = Settings::of(&state).text();
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(json["screen_off"], 120, "two minutes, in seconds");
        assert_eq!(json["time_zone"], "Asia/Hong_Kong");
        assert_eq!(json["backup"]["parts"], serde_json::json!(["boot", "modem"]));
        assert_eq!(json["logs"]["to"], "temporary");
        assert_eq!(json["spoken"], "zh-Hans");
        assert!(json.get("language").is_none(), "no language is chosen until one is");
        let never = Settings::of(&State { screen_off: SCREEN_OFF.len() - 1, ..State::default() });
        assert_eq!(never.screen_off, 0, "a screen that stays on");
    }

    #[test]
    fn what_a_file_leaves_out_is_what_a_recovery_starts_with() {
        let kept = Settings::read(r#"{ "dark": true, "backup": { "compress": true }, "colour": "blue" }"#).unwrap();
        let mut state = State::default();
        kept.apply(&mut state);
        assert!(state.dark && state.compress);
        // 首页「其他」默认就有内容（含高级页搬过来的那些），这里只比文件里
        // 真正写下的那几项。
        let back = Settings::of(&state);
        assert_eq!((back.dark, back.backup.compress), (true, true));
        assert!(back.home_sections.is_empty() && back.home_top.is_empty(), "分栏没动就不写");
        assert!(back.home_rest.is_empty(), "「其他」还是默认就不写");
        assert!(!state.language_chosen);
        assert!(Settings::read("dark = true").is_err(), "not JSON");
    }

    #[test]
    fn values_the_pages_cannot_show_leave_the_state_as_it_is() {
        let kept = Settings {
            language: Some("not a locale".into()),
            brightness: 17.5,
            vibration: f32::NAN,
            screen_off: 7,
            time_zone: "Mars/Olympus".into(),
            backup: Backup { parts: vec!["boot".into(), "photos".into()], to: "cloud".into(), ..Backup::default() },
            logs: Logs { kinds: vec!["kernel".into()], to: "printer".into() },
            ..Settings::default()
        };
        let mut state = State::default();
        kept.apply(&mut state);
        let start = State::default();
        assert_eq!((state.brightness, state.vibration), (start.brightness, start.vibration));
        assert_eq!((state.screen_off, state.time_zone, state.backup_to, state.logs_to), (start.screen_off, start.time_zone, start.backup_to, start.logs_to));
        assert!(!state.language_chosen);
        assert_eq!(state.backup, [true, false, false, false], "a part this version has not is left out");
        assert_eq!(state.logs, [false, true, false, false]);
    }

    #[test]
    fn changed_settings_are_written_once_they_have_stood_for_a_moment() {
        let mut keeper = Keeper::new(&Kept::Settings(Settings::default()));
        assert_eq!(keeper.due(Settings::default(), 0), None, "what the file holds is not written again");
        let dark = Settings { dark: true, ..Settings::default() };
        assert_eq!(keeper.due(dark.clone(), 1_000), None);
        let dim = Settings { brightness: 0.5, ..dark.clone() };
        assert_eq!(keeper.due(dim.clone(), 2_500), None, "a change waits again");
        assert_eq!(keeper.due(dim.clone(), 4_000), None);
        assert_eq!(keeper.due(dim.clone(), 4_500), Some(dim.clone()), "having stood for the wait since the last change");
        keeper.written(dim.clone());
        assert_eq!(keeper.due(dim.clone(), 9_000), None, "and once");
        assert_eq!(keeper.due(Settings::default(), 9_000), None, "going back starts another wait");
        assert_eq!(keeper.due(Settings::default(), 11_000), Some(Settings::default()));
    }

    #[test]
    fn settings_that_failed_to_be_written_wait_for_the_next_change() {
        let mut keeper = Keeper::new(&Kept::Nothing);
        let dark = Settings { dark: true, ..Settings::default() };
        keeper.due(dark.clone(), 0);
        assert_eq!(keeper.due(dark.clone(), 2_000), Some(dark.clone()), "an empty file takes what the pages show");
        keeper.failed();
        assert_eq!(keeper.due(dark.clone(), 60_000), None, "not tried at every look");
        let light = Settings::default();
        keeper.due(light.clone(), 61_000);
        assert_eq!(keeper.due(light.clone(), 63_000), Some(light));
    }

    #[test]
    fn a_file_that_could_not_be_read_is_left_alone_until_its_place_is_made_afresh() {
        let mut keeper = Keeper::new(&Kept::Unreadable);
        let dark = Settings { dark: true, ..Settings::default() };
        keeper.due(dark.clone(), 0);
        assert_eq!(keeper.due(dark.clone(), 10_000), None);
        keeper.remade();
        keeper.due(dark.clone(), 10_000);
        assert_eq!(keeper.due(dark.clone(), 12_000), Some(dark.clone()));
        keeper.written(dark.clone());
        keeper.remade();
        keeper.due(dark.clone(), 20_000);
        assert_eq!(keeper.due(dark.clone(), 22_000), Some(dark), "erasing takes the file with it, so it is written again");
    }
}
