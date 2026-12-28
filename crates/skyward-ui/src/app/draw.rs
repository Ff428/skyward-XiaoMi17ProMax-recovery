//! Drawing: the page rendered a band at a time, and what the panel shows
//! composed from it, with the bar, the titles and what slides or fades
//! over the page.

use super::*;
use crate::icons::{self, Icon};

/// 这一页带着键盘：手指只打字、只左右翻候选，页面不跟着上下滚。
/// 搜索页与终端页的键盘是能收起来的：收起来就是整页内容，滚得动；
/// 手指上下划一把也收回去（2026-11-30）。
fn keys_up(screen: Screen, keys: bool) -> bool {
    match screen {
        // 搜索、终端、添加网络、网络下载、手动 IP：点输入区才叫键盘，划一把或点
        // 空白收回去（2026-11-30 用户要求，这几个页同一套）。
        Screen::Search | Screen::Terminal | Screen::WlanAdd | Screen::Fetch | Screen::WlanStatic => keys,
        Screen::Editor | Screen::WlanPassword | Screen::Decrypt => true,
        _ => false,
    }
}

impl App {
    /// What the status bar shows, its clock reading `clock`: the battery,
    /// the network joined, the data partition's lock, the slot the system
    /// runs from, and the battery's temperature.
    pub fn bar<'a>(&self, clock: &'a str, info: &DeviceInfo) -> Bar<'a> {
        let battery = info.battery.as_ref();
        Bar {
            clock,
            battery: battery.map(|b| (b.level, b.charging().then_some(if b.quick { Bolt::Quick } else { Bolt::Charging }))),
            wlan: self.wlan_mark(),
            data: match self.state.data {
                Data::Erased => None,
                Data::Open => Some(true),
                Data::Closed | Data::Opening | Data::Failed(_) | Data::Locked { .. } => Some(false),
            },
            slot: info.slot.map(Slot::letter),
            temp: battery.and_then(|b| b.temp),
            recording: self.state.record.on,
        }
    }

    /// Render the current page if what it shows has changed: the rows of
    /// it on screen, the rest as they come into view; or, where only some
    /// rows changed, those rows.
    pub fn frame(&mut self, f: &Fonts, info: &DeviceInfo) -> &Frame {
        self.render(f, info, self.w)
    }

    /// [`App::frame`], drawing of a page rendered anew only its columns
    /// from the left edge to `wide`.
    fn render(&mut self, f: &Fonts, info: &DeviceInfo, wide: u32) -> &Frame {
        if self.frame.is_some() && !self.stale.is_empty() {
            let t = self.theme();
            let screen = self.screen();
            let keys = self.state.keys_up;
            for rows in std::mem::take(&mut self.stale) {
                let band = Band { rows, cols: (0, self.cols) };
                let cx = Ctx { t: &t, f, info, state: &self.state, term: self.term.as_ref(), band: Some(band) };
                let mut fresh = pages::render(screen, &cx);
                // 局部重画也要带上这一条：否则滚一下就把「不许上下滑」丢了
                // （2026-11-24 录屏里键盘上还能滑，就是这个）。
                fresh.no_scroll = keys_up(screen, keys);
                let mut canvas = self.frame.take().expect("checked above").canvas;
                // 重画出来比屏上那张高（矮）了，就整页重来：换了选项、多了一行
                // 提示，页面本来就跟着长高，拼半张会让下半页错位。原来这里是
                // `assert_eq!`，真机上把「息屏时间」改成「永不」就 panic 一次
                // （2026-12-02：2608 对 2684，界面闪一下）。
                if canvas.h != fresh.canvas.h {
                    self.frame = None;
                    break;
                }
                canvas.replace(&fresh.canvas);
                self.frame = Some(Frame { canvas, ..fresh });
            }
        }
        if self.frame.is_none() {
            let t = self.theme();
            let screen = self.screen();
            let first = self.top().1.max(0.0) as u32;
            let band = Band { rows: (first, first + self.h), cols: (0, wide.min(self.w)) };
            let cx = Ctx { t: &t, f, info, state: &self.state, term: self.term.as_ref(), band: Some(band) };
            let mut frame = pages::render(screen, &cx);
            // 带着键盘的页面：手指只用来打字与左右翻候选，页面不跟着上下滚
            // （2026-11-24 用户按录屏提的）。
            frame.no_scroll = keys_up(screen, self.state.keys_up);
            // A page drawn in part across holds its rows whole, the columns
            // of them drawn on as they are needed.
            self.cols = frame.canvas.cols().end;
            if self.cols < self.w {
                let mut whole = Canvas::unfilled(self.w, frame.canvas.h, frame.canvas.held());
                whole.replace(&frame.canvas);
                frame.canvas = whole;
            }
            self.height = frame.height(&t);
            self.frame = Some(frame);
            self.clamp_scroll();
            if std::mem::take(&mut self.snap) {
                let (title, bar) = self.bar_wanted().expect("rendered above");
                self.title.jump(title);
                self.bar.jump(bar);
            }
        }
        self.frame.as_ref().expect("rendered above")
    }

    /// The current page rendered, all of it drawn.
    pub fn whole_frame(&mut self, f: &Fonts, info: &DeviceInfo) -> &Frame {
        let h = self.frame(f, info).canvas.h;
        self.draw_cols(f, info, self.w);
        self.draw_rows(f, info, 0.0, h as f32);
        self.frame.as_ref().expect("rendered above")
    }

    /// Draw a part of the current page not drawn yet: the rest of the
    /// columns of its rows drawn, then a band of rows below those or else
    /// above them, for a page at rest to have all of it drawn by the time
    /// it scrolls into view; that done, make the About page field's dither,
    /// for that page to open without making it. Whether any is left to do.
    pub fn draw_ahead(&mut self, f: &Fonts, info: &DeviceInfo) -> bool {
        let Some(frame) = &self.frame else { return false };
        let (held, h) = (frame.canvas.held(), frame.canvas.h);
        if self.cols < self.w {
            self.draw_cols(f, info, self.w);
        } else if held.end < h {
            self.draw_rows(f, info, held.end as f32, (held.end + 1) as f32);
        } else if held.start > 0 {
            self.draw_rows(f, info, (held.start - 1) as f32, held.start as f32);
        } else if self.dither.is_none() {
            self.dither = Some(glow::Dither::new(self.w as usize, self.h as usize));
        }
        self.cols < self.w || self.frame.as_ref().is_some_and(|fr| !fr.canvas.whole()) || self.dither.is_none()
    }

    /// Draw the columns of the current page's rows drawn from where they
    /// were drawn to, on to `wide`.
    fn draw_cols(&mut self, f: &Fonts, info: &DeviceInfo, wide: u32) {
        let wide = wide.min(self.w);
        let Some(frame) = &self.frame else { return };
        if self.cols >= wide {
            return;
        }
        let held = frame.canvas.held();
        let t = self.theme();
        let band = Band { rows: (held.start, held.end), cols: (self.cols, wide) };
        let cx = Ctx { t: &t, f, info, state: &self.state, term: self.term.as_ref(), band: Some(band) };
        let part = pages::render(self.screen(), &cx).canvas;
        self.frame.as_mut().expect("drawn above").canvas.replace(&part);
        self.cols = wide;
        self.layer = None;
    }

    /// Draw the rows `from..to` of the current page it has not drawn yet,
    /// a band at least a quarter of a screen tall at a time; the rows drawn
    /// are drawn across first.
    fn draw_rows(&mut self, f: &Fonts, info: &DeviceInfo, from: f32, to: f32) {
        let Some(frame) = &self.frame else { return };
        let h = frame.canvas.h;
        let (from, to) = ((from.max(0.0) as u32).min(h), (to.max(0.0).ceil() as u32).min(h));
        let held = frame.canvas.held();
        let least = self.h / 4;
        let mut bands = Vec::new();
        if from < held.start {
            bands.push((from.min(held.start.saturating_sub(least)), held.start));
        }
        if to > held.end {
            bands.push((held.end, to.max(held.end + least).min(h)));
        }
        if bands.is_empty() {
            return;
        }
        self.draw_cols(f, info, self.w);
        let t = self.theme();
        let screen = self.screen();
        for rows in bands {
            let band = Band { rows, cols: (0, self.w) };
            let cx = Ctx { t: &t, f, info, state: &self.state, term: self.term.as_ref(), band: Some(band) };
            let part = pages::render(screen, &cx).canvas;
            self.frame.as_mut().expect("drawn above").canvas.join(&part);
        }
        self.layer = None;
    }

    pub(super) fn max_scroll(&self) -> f32 {
        (self.height - self.h as f32).max(0.0)
    }

    fn clamp_scroll(&mut self) {
        let max = self.max_scroll();
        let top = self.top_mut();
        top.1 = top.1.clamp(0.0, max);
    }

    /// Draw what the panel shows now: the page, the charging screen over it
    /// while a cable has just gone in, both as dark as the content stands
    /// as the panel goes off or comes up.
    /// 页面底下那一层：壁纸（有就铺）加上主人定厚薄的前景薄纱。页面上
    /// 直接画的字（大标题、分区名）压的就是这一层，所以它的厚薄直接决定
    /// 字看不看得清（2026-11-28）。
    ///
    /// 切页时两页画布也要先铺这一层：页面自己不带底色，不铺的话滑过去那
    /// 几帧两页的空白处会把壁纸打掉，看着就是闪一下。
    pub(super) fn paint_backdrop(&self, out: &mut Canvas) {
        // Madrid 皮肤不叠经典相册壁纸（照片若还留在设置里也不铺，不然切页/滑动
        // 的过渡帧里会整张漏出来），但每帧仍要铺一层实心的 Madrid 底色：页面
        // 画布的空白处、超长列表的行间都是透明的，不清底上一帧的字就留在屏幕上
        // ——快速下滑时「残影」就是它（2026-12-28 真机）。
        if self.state.skin == crate::theme::Skin::Madrid {
            out.fill_rect(0.0, 0.0, out.w as f32, out.h as f32, self.theme().pal.bg);
            return;
        }
        let Some(paper) = self.state.wallpaper_paper.as_ref() else { return };
        // 压暗和薄纱一起算在壁纸的缓存里：每帧只剩一次 memcpy（2026-11-28）。
        let veil = self.theme().veil;
        // 把底色留空，由这一层透出来。
        //
        // 挑图与挑布局这两页不铺：它们要看的是文件名，铺一层整屏图只会拖慢
        // 每次刷新，而且挑图时壁纸本来就在换（2026-11-28 真机卡死）。
        let painting = !matches!(self.screen(), Screen::WallpaperBrowse | Screen::LayoutBrowse);
        if painting {
            out.paint_wallpaper(paper, self.state.wallpaper_dim, veil);
        } else {
            // 挑图那两页不铺壁纸，页面自己也就没有底色了：给一层实心的壁纸
            // 暗色垫底，不然会看到上一页的残影。
            out.fill_rect(0.0, 0.0, out.w as f32, out.h as f32, crate::color::Rgba::rgb(20, 23, 31));
        }
    }

    pub fn compose(&mut self, out: &mut Canvas, f: &Fonts, info: &DeviceInfo, clock: &str, now: u64) {
        let charge = self.charging.as_ref().map_or(0.0, |c| c.shown.level(now));
        if charge < 1.0 {
            self.compose_page(out, f, info, clock, now);
        }
        if charge > 0.0 {
            self.compose_charging(out, f, info, charge, now);
        }
        if self.shade > 0.0 {
            self.paint_shade(out, f, info, clock);
        }
        // The card asking to delete sits over the page, fixed where the eye
        // already is: drawn with the page it would scroll with it.
        // Only the pages whose asking the card carries: an entry's, a backup's,
        // and several at once. The systems page asks with its own swipe.
        let card_page = matches!(self.screen(), Screen::FileInfo | Screen::RestoreBackup);
        let many = self.state.asking_many.is_some() && self.screen() == Screen::Files;
        if (self.state.asking_delete && card_page) || many {
            self.compose_asking(out, f);
        }
        // 应用与模块的卸载：同一张滑动卡。
        if self.state.app_confirm.is_some() || self.state.module_confirm.is_some() {
            self.compose_uninstall(out, f);
        }
        // Keeping the screen lock is a risk taken on: the card saying so sits
        // over the settings page until it is taken across or put away.
        if self.state.asking_remember && matches!(self.screen(), Screen::Settings | Screen::Decrypt) {
            self.compose_remember_risk(out, f);
        }
        // 复制或移动问到哪儿去：两个格子浮在页面中央，点别处就收起来。
        if self.state.place_ask.is_some() {
            self.compose_place(out, f);
        }
        if let Some(lock) = &self.lock {
            let drag = lock.drag;
            self.compose_lock(out, f, info, clock, drag);
        }
        // 录屏的计时画在最上面：控制中心、锁屏、问话的卡片之上都看得见。
        // 停了就把它记下的矩形清掉 —— 否则那一块地方还会被当成胶囊吃掉手指。
        if self.state.record.on {
            self.compose_record_pill(out, f);
        } else {
            self.record_pill = None;
        }
        // 录屏触控白点：录着且开了开关时，手指处一枚白点，松手 260 ms 淡出；
        // 画在合成帧上，因此既在屏上看得见、也一起录进视频（2026-12-28）。
        self.compose_touch_dot(out, now);
        out.dim(self.curtain.level(now));
    }

    /// 录屏触控白点：正在录且开了「显示触控白点」时，手指按下的位置画一枚
    /// 白色圆点，跟着手指走，松手后 260 ms 内淡出 —— 像小米系统录屏的触控点
    /// （2026-12-28）。
    pub(super) fn compose_touch_dot(&self, out: &mut Canvas, now: u64) {
        if !(self.state.record.on && self.state.record.show_touch) {
            return;
        }
        let Some(dot) = self.touch_dot else { return };
        const FADE_MS: u32 = 260;
        let k = if dot.down { 0.0 } else { now.saturating_sub(dot.at) as f32 / FADE_MS as f32 };
        if k >= 1.0 {
            return;
        }
        let alpha = 0.92 * (1.0 - k);
        let r = self.theme().m.dp(7.5);
        out.fill_circle(dot.x, dot.y, r, Rgba::rgb(255, 255, 255).with_alpha((alpha * 255.0).round() as u8));
    }

    /// 录屏的计时：一枚胶囊浮在画面上，红点加上已经录了多久，右边一个结束。
    /// 像相机按下录制之后浮在画面上的那一枚，录了多久、怎么停，一眼看得见。
    ///
    /// 胶囊能拖着走：手指按在它上面挪，挪到哪儿它就停在哪儿（`Record::pill`
    /// 记着，下一段还从这儿开始）；按一下左边的红点是暂停，红点变成白色的
    /// 播放三角，再按一下接着录；按一下右边的方块就结束这一段（等于录屏页的
    /// 「停止录制」）。画出来的三个矩形记在 `record_pill`，手指按下去找的就是它。
    pub(super) fn compose_record_pill(&mut self, out: &mut Canvas, f: &Fonts) {
        let t = self.theme();
        let m = &t.m;
        let l = self.state.lang;
        let paused = self.state.record.paused;
        let busy = if self.state.record.elapsed.is_empty() { "0:00" } else { self.state.record.elapsed.as_str() };
        let px = m.dp(13.5);
        let dot = m.dp(6.5);
        let pad = m.dp(11.0);
        let gap = m.dp(8.0);
        let h = m.dp(27.0);
        let label = if paused { Some(l.pick(["已暂停", "已暫停", "Paused"])) } else { None };
        let label_px = m.dp(11.5);
        let wide = out.text_width(&f.strong, busy, px)
            + label.map_or(0.0, |said| gap * 0.6 + out.text_width(&f.value, said, label_px));
        // 右边那一下：一条细竖线，加一枚白色方块（相机上停录的那个方框）。
        let btn = dot * 2.0;
        let sep = gap * 0.9;
        let w = pad * 2.0 + dot * 2.0 + gap + wide + sep * 2.0 + btn;
        // 默认贴着右上角；拖过就按拖到的地方放，拖出屏幕的边就推回来。
        //
        // 控制中心拉下来时，时间行最右端那枚「编辑磁贴」的圆钮不能被盖住，
        // 可计时也不想缩成一个点。折中：整条胶囊挪到面板顶上——那里空着，
        // 不压时间、不压日期，谁也碍不着（2026-11-22）。
        let (x, y) = if self.shade > 0.0 {
            (m.margin, self.shade_top() + m.dp(4.0))
        } else {
            match self.state.record.pill {
                Some((x, y)) => ((x.min(m.w as f32 - w)).max(0.0), (y.min(m.h as f32 - h)).max(0.0)),
                None => (m.w as f32 - m.margin - w, m.dp(46.0)),
            }
        };
        let ink = Rgba::rgb(255, 255, 255);
        out.shadow_round_rect(x, y, w, h, h / 2.0, m.dp(7.0), Rgba::rgb(0, 0, 0).with_alpha(72));
        out.fill_round_rect(x, y, w, h, h / 2.0, Rgba::rgb(16, 16, 18).with_alpha(if paused { 196 } else { 226 }));
        let cx = x + pad + dot;
        let cy = y + h / 2.0;
        if paused {
            // 播放三角：暂停时红点收起来，看到的是「按一下接着录」。
            out.fill_convex(&[(cx - dot * 0.66, cy - dot), (cx + dot * 0.9, cy), (cx - dot * 0.66, cy + dot)], ink);
        } else {
            out.fill_circle(cx, cy, dot, Rgba::rgb(240, 64, 64));
        }
        let mut left = x + pad + dot * 2.0 + gap;
        out.text_vc(&f.strong, busy, left, cy, px, if paused { ink.with_alpha(190) } else { ink }, None);
        left += out.text_width(&f.strong, busy, px);
        if let Some(said) = label {
            left += gap * 0.6;
            out.text_vc(&f.value, said, left, cy, label_px, ink.with_alpha(150), None);
        }
        // 结束那一下：竖线把时间与按钮分开，方块画在它右边半个按钮的位置。
        let cut = x + w - pad - btn - sep * 2.0;
        out.fill_round_rect(cut, cy - m.dp(7.0), m.dp(0.7), m.dp(14.0), m.dp(0.35), ink.with_alpha(56));
        let side = dot * 1.45;
        out.fill_round_rect(cut + sep * 2.0 + (btn - side) / 2.0, cy - side / 2.0, side, side, m.dp(2.0), ink.with_alpha(232));
        self.record_pill = Some(Pill {
            body: crate::geom::Rect::new(x, y, w, h),
            dot: crate::geom::Rect::new(x, y, pad + dot * 2.0 + gap * 0.5, h),
            stop: crate::geom::Rect::new(cut, y, x + w - cut, h),
        });
    }

    /// The card that asks before an entry, or a backup, is deleted: the words,
    /// and the swipe that does it, over the middle of the screen.
    /// The card that says what keeping the screen lock puts at risk, over the
    /// page the switch is on.
    pub(super) fn compose_remember_risk(&mut self, out: &mut Canvas, f: &Fonts) {
        let t = self.theme();
        let l = self.state.lang;
        let what = l.pick([
            "开启后，锁屏密码会保存在本机，每次开机自动解密 data 分区。任何拿到这台手机的人都能借此读取其中全部文件，丢失、被盗或送修时尤其危险。开启即表示你接受这一风险。",
            "開啟後，螢幕鎖定密碼會保存在本機，每次開機自動解密 data 分割區。任何拿到這台手機的人都能藉此讀取其中全部檔案，遺失、被盜或送修時尤其危險。開啟即表示你接受這項風險。",
            "Kept, the screen lock is saved on this phone and opens the data partition by itself every start. Anyone who gets hold of the phone can read every file on it with it — worst of all if it is lost, stolen or sent for repair. Turning it on means you accept that.",
        ]);
        let (label, danger) = crate::pages::confirm_label(Confirm::KeepLock, &self.state);
        let (card, track) = widgets::confirm_card(out, &t, f, what, label, danger, self.state.confirm);
        self.asking = Some((card, Confirm::KeepLock));
        self.asking_track = Some(track);
    }

    /// The question a copy or a move asks first: the phone's own storage, or
    /// the drive. Two pills in a card over the page.
    pub(super) fn compose_place(&mut self, out: &mut Canvas, f: &Fonts) {
        let t = self.theme();
        let m = &t.m;
        let l = self.state.lang;
        let (w, h) = (m.w as f32, m.h as f32);
        out.fill_rect(0.0, 0.0, w, h, Rgba::rgb(0, 0, 0).with_alpha(96));
        let op = self.state.place_ask.expect("asked only when asked");
        let what = match op {
            crate::app::FileOp::Move => l.pick(["移动到哪里？", "移動到哪裡？", "Where does it move to?"]),
            _ => l.pick(["复制到哪里？", "複製到哪裡？", "Where does it copy to?"]),
        };
        let (card_w, card_h) = (w - m.margin * 2.0, m.dp(126.0));
        let (cx, cy) = (m.margin, (h - card_h) / 2.0);
        out.fill_round_rect(cx, cy, card_w, card_h, m.card_radius, t.pal.card);
        out.text_center(&f.heading, what, w / 2.0, cy + m.dp(32.0), m.row_title_px, t.pal.text);
        let ph = m.dp(crate::widgets::PILL_DP);
        let gap = m.dp(12.0);
        let cell = (card_w - m.inner * 2.0 - gap) / 2.0;
        let y = cy + m.dp(52.0);
        let mut hits: Vec<(crate::geom::Rect, crate::app::Action)> = Vec::new();
        for (k, (label, action)) in [
            (l.pick(["内部存储", "內部儲存空間", "The phone"]), crate::app::Action::ToPhone(op)),
            (l.pick(["U 盘", "USB 隨身碟", "The drive"]), crate::app::Action::ToDrive(op)),
        ]
        .into_iter()
        .enumerate()
        {
            let x = cx + m.inner + k as f32 * (cell + gap);
            // 两枚胶囊同色：以前这里是 `if k == 0 { search } else { search }`，
            // 两支一模一样（2026-11-24 清）。
            let fill = t.pal.search;
            crate::widgets::pill_sized(out, f, x, y, ph, m.row_title_px, m.inner, label, fill, t.pal.text);
            hits.push((crate::geom::Rect::new(x, y, cell, ph), action));
        }
        let note = l.pick(["点别处取消", "點別處取消", "Tap elsewhere to cancel"]);
        out.text_center(&f.body, note, w / 2.0, y + ph + m.dp(24.0), m.sub_px, t.pal.subtitle);
        self.place_hits = hits;
    }

    /// 应用管理与模块管理的卸载也走同一张滑动卡：卡片上写清楚删的是谁。
    pub(super) fn compose_uninstall(&mut self, out: &mut Canvas, f: &Fonts) {
        let t = self.theme();
        let l = self.state.lang;
        let (what, which) = if let Some(k) = self.state.app_confirm {
            let name = match &self.state.apps {
                Some(Ok(list)) => list.get(k).map(|a| a.label.clone()).unwrap_or_default(),
                _ => String::new(),
            };
            (tr!(l, "卸载\"{name}\"及其数据？卸载后无法恢复。", "卸載「{name}」及其資料？卸載後無法復原。", "Uninstall “{name}” and its data? It can't be brought back."), Confirm::DeleteApp)
        } else if let Some(k) = self.state.module_confirm {
            let name = match &self.state.modules {
                Some(Ok(list)) => list.get(k).map(|m| m.name.clone()).unwrap_or_default(),
                _ => String::new(),
            };
            (tr!(l, "卸载模块\"{name}\"？下次启动时移除。", "卸載模組「{name}」？下次啟動時移除。", "Uninstall the module “{name}”? It goes at the next start."), Confirm::DeleteModule)
        } else {
            return;
        };
        let (label, danger) = crate::pages::confirm_label(which, &self.state);
        let (card, track) = widgets::confirm_card(out, &t, f, &what, label, danger, self.state.confirm);
        self.asking = Some((card, which));
        self.asking_track = Some(track);
    }

    pub(super) fn compose_asking(&mut self, out: &mut Canvas, f: &Fonts) {
        // The pages whose asking it carries, and no other: the systems page
        // asks with its own swipe on its own page.
        let many = self.state.asking_many.is_some() && self.screen() == Screen::Files;
        let one = self.state.asking_delete && matches!(self.screen(), Screen::FileInfo | Screen::RestoreBackup);
        if !many && !one {
            return;
        }
        let t = self.theme();
        let l = self.state.lang;
        // Several entries at once are named by how many there are; one by its
        // own name.
        if let Some(paths) = self.state.asking_many.clone() {
            let n = paths.len();
            let what = tr!(
                l,
                "删除选中的 {n} 项？删除后无法恢复。",
                "刪除選取的 {n} 項？刪除後無法復原。",
                "Delete the {n} entries chosen? They can't be brought back."
            );
            let (label, danger) = crate::pages::confirm_label(Confirm::DeleteEntry, &self.state);
            let (card, track) = widgets::confirm_card(out, &t, f, &what, label, danger, self.state.confirm);
            self.asking = Some((card, Confirm::DeleteEntry));
            self.asking_track = Some(track);
            return;
        }
        let (name, folder) = match self.screen() {
            Screen::RestoreBackup => {
                let entry = self.state.restore.as_ref().map(|(e, _)| e.name.clone()).unwrap_or_default();
                (entry, false)
            }
            _ => {
                let e = self.state.file.as_ref().expect("the file page shows an entry");
                (e.name.clone(), matches!(e.kind, FileKind::Folder { .. } | FileKind::Link { folder: true, .. }))
            }
        };
        let what = match (self.screen(), folder) {
            (Screen::RestoreBackup, _) => tr!(l, "删除备份\"{name}\"？删除后无法恢复。", "刪除備份「{name}」？刪除後無法復原。", "Delete the backup “{name}”? It can't be brought back."),
            (_, true) => tr!(
                l,
                "删除\"{name}\"及其中的全部内容？删除后无法恢复。",
                "刪除「{name}」及其中的全部內容？刪除後無法復原。",
                "Delete “{name}” and everything in it? It can't be brought back."
            ),
            _ => tr!(l, "删除\"{name}\"？删除后无法恢复。", "刪除「{name}」？刪除後無法復原。", "Delete “{name}”? It can't be brought back."),
        };
        let confirm = if self.screen() == Screen::RestoreBackup { Confirm::DeleteBackup } else { Confirm::DeleteEntry };
        let (label, danger) = crate::pages::confirm_label(confirm, &self.state);
        let (card, track) = widgets::confirm_card(out, &t, f, &what, label, danger, self.state.confirm);
        self.asking = Some((card, confirm));
        self.asking_track = Some(track);
    }

    /// The control centre, pulled down from the top edge: the time and the
    /// battery, the toggles a recovery has a use for, and the two sliders.
    fn paint_shade(&mut self, out: &mut Canvas, f: &Fonts, info: &DeviceInfo, clock: &str) {
        self.shade_hits.clear();
        if self.shade <= 0.0 {
            return;
        }
        let t = self.theme();
        let m = t.m;
        let w = m.w as f32;
        let l = self.state.lang;
        let white = Rgba::rgb(255, 255, 255);
        // 下拉面板以前是硬编码的深色 + 白字，四套主题共用一个样子；现在按
        // 主题取底色与墨色（2026-11-28）。
        // 面板的底色是写死的，墨色也得按面板来：`t.pal.text` 现在跟着壁纸
        // 走（`Theme::recolour`）—— 深壁纸下它是白字，压在浅色面板上整片看不见：
        // 时钟、日期、磁贴名、「设备状态」、编辑态的候选圆圈与名字全中招
        // （2026-12-02 真机截图，四套主题里浅色与柔光都会）。
        // Madrid 皮肤也走这套经典控制中心，面板深浅跟着 Madrid 配色走（浅色晨雾
        // 用浅底，曜石/石墨/极夜用深底，2026-12-28）。
        let (pane, ink) = if self.state.skin == crate::theme::Skin::Madrid {
            match t.dark {
                true => (Rgba::rgb(20, 20, 26).with_alpha(244), white),
                false => (Rgba::rgb(246, 246, 248).with_alpha(244), Rgba::rgb(22, 26, 36)),
            }
        } else {
            match self.state.theme {
                3 => (Rgba::rgb(30, 32, 44).with_alpha(244), white),
                2 => (Rgba::rgb(224, 234, 250).with_alpha(244), Rgba::rgb(22, 26, 36)),
                0 => (Rgba::rgb(246, 246, 248).with_alpha(244), Rgba::rgb(22, 26, 36)),
                _ => (Rgba::rgb(20, 20, 26).with_alpha(244), white),
            }
        };
        let tall = shade_height(&t, &self.state.tiles, self.shade_editing);
        let sheet = tall * self.shade;
        let top = sheet - tall;
        // 一整块毛玻璃：只在顶上一条带子做模糊，按行重复下去。以前是
        // 「矩形 + 两枚圆盘」拼出来的圆角，接缝在深色下看不出来，换成浅色
        // 面板就会露出更亮的一道弧（2026-11-19 真机）；现在一次画完。
        out.glass_round_rect_cheap(0.0, 0.0, w, sheet, m.dp(30.0), m.dp(20.0), pane);
        // 面板自己的圆角边缘会混进底下的壁纸（蓝），描一圈实色把那条蓝边盖住
        // （2026-11-29 主人截图：下边左右两个圆角有蓝色底）。描的圆角半径要
        // 与面板同心：面板 30dp、整体内缩 0.6px，半径就跟着小 0.6px，否则
        // 下边两个角上描边会跑到面板外面去，露出原来的蓝弧。
        out.stroke_round_rect(0.6, 0.6, w - 1.2, sheet - 1.2, m.dp(30.0) - 0.6, m.dp(1.4), pane.with_alpha(255));
        // A grabber at the foot of the sheet.
        out.fill_round_rect(w / 2.0 - m.dp(18.0), sheet - m.dp(13.0), m.dp(36.0), m.dp(5.0), m.dp(2.5), ink.with_alpha(80));
        // The time and the date share one line: the clock at the left, the
        // date right after it, both standing on the same baseline. 日期跟在
        // 时间右边固定间隔处，最右端留给「编辑磁贴」那枚圆钮（2026-11-22）。
        let inset = m.dp(16.0);
        let line = top + m.dp(86.0);
        let clock_px = m.dp(42.0);
        let clock_x = m.margin + inset;
        out.text(&f.heading, clock, clock_x, line, clock_px, ink, None);
        if !self.state.date.is_empty() {
            let px = m.dp(14.0);
            let wide = out.text_width(&f.heading, clock, clock_px);
            out.text(&f.body, &self.state.date, clock_x + wide + m.dp(12.0), line, px, ink.with_alpha(150), None);
        }
        // The round tiles, four across: which ones stand here and in what order
        // is the user's to say (2026-11-22). `TileGrid` gives both the drawing
        // and the touches their places, so the two cannot drift apart.
        let editing = self.shade_editing;
        let grid = TileGrid::of(&t, top);
        let gap = m.dp(8.0);
        let disc = grid.dia;
        let label_px = m.dp(10.0);
        let tiles_top = grid.top;
        let mut hits = Vec::new();
        for (i, &tile) in self.state.tiles.iter().enumerate() {
            // 拖着的那一枚从原位拿开：原位留个虚线圈，让人看得出它要落回去。
            let lifted = self.shade_drag.is_some_and(|d| d.tile == tile);
            let (cx, cy) = grid.centre(i);
            let label = match tile {
                Tile::Wlan => {
                    if tile.lit(&self.state) {
                        l.pick(["WLAN · 已开", "WLAN · 已開", "WLAN · on"])
                    } else {
                        l.pick(["WLAN · 已关", "WLAN · 已關", "WLAN · off"])
                    }
                }
                Tile::Language => match l {
                    Lang::Hans => "简体",
                    Lang::Hant => "繁體",
                    Lang::En => "English",
                },
                other => other.label(l),
            };
            if lifted {
                out.stroke_circle(cx, cy, disc / 2.0, m.dp(1.6), ink.with_alpha(90));
                continue;
            }
            // 磁贴的底色与点亮色分开算：点亮的用强调色，没点亮的用「磁贴底色」里
            // 主人挑的那一个（没挑就还是原来的中性深灰）；图标墨色按圆钮自己的
            // 底色挑黑或白（2026-11-28 主人问：为什么动了底色启用色也变了）。
            let base_tint = match self.state.tile_tint {
                Some((r, g, b)) => Rgba::rgb(r, g, b),
                None => Rgba::rgb(53, 53, 55),
            };
            let lit = tile.lit(&self.state);
            let fill = if lit { t.pal.accent } else { base_tint };
            out.fill_circle(cx, cy, disc / 2.0, fill);
            let glyph = crate::color::ink_on(fill);
            Self::shade_glyph(out, &t, tile, lit, cx, cy, disc * 0.44, glyph);
            out.text_center(&f.body, label, cx, cy + disc / 2.0 + label_px, label_px, ink.with_alpha(226));
            if !editing {
                hits.push((grid.rect(i), ShadeHit::Tile(tile)));
                continue;
            }
            // 编辑时右上角一枚小叉：点它把这枚拿下来。圆钮本身接住拖拽。
            let badge = m.dp(19.0);
            let (bx, by) = (cx + disc / 2.0 - badge * 0.34, cy - disc / 2.0 + badge * 0.34);
            out.fill_circle(bx, by, badge / 2.0, Rgba::rgb(24, 24, 28));
            out.stroke_circle(bx, by, badge / 2.0, m.dp(1.3), white.with_alpha(120));
            let arm = badge * 0.24;
            out.line(bx - arm, by - arm, bx + arm, by + arm, m.dp(1.7), white.with_alpha(220));
            out.line(bx + arm, by - arm, bx - arm, by + arm, m.dp(1.7), white.with_alpha(220));
            hits.push((Rect::new(bx - badge / 2.0, by - badge / 2.0, badge, badge), ShadeHit::TileRemove(tile)));
            // 圆钮接拖拽，但比整格小一圈：小叉那一下先被它自己接住。
            hits.push((Rect::new(cx - disc / 2.0, cy - disc / 2.0, disc, disc), ShadeHit::Tile(tile)));
        }
        // 时间行最右端一枚圆钮：平常画一支笔，点一下进编辑；编辑时同一个位置
        // 换成勾，点一下收工。圆心跟最后一列磁贴圆钮对齐，竖直方向落在时间
        // 数字墨迹的中心线上（2026-11-22）。
        {
            let d = m.dp(34.0);
            let (last_cx, _) = grid.centre(3);
            let (tt, tb) = f.heading.ink(clock_px);
            let (cx, cy) = (last_cx, line + (tt + tb) / 2.0);
            out.fill_circle(cx, cy, d / 2.0, t.pal.accent.with_alpha(215));
            let stroke = m.dp(2.2);
            if editing {
                let s = d * 0.42;
                out.line(cx - s * 0.52, cy + s * 0.04, cx - s * 0.08, cy + s * 0.46, stroke, white);
                out.line(cx - s * 0.08, cy + s * 0.46, cx + s * 0.56, cy - s * 0.40, stroke, white);
            } else {
                icons::glyph(out, Icon::Pencil, cx, cy, d * 0.56, white);
            }
            let reach = d + m.dp(12.0);
            let which = if editing { ShadeHit::TilesDone } else { ShadeHit::TilesEdit };
            hits.push((Rect::new(cx - reach / 2.0, cy - reach / 2.0, reach, reach), which));

            // 固定在那支笔左边的一枚：切换主题（经典 ↔ 当前 Madrid），不占磁贴，
            // 也不随编辑态消失（2026-12-28）。样式与笔一致：强调色圆底 + 白图标。
            let tcx = cx - d - m.dp(10.0);
            let tcy = cy;
            out.fill_circle(tcx, tcy, d / 2.0, t.pal.accent.with_alpha(215));
            Self::shade_contrast(out, tcx, tcy, d * 0.5, (d * 0.5 * 0.075).max(m.dp(1.6)), white);
            hits.push((
                Rect::new(tcx - reach / 2.0, tcy - reach / 2.0, reach, reach),
                ShadeHit::ThemeToggle,
            ));
        }
        // 一枚都没摆时，那一段空着：写一句话，免得看着像没画出来。
        if self.state.tiles.is_empty() {
            let said = if editing {
                l.pick(["从下面挑几枚摆上来", "從下面挑幾枚擺上來", "Pick a few from below"])
            } else {
                l.pick(["点右上角那支笔摆磁贴", "點右上角那支筆擺磁貼", "Use the pencil to pick tiles"])
            };
            out.text(&f.body, said, m.margin, tiles_top + m.dp(20.0), m.dp(12.0), white.with_alpha(150), None);
        }
        // The backlight and the motor: two capsules side by side, each filled
        // from its left end as far as its value goes, with the mark alone at
        // its middle -- the name inside was never level with anything. A finger
        // anywhere on one slides it.
        let cap_h = m.dp(46.0);
        let cap_w = (w - m.margin * 2.0 - gap) / 2.0;
        let rows = self.state.tiles.len().div_ceil(4);
        let row = tiles_top + rows as f32 * (grid.row_h + gap) + m.dp(12.0);
        for (col, (which, hit)) in [
            (Slider::Brightness, ShadeHit::Brightness),
            (Slider::Vibration, ShadeHit::Vibration),
        ]
        .into_iter()
        .enumerate()
        {
            let value = match which {
                Slider::Brightness => self.state.brightness,
                Slider::Vibration => self.state.vibration,
                // 控制中心只有这两根；电池温度上限在充电页，主题那几根在
                // 主题颜色页（2026-11-28）。
                _ => 0.0,
            }
            .clamp(0.0, 1.0);
            let cap = Rect::new(m.margin + col as f32 * (cap_w + gap), row, cap_w, cap_h);
            out.fill_round_rect(cap.x, cap.y, cap.w, cap.h, cap.h / 2.0, white.with_alpha(26));
            // The fill keeps the capsule's own ends: narrow, it is still a
            // capsule, not a bar with one round corner.
            // 严格按值填：以前至少留一个圆宽，值小的时候左端总挂着一枚蓝圆，
            // 看着像「胶囊底下多了一条蓝边」（2026-11-29）。
            let filled = cap.w * value;
            if filled > 0.5 {
                out.fill_round_rect(cap.x, cap.y, filled.max(cap.h * 0.5), cap.h, cap.h / 2.0, t.pal.accent.with_alpha(210));
            }
            // The mark stands at the capsule's left end, level with its
            // middle, as a control's own icon does; the rest of the capsule is
            // the level it is set to.
            let (mx, my) = (cap.x + m.dp(26.0), cap.y + cap.h / 2.0);
            let size = m.dp(23.0);
            let ink = white.with_alpha(235);
            let stroke = (size * 0.075).max(m.dp(1.6));
            match which {
                // 只有温度上限不在这里画（它在充电页）；震动要三根竖条，
                // 原来这一行把震动一起吞了，右边那根胶囊就空着（2026-11-29）。
                Slider::ThermalLimit => {}
                Slider::Brightness => {
                    // A sun: its disc and eight rays.
                    out.fill_circle(mx, my, size * 0.19, ink);
                    for k in 0..8 {
                        let a = k as f32 * std::f32::consts::TAU / 8.0;
                        let (sin, cos) = a.sin_cos();
                        let (r0, r1) = (size * 0.30, size * 0.44);
                        out.line(mx + cos * r0, my + sin * r0, mx + cos * r1, my + sin * r1, stroke, ink);
                    }
                }
                Slider::Vibration => {
                    // Three bars, the middle one longer: a motor tapping.
                    for (i, tall) in [0.36f32, 0.68, 0.36].iter().enumerate() {
                        let x = mx + (i as f32 - 1.0) * size * 0.19;
                        let h = size * tall;
                        out.fill_round_rect(x - stroke * 0.5, my - h / 2.0, stroke, h, stroke * 0.5, ink);
                    }
                }
                // 主题颜色页那几根不画在这里（2026-11-28）。
                _ => {}
            }
            hits.push((cap, hit));
        }
        // 「设备状态」卡：在两根滑杆下面（2026-11-29 主人要求挪到底下）。
        // 左边一枚圆角小方块加手机图标，右边一行标题与一行读数。
        let card_h = m.dp(STATE_CARD_H);
        let card = Rect::new(m.margin, row + cap_h + m.dp(STATE_CARD_GAP), w - m.margin * 2.0, card_h);
        out.fill_round_rect(card.x, card.y, card.w, card.h, m.dp(20.0), ink.with_alpha(14));
        let badge = m.dp(34.0);
        let bx = card.x + m.dp(14.0);
        let by = card.y + (card.h - badge) / 2.0;
        out.fill_round_rect(bx, by, badge, badge, m.dp(10.0), t.pal.accent.with_alpha(235));
        icons::glyph(out, Icon::Phone, bx + badge / 2.0, by + badge / 2.0, badge * 0.62, white);
        let tx = bx + badge + m.dp(12.0);
        out.text(
            &f.body,
            l.pick(["设备状态", "裝置狀態", "Device"]),
            tx,
            card.y + m.dp(28.0),
            m.row_title_px,
            ink.with_alpha(240),
            None,
        );
        let mut parts: Vec<String> = Vec::new();
        if let Some(slot) = info.slot {
            parts.push(format!("{} 槽", slot.letter()));
        }
        if let Some(b) = info.battery.as_ref() {
            parts.push(format!("{}%", b.level));
            if let Some(tenths) = b.temp {
                parts.push(format!("{}°C", fmt::degrees(tenths)));
            }
            if b.charging() {
                parts.push(l.pick(["充电中", "充電中", "Charging"]).to_string());
            }
        }
        if !parts.is_empty() {
            let said = parts.join("   ");
            out.text(&f.body, &said, tx, card.y + m.dp(52.0), m.sub_px, ink.with_alpha(150), None);
        }

        // 编辑时滑条底下：还没摆上去的磁贴，点一下就上来。
        if editing {
            let add_top = row + cap_h + m.dp(STATE_CARD_GAP) + m.dp(STATE_CARD_H) + m.dp(16.0);
            let left = self.state.tiles_left();
            if left.is_empty() {
                let said = l.pick(["磁贴都摆上了", "磁貼都擺上了", "Every tile is on the sheet"]);
                out.text(&f.body, said, m.margin, add_top + m.dp(18.0), m.dp(12.5), ink.with_alpha(150), None);
            } else {
                // 候选已经三十几枚，平铺着找要扫很久：按「开关与动作」和「页面」
                // 分两段，一排七个、小一圈（2026-11-28）。
                let small = m.dp(30.0);
                let small_px = m.dp(8.5);
                let cols = 7;
                let slot_w = (w - m.margin * 2.0) / cols as f32;
                let pitch = small + m.dp(20.0);
                let mut top = add_top;
                let groups = [
                    (
                        l.pick(["开关与动作", "開關與動作", "Switches and actions"]),
                        left.iter().copied().filter(|tile| tile.screen().is_none()).collect::<Vec<_>>(),
                    ),
                    (
                        l.pick(["页面", "頁面", "Pages"]),
                        left.iter().copied().filter(|tile| tile.screen().is_some()).collect::<Vec<_>>(),
                    ),
                ];
                for (title, tiles) in groups {
                    if tiles.is_empty() {
                        continue;
                    }
                    out.text(&f.body, title, m.margin, top + m.dp(18.0), m.dp(11.5), ink.with_alpha(150), None);
                    for (k, tile) in tiles.iter().enumerate() {
                        let (col, line_no) = (k % cols, k / cols);
                        let cx = m.margin + slot_w * (col as f32 + 0.5);
                        let cy = top + m.dp(46.0) + line_no as f32 * pitch + small / 2.0;
                        // 墨色跟面板走：浅色（主题 0）与柔光（主题 2）面板是浅底，
                        // 写死白就是「看不见的按钮」—— 2026-12-02 用户截图里
                        // 「添加」那一段整片空的，就是这个。
                        out.stroke_circle(cx, cy, small / 2.0, m.dp(1.3), ink.with_alpha(115));
                        Self::shade_glyph(out, &t, *tile, false, cx, cy, small * 0.46, ink.with_alpha(200));
                        let name = tile.label(l);
                        // 名字太长就按格宽截：七列一格不到 200 像素。
                        let room = slot_w - m.dp(4.0);
                        let shown = if out.text_width(&f.body, name, small_px) <= room {
                            name.to_string()
                        } else {
                            let mut cut = name.to_string();
                            while !cut.is_empty() && out.text_width(&f.body, &cut, small_px) > room {
                                cut.pop();
                            }
                            cut
                        };
                        out.text_center(&f.body, &shown, cx, cy + small / 2.0 + m.dp(9.0), small_px, ink.with_alpha(180));
                        let reach = Rect::new(cx - slot_w / 2.0, cy - small / 2.0 - m.dp(3.0), slot_w, pitch - m.dp(6.0));
                        hits.push((reach, ShadeHit::TileAdd(*tile)));
                    }
                    let lines = tiles.len().div_ceil(cols);
                    top += m.dp(46.0) + lines as f32 * pitch - m.dp(6.0);
                }
            }
        }
        // 拖着的那一枚跟着手指走，画在所有东西上面。
        if let Some(drag) = self.shade_drag {
            let (cx, cy) = (drag.x, drag.y);
            let lit = drag.tile.lit(&self.state);
            let fill = if lit {
                t.pal.accent
            } else {
                match self.state.tile_tint {
                    Some((r, g, b)) => Rgba::rgb(r, g, b),
                    None => Rgba::rgb(53, 53, 55),
                }
            };
            out.fill_circle(cx, cy, disc * 0.58, Rgba::rgb(0, 0, 0).with_alpha(60));
            out.fill_circle(cx, cy, disc / 2.0 * 1.08, fill);
            Self::shade_glyph(out, &t, drag.tile, lit, cx, cy, disc * 0.44 * 1.08, crate::color::ink_on(fill));
        }
        self.shade_hits = hits;
    }

    /// 明暗各半的圆盘：右半填实、左半留空（切换主题按钮上的图标）。
    fn shade_contrast(out: &mut Canvas, cx: f32, cy: f32, size: f32, stroke: f32, ink: Rgba) {
        let r = size * 0.42;
        out.stroke_circle(cx, cy, r, stroke, ink);
        let mut pts = Vec::with_capacity(13);
        for k in 0..=12 {
            let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * k as f32 / 12.0;
            pts.push((cx + r * 0.9 * a.cos(), cy + r * 0.9 * a.sin()));
        }
        out.fill_convex(&pts, ink);
    }

    /// The mark a tile or a slider carries.
    fn shade_glyph(out: &mut Canvas, t: &Theme, tile: Tile, lit: bool, cx: f32, cy: f32, size: f32, ink: Rgba) {
        let m = &t.m;
        let stroke = (size * 0.075).max(m.dp(1.6));
        match tile {
            Tile::Screenshot => {
                // A camera: its body, the bump over its viewfinder, its lens.
                let (bw, bh) = (size * 0.74, size * 0.54);
                let top = cy - bh / 2.0 + size * 0.04;
                out.stroke_round_rect(cx - bw / 2.0, top, bw, bh, size * 0.13, stroke, ink);
                out.fill_round_rect(cx - size * 0.12, top - size * 0.10, size * 0.24, size * 0.11, size * 0.045, ink);
                out.stroke_circle(cx, top + bh / 2.0, size * 0.145, stroke, ink);
            }
            Tile::Record => {
                // A ring with a dot in it: the button a camera puts on its
                // screen, and red while it is recording.
                let ring = if lit { Rgba::rgb(240, 72, 72) } else { ink };
                out.stroke_circle(cx, cy, size * 0.40, stroke, ring);
                if lit {
                    out.fill_circle(cx, cy, size * 0.24, ring);
                } else {
                    out.fill_circle(cx, cy, size * 0.22, ink);
                }
            }
            other => {
                if let Some(icon) = other.icon() {
                    icons::glyph(out, icon, cx, cy, size, ink);
                }
            }
        }
    }

    /// Where the lock's knob slides: the bar drawn along the foot of it.
    pub(super) fn lock_track(&self) -> Rect {
        // The rect the confirm control draws is the one a finger has to land
        // on: its margins and height, not an inset of our own (2026-11-15, the
        // knob answered nowhere while these differed).
        // It is shorter than the page is wide, and centred: a control the whole
        // width of the screen reads as a bar rather than something to slide.
        let m = &self.theme().m;
        let wide = (m.w as f32 - m.margin * 2.0).min(m.dp(260.0));
        Rect::new((m.w as f32 - wide) / 2.0, m.h as f32 - m.dp(176.0), wide, m.dp(56.0))
    }

    /// The lock over the page: the phone's time, its battery, and the knob to
    /// slide along.
    fn compose_lock(&mut self, out: &mut Canvas, f: &Fonts, info: &DeviceInfo, clock: &str, drag: f32) {
        let t = self.theme();
        let m = &t.m;
        let (w, h) = (m.w as f32, m.h as f32);
        out.fill_rect(0.0, 0.0, w, h, Rgba::rgb(6, 6, 8).with_alpha(226));
        // The date under which the time stands, as a phone's lock screen shows.
        if let Ok(face) = f.face(400.0)
            && !self.state.date.is_empty()
        {
            let px = m.dp(20.0);
            let width = out.text_width(&face, &self.state.date, px);
            out.text(&face, &self.state.date, (w - width) / 2.0, h * 0.245, px, Rgba::rgb(158, 162, 172), None);
        }
        if let Ok(face) = f.face(600.0) {
            let px = m.dp(64.0);
            let baseline = h * 0.335;
            let width = out.text_width(&face, clock, px);
            out.text(&face, clock, (w - width) / 2.0, baseline, px, Rgba::rgb(236, 238, 242), None);
        }
        if let (Ok(face), Some(b)) = (f.face(400.0), info.battery.as_ref()) {
            // The level is always said, and while a cable is in, what it is
            // taking: 85% · 充电中 · 18W.
            let percent = format!("{}%", b.level);
            let note = match b.charging() {
                true => match b.watts() {
                    Some(watts) => format!("{percent} · {} · {watts:.0}W", crate::tr!(self.state.lang, "充电中", "充電中", "Charging")),
                    None => format!("{percent} · {}", crate::tr!(self.state.lang, "充电中", "充電中", "Charging")),
                },
                false => match b.watts() {
                    Some(watts) => format!("{percent} · {watts:.0}W"),
                    None => percent,
                },
            };
            let px = m.dp(18.0);
            let width = out.text_width(&face, &note, px);
            out.text(&face, &note, (w - width) / 2.0, h * 0.375, px, Rgba::rgb(150, 154, 164), None);
        }
        let track = self.lock_track();
        let label = crate::tr!(self.state.lang, "滑动解锁", "滑動解鎖", "Slide to unlock");
        // Drawn in the rect `lock_track` gives, which is also where the finger
        // has to land: a control across the whole page is a bar, not a slide.
        self.lock_rect = Some(widgets::confirm_in(out, &t, f, track, &label, false, drag));
    }

    /// The charging screen, `level` of the way over the page drawn on `out`.
    fn compose_charging(&mut self, out: &mut Canvas, f: &Fonts, info: &DeviceInfo, level: f32, now: u64) {
        let battery = info.battery.as_ref().expect("a cable went in on a phone whose battery is read");
        let (t, lang) = (self.theme(), self.state.lang);
        if !self.charge_art.as_ref().is_some_and(|a| a.shows(lang, battery)) {
            self.charge_art = Some(charge::Art::new(f, &t.m, lang, battery).expect("the screens' face takes the charging screen's weight"));
        }
        let since = self.charging.as_ref().map_or(now, |c| c.since);
        let dither = self.dither.get_or_insert_with(|| glow::Dither::new(out.w as usize, out.h as usize));
        let art = self.charge_art.as_ref().expect("drawn above");
        if level >= 1.0 {
            charge::draw(out, art, &t.m, battery.level, now.saturating_sub(since), dither);
        } else {
            let screen = self.charge_canvas.get_or_insert_with(|| Canvas::new(out.w, out.h));
            charge::draw(screen, art, &t.m, battery.level, now.saturating_sub(since), dither);
            out.lay(screen, 0, 0, level);
        }
    }

    /// The visible part of the page, pulled past an end if it is, its large
    /// title fading as it scrolls, the bar and its title over a scrolled
    /// page, the `<`, the page sliding in or out over or under the page
    /// left, the status bar, any message, and the back cue while a swipe
    /// from an edge is under way.
    fn compose_page(&mut self, out: &mut Canvas, f: &Fonts, info: &DeviceInfo, clock: &str, now: u64) {
        // A page opened is drawn from its left edge as it slides in.
        let opening = self.turn.as_ref().is_some_and(|t| !t.back);
        self.render(f, info, if opening { 0 } else { self.w });
        let screen = self.screen();
        let scroll = self.top().1;
        let offset = (scroll + self.overscroll(now)).round();
        let caret_on = match self.frame.as_ref().is_some_and(|fr| fr.caret.is_some()) {
            true => self.caret_up(screen, now),
            false => {
                self.blink = None;
                self.caret_shown = false;
                false
            }
        };
        if let Some(m) = &self.morph {
            if !m.at(now).1 {
                return self.compose_morph(out, f, info, clock, now, caret_on);
            }
            self.morph = None;
        }
        let t = self.theme();
        // 有壁纸时先把「壁纸 + 前景薄纱」铺到这一屏上：页面自己不带底色，
        // 不铺的话上一帧的字与卡片会留在屏幕上，滑起来就是「重影」
        // （2026-11-28 真机）。Madrid 皮肤没有相册壁纸，但每帧同样要铺一层
        // 实心底色清屏，不然快滑时上一帧的字会留在空白处（2026-12-28）。
        if self.state.wallpaper_paper.is_some() || self.state.skin == crate::theme::Skin::Madrid {
            self.paint_backdrop(out);
        }
        if let Some((which, track)) = self.knob.take() {
            self.paint_knob(&t, f, which, track);
        }
        if self.toast.as_ref().is_some_and(|m| now >= m.1) {
            self.toast = None;
        }
        let title = self.frame.as_ref().expect("rendered above").title.clone();
        // 四套配色：切到柔光或暗光时大标题要按新配色重画（2026-11-28）。
        let key = (title.clone(), self.state.theme);
        if self.titles.as_ref().is_none_or(|(k, _, _)| *k != key) {
            self.titles = Some((
                key,
                Blurs::new(widgets::big_title(&t, f, title.as_ref())),
                Blurs::new(widgets::small_title(&t, f, title.as_ref())),
            ));
        }
        if let Some(fold) = self.frame.as_ref().and_then(|fr| fr.fold) {
            let key = (fold.hint, self.state.dark);
            if self.search_words.as_ref().is_none_or(|(k, _)| *k != key) {
                self.search_words = Some((key, widgets::search_words(&t, f, fold.bar, fold.hint)));
            }
        }
        // 圆底用的是 `search`：缓存键跟着它的透明度走。
        let chip_alpha = t.pal.search.a;
        if self.chip.as_ref().is_none_or(|c| c.0 != t.dark || c.1 != chip_alpha) {
            let (art, x, y) = widgets::back_chip(&t);
            self.chip = Some((t.dark, chip_alpha, art, x, y));
        }
        let button = self.frame.as_ref().is_some_and(|fr| fr.button.is_some());
        if button && self.button_chip.as_ref().is_none_or(|c| c.0 != t.dark || c.1 != chip_alpha) {
            let (art, x, y) = widgets::button_chip(&t);
            self.button_chip = Some((t.dark, chip_alpha, art, x, y));
        }
        let slide = self.slid(now);
        // 切页时「两页之间那条缝」与「页面背后」填什么：有壁纸就让 `out` 上
        // 已经铺好的壁纸留着（`bed = None`），没有壁纸才填黑。以前这里一律
        // 填黑，有壁纸时缝里是黑的，页面的透明处又被黑压过 —— 真机上就是
        // 「切页有重影 / 一块块黑」（2026-11-29，照 v0.5.15 原文）。
        let bed: Option<[u8; 4]> = match self.state.wallpaper_paper {
            Some(_) => None,
            None => Some([0, 0, 0, 255]),
        };
        if self.frame.as_ref().is_some_and(|fr| fr.hero.is_none()) {
            // What of the page is on screen, drawn if it has not been yet.
            // While it slides in, that is its columns come in, and a
            // quarter of the screen more each frame, so it is drawn across
            // early in the slide; all of it once a row of it is held.
            let wide = match (slide, &self.turn) {
                (Some((at, _, _)), Some(turn)) if !turn.back && self.row_press.is_none() => {
                    (self.w - at.clamp(0, self.w as i32) as u32).max(self.cols + self.w / 4)
                }
                _ => self.w,
            };
            self.draw_cols(f, info, wide);
            self.draw_rows(f, info, offset, offset + self.h as f32);
        }
        // The row a finger holds, drawn once more as held down when it
        // starts darkening, and only that row: a finger that moves on
        // before then never waits for it.
        if let (Some(press), None) = (self.row_press.filter(|p| now >= p.rise), &self.row_art) {
            let page = &self.frame.as_ref().expect("rendered above").canvas;
            let (x, y, w, h) = row_part(press.rect, page);
            let pressed = t.pressed();
            let band = Band { rows: (y, y + h), cols: (x, x + w) };
            let cx = Ctx { t: &pressed, f, info, state: &self.state, term: self.term.as_ref(), band: Some(band) };
            let down = pages::render(screen, &cx).canvas;
            assert_eq!((down.w, down.h), (page.w, page.h), "a page held down is laid out as it was");
            self.row_art = Some((page.crop(x, y, w, h), down.crop(x, y, w, h)));
        }
        // 标题旁那几枚圆钮的命中框每帧重算：页面换了就没有旧的。
        self.bar_chip_rects.clear();
        let view = View {
            scroll,
            offset,
            bar: self.bar.level(now),
            title: self.title.level(now),
            light: self.light(offset),
            caret: caret_on,
            row: self.row_press.map_or(0.0, |p| p.level(now)),
            pressing: self.pressing(),
        };
        match slide {
            Some((at, shift, dim)) => {
                // The page shown is drawn on its own canvas, once for as
                // long as it shows the same, and slid from there with the
                // page left.
                // A page opened shows nothing of itself until its edge comes
                // in from the right: the page left alone shows.
                let back = self.turn.as_ref().expect("sliding").back;
                if !back && at >= self.w as i32 {
                    let left = &self.turn.as_ref().expect("sliding").left;
                    out.slide_over(left, left, at, shift, dim, self.corners, bed);
                } else {
                    let still = self.frame.as_ref().is_some_and(|fr| fr.hero.is_none());
                    let page = match self.layer.take() {
                        Some((shown, c)) if still && shown == view => c,
                        kept => {
                            let mut c = kept.map(|(_, c)| c).unwrap_or_else(|| Canvas::new(out.w, out.h));
                            // 这一页要拿去滑，先铺一遍底（壁纸 + 前景薄纱）：
                            // 页面自己不带底色，不铺的话滑过去那几帧两页的空白
                            // 处会把壁纸打掉，看着就是闪一下（2026-11-28）。
                            self.paint_backdrop(&mut c);
                            self.paint_page(&mut c, &t, Some((f, info)), &view);
                            c
                        }
                    };
                    let turn = self.turn.as_ref().expect("sliding");
                    let (front, behind) = if back { (&turn.left, &page) } else { (&page, &turn.left) };
                    out.slide_over(front, behind, at, shift, dim, self.corners, bed);
                    self.layer = Some((view, page));
                }
            }
            None => {
                self.layer = None;
                self.paint_page(out, &t, Some((f, info)), &view);
            }
        }
        self.shown = Some(view);

        widgets::status_bar(out, &t, f, &self.bar(clock, info), t.pal.status);
        if let Some((text, _)) = &self.toast {
            widgets::toast(out, &t, f, text);
        }
        match self.drag {
            Drag::Edge { start, from_left, armed, x, cy } => {
                let travel = if from_left { x - start } else { start - x };
                widgets::back_cue(out, &t, from_left, cy, widgets::back_cue_depth(&t, travel), armed);
            }
            _ => {
                if let Some((from_left, cy, s)) = self.cue {
                    widgets::back_cue(out, &t, from_left, cy, s.at(now).0.max(0.0), false);
                }
            }
        }
    }

    /// Draw the page shown as `view` has it: all of it but the status bar,
    /// any message and the back cue, which lie over every page. Rows of its
    /// long list come into view are drawn with `fresh`; a page drawn again
    /// as it last showed has them drawn already.
    pub(super) fn paint_page(&mut self, out: &mut Canvas, t: &Theme, fresh: Option<(&Fonts, &DeviceInfo)>, view: &View) {
        let m = t.m;
        let screen = self.screen();
        let (scroll, offset, pressing) = (view.scroll, view.offset, view.pressing);
        // The light goes over its control, in the part of the screen the
        // control is drawn in, under whatever is laid over that part.
        let shine = |out: &mut Canvas, part: Group| {
            if let Some((g, r, radius, tint)) = view.light
                && g == part
            {
                out.fill_round_rect(r.x, r.y, r.w, r.h, radius, tint);
            }
        };
        let frame = self.frame.as_ref().expect("a page is drawn from its frame");
        let (_, big, small) = self.titles.as_mut().expect("a page's titles are drawn with it");
        // The row a finger holds darkens as part of the page, under what is
        // laid over the page.
        let press_row = |out: &mut Canvas| {
            if let (Some(press), Some((was, is))) = (self.row_press, &self.row_art) {
                let (x, y, _, _) = row_part(press.rect, &frame.canvas);
                out.relay(was, is, x as i32, y as i32 - offset as i32, view.row);
            }
        };

        if let Some(art) = &frame.hero {
            // The field fills the screen and fades as the page scrolls; the
            // cards scroll over it. The version and the author's line fade
            // and shrink away first, then the wordmark.
            let glow = self.glow.as_ref().expect("the About page keeps its field");
            let fade = (1.0 - scroll / m.dp(ABOUT_FIELD_DP)).clamp(0.0, 1.0);
            let top = (widgets::bar_bottom(t) + m.dp(ABOUT_FIELD_DP)) / m.h as f32;
            let field = glow::sample(glow, out.w as usize, out.h as usize, FIELD_CELL, top, t.pal.bg, fade);
            let dither = self.dither.get_or_insert_with(|| glow::Dither::new(out.w as usize, out.h as usize));
            glow::paint(out, &field, fade, &glow::Layer { canvas: &frame.canvas, runs: &art.runs, offset: offset as isize }, dither);
            press_row(out);
            let range = m.dp(ABOUT_LOGO_DP) - widgets::bar_bottom(t);
            let v = (scroll / range).clamp(0.0, 1.0);
            art.version.draw_scaled(out, 0.0, 0.0, 1.0 - 0.1 * v, t.hero.version, 1.0 - v);
            art.author.draw_scaled(out, 0.0, 0.0, 1.0 - 0.1 * v, t.hero.version, 1.0 - v);
            let l = ((scroll - range) / m.dp(ABOUT_LOGO_FADE_DP)).clamp(0.0, 1.0);
            glow::ink_wordmark(out, &field, &glow.look().ink, &art.wordmark, 1.0 - 0.1 * l, 1.0 - l, fade, dither);
        } else {
            // The page rows on screen above a long list's rows, those rows,
            // and the page colour past the ends; every pixel is written
            // once.
            let h = out.h as f32;
            let span = frame.rows.as_ref().map(|r| ((r.edges[0] - offset).clamp(0.0, h), (r.bottom() - offset).clamp(0.0, h)));
            let (list_top, list_end) = span.unwrap_or((h, h));
            let first = (-offset).clamp(0.0, h) as usize;
            let last = (frame.canvas.h as f32 - offset).clamp(first as f32, list_top) as usize;
            if first < last {
                let from = offset as i32 + first as i32;
                out.put_rows(&frame.canvas, from, from + (last - first) as i32, first as i32);
            }
            // 有壁纸时一律不补白：`frame.bg` 的 rgb 是「壁纸 + 薄纱」的平均色，
            // 一旦某处 alpha 不是 0，补出来就是整块实色 —— 分区管理页第一行
            // 透壁纸、往下全成 (55,58,63) 就是这么来的（2026-11-29 真机）。
            let fill = if self.state.wallpaper_paper.is_some() { frame.bg.with_alpha(0) } else { frame.bg };
            out.fill_rect(0.0, 0.0, out.w as f32, first as f32, fill);
            out.fill_rect(0.0, last as f32, out.w as f32, list_top - last as f32, fill);
            let below = list_end.max(last as f32);
            out.fill_rect(0.0, below, out.w as f32, h - below, fill);
            if let Some(rows) = &frame.rows {
                // A long list's rows on screen, each drawn when it first
                // shows. Those more than half a screen away are let go, and
                // their canvases drawn over again for the rows coming in, as
                // a list view recycles its rows.
                let near = rows.within(offset - h * NEAR_SCREENS, offset + h * (1.0 + NEAR_SCREENS));
                self.spare.extend(self.drawn.extract_if(.., |(i, _)| !near.contains(i)).map(|(_, c)| c));
                for i in rows.within(offset, offset + h) {
                    let k = match self.drawn.iter().position(|(j, _)| *j == i) {
                        Some(k) => k,
                        None => {
                            let (f, info) = fresh.expect("a page drawn again as it last showed has its rows in view drawn");
                            let mut c = self.spare.pop().unwrap_or_else(|| Canvas::new(out.w, 0));
                            c.resize((rows.edges[i + 1] - rows.edges[i]) as u32);
                            // 回收来的画布比这一行高的时候留着上一行的像素：行是
                            // 透明底直接叠在页面上的，不擦干净就两行字互相压着
                            // （2026-11-28 真机上分区表就是这样花掉的）。
                            c.clear(Rgba { r: 0, g: 0, b: 0, a: 0 });
                            let cx = Ctx { t, f, info, state: &self.state, term: self.term.as_ref(), band: None };
                            pages::row(screen, &cx, i, &mut c);
                            self.drawn.push((i, c));
                            self.drawn.len() - 1
                        }
                    };
                    out.put(&self.drawn[k].1, (rows.edges[i] - offset) as i32);
                }
            } else {
                // Off a long list, its rows' canvases are not kept.
                self.spare.clear();
            }
            press_row(out);
            if let Some(fold) = &frame.fold {
                let (_, words) = self.search_words.as_ref().expect("a folding search bar's words are made with its page");
                fold.draw(out, t, words, offset);
            }
            if frame.header {
                // 大标题钉在原地，只按实际滚动的多少淡出，不再跟着页面上移，
                // 也不让折叠搜索条把它的淡出拖住（2026-12-12 用户：标题要固定、
                // 滚动时隐藏，别跟着滑）。滚过去之后顶栏那枚小标题照旧接管。
                let level = (1.0 - scroll / m.dp(TITLE_FADE_DP)).clamp(0.0, 1.0);
                draw_faded(out, big, 0.0, 0.0, t.pal.text, level, (1.0 - level) * m.dp(TITLE_BLUR_DP));
                // 页面自己画在标题旁的那几枚圆钮（文件管理）：跟标题一起淡出，
                // 位置也钉住，不再随滚动挪（2026-11-24 / 2026-12-12）。
                if let Some((art, x, y)) = &frame.title_art {
                    out.lay(art, *x as i32, *y as i32, level);
                    for hit in &frame.bar_hits {
                        self.bar_chip_rects.push((
                            Rect { x: hit.rect.x + *x, y: hit.rect.y + *y, ..hit.rect },
                            hit.action,
                        ));
                    }
                }
            }
        }
        // The search page's round button and the home page's search bar
        // darken at once under a finger.
        if let Some(a) = pressing.filter(|a| matches!(a, Action::CloseSearch | Action::Open(Screen::About))) {
            let r = frame.hits.iter().find(|h| h.action == a).expect("a button held down is on its page").rect;
            match frame.shown(r, offset) {
                Some(r) if a == Action::CloseSearch => widgets::cancel_held(out, t, r),
                Some(r) => widgets::card_held(out, t, r),
                None => {}
            }
        }
        if let Some(caret) = frame.caret.as_ref().filter(|_| view.caret) {
            out.lay(&caret.art, caret.x, caret.y - offset as i32, 1.0);
        }
        let bar = view.bar;
        let strip = frame.pinned.as_ref().map(|p| (p, pinned_top(t, p, offset)));
        shine(out, Group::Page);
        // 带壁纸的页面（`frame.bg` 的 alpha 是 0）不铺遮罩：那一条实色带就是
        // 用户说的「上滑时顶上两条黑/灰」。顶栏直接压壁纸，图标与标题照样清楚
        // （2026-11-29）。
        if bar > 0.0 && frame.bg.a > 0 {
            match strip {
                // The strip under the bar is veiled with it, and the list
                // thins out below the strip.
                // 遮罩要用「页面上那一层的实际颜色」并不透明：带壁纸的页面
                // `frame.bg` 的 alpha 是 0，照着它画等于什么都没画 —— 上滑时
                // 顶栏就是两条灰黑的空带（2026-11-29 真机）。
                Some((p, top)) => widgets::strip_mask(out, t, frame.bg.with_alpha(255), bar, top.round(), top.round() + p.canvas.h as f32),
                None => {
                    let stops = if frame.hero.is_some() { &widgets::ABOUT_BAR_MASK[..] } else { &widgets::BAR_MASK[..] };
                    widgets::bar_mask(out, t, stops, frame.bg.with_alpha(255), bar);
                }
            }
        }
        if let Some((p, top)) = strip {
            out.put(&p.canvas, top.round() as i32);
            shine(out, Group::Strip);
        }
        if let Some(d) = &frame.dock {
            out.put(&d.canvas, (out.h - d.canvas.h) as i32);
            shine(out, Group::Dock);
        }
        if frame.back {
            let (_, _, chip, x, y) = self.chip.as_ref().expect("a page's `<` is drawn with it");
            out.lay(chip, *x, *y, bar);
            if pressing == Some(Action::Back) {
                widgets::back_held(out, t);
            } else {
                widgets::back_arrow(out, t, t.pal.text);
            }
        }
        if let Some((glyph, action)) = frame.button {
            let (_, _, chip, x, y) = self.button_chip.as_ref().expect("a page's round button is drawn with its chip");
            out.lay(chip, *x, *y, bar);
            if pressing == Some(action) {
                widgets::button_held(out, t, glyph);
            } else {
                widgets::button_glyph(out, t, glyph, t.pal.text);
            }
        }
        // A strip of round buttons the page draws for itself, right of `<`.
        if let Some(art) = &frame.bar_art {
            let back = widgets::back_rect(t);
            let (ax, ay) = (
                (back.x + back.w + m.dp(10.0)) as i32,
                (back.y + (back.h - art.h as f32) / 2.0) as i32,
            );
            // 顶栏还没淡入时（页面刚打开、大标题还在），这四枚就已经该看得见：
            // 两个层次取大的那个，滚下去的过渡里也不会闪一下。
            out.lay(art, ax, ay, bar.max(view.title));
            for hit in &frame.bar_hits {
                self.bar_chip_rects.push((Rect { x: hit.rect.x + ax as f32, y: hit.rect.y + ay as f32, ..hit.rect }, hit.action));
            }
        }
        if frame.back || frame.button.is_some() || frame.bar_art.is_some() {
            shine(out, Group::Fixed);
        }
        // 页面滚下去、大标题淡出以后，顶栏那枚小标题也不再画：用户要的是
        // 「滑动时标题隐藏」，不要它固定吸在顶上（2026-12-12）。
        let level = 0.0;
        let blur = if frame.hero.is_some() { 0.0 } else { (1.0 - level) * m.dp(TITLE_BLUR_DP) };
        draw_faded(out, small, 0.0, 0.0, t.pal.text, level, blur);
    }

    /// Where a page sliding in over the page left, or the page left
    /// sliding off, stands at `now`: how many pixels from the left edge the
    /// page in front stands, how many left of where it rests the page
    /// behind, and how dark that is; nothing once the slide is over. See
    /// [`Turn`].
    fn slid(&mut self, now: u64) -> Option<(i32, i32, f32)> {
        let turn = self.turn.as_mut()?;
        let spring = *turn.spring.get_or_insert_with(|| {
            if turn.back {
                Spring::new(now, -1000.0, 0.0, BACK_PERIOD)
            } else {
                Spring::new(now, 1000.0, -OPEN_SPEED * 1000.0, OPEN_PERIOD)
            }
        });
        let (x, done) = spring.at(now);
        if done {
            self.backdrop = self.turn.take().map(|t| t.left);
            return None;
        }
        // Where the page in front stands, in screen widths from the left
        // edge.
        let along = if turn.back { 1.0 + x / 1000.0 } else { x / 1000.0 };
        let w = self.w as f32;
        // 有壁纸时后面那一页不压暗：两页都把壁纸铺在自己画布上，压暗就等于
        // 把壁纸压成一层灰再亮回来 —— 真机上看着就是「切页反色 / 重影」。没有
        // 壁纸才按上游那样压（浅色主题下两页要分得出来）。
        let dim = if self.state.wallpaper_paper.is_some() {
            0.0
        } else {
            BEHIND_DIM * (1.0 - along)
        };
        Some(((along * w).round() as i32, (BEHIND_SHIFT * w * (1.0 - along)).round() as i32, dim))
    }

    /// Whether the cursor of the text field on `screen` shows at `now`: it
    /// comes up whole on each page it shows on and at each edit, then
    /// blinks.
    fn caret_up(&mut self, screen: Screen, now: u64) -> bool {
        let key = (screen, self.edits);
        if self.blink.is_none_or(|(s, e, _)| (s, e) != key) {
            self.blink = Some((screen, self.edits, now));
        }
        self.caret_shown = self.blink_at(now).is_some_and(|(on, _)| on);
        self.caret_shown
    }

    /// Draw the search bar on its way between the home page and the search
    /// page; see [`Morph`].
    fn compose_morph(&mut self, out: &mut Canvas, f: &Fonts, info: &DeviceInfo, clock: &str, now: u64, caret_on: bool) {
        // 搜索页进出这一路自己接管整块画布，得先铺一遍壁纸（2026-11-28）。
        self.paint_backdrop(out);
        let t = self.theme();
        let m = t.m;
        let mut morph = self.morph.take().expect("composing it");
        let (q, _) = morph.at(now);
        let (field, _) = widgets::search_layout(&t);
        let home = Rect::new(m.margin, m.content_top - morph.scroll, m.w as f32 - m.margin * 2.0, m.search_h);
        let along = |a: f32, b: f32| a + (b - a) * q;
        let bar = Rect::new(m.margin, along(home.y, field.y), along(home.w, field.w), m.search_h);
        let rise = bar.y - home.y;
        if !morph.into {
            // The home page's rows coming down with its bar.
            self.draw_rows(f, info, morph.scroll - rise, morph.scroll - rise + m.h as f32);
        }
        let frame = self.frame.as_ref().expect("rendered above");
        out.fill_rect(0.0, 0.0, out.w as f32, out.h as f32, frame.bg);
        if morph.into {
            // The search page's keyboard and what it shows under its
            // field, from its frame; that comes in once the bar is nearly
            // there.
            let (_, keys_top) = *morph.keyboard.get_or_insert_with(|| keyboard_strip(&t, frame));
            let (body, top) = morph.body.get_or_insert_with(|| {
                let top = (field.y + field.h).ceil() as i32;
                let mut body = Canvas::new(frame.canvas.w, (keys_top - top).max(0) as u32);
                body.put_rows(&frame.canvas, top, keys_top, 0);
                (body, top)
            });
            let (delay, span) = MORPH_BODY_MS;
            out.lay(body, 0, *top, (now.saturating_sub(morph.start + delay) as f32 / span as f32).min(1.0));
        } else {
            // The home page under its bar comes down with it.
            let below = m.content_top + m.search_h;
            out.put_rows(&frame.canvas, below.floor() as i32, frame.canvas.h as i32, (below - morph.scroll + rise).floor() as i32);
        }
        let title = morph.title.get_or_insert_with(|| Blurs::new(widgets::big_title(&t, f, pages::HOME_TITLE)));
        // 首页标题钉住、按实际滚动淡出（2026-12-12 用户：所有界面标题固定、
        // 滚动时隐藏，别跟着页面滑）；搜索框 morph 打开时也照旧淡出。
        let sc = self.top().1;
        let level = (1.0 - q / MORPH_TITLE_GONE).clamp(0.0, 1.0)
            * (1.0 - sc / m.dp(TITLE_FADE_DP)).clamp(0.0, 1.0);
        draw_faded(out, title, 0.0, rise, t.pal.text, level, (1.0 - level) * m.dp(TITLE_BLUR_DP));
        if let Some((keys, top)) = &morph.keyboard {
            out.put(keys, (*top as f32 + (1.0 - q) * keys.h as f32).round() as i32);
        }
        widgets::search_capsule(out, &t, f, bar, self.state.lang.pick(pages::SEARCH_HINT));
        // The cursor shows from the start, going up with the field.
        if let Some(caret) = frame.caret.as_ref().filter(|_| morph.into && caret_on) {
            out.lay(&caret.art, caret.x, caret.y + (bar.y - field.y).round() as i32, 1.0);
        }
        let (disc, cross) = morph.cancel.get_or_insert_with(|| {
            let (disc, cross) = widgets::cancel_art(&t);
            (Blurs::new(disc), Blurs::new(cross))
        });
        let shown = ((q - MORPH_CANCEL.0) / (MORPH_CANCEL.1 - MORPH_CANCEL.0)).clamp(0.0, 1.0);
        let blur = (1.0 - shown) * m.dp(MORPH_CANCEL_BLUR_DP);
        draw_faded(out, disc, 0.0, 0.0, t.pal.search, shown, blur);
        draw_faded(out, cross, 0.0, 0.0, t.pal.text, shown, blur);
        self.morph = Some(morph);
        widgets::status_bar(out, &t, f, &self.bar(clock, info), t.pal.status);
        if let Some((text, _)) = &self.toast {
            widgets::toast(out, &t, f, text);
        }
    }

    /// Put the page back where it rests, for a page just opened or returned
    /// to; its first frame shows the bar as its scroll has it.
    pub(super) fn settle_page(&mut self) {
        self.height = 0.0;
        self.fling = None;
        self.glide = None;
        self.pull = 0.0;
        self.bounce = None;
        self.seek = None;
        self.adjusting = false;
        self.titles = None;
        self.glow = None;
        self.row_press = None;
        self.row_art = None;
        let hero = self.screen() == Screen::About;
        self.title = title_fade(hero);
        self.bar = bar_fade(hero);
        self.snap = true;
    }

    /// Show the user what the runtime has to say about work it was asked
    /// to do.
    pub fn report(&mut self, text: &str, now: u64) {
        self.say(text, now);
    }

    /// The screenshot [`Effect::Screenshot`] asked for went where `saved`
    /// says, or did not, as the system says why.
    pub fn screenshot_saved(&mut self, saved: Result<Shot, String>, now: u64) {
        let l = self.state.lang;
        let text = match saved {
            Ok(Shot::Album) => l.pick(fmt::SCREENSHOT_SAVED).to_string(),
            Ok(Shot::Held) => l.pick(fmt::SCREENSHOT_HELD).to_string(),
            Err(why) => fmt::screenshot_failed(l, &why),
        };
        self.say(&text, now);
    }

    /// The screenshots held while the owner's storage was closed did not go
    /// into the gallery's once it opened, as the system says why.
    pub fn screenshots_not_kept(&mut self, why: &str, now: u64) {
        self.say(&fmt::screenshots_not_kept(self.state.lang, why), now);
    }


    /// File transfer could not be turned on or off as the switch says: it
    /// shows how it stands, and why.
    pub fn file_transfer_failed(&mut self, on: bool, why: &str, now: u64) {
        self.state.file_transfer = on;
        self.refresh();
        self.say(why, now);
    }

    pub(super) fn say(&mut self, text: &str, now: u64) {
        self.toast = Some((text.to_string(), now + TOAST_MS));
        self.dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::testing::*;
    use skyward_info::Charge;

    #[test]
    fn a_page_drawn_a_band_at_a_time_is_the_page_drawn_whole() {
        let (f, i) = (fonts(), info());
        let state = State::default();
        // The About page lies over its field and is drawn whole.
        let screens = [
            Screen::Decrypt,
            Screen::Home,
            Screen::Settings,
            Screen::Reboot,
            Screen::Wipe,
            Screen::Mount,
            Screen::Install,
            Screen::Choose(Place::Storage),
            Screen::Specs,
            Screen::ScreenOff,
            Screen::Search,
            Screen::Backup,
            Screen::Restore,
            Screen::HomeOrder,
            Screen::HomeSection,
            Screen::HomeIcon,
            Screen::EntryName,
            Screen::HomeTitle,
            Screen::Layout,
            Screen::LayoutBrowse,
            Screen::HomeSectionView,
            Screen::FileTransfer,
            Screen::Files,
            Screen::Terminal,
            Screen::Language,
            Screen::TimeZone,
            Screen::Logs,
            Screen::Update,
            Screen::SkywardUpdate,
            Screen::License,
            Screen::FontLicense,
            Screen::Slot,
            Screen::Fastboot,
            Screen::Erase,
            Screen::CantStart,
            Screen::Unhandled,
        ];
        for t in [Theme::light(W, H, PPD), Theme::dark(W, H, PPD).pressed()] {
            for screen in screens {
                let cx = |band| Ctx { t: &t, f: &f, info: &i, state: &state, term: None, band };
                let whole = pages::render(screen, &cx(None)).canvas;
                let row = whole.w as usize * 4;
                let differs = |c: &Canvas| c.data.chunks(row).zip(whole.data.chunks(row)).position(|(a, b)| a != b);
                // Cuts through cards, text and icons, and a band one row
                // tall, the bands joined one under another.
                let mut cuts: Vec<u32> = [0, 1, 377, 1201, 3000, 3001, 4444, u32::MAX].map(|k| k.min(whole.h)).to_vec();
                cuts.dedup();
                let mut joined: Option<Canvas> = None;
                for rows in cuts.windows(2) {
                    let part = pages::render(screen, &cx(Some(Band { rows: (rows[0], rows[1]), cols: (0, W) }))).canvas;
                    assert_eq!((part.h, part.held()), (whole.h, rows[0]..rows[1]), "{screen:?}: a band is laid out as the whole");
                    match &mut joined {
                        Some(c) => c.join(&part),
                        None => joined = Some(part),
                    }
                }
                let joined = joined.expect("a page has rows");
                assert!(joined.whole(), "{screen:?}: the bands make the whole");
                assert_eq!(differs(&joined), None, "{screen:?}: the first row drawn otherwise in bands");
                // The page drawn across a part at a time, as one sliding
                // in, into a canvas holding all of it: cuts through cards
                // and text, and a part one column wide.
                let mut across = Canvas::unfilled(W, whole.h, 0..whole.h);
                for cols in [0, 1, 333, 720, W - 1, W].windows(2) {
                    let part = pages::render(screen, &cx(Some(Band { rows: (0, whole.h), cols: (cols[0], cols[1]) }))).canvas;
                    assert_eq!(part.cols(), cols[0]..cols[1], "{screen:?}: a part across holds its columns");
                    across.replace(&part);
                }
                assert_eq!(differs(&across), None, "{screen:?}: the first row drawn otherwise across");
            }
        }
    }

    #[test]
    fn a_page_at_rest_draws_the_rows_below_the_screen_a_band_at_a_time() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        app.compose(&mut Canvas::new(W, H), &f, &i, "12:00", 0);
        assert_eq!(app.frame.as_ref().unwrap().canvas.held(), 0..H, "the page shown has the rows on screen drawn");
        let mut bands = 1;
        while app.draw_ahead(&f, &i) {
            bands += 1;
        }
        let t = app.theme();
        let whole = pages::render(Screen::Settings, &Ctx { t: &t, f: &f, info: &i, state: &app.state, term: None, band: None }).canvas;
        let page = &app.frame.as_ref().unwrap().canvas;
        assert!(whole.h > H, "a page longer than the screen, drawn in {bands} more bands");
        assert!(page.whole() && page.data == whole.data, "the page drawn a band at a time is the page drawn whole");
    }

    #[test]
    fn a_page_typed_on_draws_again_only_what_changed_and_shows_what_it_would_drawn_anew() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Search, W, H, PPD);
        let mut out = Canvas::new(W, H);
        app.compose(&mut out, &f, &i, "12:00", 0);
        let anew = |app: &App| {
            let t = app.theme();
            pages::render(Screen::Search, &Ctx { t: &t, f: &f, info: &i, state: &app.state, term: None, band: None })
        };
        for cap in [Cap::Char('b'), Cap::Char('f'), Cap::Space, Cap::Backspace, Cap::Shift, Cap::Char('q')] {
            let (x, y) = spot(&mut app, &f, &i, Action::Type(cap));
            app.touch(Touch::Down(x, y), &f, 0);
            assert!(app.frame.is_some() && !app.stale.is_empty() || cap == Cap::Shift, "{cap:?}: the key held is drawn again on its own");
            app.compose(&mut out, &f, &i, "12:00", 0);
            assert!(app.frame.as_ref().unwrap().canvas.data == anew(&app).canvas.data, "{cap:?} held down");
            app.touch(Touch::Up, &f, 0);
            app.compose(&mut out, &f, &i, "12:00", 0);
            let (drawn, fresh) = (app.frame.as_ref().unwrap(), anew(&app));
            assert!(drawn.canvas.data == fresh.canvas.data, "{cap:?} typed");
            assert_eq!(drawn.hits.iter().map(|h| h.action).collect::<Vec<_>>(), fresh.hits.iter().map(|h| h.action).collect::<Vec<_>>(), "{cap:?} typed");
        }
        assert_eq!(app.state.search, "bfQ");
    }

    #[test]
    fn the_home_card_tells_of_a_battery_too_low_to_install_on() {
        let f = fonts();
        // Where the first row under the card starts: the card is that much
        // taller with a notice in it.
        let under = |i: &DeviceInfo| {
            let mut app = App::new(Screen::Home, W, H, PPD);
            app.frame(&f, i).hits.iter().find(|h| h.action == Action::Open(Screen::Install)).expect("an install row").rect.y
        };
        let plain = under(&info());
        assert!(under(&DeviceInfo { battery: Some(battery_at(19, Charge::Discharging)), ..info() }) > plain, "short of 20% unplugged");
        assert_eq!(under(&DeviceInfo { battery: Some(battery_at(20, Charge::Discharging)), ..info() }), plain);
        assert!(under(&DeviceInfo { battery: Some(battery_at(14, Charge::Charging)), ..info() }) > plain, "short of 15% charging");
        assert_eq!(under(&DeviceInfo { battery: Some(battery_at(16, Charge::Charging)), ..info() }), plain);
        let (title, note) = fmt::battery_low(Lang::Hans, 14, true);
        assert_eq!((title.as_str(), note.as_str()), ("电量仅剩 14%", "充电至 15% 以上才能安装"));
    }

    #[test]
    fn the_home_card_tells_of_a_restart_into_the_other_slot_and_opens_the_slot_page() {
        let f = fonts();
        let i = DeviceInfo { slot: Some(Slot::B), ..info() };
        let mut app = App::new(Screen::Home, W, H, PPD);
        let slots = |active| BootSlots { active, bootable: [true, true], successful: [true, true] };
        app.set_boot_slots(Ok(slots(Slot::B)));
        assert!(app.frame(&f, &i).hits.iter().all(|h| h.action != Action::Open(Screen::Slot)), "the slot it runs from starts next");
        app.set_boot_slots(Ok(slots(Slot::A)));
        assert_eq!(tap(&mut app, &f, &i, Action::Open(Screen::Slot)), vec![Effect::ReadSlots]);
        assert_eq!(app.screen(), Screen::Slot);
        assert_eq!(fmt::next_boot(Lang::Hans, Slot::A, Slot::B), ("重启后从 A 槽位启动".into(), "当前运行的是 B 槽位".into()));
    }

    #[test]
    fn the_status_bar_carries_the_slot_the_data_partitions_lock_and_the_temperature() {
        let i = DeviceInfo { slot: Some(Slot::B), battery: Some(battery_at(64, Charge::Charging)), ..info() };
        let mut app = App::new(Screen::Home, W, H, PPD);
        let bar = app.bar("12:00", &i);
        assert_eq!((bar.slot, bar.temp, bar.battery), (Some("B"), Some(352), Some((64, Some(Bolt::Charging)))), "the temperature to the tenth");
        let quick = DeviceInfo { battery: Some(skyward_info::Battery { quick: true, ..battery_at(64, Charge::Charging) }), ..info() };
        assert_eq!(app.bar("12:00", &quick).battery, Some((64, Some(Bolt::Quick))), "a quick charger draws the stock bar's quick bolt");
        let out = DeviceInfo { battery: Some(battery_at(64, Charge::Discharging)), ..info() };
        assert_eq!(app.bar("12:00", &out).battery, Some((64, None)), "no bolt with the cable out");
        let lock = |app: &mut App, data: Data| {
            app.state.data = data;
            app.bar("12:00", &i).data
        };
        assert_eq!(lock(&mut app, Data::Locked { user: 0, keys: Keys::Digits, checking: false }), Some(false), "shut while its files are out of reach");
        assert_eq!(lock(&mut app, Data::Open), Some(true));
        assert_eq!(lock(&mut app, Data::Erased), None, "nothing to open once wiped");
        let none = app.bar("12:00", &info());
        assert_eq!((none.slot, none.temp), (None, None), "a phone without slots or a fuel gauge");
    }

    #[test]
    fn the_cursor_blinks_and_comes_up_whole_at_each_edit() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Search, &f, &i);
        let mut screen = Canvas::new(W, H);
        let mut shows = |app: &mut App, now: u64| {
            app.compose(&mut screen, &f, &i, "12:00", now);
            app.caret_shown
        };
        assert!(shows(&mut app, 1000), "it comes up whole on the page");
        assert_eq!(app.deadline(1200), Some(1500), "the loop wakes when it turns");
        assert!(!shows(&mut app, 1500), "half a second on it hides");
        assert!(shows(&mut app, 2000));
        assert!(!shows(&mut app, 2600));
        tap(&mut app, &f, &i, Action::Type(Cap::Char('b')));
        assert!(shows(&mut app, 2700), "an edit brings it back whole at once");
        assert!(!shows(&mut app, 3200));
        tap(&mut app, &f, &i, Action::CloseSearch);
        assert_eq!(app.screen(), Screen::Home, "the round button leaves the search");
        assert!(!shows(&mut app, 3300), "no cursor off the page");
        assert!(app.deadline(3300).is_none_or(|d| d > 10_000), "nor a wake for it, only for the screen going off");
    }

    }
