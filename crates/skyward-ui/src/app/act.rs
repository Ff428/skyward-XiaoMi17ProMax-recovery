//! What a control does once it is tapped, typed on or swiped.

use super::*;

/// 英文键盘两次 Shift 相隔不超过这么久，算双击：锁住大写。
const SHIFT_LOCK_MS: u64 = 400;

impl App {
    /// 皮肤或配色改了以后，把 `dark` 的身影子跟当前画面对齐（`Settings::of`
    /// 写的 `dark` 仍按经典主题号算，这里只让页面缓存之类读到的值与实际一致）。
    fn sync_dark(&mut self) {
        self.state.dark = match self.state.skin {
            crate::theme::Skin::Madrid => self.madrid_kind_now().dark(),
            crate::theme::Skin::Classic => matches!(self.state.theme, 1 | 3),
        };
    }

    /// Carry out a tapped control.
    pub(super) fn act(&mut self, action: Action, now: u64) -> Vec<Effect> {
        let l = self.state.lang;
        match action {
            Action::Open(s) => {
                // 文件管理进去默认落在 sdcard，不再是根目录（2026-12-12
                // 用户定的）。只在从别处第一次推开这一页时换：借 Screen::Files
                // 的栈，退回它自己的上一页不再触发（见下面 arrive_at）。
                let into_sdcard = s == Screen::Files && !matches!(self.screen(), Screen::Files | Screen::Search);
                if into_sdcard {
                    self.state.files = Folder::new(super::SDCARD);
                }
                // The served folder is chosen once: opening the page it is
                // served on ends the choosing, however it was got to.
                if s == Screen::Serve {
                    self.state.picking = false;
                }
                if s == Screen::Search && self.screen() == Screen::Home {
                    // The bar moves up from where it stands unfolded: a
                    // page easing there for the keys gets there at once.
                    if let Some((rest, _)) = self.seek.take() {
                        self.top_mut().1 = rest;
                    }
                    // 首页搜索条飘上来是来打字的：键盘跟着一起上来（2026-11-30）。
                    self.state.keys_up = true;
                    self.start_morph(true, now);
                    self.push(s);
                } else {
                    self.open(s);
                }
                if s == Screen::StoppedApps {
                    // 这一页的内容就是 pm-state 里那几个，进页先读一次。
                    let mut fx = self.arrive_at(s);
                    fx.push(Effect::ReadAppStates);
                    return fx;
                }
                if into_sdcard {
                    // 文件管理进来落在 sdcard：先把那个目录读出来。
                    let mut fx = self.arrive_at(s);
                    fx.push(Effect::ReadDir(super::SDCARD.to_string()));
                    return fx;
                }
                return self.arrive_at(s);
            }
            // 录屏：没在录就开始，在录就停；还没解密时先说清楚。
            // 设置页的「导出日志」：把 recovery / kernel / logcat 三份现场
            // 打成一个 zip，内部存储没打开就落到临时目录（2026-12-12）。
            Action::ExportLive => {
                let storage = self.state.place_open(Place::Storage);
                return vec![Effect::ExportLiveLogs { storage }];
            }
            // 文件管理：新建文件夹、新建文本文件（2026-12-12）。
            Action::NewFolder => {
                self.state.naming = Naming::Folder;
                self.state.folder_name = self.state.lang.pick(["新建文件夹", "新增資料夾", "New folder"]).to_string();
                self.state.pinyin.on = true;
                self.clear_pinyin();
                self.state.layer = Layer::Shifted;
                self.open(Screen::Rename);
            }
            Action::NewTextFile => {
                let into = self.state.files.path.clone();
                let name = self.state.lang.pick(["新建文本.txt", "新增文字.txt", "New text.txt"]).to_string();
                return vec![Effect::NewTextFile { into, name }];
            }
            // 名字页的「完成」：按这一次给谁起名分开做（2026-12-12）。
            Action::NameDone => {
                let name = match self.state.naming {
                    Naming::Folder => self.state.folder_name.trim().to_string(),
                    Naming::Note => self.state.backup_note.trim().to_string(),
                    _ => self.state.new_name.trim().to_string(),
                };
                // 注释可以留空（留空就是没有注释），也不受文件名那些限制。
                if self.state.naming == Naming::Note {
                    self.state.backup_note = name;
                    return self.back(now);
                }
                if name.is_empty() {
                    self.say(self.state.lang.pick(["请输入名称", "請輸入名稱", "Enter a name"]), now);
                    return Vec::new();
                }
                if name.contains('/') || name == "." || name == ".." {
                    self.say(self.state.lang.pick(["名称不能包含\"/\"", "名稱不能包含「/」", "A name can't hold “/”"]), now);
                    return Vec::new();
                }
                match self.state.naming {
                    Naming::Folder => {
                        let into = self.state.files.path.clone();
                        let mut fx = self.back(now);
                        fx.push(Effect::MakeFolder { into, name });
                        return fx;
                    }
                    Naming::Backup => {
                        self.state.backup_name = name;
                        return self.back(now);
                    }
                    Naming::Note => unreachable!("a note is stored before the checks"),
                    Naming::Entry => {}
                }
            }
            // 备份名字改回自动：按开备份的时间起。
            Action::NameAuto => {
                self.state.backup_name.clear();
                self.refresh();
            }
            // 备份注释清空。
            Action::NoteAuto => {
                self.state.backup_note.clear();
                self.refresh();
            }
            // 备份页：给这一次备份写一句注释，可以留空（0.6.1）。
            Action::NoteBackup => {
                self.state.naming = Naming::Note;
                self.state.new_name = self.state.backup_note.clone();
                self.state.pinyin.on = true;
                self.state.pinyin.composing.clear();
                self.state.layer = Layer::Shifted;
                self.open(Screen::Rename);
            }
            // 擦除页：恢复出厂设置保留什么，或只擦内部存储时留不留备份。
            Action::WipeKeep(keep) => {
                self.state.wipe_keep = keep;
                self.refresh();
            }
            // 备份页：给这一次备份起名字，空着就按开始的时间。
            Action::NameBackup => {
                self.state.naming = Naming::Backup;
                self.state.new_name = self.state.backup_name.clone();
                self.state.pinyin.on = false;
                self.state.pinyin.composing.clear();
                self.state.layer = Layer::Letters;
                self.open(Screen::Rename);
            }
            // 电量门槛往上跳一档，转回 15。
            Action::BatteryFloor => {                self.state.min_battery = match self.state.min_battery {
                    15 => 20,
                    20 => 30,
                    30 => 50,
                    _ => 15,
                };
                self.refresh();
            }
            // 锁屏降级：图案解不开（或本来就是混合密码）时改用密码输入。
            Action::LockFallback => {
                if let Data::Locked { user, keys, checking } = self.state.data.clone() {
                    if keys != Keys::Letters {
                        self.state.data = Data::Locked { user, keys: Keys::Letters, checking };
                        if self.state.show_password {
                            // 已经选过「显示密码」就不用再问。
                        }
                        self.say(self.state.lang.pick(["改用密码输入", "改用密碼輸入", "Type the password instead"]), now);
                    }
                }
            }
            // 认不出是什么的镜像：挑中的那个分区写进去。
            Action::AskWriteRawPartition => {
                self.state.raw_image = Some(self.entry_path());
                self.state.confirm = 0.0;
                self.open(Screen::PickPartition);
                return vec![Effect::ReadPartitions];
            }
            Action::PickRawPartition(i) => {
                let Some(path) = self.state.raw_image.clone() else { return Vec::new() };
                let Some(Ok(list)) = &self.state.partitions else {
                    self.say(self.state.lang.pick(["还没有读到分区表", "還沒讀到分割表", "The partition table isn't read yet"]), now);
                    return Vec::new();
                };
                let Some((name, _)) = list.get(i) else { return Vec::new() };
                let partition = name.clone();
                let mut fx = self.back(now);
                fx.push(Effect::WriteRawImage { path, partition });
                return fx;
            }
            Action::Record => return self.record_toggle(now),
            Action::RecordSetting(which) => return self.record_cycle(which, now),
            Action::RecordTouch => return self.record_touch_toggle(),
            Action::OpenData => return self.open_data(),
            // The order the file manager shows entries in: the key cycles, the
            // side turns, and the folders stay on top or mix in.
            Action::CycleSort => {
                self.state.sort = match self.state.sort {
                    SortKey::Name => SortKey::Size,
                    SortKey::Size => SortKey::Modified,
                    SortKey::Modified => SortKey::Type,
                    SortKey::Type => SortKey::Name,
                };
                self.resort_files();
                return vec![Effect::KeepSort(self.state.sort, self.state.sort_desc, self.state.folders_first)];
            }
            Action::ToggleSortOrder => {
                self.state.sort_desc = !self.state.sort_desc;
                self.resort_files();
                return vec![Effect::KeepSort(self.state.sort, self.state.sort_desc, self.state.folders_first)];
            }
            // 文件管理那四枚圆钮里的一枚：排序收进面板，面板里点哪一项就按它排
            // （2026-11-24）。
            Action::SortPanel(on) => {
                self.state.sort_panel = on;
                self.refresh();
            }
            Action::SortTo(key) => {
                self.state.sort = key;
                self.state.sort_panel = false;
                self.resort_files();
                return vec![Effect::KeepSort(self.state.sort, self.state.sort_desc, self.state.folders_first)];
            }
            Action::SortDesc(desc) => {
                self.state.sort_desc = desc;
                self.state.sort_panel = false;
                self.resort_files();
                return vec![Effect::KeepSort(self.state.sort, self.state.sort_desc, self.state.folders_first)];
            }
            Action::ToggleFoldersFirst => {
                self.state.folders_first = !self.state.folders_first;
                self.resort_files();
                return vec![Effect::KeepSort(self.state.sort, self.state.sort_desc, self.state.folders_first)];
            }
            // A row turns the check the page shows; the swipe below writes both.
            Action::Avb(which) => {
                let (mut verity, mut verification) = match (self.state.avb_pending, &self.state.avb) {
                    (Some(pending), _) => pending,
                    (None, Some(Ok(now))) => *now,
                    _ => (true, true),
                };
                if which {
                    verification = !verification;
                } else {
                    verity = !verity;
                }
                self.state.avb_pending = Some((verity, verification));
                self.refresh();
            }
            Action::VbmetaDump => return vec![Effect::VbmetaDump],
            Action::VbmetaPick(k) => {
                self.state.vbmeta_choice = Some(k);
                self.state.vbmeta_note = None;
                self.refresh();
            }
            Action::FetchStart => {
                let url = self.state.fetch_url.trim().to_string();
                if url.is_empty() {
                    self.say(self.state.lang.pick(["请先输入网址", "請先輸入網址", "Type an address first"]), now);
                } else if self.fetching() {
                    self.say(self.state.lang.pick(["已有下载在进行", "已有下載在進行", "A download is under way"]), now);
                } else {
                    self.state.fetch = Fetch::Running { done: 0, total: None };
                    return vec![Effect::Fetch(url)];
                }
            }
            Action::FetchStop => {
                if self.fetching() {
                    return vec![Effect::StopFetch];
                }
            }
            // An address too long to type can be put in a file from a computer
            // and taken from there with one tap.
            Action::FetchFromFile => {
                let at = "/sdcard/Download/link.txt";
                match std::fs::read_to_string(at) {
                    Ok(text) => {
                        let url = text.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or("").to_string();
                        let said = match url.is_empty() {
                            true => self.state.lang.pick(["文件里没有链接", "檔案裡沒有連結", "The file holds no link"]).to_string(),
                            false => {
                                self.state.fetch_url = url;
                                tr!(self.state.lang, "已从文件读入链接", "已從檔案讀入連結", "The link was taken from the file").to_string()
                            }
                        };
                        self.say(&said, now);
                    }
                    Err(e) => {
                        let said = format!("{at}: {e}");
                        self.say(&said, now);
                    }
                }
                self.dirty = true;
            }
            // The folder served is the file manager's own: the switch serves
            // it or stops serving it, and changing it opens the file manager,
            // which the page returns to.
            Action::ServeToggle => {
                let on = !matches!(self.state.serving, Serving::Running { .. });
                return vec![Effect::Serve(on)];
            }
            Action::ServePick => {
                self.state.picking = true;
                return self.act(Action::Open(Screen::Files), now);
            }
            // The folder shown is the one that will be served: the bar at the
            // foot of the file manager takes it.
            Action::ServeUseHere => {
                self.state.picking = false;
                let mut fx = self.act(Action::Open(Screen::Serve), now);
                fx.insert(0, Effect::Serve(true));
                return fx;
            }
            Action::Skip => {
                self.leave(true);
                if self.stack.len() > 1 {
                    self.stack.pop();
                } else {
                    *self.top_mut() = (Screen::Home, 0.0, Focus::Unset);
                }
                self.settle_page();
                self.refresh();
            }
            // The card asking to delete is what the page shows: back puts it
            // away before it leaves the page.
            // 排序那一屏不是另一页：返回先把它收起来（2026-11-24）。
            Action::Back if self.state.sort_panel => {
                self.state.sort_panel = false;
                self.refresh();
                return Vec::new();
            }
            Action::Back if self.state.asking_delete || self.state.asking_many.is_some() => {
                self.state.asking_delete = false;
                self.state.asking_many = None;
                self.state.confirm = 0.0;
                self.refresh();
            }
            Action::Back | Action::CloseSearch => return self.back(now),
            Action::Theme(id) => {
                // 四套主题：亮、暗、柔光、暗光；点主题就是「用这一套配色」，
                // 自定义的主色与背景色一起清掉（2026-11-28）。
                if self.state.theme != id || self.state.accent.is_some() || self.state.background.is_some() {
                    self.state.theme = id;
                    self.state.dark = id == 1 || id == 3;
                    self.state.accent = None;
                    self.state.background = None;
                    self.refresh();
                }
            }
            // 界面风格：经典 / Madrid（2026-12-28）。
            Action::Skin(skin) => {
                if self.state.skin != skin {
                    self.state.skin = skin;
                    self.sync_dark();
                    self.refresh();
                }
            }
            // Madrid 皮肤选一套底色：强调色回到该配色自带的（与 madrid 的
            // 主题页一致：重新选配色会恢复它自带的强调色）。
            Action::MadridKind(kind) => {
                if self.state.madrid_theme != kind || self.state.madrid_accent != crate::theme::MadridAccent::Theme {
                    self.state.madrid_theme = kind;
                    self.state.madrid_accent = crate::theme::MadridAccent::Theme;
                    self.sync_dark();
                    self.refresh();
                }
            }
            // 快捷面板「切换主题」：在经典主题与当前（Madrid）主题之间换（2026-12-28）。
            Action::ToggleTheme => {
                self.state.skin = match self.state.skin {
                    crate::theme::Skin::Classic => crate::theme::Skin::Madrid,
                    crate::theme::Skin::Madrid => crate::theme::Skin::Classic,
                };
                self.sync_dark();
                self.refresh();
            }
            Action::MadridAccent(accent) => {
                if self.state.madrid_accent != accent {
                    self.state.madrid_accent = accent;
                    self.refresh();
                }
            }
            // Madrid 皮肤的内置壁纸（2026-12-28）。
            Action::MadridWallpaper(which) => {
                let which = which.min(3);
                if self.state.madrid_wallpaper != which {
                    self.state.madrid_wallpaper = which;
                    self.refresh();
                }
            }
            // Madrid 皮肤的自动夜间：开/关都按当前时间立刻重算一次。
            Action::Toggle(Switch::MadridNight) => {
                self.state.madrid_night = !self.state.madrid_night;
                self.sync_dark();
                self.refresh();
            }
            // 主题颜色页那几组「用主题自带的」：清掉主人起的颜色（2026-11-28）。
            Action::AccentReset => {
                self.state.accent = None;
                self.refresh();
            }
            Action::BackgroundReset => {
                self.state.background = None;
                self.refresh();
            }
            Action::TileReset => {
                self.state.tile_tint = None;
                self.refresh();
            }
            // 展开/收起一组颜色卡：3 是壁纸那一组（2026-11-28）。
            Action::FoldPalette(at) => {
                if let Some(open) = self.state.palette_open.get_mut(at) {
                    *open = !*open;
                }
                self.refresh();
            }
            // 给栏目图标挑一个预设色，或用主题自带的（2026-11-28）。
            Action::HomePickIconColor(color) => {
                self.state.section_icon_color = color;
                self.refresh();
            }
            Action::WallpaperPick => {
                self.open(Screen::WallpaperBrowse);
            }
            Action::EditWallpaperDir => {
                self.state.wallpaper_dir_edit = self.state.wallpaper_dir.clone();
                self.state.pinyin.on = false;
                self.clear_pinyin();
                self.state.layer = Layer::Letters;
                self.open(Screen::WallpaperFolder);
            }
            Action::WallpaperDirDone => {
                let path = self.state.wallpaper_dir_edit.trim().to_string();
                if !path.is_empty() && path != self.state.wallpaper_dir {
                    self.state.wallpaper_dir = path;
                }
                let mut fx = self.back(now);
                fx.push(Effect::ListWallpapers);
                return fx;
            }
            Action::WallpaperFile(at) => {
                let name = self.state.wallpaper_dir_files.get(at).cloned();
                if let Some(name) = name {
                    // 列表里存的是完整路径（列目录时就是它）；万一只存了文件名，
                    // 才接上文件夹。
                    let dir = self.state.wallpaper_dir.trim_end_matches('/').to_string();
                    let path = if name.starts_with('/') { name } else { format!("{dir}/{name}") };
                    self.state.wallpaper_file = Some(path);
                    self.refresh();
                    let mut fx = self.back(now);
                    fx.push(Effect::ReadWallpaper);
                    return fx;
                }
            }
            Action::WallpaperClear => {
                self.state.wallpaper_file = None;
                self.state.wallpaper_paper = None;
                self.state.wallpaper_original = None;
                self.state.wallpaper_thumbs.clear();
                self.refresh();
                // 解锁页那一份不写在设置里：光清状态，下次开机那张老图还在
                // （2026-11-29 主人：去掉壁纸失效）。让平台层把副本也删掉。
                return vec![Effect::ClearWallpaper];
            }
            // The switch moves at once; the runtime then tells how the WLAN
            // came up, or went off.
            Action::Toggle(Switch::Wlan) => {
                let w = self.state.wlan.as_mut().expect("the WLAN switch shows on a phone whose WLAN is brought up");
                let on = matches!(w.power, Power::Off | Power::Failed(_));
                *w = Wlan { power: if on { Power::Starting } else { Power::Off }, ..Wlan::default() };
                self.refresh();
                return vec![Effect::Wlan(on)];
            }
            // The zone the system's gave the clock stays as the one chosen,
            // where it is one the pages list.
            Action::Toggle(Switch::SystemTimeZone) => {
                if self.state.follow_system_zone
                    && let Some(at) = self.state.zone_listed()
                {
                    self.state.time_zone = at;
                }
                self.state.follow_system_zone = !self.state.follow_system_zone;
                self.refresh();
            }
            // 首页分组展开：一下全摊开 / 一下全折起。单独点某一栏只改那一栏，
            // 两者都记进设置，重进 REC 还是那个样子（2026-11-28 用户要的）。
            // 它不是「一下全摊开」：开着 = 记住这一栏那一栏的展开状态，下次起来
            // 照旧；关掉 = 每次起来全折起（2026-11-28 用户纠正的）。
            Action::Toggle(Switch::HomeOpen) => {
                self.state.home_keep_open = !self.state.home_keep_open;
                self.refresh();
            }
            Action::Toggle(switch) => {
                // Keeping the screen lock is a risk taken on, and it is said
                // every time it is turned on, not once: the switch stays off
                // until the slider is taken across. A second tap while the
                // risk is shown puts it away again.
                if switch == Switch::Remember {
                    if self.state.asking_remember {
                        self.state.asking_remember = false;
                        self.refresh();
                        return Vec::new();
                    }
                    if !self.state.remember {
                        self.state.asking_remember = true;
                        self.refresh();
                        return Vec::new();
                    }
                    self.state.remember = false;
                    self.refresh();
                    return vec![Effect::Remember(false)];
                }
                // A charge step is chosen, not switched: tapping the one that
                // is already chosen does nothing. The programs that settle how
                // fast a charge may run are started as the recovery comes up,
                // so the page says the step reaches the phone at the next
                // start.
                if let Switch::ChargeStep(mode) = switch {
                    if self.state.charge_mode == mode {
                        return Vec::new();
                    }
                    self.state.charge_mode = mode;
                    self.refresh();
                    return vec![Effect::ChargeStep(mode)];
                }
                // The guard is not offered on the plain step, and does nothing
                // there: nothing a charge draws at that step can warm the
                // battery enough to be worth watching.
                if switch == Switch::ThermalGuard && !self.state.charge_mode.guarded() {
                    return Vec::new();
                }
                let on = match switch {
                    Switch::Vibrate => &mut self.state.vibrate,
                    Switch::FileTransfer => &mut self.state.file_transfer,
                    Switch::Compress => &mut self.state.compress,
                    Switch::Verify => &mut self.state.verify,
                    Switch::Signature => &mut self.state.check_signature,
                    Switch::KeepRecovery => &mut self.state.keep_recovery,
                    Switch::ShowPassword => &mut self.state.show_password,
                    Switch::Remember => &mut self.state.remember,
                    Switch::WlanAuto => &mut self.state.wlan_auto,
                    Switch::WlanKeep => &mut self.state.wlan_keep,
                    Switch::ThermalGuard => &mut self.state.thermal_guard,
                    Switch::KeepSystems => &mut self.state.keep_systems,
                    Switch::KeepBackups => &mut self.state.keep_backups,
                    Switch::Wlan => unreachable!("the WLAN switch is turned above"),
                    Switch::ChargeStep(_) => unreachable!("a charge step is chosen above"),
                    Switch::SystemTimeZone => unreachable!("the switch is turned above"),
                    Switch::HomeOpen => unreachable!("the sections are opened or folded above"),
                    Switch::MadridNight => unreachable!("the Madrid night switch is turned above"),
                };
                *on = !*on;
                let now_on = *on;
                self.refresh();
                if switch == Switch::FileTransfer {
                    return vec![Effect::FileTransfer(now_on)];
                }
                if switch == Switch::Remember {
                    return vec![Effect::Remember(now_on)];
                }
                if switch == Switch::WlanAuto {
                    return vec![Effect::WlanAuto(now_on)];
                }
                if switch == Switch::WlanKeep {
                    return vec![Effect::WlanKeep(now_on)];
                }
            }
            Action::MountToggle(i) => {
                if self.state.mount_failure.take().is_some() {
                    self.refresh();
                }
                let row = &self.state.mounts.as_ref().expect("a partition toggled is one the page lists")[i];
                let base = row.base.clone();
                return vec![if row.mounted { Effect::Unmount(base) } else { Effect::Mount(base) }];
            }
            Action::RebootTarget(i) => {
                self.state.reboot = i;
                self.refresh();
            }
            // Everything takes in every part, so choosing it leaves the
            // parts out, and choosing a part on its own leaves it out.
            Action::WipeItem(item) => {
                let k = WIPES.iter().position(|&w| w == item).expect("the page offers only what it lists");
                let on = !self.state.wipe[k];
                match (on, item) {
                    (true, Wipe::All) => {
                        self.state.wipe = [false; WIPES.len()];
                        self.state.wipe[k] = true;
                    }
                    (true, _) => {
                        self.state.wipe[0] = false;
                        self.state.wipe[k] = true;
                    }
                    (false, _) => self.state.wipe[k] = false,
                }
                self.refresh();
            }
            Action::Confirm(_) => self.say(l.pick(["请按住圆形按钮向右滑动", "請按住圓形按鈕向右滑動", "Hold the round button and slide it right"]), now),
            Action::Slider(_) | Action::Pattern => {}
            Action::Sideload => match self.state.install {
                Install::Idle | Install::Finished { .. } => {
                    self.begin_install(Install::Starting, Source::Computer, None);
                    if self.screen() == Screen::Installing {
                        self.refresh();
                    } else {
                        self.open(Screen::Installing);
                    }
                    return vec![Effect::Sideload];
                }
                _ => self.say(l.pick(INSTALL_UNFINISHED), now),
            },
            Action::FlashPartition(k) => {
                if let Install::Choosing(choice) = &mut self.state.install {
                    choice.partition = k;
                    self.refresh();
                }
            }
            Action::FlashSlots(pick) => {
                if let Install::Choosing(choice) = &mut self.state.install {
                    choice.pick = pick;
                    self.refresh();
                }
            }
            Action::SystemSize(k) => {
                if let Install::SystemChoosing(choice) = &mut self.state.install {
                    choice.size = k;
                    self.refresh();
                }
            }
            Action::PickSystem(who) => {
                if self.state.systems_work.is_none() {
                    self.state.system_pick = Some(who);
                    self.state.asking_delete = false;
                    self.state.confirm = 0.0;
                    self.refresh();
                }
            }
            Action::RebootTo(target) => return vec![Effect::Reboot(target)],
            Action::EnterRecovery => return vec![Effect::EnterRecovery],
            Action::Dismiss => {
                self.stack = vec![(Screen::Home, 0.0, Focus::Unset)];
                self.settle_page();
                self.refresh();
                return vec![Effect::Dismiss];
            }
            Action::PickEntry(op) => {
                let path = self.entry_path();
                self.state.clip = Some(Clip { op, path });
                return self.back(now);
            }
            // A folder cannot go inside itself, and an entry moved to the
            // folder it is in stays put: the entry stays picked for another
            // folder.
            Action::Paste => {
                let clip = self.state.clip.clone().expect("only a picked entry is pasted");
                let here = self.state.folder_here(self.screen());
                let (path, folder) = (std::path::Path::new(&clip.path), std::path::Path::new(&here));
                let name = path.file_name().map_or_else(|| clip.path.clone(), |n| n.to_string_lossy().into_owned());
                if folder.starts_with(path) {
                    self.say(&tr!(l, "无法将\"{name}\"放入其自身中", "無法將「{name}」放入其本身中", "“{name}” can't go inside itself"), now);
                } else if clip.op == FileOp::Move && path.parent() == Some(folder) {
                    self.say(&tr!(l, "\"{name}\"已在该文件夹中", "「{name}」已在這個資料夾中", "“{name}” is already in this folder"), now);
                } else {
                    return vec![Effect::Paste { op: clip.op, path: clip.path, into: here, clash: None }];
                }
            }
            Action::Unpick => {
                self.state.clip = None;
                self.refresh();
            }
            Action::RenameEntry => {
                self.state.new_name = self.state.file.as_ref().expect("the file page shows an entry").name.clone();
                self.state.naming = Naming::Entry;
                // 改名十次有九次要打汉字：进来就是中文键盘，要英文按中/英。
                self.state.pinyin.on = true;
                self.state.pinyin.composing.clear();
                self.state.pinyin.page = 0;
                self.state.layer = Layer::Shifted;
                self.open(Screen::Rename);
            }
            Action::EditEntry => return vec![Effect::OpenText(self.entry_path())],
            Action::InstallEntry => {
                let size = self.state.file.as_ref().expect("the file page shows an entry").size;
                return self.install_opened(self.entry_path(), size, now);
            }
            Action::SaveText => {
                let ed = self.state.editor.as_ref().expect("the editor page shows a file");
                return vec![Effect::SaveText { path: ed.path.clone(), text: ed.text() }];
            }
            Action::OpenPermissions => self.open(Screen::Permissions),
            Action::ModeBit(bit) => {
                let mode = self.state.file.as_ref().expect("the permissions page shows an entry").mode;
                return vec![Effect::SetMode { path: self.entry_path(), mode: (mode ^ bit) & 0o7777 }];
            }
            Action::AskDelete => {
                self.state.asking_delete = true;
                self.state.confirm = 0.0;
                self.refresh();
            }
            // Choosing several entries of the folder shown: a tick beside each,
            // and the bar at the foot carrying what can be done with them.
            Action::ChooseMany(on) => {
                self.state.choosing = on;
                self.state.chosen.clear();
                self.refresh();
            }
            Action::ChooseEntryAt(i) => {
                let folder = &self.state.files;
                if let Ok(entries) = &folder.entries
                    && let Some(e) = entries.get(i)
                {
                    let name = e.name.clone();
                    if !self.state.chosen.remove(&name) {
                        self.state.chosen.insert(name);
                    }
                    self.refresh();
                }
            }
            Action::ChooseAll => {
                let all: Vec<String> = self.state.files.entries.as_ref().map(|e| e.iter().map(|r| r.name.clone()).collect()).unwrap_or_default();
                if self.state.chosen.len() == all.len() {
                    self.state.chosen.clear();
                } else {
                    self.state.chosen = all.into_iter().collect();
                }
                self.refresh();
            }
            Action::PasteChosen(op) => {
                let into = self.state.folder_here(self.screen());
                let paths: Vec<String> = self.state.chosen.iter().map(|n| std::path::Path::new(&into).join(n).to_string_lossy().into_owned()).collect();
                if paths.is_empty() {
                    return Vec::new();
                }
                self.state.choosing = false;
                self.state.chosen.clear();
                self.refresh();
                return vec![Effect::PasteMany { op, paths, into, clash: None }];
            }
            // Deleting several is as destructive as deleting one, and asks the
            // same way: a swipe confirms, and nothing goes before it.
            Action::AskDeleteChosen => {
                let into = self.state.files.path.clone();
                let paths: Vec<String> = self.state.chosen.iter().map(|n| std::path::Path::new(&into).join(n).to_string_lossy().into_owned()).collect();
                if paths.is_empty() {
                    return Vec::new();
                }
                self.state.asking_many = Some(paths);
                self.state.confirm = 0.0;
                self.refresh();
            }
            Action::CancelDelete => {
                self.state.asking_delete = false;
                self.state.asking_many = None;
                self.state.confirm = 0.0;
                self.refresh();
            }
            Action::Resolve(choice) => {
                let (clip, into, _) = self.state.clash.take().expect("a choice answers a clash");
                self.leave(true);
                self.stack.pop();
                self.settle_page();
                self.refresh();
                // Skipping the one entry picked leaves nothing to do.
                if choice == ClashChoice::Skip {
                    self.state.clip = None;
                    return Vec::new();
                }
                return vec![Effect::Paste { op: clip.op, path: clip.path, into, clash: Some(choice) }];
            }
            Action::StopJob => {
                let job = self.state.job.as_mut().expect("only work under way is stopped");
                if job.outcome.is_none() && !job.stopping {
                    job.stopping = true;
                    self.refresh();
                    return vec![Effect::StopJob];
                }
            }
            Action::StopRelabel => {
                let job = self.state.relabel.as_mut().expect("only work under way is stopped");
                if job.outcome.is_none() && !job.stopping {
                    job.stopping = true;
                    self.refresh();
                    return vec![Effect::StopRelabel];
                }
            }
            Action::OpenFilesystem(k) => {
                self.state.fs_chosen = k;
                self.state.fs_action = FsAction::Repair;
                self.open(Screen::Filesystem);
            }
            Action::ChooseFs(choice) => {
                let row = self.fs_row().expect("the page of a partition shows one that was read");
                let action = match choice {
                    FsChoice::Repair => FsAction::Repair,
                    FsChoice::Remake(k) => FsAction::Remake(row.others[k].clone()),
                };
                self.state.fs_action = action;
                self.refresh();
            }
            Action::ScreenOff(k) => {
                self.state.screen_off = k;
                self.refresh();
            }
            Action::TimeZone(k) => {
                self.state.time_zone = k;
                self.state.follow_system_zone = false;
                self.refresh();
            }
            Action::Language(l) => {
                self.state.lang = l;
                self.state.language_chosen = true;
                self.refresh();
            }
            Action::BackupPart(k) => {
                self.state.backup[k] = !self.state.backup[k];
                self.refresh();
            }
            Action::BackupTo(place) => {
                self.state.backup_to = place;
                self.refresh();
            }
            // 分区页与镜像页：选一个分区、导出一份、选一份镜像、写回或删掉。
            Action::PickDump(k) => {
                self.state.dump_pick = if self.state.dump_pick == Some(k) { None } else { Some(k) };
                // 选中的那条下面多出「导出」一行：把它滚进屏幕，别让人再去找
                // （2026-11-28 用户提的）。
                if self.state.dump_pick.is_some() {
                    let step = self.theme().m.row_h;
                    let at = (self.top().1 + step).min(self.max_scroll());
                    self.top_mut().1 = at;
                }
                self.refresh();
            }
            Action::DumpNow => {
                if let Some(name) = self.dumped_name() {
                    if !self.state.place_open(self.state.backup_to) {
                        let l = self.state.lang;
                        self.say(
                            match self.state.backup_to {
                                Place::Storage => l.pick(["内部存储还没打开，先解密", "內部儲存空間還沒開啟，先解密", "Internal storage is not open yet. Decrypt first"]),
                                Place::UsbDrive => l.pick(["U 盘还没连上", "USB 隨身碟還沒連上", "No USB drive is connected yet"]),
                            },
                            now,
                        );
                    } else {
                        let path = self.dumped_path(&name, now);
                        return vec![Effect::DumpImage { name, path }];
                    }
                }
            }
            Action::ImagePick(k) => {
                self.state.image_pick = if self.state.image_pick == Some(k) { None } else { Some(k) };
                self.refresh();
            }
            Action::ImageAction(which) => {
                self.state.image_action = which;
                self.refresh();
            }
            Action::ImageRefresh => return vec![self.find_images()],
            // All a backup holds is ticked to restore at first.
            Action::OpenBackup(i) => {
                let entry = self.state.backups[i].clone();
                let parts = entry.held.as_ref().map_or([false; 4], |h| h.parts);
                self.state.restore = Some((entry, parts));
                self.state.asking_delete = false;
                self.open(Screen::RestoreBackup);
            }
            Action::RestorePart(k) => {
                let (_, parts) = self.state.restore.as_mut().expect("the restore page shows a backup");
                parts[k] = !parts[k];
                self.refresh();
            }
            Action::StopBackup => {
                let job = self.state.backup_job.as_mut().expect("only work under way is stopped");
                if job.outcome.is_none() && !job.stopping {
                    job.stopping = true;
                    self.refresh();
                    return vec![Effect::StopBackup];
                }
            }
            Action::LogPart(k) => {
                self.state.logs[k] = !self.state.logs[k];
                self.refresh();
            }
            Action::LogsTo(k) => {
                self.state.logs_to = k;
                self.refresh();
            }
            Action::ExportLogs => {
                let [recovery, kernel, system, last_start] = self.state.logs;
                let storage = self.state.logs_to == 1;
                if !recovery && !kernel && !system && !last_start {
                    self.say(l.pick(["请选择要导出的日志", "請選擇要匯出的記錄", "Choose the logs to export"]), now);
                } else if storage && !self.state.data.storage_open() {
                    self.say(l.pick(DECRYPT_FIRST), now);
                } else {
                    return vec![Effect::ExportLogs { recovery, kernel, system, last_start, storage }];
                }
            }
            Action::PickSlot(slot) => {
                self.state.next_slot = Some(slot);
                self.refresh();
            }
            // 「中/英」这一枚在哪一页都先在这里接管：终端、编辑器、重命名框各有
            // 自己的一套按键处理，以前它们把这一枚当没按，于是那几页看着像「切
            // 不过去」（2026-11-23）。
            Action::Type(Cap::Language) => return self.type_key(Cap::Language, now),
            // 终端与编辑器上的中文键盘也走拼音：按下去攒串、候选选出来落汉字。
            Action::Type(cap) if self.pinyin_takes(cap) && matches!(self.screen(), Screen::Terminal | Screen::Editor) => {
                return self.type_key(cap, now);
            }
            Action::Type(cap) if self.screen() == Screen::Terminal => return self.term_typed(cap, now),
            Action::Type(cap) if self.screen() == Screen::Editor => self.edit_typed(cap, now),
            Action::Type(cap) => return self.type_key(cap, now),
            Action::TermKey(key) if self.screen() == Screen::Editor => {
                let ed = self.state.editor.as_mut().expect("the editor page shows a file");
                match key {
                    TermKey::Tab => ed.insert('\t'),
                    TermKey::Left => ed.left(),
                    TermKey::Up => ed.up(),
                    TermKey::Down => ed.down(),
                    TermKey::Right => ed.right(),
                    TermKey::Esc | TermKey::Ctrl => unreachable!("the editor's row has no {key:?}"),
                }
                self.edits += 1;
                self.refresh_text();
            }
            Action::TermKey(key) => {
                let Some(term) = self.term.as_mut() else { return Vec::new() };
                let bytes = term.key(key);
                let running = term.running;
                self.refresh();
                if running && !bytes.is_empty() {
                    return vec![Effect::TermInput(bytes)];
                }
            }
            Action::ClearSearch => {
                self.state.search.clear();
                self.edits += 1;
                self.refresh();
            }
            // 搜索页与终端页的键盘：点输入区摆出来，按「搜索」/「回车」收回去。
            // 收起来整页让给内容，手指才滚得动（2026-11-30 用户要求）。
            Action::Keys(up)
                if matches!(
                    self.screen(),
                    Screen::Search | Screen::Terminal | Screen::WlanAdd | Screen::Fetch | Screen::WlanStatic
                ) && self.state.keys_up != up =>
            {
                self.state.keys_up = up;
                // 键盘画在页面坐标里，页面滚着摆出来就会错位：先在顶上站住
                // （2026-11-30）。
                if up {
                    self.top_mut().1 = 0.0;
                }
                self.edits += 1;
                self.refresh();
            }
            Action::Keys(_) => {}
            Action::OpenEntry(i) => {
                let entry = self.state.files.entry(i).clone();
                match entry.kind {
                    FileKind::Folder { .. } | FileKind::Link { folder: true, .. } => {
                        let scroll = self.top().1;
                        self.state.files.leave(scroll);
                        return vec![Effect::ReadDir(self.state.files.inside(&entry.name))];
                    }
                    FileKind::File if matches!(files::file_type(&entry.name), FileType::Text | FileType::Code) => {
                        return vec![Effect::OpenText(self.state.files.inside(&entry.name))];
                    }
                    _ if installs(&entry) => {
                        let path = self.state.files.inside(&entry.name);
                        return self.install_opened(path, entry.size, now);
                    }
                    FileKind::File | FileKind::Link { folder: false, .. } | FileKind::Special => {
                        self.state.file = Some(entry);
                        self.open(Screen::FileInfo);
                    }
                }
            }
            // A shell already running goes to the folder; otherwise one starts
            // there.
            Action::TerminalHere => {
                let folder = self.state.files.path.clone();
                let running = self.term.as_ref().is_some_and(|term| term.running);
                self.open(Screen::Terminal);
                self.state.layer = Layer::Letters;
                if running {
                    return vec![Effect::ShellTo(folder)];
                }
                self.shell_folder = folder.clone();
                return vec![Effect::StartShell(folder)];
            }
            Action::ChooseEntry(i) => {
                let screen = self.screen();
                // A tap that lands as the page turns is nobody's mistake: the
                // place's page is the only one that chooses, and one that is
                // not showing has nothing to choose.
                let Screen::Choose(place) = screen else { return Vec::new() };
                let folder = self.state.folder(screen);
                let Ok(entries) = &folder.entries else { return Vec::new() };
                let Some(entry) = entries.get(i).cloned() else { return Vec::new() };
                let path = folder.inside(&entry.name);
                match entry.kind {
                    FileKind::Folder { .. } | FileKind::Link { folder: true, .. } => {
                        let scroll = self.top().1;
                        self.state.folder_mut(screen).leave(scroll);
                        return vec![Effect::ReadPlace(place, path)];
                    }
                    FileKind::File | FileKind::Link { folder: false, .. } => return self.install_file(place, path, entry.size, now),
                    FileKind::Special => unreachable!("a place lists no special files"),
                }
            }
            Action::OpenAncestor(depth) => {
                let screen = self.screen();
                if let Some(path) = self.state.folder(screen).ancestor(depth) {
                    return vec![match screen {
                        Screen::Choose(place) => Effect::ReadPlace(place, path),
                        _ => Effect::ReadDir(path),
                    }];
                }
            }
            Action::JoinNetwork(i) => {
                let w = self.state.wlan.as_ref().expect("networks show on a phone whose WLAN is brought up");
                // A scan may have changed the list since the page was drawn.
                let Some(network) = w.networks.get(i).cloned() else { return Vec::new() };
                if w.joined.as_ref().is_some_and(|j| j.ssid == network.ssid) {
                    return self.act(Action::OpenJoined, now);
                }
                match network.security {
                    Security::Wep => self.say(l.pick(["暂不支持 WEP 加密的网络", "尚不支援 WEP 加密的網路", "WEP networks aren't supported"]), now),
                    Security::Enterprise => {
                        self.say(l.pick(["暂不支持需要账号登录的网络", "尚不支援需要帳號登入的網路", "Networks that need an account sign-in aren't supported"]), now)
                    }
                    s if s.password() => self.ask_password(network),
                    _ => {
                        return vec![Effect::JoinWlan {
                            ssid: network.ssid,
                            name: network.name,
                            security: network.security,
                            password: Secret::default(),
                        }]
                    }
                }
            }
            Action::NetworkDetails(i) => {
                let w = self.state.wlan.as_ref().expect("networks show on a phone whose WLAN is brought up");
                let Some(network) = w.networks.get(i).cloned() else { return Vec::new() };
                self.state.details = Some(network);
                self.open(Screen::WlanNetwork);
            }
            Action::OpenJoined => {
                let w = self.state.wlan.as_ref().expect("a network is chosen on a phone whose WLAN is brought up");
                let Some(j) = w.joined.clone() else { return Vec::new() };
                // As found, where it still is; as it was chosen otherwise.
                let found = w.networks.iter().find(|n| n.ssid == j.ssid).cloned();
                let network = found.unwrap_or(Network {
                    ssid: j.ssid,
                    name: j.name,
                    signal: 0,
                    frequency: 0,
                    bands: Default::default(),
                    security: j.security,
                });
                if j.stage == Joining::WrongPassword {
                    self.ask_password(network);
                } else {
                    self.state.details = Some(network);
                    self.open(Screen::WlanNetwork);
                }
            }
            // 菜单里记住的那一张：点一下就发它的 SSID，密码由后台从名单里取。
            Action::JoinKept(k) => {
                if let Some(saved) = self.state.wlan_saved.get(k).cloned() {
                    return vec![Effect::JoinKept { ssid: saved.ssid, name: saved.name, security: saved.security }];
                }
            }
            Action::KeptDetails(k) => {
                if let Some(saved) = self.state.wlan_saved.get(k).cloned() {
                    // 名单里记着的那张在附近可能根本没扫到：详情页照样打开，
                    // 删掉它就在那里（2026-11-24 用户说已保存的进不去管理界面）。
                    self.state.details = Some(Network {
                        ssid: saved.ssid,
                        name: saved.name,
                        signal: 0,
                        frequency: 0,
                        bands: Bands::default(),
                        security: saved.security,
                    });
                    self.open(Screen::WlanNetwork);
                }
            }
            Action::ForgetKept(k) => {
                if let Some(saved) = self.state.wlan_saved.get(k) {
                    return vec![Effect::ForgetKept { ssid: saved.ssid.clone() }];
                }
            }
            Action::LeaveNetwork => {
                // 详情页是「记住的那张、但没连着」：删的是名单里的它，不是把
                // 现在连着的网络踢掉（2026-11-24）。
                let here = self.state.details.as_ref().map(|n| n.ssid.clone());
                let joined = self.state.wlan.as_ref().and_then(|w| w.joined.as_ref()).map(|j| j.ssid.clone());
                let mut fx = self.back(now);
                match here {
                    Some(ssid) if Some(ssid.clone()) != joined => fx.push(Effect::ForgetKept { ssid }),
                    _ => fx.push(Effect::LeaveWlan),
                }
                return fx;
            }
            Action::Rescan => return vec![Effect::ScanWlan],
            Action::AddNetwork => {
                self.state.adding = Some(Adding { name: String::new(), security: Security::Open, field: Field::Name, choosing: false });
                self.state.password.clear();
                self.state.show_password = false;
                // 名称那一格要打汉字：进来默认中文键盘。
                self.state.pinyin.on = true;
                self.clear_pinyin();
                self.state.layer = Layer::Shifted;
                self.open(Screen::WlanAdd);
            }
            // 手动 IP：进来就停在第一格，键盘摆数字那一层（2026-11-29）。
            Action::OpenWlanStatic => {
                self.state.static_field = Field::Address;
                self.state.pinyin.on = false;
                self.clear_pinyin();
                self.state.layer = Layer::Digits;
                self.open(Screen::WlanStatic);
            }
            Action::ApplyStatic => {
                let s = &self.state.static_ip;
                let (address, mask, gateway, dns) = (s.address.trim().to_string(), s.mask.trim().to_string(), s.gateway.trim().to_string(), s.dns.trim().to_string());
                if address.is_empty() || mask.is_empty() {
                    self.report("地址与掩码都要填", now);
                    return Vec::new();
                }
                self.state.static_on = true;
                return vec![Effect::WlanStatic { address, mask, gateway, dns }];
            }
            Action::UseDhcp => {
                self.state.static_on = false;
                return vec![Effect::WlanDhcp];
            }
            // 首页分栏：点一条拎起来，再点一条放到它前面；点栏标题放到那栏末尾。
            Action::HomePick(entry) => {
                self.materialize_home();
                self.state.home_pick = if self.state.home_pick == Some(entry) { None } else { Some(entry) };
                self.refresh();
            }
            Action::HomePlace(at) => {
                self.materialize_home();
                let Some(picked) = self.state.home_pick.take() else { return Vec::new() };
                if picked == at {
                    self.refresh();
                    return Vec::new();
                }
                let in_top = self.state.home_top.contains(&at);
                let target = if in_top { None } else { section_of(&self.state.home_sections, at) };
                detach(&mut self.state.home_sections, &mut self.state.home_top, &mut self.state.home_rest, picked);
                if in_top {
                    let pos = self.state.home_top.iter().position(|e| *e == at).unwrap_or(0);
                    self.state.home_top.insert(pos, picked);
                } else {
                    match target {
                        Some(i) if i < self.state.home_sections.len() => {
                            let pos = self.state.home_sections[i].entries.iter().position(|e| *e == at).unwrap_or(0);
                            self.state.home_sections[i].entries.insert(pos, picked);
                        }
                        _ => {
                            let pos = self.state.home_rest.iter().position(|e| *e == at).unwrap_or(0);
                            self.state.home_rest.insert(pos, picked);
                        }
                    }
                }
                self.refresh();
            }
            // Madrid 首页编辑（2026-12-28）：两列（0 行动卡 / 1 工具格），点一条
            // 拎起来、再点同列另一条放到它前面；加/删/恢复默认各一条动作。
            Action::MadridPick(list, entry) => {
                let here = (list, entry);
                self.state.madrid_pick = if self.state.madrid_pick == Some(here) { None } else { Some(here) };
                // 拎起不改行高与行数：只重画顶部这一条带，候选列表照用缓存（V6.1）。
                self.refresh_edit_top();
            }
            Action::MadridPlace(list, entry) => {
                let Some((picked_list, picked)) = self.state.madrid_pick.take() else { return Vec::new() };
                if picked_list != list || picked == entry {
                    self.refresh_edit_top();
                    return Vec::new();
                }
                let items = madrid_list_mut(&mut self.state, list);
                if let Some(from) = items.iter().position(|e| *e == picked) {
                    items.remove(from);
                    let to = items.iter().position(|e| *e == entry).unwrap_or(items.len());
                    items.insert(to, picked);
                }
                self.refresh_edit_top();
            }
            Action::MadridAdd(list, entry) => {
                let max = if list == 0 { 3 } else { 8 };
                let items = madrid_list_mut(&mut self.state, list);
                if items.len() < max && !items.contains(&entry) {
                    items.push(entry);
                    self.refresh();
                }
            }
            Action::MadridRemove(list, entry) => {
                let items = madrid_list_mut(&mut self.state, list);
                if let Some(at) = items.iter().position(|e| *e == entry) {
                    items.remove(at);
                    if self.state.madrid_pick == Some((list, entry)) {
                        self.state.madrid_pick = None;
                    }
                    self.refresh();
                }
            }
            Action::MadridHomeReset => {
                self.state.madrid_tools = crate::app::MADRID_TOOLS.to_vec();
                self.state.madrid_actions = crate::app::MADRID_ACTIONS.to_vec();
                self.state.madrid_pick = None;
                self.refresh();
            }
            Action::HomeToTop => {
                self.materialize_home();
                let Some(picked) = self.state.home_pick.take() else { return Vec::new() };
                detach(&mut self.state.home_sections, &mut self.state.home_top, &mut self.state.home_rest, picked);
                self.state.home_top.push(picked);
                self.refresh();
            }
            Action::HomeToSection(section) => {
                self.materialize_home();
                let Some(picked) = self.state.home_pick.take() else { return Vec::new() };
                detach(&mut self.state.home_sections, &mut self.state.home_top, &mut self.state.home_rest, picked);
                match section {
                    Some(i) if i < self.state.home_sections.len() => self.state.home_sections[i].entries.push(picked),
                    _ => self.state.home_rest.push(picked),
                }
                self.refresh();
            }
            Action::HomeOpenSection(i) => {
                // 第一次用的时候分组只在显示层（首页拿 `factory` 画的），`state`
                // 里还是空的：不先落地，这里 `i < len` 永远不成立，点栏标题
                // 什么都不发生 —— 真机上就是「文件模块这一栏点不开，里面的
                // 文件管理、模块管理也进不去」（2026-11-30 用户报的）。
                self.materialize_home();
                if i < self.state.home_sections.len() {
                    self.state.section_view = Some(i);
                    self.state.home_pick = None;
                    self.open(Screen::HomeSectionView);
                }
            }
            Action::HomeAdopt(entry) => {
                if let Some(i) = self.state.section_view
                    && i < self.state.home_sections.len()
                {
                    detach(&mut self.state.home_sections, &mut self.state.home_top, &mut self.state.home_rest, entry);
                    self.state.home_sections[i].entries.push(entry);
                    self.refresh();
                }
            }
            Action::HomeRenameRest => {
                self.state.section_rest = true;
                self.state.section_edit = None;
                self.state.section_name = if self.state.home_rest_name.is_empty() {
                    l.pick(["其他", "其他", "Others"]).to_string()
                } else {
                    self.state.home_rest_name.clone()
                };
                self.state.section_icon = crate::icons::Icon::Folder;
                self.state.pinyin.on = true;
                self.clear_pinyin();
                self.state.layer = Layer::Shifted;
                self.open(Screen::HomeSection);
            }
            Action::HomeNewSection => {
                self.materialize_home();
                self.state.section_rest = false;
                self.state.section_edit = None;
                self.state.section_name.clear();
                self.state.section_icon = crate::icons::Icon::Layers;
                self.state.pinyin.on = true;
                self.clear_pinyin();
                self.state.layer = Layer::Shifted;
                self.open(Screen::HomeSection);
            }
            Action::HomeEditSection(i) => {
                self.materialize_home();
                self.state.section_rest = false;
                if let Some(section) = self.state.home_sections.get(i) {
                    self.state.section_name = section.name.clone();
                    self.state.section_icon = section.icon;
                    self.state.section_edit = Some(i);
                    self.state.pinyin.on = true;
                    self.clear_pinyin();
                    self.state.layer = Layer::Shifted;
                    self.open(Screen::HomeSection);
                }
            }
            Action::HomeShiftSection { at, up } => {
                self.materialize_home();
                let len = self.state.home_sections.len();
                let to = if up { at.checked_sub(1) } else { (at + 1 < len).then_some(at + 1) };
                if let Some(to) = to {
                    self.state.home_sections.swap(at, to);
                    if self.state.section_view == Some(at) {
                        self.state.section_view = Some(to);
                    }
                    // 从原来的位置滑到新的位置，不是一下跳过去（2026-11-28）。
                    self.state.home_slide = Some((to, if up { 3.2 } else { -3.2 }));
                    self.refresh();
                }
            }
            // 「其他」在各栏之间挪：它不能删，只能挪。
            Action::HomeShiftRest { up } => {
                // 第一次用的时候分组还只在显示层：先把它落进 state，不然没有东西可越过。
                self.materialize_home();
                let len = self.state.home_sections.len();
                let at = self.state.home_rest_at.unwrap_or(len).min(len);
                let to = if up { at.saturating_sub(1) } else { (at + 1).min(len) };
                if to != at {
                    self.state.home_rest_at = (to < len).then_some(to);
                    self.state.home_slide = Some((to, if up { 3.2 } else { -3.2 }));
                    self.refresh();
                }
            }
            Action::HomeFoldSection(i) => {
                // 同上：刚刷完、还没存过布局时，首页画的是出厂分栏，`state`
                // 里是空的。不先落地，点栏目头 `get_mut(i)` 拿到 None，那一栏
                // 就折不起来也展不开。
                self.materialize_home();
                if let Some(section) = self.state.home_sections.get_mut(i) {
                    section.collapsed = !section.collapsed;
                    self.refresh();
                }
            }
            Action::HomeFoldRest => {
                self.state.home_rest_collapsed = !self.state.home_rest_collapsed;
                self.refresh();
            }
            Action::HomeDeleteSection(i) => {
                self.materialize_home();
                if i < self.state.home_sections.len() {
                    // 「其他」排在删掉的那栏后面时，位置往前挪一格。
                    if let Some(at) = self.state.home_rest_at
                        && i < at
                    {
                        self.state.home_rest_at = Some(at - 1);
                    }
                    let gone = self.state.home_sections.remove(i);
                    self.state.home_rest.extend(gone.entries);
                    self.state.home_pick = None;
                    self.state.section_view = None;
                    // 在二级页删的，退回去；在别处删的只是刷新。
                    if self.screen() == Screen::HomeSectionView {
                        return self.back(now);
                    }
                    self.refresh();
                }
            }
            Action::HomePickIcon(i) => {
                if let Some(icon) = crate::icons::ALL.get(i) {
                    self.state.section_icon = *icon;
                    return self.back(now);
                }
            }
            Action::HomeSectionDone => {
                let name = self.state.section_name.trim().to_string();
                if name.is_empty() {
                    self.say(l.pick(["名字不能空着", "名字不能空著", "Give it a name"]), now);
                } else if self.state.section_rest {
                    self.state.section_rest = false;
                    self.state.home_rest_name = name;
                    return self.back(now);
                } else {
                    match self.state.section_edit.take() {
                        Some(i) if i < self.state.home_sections.len() => {
                            self.state.home_sections[i].name = name;
                            self.state.home_sections[i].icon = self.state.section_icon;
                            return self.back(now);
                        }
                        _ => {
                            // 新建完直接进这一栏的二级页，好马上把条目收进来。
                            self.state.home_sections.push(Section { name, entries: Vec::new(), icon: self.state.section_icon, icon_color: self.state.section_icon_color, collapsed: false });
                            let at = self.state.home_sections.len() - 1;
                            self.state.section_view = Some(at);
                            let fx = self.back(now);
                            self.open(Screen::HomeSectionView);
                            return fx;
                        }
                    }
                }
            }
            // 首页顶上那个大字也能改。
            Action::EditHomeTitle => {
                self.state.home_title_edit = self.state.home_title.clone();
                self.state.pinyin.on = true;
                self.clear_pinyin();
                self.state.layer = Layer::Shifted;
                self.open(Screen::HomeTitle);
            }
            Action::ExportLayout => return vec![Effect::ExportLayout],
            // 挑位置：导出挑目录、导入挑文件。
            Action::LayoutBrowseExport => {
                self.state.layout_dir = Folder::new("/sdcard");
                self.state.layout_exporting = true;
                self.open(Screen::LayoutBrowse);
            }
            Action::LayoutBrowseImport => {
                self.state.layout_dir = Folder::new("/sdcard/Skyward");
                self.state.layout_exporting = false;
                self.open(Screen::LayoutBrowse);
            }
            Action::LayoutUp => {
                if let Some(up) = self.state.layout_dir.up() {
                    return vec![Effect::ReadDir(up)];
                }
            }
            Action::LayoutEnter(at) => {
                // 页面把目录过滤出来单独列，这里按同一套过滤取第几个。
                if let Ok(entries) = &self.state.layout_dir.entries
                    && let Some(folder) = entries.iter().filter(|entry| matches!(entry.kind, FileKind::Folder { .. })).nth(at)
                {
                    return vec![Effect::ReadDir(self.state.layout_dir.inside(&folder.name))];
                }
            }
            Action::LayoutExportHere => {
                return vec![Effect::ExportLayoutTo { path: self.state.layout_dir.path.clone() }];
            }
            Action::LayoutPick(at) => {
                if let Ok(entries) = &self.state.layout_dir.entries
                    && let Some(file) = entries.iter().filter(|entry| matches!(entry.kind, FileKind::File) && entry.name.ends_with(".json")).nth(at)
                {
                    return vec![Effect::ImportLayout { path: self.state.layout_dir.inside(&file.name) }];
                }
            }
            Action::ImportLayout(at) => {
                if let Some(Ok(files)) = &self.state.layouts
                    && let Some(file) = files.get(at)
                {
                    return vec![Effect::ImportLayout { path: file.path.clone() }];
                }
            }
            // 删掉存储里的一份布局：页面上那一行右边的那枚是它。
            Action::DeleteLayout(at) => {
                if let Some(Ok(files)) = &self.state.layouts
                    && let Some(file) = files.get(at)
                {
                    return vec![Effect::DeleteLayout { path: file.path.clone() }];
                }
            }
            Action::HomeTitleDone => {
                self.state.home_title = self.state.home_title_edit.trim().to_string();
                self.refresh();
                return self.back(now);
            }
            // 给首页的某一条改名：名字按 `Entry::id()` 记，留空就是回默认。
            Action::EntryRename(entry) => {
                self.state.entry_edit = Some(entry);
                self.state.entry_name = self.state.entry_names.get(entry.id()).cloned().unwrap_or_default();
                self.state.pinyin.on = true;
                self.clear_pinyin();
                self.state.layer = Layer::Shifted;
                self.open(Screen::EntryName);
            }
            Action::EntryNameDone => {
                if let Some(entry) = self.state.entry_edit.take() {
                    let name = self.state.entry_name.trim().to_string();
                    if name.is_empty() {
                        self.state.entry_names.remove(entry.id());
                    } else {
                        self.state.entry_names.insert(entry.id().to_string(), name);
                    }
                    self.refresh();
                }
                return self.back(now);
            }
            Action::EntryNameReset => {
                if let Some(entry) = self.state.entry_edit.take() {
                    self.state.entry_names.remove(entry.id());
                    self.refresh();
                }
                return self.back(now);
            }
            Action::HomeReset => {
                // 恢复的是出厂的摆法本身：顶置四条、三栏、其余进「其他」。
                // 以前这里是「清空 top，其余全塞进其他」，点完变成「四栏 + 其他 6 条」，
                // 跟出厂（`factory`）不是一回事（2026-11-28 用户按出来才发现）。
                let (top, sections, rest) = home::factory(l);
                self.state.entry_names.clear();
                self.state.home_title.clear();
                self.state.home_rest_at = None;
                self.state.home_sections = sections;
                self.state.home_rest_collapsed = true;
                self.state.home_rest_name.clear();
                self.state.home_top = top;
                self.state.home_rest = rest;
                self.state.home_pick = None;
                self.state.home_grab = None;
                self.refresh();
            }
            Action::TypeInto(field) => {
                // 只有「添加网络」这一页有格可指。名字页（分组名、条目的名字、
                // 首页标题）的输入框也发这个动作，键盘本来就指着它，这里什么都不
                // 用做：原来直接 expect，点一下输入框就把整个恢复界面停掉了
                // （2026-11-28 的闪退就是这么来的）。
                // 点输入框就把它叫出来：添加网络进来时键盘收着，点哪一格才弹
                // （2026-11-30 用户要求）。
                if matches!(self.screen(), Screen::WlanAdd | Screen::WlanStatic) && !self.state.keys_up {
                    self.state.keys_up = true;
                    self.top_mut().1 = 0.0;
                }
                // 手动 IP 那四格：点哪一格就把键盘指到哪一格。
                if matches!(self.screen(), Screen::WlanStatic) && self.state.static_field != field {
                    self.state.static_field = field;
                    self.refresh();
                }
                if let Some(a) = self.state.adding.as_mut()
                    && a.field != field
                {
                    a.field = field;
                    // 换格：上一格没选完的拼音扔掉，英文的大写锁定也放掉。
                    // 名称格默认中文，密码格英文小写。
                    self.clear_pinyin();
                    self.state.caps_lock = false;
                    self.shift_at = None;
                    if field == Field::Name {
                        self.state.pinyin.on = true;
                        self.state.layer = Layer::Shifted;
                    } else {
                        self.state.pinyin.on = false;
                        self.state.layer = Layer::Letters;
                    }
                    self.refresh();
                } else if matches!(self.screen(), Screen::WlanAdd | Screen::WlanStatic) {
                    self.refresh();
                }
            }
            Action::ChooseSecurity => {
                self.state.adding.as_mut().expect("the protection is on the page that adds a network").choosing = true;
                // The page draws the row held down while its list is open.
                self.row_press = None;
                self.row_art = None;
                self.refresh();
            }
            Action::PickSecurity(security) => {
                let a = self.state.adding.as_mut().expect("the protections open on the page that adds a network");
                a.security = security;
                a.choosing = false;
                // With no password to type, the keyboard types the name.
                if !security.password() && a.field != Field::Name {
                    a.field = Field::Name;
                    self.clear_pinyin();
                    self.state.pinyin.on = true;
                    self.state.layer = Layer::Shifted;
                }
                self.refresh();
            }
            Action::CloseChoices => {
                self.state.adding.as_mut().expect("the protections open on the page that adds a network").choosing = false;
                self.refresh();
            }
            // Asking takes a network, which the WLAN page joins.
            Action::CheckUpdate => {
                if !self.state.online() {
                    self.open(Screen::Wlan);
                    return self.arrive_at(Screen::Wlan);
                }
                if self.state.check != Check::Asking {
                    self.state.check = Check::Asking;
                    self.refresh();
                    return vec![Effect::CheckUpdate];
                }
            }
            // The package goes to internal storage, which the decrypt page
            // opens, over a network the WLAN page joins.
            Action::Download => {
                let release = self.state.newest().expect("the download is offered for the newest system").clone();
                if !self.state.data.storage_open() {
                    self.open(Screen::Decrypt);
                    return self.arrive_at(Screen::Decrypt);
                }
                if !self.state.online() {
                    self.open(Screen::Wlan);
                    return self.arrive_at(Screen::Wlan);
                }
                if !self.state.downloading() {
                    self.state.download = Some(DownloadJob { progress: None, rate: 0, from: None, outcome: None, stopping: false });
                    self.refresh();
                    return vec![Effect::Download(release)];
                }
            }
            Action::StopDownload => {
                let job = self.state.download.as_mut().expect("only a download under way is stopped");
                if job.outcome.is_none() && !job.stopping {
                    job.stopping = true;
                    self.refresh();
                    return vec![Effect::StopDownload];
                }
            }
            Action::InstallDownloaded => {
                let name = self.state.newest().expect("the package installed is the newest system's").name.clone();
                let Have::Whole(size) = self.state.have else { unreachable!("only a whole package is offered to install") };
                return self.install_file(Place::Storage, format!("{DOWNLOADS}/{name}"), size, now);
            }
            // Asking takes a network, which the WLAN page joins.
            Action::CheckSkyward => {
                if !self.state.online() {
                    self.open(Screen::Wlan);
                    return self.arrive_at(Screen::Wlan);
                }
                if self.state.skyward_check != SkywardCheck::Asking {
                    self.state.skyward_check = SkywardCheck::Asking;
                    self.refresh();
                    return vec![Effect::CheckSkyward];
                }
            }
            // The build goes into the recovery partitions an install may
            // write too, so one waits for the other.
            Action::UpdateSkyward => {
                let build = self.state.skyward_newest().and_then(|n| n.build.clone()).expect("the update is offered for the newest release's build");
                if !self.state.online() {
                    self.open(Screen::Wlan);
                    return self.arrive_at(Screen::Wlan);
                }
                if !matches!(self.state.install, Install::Idle | Install::Finished { .. }) {
                    self.say(l.pick(INSTALL_UNFINISHED), now);
                    return Vec::new();
                }
                if !self.state.updating_skyward() {
                    self.state.skyward_job = Some(SkywardJob { stage: None, rate: 0, from: None, outcome: None, stopping: false });
                    self.refresh();
                    return vec![Effect::UpdateSkyward(build)];
                }
            }
            // Only the download stops: writing, once begun, goes on to its
            // end.
            Action::StopSkywardUpdate => {
                let job = self.state.skyward_job.as_mut().expect("only an update under way is stopped");
                if job.outcome.is_none() && !job.stopping && !matches!(job.stage, Some(SkywardStage::Write { .. })) {
                    job.stopping = true;
                    self.refresh();
                    return vec![Effect::StopSkywardUpdate];
                }
            }
            // The OTG drive's files: listed on a page of their own, and an
            // entry in it opens as any other folder's does.
            // 快捷进去：路径直接换成 /sdcard（就是 /data/media/0），再读它。
            // 页面本来就是文件页，翻页带照旧从顶上起。
            Action::FilesSdCard => {
                let scroll = self.top().1;
                self.state.files.leave(scroll);
                return vec![Effect::ReadDir(super::SDCARD.to_string())];
            }
            Action::FilesOtg => {
                if self.state.place_open(Place::UsbDrive) {
                    self.state.otg = Folder::new("");
                    self.open(Screen::FilesOtg);
                    return vec![Effect::ReadOtg(String::new())];
                }
                self.say(l.pick(["未连接 U 盘", "未連接 USB 隨身碟", "No USB drive"]), now);
            }
            // 外置 SD 卡：先让 runtime 挂上（有卡才有得挂），挂好再列。
            Action::OpenOtgEntry(i) => {
                let entry = self.state.otg.entry(i).clone();
                match entry.kind {
                    FileKind::Folder { .. } | FileKind::Link { folder: true, .. } => {
                        self.state.otg.leave(self.top().1);
                        return vec![Effect::ReadOtg(self.state.otg.inside(&entry.name))];
                    }
                    _ => {
                        self.state.file_on_drive = true;
                        self.state.file = Some(entry);
                        self.open(Screen::FileInfo);
                    }
                }
            }
            // Across to the other side, the file kept picked: the page it
            // goes to is opened so that the folder it lands in can be walked
            // to, and the bar at the foot puts it down there.
            // 数据分区的应用：点一行看详情，卸载在详情里。
            // 搜索页这次找的是应用或模块：清空查询，进搜索页说清楚范围。
            Action::SearchFileOpen(i) => {
                self.open(Screen::Files);
                return self.act(Action::OpenEntry(i), now);
            }
            Action::SearchFiles => {
                self.state.search_scope = crate::app::SearchScope::Files;
                self.state.search.clear();
                // 从文件管理进来是来挑文件的：先看列表、先能滚，键盘点框才出来
                // （2026-11-30）。
                self.state.keys_up = false;
                return self.act(Action::Open(Screen::Search), now);
            }
            Action::SearchApps | Action::SearchModules => {
                self.state.search_scope = if matches!(action, Action::SearchApps) {
                    crate::app::SearchScope::Apps
                } else {
                    crate::app::SearchScope::Modules
                };
                self.state.search.clear();
                self.state.keys_up = false;
                return self.act(Action::Open(Screen::Search), now);
            }
            Action::ModulePage(by) => {
                let page = self.state.module_page as i32 + by;
                self.state.module_page = page.max(0) as usize;
                self.refresh();
                return Vec::new();
            }
            Action::SysPage(by) => {
                let page = self.state.sys_page as i32 + by;
                self.state.sys_page = page.max(0) as usize;
                self.refresh();
                return Vec::new();
            }
            // 系统应用也点得开：详情页跟用户应用是同一页，只是没有卸载，
            // 换成把安装包导出到内部存储（2026-11-19）。
            Action::SysAppOpen(k) => {
                let Some(list) = &self.state.sys_apps else { return Vec::new() };
                if list.get(k).is_none() {
                    return Vec::new();
                }
                self.state.app_at = None;
                self.state.sys_at = Some(k);
                return self.act(Action::Open(Screen::DataAppInfo), now);
            }
            Action::SysAppExport(k) => {
                let Some(list) = &self.state.sys_apps else { return Vec::new() };
                let Some(a) = list.get(k) else { return Vec::new() };
                return vec![Effect::ExportApk { from: a.dir.clone(), name: a.package.clone() }];
            }
            // 停用/启用系统应用：包管理器的状态在系统的 data 里，recovery
            // 改不了；把请求排进队列，系统启动后由它自己执行（2026-11-23）。
            // 已停用列表里的第 k 条：排一个启用回来。
            Action::StoppedEnable(k) => {
                let Some(map) = &self.state.app_disabled else { return Vec::new() };
                let stopped: Vec<String> =
                    map.iter().filter(|(_, off)| **off).map(|(package, _)| package.clone()).collect();
                let Some(package) = stopped.get(k).cloned() else { return Vec::new() };
                self.state.app_state_queued.insert(package.clone(), false);
                return vec![Effect::QueueAppState { package, disable: false }];
            }
            Action::SysAppDisable(k) => {
                let Some(list) = &self.state.sys_apps else { return Vec::new() };
                let Some(a) = list.get(k) else { return Vec::new() };
                self.state.app_state_queued.insert(a.package.clone(), true);
                return vec![Effect::QueueAppState { package: a.package.clone(), disable: true }];
            }
            Action::SysAppEnable(k) => {
                let Some(list) = &self.state.sys_apps else { return Vec::new() };
                let Some(a) = list.get(k) else { return Vec::new() };
                self.state.app_state_queued.insert(a.package.clone(), false);
                return vec![Effect::QueueAppState { package: a.package.clone(), disable: false }];
            }
            Action::AppScope(scope) => {
                self.state.apps_scope = scope;
                self.state.app_page = 0;
                self.refresh();
                return Vec::new();
            }
            Action::AppPage(by) => {
                self.state.app_page_taps += 1;
                let page = self.state.app_page as i32 + by;
                self.state.app_page = page.max(0) as usize;
                self.refresh();
                return Vec::new();
            }
            Action::DataAppOpen(k) => {
                self.state.app_at = Some(k);
                self.state.sys_at = None;
                return self.act(Action::Open(Screen::DataAppInfo), now);
            }
            // 卸载要先滑动确认：这里只把卡片立起来，真删在 Confirm 里。
            Action::DataAppRemove(k) => {
                let Some(Ok(list)) = &self.state.apps else { return Vec::new() };
                if list.get(k).is_none() {
                    return Vec::new();
                }
                self.state.app_confirm = Some(k);
                self.refresh();
                return Vec::new();
            }
            // 列表点到一行：打开这一行的详情，那儿才有开关和卸载。
            Action::ModuleOpen(k) => {
                self.state.module_at = Some(k);
                return self.act(Action::Open(Screen::ModuleInfo), now);
            }
            // 选 KernelSU 列表里这个位置的 KMI：回到上一页，页上就写它。
            Action::KernelSuKmi(at) => {
                self.set_kernel_su_kmi(at);
                return self.back(now);
            }
            // 用 KMI 自带的内核模块，不用本地选的。
            Action::KernelSuModuleBuiltIn => {
                self.state.kernel_su_ko = None;
                self.refresh();
            }
            // 把备份的 KernelSU 原厂 boot 写回去。
            Action::RestoreKernelSu => {
                if self.state.data != Data::Open {
                    self.say(l.pick(["内部存储未打开，请先解密 data。", "內部儲存未開啟，請先解密 data。", "Internal storage is not open; decrypt data first."]), now);
                } else if self.state.kernel_su_job.as_ref().is_some_and(|j| j.outcome.is_none()) {
                    self.say(l.pick(["正在写入 KernelSU，请等待完成。", "正在寫入 KernelSU，請等待完成。", "Writing KernelSU; wait for it to finish."]), now);
                } else {
                    self.kernel_su_started();
                    return vec![Effect::RestoreKernelSu];
                }
            }
            // 把备份的 Magisk 原厂 boot 写回去。
            Action::RestoreMagisk => {
                if self.state.data != Data::Open {
                    self.say(l.pick(["内部存储未打开，请先解密 data。", "內部儲存未開啟，請先解密 data。", "Internal storage is not open; decrypt data first."]), now);
                } else if self.state.magisk_job.as_ref().is_some_and(|j| j.outcome.is_none()) {
                    self.say(l.pick(["正在写入 Magisk，请等待完成。", "正在寫入 Magisk，請等待完成。", "Writing Magisk; wait for it to finish."]), now);
                } else {
                    self.magisk_started();
                    return vec![Effect::RestoreMagisk];
                }
            }
            // 标记删除（或取消标记）：KSU/Magisk 都是看模块目录里有没有
            // `remove` 文件，有就在下次启动时清掉。
            Action::ModuleRemove(k) => {
                let Some(Ok(list)) = &self.state.modules else { return Vec::new() };
                if list.get(k).is_none() {
                    return Vec::new();
                }
                self.state.module_confirm = Some(k);
                self.refresh();
                return Vec::new();
            }
            // 文件页上那个 zip 当成模块装：zip 里必须有 module.prop。
            Action::InstallAsModule => {
                let Some(e) = &self.state.file else { return Vec::new() };
                let zip = e.name.to_lowercase().ends_with(".zip");
                if e.kind != FileKind::File || !zip {
                    self.say(l.pick(["只有 zip 能当模块安装", "只有 zip 能當模組安裝", "Only a zip can be a module"]), now);
                    return Vec::new();
                }
                let path = std::path::Path::new(&self.state.files.path).join(&e.name).to_string_lossy().into_owned();
                // 和文件管理器里点 zip 走同一条路：先到确认页，滑过才动手。
                // 以前这里直接发 ModuleInstall，页面上一句「已安装」，
                // 既没确认也没有进度（2026-12-12 用户报的）。
                return vec![Effect::InstallPath(path)];
            }
            // 模块的开关交给 runtime 去做：写或删那个 disable 文件，再读一遍。
            Action::ModuleToggle(k) => {
                let Some(Ok(list)) = &self.state.modules else { return Vec::new() };
                let Some(m) = list.get(k) else { return Vec::new() };
                return vec![Effect::ModuleSwitch(m.id.clone(), !m.enabled)];
            }
            Action::AskPlace(op) => {
                self.state.place_ask = Some(op);
                self.refresh();
                return Vec::new();
            }
            Action::DismissPlace => {
                self.state.place_ask = None;
                self.refresh();
                return Vec::new();
            }
            Action::ToDrive(op) | Action::ToPhone(op) => {
                self.state.place_ask = None;
                let to_drive = matches!(action, Action::ToDrive(_));
                if to_drive && !self.state.place_open(Place::UsbDrive) {
                    self.say(l.pick(["请先连接 U 盘", "請先連接 USB 隨身碟", "Connect a USB drive first"]), now);
                    return Vec::new();
                }
                let path = self.entry_path();
                // The entry's own folder is no place to put it down again, and
                // a folder cannot go inside itself.
                let here = match to_drive {
                    true => self.state.otg.path.trim_matches('/').to_string(),
                    false => self.state.files.path.clone(),
                };
                let nothing_to_do = match to_drive {
                    true => false,
                    false => op == FileOp::Move && std::path::Path::new(&path).parent() == Some(std::path::Path::new(&here)),
                };
                if nothing_to_do {
                    let name = std::path::Path::new(&path).file_name().map_or_else(|| path.clone(), |n| n.to_string_lossy().into_owned());
                    self.say(&tr!(l, "\"{name}\"已在该文件夹中", "「{name}」已在這個資料夾中", "“{name}” is already in this folder"), now);
                    return Vec::new();
                }
                self.state.clip = Some(Clip { op, path });
                self.refresh();
                return match to_drive {
                    true => {
                        self.open(Screen::FilesOtg);
                        vec![Effect::ReadOtg(self.state.otg.path.clone())]
                    }
                    false => {
                        self.state.file_on_drive = false;
                        self.open(Screen::Files);
                        vec![Effect::ReadDir(self.state.files.path.clone())]
                    }
                };
            }
            Action::Unavailable(text) => self.say(text, now),
        }
        Vec::new()
    }

    /// The text the keyboard types into on this page.
    /// 录屏这一下：没在录就开始，在录就停。胶囊右边那个方块也走这里。
    pub(super) fn record_toggle(&mut self, now: u64) -> Vec<Effect> {
        if self.state.record.on {
            return vec![Effect::RecordStop];
        }
        if !self.state.place_open(Place::Storage) {
            let text = match self.state.lang {
                Lang::Hans => "录屏写在内部存储里：先完成「解密」。",
                Lang::Hant => "錄影寫在內部儲存裡：先完成「解密」。",
                Lang::En => "Recordings go to internal storage: unlock it first.",
            };
            self.say(text, now);
            return Vec::new();
        }
        vec![Effect::RecordStart]
    }

    /// 胶囊上的红点按一下：这一段停在这里，或者接着录。停着的这段时间不算
    /// 进已录时长，写进文件的时间轴也不留空档。
    pub(super) fn record_paused(&mut self, now: u64) -> Vec<Effect> {
        let r = &mut self.state.record;
        if !r.on {
            return Vec::new();
        }
        if r.paused {
            r.held += now.saturating_sub(r.paused_at);
            r.paused = false;
        } else {
            r.paused = true;
            r.paused_at = now;
        }
        let paused = r.paused;
        self.dirty = true;
        self.refresh();
        vec![Effect::RecordPause(paused), Effect::Haptic]
    }

    /// 录屏页「显示触控白点」开关：录的时候在手指处画白点，松手后淡出。
    /// 录着也能开或关：只在合成那一帧画，不影响编码线程与文件（2026-12-28）。
    fn record_touch_toggle(&mut self) -> Vec<Effect> {
        self.state.record.show_touch = !self.state.record.show_touch;
        self.dirty = true;
        self.refresh();
        Vec::new()
    }

    /// 换录屏的那一档：点一下下一档，转一圈回到第一档。正在录的时候不让改 ——
    /// 画面大小一变，编码线程与写进去的文件头就都得重来。
    fn record_cycle(&mut self, which: RecordSetting, now: u64) -> Vec<Effect> {
        if self.state.record.on {
            let text = match self.state.lang {
                Lang::Hans => "正在录制：停下这一段再改。",
                Lang::Hant => "正在錄影：停下這一段再改。",
                Lang::En => "Recording: stop this take before changing it.",
            };
            self.say(text, now);
            return Vec::new();
        }
        let r = &mut self.state.record;
        match which {
            RecordSetting::Scale => r.scale = (r.scale + 1) % crate::record::SCALES.len(),
            RecordSetting::Quality => r.quality = (r.quality + 1) % crate::record::QUALITIES.len(),
            RecordSetting::Fps => r.fps = (r.fps + 1) % crate::record::RATES.len(),
        }
        self.dirty = true;
        self.refresh();
        Vec::new()
    }

    /// 录屏开始了：页面与状态栏记下这一段。
    pub fn record_started(&mut self, file: String, spec: String, now: u64) {
        let chosen = (self.state.record.scale, self.state.record.quality, self.state.record.fps);
        self.state.record = Record {
            on: true,
            since: now,
            file,
            spec,
            elapsed: "0:00".into(),
            frames: 0,
            scale: chosen.0,
            quality: chosen.1,
            fps: chosen.2,
            // 上一段把胶囊拖到哪儿，这一段还从那儿开始。
            pill: self.state.record.pill,
            paused: false,
            paused_at: 0,
            held: 0,
            // 触控白点的开关也跟着留着。
            show_touch: self.state.record.show_touch,
        };
        self.dirty = true;
        self.refresh();
    }

    /// 录屏没能开始，为什么。
    pub fn record_failed(&mut self, why: &str, now: u64) {
        self.state.record.on = false;
        let text = match self.state.lang {
            Lang::Hans => format!("录屏没有开始：{why}"),
            Lang::Hant => format!("錄影沒有開始：{why}"),
            Lang::En => format!("Recording did not start: {why}"),
        };
        self.say(&text, now);
        self.dirty = true;
        self.refresh();
    }

    /// 录屏停了，文件收好了。暂停的那笔账一并清掉：下一段从头算，胶囊上也
    /// 不再挂着「已暂停」（2026-11-21）。
    pub fn record_stopped(&mut self, file: &str, secs: u64, now: u64) {
        self.state.record.on = false;
        self.state.record.elapsed.clear();
        self.state.record.paused = false;
        self.state.record.paused_at = 0;
        self.state.record.held = 0;
        let text = match self.state.lang {
            Lang::Hans => format!("已保存：{file}（{secs} 秒）"),
            Lang::Hant => format!("已儲存：{file}（{secs} 秒）"),
            Lang::En => format!("Saved: {file} ({secs} s)"),
        };
        self.say(&text, now);
        self.dirty = true;
        self.refresh();
    }

    /// 拼音串换成字：给了本页第几个就选它，否则选本页第一个；一条候选都没有
    /// 就把这串字母原样落下。用掉的那一段从串里去干净，剩下的继续出候选。
    /// 点的是个空槽就什么都不做，串留着。
    fn take_pinyin(&mut self, pick: Option<usize>, _now: u64) -> Vec<Effect> {
        if self.state.pinyin.composing.is_empty() {
            self.state.pinyin.page = 0;
            return Vec::new();
        }
        let (picks, pages) = self.state.pinyin_view();
        let per = crate::pinyin::PER_PAGE;
        let at = self.state.pinyin.page.min(pages - 1);
        let chosen = picks
            .get(at * per + pick.unwrap_or(0))
            .map(|p| (p.text.clone(), p.used));
        // 攒着的一串拼不出任何字（没有候选）时，空格 / 回车把这串字母原样落下，
        // ⌫ 一位一位删或在框里退格。点一个不存在的候选就什么都不做。
        let (text, rest) = {
            let composing = &self.state.pinyin.composing;
            match chosen {
                Some((text, used)) => (text, composing[used.min(composing.len())..].to_string()),
                None if pick.is_some() => return Vec::new(),
                None => (composing.clone(), String::new()),
            }
        };
        // 字落到哪儿：终端把汉字按 UTF-8 发给 shell，编辑器插到光标处，其余页面
        // 写进各自那个输入框（2026-11-24）。
        let mut fx = Vec::new();
        match self.screen() {
            Screen::Terminal => {
                // 直接发：以前这里要 `self.term` 有值（或它的 `running` 为真），
                // 可那一份在界面这边往往还没置上，于是英文能打、中文选了候选却
                // 发不出去（2026-11-24 用户报「打不出字」）。shell 早结束了
                // 的话，后台会把它报出来。
                fx.push(Effect::TermInput(text.clone().into_bytes()));
            }
            Screen::Editor => {
                if let Some(ed) = self.state.editor.as_mut() {
                    for ch in text.chars() {
                        ed.insert(ch);
                    }
                }
            }
            _ => self.typing().push_str(&text),
        }
        self.state.pinyin.composing = rest;
        self.state.pinyin.page = 0;
        self.edits += 1;
        self.refresh();
        fx
    }

    /// 清掉正在打的拼音，不动已经落下的字。换页、换输入格时都叫它：半截拼音
    /// 不能跟着手指走进另一页（密码框、网址框会把汉字塞进去）。
    pub(super) fn clear_pinyin(&mut self) {
        self.state.pinyin.composing.clear();
        self.state.pinyin.page = 0;
    }

    /// 按下「切层」的键：符号 / 123 按第二下回字母，其余照它写的换。
    pub(super) fn press_layer(&mut self, shown: Layer) {
        let letters = if self.typing_chinese() || self.state.caps_lock { Layer::Shifted } else { Layer::Letters };
        self.state.layer = if shown == Layer::Letters || self.state.layer == shown { letters } else { shown };
    }

    /// 按 Shift：中文模式的键面一直大写（落下去仍是小写拼音）；其余页一次
    /// 性大写，400 毫秒内连点两下锁住大写，锁着时再点一下解锁。网址、路径
    /// 这些只落小写的页只切键面，不锁。
    pub(super) fn press_shift(&mut self, now: u64) {
        if self.typing_chinese() {
            self.state.caps_lock = false;
            self.shift_at = None;
            self.state.layer = Layer::Shifted;
            return;
        }
        if !self.takes_chinese() {
            let layer = &mut self.state.layer;
            *layer = if *layer == Layer::Shifted { Layer::Letters } else { Layer::Shifted };
            return;
        }
        if self.state.caps_lock {
            // 锁着大写时点一下 Shift：解锁，回小写。
            self.state.caps_lock = false;
            self.state.layer = Layer::Letters;
            self.shift_at = None;
        } else if self.state.layer == Layer::Shifted {
            // 已经亮着大写键面：够快就是第二下，锁住；慢了算重新点，退回小写。
            let quick = self.shift_at.is_some_and(|t| now.saturating_sub(t) <= SHIFT_LOCK_MS);
            if quick {
                self.state.caps_lock = true;
                self.state.layer = Layer::Shifted;
            } else {
                self.state.layer = Layer::Letters;
            }
            self.shift_at = None;
        } else {
            self.state.layer = Layer::Shifted;
            self.shift_at = Some(now);
        }
    }

    /// 终端与编辑器上，候选条那几枚与中文模式下的字母交给拼音处理；
    /// 英文模式的字母、空格、退格、回车仍按它们自己的意思走。
    fn pinyin_takes(&self, cap: Cap) -> bool {
        // 中文键盘摆着就攒串，不看 `pinyin.on`：终端与编辑器进来时它是 false，
        // 是用户按「中/英」摆出来的（2026-11-24）。
        let chinese = self.state.pinyin.on && self.takes_chinese();
        match cap {
            Cap::Pick(_) | Cap::Page(_) => true,
            // 中文模式下的字母攒成拼音串（大写只是键面）。
            Cap::Char(c) => chinese && c.is_ascii_lowercase(),
            // 有串的时候，空格是「选第一个」、回车是「落下」、⌫ 是「删一位」：
            // 这三枚不能被终端/编辑器自己吃掉，否则有候选也选不出来
            // （2026-11-24 用户报「打不出字」）。
            Cap::Space | Cap::Enter | Cap::Backspace => chinese && !self.state.pinyin.composing.is_empty(),
            _ => false,
        }
    }

    /// 这一页默认收不收汉字：决定「攒不攒拼音」。非中文页（密码、网址、路径）
    /// 里，26 键的字母照旧直接落进框；终端与编辑器按过「中/英」后攒的串照样
    /// 能打成中文（2026-11-24）。
    pub(super) fn takes_chinese(&self) -> bool {
        match self.screen() {
            Screen::Decrypt | Screen::WlanPassword | Screen::Fetch | Screen::WallpaperFolder => false,
            Screen::WlanAdd => matches!(self.state.adding.as_ref().map(|a| a.field), Some(Field::Name)),
            // IP、掩码、网关、DNS 都是数字与点，不攒拼音（2026-11-29）。
            Screen::WlanStatic => false,
            _ => true,
        }
    }

    /// 这一页此刻是不是按中文在输（输入法开着而且这一页收汉字）。
    pub(super) fn typing_chinese(&self) -> bool {
        self.state.pinyin.on && self.takes_chinese()
    }

    /// 这一页的 Shift 是不是真的大写：收汉字的页在英文模式下是；密码栏
    /// （锁屏混合密码、WLAN 密码）大小写敏感，也是。中文模式的拼音与
    /// 网址、路径这些页不上大写，只落小写字母。
    pub(super) fn shift_caps(&self) -> bool {
        match self.takes_chinese() {
            true => !self.typing_chinese(),
            false => self.takes_capital(),
        }
    }

    /// 这一页此刻收的是不是大小写敏感的密码：锁屏页、WLAN 的密码输入，
    /// 以及手动添加网络时停在密码那一格。
    pub(super) fn takes_capital(&self) -> bool {
        match self.screen() {
            Screen::Decrypt | Screen::WlanPassword => true,
            Screen::WlanAdd => self.state.adding.as_ref().is_some_and(|a| a.field == Field::Password),
            _ => false,
        }
    }

    /// 第一次用（设置里没有任何分栏）时，内置的「刷机与备份」只活在显示层；
    /// 用户一动它，就把它落进 state，之后按用户的来。
    pub(super) fn materialize_home(&mut self) {
        if self.state.home_sections.is_empty() && self.state.home_top.is_empty() && rest_is_default(&self.state.home_rest) {
            let l = self.state.lang;
            let (top, sections, rest) = factory(l);
            self.state.home_top = top;
            self.state.home_rest_at = Some(sections.len());
            self.state.home_sections = sections;
            self.state.home_rest = rest;
        }
    }

    /// 这一页的输入框。
    fn typing(&mut self) -> &mut String {
        match self.screen() {
            Screen::Search => &mut self.state.search,
            Screen::Decrypt => &mut self.state.code,
            Screen::Rename => match self.state.naming {
                Naming::Folder => &mut self.state.folder_name,
                Naming::Backup => &mut self.state.backup_name,
                Naming::Note => &mut self.state.backup_note,
                Naming::Entry => &mut self.state.new_name,
            },
            Screen::WlanPassword => &mut self.state.password,
            // 分组名、条目的名字、首页标题：各一个字符串。
            Screen::HomeSection => &mut self.state.section_name,
            Screen::EntryName => &mut self.state.entry_name,
            Screen::HomeTitle => &mut self.state.home_title_edit,
            Screen::Fetch => &mut self.state.fetch_url,
            // 壁纸文件夹页的路径（2026-11-29）。原来这里没有这一支，点输入框
            // 再按一个键就 panic 到 `has no text field`。
            Screen::WallpaperFolder => &mut self.state.wallpaper_dir_edit,
            Screen::WlanAdd => {
                let a = self.state.adding.as_mut().expect("the page adds a network");
                match a.field {
                    Field::Name => &mut a.name,
                    Field::Password => &mut self.state.password,
                    // 手动 IP 那四格不在这一页（2026-11-29）。
                    _ => &mut self.state.password,
                }
            }
            Screen::WlanStatic => match self.state.static_field {
                Field::Mask => &mut self.state.static_ip.mask,
                Field::Gateway => &mut self.state.static_ip.gateway,
                Field::Dns => &mut self.state.static_ip.dns,
                _ => &mut self.state.static_ip.address,
            },
            s => panic!("{s:?} has no text field"),
        }
    }

    /// A key of the on-screen keyboard. A capital lasts one letter; return
    /// opens the first result of a search, and runs a terminal's command.
    fn type_key(&mut self, cap: Cap, now: u64) -> Vec<Effect> {
        let (l, layer) = (self.state.lang, self.state.layer);
        // 上一页攒下的拼音串不跟着进非中文页（网址、密码、路径会把汉字落进框）。
        if !self.takes_chinese() && !self.state.pinyin.composing.is_empty() {
            self.clear_pinyin();
        }
        // 拼音条自己的三个键：切中英、翻页、选候选。
        match cap {
            Cap::Language => {
                let fx = self.take_pinyin(None, now);
                self.state.pinyin.on = !self.state.pinyin.on;
                if !self.state.pinyin.on {
                    // 切到英文：没选完的尾巴不再留在串里，下次开中文从头打。
                    self.clear_pinyin();
                }
                // 中文 26 键大写、英文 26 键小写（2026-11-24）。换语言时
                // 英文的大写锁定一并放掉。
                self.state.caps_lock = false;
                self.shift_at = None;
                self.state.layer = if self.state.pinyin.on { Layer::Shifted } else { Layer::Letters };
                self.edits += 1;
                self.refresh();
                return fx;
            }
            Cap::Page(step) => {
                let (_, pages) = self.state.pinyin_view();
                let at = self.state.pinyin.page.min(pages - 1) as i32 + step as i32;
                self.state.pinyin.page = at.clamp(0, pages as i32 - 1) as usize;
                self.refresh();
                return Vec::new();
            }
            Cap::Pick(k) => return self.take_pinyin(Some(k), now),
            _ => {}
        }
        // 中文模式下攒的是 26 键上的字母（大写只是键上的字），交给 `pinyin.rs`
        // 拼成串再问解码器；这一页不收汉字（密码、网址）就照旧直接落字母。
        let _ = l;
        let spelling = self.state.pinyin.on
            && self.takes_chinese()
            && matches!(cap, Cap::Char(c) if c.is_ascii_lowercase());
        match cap {
            Cap::Char(ch) if spelling => {
                self.state.pinyin.composing.push(ch.to_ascii_lowercase());
                self.state.pinyin.page = 0;
                self.edits += 1;
                self.refresh();
            }
            Cap::Char(ch) => {
                // 能上大写的页（收汉字页的英文模式、密码页）按 Shift 落真大写，
                // 一次一个，双击锁住的则一直大写、不回落小写层；中文模式的
                // 拼音和网址、路径这些页始终小写，不管状态里是哪一层。
                let shifted = self.state.layer == Layer::Shifted && self.shift_caps();
                self.typing().push(if shifted { ch.to_ascii_uppercase() } else { ch });
                self.edits += 1;
                if shifted && !self.state.caps_lock {
                    self.state.layer = Layer::Letters;
                }
            }
            // 空格先是「选第一个候选」，没有候选才落一个空格。
            Cap::Space if self.takes_chinese() && !self.state.pinyin.composing.is_empty() => return self.take_pinyin(None, now),
            Cap::Space => {
                self.typing().push(' ');
                self.edits += 1;
            }
            Cap::Backspace if self.takes_chinese() && !self.state.pinyin.composing.is_empty() => {
                self.state.pinyin.composing.pop();
                self.state.pinyin.page = 0;
                self.edits += 1;
                self.refresh();
            }
            Cap::Backspace => {
                self.typing().pop();
                self.edits += 1;
            }
            // 回车先把没选的拼音落下，不替人按到页面的按钮上。
            Cap::Enter if self.takes_chinese() && !self.state.pinyin.composing.is_empty() => return self.take_pinyin(None, now),
            Cap::Shift => self.press_shift(now),
            Cap::Show(layer) => self.press_layer(layer),
            // 拼音条的键在终端与编辑器上不画，落到这里就当没按。
            Cap::Pick(_) | Cap::Page(_) | Cap::Language => {}
            Cap::Enter => match self.screen() {
                // 键盘上的「搜索」就是搜索完了：列表本来就边打边筛，这一下把
                // 键盘收回去，整屏让给结果，手指才滚得动（2026-11-30）。键盘
                // 已经收着时（此时回车到不了）照旧开第一条。
                // 「搜索」键不收键盘：用户 2026-11-30 明确要「不要点击搜索回收
                // 键盘动作」。收键盘只走两条路 —— 手指上下划、点屏幕上没有控件
                // 的地方。回车恢复原来的意思：打开第一条结果。
                Screen::Search => match self.state.search_scope {
                    crate::app::SearchScope::Features => {
                        if let Some(first) = search::find_on(&self.state.search, l, &self.state.entry_names, |screen| self.state.offers(screen)).first() {
                            return self.act(Action::Open(first.screen), now);
                        }
                    }
                    scope => {
                        let query = self.state.search.trim().to_lowercase();
                        let Some(first) = self.first_match(scope, &query) else { return Vec::new() };
                        return match scope {
                            crate::app::SearchScope::Apps => self.act(Action::DataAppOpen(first), now),
                            _ => self.act(Action::ModuleOpen(first), now),
                        };
                    }
                },
                // Return starts the download, or stops the one under way.
                // 名字页上的回车就是那个「完成」。
                Screen::HomeSection => return self.act(Action::HomeSectionDone, now),
                Screen::EntryName => return self.act(Action::EntryNameDone, now),
                Screen::HomeTitle => return self.act(Action::HomeTitleDone, now),
                // 壁纸文件夹页上的回车就是那个「确认并读取」。
                Screen::WallpaperFolder => return self.act(Action::WallpaperDirDone, now),
                // 手动 IP 上的「应用」键就应用这组地址，不收键盘。
                Screen::WlanStatic => return self.act(Action::ApplyStatic, now),
                Screen::Fetch if self.fetching() => return self.act(Action::FetchStop, now),
                Screen::Fetch => return self.act(Action::FetchStart, now),
                Screen::Decrypt if self.state.code.is_empty() => self.say(l.pick(["请输入锁屏密码", "請輸入螢幕鎖定密碼", "Enter the screen lock"]), now),
                Screen::Decrypt => {
                    let code = std::mem::take(&mut self.state.code);
                    return self.unlock(code);
                }
                // A name the folder cannot take is turned down here, in
                // the user's words; an unchanged one leaves the page.
                Screen::Rename if self.state.naming != Naming::Entry => return self.act(Action::NameDone, now),
                Screen::Rename => {
                    let name = self.state.new_name.clone();
                    let current = &self.state.file.as_ref().expect("the file page shows an entry").name;
                    let taken = self.state.files.entries.as_ref().is_ok_and(|entries| entries.iter().any(|e| e.name == name));
                    match name.as_str() {
                        "" => self.say(l.pick(["请输入名称", "請輸入名稱", "Enter a name"]), now),
                        "." | ".." => self.say(l.pick(["名称不能为\".\"或\"..\"", "名稱不能是「.」或「..」", "A name can't be “.” or “..”"]), now),
                        _ if name.contains('/') => self.say(l.pick(["名称不能包含\"/\"", "名稱不能包含「/」", "A name can't hold “/”"]), now),
                        _ if name == *current => return self.back(now),
                        _ if taken => self.say_taken(now),
                        _ => return vec![Effect::Rename { path: self.entry_path(), name }],
                    }
                }
                // A password the network's protection cannot take is turned
                // down here; one it can goes, and the WLAN page shows how
                // joining goes.
                Screen::WlanPassword => {
                    let network = self.state.joining.clone().expect("the password page is for a network");
                    match refused(l, network.security, &self.state.password) {
                        Some(why) => self.say(why, now),
                        None => {
                            let password = Secret(std::mem::take(&mut self.state.password));
                            let mut fx = self.back(now);
                            fx.push(Effect::JoinWlan { ssid: network.ssid, name: network.name, security: network.security, password });
                            return fx;
                        }
                    }
                }
                // So is a name no network can have; the keyboard then types
                // into the field turned down.
                Screen::WlanAdd => {
                    let a = self.state.adding.as_mut().expect("the page adds a network");
                    let (field, why) = match a.name.len() {
                        0 => (Field::Name, Some(l.pick(["请输入网络名称", "請輸入網路名稱", "Enter the network's name"]).to_string())),
                        n if n > SSID_MAX => (
                            Field::Name,
                            Some(tr!(l, "网络名称不能超过 {SSID_MAX} 个字符", "網路名稱不能超過 {SSID_MAX} 個字元", "A network's name can't be over {SSID_MAX} characters")),
                        ),
                        _ if a.security.password() => (Field::Password, refused(l, a.security, &self.state.password).map(str::to_string)),
                        _ => (Field::Name, None),
                    };
                    match why {
                        Some(why) => {
                            if a.field != field {
                                a.field = field;
                                self.refresh();
                            }
                            self.say(&why, now)
                        }
                        None => {
                            let (name, security) = (a.name.clone(), a.security);
                            let password = match security.password() {
                                true => Secret(std::mem::take(&mut self.state.password)),
                                false => Secret::default(),
                            };
                            let mut fx = self.back(now);
                            fx.push(Effect::JoinWlan { ssid: name.clone().into_bytes(), name, security, password });
                            return fx;
                        }
                    }
                }
                other => unreachable!("{other:?} shows no keyboard"),
            },
        }
        // What is typed shows above the keyboard, which stays as it was
        // while its keys do.
        if matches!(cap, Cap::Char(_) | Cap::Space | Cap::Backspace) && self.state.layer == layer {
            let t = self.theme();
            self.refresh_rows(0, (t.m.h as f32 - widgets::keyboard_height(&t)).floor() as u32);
        } else {
            self.refresh();
        }
        // 壁纸文件夹页：路径一边打一边列（2026-11-29）。
        if matches!(cap, Cap::Char(_) | Cap::Space | Cap::Backspace) {
            self.wallpaper_dir_typed()
        } else {
            Vec::new()
        }
    }

    /// 壁纸文件夹页路径一改就自动列一遍，省掉那次「完成」（2026-11-29）。
    /// 只认绝对路径里带一层子目录的写法，免得每敲一个字符都去 FUSE 上白跑。
    pub(super) fn wallpaper_dir_typed(&mut self) -> Vec<Effect> {
        if self.screen() != Screen::WallpaperFolder {
            return Vec::new();
        }
        let dir = self.state.wallpaper_dir_edit.trim().to_string();
        if !dir.starts_with('/') || dir.matches('/').count() < 2 {
            return Vec::new();
        }
        if self.state.wallpaper_dir == dir {
            return Vec::new();
        }
        self.state.wallpaper_dir = dir;
        self.state.wallpaper_dir_files.clear();
        self.state.wallpaper_dir_note = None;
        self.refresh();
        vec![Effect::ListWallpapers]
    }

    /// What a swipe-to-confirm control slid to its end does.
    /// 在线那一版不比装着的旧吗：旧就拦下，一个字节都不写。
    fn root_would_downgrade(&self, magisk: bool) -> bool {
        let (installed, online) = if magisk {
            let installed = self.state.magisk.as_ref().and_then(|r| r.as_ref().ok()).and_then(|st| st.version.clone());
            (installed, self.state.latest_magisk.clone())
        } else {
            let installed = self.state.kernel_su.as_ref().and_then(|r| r.as_ref().ok()).and_then(|st| st.version.clone());
            (installed, self.state.latest_kernelsu.clone())
        };
        matches!(is_newer(installed.as_deref(), online.as_deref()), Some(false))
    }

    /// 手指把滑块从底滑回左端（没滑完）：对正在写的 Root 就是取消。
    pub(super) fn unconfirmed(&mut self, which: Confirm, _now: u64) -> Vec<Effect> {
        let running = |job: Option<&KernelSuJob>| job.is_some_and(|j| j.outcome.is_none());
        match which {
            Confirm::KernelSu if running(self.state.kernel_su_job.as_ref()) => vec![Effect::CancelRoot { magisk: false }],
            Confirm::Magisk if running(self.state.magisk_job.as_ref()) => vec![Effect::CancelRoot { magisk: true }],
            _ => Vec::new(),
        }
    }

    pub(super) fn confirmed(&mut self, which: Confirm, now: u64) -> Vec<Effect> {
        let (l, mut fx) = (self.state.lang, Vec::new());
        // Every slider taken across is answered with a click of the motor,
        // whatever it was asking: the finger is told the question was taken
        // without looking at the page it was taken on.
        if self.state.vibrate {
            fx.push(Effect::Haptic);
        }
        match which {
            Confirm::Avb => {
                if let Some((verity, verification)) = self.state.avb_pending.take() {
                    fx.push(Effect::AvbSet(verity, verification));
                }
            }
            // 把 KMI 写进当前槽：先确认 data 已开、没在写、已解锁、在线的不比
            // 装着的旧，才真的开始（只升不降，2026-11-26）。
            Confirm::KernelSu => {
                if self.state.data != Data::Open {
                    self.say(l.pick(["内部存储未打开，请先解密 data。", "內部儲存未開啟，請先解密 data。", "Internal storage is not open; decrypt data first."]), now);
                } else if self.state.kernel_su_job.as_ref().is_some_and(|j| j.outcome.is_none()) {
                    self.say(l.pick(["正在写入 KernelSU，请等待完成。", "正在寫入 KernelSU，請等待完成。", "Writing KernelSU; wait for it to finish."]), now);
                } else if self.state.kernel_su.as_ref().and_then(|r| r.as_ref().ok()).is_some_and(|st| !st.unlocked) {
                    self.say(l.pick(["已锁定", "已鎖定", "Locked"]), now);
                } else if self.root_would_downgrade(false) {
                    self.say(l.pick(["已是最新，不降级", "已是最新，不降級", "Already the newest; not downgraded"]), now);
                } else {
                    let kmi = self.kernel_su_kmi().map(|row| row.id.clone()).unwrap_or_default();
                    let module = self.state.kernel_su_ko.take();
                    self.kernel_su_started();
                    self.state.confirm = 1.0;
                    fx.push(Effect::InstallKernelSu { kmi, module });
                }
            }
            // 把 Magisk 写进当前槽：同一套前置检查。
            Confirm::Magisk => {
                if self.state.data != Data::Open {
                    self.say(l.pick(["内部存储未打开，请先解密 data。", "內部儲存未開啟，請先解密 data。", "Internal storage is not open; decrypt data first."]), now);
                } else if self.state.magisk_job.as_ref().is_some_and(|j| j.outcome.is_none()) {
                    self.say(l.pick(["正在写入 Magisk，请等待完成。", "正在寫入 Magisk，請等待完成。", "Writing Magisk; wait for it to finish."]), now);
                } else if self.state.magisk.as_ref().and_then(|r| r.as_ref().ok()).is_some_and(|st| !st.unlocked) {
                    self.say(l.pick(["已锁定", "已鎖定", "Locked"]), now);
                } else if self.root_would_downgrade(true) {
                    self.say(l.pick(["已是最新，不降级", "已是最新，不降級", "Already the newest; not downgraded"]), now);
                } else {
                    self.magisk_started();
                    self.state.confirm = 1.0;
                    fx.push(Effect::InstallMagisk);
                }
            }
            // 写回一份旧 vbmeta：没选中就什么都不做，选了就把路径交出去。
            Confirm::Vbmeta => {
                let chosen = self.state.vbmeta_choice.and_then(|k| {
                    self.state.vbmeta_kept.as_ref().and_then(|kept| kept.as_ref().ok()).and_then(|list| list.get(k))
                });
                if let Some(kept) = chosen {
                    fx.push(Effect::VbmetaPutBack(kept.path.clone()));
                }
            }
            // 写回一份镜像：没选中就什么都不做；写之前那一份会被整份核对。
            Confirm::ImageRestore => {
                if let Some(copy) = self.image_chosen() {
                    fx.push(Effect::RestoreImage {
                        place: self.state.backup_to,
                        file: copy.file.clone(),
                        partition: copy.partition.clone(),
                        sha256: copy.sha256.clone(),
                    });
                }
            }
            Confirm::ImageDelete => {
                if let Some(copy) = self.image_chosen() {
                    fx.push(Effect::DeleteImageBackup { place: self.state.backup_to, file: copy.file.clone() });
                }
            }
            Confirm::Reboot => fx.push(Effect::Reboot(TARGETS[self.state.reboot])),
            Confirm::Shutdown => fx.push(Effect::Reboot(Target::PowerOff)),
            // The slider taken across: the lock is kept from now on. The risk
            // is asked again the next time it is turned on.
            Confirm::KeepLock => {
                self.state.asking_remember = false;
                self.state.remember = true;
                self.refresh();
                fx.push(Effect::Remember(true));
            }
            Confirm::Wipe => {
                let chosen: Vec<Wipe> = WIPES.iter().zip(self.state.wipe).filter(|(_, on)| *on).map(|(&w, _)| w).collect();
                match chosen.is_empty() {
                    true => self.say(l.pick(["请选择要清除的内容", "請選擇要清除的內容", "Choose what to wipe"]), now),
                    // 全部数据走恢复出厂设置那一条：保留什么由页面上的选择定（0.6.1）。
                    false if chosen.contains(&Wipe::All) => {
                        fx.push(Effect::FactoryReset { keep: self.state.wipe_keep, systems: self.state.keep_systems, asked: false })
                    }
                    false => fx.push(Effect::Wipe { chosen, keep_backups: self.state.keep_backups }),
                }
            }
            Confirm::Install | Confirm::InstallWipe => {
                if let Install::Confirming { version, .. } = &self.state.install {
                    self.state.install = Install::Updating { version: version.clone(), stage: None, overwriting: false };
                    fx.push(Effect::Install);
                    self.refresh();
                }
            }
            Confirm::RunScript => {
                if self.state.install == Install::ConfirmingScript {
                    self.state.install = Install::Scripting { stage: None, running: false };
                    fx.push(Effect::Install);
                    self.refresh();
                }
            }
            // 模块的滑条：滑过之后才真的把它解进 /data/adb/modules。
            // 模块不进 installer 那套流程（它的 update-binary 是给 Magisk
            // 跑的），所以这里直接干，但页面先停在进度上（2026-12-12）。
            Confirm::InstallModule => {
                if let Install::ConfirmingModule { id, .. } = &self.state.install {
                    let id = id.clone();
                    let Some(zip) = self.state.module_zip.clone() else { return Vec::new() };
                    self.state.install = Install::Moduleing { id, step: None, done: 0, total: 0 };
                    fx.push(Effect::InstallModule(zip));
                    self.refresh();
                }
            }
            Confirm::Backup => {
                let s = &self.state;
                let refused = if !s.backup.contains(&true) {
                    Some(["请选择要备份的内容", "請選擇要備份的內容", "Choose what to back up"])
                } else if s.backup[2] && s.data != Data::Open {
                    Some(["备份 data 分区需先完成「解密」", "備份 data 分割區需先完成「解密」", "Decrypt before backing up the data partition"])
                } else if s.place_open(s.backup_to) {
                    None
                } else {
                    Some(match (s.backup_to, &s.usb_drive) {
                        (Place::Storage, _) if s.data == Data::Erased => DATA_ERASED,
                        (Place::Storage, _) => DECRYPT_FIRST,
                        (Place::UsbDrive, Some(UsbDrive::Unreadable(_))) => USB_DRIVE_UNREADABLE,
                        (Place::UsbDrive, _) => USB_DRIVE_WANTED,
                    })
                };
                let named = s.backup_name.trim().to_string();
                let noted = s.backup_note.trim().to_string();
                let backup = Effect::Backup {
                    parts: s.backup,
                    place: s.backup_to,
                    compress: s.compress,
                    verify: s.verify,
                    name: (!named.is_empty()).then_some(named),
                    note: (!noted.is_empty()).then_some(noted),
                };
                match refused {
                    Some(why) => self.say(l.pick(why), now),
                    None => fx.push(backup),
                }
            }
            Confirm::Restore => {
                let (entry, parts) = self.state.restore.as_ref().expect("the restore page shows a backup");
                let restore = Effect::Restore { place: entry.place, name: entry.name.clone(), parts: *parts };
                if !parts.contains(&true) {
                    self.say(l.pick(["请选择要恢复的内容", "請選擇要還原的內容", "Choose what to restore"]), now);
                } else if parts[2] && self.state.data != Data::Open {
                    self.say(l.pick(["恢复 data 分区需先完成「解密」", "還原 data 分割區需先完成「解密」", "Decrypt before restoring the data partition"]), now);
                } else {
                    fx.push(restore);
                }
            }
            Confirm::DeleteBackup => {
                let (entry, _) = self.state.restore.as_ref().expect("the restore page shows a backup");
                fx.push(Effect::DeleteBackup { place: entry.place, name: entry.name.clone() });
            }
            // 切槽：滑过确认条就切到「下次启动」显示的那一格，切完直接重启回
            // 系统。切了不重启等于没切，用户还得再点一次重启（2026-12-12 用户提的）。
            // 页面上没点选时，「下次启动」那格就是 boot control 记的 active，照样
            // 切过去重启 —— 以前这里只看 next_slot，没点选就只弹一句「下次已从
            // 槽位 X 启动」，用户滑满整条却什么都没发生、还得手动重启（2026-12-12
            // 用户报的）。
            Confirm::Slot => match &self.state.boot_slots {
                Some(Ok(slots)) => {
                    let target = self.state.next_slot.unwrap_or(slots.active);
                    fx.push(Effect::SetSlot(target));
                    fx.push(Effect::Reboot(Target::System));
                }
                _ => self.say(l.pick(["无法读取启动槽位", "無法讀取啟動槽位", "Couldn't read the boot slots"]), now),
            },
            Confirm::FactoryReset => fx.push(Effect::FactoryReset { keep: Keep::Nothing, systems: false, asked: true }),
            Confirm::Merge => {
                if matches!(self.state.update, Standing::Waiting | Standing::Failed(_)) {
                    self.state.update = Standing::Merging(0.0);
                    self.refresh();
                    fx.push(Effect::Merge);
                }
            }
            // An update that would not merge is given up here, so that the
            // phone starts from its own partitions rather than coming back
            // to the recovery at every restart (2026-11-20).
            Confirm::GiveUp => {
                if matches!(self.state.update, Standing::Failed(_)) {
                    fx.push(Effect::GiveUp);
                }
            }
            Confirm::DeleteApp => {
                if let Some(k) = self.state.app_confirm.take()
                    && let Some(Ok(list)) = &self.state.apps
                        && let Some(a) = list.get(k) {
                            fx.push(Effect::DataAppRemove(a.package.clone(), a.dir.clone()));
                        }
                self.refresh();
            }
            Confirm::DeleteModule => {
                if let Some(k) = self.state.module_confirm.take()
                    && let Some(Ok(list)) = &self.state.modules
                        && let Some(m) = list.get(k) {
                            fx.push(Effect::ModuleRemove(m.id.clone(), !m.removing));
                        }
                self.refresh();
            }
            Confirm::DeleteEntry => match self.state.asking_many.take() {
                Some(paths) => {
                    self.state.choosing = false;
                    self.state.chosen.clear();
                    self.refresh();
                    fx.push(Effect::DeleteMany(paths));
                }
                None => fx.push(Effect::Delete(self.entry_path())),
            },
            // The partition has to be open; whether its users have unlocked
            // their own files makes no difference.
            Confirm::Relabel => match self.state.data {
                Data::Open | Data::Locked { .. } => fx.push(Effect::Relabel),
                Data::Opening => self.say(l.pick(DATA_OPENING), now),
                Data::Erased => self.say(l.pick(DATA_ERASED), now),
                Data::Closed | Data::Failed(_) => {
                    self.say(l.pick(["请先在「解密」中打开 data 分区", "請先在「解密」中開啟 data 分割區", "Open the data partition in Decrypt first"]), now)
                }
            },
            // The data partition is reached through its own key whether or
            // not it is open, but not while it is being opened or erased.
            Confirm::Filesystem => {
                let row = self.fs_row().expect("the page of a partition shows one that was read");
                let data = row.name == DATA_PARTITION;
                match (&self.state.fs_action, &self.state.data) {
                    (_, Data::Opening) if data => self.say(l.pick(DATA_OPENING), now),
                    (FsAction::Repair, Data::Erased) if data => self.say(l.pick(DATA_ERASED), now),
                    (action, _) => fx.push(Effect::Filesystem { name: row.name.clone(), action: action.clone() }),
                }
            }
            Confirm::Flash => {
                if let Install::Choosing(choice) = &self.state.install {
                    let partition = choice.partitions[choice.partition];
                    fx.push(Effect::Flash { partition, pick: choice.pick });
                    self.state.install = Install::Flashing { partition, stage: None };
                    self.refresh();
                }
            }
            Confirm::SwitchSystem => {
                if let (Some(Ok(systems)), Some(pick)) = (&self.state.systems, self.state.system_pick)
                    && pick != starting(systems)
                {
                    fx.push(Effect::SwitchSystem(pick));
                    self.state.systems_work = Some(SystemsWork::Switching(pick));
                    self.state.system_pick = None;
                    self.refresh();
                }
            }
            Confirm::RemoveSystem => {
                fx.push(Effect::RemoveSystem);
                self.state.systems_work = Some(SystemsWork::Removing);
                self.state.asking_delete = false;
                self.state.system_pick = None;
                self.refresh();
            }
            Confirm::InstallSystem => {
                if let Install::SystemChoosing(choice) = &self.state.install {
                    fx.push(Effect::InstallSystem { size: choice.sizes[choice.size] });
                    self.state.install = Install::Systeming { name: choice.name.clone(), stage: None };
                    self.refresh();
                }
            }
        }
        fx
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::testing::*;

    /// 「首页分组展开」不是「一下全摊开」：开着 = 记住上次的样子，关掉 = 每次
    /// 起来全折起（2026-11-28 用户纠正的）。
    #[test]
    fn the_home_open_switch_is_about_remembering_not_expanding() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Home, &f, &i);
        app.materialize_home();
        app.state.home_sections[2].collapsed = true;
        app.state.home_sections[3].collapsed = true;
        app.act(Action::Toggle(Switch::HomeOpen), 0);
        assert!(!app.state.home_keep_open, "点一下只是把「记住」关掉");
        assert!(app.state.home_sections[2].collapsed, "当前展开状态不动");
        let text = app.settings().text();
        let read = crate::settings::Settings::read(&text).expect("读得回来");
        let mut again = App::new(Screen::Home, W, H, PPD);
        again.take_settings(Some(&read), Some(Lang::Hans));
        assert!(again.state.home_sections.iter().all(|sec| sec.collapsed), "不记住就全折起");
        app.act(Action::Toggle(Switch::HomeOpen), 0);
        let text = app.settings().text();
        let read = crate::settings::Settings::read(&text).expect("读得回来");
        let mut again = App::new(Screen::Home, W, H, PPD);
        again.take_settings(Some(&read), Some(Lang::Hans));
        assert!(!again.state.home_sections[0].collapsed, "第 1 栏本来就没折");
        assert!(again.state.home_sections[2].collapsed, "第 3 栏照旧折着");
        assert!(again.state.home_sections[3].collapsed, "第 4 栏照旧折着");
        // 入口只有一处：排序页「新建分组」下面那一行（设置页与首页条目都没有了）。
        let mut order = App::new(Screen::HomeOrder, W, H, PPD);
        order.materialize_home();
        let hits = order.frame(&f, &i).hits.clone();
        assert!(hits.iter().any(|h| h.action == Action::Toggle(Switch::HomeOpen)), "排序页里有这一行");
    }

    /// 勾中一条分区：它下面多出「导出」那一行，页面顺势往下挪一行，别让它
    /// 落在屏幕外面（2026-11-28 用户提的）。
    #[test]
    fn picking_a_partition_brings_the_export_row_into_view() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Partitions, &f, &i);
        let rows: Vec<(String, u64)> = (0..166).map(|k| (format!("part{k}"), 1024)).collect();
        app.state.partitions = Some(Ok(rows));
        app.refresh();
        app.scroll_to_y(app.max_scroll());
        let before = app.scroll_y();
        let frame = app.frame(&f, &i);
        assert!(frame.hits.iter().any(|h| h.action == Action::DumpNow) == false, "还没选中，没有导出行");
        app.act(Action::PickDump(165), 0);
        let after = app.scroll_y();
        assert!(after > before, "选中最下面那条，页面往下让一行，导出行才看得见");
        let theme = app.theme();
        let frame = app.frame(&f, &i);
        let hit = frame.hits.iter().find(|h| h.action == Action::DumpNow).expect("选完有导出行");
        assert!(hit.rect.y < frame.height(&theme), "导出行在页面范围内");
    }

    /// 分区表是虚拟长列表：一百六十多条一路滑到底，没有翻页按钮。
    #[test]
    fn the_partition_list_runs_to_the_last_row_without_pages() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Partitions, &f, &i);
        let rows: Vec<(String, u64)> = (0..166).map(|k| (format!("part{k}"), 1024)).collect();
        app.state.partitions = Some(Ok(rows));
        app.refresh();
        let frame = app.frame(&f, &i);
        let band = frame.rows.as_ref().expect("分区表按长列表画");
        assert_eq!(band.count(), 166, "每一行都在列表里");
        assert!(band.bottom() > 166.0 * 100.0, "列表比画布长得多，靠滚动到底");
        assert!(frame.canvas.h < band.bottom() as u32, "画布只画到列表开头，不整页铺");
    }

    /// 从「其他」里长按拎一条拖到最上面（「单独放在首页」那一段），松手它
    /// 就该在顶置里，而不是掉进第一栏（2026-11-28 用户报的那条）。
    #[test]
    fn dragging_an_entry_onto_the_top_zone_puts_it_there() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::HomeOrder, &f, &i);
        app.materialize_home();
        let entry = Entry::Tasks;
        let at = app.frame(&f, &i).hits.iter().find(|h| h.action == Action::HomePick(entry)).map(|h| h.rect).expect("任务那一行");
        let (x, y) = at.centre();
        app.touch(Touch::Down(x, y), &f, 0);
        app.tick(600);
        // 拖到第一行上面：那里是「单独放在首页」那一段。
        // 拖到第一行上面去（「单独放在首页」那一段）。
        let first = app.frame(&f, &i).hits.iter().filter(|h| matches!(h.action, Action::HomePick(_))).map(|h| h.rect.y).fold(f32::MAX, f32::min);
        app.touch(Touch::Move(x, first - at.h * 0.5), &f, 700);
        app.touch(Touch::Up, &f, 800);
        assert_eq!(app.state.home_top.first(), Some(&entry), "拎到最上面就进顶置");
        assert!(!app.state.home_rest.contains(&entry), "不再留在「其他」里");
    }

    /// 长按往下一格：它和下一行换位置。
    #[test]
    fn dragging_down_swaps_with_the_row_below() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::HomeOrder, &f, &i);
        app.materialize_home();
        let rest = app.state.home_rest.clone();
        let entry = rest[0];
        let below = rest[1];
        let at = app.frame(&f, &i).hits.iter().find(|h| h.action == Action::HomePick(entry)).map(|h| h.rect).expect("第一行");
        let (x, y) = at.centre();
        app.touch(Touch::Down(x, y), &f, 0);
        app.tick(600);
        app.touch(Touch::Move(x, y + at.h * 1.2), &f, 700);
        app.touch(Touch::Up, &f, 800);
        let rest = &app.state.home_rest;
        let (a, b) = (rest.iter().position(|e| *e == entry).unwrap(), rest.iter().position(|e| *e == below).unwrap());
        assert!(a > b, "往下拖一格，它就排到原来下面那条的后面");
    }

    /// 拖到某一行上面：它顶掉那一格，那一行往后让（用户 2026-11-28 报的
    /// 「拖到充电设置上面，结果跑到它下面」）。
    #[test]
    fn dragging_onto_a_row_takes_its_place_not_the_one_below() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::HomeOrder, &f, &i);
        app.materialize_home();
        let entries = app.state.home_sections[0].entries.clone();
        assert!(entries.len() >= 2, "第一栏得有两条才试得了");
        let (onto, drag) = (entries[0], entries[1]);
        let at = app.frame(&f, &i).hits.iter().find(|h| h.action == Action::HomePick(drag)).map(|h| h.rect).expect("拖的那一行");
        let over = app.frame(&f, &i).hits.iter().find(|h| h.action == Action::HomePick(onto)).map(|h| h.rect).expect("落的那一行");
        let (x, y) = at.centre();
        app.touch(Touch::Down(x, y), &f, 0);
        app.tick(600);
        app.touch(Touch::Move(x, over.centre().1), &f, 700);
        app.touch(Touch::Up, &f, 800);
        let now = &app.state.home_sections[0].entries;
        assert_eq!(now.first(), Some(&drag), "它占了那一行原来的位置");
        assert_eq!(now.get(1), Some(&onto), "被顶掉的那条往后让一格");
    }

    /// 拖到整页最底下（最后一行再往下）：它落到最后一栏的末尾，成为最后一条。
    #[test]
    fn dragging_past_the_last_row_puts_it_at_the_very_bottom() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::HomeOrder, &f, &i);
        app.materialize_home();
        let entry = app.state.home_rest[0];
        let at = app.frame(&f, &i).hits.iter().find(|h| h.action == Action::HomePick(entry)).map(|h| h.rect).expect("第一行");
        let (x, y) = at.centre();
        app.touch(Touch::Down(x, y), &f, 0);
        app.tick(600);
        // 页面滚到最底，再把手指放到最后一行下面老远。
        app.scroll_to_y(app.max_scroll());
        let last = app
            .frame(&f, &i)
            .hits
            .iter()
            .filter(|h| matches!(h.action, Action::HomePick(_)))
            .map(|h| h.rect.y + h.rect.h)
            .fold(0.0_f32, f32::max);
        app.touch(Touch::Move(x, last - app.scroll_y() + 200.0), &f, 700);
        app.touch(Touch::Up, &f, 800);
        assert_eq!(app.state.home_rest.last(), Some(&entry), "最后一条就是它");
        assert_eq!(app.order_rows().last().map(|_| ()), Some(()), "整页最后一行不是它前面的那条");
    }

    #[test]
    fn search_finds_by_pinyin_typed_on_its_own_keyboard() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Search, &f, &i);
        type_text(&mut app, &f, &i, "bf");
        assert_eq!(app.state.search, "bf");
        let opens: Vec<Action> = app.frame(&f, &i).hits.iter().map(|h| h.action).filter(|a| matches!(a, Action::Open(_))).collect();
        assert_eq!(opens, [Action::Open(Screen::Backup)]);
        tap(&mut app, &f, &i, Action::Type(Cap::Backspace));
        assert_eq!(app.state.search, "b");
        tap(&mut app, &f, &i, Action::ClearSearch);
        assert_eq!(app.state.search, "");
        type_text(&mut app, &f, &i, "xpsj");
        // 键盘上的「搜索」不再收键盘（2026-11-30 用户要求），回车回到原来的
        // 意思：打开第一条结果。
        tap(&mut app, &f, &i, Action::Type(Cap::Enter));
        assert!(app.state.keys_up, "「搜索」不收键盘");
        assert_eq!(app.screen(), Screen::ScreenOff, "回车打开第一条结果");
        app.key(Key::Back, 0);
        assert_eq!(app.screen(), Screen::Search);
    }

    /// 搜索页的键盘不再一直摆着：进来先是整页列表，滚得动；点搜索框才叫出
    /// 键盘，按「搜索」又收回去（2026-11-30 用户报文件搜索页键盘挡住列表）。
    #[test]
    fn the_search_page_puts_its_keyboard_away_so_the_list_scrolls() {
        let (f, i) = (fonts(), info());
        let mut app = in_sdcard(&f, &i);
        app.state.search_scope = crate::app::SearchScope::Files;
        app.act(Action::SearchFiles, 0);
        assert!(!app.state.keys_up, "从文件管理进来不带键盘");
        let entries: Vec<FileRow> = (0..40).map(|k| entry(&format!("file{k:02}.txt"), FileKind::File)).collect();
        app.set_files("/sdcard".into(), Ok(entries), LISTED);
        app.frame(&f, &i);
        assert!(app.frame(&f, &i).canvas.h as f32 > H as f32, "四十行装不下一屏，页面比屏幕长");
        assert!(app.frame(&f, &i).hits.iter().all(|h| !matches!(h.action, Action::Type(_))), "没有键盘的命中");
        // 手指往上滑：页面滚起来。
        app.touch(Touch::Down(600.0, 2000.0), &f, 0);
        app.touch(Touch::Move(600.0, 1200.0), &f, 100);
        app.touch(Touch::Move(600.0, 900.0), &f, 200);
        app.touch(Touch::Up, &f, 300);
        assert!(app.top().1 > 0.0, "列表滚上去了");
        // 点搜索框把键盘叫出来：这一页又不滚了，直到按「搜索」收回去。
        app.touch(Touch::Down(600.0, 500.0), &f, 400);
        app.touch(Touch::Move(600.0, 1500.0), &f, 500);
        app.touch(Touch::Move(600.0, 2300.0), &f, 600);
        app.touch(Touch::Up, &f, 700);
        assert_eq!(app.top().1, 0.0, "滑回顶上看搜索框");
        tap(&mut app, &f, &i, Action::Keys(true));
        assert!(app.state.keys_up, "点框叫出键盘");
        assert!(app.frame(&f, &i).no_scroll, "键盘摆着时页面不跟着手指滚");
        // 收键盘：手指上下划一把，或点屏幕上没有控件的地方（2026-11-30）。
        tap(&mut app, &f, &i, Action::Keys(false));
        assert!(!app.state.keys_up, "收回去");
        assert!(!app.frame(&f, &i).no_scroll, "收起来又能滚");
    }

    /// 打开键盘后，点屏幕上没有控件的地方也把键盘收回去（2026-11-30 用户：
    /// 「点击屏幕任意位置，也会回收键盘」）。
    #[test]
    fn tapping_empty_space_puts_the_search_keyboard_away() {
        let (f, i) = (fonts(), info());
        let mut app = in_sdcard(&f, &i);
        app.state.search_scope = crate::app::SearchScope::Files;
        app.act(Action::SearchFiles, 0);
        let entries: Vec<FileRow> = (0..3).map(|k| entry(&format!("file{k}.txt"), FileKind::File)).collect();
        app.set_files("/sdcard".into(), Ok(entries), LISTED);
        app.frame(&f, &i);
        tap(&mut app, &f, &i, Action::Keys(true));
        assert!(app.state.keys_up, "点框叫出键盘");
        let last = app.frame(&f, &i).hits.iter().filter(|h| !matches!(h.action, Action::Type(_))).map(|h| h.rect.y + h.rect.h).fold(0.0_f32, f32::max);
        let y = (last + 120.0).min(H as f32 - 40.0);
        app.touch(Touch::Down(600.0, y), &f, 900);
        app.touch(Touch::Up, &f, 1000);
        assert!(!app.state.keys_up, "点空白收键盘");
        assert!(!app.frame(&f, &i).no_scroll, "收起来又能滚");
    }

    /// 中文 26 键：键上显示大写，按下去是小写字母，攒成拼音串；切到英文就是
    /// 小写 26 键。
    #[test]
    fn chinese_types_letters_while_the_keys_show_capitals() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Search, &f, &i);
        if !app.state.pinyin.on {
            app.act(Action::Type(Cap::Language), 0);
        }
        app.state.layer = Layer::Shifted;
        tap(&mut app, &f, &i, Action::Type(Cap::Char('n')));
        assert_eq!(app.state.pinyin.composing, "n", "26 键的字母攒成拼音");
        assert_eq!(app.state.layer, Layer::Shifted, "中文模式的键一直是大写");
        assert_eq!(app.state.search, "", "还没选词，框里不落字");
        tap(&mut app, &f, &i, Action::Type(Cap::Language));
        assert!(!app.state.pinyin.on, "切到英文");
        assert_eq!(app.state.layer, Layer::Letters, "英文是小写 26 键");
    }

    /// 中/英 那一枚在哪一页都管用：密码页以前把它当没按，切不过去。
    #[test]
    fn the_language_key_answers_on_a_page_that_takes_no_chinese() {
        let (f, i) = (fonts(), info());
        let screen = Screen::Fetch; // 网址页：以前这一页把中/英当没按
        let mut app = opened(screen, &f, &i);
        // 键盘收着时先点输入框叫出来（2026-11-30 起网址页进来不带键盘）。
        tap(&mut app, &f, &i, Action::Keys(true));
        let was_on = app.state.pinyin.on;
        tap(&mut app, &f, &i, Action::Type(Cap::Language));
        assert_ne!(app.state.pinyin.on, was_on, "中/英切得动");
        // 中文 26 键大写，英文 26 键小写（2026-11-24）。
        assert_eq!(app.state.layer, if app.state.pinyin.on { Layer::Shifted } else { Layer::Letters });
        tap(&mut app, &f, &i, Action::Type(Cap::Language));
        assert_eq!(app.state.pinyin.on, was_on, "再切就回来");
    }

    #[test]
    fn shift_makes_one_capital_and_the_layers_switch() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Search, &f, &i);
        tap(&mut app, &f, &i, Action::Type(Cap::Shift));
        type_text(&mut app, &f, &i, "ab");
        assert_eq!(app.state.search, "Ab");
        tap(&mut app, &f, &i, Action::Type(Cap::Show(Layer::Digits)));
        type_text(&mut app, &f, &i, "1");
        tap(&mut app, &f, &i, Action::Type(Cap::Show(Layer::Symbols)));
        type_text(&mut app, &f, &i, "|");
        tap(&mut app, &f, &i, Action::Type(Cap::Space));
        assert_eq!(app.state.search, "Ab1| ");
        tap(&mut app, &f, &i, Action::Type(Cap::Show(Layer::Letters)));
        assert_eq!(app.state.layer, Layer::Letters);
    }

    #[test]
    fn a_key_shows_held_down_while_touched() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Search, &f, &i);
        let (x, y) = spot(&mut app, &f, &i, Action::Type(Cap::Char('q')));
        app.touch(Touch::Down(x, y), &f, 0);
        assert_eq!(app.state.key_held(), Some(Cap::Char('q')));
        app.touch(Touch::Up, &f, 0);
        assert_eq!(app.state.held, None);
        assert_eq!(app.state.search, "q");
    }

    // ---- 首页分栏、改名、布局备份（2026-11-28，取自 v0.5.13）----------------

    /// 「其他」里文件管理那一行在不在：它进的是它自己那一页。
    fn files_rows(app: &mut App, f: &crate::font::Fonts, i: &skyward_info::DeviceInfo) -> usize {
        app.frame(f, i).hits.iter().filter(|h| h.action == Action::Open(Screen::Files)).count()
    }

    /// 一条不少：分组里、置顶里、与「其他」里加起来正好是全部条目。
    fn held_entries(app: &App) -> usize {
        app.state.home_top.len() + app.state.home_rest.len() + app.state.home_sections.iter().map(|s| s.entries.len()).sum::<usize>()
    }

    /// 「其他」里那条「任务」画出来没有（它只出现在出厂的「其他」里）。
    fn rest_rows(app: &mut App, f: &crate::font::Fonts, i: &skyward_info::DeviceInfo) -> usize {
        app.frame(f, i).hits.iter().filter(|h| h.action == Entry::Tasks.action()).count()
    }

    #[test]
    fn the_others_section_folds_and_unfolds_from_its_heading() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Home, &f, &i);
        assert!(rest_rows(&mut app, &f, &i) > 0, "「其他」展开着，那几条都在");
        tap(&mut app, &f, &i, Action::HomeFoldRest);
        assert!(app.state.home_rest_collapsed, "折起来了");
        assert_eq!(rest_rows(&mut app, &f, &i), 0, "折起来就只剩栏名");
        tap(&mut app, &f, &i, Action::HomeFoldRest);
        assert!(!app.state.home_rest_collapsed);
        assert!(rest_rows(&mut app, &f, &i) > 0, "再点一下又摊开");
    }

    #[test]
    fn a_new_section_takes_the_entries_it_is_given_and_a_deleted_one_gives_them_back() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::HomeOrder, &f, &i);
        // 第一次用：内置的「刷机与备份」只在显示层，动一下才落进 state。
        tap(&mut app, &f, &i, Action::HomePick(Entry::Files));
        assert_eq!(app.state.home_sections.len(), 4, "出厂那四栏落进了 state");
        assert!(!app.state.home_rest.contains(&Entry::Install), "落进去的条目不再留在「其他」");
        tap(&mut app, &f, &i, Action::HomeNewSection);
        assert_eq!(app.screen(), Screen::HomeSection, "新建一栏先给它起名字");
        app.state.section_name = "日常".into();
        tap(&mut app, &f, &i, Action::Type(Cap::Enter));
        let at = app.state.home_sections.len() - 1;
        assert_eq!(app.state.home_sections[at].name, "日常");
        // 新建完直接进它自己的页，好马上把条目收进来。
        assert_eq!(app.screen(), Screen::HomeSectionView);
        tap(&mut app, &f, &i, Action::HomeAdopt(Entry::Files));
        assert_eq!(app.state.home_sections[at].entries, vec![Entry::Files]);
        assert!(!app.state.home_rest.contains(&Entry::Files), "收进分组的条目不再留在「其他」");
        // 删掉这一栏：条目回到「其他」，一条不丢。
        tap(&mut app, &f, &i, Action::HomeDeleteSection(at));
        assert_eq!(app.state.home_sections.len(), at);
        assert!(app.state.home_rest.contains(&Entry::Files), "回到「其他」");
        assert_eq!(app.screen(), Screen::HomeOrder, "在二级页删的，退回去");
        assert_eq!(held_entries(&app), crate::app::default_rest().len(), "一条不少");
    }

    #[test]
    fn an_entry_picked_up_lands_where_it_is_put_down() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::HomeOrder, &f, &i);
        tap(&mut app, &f, &i, Action::HomePick(Entry::Files));
        assert_eq!(app.state.home_pick, Some(Entry::Files));
        tap(&mut app, &f, &i, Action::HomePlace(Entry::Wlan));
        // 无线网络在顶置，所以文件管理也落在顶置，就在它前面一格。
        let top = &app.state.home_top;
        let at_files = top.iter().position(|e| *e == Entry::Files).expect("文件管理在顶置");
        let at_wlan = top.iter().position(|e| *e == Entry::Wlan).expect("无线网络在顶置");
        assert_eq!(at_files + 1, at_wlan, "文件管理落在无线网络前面一格");
        assert!(app.state.home_pick.is_none(), "放下以后不再拎着");
        assert_eq!(held_entries(&app), crate::app::default_rest().len(), "拎来拎去不会把条目弄丢");
    }

    /// 名字页点输入框不该把整个恢复界面停掉：原来那里是 `expect`，一点就 panic
    /// （2026-11-28 修的闪退）。
    #[test]
    fn touching_the_field_on_a_name_page_leaves_the_page_standing() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::HomeOrder, &f, &i);
        tap(&mut app, &f, &i, Action::EntryRename(Entry::Files));
        assert_eq!(app.screen(), Screen::EntryName);
        tap(&mut app, &f, &i, Action::TypeInto(Field::Name));
        assert_eq!(app.screen(), Screen::EntryName, "点输入框什么也不该发生");
        app.state.entry_name = "我的文件".into();
        tap(&mut app, &f, &i, Action::Type(Cap::Enter));
        assert_eq!(app.state.entry_names.get("files").map(String::as_str), Some("我的文件"));
        assert_eq!(app.screen(), Screen::HomeOrder);
        // 留空就是回它自己的名字。
        tap(&mut app, &f, &i, Action::EntryRename(Entry::Files));
        app.state.entry_name.clear();
        tap(&mut app, &f, &i, Action::Type(Cap::Enter));
        assert!(app.state.entry_names.is_empty(), "名字清掉，回默认");
    }

    #[test]
    fn the_home_page_wears_the_name_it_was_given() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Home, &f, &i);
        let before = app.frame(&f, &i).title.to_string();
        tap(&mut app, &f, &i, Action::EditHomeTitle);
        assert_eq!(app.screen(), Screen::HomeTitle);
        tap(&mut app, &f, &i, Action::TypeInto(Field::Name));
        app.state.home_title_edit = "我的手机".into();
        tap(&mut app, &f, &i, Action::Type(Cap::Enter));
        assert_eq!(app.screen(), Screen::Home);
        assert_eq!(app.state.home_title, "我的手机");
        assert_eq!(app.frame(&f, &i).title.to_string(), "我的手机", "顶上那个大字跟着变");
        assert_ne!(before, "我的手机");
        // 留空就回到出厂那个字。
        tap(&mut app, &f, &i, Action::EditHomeTitle);
        app.state.home_title_edit.clear();
        tap(&mut app, &f, &i, Action::Type(Cap::Enter));
        assert_eq!(app.frame(&f, &i).title.to_string(), before);
    }

    #[test]
    fn the_layout_page_writes_reads_and_lays_one_over_the_pages() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Layout, &f, &i);
        assert_eq!(tap(&mut app, &f, &i, Action::ExportLayout), [Effect::ExportLayout]);
        app.layout_exported(Ok("/sdcard/Skyward/layout-20261128-1200.json".into()), 10);
        let file = crate::layout::File {
            path: "/sdcard/Skyward/layout-20261128-1200.json".into(),
            name: "layout-20261128-1200.json".into(),
            bytes: 512,
        };
        app.layouts_listed(Ok(vec![file.clone()]), 20);
        assert_eq!(
            tap(&mut app, &f, &i, Action::ImportLayout(0)),
            [Effect::ImportLayout { path: file.path.clone() }],
            "点存储里那一条就按它改"
        );
        // 导入：文件里那一份按上去。
        let mut held = crate::app::State::default();
        held.home_title = "槑".into();
        held.tiles = vec![crate::app::Tile::Wlan, crate::app::Tile::Layout];
        let text = crate::layout::Layout::of(&held).to_json();
        crate::layout::Layout::from_json(&text).expect("reads").apply(&mut app.state);
        assert_eq!(app.state.home_title, "槑");
        assert_eq!(app.state.tiles, vec![crate::app::Tile::Wlan, crate::app::Tile::Layout]);
    }

    #[test]
    fn the_browse_page_lists_the_folder_it_is_shown() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Layout, &f, &i);
        tap(&mut app, &f, &i, Action::LayoutBrowseImport);
        assert_eq!(app.screen(), Screen::LayoutBrowse);
        assert_eq!(app.state.layout_dir.path, "/sdcard/Skyward", "导入从存储的 Skyward 文件夹起");
        // 运行时把目录读回来：落在这一页自己那一格，不是文件管理的。
        let folder = crate::app::FileRow {
            name: "子目录".into(),
            kind: crate::app::FileKind::Folder { items: None },
            size: 0,
            modified: 0,
            mode: 0o040755,
            uid: 0,
            gid: 0,
        };
        let file = crate::app::FileRow {
            name: "layout-20261128-1200.json".into(),
            kind: crate::app::FileKind::File,
            size: 512,
            modified: 0,
            mode: 0o100644,
            uid: 0,
            gid: 0,
        };
        app.set_files("/sdcard/Skyward".into(), Ok(vec![folder, file]), 0);
        assert!(app.state.files.entries.as_ref().is_ok_and(|v| v.is_empty()), "文件管理那一格没被写进来");
        assert_eq!(app.state.layout_dir.entries.as_ref().map(|v| v.len()), Ok(2), "这一页读到了");
        assert_eq!(
            tap(&mut app, &f, &i, Action::LayoutPick(0)),
            [Effect::ImportLayout { path: "/sdcard/Skyward/layout-20261128-1200.json".into() }],
            "点那条 .json 就按它改"
        );
        assert_eq!(tap(&mut app, &f, &i, Action::LayoutUp), [Effect::ReadDir("/sdcard".into())], "上一层");
    }
}
