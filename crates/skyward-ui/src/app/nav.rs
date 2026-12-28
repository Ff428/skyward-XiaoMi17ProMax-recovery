//! Going from page to page: one opened over another, gone back from, and
//! what each asks of the runtime as it opens.

use super::*;

/// What going back is told while work that can be stopped goes on.
const WAIT_OR_STOP: Text = ["请等待完成或停止后再返回", "請等待完成或停止後再返回", "Wait for it to finish, or stop it, before going back"];

impl App {
    /// Open `screen` over the page shown, sliding in over it.
    pub(super) fn open(&mut self, screen: Screen) {
        // 终端和搜索页一样：进去先给整屏内容，点一下屏幕才叫键盘，手指上下
        // 划一把又收回去（2026-11-30 用户要求）。
        if matches!(screen, Screen::Terminal | Screen::WlanAdd | Screen::Fetch | Screen::WlanStatic) {
            self.state.keys_up = false;
        }
        self.leave(false);
        self.push(screen);
    }

    pub(super) fn push(&mut self, screen: Screen) {
        // 换页时没选完的拼音不跟着走：到另一页可能没有输入框，或是不收汉字的
        // 密码框、网址框（2026-12-15 真机：半截拼音在网址框里被空格选成汉字）。
        self.clear_pinyin();
        // 英文的大写锁定不跟着换页走，免得下一页一出来就是大写。
        self.state.caps_lock = false;
        self.shift_at = None;
        self.stack.push((screen, 0.0, Focus::Unset));
        self.settle_page();
        self.refresh();
    }

    /// The page shown gives way to another, opened over it or, `back`, gone
    /// back to under it: draw it as it last showed, to slide away. Changes
    /// made before the slide's first frame keep the page that showed; a
    /// page rendered anew since it last showed gives way at once.
    pub(super) fn leave(&mut self, back: bool) {
        if let Some(turn) = self.turn.as_mut().filter(|t| t.spring.is_none()) {
            turn.back = back;
            return;
        }
        self.end_turn();
        let Some(view) = self.shown.take() else { return };
        let mut left = self.backdrop.take().unwrap_or_else(|| Canvas::new(self.w, self.h));
        // 要滑走的那一页先自己铺一遍底（壁纸 + 前景薄纱）：页面本身不带底色，
        // 不铺的话它整页都是透明的，滑过去时对面那一页的空白处会把它的内容
        // 透出来 —— 真机上就是「两页的字叠在一起」的重影（2026-11-29）。
        self.paint_backdrop(&mut left);
        // The `<` comes up with the finger, before its page goes.
        let view = View { pressing: None, ..view };
        let t = self.theme();
        // The page left is drawn as it last showed, from its frame. A page
        // whose frame has been let go — the decrypt page turns its ring by
        // drawing itself anew every turn — has nothing to draw: the blank it
        // was laid out on goes instead of it, rather than the turn panicking
        // and the page never leaving (2026-11-19).
        match self.frame.is_some() && self.titles.is_some() {
            true => self.paint_page(&mut left, &t, None, &view),
            false => left.fill_rect(0.0, 0.0, self.w as f32, self.h as f32, t.pal.bg),
        }
        // A page left within the first frames of sliding in, before it was
        // drawn across, shows its colour where it was not drawn yet.
        if let Some(fr) = self.frame.as_ref().filter(|_| self.cols < self.w) {
            left.fill_rect(self.cols as f32, 0.0, (self.w - self.cols) as f32, self.h as f32, fr.bg);
        }
        self.turn = Some(Turn { back, left, spring: None });
        self.dirty = true;
    }

    /// Set the home page's search bar moving up to the search page's field,
    /// or back down, before the page changes: from where a move not yet
    /// done has it, at the speed it has.
    pub(super) fn start_morph(&mut self, into: bool, now: u64) {
        let (q, speed, title, cancel) = match self.morph.take() {
            Some(m) => {
                let (q, _) = m.at(now);
                let speed = (q - m.at(now.saturating_sub(8)).0) / 0.008;
                (q, speed, m.title, m.cancel)
            }
            None => (if into { 0.0 } else { 1.0 }, 0.0, None, None),
        };
        let target = if into { 1.0 } else { 0.0 };
        // The home page is the page shown, or the one under the search.
        let home = self.stack.len() - if into { 1 } else { 2 };
        // On the way down the keyboard goes with the search page's frame.
        let keyboard = if into { None } else { self.frame.as_ref().map(|fr| keyboard_strip(&self.theme(), fr)) };
        self.morph = Some(Morph {
            into,
            spring: Spring::new(now, (q - target) * 1000.0, speed * 1000.0, MORPH_PERIOD),
            start: now,
            scroll: self.stack[home].1,
            keyboard,
            body: None,
            title,
            cancel,
        });
        self.dirty = true;
    }

    /// Go back a page. Leaving the installing page stops what can be
    /// stopped; while a package is being read or written, the page stays.
    /// In the file manager, back climbs a folder until it reaches the root,
    /// and in a place, until it reaches the place's top.
    pub(super) fn back(&mut self, now: u64) -> Vec<Effect> {
        let (l, mut fx) = (self.state.lang, Vec::new());
        if self.stack.len() <= 1 {
            return fx;
        }
        let morph = self.screen() == Screen::Search && self.stack[self.stack.len() - 2].0 == Screen::Home;
        if morph {
            self.start_morph(false, now);
        }
        let left = self.screen();
        match left {
            // 从壁纸文件夹页返回：草稿路径直接落定，并且重新列一遍。原来只有
            // 按「完成」才会列，从这一页退回去列表还是空的（2026-11-29 真机）。
            Screen::WallpaperFolder => {
                let dir = self.state.wallpaper_dir_edit.trim().to_string();
                if !dir.is_empty() && dir != self.state.wallpaper_dir {
                    self.state.wallpaper_dir = dir;
                    self.state.wallpaper_dir_files.clear();
                    self.state.wallpaper_dir_note = None;
                }
                fx.push(Effect::ListWallpapers);
            }
            Screen::Mount => self.state.mount_failure = None,
            // A slot picked and not switched to is put down.
            Screen::Slot => self.state.next_slot = None,
            // So is a system; the page stays while the boot partitions are
            // being written, which nothing may cut short.
            Screen::Systems => {
                if self.state.systems_work.is_some() {
                    self.say(l.pick(["正在写入，请等待写入完成", "正在寫入，請等待寫入完成", "Writing. Wait for it to finish"]), now);
                    return fx;
                }
                self.state.system_pick = None;
                self.state.asking_delete = false;
            }
            Screen::Files => {
                if let Some(up) = self.state.files.up() {
                    return vec![Effect::ReadDir(up)];
                }
                // Leaving the file manager puts a picked entry down.
                self.state.clip = None;
            }
            Screen::FilesOtg => {
                if let Some(up) = self.state.otg.up() {
                    return vec![Effect::ReadOtg(up)];
                }
                self.state.clip = None;
            }
            Screen::Choose(place) => {
                if let Some(up) = self.state.folder(Screen::Choose(place)).up() {
                    return vec![Effect::ReadPlace(place, up)];
                }
            }
            Screen::FileInfo => {
                self.state.file = None;
                self.state.asking_delete = false;
            }
            // Changes not saved are given up only by going back again while
            // the warning shows.
            Screen::Editor => {
                let changed = self.state.editor.as_ref().expect("the editor page shows a file").changed;
                if changed && self.unsaved_warned.is_none_or(|at| now >= at + TOAST_MS) {
                    self.unsaved_warned = Some(now);
                    self.say(l.pick(["修改尚未保存，再次返回将放弃修改", "修改尚未儲存，再次返回將捨棄修改", "Changes aren't saved. Go back again to discard them"]), now);
                    return fx;
                }
                self.state.editor = None;
                self.unsaved_warned = None;
            }
            // Turning the choice down leaves the entry picked, for another
            // folder.
            Screen::Clash => self.state.clash = None,
            Screen::WlanPassword => {
                self.state.joining = None;
                self.state.password.clear();
            }
            Screen::WlanNetwork => self.state.details = None,
            // A list open over the page closes first.
            Screen::WlanAdd => {
                // 加网络时「名称」那一格要打汉字：进来就是中文键盘。
                if self.state.adding.as_ref().is_some_and(|a| a.choosing) {
                    self.state.pinyin.on = true;
                    self.clear_pinyin();
                    self.state.layer = Layer::Shifted;
                }
                if let Some(a) = self.state.adding.as_mut().filter(|a| a.choosing) {
                    a.choosing = false;
                    self.refresh();
                    return fx;
                }
                self.state.adding = None;
                self.state.password.clear();
            }
            Screen::FileJob => {
                if self.state.job.as_ref().is_some_and(|j| j.outcome.is_none()) {
                    self.say(l.pick(WAIT_OR_STOP), now);
                    return fx;
                }
                self.state.job = None;
            }
            Screen::Relabel => {
                if self.state.relabel.as_ref().is_some_and(|j| j.outcome.is_none()) {
                    self.say(l.pick(WAIT_OR_STOP), now);
                    return fx;
                }
                self.state.relabel = None;
            }
            // Work on a partition cannot be stopped halfway. Done, the
            // partition may hold another filesystem, and what is to be done
            // to it is chosen afresh.
            Screen::PartWork => {
                if self.state.part_work.as_ref().is_some_and(|w| w.outcome.is_none()) {
                    self.say(l.pick(["请等待完成后再返回", "請等待完成後再返回", "Wait for it to finish before going back"]), now);
                    return fx;
                }
                self.state.part_work = None;
                self.state.fs_action = FsAction::Repair;
            }
            Screen::RestoreBackup => {
                self.state.restore = None;
                self.state.asking_delete = false;
            }
            // The page stays while Skyward is updated: once downloaded, the
            // build is written at once, which nothing may cut short.
            // 下载在后台继续，页面可以退出去做别的事；只有真正往分区里写
            // 的那一刻必须留在页面上（2026-11-17）。
            Screen::SkywardUpdate => {
                if matches!(
                    self.state.skyward_job.as_ref().filter(|j| j.outcome.is_none()).map(|j| j.stage),
                    Some(Some(SkywardStage::Write { .. }))
                ) {
                    self.say(l.pick(["正在写入，请等待写入完成", "正在寫入，請等待寫入完成", "Writing. Wait for it to finish"]), now);
                    return fx;
                }
            }
            // The charge page wants a reading as it opens, so the figures it
            // shows are the charger's now rather than the last second's.
            Screen::Charge => fx.push(Effect::ChargeWatch),
            // A restore that has begun writing cannot be stopped.
            Screen::BackupJob => {
                let job = self.state.backup_job.as_ref().expect("the backup page shows work");
                if job.outcome.is_none() {
                    let writing = job.restore && job.at.is_some_and(|a| !a.checking);
                    let said = if writing { ["正在恢复，请等待恢复完成", "正在還原，請等待還原完成", "Restoring. Wait for it to finish"] } else { WAIT_OR_STOP };
                    self.say(l.pick(said), now);
                    return fx;
                }
                self.state.backup_job = None;
            }
            _ => {}
        }
        if self.screen() == Screen::Installing {
            match self.state.install {
                // Checking a signature only reads the package, and stops
                // when the page is left.
                Install::Checking { stage: Some(Stage::Signature { .. }), .. } => {
                    self.state.install = Install::Ending;
                    fx.push(Effect::Cancel);
                }
                Install::Checking { .. } => {
                    self.say(l.pick(["正在读取文件，请稍后再试", "正在讀取檔案，請稍後再試", "Reading the file. Try again shortly"]), now);
                    return fx;
                }
                Install::Updating { .. } | Install::Merging { .. } | Install::Rooting { .. } | Install::Scripting { .. } => {
                    self.say(l.pick(["正在安装，请等待安装完成", "正在安裝，請等待安裝完成", "Installing. Wait for it to finish"]), now);
                    return fx;
                }
                Install::Flashing { .. } => {
                    self.say(l.pick(["正在刷入，请等待刷入完成", "正在刷入，請等待刷入完成", "Flashing. Wait for it to finish"]), now);
                    return fx;
                }
                Install::Systeming { .. } => {
                    self.say(l.pick(["正在安装，请等待安装完成", "正在安裝，請等待安裝完成", "Installing. Wait for it to finish"]), now);
                    return fx;
                }
                // 解开模块的那几秒不许走开：走到一半的模块目录比不装更糟。
                Install::Moduleing { .. } => {
                    self.say(l.pick(["正在解开模块，请等待完成", "正在解開模組，請等待完成", "Unpacking the module. Wait for it to finish"]), now);
                    return fx;
                }
                Install::Opening => {
                    self.say(l.pick(DATA_OPENING), now);
                    return fx;
                }
                Install::Wiping => {
                    self.say(l.pick(["正在清除，请等待清除完成", "正在清除，請等待清除完成", "Wiping. Wait for it to finish"]), now);
                    return fx;
                }
                Install::Starting
                | Install::Locked(_)
                | Install::Waiting
                | Install::Choosing(_)
                | Install::SystemChoosing(_)
                | Install::Confirming { .. }
                | Install::ConfirmingScript
                | Install::ConfirmingModule { .. } => {
                    self.state.install = Install::Ending;
                    fx.push(Effect::Cancel);
                }
                // Rescue waits on for the computer's next command until
                // its page is left.
                Install::Finished { .. } | Install::Wiped(_) if self.state.source == Source::Rescue => {
                    self.state.install = Install::Ending;
                    fx.push(Effect::Cancel);
                }
                Install::Finished { .. } | Install::Wiped(_) => self.state.install = Install::Idle,
                Install::Idle | Install::Ending => {}
            }
        }
        if !morph {
            self.leave(true);
        }
        self.stack.pop();
        self.clear_pinyin();
        self.state.caps_lock = false;
        self.shift_at = None;
        self.state.confirm = 0.0;
        self.settle_page();
        self.refresh();
        // Coming back to the list of backups looks for them again: one may
        // have been made, deleted or opened up to be read since. So does
        // coming back to the partitions after work on one, which may have
        // changed what it holds.
        match self.screen() {
            Screen::Restore => fx.push(self.find_backups()),
            Screen::Filesystem | Screen::Filesystems if left == Screen::PartWork => fx.push(Effect::ReadFilesystems),
            _ => {}
        }
        fx
    }

    /// What the page shown first asks of the runtime as it shows.
    pub fn arrive(&mut self) -> Vec<Effect> {
        self.arrive_at(self.screen())
    }

    /// What a page asks of the runtime as it opens: what it shows read, or
    /// started. The decrypt page opens the data partition, which is also
    /// how it learns which control a user's screen lock is answered with.
    pub(super) fn arrive_at(&mut self, s: Screen) -> Vec<Effect> {
        // 终端与编辑器进来是 26 键、输入法拨到 EN：按一次「中/英」就是中文键盘
        // （2026-11-24 真机：以前 `pinyin.on` 是 true 却摆着 26 键，第一下看着像
        // 没反应，要按两下）。
        if matches!(s, Screen::Terminal | Screen::Editor) {
            self.state.layer = Layer::Letters;
            self.state.pinyin.on = false;
            self.state.pinyin.composing.clear();
            self.state.pinyin.page = 0;
        }
        // 密码、网址、路径这些页不收汉字：进来一律是英文小写 26 键，不攒拼音。
        // （手动 IP 那页的层由打开它的动作摆成数字层，这里只关输入法。）
        if matches!(s, Screen::Decrypt | Screen::WlanPassword | Screen::Fetch | Screen::WallpaperFolder | Screen::WlanStatic) {
            self.state.pinyin.on = false;
            self.clear_pinyin();
            if s != Screen::WlanStatic {
                self.state.layer = Layer::Letters;
            }
        }
        match s {
            // 分区管理页上那一段「分区」列的就是挂载表，和挂载页同源。它原来
            // 没在这里要一次，开机后直接进来就是「没有读到分区」，非得先去一趟
            // 挂载页把那表读出来才看得见（2026-11-21 真机）。
            // Root 页：进来读一次两个 Root 的现状，再问一次在线最新版本号。
            Screen::Root => vec![Effect::ReadKernelSu, Effect::ReadMagisk, Effect::ReadRootLatest],
            // 首页设备卡也显示 Root 状态：还没读到（加密数据分区刚解开等）就补读。
            Screen::Home if self.state.kernel_su.is_none() || self.state.magisk.is_none() => {
                let mut fx = Vec::new();
                if self.state.kernel_su.is_none() {
                    fx.push(Effect::ReadKernelSu);
                }
                if self.state.magisk.is_none() {
                    fx.push(Effect::ReadMagisk);
                }
                fx
            }
            Screen::KernelSu => {
                if self.state.kernel_su.is_none() {
                    vec![Effect::ReadKernelSu]
                } else {
                    Vec::new()
                }
            }
            Screen::Magisk => {
                if self.state.magisk.is_none() {
                    vec![Effect::ReadMagisk]
                } else {
                    Vec::new()
                }
            }
            Screen::Mount => vec![Effect::ReadMounts],
            // 分区页列的是 `by-name`，跟挂载表不是一回事了：只读这一张。
            Screen::PickPartition => vec![Effect::ReadPartitions],
            // 安装页的分区选择要写每个分区有多大（安装分区空间）。
            Screen::Installing => vec![Effect::ReadPartitions],
            Screen::Partitions => {
                self.state.dump_pick = None;
                vec![Effect::ReadPartitions]
            }
            Screen::ImageBackup => {
                self.state.dump_pick = None;
                self.state.image_pick = None;
                self.state.image_action = ImageAction::Restore;
                self.state.confirm = 0.0;
                let (storage, usb) = self.image_places();
                vec![Effect::ReadPartitions, Effect::FindImages { storage, usb }]
            }
            Screen::DataAppInfo => {
                self.state.app_confirm = None;
                // 系统应用这一页要画「停用/启用」：进来读一次系统写回的
                // 状态（2026-11-23）。
                if self.state.sys_at.is_some() {
                    vec![Effect::ReadAppStates]
                } else {
                    Vec::new()
                }
            }
            Screen::SystemApps => {
                self.state.sys_page = 0;
                if self.state.sys_apps.is_none() {
                    vec![Effect::ReadSystemApps]
                } else {
                    Vec::new()
                }
            }
            Screen::DataApps => {
                // 只在第一次进来时读；之后再进直接用记下的列表，不再扫一遍。
                // 一进来就扫，会让人觉得"每次都在加载、点了没反应"（2026-11-18）。
                self.state.app_arrivals += 1;
                if matches!(self.state.apps, Some(Ok(_))) {
                    Vec::new()
                } else {
                    vec![Effect::ReadDataApps]
                }
            }
            Screen::Modules => {
                self.state.modules = None;
                self.state.module_page = 0;
                vec![Effect::ReadModules]
            }
            // 布局备份：进来读一次存储里有哪些布局文件。
            Screen::Layout => vec![Effect::ReadLayouts],
            // 挑位置那一页：进来先列一次当前目录。
            Screen::LayoutBrowse => vec![Effect::ReadDir(self.state.layout_dir.path.clone())],
            // 挑壁纸那一页：进来先列一遍壁纸文件夹里的图（2026-11-28）。
            Screen::WallpaperBrowse => vec![Effect::ListWallpapers],
            // 主题颜色页也列一次：那一页顶上就是「挑一张图」，进来看见的就是
            // 文件夹里有什么（2026-11-28）。
            Screen::Accent => vec![Effect::ListWallpapers],
            Screen::Filesystems => vec![Effect::ReadFilesystems],
            Screen::Slot | Screen::Reboot => vec![Effect::ReadSlots],
            Screen::Systems => vec![Effect::ReadSystems],
            Screen::Restore => vec![self.find_backups()],
            // 擦除页：进来把各步占用量一次，显示在每一条下面（0.6.1）。
            Screen::Wipe => vec![Effect::MeasureWipe],
            Screen::Files => vec![Effect::ReadDir(self.state.files.path.clone())],
            Screen::FilesOtg => vec![Effect::ReadOtg(self.state.otg.path.clone())],
            Screen::Choose(place) if self.state.place_open(place) => vec![Effect::ReadPlace(place, self.state.folder(s).path.clone())],
            Screen::Search => {
                self.state.search.clear();
                self.state.layer = Layer::Letters;
                // 搜索的第一条路是「打字直接筛」，所以进来把输入法拨回 EN（26 键）；
                // 要打汉字，按键盘左下的「中/英」，切过去就是中文键盘。
                self.state.pinyin.on = false;
                self.state.pinyin.composing.clear();
                self.state.pinyin.page = 0;
                Vec::new()
            }
            Screen::Terminal => {
                self.state.layer = Layer::Letters;
                if self.term.is_none() {
                    self.shell_folder = "/".into();
                    vec![Effect::StartShell(self.shell_folder.clone())]
                } else {
                    Vec::new()
                }
            }
            Screen::Decrypt if matches!(self.state.data, Data::Closed | Data::Failed(_)) => self.open_data(),
            // As the stock updater does, the page asks the update server as
            // it opens, once a network is joined and nothing has been heard.
            Screen::Update => {
                let mut fx = vec![Effect::ReadUpdate];
                if self.state.update_server && matches!(self.state.check, Check::Idle | Check::Failed(_)) && self.state.online() {
                    self.state.check = Check::Asking;
                    fx.push(Effect::CheckUpdate);
                }
                fx
            }
            // Skyward's own page asks GitHub the same way.
            Screen::SkywardUpdate if matches!(self.state.skyward_check, SkywardCheck::Idle | SkywardCheck::Failed(_)) && self.state.online() => {
                self.state.skyward_check = SkywardCheck::Asking;
                vec![Effect::CheckSkyward]
            }
            Screen::Wlan if self.state.wlan.as_ref().is_some_and(|w| w.power == Power::On) => vec![Effect::ScanWlan],
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::testing::*;

    #[test]
    fn rows_open_pages_and_back_returns() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Home, W, H, PPD);
        tap(&mut app, &f, &i, Action::Open(Screen::Settings));
        assert_eq!(app.screen(), Screen::Settings);
        tap_back(&mut app, &f, &i, 0);
        assert_eq!(app.screen(), Screen::Home);
        app.key(Key::Back, 0);
        assert_eq!(app.screen(), Screen::Home, "back on the first page stays there");
    }

    #[test]
    fn the_back_control_stays_put_while_the_page_scrolls() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Home, W, H, PPD);
        tap(&mut app, &f, &i, Action::Open(Screen::Settings));
        app.frame(&f, &i);
        app.touch(Touch::Down(700.0, 2400.0), &f, 0);
        app.touch(Touch::Move(700.0, 2200.0), &f, 0);
        app.touch(Touch::Move(700.0, 2100.0), &f, 0);
        app.touch(Touch::Up, &f, 0);
        assert_eq!(app.top().1, 300.0);
        tap_back(&mut app, &f, &i, 0);
        assert_eq!(app.screen(), Screen::Home);
    }

    #[test]
    fn a_page_opened_slides_in_over_the_page_it_opens_from_and_back_off_it() {
        let (f, i) = (fonts(), info());
        // The mount page is on the advanced page now, so that is where the
        // slide starts from.
        let mut app = App::new(Screen::Home, W, H, PPD);
        let mut c = Canvas::new(W, H);
        app.compose(&mut c, &f, &i, "12:00", 0);
        let home = shot(&c);
        tap_at(&mut app, &f, &i, Action::Open(Screen::Mount), 1000);
        assert_eq!(app.screen(), Screen::Mount);
        assert_eq!(app.deadline(1000), Some(0), "it slides frame by frame");
        // The slide sets off with its first frame, the page opened still
        // past the right edge.
        app.compose(&mut c, &f, &i, "12:00", 1000);
        let first = shot(&c);
        app.compose(&mut c, &f, &i, "12:00", 1050);
        let mid = shot(&c);
        app.compose(&mut c, &f, &i, "12:00", 3000);
        assert!(app.turn.is_none(), "come to rest, the page left is let go");
        assert_ne!(app.deadline(3000), Some(0));
        let mount = shot(&c);
        for y in [H / 3, H / 2, H - 200] {
            check_slide(&first, &mount, &home, y, (W, 0, 256));
            check_slide(&mid, &mount, &home, y, slid(false, 50));
        }
        let (front, _, _) = slid(false, 50);
        assert!((front as f32 / W as f32 - 0.728).abs() < 0.01, "about three quarters of the way in after 50 ms: {front}");

        tap_back(&mut app, &f, &i, 4000);
        assert_eq!(app.screen(), Screen::Settings, "back to the page it opened from");
        app.compose(&mut c, &f, &i, "12:00", 4000);
        let first = shot(&c);
        app.compose(&mut c, &f, &i, "12:00", 4060);
        let mid = shot(&c);
        app.compose(&mut c, &f, &i, "12:00", 6000);
        assert!(app.turn.is_none());
        let home = shot(&c);
        for y in [H / 3, H / 2, H - 200] {
            check_slide(&first, &mount, &home, y, (0, W / 4, ((1.0 - BEHIND_DIM) * 256.0).round() as u32));
            check_slide(&mid, &mount, &home, y, slid(true, 60));
        }
    }

    #[test]
    fn a_page_sliding_has_its_leading_corners_rounded_as_the_screens_are() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Home, W, H, PPD);
        app.set_screen_corners(140.0);
        let mut c = Canvas::new(W, H);
        app.compose(&mut c, &f, &i, "12:00", 0);
        let home = shot(&c);
        tap_at(&mut app, &f, &i, Action::Open(Screen::Mount), 1000);
        app.compose(&mut c, &f, &i, "12:00", 1000);
        app.compose(&mut c, &f, &i, "12:00", 1050);
        let mid = shot(&c);
        app.compose(&mut c, &f, &i, "12:00", 3000);
        let mount = shot(&c);
        let (front, behind, keep) = slid(false, 50);
        let at = |c: &Canvas, x: u32, y: u32| c.data[((y * W + x) * 4) as usize] as u32;
        let y = H - 3;
        assert_eq!(at(&mid, front + 5, y), (at(&home, front + 5 + behind, y) * keep) >> 8, "the corner's tip shows the page behind");
        assert_eq!(at(&mid, front + 140, y), at(&mount, 140, y), "past the corner's curve the page in front is whole");
        assert_eq!(at(&mid, front + 5, H / 2), at(&mount, 5, H / 2), "between the corners its edge is straight");
    }

    #[test]
    fn a_finger_brings_a_sliding_page_to_rest_and_a_page_never_shown_gives_way_at_once() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Home, W, H, PPD);
        let mut c = Canvas::new(W, H);
        app.compose(&mut c, &f, &i, "12:00", 0);
        tap_at(&mut app, &f, &i, Action::Open(Screen::Mount), 1000);
        app.compose(&mut c, &f, &i, "12:00", 1000);
        app.touch(Touch::Down(W as f32 / 2.0, H as f32 / 2.0), &f, 1030);
        assert!(app.turn.is_none(), "a finger brings it to rest");
        app.touch(Touch::Up, &f, 1060);

        // A page rendered anew since it last showed is not drawn as it
        // stands: what replaces it shows at once.
        app.refresh();
        tap_back(&mut app, &f, &i, 2000);
        assert_eq!(app.screen(), Screen::Settings, "back to the page it opened from");
        assert!(app.turn.is_none());
    }

    #[test]
    fn every_unfinished_entry_now_opens_its_page() {
        let (f, i) = (fonts(), DeviceInfo { slot: Some(Slot::B), ..info() });
        let routes: [(Screen, Screen); 11] = [
            (Screen::Home, Screen::Backup),
            (Screen::Home, Screen::Restore),
            (Screen::Home, Screen::Settings),
            (Screen::Home, Screen::Files),
            (Screen::Settings, Screen::Terminal),
            (Screen::Settings, Screen::Logs),
            (Screen::Settings, Screen::Language),
            (Screen::Settings, Screen::TimeZone),
            (Screen::About, Screen::Logs),
            (Screen::Specs, Screen::License),
            (Screen::Specs, Screen::FontLicense),
        ];
        for (from, to) in routes {
            let mut app = App::new(from, W, H, PPD);
            tap(&mut app, &f, &i, Action::Open(to));
            assert_eq!(app.screen(), to, "from {from:?}");
        }
        let mut app = App::new(Screen::Reboot, W, H, PPD);
        tap(&mut app, &f, &i, Action::Open(Screen::Slot));
        assert_eq!(app.screen(), Screen::Slot);
    }
}
