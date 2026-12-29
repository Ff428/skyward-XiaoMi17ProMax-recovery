//! 输入法整条链路的回归测试：在真机的 Android 目标上跑，拼音引擎是真的。
//!
//! 这些用例从用户的按键出发，只经由 `touch` / `act` / 渲染出来的命中框，
//! 不直接改中间状态（除了模拟运行时到达 `arrive`）。

use super::*;
use crate::app::testing::*;

/// 打开一页并按运行时的次序让它「到达」：`arrive` 会按页面摆好输入法。
fn arrived(screen: Screen, f: &Fonts, i: &skyward_info::DeviceInfo) -> App {
    let mut app = opened(screen, f, i);
    app.arrive();
    app.frame(f, i);
    app
}

fn tap_text(app: &mut App, f: &Fonts, i: &skyward_info::DeviceInfo, text: &str) -> Vec<Effect> {
    let mut fx = Vec::new();
    for ch in text.chars() {
        fx.extend(tap(app, f, i, Action::Type(Cap::Char(ch))));
    }
    fx
}

fn term_bytes(fx: &[Effect]) -> Vec<u8> {
    fx.iter()
        .filter_map(|e| match e {
            Effect::TermInput(b) => Some(b.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

#[test]
fn terminal_chinese_keyboard_composes_pinyin_and_sends_the_chosen_word() {
    let (f, i) = (fonts(), info());
    let mut app = arrived(Screen::Terminal, &f, &i);
    let (rows, cols) = app.term_size(&f);
    app.term_started(rows, cols);
    app.state.keys_up = true;
    assert!(!app.state.pinyin.on, "终端进来是 EN");
    tap(&mut app, &f, &i, Action::Type(Cap::Language));
    assert!(app.state.pinyin.on, "按中/英切到中文键盘");
    let fx = tap_text(&mut app, &f, &i, "ni");
    assert_eq!(app.state.pinyin.composing, "ni", "字母攒成拼音，不发进 shell");
    assert!(term_bytes(&fx).is_empty(), "拼音没选成字之前不进 shell：{:?}", term_bytes(&fx));
    let fx = tap(&mut app, &f, &i, Action::Type(Cap::Pick(0)));
    assert!(app.state.pinyin.composing.is_empty(), "选了候选，拼音串清掉");
    let sent = String::from_utf8(term_bytes(&fx)).expect("UTF-8");
    assert!(!sent.is_empty() && sent.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)), "发给 shell 的是汉字：{sent:?}");
}

#[test]
fn editor_chinese_keyboard_types_chinese_text() {
    let (f, i) = (fonts(), info());
    let mut app = App::new(Screen::Home, W, H, PPD);
    let l = editor::layout(&app.theme(), &f);
    app.state.editor = Some(Editor::new("/sdcard/a.txt".into(), "", l.cols as usize, l.rows as usize));
    app.open(Screen::Editor);
    app.arrive();
    app.frame(&f, &i);
    assert!(!app.state.pinyin.on, "编辑器进来是 EN");
    tap(&mut app, &f, &i, Action::Type(Cap::Language));
    assert!(app.state.pinyin.on);
    let _ = tap_text(&mut app, &f, &i, "ni");
    assert_eq!(app.state.pinyin.composing, "ni", "编辑器里也攒拼音");
    tap(&mut app, &f, &i, Action::Type(Cap::Pick(0)));
    let ed = app.state.editor.as_ref().expect("editor");
    let text = ed.text();
    assert!(!text.is_empty() && text.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)), "编辑器里落的是汉字：{text:?}");
    assert!(app.state.pinyin.composing.is_empty());
}

#[test]
fn tapping_the_third_candidate_picks_the_word_drawn_there() {
    let (f, i) = (fonts(), info());
    let mut app = opened(Screen::Rename, &f, &i);
    app.state.naming = Naming::Entry;
    app.state.new_name.clear();
    app.state.pinyin.on = true;
    app.frame(&f, &i);
    let _ = tap_text(&mut app, &f, &i, "shi");
    assert_eq!(app.state.pinyin.composing, "shi");
    let fr = app.frame(&f, &i);
    let mut rects: Vec<Rect> = fr
        .hits
        .iter()
        .filter(|h| matches!(h.action, Action::Type(Cap::Pick(_))))
        .map(|h| h.rect)
        .collect();
    rects.sort_by(|a, b| a.x.total_cmp(&b.x));
    assert_eq!(rects.len(), 3, "一页三条候选");
    let words = app.state.pinyin_page();
    let third = &words[2];
    // 点在第三格靠左的位置（页点占了条子的右端，格子比整宽的三分之一窄）。
    let (x, y) = (rects[2].x + rects[2].w * 0.12, rects[2].y + rects[2].h / 2.0);
    app.touch(Touch::Down(x, y), &f, 0);
    app.touch(Touch::Up, &f, 0);
    assert_eq!(&app.state.new_name, third, "点第三格选的就是画在第三格的字");
}

#[test]
fn terminal_keys_above_the_candidates_still_answer_while_composing() {
    let (f, i) = (fonts(), info());
    let mut app = arrived(Screen::Terminal, &f, &i);
    let (rows, cols) = app.term_size(&f);
    app.term_started(rows, cols);
    app.state.keys_up = true;
    tap(&mut app, &f, &i, Action::Type(Cap::Language));
    let _ = tap_text(&mut app, &f, &i, "ni");
    assert_eq!(app.state.pinyin.composing, "ni");
    let (x, y) = spot(&mut app, &f, &i, Action::TermKey(TermKey::Esc));
    let mut fx = app.touch(Touch::Down(x, y), &f, 0);
    fx.extend(app.touch(Touch::Up, &f, 0));
    assert_eq!(term_bytes(&fx), vec![0x1b], "候选条不吞终端自己的 Esc 键：{fx:?}");
}

#[test]
fn a_url_page_types_lowercase_even_after_chinese_mode() {
    let (f, i) = (fonts(), info());
    let mut app = arrived(Screen::Fetch, &f, &i);
    app.act(Action::Keys(true), 0);
    app.state.fetch_url.clear();
    app.state.pinyin.on = true;
    app.state.layer = Layer::Shifted;
    app.refresh();
    app.frame(&f, &i);
    let _ = tap_text(&mut app, &f, &i, "a");
    assert_eq!(app.state.fetch_url, "a", "网址框不收汉字，键面/状态再怎么样也落小写");
}

#[test]
fn leaving_a_page_drops_the_half_typed_pinyin() {
    let (f, i) = (fonts(), info());
    let mut app = opened(Screen::Rename, &f, &i);
    app.state.naming = Naming::Entry;
    app.state.new_name.clear();
    app.state.pinyin.on = true;
    app.frame(&f, &i);
    let _ = tap_text(&mut app, &f, &i, "ni");
    assert_eq!(app.state.pinyin.composing, "ni");
    tap_back(&mut app, &f, &i, 0);
    assert!(app.state.pinyin.composing.is_empty(), "离开页面，没选完的拼音不跟着走");
    app.open(Screen::Fetch);
    app.arrive();
    let _ = app.act(Action::Keys(true), 0);
    app.state.fetch_url.clear();
    let _ = tap(&mut app, &f, &i, Action::Type(Cap::Space));
    assert_eq!(app.state.fetch_url, " ", "空格不再把上一页的拼音选成汉字塞进网址框");
}

#[test]
fn a_wallpaper_path_is_typed_not_composed_as_pinyin() {
    let (f, i) = (fonts(), info());
    let mut app = opened(Screen::WallpaperFolder, &f, &i);
    app.state.wallpaper_dir_edit = "/".into();
    app.state.pinyin.on = true;
    app.state.layer = Layer::Letters;
    app.frame(&f, &i);
    let _ = tap_text(&mut app, &f, &i, "s");
    assert_eq!(app.state.wallpaper_dir_edit, "/s", "路径直接落字母");
    assert!(app.state.pinyin.composing.is_empty(), "路径页不攒拼音");
}

#[test]
fn the_digits_and_symbols_layers_have_a_way_back_to_letters() {
    let (f, i) = (fonts(), info());
    let mut app = arrived(Screen::Search, &f, &i);
    tap(&mut app, &f, &i, Action::Type(Cap::Show(Layer::Symbols)));
    assert_eq!(app.state.layer, Layer::Symbols);
    tap(&mut app, &f, &i, Action::Type(Cap::Show(Layer::Symbols)));
    assert_eq!(app.state.layer, Layer::Letters, "再按一次「符号」回到字母");
    tap(&mut app, &f, &i, Action::Type(Cap::Show(Layer::Digits)));
    assert_eq!(app.state.layer, Layer::Digits);
    tap(&mut app, &f, &i, Action::Type(Cap::Show(Layer::Digits)));
    assert_eq!(app.state.layer, Layer::Letters, "再按一次「123」回到字母");
    tap(&mut app, &f, &i, Action::Type(Cap::Show(Layer::Symbols)));
    let (x, y) = spot(&mut app, &f, &i, Action::Type(Cap::Show(Layer::Letters)));
    let mut fx = app.touch(Touch::Down(x, y), &f, 0);
    fx.extend(app.touch(Touch::Up, &f, 0));
    assert_eq!(app.state.layer, Layer::Letters, "符号层左边那枚大键回到字母：{fx:?}");
}

#[test]
fn keyboard_layer_shows_shift_and_lowercase_where_it_should() {
    let mut s = State::default();
    s.pinyin.on = true;
    s.layer = Layer::Shifted;
    assert_eq!(crate::pages::keyboard_layer(&s, true, false), Layer::Shifted, "中文模式键面大写");
    s.layer = Layer::Letters;
    assert_eq!(crate::pages::keyboard_layer(&s, true, false), Layer::Shifted, "中文模式不管状态都给大写键面");
    assert_eq!(crate::pages::keyboard_layer(&s, false, false), Layer::Letters, "网址、路径这些页始终小写");
    s.pinyin.on = false;
    s.layer = Layer::Shifted;
    assert_eq!(crate::pages::keyboard_layer(&s, true, false), Layer::Shifted, "英文模式按了 Shift 键面要大写");
    assert_eq!(crate::pages::keyboard_layer(&s, false, true), Layer::Shifted, "密码栏按了 Shift 键面要大写");
    s.layer = Layer::Letters;
    assert_eq!(crate::pages::keyboard_layer(&s, true, false), Layer::Letters);
}

#[test]
fn a_url_page_stays_lowercase_after_tapping_language() {
    let (f, i) = (fonts(), info());
    let mut app = arrived(Screen::Fetch, &f, &i);
    app.act(Action::Keys(true), 0);
    app.state.fetch_url.clear();
    tap(&mut app, &f, &i, Action::Type(Cap::Language));
    assert!(app.state.pinyin.on, "中/英 这一枚仍然按得动");
    let _ = tap_text(&mut app, &f, &i, "a");
    assert_eq!(app.state.fetch_url, "a", "网址框按了中/英也只落小写字母");
}

#[test]
fn switching_from_a_network_name_to_its_password_drops_the_pinyin() {
    let (f, i) = (fonts(), info());
    let mut app = App::new(Screen::Home, W, H, PPD);
    app.state.adding = Some(Adding { name: String::new(), security: Security::Psk, field: Field::Name, choosing: false });
    app.open(Screen::WlanAdd);
    app.arrive();
    app.act(Action::Keys(true), 0);
    app.frame(&f, &i);
    assert!(app.state.pinyin.on);
    let _ = tap_text(&mut app, &f, &i, "ni");
    assert_eq!(app.state.pinyin.composing, "ni");
    app.act(Action::TypeInto(Field::Password), 0);
    assert!(app.state.pinyin.composing.is_empty(), "换到密码格，半截拼音扔掉");
    app.frame(&f, &i);
    let _ = tap(&mut app, &f, &i, Action::Type(Cap::Space));
    assert_eq!(app.state.password, " ", "密码格落的只有空格，不是上一格的汉字");
    assert_eq!(app.state.adding.as_ref().map(|a| a.name.as_str()), Some(""), "名称格也没被塞进东西");
}

#[test]
fn swiping_the_candidate_bar_turns_pages_without_picking() {
    let (f, i) = (fonts(), info());
    let mut app = opened(Screen::Rename, &f, &i);
    app.state.naming = Naming::Entry;
    app.state.new_name.clear();
    app.state.pinyin.on = true;
    app.refresh();
    app.frame(&f, &i);
    let _ = tap_text(&mut app, &f, &i, "shi");
    let fr = app.frame(&f, &i);
    let r = fr
        .hits
        .iter()
        .find(|h| matches!(h.action, Action::Type(Cap::Pick(0))))
        .map(|h| h.rect)
        .expect("候选条画出来了");
    let (x, y) = r.centre();
    let dx = app.theme().m.dp(90.0);
    app.touch(Touch::Down(x, y), &f, 0);
    app.touch(Touch::Move(x - dx, y), &f, 40);
    app.touch(Touch::Up, &f, 80);
    assert!(app.state.pinyin.page > 0, "向左滑翻到下一页：{}", app.state.pinyin.page);
    assert_eq!(app.state.new_name, "", "滑着翻页不会顺手选一个");
    assert_eq!(app.state.pinyin.composing, "shi");
}

#[test]
fn double_tapping_shift_locks_caps_until_shift_is_tapped_again() {
    let (f, i) = (fonts(), info());
    let mut app = arrived(Screen::Search, &f, &i);
    assert!(!app.state.pinyin.on, "搜索页英文键盘");
    tap_at(&mut app, &f, &i, Action::Type(Cap::Shift), 1000);
    tap_at(&mut app, &f, &i, Action::Type(Cap::Shift), 1200);
    assert!(app.state.caps_lock, "400 毫秒内连点两下 Shift 锁住大写");
    assert_eq!(app.state.layer, Layer::Shifted, "键面停在大写层");
    let _ = tap_text(&mut app, &f, &i, "ab");
    assert_eq!(app.state.search, "AB", "锁着时每个字母都大写");
    assert_eq!(app.state.layer, Layer::Shifted, "打完字键面不回落小写");
    assert!(app.state.caps_lock);
    // 锁着时点一下 Shift：解锁，回小写。
    tap_at(&mut app, &f, &i, Action::Type(Cap::Shift), 5000);
    assert!(!app.state.caps_lock, "再点一下 Shift 解锁");
    assert_eq!(app.state.layer, Layer::Letters);
    let _ = tap_text(&mut app, &f, &i, "c");
    assert_eq!(app.state.search, "ABc");
}

#[test]
fn a_slow_second_shift_tap_does_not_lock_caps() {
    let (f, i) = (fonts(), info());
    let mut app = arrived(Screen::Search, &f, &i);
    tap_at(&mut app, &f, &i, Action::Type(Cap::Shift), 1000);
    assert_eq!(app.state.layer, Layer::Shifted, "第一下是一次性大写");
    assert!(!app.state.caps_lock);
    tap_at(&mut app, &f, &i, Action::Type(Cap::Shift), 1000 + 401);
    assert!(!app.state.caps_lock, "隔太久不算双击");
    assert_eq!(app.state.layer, Layer::Letters, "第二下把一次性大写取消");
}

#[test]
fn caps_lock_survives_the_digit_layer_and_clears_on_language_switch() {
    let (f, i) = (fonts(), info());
    let mut app = arrived(Screen::Search, &f, &i);
    tap_at(&mut app, &f, &i, Action::Type(Cap::Shift), 1000);
    tap_at(&mut app, &f, &i, Action::Type(Cap::Shift), 1100);
    assert!(app.state.caps_lock);
    tap(&mut app, &f, &i, Action::Type(Cap::Show(Layer::Digits)));
    let _ = tap_text(&mut app, &f, &i, "1");
    tap(&mut app, &f, &i, Action::Type(Cap::Show(Layer::Letters)));
    assert_eq!(app.state.layer, Layer::Shifted, "从 123 回字母层仍是大写锁定");
    assert!(app.state.caps_lock);
    let _ = tap_text(&mut app, &f, &i, "d");
    assert_eq!(app.state.search, "1D", "锁着时数字后的大写仍然生效");
    tap(&mut app, &f, &i, Action::Type(Cap::Language));
    assert!(app.state.pinyin.on);
    assert!(!app.state.caps_lock, "切到中文就放掉英文的大写锁定");
    tap(&mut app, &f, &i, Action::Type(Cap::Language));
    assert!(!app.state.pinyin.on);
    assert!(!app.state.caps_lock);
    assert_eq!(app.state.layer, Layer::Letters, "切回英文是小写键盘");
}

#[test]
fn caps_lock_holds_for_terminal_letters_until_unlocked() {
    let (f, i) = (fonts(), info());
    let mut app = arrived(Screen::Terminal, &f, &i);
    let (rows, cols) = app.term_size(&f);
    app.term_started(rows, cols);
    app.state.keys_up = true;
    tap_at(&mut app, &f, &i, Action::Type(Cap::Shift), 1000);
    tap_at(&mut app, &f, &i, Action::Type(Cap::Shift), 1150);
    assert!(app.state.caps_lock, "终端英文键盘也能双击锁定");
    let fx = tap_text(&mut app, &f, &i, "ls");
    assert_eq!(String::from_utf8(term_bytes(&fx)).unwrap(), "LS", "锁着时发给 shell 的是大写");
    assert!(app.state.caps_lock && app.state.layer == Layer::Shifted);
    tap_at(&mut app, &f, &i, Action::Type(Cap::Shift), 3000);
    assert!(!app.state.caps_lock);
    let fx = tap_text(&mut app, &f, &i, "ls");
    assert_eq!(String::from_utf8(term_bytes(&fx)).unwrap(), "ls", "解锁后回小写");
}

#[test]
fn caps_lock_holds_for_editor_letters_until_unlocked() {
    let (f, i) = (fonts(), info());
    let mut app = App::new(Screen::Home, W, H, PPD);
    let l = editor::layout(&app.theme(), &f);
    app.state.editor = Some(Editor::new("/sdcard/a.txt".into(), "", l.cols as usize, l.rows as usize));
    app.open(Screen::Editor);
    app.arrive();
    app.frame(&f, &i);
    tap_at(&mut app, &f, &i, Action::Type(Cap::Shift), 1000);
    tap_at(&mut app, &f, &i, Action::Type(Cap::Shift), 1100);
    assert!(app.state.caps_lock);
    let _ = tap_text(&mut app, &f, &i, "hi");
    let ed = app.state.editor.as_ref().expect("editor");
    assert_eq!(ed.text(), "HI", "编辑器里锁着时也一直大写");
    assert!(app.state.caps_lock && app.state.layer == Layer::Shifted);
    tap_at(&mut app, &f, &i, Action::Type(Cap::Shift), 2000);
    assert!(!app.state.caps_lock);
    let _ = tap_text(&mut app, &f, &i, "c");
    let ed = app.state.editor.as_ref().expect("editor");
    assert_eq!(ed.text(), "HIc", "解锁后回小写");
}

#[test]
fn caps_lock_is_dropped_when_the_page_changes() {
    let (f, i) = (fonts(), info());
    let mut app = arrived(Screen::Search, &f, &i);
    tap_at(&mut app, &f, &i, Action::Type(Cap::Shift), 1000);
    tap_at(&mut app, &f, &i, Action::Type(Cap::Shift), 1100);
    assert!(app.state.caps_lock);
    let now = 2000;
    let _ = app.act(Action::Open(Screen::Fetch), now);
    app.arrive();
    assert!(!app.state.caps_lock, "换页放掉大写锁定");
    assert_eq!(app.state.layer, Layer::Letters, "新页面不带着大写层");
}

#[test]
fn the_decrypt_page_types_a_capital_after_shift() {
    let (f, i) = (fonts(), info());
    let mut app = App::new(Screen::Decrypt, W, H, PPD);
    let _ = app.arrive();
    app.data_waiting(Some((0, Keys::Letters)));
    app.frame(&f, &i);
    assert!(!app.state.pinyin.on, "混合密码页是英文键盘");
    assert_eq!(app.state.layer, Layer::Letters);
    tap(&mut app, &f, &i, Action::Type(Cap::Shift));
    assert_eq!(app.state.layer, Layer::Shifted, "按 Shift 键面进大写层");
    let _ = tap_text(&mut app, &f, &i, "a");
    let _ = tap_text(&mut app, &f, &i, "b");
    assert_eq!(app.state.code, "Ab", "密码页 Shift 落一个大写字母，下一个回小写");
    assert_eq!(app.state.layer, Layer::Letters, "一次性大写用完回小写层");
    // 数字与大写字母混排：123 层回字母层不带上大写。
    tap(&mut app, &f, &i, Action::Type(Cap::Show(Layer::Digits)));
    let _ = tap_text(&mut app, &f, &i, "1");
    tap(&mut app, &f, &i, Action::Type(Cap::Show(Layer::Letters)));
    assert_eq!(app.state.code, "Ab1");
    assert_eq!(app.state.layer, Layer::Letters);
}

#[test]
fn a_wlan_password_takes_a_capital_after_shift() {
    let (f, i) = (fonts(), info());
    let mut app = App::new(Screen::Home, W, H, PPD);
    app.state.adding = Some(Adding { name: String::new(), security: Security::Psk, field: Field::Name, choosing: false });
    app.open(Screen::WlanAdd);
    app.arrive();
    app.act(Action::TypeInto(Field::Password), 0);
    app.act(Action::Keys(true), 0);
    app.frame(&f, &i);
    assert!(!app.state.pinyin.on, "密码格是英文键盘");
    tap(&mut app, &f, &i, Action::Type(Cap::Shift));
    assert_eq!(app.state.layer, Layer::Shifted, "WLAN 密码格 Shift 也上大写层");
    let _ = tap_text(&mut app, &f, &i, "k");
    let _ = tap_text(&mut app, &f, &i, "9");
    assert_eq!(app.state.password, "K9", "WLAN 密码大小写敏感，大写字母照落");
}

#[test]
fn a_url_page_still_types_lowercase_after_shift() {
    let (f, i) = (fonts(), info());
    let mut app = arrived(Screen::Fetch, &f, &i);
    app.act(Action::Keys(true), 0);
    app.state.fetch_url.clear();
    tap(&mut app, &f, &i, Action::Type(Cap::Shift));
    let _ = tap_text(&mut app, &f, &i, "a");
    assert_eq!(app.state.fetch_url, "a", "网址、路径这些页仍只落小写");
    assert_eq!(app.state.layer, Layer::Shifted, "只切键面，不落大写");
}
