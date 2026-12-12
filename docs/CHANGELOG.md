# V36 · 拖动时滑杆两端的黑直角：真因是就地补画的那块方块（2026-12-12）

V35 把条子落整像素、加卡片色垫底，用户说「左右还是有黑的直角，只有滑动的时候有」。
这就把范围指死了：只有拖动时走的那条路。

## 真因

`App::set_level`（设置页滑杆拖动时每一帧走的那条快路）原来是：

```rust
fr.canvas.fill_rect(track.x, track.y, track.w, track.h, t.pal.card); // 一块方的卡片色
widgets::slider(&mut fr.canvas, t, track.x, track.y, track.w, value);
```

`fill_rect` 铺的是**矩形**，而条子是**圆角**的：两端各留下两个**直角**，颜色是卡片
色。有壁纸、卡片半透明时，这一块比周围的卡片更深，看着就是「黑的直角」。它只在
`set_slider` 里被调用 —— 也就是只有手指按着拖的时候才出现。

## 修法

- 不再就地补画那一块：只标脏，让整页重画（拖动时本来就每帧重画，`deadline` 给了
  0 ms）。`set_level` 里的两处（亮度/振动、电池温度上限）都改了。
- V35 那两条（落整像素、卡片色垫底）留着，它们是同一条边上的另一半问题。
- 探针 `probe_square_patch_leaves_right_angles` 在真机上证明了这一点：同一块地方，
  补画前是 (41,37,37)，补画后是 (28,28,28) —— 那四个角就是这么变黑的。

## 待点验

1. 设置页拖亮度、拖振动：条子两端是圆的，没有直角。
2. 拖动时屏幕不闪；松手后的亮度就是松手时的位置。

## 版本与产物

- `Cargo.toml` `36.0.0`、产物名 `skyward-V36-XiaoMi17ProMax.img`。

# V35 · 滑杆两端的暗边、拖亮度时的爆闪（2026-12-12）

用户截图两处：亮度与振动滑杆的条子两端（和上下沿）有一条发黑的细边；拖亮度时屏幕
一直闪。两条都是画/写的节奏问题。

## 一、暗边

- 条子按**整像素**落位。27.5 dp 在 3 倍屏上是 82.5 px，上下沿各留半行；那半行的
  抗锯齿压在卡片/壁纸的边界上时，混出来就是一条近乎全黑的边。
- 画条子之前先铺一圈**卡片色**的垫底（宽高各多 1 px）：抗锯齿落在卡片色上，不再
  跟看不见的底色相混。
- 新加 `probe_slider_edges_for_black`：在真机上把一条滑杆画在透明底 + 卡片上，扫
  那一片里有没有近黑像素，现在 0 个。

## 二、爆闪

- 背光写入节流：`Backlight::show` 记下上次写入的时刻，拖动时最多每 90 ms 写一次；
  同一档连着两帧（手停下来）立刻补最终值。每帧写一次会让面板不停重锁背光，真机
  上就是「爆闪」。

## 待点验

1. 设置页把亮度拖到底再拖回来：屏幕不闪，松手后的亮度就是松手时的位置。
2. 亮度、振动两条滑杆的两端与上下沿没有黑边。

## 版本与产物

- `Cargo.toml` `35.0.0`、产物名 `skyward-V35-XiaoMi17ProMax.img`。

# V34 · 文件管理那两排动作全挪到圆钮上面（2026-12-12）

用户对着 V33 的真机截图提的两条：底部长条里的「新建文件夹 / 新建文件」离文件太远，
要挪到路径条右端那四枚圆钮**上面**；多选时那条「全选 / 复制 / 移动 / 删除」也一样
挪上去。底色都跟四枚圆钮一致。

## 一、上面那一排

- `files::strip_with` 多了一排 46 dp：胶囊画在四枚圆钮上面，右端与圆钮对齐，底色用
  `palette.pill` —— 和圆钮同一个色，不是一条整幅的实色带。
- 这一排按页面状态换内容：平时是「新建文件夹 / 新建文件」；进多选就换成「全选 /
  复制 / 移动 / 删除」，删除那枚仍用 `pal.danger` 红字；挑目录、挑着复制时整排让位。
- 路径条整体下移 46 dp，`LIST_TOP_DP` 跟着加，列表与滚动都还对得上。
- 底部那两条 bar（新建的、多选的）都去掉了：`pages::files` 不再拼它们，也不再需要
  `files::choose_bar`。列表因此不再被底栏压住一行。

## 二、几何

新增 `the_make_pills_sit_above_the_round_controls`：在 1200×2608 上渲染这一条路径，
断言两枚胶囊在圆钮上方、与圆钮同右缘、不压路径胶囊。

## 待点验

1. 进文件管理：圆钮上面一排「新建文件夹 新建文件」，底色与圆钮一致，两枚都能建。
2. 点圆钮里的多选：同一排换成「全选 复制 移动 删除」，删除红字；勾几条后复制/移动/
   删除照旧，列表底部不再被压住。

## 版本与产物

- `Cargo.toml` `34.0.0`、产物名 `skyward-V34-XiaoMi17ProMax.img`。
- 主仓库（`Ff428/skyward-XiaoMi17ProMax-recovery`）构建与发布；本机出包、双槽刷入。

# V33 · 设置页接上 adb 与日志，文件管理能建能并，装东西前先看电量和分区（2026-12-12）

这一版把 12-12 那一串条目一次做完。上一版留下的两个后端（adb 开关、日志导出）
接进了设置页，其余是各自那一页上缺的那一下。

## 一、设置页：调试与日志

- **ADB 开关**：`usb.rs` 的 `set_adb` / `kept_adb` 已经在了，这次把它接到设置页
  最后那一栏。关掉后端口只留文件传输（`resting()` 给 `mtp` / `none`），状态写
  `/metadata/skyward/adb`，重启照旧；点一下立刻 `switch(resting())` 重配端口，
  fastboot / sideload 占着端口时不重配。
- **导出日志按钮**：`live::export` 把 recovery / kernel / logcat 三份现场打成
  `skyward-logs-<秒>.zip`。内部存储打开时落到 `Skyward/logs`，没打开落到
  `/skyward/run/logs`，结果用一句 toast 说出路径。

## 二、文件管理

- **新建文件夹 / 新建文件**：列表底下一条常驻的胶囊条（挑着复制、剪切、多选时
  让位给那几条）。名字页与「改名」共用一页：`Naming::{Entry, Folder, Backup}`
  决定这一页输入落在哪个字符串上，回车也按它分派。重名往后加 ` (2)`。
- **长按进多选**：文件管理里长按一行，直接进多选并把这一条勾上，不必先去点顶上
  那枚圆钮；其它页（模块、首页排序）长按还是原来的行为。
- **文件夹合并**：复制或移动时目标已有同名**文件夹**，冲突页多一条「合并文件夹」
  （`Clash::Merge`）。并进去时同名文件夹继续往下并，同名文件留目标那一份，只补
  源里多出来的。移动的合并先并再删源。

## 三、安装

- **安装分区空间**：认得出的镜像在选分区时，每一行写出这个分区有多大；比镜像小
  的标「放不下这个镜像」。分区表在进安装页时读一次（`Effect::ReadPartitions`）。
- **电量门槛**：安装页「选项」里多一行，15 / 20 / 30 / 50 四档，点一下往上跳。
  低于门槛时，sideload、内部存储、文件管理三个入口都由 `charge_enough` 拦下来
  并说清楚差多少；门槛只收紧，不放宽安装器自己那 15%。
- **另一槽提示**：只写当前槽（或只写另一槽）而镜像又是 boot / init_boot /
  vendor_boot / dtbo / vbmeta 时，确认条上面写明另一个槽位仍是原来的。
- **无文件名选分区**：文件详情页给 `.img` 多一格「写入分区」。`by-name` 里列全
  部分区，挑一个就把这个文件原样写进去（`backup::image::write_back`），
  认不出的镜像（logo、modem 之类）从此有路可走。

## 四、锁屏与清除

- **锁屏降级**：解锁页在图案或数字键盘下方多一句「改用密码输入」。混合密码、图案
  画不准、或者图案数据读不出来时，不必重启回系统改锁屏。
- **擦除占用预览**：清除数据页在「恢复出厂设置」下面写出 data 现在占了多少、
  总量多少，清完能腾出这些空间。

## 五、输入与观感

- **多指**：触摸读取不再绑死 `slot 0`。任何槽落下的第一根都接住；跟着的那一根
  抬起时若还有手指按着，就交到那一根上继续（发 Move 而不是 Up），不再出现
  「换一根手指就整块屏幕不动」。`resync` 也按槽把每根手指读回来。
- **亮度刻度**：亮度滑杆四等分画刻度，右上角写百分比（`slider_card` 多一个
  `marks` 参数，0 表示不画）。
- **EDL 确认**：重启页选中 EDL 时，滑条写成红的、字改成「滑动以进入 EDL」，并在
  上面写明进去之后屏幕不再响应、只能长按电源键或等电池耗尽退出。
- **光标定位**（编辑器点按定位）与 **更新续传**（下载层 `.part` + `Range`）本来
  就在，这次只做了确认，没有改动。

## 待点验（刷入后逐条走一遍）

1. 设置 → 调试与日志：关 adb，电脑上 `adb devices` 应该空；开回来。
2. 设置 → 导出日志：内部存储出现 `Skyward/logs/skyward-logs-*.zip`。
3. 文件管理：新建文件夹、新建文件（进编辑器）、长按一行进多选。
4. 复制一个同名文件夹过去 → 冲突页出现「合并文件夹」，并完两边内容都在。
5. 安装一个 boot.img：分区行有大小；只写当前槽时出现另一槽提示。
6. 电量低于 30%（门槛调到 30）时点安装 → 被拦下并说明。
7. 解锁页画错图案 → 点「改用密码输入」能改用 26 键。
8. 清除数据页显示 data 已用；重启页选 EDL 是红滑条。

## 版本与产物

- `Cargo.toml` `33.0.0`、产物名 `skyward-V33-XiaoMi17ProMax.img`。
- 顺手修了 `skyward-ui` 里几处与源码脱节的测试构造（`Effect::Backup` 少字段、
  `Section` 少 `icon_color`、`Action::Theme{dark}` 旧写法、`term::layout` 少一个
  参数）：`cargo check --tests -p skyward-ui` 现在编得过。

# V32 · 「页面背景」只改卡片底，不再动整页底（2026-12-12）

V31 还把 `recolour(bg)` 留着，`pal.bg`（整页底）也被换成了这个色 —— 真机上改成紫
（R157 G49 B255），整个设置页/首页底色都变紫（用户截图）。去掉那一步：`state.background`
只在 `theme()` 末尾改 `pal.card` / `hero.card`，整页底与墨色仍按主题/壁纸走。

## 真机点验

`background=[157,49,255]` + 有壁纸：整页仍是壁纸，各行卡片变半透明紫。

## 版本与产物

- `Cargo.toml` `32.0.0`、产物名 `skyward-V32-XiaoMi17ProMax`。
- 本机 `ad4a4c542f7ba42af6746e45d51334bd52f250d981526da7c336d2e6042f8003`，双槽刷入。

# V31 · 「页面背景」调的是卡片底，不是整页底（2026-12-12）

用户：页面背景要调的是各页那些行/卡片的半透明底色（截图标的那一条条），不是整页那层。

改 `theme()`：`state.background` 有值时，除 `recolour` 重算墨色外，把 `pal.card`（行/卡底）
与 `hero.card`（关于本机大卡）的 RGB 直接设成该色，透明度保持原样（有壁纸时照旧随「前景」
透出来）。**必须放在 `theme()` 最末尾** —— 壁纸那一段会用 `recolour(page)` 把 card 重算
一遍，早设就被盖回去了（第一次改就栽在这，真机截图卡片仍是浅灰）。

## 真机点验

`background=[0,0,0]` + 有壁纸：首页各行卡片由浅灰变半透明黑（压暗壁纸），透明度跟着「前景」。

## 版本与产物

- `Cargo.toml` `31.0.0`、产物名 `skyward-V31-XiaoMi17ProMax`。
- 本机 `c23ae96a8bbdec7bf70f4b38796ebe740063142137917725f38f8147c9ff412a`，双槽刷入。

# V30 · 标题钉住、滚动时隐藏（2026-12-12）

用户要：充电、首页分组、首页标题、安装……所有界面的大标题在滑动时**隐藏**、
**固定在首页标题的位置**，不要跟着页面滑。

- 大标题（`draw.rs` 的 `big`）原来按 `-title_lift(offset)` 跟页面上移再淡出；改成
  dy=0 钉在原地，只按实际滚动 `1 - scroll / TITLE_FADE_DP` 淡出。首页标题
  （`compose_morph`）同样钉住，淡出乘上实际滚动（原来只看搜索框 morph，正常滚动不淡）。
- 滚动后顶栏那枚小标题（`small`，原来 `level = view.title` 淡入吸顶）不再画：用户
  要的是「滑动时标题隐藏」，不要它固定在顶上。
- 标题旁的圆钮（文件管理那几枚）跟着标题钉住、一起淡出。

## 版本与产物

- `Cargo.toml` `30.0.0`、产物名 `skyward-V30-XiaoMi17ProMax`（只出官方版）。
- 本机 `d58c6673ac3884196f7e2d6747c2c68b46ec51a7af4de3a1d4080f2447a0c3a4`，双槽刷入、
  真机点验（首页滚动标题隐藏、顶部干净）。

# V29 · 启动槽位：滑满「滑动以切换」就切槽并重启（2026-12-12）

用户报：进「启动槽位」页，把「滑动以切换」滑到底，不切槽也不重启，还得自己再
点一次重启。

根因：`confirmed(Confirm::Slot)` 只在 `next_slot` 有值、且与 boot control 的
`active` 不同时才 `SetSlot` + `Reboot`。可页面上「下次启动」那一格是
`next_slot.unwrap_or(active)` 画的 —— 没点选时 `next_slot` 是 `None`，滑满就
只弹一句「下次已从槽位 X 启动」，什么都不发生（V28「三种情况分开写」的分法，
用户要的是滑了就切）。

改成：滑满确认条，目标取「下次启动」显示的那一格
（`next_slot.unwrap_or(active)`），一律 `Effect::SetSlot(target)` 后接
`Effect::Reboot(Target::System)`；读不到槽位才提示。切了不重启等于没切。

## 真机点验（1200×2608）

刷 V29 到双槽，进「启动槽位」页，把「滑动以切换」滑到底 → 切槽并自动重启。

## 版本与产物

- `Cargo.toml` `29.0.0`、产物名 `skyward-V29-XiaoMi17ProMax`（V25 起只出官方版）。
- 本机 `caa220c2e6e0e929aeaaad4bb9d1aa7fd285997352399a48aa5c777f86d3c127`，已双槽刷入。

# V28 · 模块进度真的画出来了、切槽加了打点（2026-12-12）

V27 刷上后还报了两个：模块滑条有了但看不到进度；切槽不重启。

## 一、模块进度条：三层原因，最后一层是根

V27 的日志：

```
44.523  install: ... is a module, told in 0.110 s
50.094  module: - extract mazoku -> ...        ← 中间 5.5 秒空档
50.111  the module install took 3.493 s
```

判定完到 `customize.sh` 开跑空了五秒半，然后 3.5 秒装完，用户一眼都没看见进度。

| 层 | 问题 | 修法 |
|---|---|---|
| 1 | `install_module_telling` 找 `module.prop` 用的是 `by_index`，**每个条目先解压才给名字** —— LSPosed 带两个架构的 so，光这一圈 5.5 秒 | 改 `by_index_raw`，只读中央目录 |
| 2 | 解压循环里 `tell` 放在解压**之后**，第一个条目解压期间页面静止 | `tell` 提到解压之前，并在循环外先报 `0 / 总数` |
| 3 | **`app.refresh()` 只是标脏**，真正的 compose 与 present 在 `show()` 里，而 `Effect::InstallModule` 的等待循环正占着主循环，一帧都出不去 | 等待循环里每 16 ms 自己调一次 `self.show()` |

第 3 层是根因。V24 改回调、V25 改 `tell`、V26 改 `progress_card`、V27 改页面推送 ——
全都在「进度条怎么画」这一侧，可这一侧从来没有被真正刷到屏上过。

## 二、切槽不重启：先加打点

代码路径是通的（`Confirm::Slot` → `Effect::SetSlot` → `Effect::Reboot(Target::System)`），
但用户那次操作留下的日志里没有任何切换痕迹，看不出断在哪一环。

V28 加了三行：

```
slot: set_slot(A) gave true
reboot: asked for System, merger=false
reboot: sys.powerctl set, gave true
```

下次切一次槽，日志直接指出是滑条没触发、`set_slot` 失败，还是 `sys.powerctl` 没生效。

同时把 `Confirm::Slot` 的三种情况分开写了：选的槽与当前槽不同（切 + 重启）、
选的就是当前槽（说明白不重启）、页面上没选（说明白）。

---

# V27 · 模块安装页可达、终端框跟随主题、切槽自动重启、文件管理落 sdcard（2026-12-12）

## 一、模块安装页真正可达（V24/V25/V26 三次都栽在这一层）

V26 的日志：

```
41.385  install: /sdcard/LSPosed-...zip tapped
41.496  install: ... is a module, told in 0.111 s
46.393  the module install took 3.555 s
```

`tapped` → 判定为模块 → **直接开始装**，中间没有「等确认」的痕迹。

根因：`Event::Module` 只把 `state.install` 设成 `ConfirmingModule`，**没有把页面推到
`Screen::Installing`**。状态变了，页面还在文件页上，用户看到的是上一次安装留下的
「模块已安装」，滑条与进度都画在看不见的那一页。

`install()` 末尾补：

```rust
if self.screen() == Screen::Installing {
    self.refresh();
} else if matches!(self.state.install, Install::ConfirmingModule { .. } | Install::Moduleing { .. }) {
    self.open(Screen::Installing);
}
```

## 二、终端框跟随主题

`widgets::terminal_panel` 原来写死一块近黑底 + 浅灰字，浅色主题里像贴了张别人的图。

| 主题 | 底色 | 字色 |
|---|---|---|
| 浅色 | `rgb(238,240,243)` | `rgb(46,49,54)` |
| 深色 | `rgb(14,15,18)` | `rgb(198,202,208)` |

提示符 `›` 与「已写入多少」用 `t.pal.accent`。

## 三、切槽后自动重启

`Confirm::Slot` 设完槽位再推 `Effect::Reboot(Target::System)`。

## 四、文件管理默认 sdcard

V26 的条件是 `files.path.is_empty()`，但它在进页面之前常已被设成别处的值，判定
永远为假。改成判「当前页不是文件页」：

```rust
let into_sdcard = s == Screen::Files && !matches!(self.screen(), Screen::Files | Screen::Search);
```

## 五、镜像下载到 FTA 工作区

V27 的 `skyward-V27-XiaoMi17ProMax.img` 与 `SHA256SUMS` 下到
`/storage/emulated/0/FTA 工作区/V27发布/`。GitHub 直连这条线路上只有约 70 KB/s，
改用 `gh-proxy.com` 后 45 秒下完，`sha256sum -c` 通过。

## 六、以后官方更新还这么快吗

会。快路径条件是 `applier::place()` 的 `holds >= update.new_size`（super 装得下）。
V25 把判定从「必须相等」放宽到「装得下就行」，4.0.10.0 那个差 1.1 MB 的包才走上
这条路。V26 实测 11.43 GB / 64 秒 / 184.3 MB/s。

以后官方发版只要不真扩容，一律走快路径；真扩容时 update_engine 是必须的
（它要重排 super 布局），那种包很少。

---

# V26 · 模块进度看得见、文件管理落在 sdcard、安装信息进终端框（2026-12-12）

## 一、模块安装的进度条终于看得见了

V25 里模块其实已经走了确认页和进度页，但用户看到的还是「模块已安装」那一页。
日志说明了原因：

```
21.245  tapped
21.358  is a module, told in 0.113 s
26.653  the module install took 3.553 s
```

判定只花 0.1 秒，装完要 3.5 秒 —— 进度页确实存在了 5 秒多。问题出在两处：

1. **`tell` 回调只在解压 zip 条目时调**，而解压只占 0.1 秒；真正耗时的
   `customize.sh`（LSPosed 那条占了大半）、整理目录、move 都没有回报，
   所以条子停在原地或者根本不出现。
2. **`progress_card` 在没有总数（`done: None`）时压根不画进度条**，只留一行字。
   模块那几步大多没有总数，于是页面看着像静止的。

改法：

- `install_module_telling` 改成 `&dyn Fn(&str, u64, u64)`，多一个「在做什么」：
  `解开 zip`（带 第几个/一共几个）、`运行模块的安装脚本`、`整理模块目录`
- 每一帧都刷新，不再攒 60 ms —— 模块装得快，攒着就看不见
- 新增 `widgets::working_bar`：没有总数时画一条来回跑的条子，位置取自单调
  时钟，看着是在动
- 进度卡片标题下面显示「阶段 + 计数」

## 二、文件管理默认落在 sdcard

以前进文件管理是根目录。现在第一次进去落在 `/sdcard`，也就是「内部存储」。

`Action::Open(Screen::Files)` 里判：路径还空着（从没进过）才换成 `/sdcard` 并
读一次；已经在别的目录里退回这一页的，不被弹回去。

## 三、安装信息放进终端样子的框里

安装页原来在进度卡片下面散着几行浅灰小字：已写入多少、update_engine 在做什么、
槽位提示。现在它们都进了一个终端样式的框（`widgets::terminal_panel`）：

- 深色底 + 等宽字，行首一个 `›` 提示符
- 第一行是「已写入多少 / 多快」，用强调色分出来
- 下面是最近的日志行，最多九行，再往上滚出去
- 槽位提示、「安装完成前请不要关机」也接在同一块里

## 四、安装速度：已经快了五倍，还能再快的地方

V25 的日志：

```
install: 58 partitions, 11.43 GB, written straight into slot A as it is read
install: 11.43 GB written in 64 s (184.3 MB/s), 58 partitions
```

对比 V24 交给 update_engine 时的 **313 秒 / 28.4 MB/s**，快了 **4.9 倍**。

还能再快吗？剩下的时间是这么分的：

| 分区 | 耗时 | 速度 |
|---|---|---|
| product | 26.2 s | 177.6 MB/s |
| odm | 19.2 s | 193.0 MB/s |
| system | 5.7 s | 162.5 MB/s |
| system_ext | 5.1 s | 151.4 MB/s |
| vendor | 3.7 s | 153.2 MB/s |

前两个占 64 秒里的 45 秒，而它们已经是 180～193 MB/s —— 接近这台机器闪存的
顺序写入上限。再往上加线程只会互相抢带宽。

**怎么保证以后每个版本都这么快**：快路径的触发条件是 `place()` 里
`holds >= update.new_size`（super 里给这个分区的地方装得下包里的内容）。
V25 把这判定从「必须相等」放宽到「装得下就行」，正是这一改让 4.0.10.0 的
包（odm 差 1.1 MB）也能走快路径。以后官方发版只要不是真的给分区扩容，
都会走这条路。真的扩容时 update_engine 是必须的（要重排 super 布局），
那种包本来也少。

---

# V25 · 底座上到 4.0.10.0，只出官方版（2026-12-12）

## 一、底座换成 OS4.0.10.0.XPBCNXM

以前出包拿官方全量包里的 recovery 分区当底。4.0.10.0 这一版小米的下载服务器上
还没有全量包（站上最新只到 4.0.8.0），所以这次直接从手机自己的
`/dev/block/by-name/recovery` 上取：

| 项 | 值 |
|---|---|
| 大小 | 104857600 B（100 MiB，与 super 里给 recovery 的一样） |
| 头 / 尾 | `ANDROID!`（boot v4）/ `AVBf`（AVB 页脚完整） |
| SHA-256 | `c02015cb9e45e0b17de3c70ff7c5040c8d6d3769845bc2ca3643fe5bb0583560` |
| 版本 | ramdisk 的 `ro.build.version.incremental` = `OS4.0.10.0.XPBCN` |
| Android | 16（SDK 36） |

`devices/popsicle.toml` 的 `[stock]` 三行同步：版本、包地址、以及这个 SHA-256
—— 摘要对不上就当场报错，不会拿错底座去打包。README、AGENTS 里的底座与交付
代号一并改掉。

**注意**：新底座的 `system/lib64` 比上一版多了 69 个库（boot、fastboot、health
等原厂这次补进去了），但 `sbin/` 那套解密链（qseecomd、keymint、gatekeeper、
weaver、secure_element、se_omapi）仍然没有，`recovery-hal.zip` 还是照旧补。
这一层能不能和新的 vendor 对上，得刷上真机试出来。

## 二、模块管理页也走确认页了

V24 把「在文件管理器里点 zip」改成了先确认再装，但**模块管理页的「当模块安装」
没改** —— 它走的是 `Effect::ModuleInstall`，直接同步装掉，页面一句「已安装」，
既没有确认也没有进度。

现在这一条也改用 `Effect::InstallPath`：进的还是那个确认页（模块名 + 版本 +
「滑动以安装模块」），滑过之后是 `Moduleing` 的进度条。`Effect::ModuleInstall`
整个去掉了，少一条没人走的路。

## 三、applier 不再因为 0.03% 的尺寸差把包推给 update_engine

用户报安装系统特别慢，日志里是：

```
install: the payload is left to update_engine:
         odm takes 3892895744 bytes in the package and 3891744768 in super,
         so the layout would have to change
...
install: 8.69 GB of payload written in 313 s (28.4 MB/s), 8 cores
```

**多线程 applier 没坏，是它根本没跑。** `place()` 里原来的判定是
`holds != update.new_size` —— 只要包里的分区和 super 里给它的差一个字节，就放弃。
这次差 **1.1 MB（0.03%）**，是 OTA 打包对齐出来的，不是布局要变。

交给 update_engine 之后慢在哪，日志也写了（`update_engine.log`）：

```
Userspace snapshots disabled: recovery
Compression disabled: recovery
Using legacy Virtual A/B (dm-snapshot)
Remaining free space for COW: 2001661952 bytes
```

recovery 里 userspace snapshot 和压缩都被禁用，只能走 **legacy dm-snapshot**：
每一步先把原分区拷进 COW 再写回去，8.69 GB 实际写了两倍以上。28.4 MB/s 就是
这套机制的上限，换谁跑都一样。

改法：

| 位置 | 原来 | 现在 |
|---|---|---|
| `place()` | `holds != update.new_size` 就放弃 | `holds < update.new_size` 才放弃（真的装不下） |
| `stretches()` | `covered != size` 就放弃 | `covered > size` 才放弃 |

多出来的尾巴落在分区之外，写不到那里去，和原厂 update_engine 写完之后的效果一样。
写满已有的就算完整。

## 四、只出官方版

品牌版（首页写「卑鄙坑Baby」那一版）不再构建、不再发布：

- workflow 的 matrix 从两项减到一项，只留官方那三条品牌常量
- 「用官方品牌重编一次」那一步改成无条件执行（原来是 `if: matrix.suffix != ''`，
  matrix 只剩一项之后那个条件永远假，品牌串会退回默认值）
- Release 只发一个 `skyward-V25-XiaoMi17ProMax.img`，不再有 `-official`
- `SHA256SUMS`、清理清单、`local_build.py` 的产物名都跟着改
- `local_build.py` 的 `--official` 换成空转的 `--brand`，旧脚本调用不报错

## 五、版本号

`Cargo.toml` 的 `[workspace.package] version`、`scripts/local_build.py` 的
`--product`、workflow 的 `NAME` 三处同步到 `25.0.0` / `skyward-V25-…`，
`cargo update --offline --workspace` 把 `Cargo.lock` 的 24 个成员一起拉上去，
没有 24.0.0 残留。

---

# V24 · 模块先确认再装，装的过程有进度（2026-12-12）

V23 刷上后用户报：在文件管理器里点一下 LSPosed 的模块 zip，**直接就刷进去了**，
本应先问他。

## 一、模块不再点一下就装

V21 起的做法是：`module_zipped()` 认出是模块，就在 `Effect::InstallPath` 里
直接调 `install_module()` 装进 `/data/adb/modules`，页面只报一句「已安装」。
当初这么写是因为模块的 `update-binary` 不是给 recovery 跑的，不能走刷机包
那套脚本流程——但「不能走脚本流程」不等于「不用问」。

现在模块走的是一条和刷机包一样要先确认的路：

| 状态 | 页面 |
|---|---|
| `Install::ConfirmingModule { id, name, version }` | 模块名 + 版本，底部「滑动以安装模块」 |
| `Install::Moduleing { id, step, done, total }` | 进度条，跟着解开的条目数走 |
| `Install::Finished` | 装好或失败，和以前一样 |

`Confirm::InstallModule` 是新的滑条确认项，`Effect::InstallModule(zip)` 是新的
运行时动作。`nav.rs` 里回到上一页的行为也接上了：`ConfirmingModule` 直接取消，
`Moduleing` 期间不许走开。

## 二、装的过程有进度

`install_module()` 拆出一个 `install_module_telling(path, tell)`，每解开一个
zip 条目调一次 `tell(第几个, 一共几个)`。

运行时在后台线程跑它，通过 `mpsc` 把进度送回页面；主循环每 60 ms 取一次，
写进 `Install::Moduleing`，页面上的横条跟着涨。装完才读回模块列表、转
`Install::Finished`。

## 三、`module_zipped` 现在返回模块信息

```rust
fn module_zipped(path: &str) -> Option<ModuleProp>   // { id, name, version }
```

原来只返回 `bool`。现在用 `by_index_raw` 找到 `module.prop`（只读中央目录，
不解压），再只解压这一个小条目读它的 `id` / `name` / `version`，确认页上
才有东西可显示。

## 四、验证

- `cargo check -p skyward-ui`：**0 错误**
- `cargo check -p skyward`：与 V23 去重后错误集合完全一致（24 条，全是 chroot
  非 android target 的 cfg 问题，无新增）
- CI 跑两版镜像 + `check_build.py` 自检

## 五、顺带

V23 的打点留着了（`tapped, may_install took` / `is [not ]a module, told in` /
`installer thread is up at`），另外加了一条 `the module install took X s`。

---

# V23 · 点压缩包进安装页不再卡八秒，首次触控不再失灵（2026-12-12）

V22 刷上后报了两个手感问题，都查到了根因，都修了。

## 一、点压缩包要等约八秒才进安装页

`module_zipped()` 判断一个 zip 是不是 Magisk / KernelSU 模块，原来用
`zip.by_index(i)` 取每个条目的名字。`by_index` 返回的是可读流，**它得先把
这一条解压出来才给名字**。于是判断一个包要走完整圈，等于把整个 zip 解压一遍，
而这段代码跑在页面线程上、在 `Effect::InstallPath` 里同步执行。

耗时与包体积成正比：500 MB 大约两三秒，2 GB 就要八秒左右。这八秒里页面连
第一帧都画不出来，日志里连一条 `frame Installing` 都没有。

改成 `by_index_raw(i)`：只读中央目录里的名字，一个字节的压缩数据都不碰。

```rust
(0..zip.len()).any(|i| zip.by_index_raw(i).map(|e| e.name().ends_with("module.prop")).unwrap_or(false))
```

同时给这条路加了三行打点（点下去、判完是不是模块、安装线程起来），下次
有卡顿能直接从日志看卡在哪一段。

## 二、解密后第一次触控要等几秒才有反应

日志里触控面板 4.379 s 就位、解密 5.404 s 完成并放出菜单，但第一次触控直到
6.923 s 才被读到。中间那一秒半是被 `services::supervise()` 的重试占住的：

`qseecomd` 与 `secure_element-service.qti` 在解密完成后已经没有用处，却还在
反复以 `exit status: 255` / `1` 立刻退出。监督线程按 `RESTART_DELAY = 1s`
退避重试，日志里 5.560 / 6.586 / 6.586 三次，累计卡了约 1.4 秒。

三处改动：

| 改动 | 原来 | 现在 |
|---|---|---|
| 首次快速失败后的等待 | 1 s | **150 ms**（`SETTLE`），第二次起才 1 s |
| 同一种快速失败的容忍次数 | 3 次 | **2 次**（`TIRESOME`） |
| 解密完成后这些程序再退出 | 仍会重启 | **不再重启**（`DATA_IS_OPEN` 标记，`ui.rs` 解密完成点调 `services::data_is_open()`） |

第三处是关键：它们只为解开 `/data` 而起，这一步做完就该让它们歇着。
`qseecomd` 在 4.747 s 就已经报过 ready（`vendor.sys.listeners.registered`
就绪），之后的重启纯属浪费。

三层叠加后，那段卡顿从约 1.5 秒降到接近 0。

## 三、没动的部分

`Server::new` 里的 `hashes: vec![None; blocks]` 看着像元凶，实际跑在 FUSE
线程里、且 `LocalFile::steady()` 为真时根本不用（`checking()` 会清空它），
不阻塞页面，所以没改。

## 四、验证

- 本地 `cargo check -p skyward`：错误集合与 V22 去重后**完全一致**（24 条，
  全是 chroot 非 android target 的 cfg 问题，无新增）
- CI 跑两版镜像 + `check_build.py` 自检

---

# V22 · 合入上游两条：程序库加载器与滑块行程（2026-12-12）

上游 `kirklin/skyward` 从 v0.5.0 到 v0.5.2 一共 13 个提交，本版只取与
popsicle 相关的两条，其余是宽屏/平板 UI 与 dada、haotian、houji 三台机器的
配置，本仓库用不到。

## 一、程序库加载器（上游 `736ea54`）

有些程序自带 capabilities、又以非 root 账号运行，内核不给这种进程传
`LD_LIBRARY_PATH`——loader 只看它自己的那几个目录。它们想要的库若在
`/mnt/system/system/lib64`、`/odm/lib64` 之外的别处，就找不到。

新增 `crates/skyward-programs/src/loaded.rs`：读 ELF 的 `DT_NEEDED` 与
`DT_RUNPATH`，展开 `$ORIGIN` / `$LIB`，把 loader 找得到的库递归走完，剩下
找不到的按「别处有」与「哪都没有」分两类返回。`services::bring_within_reach`
再把「别处有」的那些先拷进 `/system/lib64` 下的临时名、再改名就位（有进程
已打开旧副本时不打断它）。

同时合入的还有 NXP weaver 那条：`Step::Drive` 与 `Driver { module, node }`
让密钥链在启动 secure element 服务前先加载 `nxp-nci`、等 `/dev/nq-nci`
出现、再按手机上自己的 ueventd 规则给它属主。popsicle 的 weaver 是 NXP 的
（`weaver_first = true`），走这条路。

顺带把 `main.rs` 里重复三处的 `cfg.modules.sources → source_dir` 收成
`module_folders()`，`start_logd` 的拷库也改用 `services::place()`。

## 二、滑块行程（上游 `23200f3`）

`widgets::slider` 的填充宽度原来是 `w * value`，滑钮中心落在
`x + fw - h/2`，于是值到 1 时滑钮越出右端、到 0 时填充缩成最小圆点。
改成按滑钮能走的行程算：

```rust
let travel = (w - h).max(0.0);
let fw = w - travel * (1.0 - value.clamp(0.0, 1.0));
```

`prefs::set_slider` 同步改成 `(x - track.x - track.h/2) / (track.w - track.h)`，
让「画出来的位置」与「点下去算的值」用同一个坐标系，滑钮始终贴手指。

## 三、没合的部分

上游这两版还带：`split.rs`（1232 行，横屏宽视图侧栏并排）、退出键导航统一、
搜索框标记态、关于页浮起过渡、preview 任意尺寸绘制、滑块之外的两个 UI 修复
（`f66b2da`、`56453eb` Windows 路径）。popsicle 主屏 1200×2608 是竖屏，
宽屏分支走不到；Windows 路径只影响 Windows 主机出包。都不合。

## 四、构建

CI run [48835312960](https://github.com/Ff428/skyward-XiaoMi17ProMax-recovery/actions/runs/48835312960)
全绿：tools（aarch64 编译）、tests（crypto/config/modules）、brand 与 official
两版镜像各跑完取底包 → 补 HAL → 打包 → `check_build.py` 自检。

期间修掉两处 `Step::Drive` 未覆盖：`secure.rs` 的 `driver.map` 用错了变体，
`main.rs` 有两处 `match` 少了分支（本地 chroot 非 android target，这两段被
`cfg` 挡住，只有 CI 的 `cargo ndk` 才暴露）。

---

# V21 · 排序页拖动真修好了：全程用固定槽位快照（2026-12-02）

V20 当时收工太早：那一版只在「干净状态」下拖对了，按用户的实际走法（先在
排序页点一条拎起来，再长按栏标题往下拖），一栏从第 1 位拖到第 2 位，结果跑
到了**最后一位**。两个根因叠在一起：

## 一、槽位几何每帧都从「重排后」的帧重建

`section_at` 原来每次都用当前渲染帧里各栏标题的位置判「手指停在第几栏」。可
换过位之后各栏高矮不同（展开的栏带一排条目），整体会重排：手指明明还停在
第 2 栏的旧位置，新帧里那一带已经算成第 3 栏，栏就一路往底滑。

改成：长按拎起一栏的那一刻，把各栏标题的物理位置拍成快照（`section_slots`），
整段拖动都用这张快照判「第几栏」，换位后栏怎么重排都不影响；松手 / 第二根手
指按下才清掉。

## 二、拎着一条时清 pick 会让参照系整体上跳

手上拎着一条（`home_pick = Some`）时，长按栏标题原来会先把那条放下（`home_pick
= None`）。放下让「单独放在首页」那块少一行、整排栏目往上跳一截 —— 视觉参照
系变了，按下的手指位置和重排后的栏目对不上，怎么拖都不换位。改成拖动期间先
留着那条、松手再放下，布局全程不动。

## 真机点验（1200×2608，注入 /dev/input/event8）

- 干净状态：`[刷机备份, 文件模块, 系统设置]` 长按第 1 栏拖到第 2 位 →
  `[文件模块, 刷机备份, 系统设置]`，只换一格。
- 拎着一条状态：`[文件模块, 刷机备份, 系统设置]` 长按第 1 栏拖到第 2 位 →
  `[刷机备份, 文件模块, 系统设置]`，只换一格，**不再跑到最底**。
- 恢复默认：拖成 `[文件模块, 刷机备份, 系统设置]` 后点「恢复默认顺序」 →
  回到 `[刷机备份, 文件模块, 系统设置]`。

## 版本与产物

- `Cargo.toml` `21.0.0`、产物名 `skyward-V21-XiaoMi17ProMax`。
- 本机品牌 `c653450b…`、官方 `30bed36c…`。

# V20 · 排序页拖动：换过位之后重新取几何（2026-12-02）

V19 的真机上，把一栏从第 1 位往下拖到第 2 位，它跑到了**最后一位**。

根因：换位时只把命中的「第几栏」改了名次，没改它们的位置。每栏高矮不同
（展开的栏带一排条目），名次一改，`section_slots` 里记的 y 就对不上新位置：
手指在第 2 位，却被算成指着第 3 位，于是一路往底走。

改成：换过位就把这份几何清掉，下一帧重画后由 `section_at` 重新取（手指接着
移动，最多丢一帧的判断）。拎起来那一刻不再清 —— 旧的几何还是对的，第一次
移动就能用。

## 点验

- 手上拎着一条（`HomePlace(...)`）时，长按第一栏拖动：标题条点亮，拖过一格
  就换一格，**只换一格**，不会再滑到最底。
- 恢复默认顺序回到 `[刷机备份, 文件模块, 系统设置]`。

## 版本与产物

- `Cargo.toml` `20.0.0`、产物名 `skyward-V20-XiaoMi17ProMax`。

# V19 · 排序页：拎起一栏看得见，拎着一条也拎得动一栏（2026-12-02）

用户报「首页排序里分组长按拖动换位、恢复默认顺序 没有效果了」。

真机复现：页面处在「手上拎着一条」的状态时（点过任意一条，标题右侧的动作从
`HomeOpenSection(i)` 变成 `HomeToSection(Some(i))`），长按标题不会拎起一栏 ——
我 V16 的长按分支只认 `HomeOpenSection`。于是拖动没反应；点标题也只是把那条
放进去，看着就是「坏了」。

## 一、拎着一条也能拎起一栏

`tick()` 的长按分支改成同时认 `HomeOpenSection(i)` 与 `HomeToSection(Some(i))`，
拎起一栏时先把手上那条放下（`home_pick = None`）。两种手势不再互相挡。

## 二、拎起来看得见

新增 `State::home_grab`：正被拎着的那一栏，标题条点亮成强调色、标题字按强调色
反色重画。原来长按之后界面一点动静都没有（只有 80 ms 的震动），直到跨过邻居
才换位，感觉就是「没抓到」。

`home_grab` 跟着换位走（`move_section` 里同步），松手/第二根手指按下/恢复默认
顺序都会清掉。

## 点验

- 手上拎着 `Wlan` 时（`HomePlace(...)` / `HomeToSection(...)` 状态）长按第一栏
  标题 → 标题条点亮、拖到第二栏 → `sections=[文件模块, 刷机备份, 系统设置]`。
- 恢复默认顺序 → 回到 `[刷机备份, 文件模块, 系统设置]`，拎起态一并清掉。

## 版本与产物

- `Cargo.toml` `19.0.0`、产物名 `skyward-V19-XiaoMi17ProMax`。

# V18 · 控制中心的字看得见了 · 改设置不再闪一下（2026-12-02 全功能点验）

真机把首页、搜索、文件管理、排序、多选、无线网络、选项设置、四套主题、
充电设置、控制中心（磁贴 / 滑杆 / 编辑态）逐项点了一遍，抓到两个问题。

## 一、控制中心整片文字看不见（浅色 / 柔光 + 壁纸）

`paint_shade` 里墨色取的是 `t.pal.text`，而 `Theme::recolour` 在**有壁纸**时
会把墨色按「壁纸 + 前景薄纱」重算 —— 深壁纸下 `t.pal.text` 是白的。面板底色
却是写死的浅色（浅色 `246,246,248`、柔光 `224,234,250`），于是白字压浅底：

- 时钟、日期看不见；
- 每枚磁贴的名字看不见；
- 「设备状态」标题与读数看不见；
- 编辑态「开关与动作 / 页面」的候选圆圈、图标、名字全看不见
  （V16 把写死的 `white` 换成 `ink` 只是换了个白法，病根在 `ink` 本身）。

改成**按面板取墨色**：浅色与柔光用深墨 `22,26,36`，深色与暗光用白。
面板底色是常量，墨色也必须是常量，不能再跟着壁纸走。

## 二、改「息屏时间」时整页重画触发断言（panic）

```
a page drawn again in part is as tall as it was
  left: 2608   right: 2684
```

`render()` 的局部重绘（`refresh_rows`）假定「重画的这一版和屏上那张一样高」，
用的是 `assert_eq!`。把「息屏时间」从 30 秒改成「永不」，页面底下那句说明从
一行变两行，页面高了 76 px → 断言失败 → 这一轮整轮作废、界面闪一下再回来。

改成：高度不一样就丢掉这张帧、整页重画（`self.frame = None; break;`），
断言留着只在测试里用。

## 点验过、没问题的

首页（搜索条折叠、设备卡、分组展开/折叠）、搜索页（输入、结果、点结果跳转、
关闭）、文件管理（排序弹层、多选、勾选、底部工具条）、无线网络页（开关、
手动 IP、已保存/附近网络）、选项设置（四套主题切换、强调色、亮度、息屏时间、
振动强度、触摸振动、语言、时区）、充电设置（档位、温控滑杆、开关）、
控制中心（磁贴开关、两根滑杆、编辑态增删磁贴）。

## 版本与产物

- `Cargo.toml` `18.0.0`、产物名 `skyward-V18-XiaoMi17ProMax`。

# V17 · 首页那张卡上的名字跟蓝牙名走（2026-12-02）

**用户报**：手机改名成「Xiaomi 18 Pro Max」，首页卡片还写着「Xiaomi 17 Pro Max」，
改蓝牙名也不跟着变。

真机上的三份数据：

| 位置 | 值 |
| --- | --- |
| `/data/system/users/0/settings_secure.xml` 的 `bluetooth_name` | `Xiaomi 18 Pro Max` |
| `/data/system/users/0/settings_global.xml` 的 `device_name` | `Xiaomi 17 Pro Max`（停在老名字） |
| `ro.product.marketname` | 空（这台机器只有 `ro.product.model` = `2509FPN0BC`） |

老逻辑：先读 `device_name`，只有它「一字不差就是机型」才让位给蓝牙名。这台机器
`marketname` 是空的，`model` 成了空串，`filter` 永远通过 —— 于是永远用 global 那个
停在 17 的名字，蓝牙名一次都没读到过。

改成**蓝牙名优先**：`bluetooth_name` → `device_name`（改过的、不等于机型的）→
`device_name`（secure 里那份）→ 机型。改名时 MIUI 只保证蓝牙名跟着变，这是唯一
靠得住的那一份。

测试同步：`the_bluetooth_name_is_read_before_the_one_in_the_settings`（改名）与新的
`without_a_bluetooth_name_the_settings_name_stands`（没配过蓝牙时退回设置里那份）。

## 版本与产物

- `Cargo.toml` `17.0.0`、产物名 `skyward-V17-XiaoMi17ProMax`（Cargo /
  `scripts/local_build.py` / CI `NAME` 三处 + `Cargo.lock`）。

# V16 · 首页回 V13 的摆法 · 搜索条上滑收起来 · 控制中心浅色下看得见 · 分组拖动排序（2026-12-02）

## 一、首页出厂摆法回 V13

V14 按上游 v0.5.35 改成「顶置两条 + 三栏 3/8/7」，用户要 V13 那套，改回来：

- 顶置四条：无线网络 / 文件管理 / 模块管理 / 安装刷机
- 三栏：刷机备份 3（文件传输 / 备份 / 恢复）、文件模块 5（重设标签 / 服务 / U 盘 /
  分区文件系统 / 接收）、系统设置 11（系统 / Root / 应用数据 / 终端 / 录制 / 充电 /
  挂载 / 分区 / 任务 / AVB / 解密）
- 「其他」8 条：设置 / 首页排序 / 日志 / 清除数据 / 更新 / Skyward 更新 / 重启 / 关机

`upgrade()` 认旧摆法的那一处也跟着改回按 `FLASH` 判（那份「一栏」的旧版的其余
条目 = 默认减掉那三条）。

## 二、文件管理页底色回主题

V14 按上游 v0.5.30 把整页铺成主题卡片色（不透壁纸）。用户要回 V13：`files::page()`
与 `files::palette().page` 回到 `t.pal.bg` —— 有壁纸时透上来，没有时就是主题底色。

## 三、首页搜索条上滑收起来，带过渡

搜索条不再画进画布，交给 `Frame::fold`：

- 手指往上带，条子**上沿钉在原处、下沿跟着页面收**，图标与文字先在 26dp 里淡出，
  条子再淡；
- 收完（条子高度让光）下面的内容顶上来补掉那一块；
- 大标题先钉着不动，等条子收完（`span` = 条高 + 间距）才跟着页面走；
- 松手时过了多半就收到底，不过半弹回去（`Fold::settle`）。

`Fold` 与 `act.rs` 里搜索页的 morph 都是现成的，缺的只是首页这一枚；以前首页把
条子直接画进画布，所以只会整条跟着页面滚走。

## 四、控制中心编辑态「添加」在浅色/柔光下看得见

编辑时滑条底下那两段（开关与动作 / 页面）的候选磁贴，圆圈、图标、名字以前写死
`white.with_alpha(...)`：浅色（主题 0）与柔光（主题 2）面板是浅底，白字白圈等于
一片空白 —— 用户 2026-12-02 的截图就是整段只剩一点点影子。现在跟面板墨色走
（`ink`，深浅两套都按主题取）。

## 五、排序页：分组可以长按拎着上下换位

- 长按一栏的标题 → 拎起来；手指过哪一栏的标题，就跟那一栏换位；到了屏幕上下
  90dp 那一条边，页面自己滚；换一格震一下（80 ms 冷却）。
- 换位用与「上移/下移」圆钮同一套滑动：整栏从旧位置滑到新位置。
- **滑动改成按时间收**：原来每帧乘 0.42，60 帧下四帧就到了，看着是「一下跳过去」；
  现在 τ≈70 ms，二百多毫秒滑完。
- 顺手删掉 `tick()` 里重复的两段（滑回与长按各写了两遍，一次 tick 收两遍，
  滑动只有一半的帧数）：这是「没有它的流畅」的直接原因。
- 「其他」那一块在栏与栏之间，跟着换位的栏让位（`home_rest_at` 同步调整）。

## 版本与产物

- `Cargo.toml` `16.0.0`、产物名 `skyward-V16-XiaoMi17ProMax`（Cargo /
  `scripts/local_build.py` / CI `NAME` 三处 + `Cargo.lock`），文档里的版本号同步。
- 本机出包、双槽刷入后点验：见本轮交付说明。

# V15 · 首页搜索框回来 · 控制中心「充电设置」 · 解锁键盘不再先闪数字键盘（2026-12-02）

用户拿 0.0.258 那版的截图点名的三处，加上他自己报的一个顺序问题。

## 一、首页顶上加回搜索框

`pages::home()` 从「没有搜索条，页面就从手机本身开始」改成顶上先摆一条
`SEARCH_HINT`（「搜索功能与分区」）的胶囊，点它进 `Screen::Search` ——
`act.rs` 里「搜索条从首页位置飘上去、键盘跟着上来」那一段一直留着，缺的
只是首页这一枚。文案与 `search_layout` 都是现成的，没有新控件。

## 二、控制中心多一枚「充电设置」

`Tile::Charge`（存文件用 `charge`）：图标 `Icon::Battery`，一按打开
`Screen::Charge`（限温、快充档位、电池读数那一页）。加进 `TILES` 末尾，
「添加磁贴」里就能加。

这一枚以前在磁贴文件里存在也会被丢掉：`Tile::from_id("charge")` 认不出来。
所以 0.0.258 那版把 `charge` 写进 `/metadata/skyward/tiles` 之后换到本仓，
这一枚就消失了 —— 现在认得，摆回去自己就回来。

## 三、解锁键盘先按上一次的锁屏类型摆

**用户报**：混合密码的机器进解密页先弹纯数字键盘，过一会儿才换成 26 键。

根因：`Data::Closed | Data::Opening` 时锁屏类型还没读出来（要等 data 分区
挂上、`locksettings.db` 读出来），那一支直接给 `Keys::Digits`。

改法：`/metadata/skyward/lock-kind` 记下上一次解出来的类型（1 图案 / 3 PIN /
4 混合密码，手机自己的编号），下次起来先按它摆键盘；没有记录时仍按数字键盘。
写回点在 `show_closed()`（`c.lock` 就在那儿）。

它不进封起来的 `credential`：这一条只是「键盘长什么样」，丢了最多先闪一下。

# V14 · 上游 v0.5.23→v0.5.44 八项搬进来（2026-12-02）

上游在 24 小时里发了 15 个 release。逐项对着源码判过，搬的是这八条；两条
路线冲突的（`scale_samples` + wavetable + `FF_GAIN`）没有搬 —— 上游自己在
v0.5.40 / v0.5.42 / v0.5.44 三版里都写着「17 Pro Max 强度滑条仍无效」，而本仓
走 `FF_SINE` → BUZZGEN + magnitude，强度是真能变的。

## 一、更新下载不再吊死在一个源上（上游 v0.5.43）

- `skyward-net/src/http.rs`：`CONNECT` 15 s → **6 s**，`STALL` 30 s → **12 s**。
  一个被墙的源不再白占半分钟。
- `skyward/src/updates.rs`：低于 **40 KB/s 撑满 3 秒**就主动换下一个源，
  `.part` 留着续传（已下的字节不重来）；换源上限「源数 × 2」。
  `download::fetch` 多一个 `slow` 标志，命中时回 `TooSlow`。
- 进度行后面跟**这一轮的来源主机名**：`12.3 MB / 50.9 MB · 780 KB/s · ghfast.top`。
  `updates::Event::From(String)` → `DownloadJob.from` / `SkywardJob.from`。

## 二、记住的锁屏密码加密封存（上游 v0.5.41）

`crates/skyward/src/remember.rs` 原来把锁屏密码明文写进
`/metadata/skyward/credential`（只有 0600 权限）。现在写的是：

```
1 字节 mark(0x01) ‖ 12 字节 nonce ‖ AES-256-GCM 密文与 tag
```

密钥 = `SHA-256("skyward kept screen lock, v1" ‖ ro.serialno)` —— 文件拷到别的
机器上解不开。**旧明文照旧能读**：读到不是 0x01 开头的，当明文用，并顺手写回封好的。

真机点验：写入 6 字节 `000000` → 重启 → 文件变成 40 字节、首字节 `01`、
日志 `the kept screen lock was in the clear; it is sealed now`。

## 三、文件管理页整页一个背景（上游 v0.5.30）

`files::page()` 与 `files::palette().page` 从 `t.pal.bg`（有壁纸时全透明）改成
`t.pal.card` 满 alpha。行画布会被复用，铺壁纸就会在滚动时把同一块图反复贴出来
（一格格重影）。代价是这一页不再透壁纸 —— 与上游同一个取舍。

## 四、首页「版本更新」行显示当前版本号（上游 v0.5.41）

`skyward_value()` 在没有更新、没有下载、没有刚更新完时返回 `RUNNING`，
不再是空白：不问一次就看不见自己装的是哪一版。

## 五、每次启动都往 persist 留现场（上游 v0.5.38 / v0.5.39）

新模块 `crates/skyward/src/live.rs`：

| 文件 | 何时写 | 大约多大 |
| --- | --- | --- |
| `logs/live/recovery.log` | 每两分钟 | 25 KB |
| `logs/live/kernel.log` | 每两分钟（`dmesg`） | 500 KB |
| `logs/live/logcat.log` | 只在启动后第一次（`logcat -d`） | 1.4 MB |
| `logs/<时间戳>/` | 解密失败时 | 约 2.5 MB |

整个 `/mnt/vendor/persist/skyward/` **8 MB 硬上限**，超了从最老的失败日志删起；
`logs/live`、壁纸副本不参与清理。解密失败页直接写着日志路径与取法。

真机点验（16:34 那次启动）：`logs/live/` 三份齐，`kernel.log` 446 KB、
`logcat.log` 535 KB、`recovery.log` 3.3 KB。

## 六、出厂首页按上游 v0.5.35 重排

- 顶置由四条（无线网络 / 文件管理 / 模块管理 / 安装刷机）改成**两条**：
  无线网络、Skyward 更新。
- 三栏改为：刷机备份（安装 / 备份 / 恢复 3 条）、文件模块（文件 / 应用数据 /
  模块 / 分区 / 服务 / 接收 / U 盘 / 文件传输 8 条）、系统设置（首页排序 / 设置 /
  系统 / 更新 / 重启 / AVB / 清除数据 7 条）。
- 「其他」11 条：解密 / Root / 充电 / 终端 / 重设标签 / 日志，加本仓比上游多的
  任务 / 录制 / 挂载 / 分区文件系统 / 关机。

只影响「没存过布局」的机器与「恢复默认顺序」；已经自己排过的不动（`upgrade()`
只认那一栏/四栏两种旧形状）。

## 七、首页画布四屏（上游 v0.5.42）

`pages::home()` 的画布从三屏改成四屏（`long_page_n(cx, 4)`）：条目全展开时
最后一条不再被切掉。末尾仍 `crop_height` 到真画到的位置，所以滑到底就停。

## 八、触控没有面板时每秒自己找一遍（上游 v0.5.40）

`input.rs::read()` 里加 `looked_at` + `SWEEP_EVERY = 1 s`：一个面板都没有时，
不再只等 `/dev/input` 的 uevent，每秒自己 `scan()` 一次。原来只在「读错过之后」
才退避重试，节点起来了但 uevent 没来就是「触控时有时无」。

## 版本与产物

- `Cargo.toml` `14.0.0`、产物名 `skyward-V14-XiaoMi17ProMax`（Cargo /
  `scripts/local_build.py` / CI `NAME` 三处 + `Cargo.lock`）。
- 本机 `3933c64f…`，双槽已刷并点验：版本 `14.0.0` 起来、`/data` 自动解密成、
  persist 现场三份齐、明文凭据被封存。

# V13 · 设备卡上的「可用空间」补上了（2026-12-01）

**用户报**：别人的 0.0.258 那版设备卡上有「可用空间」，我们的 V12 没有那一格。

## 一、为什么没有

`storage()` 的空余是 `/data` 的 `statvfs`，而 `/data` 是**解密页挂上去的**
（`mounting it took 0.050 s`，落在 5.08 s）。读数线程比它早得多：

```
[3.08] recovery up          读数线程起来，第一次全量：/data 还没挂 → free = None
[5.08] /data 挂上
[5.08..35.08] 三十秒之内没有第二次全量  → 设备卡那一格一直空着
```

`readings.rs` 的 `ALL_EVERY` 是 30（每三十次电池读数才走一遍全量），启动那一次
没读到，之后就得等三十秒。0.0.258 那版没有这个节流，它每秒都 `collect`，所以
一进主页就有数字。

## 二、改法

```rust
// readings.rs
const ALL_EVERY: Duration = Duration::from_secs(30);
const STORAGE_EVERY: Duration = Duration::from_millis(400);   // 存储还空着时的重试间隔
const STORAGE_TRIES: u32 = 20;
```

- `Readings::ask_all()`：新的「连存储一起读」的请求，解密完成时叫一次
  （`ui.rs` 的 `the decrypt page is done` 那一支）。`ask()` 仍是只读电池。
- 上一次全量没读到 `storage.free` 就把 `storage_left` 记下，隔 `STORAGE_EVERY`
  再采，最多二十次；读到了就归零，回到三十秒的周期。

## 三、顺手修掉的一个更早的坑

改第一版时把「每轮循环 +1」当成了秒数，结果启动那几秒 udev 事件成片到来、
`ask()` 一秒叫十几次，`ticks` 飞快涨到阈值 —— **一秒里跑了十八次全量**
（`storage:` 临时日志的实测），存储的二十次重试也在那一秒里耗光。

现在间隔全部按 `Instant` 算，并且 `STORAGE_EVERY` 同时是**两个全量之间最短的
间隔**，`ask()` 再密也不会连着采。

## 四、真机点验（1200×2608，双槽 `5e129de5…`）

```
[3.081] popsicle 13.0.0 recovery up
[5.650] the decrypt page is done; the menu shows
[6.7  ] 截图：设备卡四格 —— B / 已解密 / 361.5GB 可用空间 / 100% 充电中
```

`/data` 的实际空余 `stat -f` 是 88262504 块 × 4096 = 361.4 GB，显示 361.5GB。

## 五、版本与产物

- `Cargo.toml` `13.0.0`、产物名 `skyward-V13-XiaoMi17ProMax`（三处 + `Cargo.lock`）。
- 本机品牌 `5e129de5…`，双槽已刷并点验。

# V12 · 修 V11 的触摸全断：接管与换面板都要写那一次（2026-12-01）

## 一、V11 错在哪

V11 为了消掉「启动后点不动」，给触摸开关的写入加了一个十秒静默期，**连「接管
面板」那两次也一起挡了**：

```
[4.588] touchscreen: Xiaomi_Touch_Input_1 taken in      ← 写了（副屏）
[4.654] touchscreen: Xiaomi_Touch_Input_0 replaces ...  ← 被静默期挡掉，没写
```

`enable_touch_raw` 是**按 input 节点各管各的**：副屏那份写成 0 了，主屏
（`Xiaomi_Touch_Input_0`，就是用户摸的那块）还停在 raw 模式，上报的是原始数据，
UI 解析不出坐标 —— 用户报「完全不能触摸」就是这么来的。

## 二、改法

- `take_panel()` 与 `choose()` 里替换面板那两处**恢复无条件写**：接管一次写一次，
  换面板再写一次。两次相隔 70 ms，THP 重配叠在一起，用户感觉不到。
- 静默期只留给 `poke()`（主页上来）与 `on_wake()`（亮屏）：接管后十秒内不再补写，
  启动时那第三次写就不发生；息屏很久之后亮屏那一次照写。

## 三、真机点验

V12 双槽刷入后：

```
[4.588] wrote 0 to /sys/class/touch/touch_dev/enable_touch_raw
[4.655] wrote 0 to /sys/class/touch/touch_dev/enable_touch_raw     ← 主屏这次回来了
[5.680] the decrypt page is done; the menu shows
（没有 the page came up … touch switch is written）
```

主页上屏后点 (600,1000) 直接进「无线网络」，再点进「模块管理」—— 触摸恢复，
启动时也不再补写第三次。

## 四、版本与产物

- `Cargo.toml` `12.0.0`、产物名 `skyward-V12-XiaoMi17ProMax`（三处 + `Cargo.lock`）。
- 本机品牌 `30104395…`，双槽已刷并点验。

# V11 · 启动后那几秒点屏幕没反应：触摸开关被写了三次（2026-12-01）

## 一、现象与日志

**用户报**：进 recovery、自动解密完成后第一时间点屏幕没反应，要等大概五秒。

`adb shell dmesg | grep skyward` 拉出 V10 的启动时间线：

```
[3.491] the pages are turning                       UI 主循环起来
[4.399] input /dev/input/event7: "Xiaomi_Touch_Input_1" ...  副屏面板注册
[4.468] input /dev/input/event8: "Xiaomi_Touch_Input_0" ...  主屏面板注册（顶掉副屏）
[5.308] the menu shows                              主页上屏
[5.309] the page came up at 5304 ms; the touch switch is written, value 0
[5.309] wrote 0 to /sys/class/touch/touch_dev/enable_touch_raw for the touchscreen
```

**开关被写了三次**：副屏接管（4.4 s）、主屏顶替（4.47 s）、主页上来（5.3 s）。
`enable_touch_raw` 写一次，触摸驱动就把 THP 重配一遍，日志里每写一次一行
`store_enable_touch_raw`，**正按着的手指会断**（这个坑 2026-11-23 就记过一次，
当时只是把「前十几秒每两秒重写」去掉，防抖留了 300 ms —— 挡不住跨 70 ms 与
800 ms 的这三次）。

## 二、改法

`input.rs`：

- `POKE_GAP` 从 `300 ms` 提到 **10 秒**，接管、主页上来、亮屏三处共用。
- `take_panel()` 与 `choose()` 里替换面板那两处也按 `POKE_GAP` 判断：副屏先到、
  主屏随后顶掉的 70 ms 里不再写第二次。
- 结果：一次启动只写一次开关；息屏很久之后亮屏那一次照写（`writes_at` 早过了
  十秒）。

## 三、真机点验

V11 双槽刷入后重启，`grep` 到的只有：

```
[4.577] touchscreen: Xiaomi_Touch_Input_1 taken in
[4.577] wrote 0 to /sys/class/touch/touch_dev/enable_touch_raw for the touchscreen
[4.635] touchscreen: Xiaomi_Touch_Input_0 replaces "Xiaomi_Touch_Input_1"
```

没有第二次写，也没有 `the page came up ... touch switch is written`。
脚本按 `/proc/uptime` 对齐，**uptime 6.04 s** 时点 (600,1000)，页面当帧就进了
「系统更新」—— 启动后第一次落指就是有效的。

## 四、版本与产物

- `Cargo.toml` `11.0.0`、产物名 `skyward-V11-XiaoMi17ProMax`（三处 + `Cargo.lock`）。
- 本机品牌 `eeb1990a…`，双槽已刷并点验。

# V10 · 手动 IP 页也接上那套键盘（2026-11-30 · 22:xx）

**用户报**：「手动 IP」这个界面键盘也不对 —— 进来键盘就摆着，四个输入框和两个
选项被压在下半屏里。

**改法**：

- `draw.rs` 的 `keys_up()` 与 `nav.rs` 的 `open()` 加上 `Screen::WlanStatic` ——
  进来先给整页，不摆键盘。
- `pages::wlan_static` 的 `keyboard_hits` 只在 `s.keys_up` 时画；四个格子本来就有
  `Action::TypeInto(Field)` 的命中。
- `Action::TypeInto` 在手动 IP 页置 `keys_up = true`（点哪一格叫键盘），并把
  `static_field` 指到那一格（原来只认第一格，点别的格光标不动、字也落第一格 ——
  顺手修掉）。
- `Cap::Enter` 在手动 IP 页触发 `Action::ApplyStatic`：键盘上的「应用」只管应用，
  不再什么都不做，也不收键盘。收键盘靠手指上下划或点屏幕空白。

**真机点验**（1200×2608，双槽 `f3ce360d…`）：进页无键盘、四格与两个选项整页可见；
点 DNS 格 → 键盘弹、光标落在 DNS；点标题空白 → 键盘收起；再点 DNS 弹、按「应用」
→ 键盘保持（空地址被拒，提示照旧）。

## 版本与产物

- `Cargo.toml` `10.0.0`、产物名 `skyward-V10-XiaoMi17ProMax`（三处 + `Cargo.lock`）。

# V9 · 点屏幕空白也收键盘；「搜索」键不再收键盘（2026-11-30 · 22:xx）

## 一、收键盘多一条路：点屏幕上没有控件的地方

**用户要的**：「上下滑动和点击屏幕任意位置，都会回收键盘」。

**改法**：`input.rs` 的按下处理里，`hit` 为空（没点到任何控件）而且不在屏幕边上
（边上那一下留给返回手势）时，先 `drop_keys()` 收键盘，这一下还能接着往下拖
（`Drag::Scroll`）—— 点一下只是把键盘收走。
滑动那条路也加固了：`no_scroll` 分支多要求 `keys_up`，按下就已经收了键盘时，
后面的滑动直接按普通滚动走，不会被「带键盘的页」卡住。

**只在键盘真摆着的页生效**：搜索、终端、添加网络、网络下载。

## 二、键盘上的「搜索」不再收键盘

**用户要的**：「所有界面，调出键盘后，不要点击搜索回收键盘动作，尤其是在文件
搜索里」。

**改法**：`Cap::Enter` 在搜索页删掉「收起键盘」那一条，回车恢复原来的意思 ——
打开第一条结果（空查询时什么都不做，也就不会误跳）。收键盘只走两条路：手指
上下划、点屏幕空白；搜索页还可以点右上角 ✕ 退出搜索。
添加网络 / 网络下载上的「连接 / 开始下载」本来就不收键盘，保持。

## 三、排序页的分组标题底改回半透明

`section_bar` 的底从「卡片色再压暗」改成**半透明黑**（`rgb(0,0,0)` alpha 56），
透出壁纸，只是把这一行的底压暗一点 —— 不要实色。

## 四、版本与产物

- `Cargo.toml` `9.0.0`、产物名 `skyward-V9-XiaoMi17ProMax`（三处 + `Cargo.lock`）。
- 本机品牌 `78aa704e…`，双槽已刷并点验。

# V8 · 键盘点一下才来、划一把就走；排序页标题有底（2026-11-30 · 21:xx）

## 一、所有带键盘的页同一套：点输入区叫出来，手指划一把收回去

**用户要的**：搜索页、终端、添加网络、网络下载这几个界面，键盘都改成「点输入区
才叫出来」，并且「划动屏幕，键盘要收回去」；键盘上的「搜索 / 回车 / 连接 /
开始下载」键不再兼任收键盘，只做它本来的事。

**改法**：

- `state.search_keys` 改名 `keys_up`，从「只管搜索页」扩成管**搜索页、终端、
  添加网络、网络下载**四个页（`app/draw.rs` 的 `keys_up()`）。编辑器、WLAN 密码、
  解密仍是常驻键盘。
- `app/nav.rs` 的 `open()`：进终端、添加网络、网络下载时先 `keys_up = false`
  —— 一进来给整页内容，不摆键盘。
- `app/act.rs` 的 `Action::Keys(bool)`（原 `SearchKeys`）扩到这四个页；点输入框
  （`Action::TypeInto`）时也置 `keys_up = true`，所以添加网络点名字格/密码格就
  弹键盘。叫出键盘先滚回顶上（键盘按页面坐标画）。
- `app/input.rs`：新增 `drop_keys()`。手指在带键盘的页上下划过 `slop`，先收键盘，
  这一下接着滚（`Drag::Scroll` / 终端的历史滚动）；收不起来（改名、密码页）就
  照旧不动。这就是「划动屏幕键盘要收回去」。
- `term.rs` 的 `layout(t, f, top, keys)` 多一个参数：键盘收起时终端卡片铺到
  终端自己的键行上方；`term_size` 仍按键盘摆着算，pty 行列数不因收放而变。
- `pages.rs`：终端页点整块屏幕叫键盘；网络下载点网址框叫键盘；添加网络点任一个
  格叫键盘；键盘上的「回车 / 连接 / 开始下载」保持原功能（原来搜索页那一套没动）。

**真机点验**（1200×2608）：终端进来无键盘、整屏输出，点屏幕弹、划一把收；网络
下载进来无键盘、二维码铺大，点网址框弹（右下角是「开始下载」），划一把收；添加
网络进来无键盘，点名字框弹（右下角是「连接」），划一把收且仍停在本页。

## 二、排序页的分组标题加了底条

**用户报**：「首页排序」页里分组标题（`刷机备份 · 3`、`文件模块 · 4` …）字底下
没有底，右边四枚圆钮裸在壁纸上。

**改法**：`widgets::section_bar()` —— 标题行铺一条圆角底（`over(黑 56, pal.card)`，
比卡片色再暗一档，亮壁纸与淡卡片主题下都看得见），只在排序页的三处标题用；
其余页的 `section` 仍是纯字。

## 三、首页大卡片的底调实

`DUSK_HERO.card` 的 alpha `150 → 232`：150（≈59%）在默认那张亮云壁纸上几乎看
不出卡边界，副标题的灰字也跟着糊。

## 四、版本与产物

- `Cargo.toml` `8.0.0`、产物名 `skyward-V8-XiaoMi17ProMax`（三处 + `Cargo.lock`）。
- 本机品牌 `630b2e4e…`，双槽已刷并逐项点验。

# V7 · 搜索页的键盘不再一直摆着（2026-11-30 · 20:xx）

## 一、文件搜索页：键盘一直占着下半屏，文件滚不动

**症状**：文件管理右上角那枚放大镜进的是「搜索文件」页。进来键盘就摆着，占掉
下半屏，列表只剩六行；手指往上滑页面纹丝不动 —— 里面的 `lib/`、`proc/` 这些
目录再多也翻不到（用户 2026-11-30 截图报的）。

**原因**：这一页从 2026-11-21 起把键盘当常驻：`pages::search` 每帧都调
`keyboard_hits`；`app/draw.rs` 的 `keys_up()` 又把 `Screen::Search` 写死成
「带键盘的页」，`Frame::no_scroll` 一置上，`input.rs` 就把竖直拖动当
`Drag::Held`（键盘上的候选条要左右翻，2026-11-24 定的）。另外这一页的
画布固定一屏（`page(cx)`），就算能滚也没有内容可滚。

**改法**：

- `state.rs` 新增 `search_keys: bool` —— 键盘摆着没有。默认 `true`（首页搜索条
  飘上来就是来打字的），`SearchFiles` / `SearchApps` / `SearchModules` 进来时置
  `false`：从列表页进搜索是来挑东西的，先给整页列表。
- `pages::search`：`search_keys` 为假时不画键盘、不给键盘命中；搜索框整块挂一枚
  `Action::SearchKeys(true)`，点一下就把键盘叫出来；画布改成
  `long_page_rows(cx, rows.len())` + `fit()`，一屏装不下就按行数要高度，滚到底
  就是最后一行（与无线网络页同一条路）。
- `app/act.rs`：新动作 `Action::SearchKeys(bool)`（置位 + `refresh`）；叫出键盘时
  先把页面滚回顶上（键盘画在页面坐标里，滚着摆会错位）。键盘上的「搜索」键
  （`Cap::Enter`）在搜索页改成**收起键盘**，不再替人打开第一条 —— 列表本来就
  边打边筛。
- `app/draw.rs`：`keys_up(screen, search_keys)`，只有键盘真摆着时这一页才
  `no_scroll`；收起来就是普通长列表，滚得动。
- `app/input.rs`：顶上那一条死区（`y < bar_bottom`）只对**自己画大标题**的页
  生效。搜索页的搜索框正好压在状态栏底下，原来整块点不到 —— 键盘既然要靠点框
  叫出来，这一块必须接。

**真机点验**（1200×2608）：文件管理 → 放大镜 → 键盘不在，一屏看到 13 行；
上滑滚到 `factoryreset_tmp`；点搜索框 → 回到顶、键盘上来；打 `o` → 列表实时
筛成含 o 的条目；按键盘上「搜索」→ 键盘收起、还停在这一页、查询保留；再上滑
照样滚；点 `config` 行 → 进 `/config`，行与条目的对应没错。

## 二、版本与产物

- `Cargo.toml` `7.0.0`、`scripts/local_build.py --product`、CI 的 `NAME` 与各文档
  都是 `skyward-V7-XiaoMi17ProMax`。
- 本机：品牌 `4cab8a30…`，双槽已刷并点验；CI 的两份见 Release `V7`。

# V6 · 排序页的铅笔与分组折不起来（2026-11-30 · 19:xx）

## 一、排序页每一行右边的铅笔背后叠着一个「＞」

**症状**：`首页分组`（排序页）每一行右边是一枚铅笔圆钮，圆钮底下能看见一圈更暗的
「＞」—— 就是首页栏目头「折角里套着一个右箭头」的同一类叠影，2026-11-29 修栏目头
时漏了排序页这三处。

**原因**：`Row::new` 默认 `trail: Trail::Arrow`，排序页的行没改这个默认值，
于是 `draw_row` 先在行尾画了一枚 `arrow_button`；`pencil_buttons` 随后在同一
圆心、同一 30dp 直径上画铅笔圆钮，圆底是半透明的 `pal.search`（α≈230），
箭头就透出来一层（实测圆内灰阶 40 的底上叠出 54 的一条「＞」）。

**改法**：`widgets::Trail` 新增 `Button` 变体 —— 占着箭头的位子不画东西；
`layout()` 里与 `Arrow` 同宽（文字不会顶到圆钮上），`draw_row()` 里与 `None`
一样什么都不画。`pages.rs` 里排序页的三处行（顶置、各分组、其他）改成
`.trail(Trail::Button)`。

**真机点验**：`首页分组` 页裁圆钮放大，铅笔周围干净，没有第二层「＞」；
行文字与圆钮的间距和原来一致（Trail::Button 与 Arrow 同宽）。

## 二、刚刷完时点栏目头没反应，折叠的分组展不开

**症状**：新刷的机器（`/metadata/skyward/settings.json` 还没有，或里面没有分栏）
首页画的是出厂四栏，可是点「文件模块」这类折叠着的栏目头，折不起来也展不开 ——
里面的「文件管理」「模块管理」自然进不去；换到 `首页分组` 页点栏目头也进不去
那一栏的二级页。

**原因**：首页在没有存过布局时用 `factory(l)` 只画在显示层（`home()` 的 `fresh`
分支），`state.home_sections` 还是空的。`HomeFoldSection` / `HomeOpenSection`
没有先 `materialize_home()`，`get_mut(i)` 拿到 `None`、`i < len` 也不成立，
于是整下动作被静默丢掉；而 `HomePick`、`HomePlace`、`HomeShiftSection` 等
早就先落地了，所以只有「折/进」这两条路是死的。

**改法**：`app/act.rs` 的 `HomeFoldSection` 与 `HomeOpenSection` 开头各加一次
`self.materialize_home()`（与旁边几条一致），注释写清是给「只在显示层」的
首次使用兜底。

**真机点验**：删掉 `settings.json` 重启 → 首页「文件模块 · 5」是折着的；
点一下展开，五项都在，点「修复 SELinux 上下文」进得去；`首页分组` 页头部
四个圆钮也都在。

## 三、版本与产物

- `Cargo.toml` `6.0.0`、`scripts/local_build.py --product` 与 CI 的 `NAME`
  都是 `skyward-V6-XiaoMi17ProMax`。
- 本机：品牌 `9b0361dd…`、官方 `09124136…`，双槽已刷，recovery md5 与本地一致。

# V5 · 把上游 v0.5.17 → v0.5.22 搬进来（2026-11-30 · 17:xx）

上游这六个版本（v0.5.20、v0.5.21 的 release 已删，改动在 v0.5.22 里）改的东西
逐条对过，能落在我们这棵树上的都落了；两处按我们的实现改写（见每条的「我们」）。

## 一、DNS 兜底（上游 v0.5.17）

**症状**：手动 IP 模式下没填 DNS 时退化成网关；旁路由、企业网、软路由不转发
DNS，于是更新页、下载、联网检查全报错，看着像「没网」。

**改法**：`skyward-net/src/dns.rs` 新增 `FALLBACK`（223.5.5.5 / 119.29.29.29 /
1.1.1.1）与 `ask_in_turn_with_fallback()`：系统给了服务器就先按顺序问它们，
一个都不答再逐个问兜底；`lookup()` 走这条。系统已经给过的服务器不会重复问。

**测试**：`the_servers_the_network_gave_are_asked_before_the_fallback`、
`a_network_whose_server_says_nothing_falls_back_to_a_public_one`。

## 二、「关于本机」的卡片跟「前景」（上游 v0.5.18）

带壁纸时页面卡片、搜索框、滑动确认条都按「前景」乘过透明度，只有 About 页用的
`hero.card` 漏了 —— 颜色跟着前景变、透明度钉在 255，滑杆拉到底卡片还是实的。

**改法**：`app/mod.rs` 的壁纸分支里，`pal.card` 之后补 `hero.card`：
`a = 原 alpha × fg`，深色主题里那份半透白（36/255）在前景 1.0 时回到 36，
不会被顶成纯白。

## 三、已是最新版本也能重新下载（上游 v0.5.18）

原来最新版把「下载并更新」整行跳过。下载、校验 SHA-256、写 recovery 分区这
一整套和「有新版本」时一样，只是页面上没给入口 —— 装坏了、换了槽位、想覆盖
一遍都没法做。

**改法**：`pages.rs` 的版本更新页只在 `newest.build.is_none()`（发布里没有本机
的包）时才收手；否则按 `newest.newer` 给「下载并更新」或「重新下载并更新」。
`app/skyward.rs` 的测试从「最新版点不到」改成「最新版点得到，下的是同一个包」。

## 四、二维码静区与排版（上游 v0.5.19）

三件事：白底板没盖住静区（深色主题下码框贴黑边）、边长跟着剩余空间伸缩导致
模块落在半像素上（拍照边缘发灰）、说明文字折行后压到拼音条。

**改法**（`pages.rs` 的 `fetch`）：

- `pad = max(12dp, 静区)`，白底板 = 码 + 两圈 pad，模块从 `pad + 静区` 起画；
  静区从 2 个模块改成 3 个。
- 先按 `widgets::wrap` 量出两条说明要几行，把码缩到「放得下」为止
  （最小 120dp），说明就不会被键盘顶掉。
- **我们**：这块高度仍按「码 + 36dp」固定占位，门户晚一步出现时下面的字不跳
  （2026-11-23 录屏报的那个）；上游是让码跟着剩余空间长，门户一起来会推一次。

## 五、上游 PR #100 的两处防御（上游 v0.5.19）

- `skyward-sys/src/ueventd.rs`：账户表补 `inet`（3003）——某些机型的 weaver /
  安全元件 socket 规则写 `group inet`，缺这条服务起不来。
- `skyward/src/secure.rs`：写 VINTF 描述前先 `create_dir_all` 那个目录并开 0755
  ——老底包可能没有 `/system/etc/vintf`，`fs::write` 直接 ENOENT。

## 六、`charge_full` 是负数时不拦刷机（上游 v0.5.21）

真机上 `charge_full` 读出 `-1937387632`（没初始化完的 u32 被当有符号数），按
`u64` 解析失败 → 整条 `Battery` 读不出来 → 装东西前的电量检查失败，刷官改包
停在 `charge_full: "-1937387632": invalid digit found in string`。

**改法**：`skyward-info/src/lib.rs` 新增 `parse_positive()`（负数当「还没有值」）
与 `parse_lenient()`（读不出来就当没有）。`capacity` 与 `status` 仍严格读；
`temp` / `cycle_count` / `voltage_now` / `current_now` / `quick_charge_type` 走宽容；
`charge_full` 与 `charge_full_design` 走 `parse_positive`。

**测试**：`a_negative_charge_full_does_not_stop_the_battery_from_being_read`。

## 七、`/vendor` 卸不掉（上游 v0.5.20 → v0.5.22）

上游的路径是「`pin()` 只认配置里的服务 → 按文件名再找进程 → 还找不到就 EBUSY
降级惰性卸载 → 加诊断日志」。

**我们**的 `services::pin()` 从 2026-11-20 起就扫整个 `/proc`（每个进程的 maps
与打开的 fd），不依赖配置里的名单，所以上游前三处（`Service::at`、
`ourselves()`、按名字找进程）在我们这儿没有对应的问题，不搬。搬的是与实现无关
的两点：

- `services.rs`：锁文件不再要求是 regular file（`(deleted)` 这类名字同样让分区
  卸不掉），只要求 stat 得到、不是目录。
- `skyward-vab/src/partitions.rs`：`unmap()` 遇 EBUSY 也降级惰性卸载
  （`umount_detach_over`）。装东西那条路（`release_partitions`）本来就有这个兜底，
  这次补的是「整片卸掉」那条路（退出前清理、单分区卸载）。

## 八、壁纸缩略图不重解（上游 v0.5.19）

换壁纸文件夹时每敲一个字母发一次列目录，同一批图重解一遍就是白烧几百毫秒，
而 `/sdcard` 是 FUSE。

**改法**：`skyward/src/ui.rs` 的 `Effect::ListWallpapers` 记住上次列出的列表，
一样就跳过缩略图（`listed_wallpapers`）。

**我们**的列目录本来就不建目录（上游那半个 bug 我们没有：我们的 `read_dir`
失败只报「读不到」，从不 `create_dir_all`），所以只搬去重这一半。

## 产物

- 本机：`skyward-V5-XiaoMi17ProMax.img`，sha256 `661ebc9ebdeab1980ba3b4aa6aa9400d690d187d9eab95b497a553e8cbcf0ce1`，
  内层 `system/bin/recovery` md5 `0d31dffc917aeaf2497fc73763035b72`（双槽已刷，真机点验过）。
- CI：品牌 `bd0482b5f36735630eaec4b9922dec3ff036e68d676aec01e0dd28a031113ee2`，
  官方 `45ca7f853529e1a679f80017bd4bdfc0127ceb8b60ce8fd9fa2f197449abdd4d`。

## 没搬的

- 上游 `zip -6` 重打与 `工作/mkzip.sh`：我们发裸 `.img`，不走 zip。
- 上游 `Service::at()` / `ourselves()` / `pin()` 按名字找进程：我们的 `pin()`
  扫全 `/proc`，已覆盖（见第七节）。
- 上游 preview 的三张二维码样张（`crates/skyward-preview`）：那是他们出图用的
  页面清单，我们这棵树没有对应的样张表。

# V4 · 版本更新页问的是本仓库（2026-11-29 · 22:3x）

**症状**（真机截图，`Screenshot_2026-11-29-22-27-42-540_Skyward.png`）：版本更新页
「本机 · 当前版本 `3.0.0`」，下面「在线更新」写「已是最新版本 / 最新发布的版本为
`0.5.17`」，再下面「本次更新」列的却是上游 `v0.5.17` 的更新日志（网络修好、DNS、
zip 改 -6 重打、补丁是全量补丁）。

**根因**：这一页问的是上游，不是本仓库。

- `skyward-net/src/github.rs` 的 `LATEST` 指向
  `api.github.com/repos/mariusarva/skyward-pudding/releases/latest`，拿到的是
  `v0.5.17`；本机是 `3.0.0`，semver 一比 `3.0.0 > 0.5.17`，于是判成「已是最新版本」，
  可「最新发布的版本」那行还是把上游的 `0.5.17` 摆在本机版本号下面。
- `newest()` 只认 `v<semver>` 的 tag，本仓库的 tag 是 `V1`/`V2`/`V3`（`V3` 记作
  `3.0.0`），真问到自己仓库会直接报「不是 v 加一个版本」。
- 资产只找 `skyward-<tag>-<codename>-….zip`（上游格式）；本仓库发的是裸
  `skyward-V3-XiaoMi17ProMax.img`，一个也匹配不上。
- 「本次更新」用的是那次 release 的说明正文，不看它是不是本版，于是别的版本的
  更新日志挂在了本机版本号下面。

**改法**：

- `LATEST` 换成 `api.github.com/repos/Ff428/skyward-XiaoMi17ProMax-recovery/releases/latest`。
- 新增 `version_of()`：`v0.5.17`、`V4`、`4.0.0` 三种写法都认，`V4` 记作 `4.0.0`
  （与 `Cargo.toml` 的 `4.0.0` 对齐）。
- 新增 `pick()`：先找上游那种 zip（`skyward-<tag>-<codename>-….zip`），没有就取本仓库
  的裸镜像 `skyward-<tag>-….img`，`-official.img` 跳过（同树，只差品牌字）；镜像是哪台
  机的，写之前由 `upgrade::check()` 按镜像里的 device 配置核一遍。
- `skyward-install/src/upgrade.rs`：`unzip()` 改名 `image_at()`，按文件头 `PK\x03\x04`
  判是不是 zip，不是就整份当裸镜像读 —— 本仓库的 release 就是裸 `img`。
- `pages.rs`：「本次更新」只在「待更新的那一版」或「就是本机这一版」时登它的说明，
  别的版本一律不登；`same_release()` 比版本时把 `V4`/`v4`/`4.0.0` 归一。
- 「已是最新版本」那行的副标题分两种：发布的就是本机这版 → 「最新发布的版本为
  `4.0.0`」；本机比所有已发布的都新（自己编的、还没发）→「本机 `5.0.0` 比已发布的
  `4.0.0` 新」。
- CI（`.github/workflows/build.yml`）：release 说明开头先 `cat docs/whats-new.md`，
  这几条项目符号就是版本更新页的「本次更新」；`NAME` 改成
  `skyward-V4-XiaoMi17ProMax`。

**验证**：释出 `V4` 后真机打开版本更新页 —— 本机 `4.0.0`、在线更新「已是最新版本 /
最新发布的版本为 `4.0.0`」、本次更新登的是 V4 这四条，不再出现 `0.5.17`。

**文档收尾**（同一天补）：`README.md` / `docs/使用.md` / `docs/BUILD.md` / `AGENTS.md`
里的产物名、tag 规则（`V*`，不是只有 `v*`）、首页术语（「分类」→「分组」）、
「不要用检查更新」这条过期警告，全部改到 V4 的说法；`docs/whats-new.md` 是每版要点的入口。

# V3 · 壁纸读取修好了（2026-11-29 · 22:2x）

**症状**：主题颜色 → 壁纸 → 挑一张图，页面说「读不到 …」，内核日志
`the wallpaper folder /storage/emulated/0/Skyward: 0 pictures (读不到 …: No such file or directory)`。

**根因**：壁纸文件夹的默认值是写死的常量 `/storage/emulated/0/Skyward`。那是
Android 起来之后由 sdcardfs / FUSE 建出来的视图，**recovery 里根本没有**
（`/storage` 是空目录，没有 `emulated` 这一层）；recovery 只把 userdata 直接挂在
`/sdcard`（这台机上是 `/dev/block/dm-9`）。真机上图确实在 `/sdcard/Skyward`，
按老常量去 `read_dir` 只能拿 ENOENT，所以一张也列不出来。

**改法**：

- `state.rs`：`WALLPAPER_DIR` 换成 `WALLPAPER_DIRS`（`/sdcard/Skyward` →
  `/storage/emulated/0/Skyward` → `/data/media/0/Skyward`）加
  `default_wallpaper_dir()`，取第一个 `is_dir()` 为真的；一个都没挂上就按
  `/sdcard/Skyward` 算（挂载点本身，挂上来就有）。
- `settings.rs`：存下来的若是这几个默认写法之一、而这一台上那个位置不存在，
  加载时换回真能读的那个；主人自己敲的别的路径不动。

**验证**：真机 `/sdcard/Skyward` 里 4 张 jpg/jpeg/png（另有一张 webp 不在
白名单里），改后页面列出缩略图并能点选。

# V2 · 底包回到主人点名的那版，v0.5.16 重新移植（2026-11-29 · 22:xx）

**底包换了**：V1 是从 0.8.24（`2130b2d`）那棵树上打出来的；这一版回到主人给的
`sha256 2abb99e8a21cde5fb17bfe423641f650da6d063dfa10d6c132d80d6141efb449`
—— 就是 2026-11-29 05:58 出的那版 0.5.15 主题层，源码是提交 `f9e83b0`
（分区页真正透壁纸 / 控制中心圆角按覆盖率写回，`2026-11-29 05:54:52`，05:58 打包）。
在这一版上把上游 v0.5.16 那六项重新移植一遍，改法与 V1 逐条相同（见下一节）。

- 版本：Cargo `2.0.0`，git tag `V2`，产物 `skyward-V2-XiaoMi17ProMax.img`；
  CI 的 `NAME` 与 `scripts/local_build.py --product` 一起改。
- 六项移植：分组术语 / 所有「＞」加 30dp 圆底 / `chip()` 换 `pal.search` /
  滑动确认条跟前景 / 去掉壁纸连解锁页副本一起删 / 壁纸文件夹页边打边列 +
  「确认并读取」，另修 `typing()` 缺 `Screen::WallpaperFolder` 的 panic。
- 这一版的底包里带的主题层：壁纸文件夹（`/sdcard/Skyward`，方形缩略图 + 打勾）、
  前景薄纱滑杆、磁贴底色、四套配色（LIGHT / DARK / GLASS / DUSK）、
  主题颜色页重排（壁纸在最上、可折叠、五根滑杆一张卡）、系统应用详情 + 已停用页，
  以及切页闪黑 / 重影、顶栏黑带、分区页透壁纸、控制中心圆角蓝边这几处修。

# V1 · 版本号改 V 系列，同步上游 v0.5.16（2026-11-29 · 16:xx）

**从这一版起不再用 `0.8.x`**：对外只认 `V1`、`V2`、`V3` 这样迭代，镜像文件名
跟着走（`skyward-V1-XiaoMi17ProMax.img`）。Cargo 的 semver 把 `V1` 记作
`1.0.0`，git tag 直接是 `V1`；V2 时两边一起改成 `2.0.0` / `V2`。

**同步上游 `mariusarva/skyward-pudding` v0.5.16**（`84ecafe5d1`，相对 v0.5.15
15 个文件、309 增 83 删）：

- **术语「分类」→「分组」**：排序页、分组二级页、首页栏名全部改口，中/繁/英
  三语同步（新建分组 / 分组展开 / 上移此分组 / 下移此分组 / 删除此分组 /
  给此分组改名 / 首页分组 / 此分组还是空的 / New group / Groups open /
  Home groups / Remove this group…）。
- **所有「＞」加 30dp 圆底**：新增 `widgets::arrow_button` / `arrow_d`，与分组头
  的 `fold_button` 同径同心（30dp、同 `search` 底、同 `subtitle` 墨）。行尾
  `Trail::Arrow` / `Trail::Value`、头像行、设备卡、`facts` 的 link 行、系统应用
  卡的 `Opens` 六个绘制点全换；布局让位从「一笔折角」改成「一个圆」，长标题
  按圆钮让位截断（头像行的标题以前 `None` 不截断）。
- **返回键 / 右上圆钮的圆底换料**：`chip()` 的底从写死 `(248,248,248)` /
  `(38,38,38)` 改成 `pal.search`，rim 改白色 alpha（深 26 / 浅 140）；深色主题下
  原来圆底和底色几乎同色、看不出有圆。`draw.rs` 的 chip 缓存键加上
  `pal.search` 的 alpha，前景变薄时重画。
- **滑动确认条跟「前景」**：`recolour()` 里 `pal.badge` / `pal.danger_soft` 的
  alpha 各乘 `fg`；以前前景调薄了它俩还是实的。
- **去掉壁纸连解锁页副本一起删**：新 `Effect::ClearWallpaper`，平台层
  `forget_unlock_wallpaper()` 删 `/mnt/vendor/persist/skyward/wallpaper.jpg`、
  `/persist/skyward/wallpaper.jpg`、`/cache/skyward/wallpaper.jpg` 三处。
- **壁纸文件夹页**：路径边打边列（`App::wallpaper_dir_typed`，绝对路径且 `/`
  ≥ 2 层才列）；从这一页返回时草稿路径落定并重列（`nav.rs`）；新增实心
  「确认并读取」键，位置退到键盘与 42dp 拼音条之上；两页补选取说明。

**顺手修掉的一个真 bug**：`App::typing()` 里没有 `Screen::WallpaperFolder` 这一支，
壁纸路径页点输入框再按一个键就 panic 到 `has no text field`；`Cap::Enter` 也没有
这一页，键盘上的「完成」会落到 `unreachable!`。两处都补上了。

**验证**：本机 `skyward-V1-XiaoMi17ProMax.img`
（`f4683e7948355ac868b6f4597aba344e89c1f04a2876ada68fbc67638bd756b7`）
与官方版 `…-official.img`
（`e0e3f2085d9e35352a9d8f78288e449d5a155ed08c96a9988be06557bd3d007c`），
两槽都刷，真机逐页点过。

# 0.8.24 · 从 0.8.22 重开（2026-11-29 · 06:05）

这一版把仓库搬空后重推：历史、tag、Release、Assets 全部删掉，源码从 0.8.22
（`f2748cc`）一路做到今晚的最终状态，第一次提交就是完整的一棵新树。

**这一版里有什么**（0.8.22 之上）：

- 上游 `mariusarva/skyward-pudding` v0.5.15 的主题层全套：壁纸文件夹
  （`/sdcard/Skyward`，方形缩略图 + 打勾）、「前景」薄纱滑杆、「磁贴底色」、
  主题颜色页重排（壁纸最上、可折叠、五根滑杆一张卡）、四套配色（亮 / 暗 /
  柔光 / 暗光）、应用详情与已停用页。
- 切页重影三条根因（`bed` 写死黑、`dim` 压暗壁纸、滑走页 `left` 全透明）、
  上滑时顶部黑/灰带、文件页两条实色条。
- 分区管理真正透壁纸：`Canvas::fill_rect` 的半透明分支改成 src-over 并保留
  alpha（以前一律写 255，卡片成了 `pal.bg` 的实色块）。
- 控制中心：设备状态卡到底部、震动滑杆补图标、胶囊按值填充、磁贴编辑态不重叠、
  面板圆角按覆盖率写回（圆角外不再留一圈模糊蓝边）。
- 首页头像按圆裁 + 抗锯齿 + 描边；关于本机卡片半透明 150、文字 255；
  栏名右侧只保留下箭头；充电闪电改红；手动 IP 挪到「记住密码」下面。
- 细节与真机实测数字在下面几节，一节一版。

# 分区页真正透壁纸 / 控制中心圆角去掉蓝边（2026-11-29 · 05:58）

镜像 `2abb99e8a21cde5fb17bfe423641f650da6d063dfa10d6c132d80d6141efb449`，两槽都刷。
基线就是上一版 `4c588ef8…`（同一棵树 `9636c4f`），本轮只加下面两处。

| 现象 | 根因 | 改法 |
|---|---|---|
| 分区管理页还是不透：圆角那一两行透壁纸，往下整列 `(55,58,63)` | 上一轮只修了「画布之外」的补白。画布**里面**的行由 `widgets::card_row` 画，中间那些行走 `Canvas::fill_rect`；它的半透明分支只混 RGB、最后 `d[3] = 255` —— 填在「还没有底色」的行画布上，模糊出来的就是一整块实色（正好是 `mix(卡片色, 页面色, 前景)`） | `fill_rect` 的半透明分支改用 `blend_px`：src-over 按 alpha 合，结果也保留 alpha。透明处得到 `(卡片色, 前景 alpha)`，实心画布上还是原来那条整数快路 |
| 控制中心面板下边两个圆角外面还有一圈蓝 | `glass_round_rect_cheap` 把「模糊过的壁纸」**整块**盖回去，圆角只是把 alpha 乘小 —— 模糊把面板外面的壁纸卷了进来，面板四周就留一圈壁纸色的光（蓝天壁纸下就是蓝边），1.4dp 的描边盖不住 20dp 的模糊带 | 改成按圆角覆盖率把「模糊底 + 薄纱」合到**原像素**上：圆角里面照旧，边上只有抗锯齿的一两个像素，圆角外面一个像素都不碰。描边圆角半径同时改成与面板同心（30dp − 0.6px） |

真机实测（用同一张壁纸 `/sdcard/Skyward/20260926-131334-82297f.jpg`，前景 0.247）：

- 分区管理：行内 `(18,42,63)`、行外（页边）`(0,31,57)` —— 卡片透出壁纸；
  下半屏不再有整块矩形，`y=1100…2500` 一路跟着壁纸的云和暗角走。
- 控制中心（面板深色 `(20,20,26)`，底边 y≈1688）：左下角 x=0..10 是页面色
  `(60,59,66)`、x=16 是抗锯齿 `(41,40,46)`、里面 `(20,20,26)`；右下角同一组
  `(94,90,85) → (74,69,72) → (20,20,26)`。外面没有亮环。

验证时临时把一张壁纸和一份改过的 `settings.json` 放进 `/metadata/skyward/`（数据分区
没解密也能读），量完已恢复：`settings.json` 回到 `theme: 1 / dark: true /
wallpaper_dir: /sdcard/Skyward`，`test.jpg` 删除。

# 透明与毛边（2026-11-29 · 05:40）

镜像 `4c588ef8a6a84bc9cce96060424355ade1eb0b716a4444c2956630370b114bb7`，两槽都刷。

| 现象 | 根因 | 改法 |
|---|---|---|
| 分区管理页第一行透壁纸，往下全成实色 `(55,58,63)` | `paint_page` 的三处补白用 `frame.bg`，它的 rgb 是「壁纸 + 薄纱」的平均色，alpha 一旦不是 0 就补成一整块实色 | 有壁纸时一律用 `frame.bg.with_alpha(0)` 补（`fill_rect` 遇 alpha 0 直接跳过） |
| 关于本机卡片之前整块不透明 | 上一轮压成 alpha 255 | 卡片 150（透得出壁纸又看得见），文字仍 255；实测卡内 `(57,68,100)` / 卡外 `(36,56,113)` |
| 首页头像有毛边 | 方形头像图直接 `lay`，四角与圆边对不齐 | 先按圆裁一遍（圆外 alpha 0、圆边按覆盖率抗锯齿）再叠，最后描一道淡边 |
| 控制中心面板下边两个圆角有蓝 | 面板圆角边缘混进了底下的壁纸（蓝天空） | 面板画完再描一圈实色圆角边（`stroke_round_rect(0.6,…, pane.with_alpha(255))`） |

# 六项收尾（2026-11-29 · 05:30）

镜像 `07de51b7582e1abd4c237aab37699b1ce5949972102ea77db7609288e6cf4f16`，两槽都刷。

| # | 现象 | 根因与改法 |
|---|---|---|
| 1 | 震动那一根胶囊里没有图标 | `paint_shade` 的 `match which` 里先写了 `Slider::ThermalLimit \| Slider::Vibration => {}`，把震动一起吞了；改成只 `ThermalLimit`，震动那三根竖条就画出来了 |
| 2 | 两根胶囊左端总挂一枚蓝圆（「蓝色底边」） | 填充宽度原先 `(cap.w * value).max(cap.h)` —— 值再小也留一个圆宽；改成严格 `cap.w * value`，小于半个 dp 就不画 |
| 3 | 文件页/各页上滑，顶部有黑/灰色带 | 上一轮把遮罩底色改成 `frame.bg.with_alpha(255)`，于是它成了一条实色带；现在**带壁纸的页面根本不画遮罩**（`frame.bg.a > 0` 才画），顶栏直接压壁纸 |
| 4 | 首页头像糊在遮罩里 | 遮罩去掉是一半；另一半是头像图压在深色卡上分不出边界。有图时先铺实色圆 + 一道淡描边再叠图；没有图时圆底用 `pal.card` 实色、图标用 `pal.text` |
| 5 | 磁贴编辑态，候选与「设备状态」卡重叠 | 候选区起点从 `row + cap_h + 16` 改成 `row + cap_h + STATE_CARD_GAP + STATE_CARD_H + 16` |
| 6 | 手动 IP 该在「记住密码」下面 | 从网络详情页挪到 WLAN 主页：`switch.bottom` 之后 `+ card_gap` 一行，右侧写「自动获取（DHCP）」或「手动」；`laid` 由 3 改成 4 |

真机截图：`output/shots/cc3_c.png`（两根胶囊，左太阳、右三根竖条）、
`output/shots/fs1_c.png`（文件页上滑后顶栏无横向色带，`<`、文件管理、内部存储/sdcard
与四枚圆钮直接压壁纸）、`output/shots/hm1_c.png`（首页上滑无黑遮罩）。

**未在真机点到位的**：磁贴编辑态的候选区、手动 IP 那一行的实际位置 —— 这台机器上
点按多次落到相邻页/息屏，代码与命中都在，未实测。

# 八项界面改动（2026-11-29 · 05:10）

镜像 `610b86079a0c20da10221a9697f420f7c3c6006c66ecdde198cdf423c6c03a94`，两槽都刷。

| # | 要求 | 落地 |
|---|---|---|
| 1 | 控制中心：设备状态挪到下面，加震动 | `TileGrid::of` 与 `shade_height` 的 `194 → 104`；卡片画在两根滑杆之后（左蓝方块+手机图标、「设备状态」、`A 槽 100% 39.4°C 充电中`）；设备 `/metadata/skyward/tiles` 追加 `vibrate` |
| 2 | 首页设备卡的头像始终清晰 | `widgets::account_card` 的圆底与图标都 `with_alpha(255)` |
| 3 | 关于本机卡片看不清 | 卡片改 `Tone::page` 并整族压成不透明 |
| 4 | 每项右侧圆圈里只保留下箭头 | `Row::new` 默认 `Trail::Arrow`，栏名行显式 `.trail(Trail::None)`，只剩 `fold_button` 的下/上箭头 |
| 5 | 左右换页右侧有重影 | 见上一节三条；本轮另把 `left`（滑走那一页）先铺 backdrop、`put()` 按 alpha 混合 |
| 6 | 文件管理上滑出现两条灰/黑带 | 顶栏遮罩原来拿 `frame.bg`（带壁纸时 alpha 0）当底色等于什么都没画；改成 `frame.bg.with_alpha(255)`，现在上滑直接看到 `<`、内部存储/sdcard 与四枚圆钮 |
| 7 | 无线网络加「手动 IP」 | `Screen::WlanStatic` + `pages::wlan_static`（4 格 + 用这组/自动获取）+ `Action::{OpenWlanStatic, ApplyStatic, UseDhcp}` + `Effect::{WlanStatic, WlanDhcp}`；`ui.rs` 用 `/system/bin/sh -c "ip addr add …"` 配网卡，`prefix_of` 收 `255.255.255.0` 或 `24` |
| 8 | 充电闪电改红 | `widgets::bolt` 的墨色固定 `Rgb(255,69,58)` |

手动 IP 的地址、掩码、网关、DNS 存在 `settings.json` 的 `wlan_static` 里（`StaticV4`）；
勾「使用这组地址」执行 `ip addr flush/add` 并（有网关时）`ip route replace default`；
「自动获取（DHCP）」清地址并把 WLAN 的重连状态清空，让名单第一张重新问一次。

**未在真机上走完的**：手动 IP 页的键盘输入与「应用」那一下（点按导航在这台机器上反复
落到别的页），代码路径编译通过、页面与命中都在，未实测。

# 切页重影与颜色参数（2026-11-29 · 04:45）

真机上「打开/返回时壁纸跳一下、两页的字叠在一起」的根因是三条，一起修完：

1. **两页之间那条缝填了黑** —— `draw.rs` 里 `out.slide(...)` 硬把 `bed` 写成黑
   （`Some([0,0,0,255])`）。v0.5.15 的原文是「有壁纸就 `None`，让 `out` 上铺好的
   壁纸留着」。改成：
   ```rust
   let bed: Option<[u8; 4]> = match self.state.wallpaper_paper {
       Some(_) => None,
       None => Some([0, 0, 0, 255]),
   };
   out.slide_over(front, behind, at, shift, dim, self.corners, bed);
   ```
2. **后面那一页被压暗** —— `slid()` 的 `dim = BEHIND_DIM * (1 - along)` 把壁纸压成
   一层灰再亮回来，看着像反色。有壁纸时取 0：
   ```rust
   let dim = if self.state.wallpaper_paper.is_some() { 0.0 } else { BEHIND_DIM * (1.0 - along) };
   ```
3. **滑走那一页没铺底** —— `nav.rs::leave()` 里 `left` 是 `Canvas::new`（全透明），
   只画了页面内容。页面本身不带底色，于是它的空白处把对面那一页的字透了出来 ——
   这就是「两页的字叠在一起」的重影。补 `self.paint_backdrop(&mut left);`。

顺带两处让页面真正透到壁纸上：

- `files.rs` 的 `page` 从实心黑/白改成 `t.pal.bg`（有壁纸时 alpha 0）；
- `canvas::put()` 改成按 alpha 混合（原来直接 `copy_from_slice`，把「alpha 0 + 页面
  底色的 rgb」写到屏幕上，文件页整屏成了 `(106,111,120)` 一块实色）。

验证（两槽都刷 `sha256 581f777ddb7496069bab003757eae0cff17e8a4cdb9a2c4c6b09da35c24bcaba`）：
把 `OPEN_PERIOD` 临时放到 2.6 s 抓动画中段，`shots/mid1.png` 里左边首页、右边文件页
**并排显示**，没有一帧是两层字叠在同一个位置；之后常量已改回 0.37 / 0.393。

## 强调色与磁贴底色是分开的（实测）

用 `accent=[220,60,60]`（红）、`tile_tint=[40,180,80]`（绿）验过控制中心：

| 磁贴 | 颜色 |
|---|---|
| WLAN（已开）、MTP（已开） | 红 —— 点亮的用 `accent` |
| 重启、录屏、更新、模块、文件系统、日志、首页排序、布局备份、Root、文件 | 绿 —— 关着的用 `tile_tint` |
| 底部亮度/音量长条 | 红 —— 滑杆本来就吃 `accent` |

`set_level` 里三组 RGB 各自写 `state.accent` / `state.background` / `state.tile_tint`，
`accent_of` / `tile_of` 各自读回，没有交叉。设备上原本 `tile_tint=[9,0,0]`（几乎纯黑），
黑圆压在深色面板上自然看不出变化 —— 把它拖亮就有。

## v0.8.22 基线 + skyward-pudding v0.5.15 的主题（2026-11-29）

工作树从 `f2748cc`（0.8.22）切出，只把 0.5.15 的**主题与壁纸**部分搬上来，逐文件编译：

| 文件 | 内容 |
|---|---|
| `wallpaper.rs`（新） | `Wallpaper::read/read_zoomed/read_placed/placed/dimmed/average/dimmed_veiled/shade_of` |
| `color.rs` / `glow.rs` | `ink_on`、`GLASS`、`DUSK`（与补丁基座哈希一致，精确命中） |
| `theme.rs` | `veil`、`glass()/dusk()/id()`、GLASS/DUSK 与两套 Hero |
| `canvas.rs` | `paint_wallpaper`、`paint_picture_in`、`slide_over(bed)`、`darken` 保 alpha、`fill_rect` 透明不写、`glass_round_rect_cheap` |
| `app/mod.rs` | `theme()` 四套 + 主色/底色/壁纸薄纱、`recolour()`、14 个新 `Slider` |
| `app/prefs.rs` | `set_level`、`accent_of/background_of/tile_of`、`wallpaper_read/thumb_ready/wallpaper_files` |
| `pages.rs` | `accent()`（壁纸块最上、四组可折叠、五根滑杆一张卡）、`wallpaper_browse()`、`wallpaper_folder()`、设置页「主题颜色」入口 |
| `widgets.rs` | 主题选择器四格 + 右上角带勾圆标 |
| `app/draw.rs` | `paint_backdrop()`、页面画布与屏幕画布每帧都铺、控制中心按主题取色、磁贴底色与点亮色分开 |
| `skyward/src/ui.rs` | `Effect::ListWallpapers` / `Effect::ReadWallpaper` / 开机每 2 s 补读 |

修掉的四处坑：

1. `set_level` 被补丁塞进 `if which == Slider::ThermalLimit {}` → 四套主题与三组 RGB、前景/压暗/
   缩放/上下左右**全都不响应**；
2. 挑图时路径拼了两遍（`/sdcard/Skyward//sdcard/Skyward/x.jpg`）→ 选壁纸报错；
3. 只把壁纸铺进页面画布、没铺屏幕画布 → 一选壁纸滑动就**重影**；
4. 缩放/平移在已缩放的图上再 `placed()` → 算出空块，整屏变成 `(20,23,31)`；改为从
   `state.wallpaper_original` 重采。

**刷机注意**：`adb reboot recovery` 这台是从 `recovery_b` 启动的，只刷 `recovery_a` 会看不到任何
变化。两槽都刷才算刷上。

# 版本记录

镜像名固定：`skyward-OS4.0.8.0-XiaoMi17ProMax.img`（品牌版，首页与关于页写「卑鄙坑Baby」）
与 `skyward-OS4.0.8.0-XiaoMi17ProMax-official.img`（官方版，写 Skyward），两版只差品牌字，
其余字节一致。文件名里的 `4.0.8.0` 是交付代号，底座是官方 `OS4.0.6.0.XPBCNXM`。

出包见 [BUILD.md](BUILD.md)，用法见 [使用.md](使用.md)，环境与坑见 [../AGENTS.md](../AGENTS.md)。
CI 发布的 `<tag>-release-notes.md` 就是这份文件。

---

# 0.8.22 · 出厂布局按截图那套；「首页分类展开」默认关

## 一、出厂布局换了

按用户给的截图，`factory()` 从「顶置 1 条 + 四栏」改成：

| 位置 | 条数 | 内容 |
|---|---|---|
| 顶置 | 4 | 无线网络、文件管理、模块管理、安装刷机 |
| 刷机备份 | 3 | 文件传输、创建备份、恢复备份 |
| 文件模块 | 5 | 重命名分区、文件服务、U 盘、文件系统、下载 |
| 系统设置 | 11 | 系统管理、Root 管理、应用数据、终端、录屏、充电、挂载、分区管理、任务、校验启动、解密数据 |
| 其他 | 8 | 设置、首页排序、日志、清除数据、系统更新、Skyward 更新、重启、关机 |

四张卡出厂都折着；三十一条一条不落。`upgrade()` 现在认两种「没人动过」的旧形状
（0.8.1 之前的一栏、0.8.21 的四栏），都换成这一套；用户自己分过组、改过名的照旧不动。

## 二、「恢复默认顺序」恢复的就是这套出厂

以前这一项是「清空顶置、其余全塞进『其他』」：点完变成「四栏 + 其他 6 条」，
跟出厂不是一回事（0.8.21 上按一次就能看出来）。现在直接取 `factory()`：

- 顶置回到四条（无线网络 / 文件管理 / 模块管理 / 安装刷机）；
- 三栏回到 3 / 5 / 11；
- 「其他」回到 8 条，折起来；
- 顺手清掉改过的首页标题与条目名字。

`upgrade()` 也认「恢复默认顺序按出来的那种形状」（`home_top` 空、`wlan` 落在
「其他」里），刷上来第一次启动就会换成新出厂，不用再点一次。

## 三、「首页分类展开」默认关

- `Settings.home_open` 去掉 `#[serde(default = "yes")]`，缺项就是 `false`；
- `State::home_keep_open` 的初值从 `true` 改成 `false`；
- 老 `settings.json` 里没写这一项的，升级后同样按「关」算 —— 每次启动全折起。

开关位置与语义没动：排序页底部，「新建分类」下面那一行，开 = 记住每栏上次的
展开/收起，关 = 每次起来全折起。

# 0.8.21 · 「首页分类展开」只留一处：排序页「新建分类」下面

上一版把它做成了首页条目（能拖进任何一栏），设置里也留了一份。现在按用户要的收成
一处：**首页排序页底部的操作列表里，紧跟在「新建分类」后面**，行尾是开关，点一下换档。

- 删掉 `Entry::HomeOpen`（首页条目、`default_rest` 里那一条、排序页里的可拖动条目）；
- 删掉设置·通用里那一行；
- 语义不变：开 = 记住每栏上次的展开/收起，关 = 每次起来全折起。

老 `settings.json` 里的 `"home_open"` 条目会被 `Entry::from_id` 过滤掉（未知 id
直接丢），不用手工清。

# 0.8.20 · 「首页分类展开」= 记住上次展开的那几栏，而且它自己也是一条

上一版理解错了：那个开关不是「一下全摊开」，是**记不记得**。现在：

- **开**（默认）：按每栏上次的折叠状态来，重进 recovery 就是那个样子。
- **关**：不用记，每次起来全折起。

`Settings.home_open`（老文件里没有这一项时按「开」算），进页面时若为关就把所有
`collapsed` 置真。

同时这条也做成了**首页上的一条普通条目**（`Entry::HomeOpen`，id `home_open`）：
排序页里能拖、能放进任何一栏，行尾直接显示开关；老设置里没有它，`normalize` 会
把它补进「其他」。

真机验证（改 settings.json 再重启，避免手点误差）：

| 文件里 | 重启后 |
|---|---|
| `home_open=true`，只第 3 栏 collapsed=false | 第 3 栏摊开，另两栏折着 |
| `home_open=false`，全部 collapsed=false | 三栏全折起 |

# 0.8.19 · 首页分类展开开关、拖动不再被每秒轮询拖住

## 一、首页分类展开（设置 · 通用）

新开关「首页分类展开」：开着 = 每栏都摊开，关掉 = 每栏都折起。单独点某一栏的栏头
只改那一栏，而且**改了就记住**（`Settings.home_sections[].collapsed`），重进 recovery
还是那个样子。真机验证：开关打开 → 四栏全摊开 → 重启 → 还是摊开。

## 二、拖动时不再跑每秒轮询

真机上量过：拖动时一轮循环 10-21 ms，而「画一帧」不到 1 ms —— 时间全花在每轮都要
跑的那一串：读电池、看 USB、各个后台任务的进度、设置落盘。这些一秒一次就够，
拖动时统统跳过（`App::dragging()`），只收输入 + 画那一帧。

**踩到的坑**：一开始写成「拖动时这一轮直接 return」，结果 `take_in`（读触摸事件）
被一起跳过了 —— 手指还在动、事件没人读，拖动直接僵死。现在只跳过轮询那一段，
`take_in` 照跑。修完再量：拖动全程没有一帧超过 8 ms。

拖动节流 28 ms → 16 ms（和屏幕帧对齐）。

## 三、落点按每一行的真实位置算

之前落点用「第一行的顶 + 行号 × 行高」硬算，可栏与栏之间还有**栏头**，每过一栏就
偏一格 —— 于是「拖到『充电设置』上面，结果跑到它下面」。现在拎起来那一刻把整页每一
行真实的顶记下来（`App.drag_edges`），手指落在哪一行就顶掉那一格；最后一行过了中线
就是整页最底下。条与条之间不再差一格。

## 四、分区表：导出行跟着选中的那条

「导出「…」到内部存储」从页顶搬到**选中那条的下面**（也走虚拟列表，序号后移一位），
选完顺手往下滚一行，让它落在屏幕里，不用再滑回顶部。

## 真机验证

- 拖「创建备份」到「充电设置」上松手：`top=[… Backup, Charge …]`，创建备份在**上面**。
- 顶置里把「应用管理」拖到第一条：`top=[DataApps, …]`，跟手且一次到位。
- 分区页勾最后一条：导出行就在它下面，且整行可见。
- 五条相关测试在手机上跑过（`dragging_onto_a_row_takes_its_place_not_the_one_below`、
  `the_home_open_switch_opens_and_folds_every_section`、
  `which_sections_are_open_is_kept_in_the_settings`、
  `picking_a_partition_brings_the_export_row_into_view`、
  `the_partition_list_runs_to_the_last_row_without_pages`）。

# 0.8.14 · 分区表一路滑到底、拖到最底落在末尾

真机上用电脑驱动手机点出来的（`sendevent` 注入 + 调试口截屏），不是只看编译过没过。

## 一、分区管理：整条长列表，一路滑到最底，没有翻页按钮

166 条分区一次画进画布要十几屏，画布最多六屏，于是老版本被截在屏幕口上：文字断、
卡片底是直角。中间试过「30 条一页 + 上一页/下一页」，真机上两处不行：按钮在列表尾
要滚到底才点得到；最后一页短了、滚动被夹，翻页像「跳到上面」。

改成和文件管理同一条**虚拟长列表**通道（`Frame.rows` + `pages::row`）：画布只画到
列表开头，下面的行滚进屏幕才画，画布不再被截，一路滑到底就是最后一条
（`xbl_sc_test_mode` 66KB），卡片底下是圆角 + 留白。翻页按钮全部删掉
（`Action::PartPage`、`part_page`、`part_slide` 一并清掉）。

两个只有真机才看得见的坑：

- **复用画布不擦会重影**：行是透明底直接叠在页面上的，回收来的画布比这一行高时
  留着上一行的像素，屏幕上就是两行字互相压。`Canvas::clear(0,0,0,0)` 一下解决。
- **行得自己铺卡片底**：`widgets::list` 是整块铺一次底的，虚拟行没有这层，不铺就
  只剩字浮在页面背景上。新增 `widgets::card_row(first, last)`：首行圆上边、末行
  圆下边，中间无缝，看上去还是一张卡。

## 二、排序页：拖到最底下能落在末尾

落点原来按「哪一行」算，拖到最末一行只能插到它前面，最后一条永远放不到底。改成
按**空档**算：指尖过了一行的中线就算落在它后面；`gap == 行数` 就是最底下，
`move_entry_to_end()` 把它塞进最后一栏的末尾。

真机验证（`sendevent` 长按 900 ms + 一路蹭底边让页面自己滚）：

- 长按「模块管理」→ 拖到最底 → 松手：`home_rest` 末位是 `Modules`
- 长按「充电设置」→ 拖到最顶 → 松手：`home_top` 首位是 `Charge`

## 三、调试口（开发用）

`/data/local/tmp/debug` 一出现，这一轮循环就存一张当前屏幕的 PNG 到
`/data/local/tmp/live.png`、把页面状态写进 kmsg、把这一屏可点区域写进
`/data/local/tmp/hits.txt`，然后删掉那个文件。`/data/local/tmp/frame-ms` 可以改
「一帧超过多少毫秒就记一条」的门限（默认 50，`turn` 也跟它）。recovery 里没有
framebuffer、`screencap` 是空壳，这是唯一能看见「此时此刻屏幕上是什么」的路子。

## 验证

- 手机上跑测试二进制：`dragging_past_the_last_row_puts_it_at_the_very_bottom`、
  `the_partition_list_runs_to_the_last_row_without_pages` 等四条全过。
- release 下量：排序页一帧「排版 1.93 ms + 合成 0.74 ms」——卡顿不在绘制。
- 手上真滑：分区页 20 多次滑动到 `scroll=26654`（顶到底），最后一屏见圆角。

# 0.8.3 · 跨栏拖动、长列表底部圆角、栏位滑动

## 一、一条能从「其他」拖进任何一栏

上一版的长按拖动只在同一列里换位置，`Drag::EntryDrag` 记的是「哪一列的第几格」。
现在记的是**整页第几行**：顶置 → 各栏（「其他」在它说的那个位置）→ 末尾，
`order_rows()` 按页面真实的绘制顺序给出这张表，手指落在第几行就把它挪到那一行
对应的那一栏 —— 所以「其他」里的「任务」能往上拖进「刷机备份」，也能往下拖进
「文件模块」。同一列里往下挪时先摘自己再插，落点不会差一格。

拖动时不再只取本列的命中框，而是整页所有 `HomePick` 行：第一行的顶、行距、
总行数三样就够，行高一致所以不必记每一行。

## 二、长列表的底边也有圆角

分区管理有四十几个分区，画布只有三屏（`long_page`），列表被截在屏幕口上：末尾
那张卡的圆角与后半截分区永远滚不到，看着就是硬切一刀。改成按条数要画布
（`long_page_rows(cx, count + 4)`，与 0.6.0 无线网络那次的修法一样），`fit` 仍
裁到真画到的位置——滚到底就能看见卡片底下的圆角与留白，跟无线网络页一样。

## 三、上移 / 下移有滑动的过场

`State.home_slide: Option<(usize, f32)>` 记「哪一栏、还要从多少行外滑回来」。
按上移/下移之后置成 ±3.2 行，`App::next_at` 每 16 ms 要一帧，`tick` 里每帧
`* 0.42` 收到 0.08 以下就清掉。画的时候只把那一栏的标题与条目卡画在偏移上，
排版仍按它该在的位置算，别的栏不跟着抖。跟系统设置里那个「菜单顺序」的手感
一致（2026-11-28 用户录屏给的参照）。

## 验证

- `cargo check --target aarch64-linux-android -p skyward-ui --tests -p skyward` 通过。
- 真机（popsicle，recovery_a）：刷入后分区 sha256 = `cd36171e…`，与出包一致；
  布局仍是四栏（0.8.2 那一份没有被覆盖）。

# 0.8.2 · 旧摆法升级：只比内容，不比先后

0.8.1 的 `home::upgrade()` 拿「其他」跟出厂顺序一字不差地比，真机上「其他」里
`usb` 被挪过一位，于是判定「用户动过」，四栏没换上——刷完还是老样子。

现在只比有没有、不比先后（排序后逐条比 `Entry::id()`）：条目集合一样就认作
出厂形状。「栏名对得上、刷机备份那三条对得上、置顶是空的、其余条目一条不差」
四条一起成立才动手，自己分过组、改过名、加删过条目的都不动。

真机验证（popsicle，recovery_a）：刷入后 `/metadata/skyward/settings.json` 里
`home_sections` 就是四栏（刷机备份 / 文件模块 / 其他分类 / 系统设置），
`home_top` 是 `["wlan"]`，「其他」剩 `tasks record mount filesystems shutdown`。

# 0.8.1 · 首页出厂四栏、长按拖动、布局备份能删

0.8.0 的首页是「一栏 + 其余全在『其他』」，用户看到的是拉平的一大条，跟图上的
分类状态不一样。这一版把出厂摆法改成四栏，排序页补上长按拖动，布局备份能删。

## 一、出厂就是四栏

`default_sections()` 从一栏（刷机与备份 3 条）改成四栏，无线网络单独摆最上面：

| 栏 | 条数 | 里面有 |
|---|---|---|
| 刷机备份 | 3 | 安装刷机、创建备份、恢复备份（摊开） |
| 文件模块 | 8 | 文件传输、文件管理、模块管理、应用管理、U 盘、修复 SELinux、无线传输、网络下载 |
| 其他分类 | 6 | 解密数据、模拟终端、分区管理、校验启动、Root 管理、系统更新 |
| 系统设置 | 8 | 第二系统、选项设置、重启系统、清除数据、版本更新、首页排序、导出日志、充电设置 |

本仓库比上游多出来的五条（任务、录屏、挂载、文件系统、关机）出厂留在「其他」。
`factory(l)` 一次给出「顶置 + 四栏 + 其他」，首页、排序页、第一次落盘三处用的是
同一份，不再各算各的。

**已经装过 0.8.0 的**：`home::upgrade()` 认得出上一版那种「一栏『刷机与备份』
+ 其余全在『其他』」的出厂形状，读设置时换成四栏；自己分过组、改过名的一律不动。

## 二、排序页：长按拖动、上移下移换了图标

- 按住任一条 400 ms（`LONG_PRESS_MS`）就拎起来，手指往上往下，它跟着落到第几格；
  每挪一格震一下，松手即存。数据在 `EntryDrag`：哪一条、在哪一列、起手第几格、
  那一列第一行的顶与行距——几何全取这一帧画出来的命中框，不另算一遍。
- 拎着时不滚页、不翻页；短按仍然是「拎起来 → 点别处放下」那套老办法。
- 笔右边那两枚原来是同一枚「排序」图标（三条横杠 + 下箭头），看不出谁上谁下。
  新增 `Icon::SortUp` / `Icon::SortDown`：三条横杠 + 上箭头是上移，+ 下箭头是下移。
  `Icon` 从 27 枚到 29 枚。

## 三、布局备份能删

「布局备份」页列出的每一份右边多一枚红色垃圾桶，点它删掉那个 `.json`，删完
重新列一遍；左边点名字仍然是「按这一份改」。行尾不再画箭头，那枚圆钮就是它的去处。
`Effect::DeleteLayout { path }` 走 `fs::remove_file`，kmsg 记一行，失败也照实报。

## 验证

- `cargo check --target aarch64-linux-android -p skyward-ui --tests -p skyward` 通过。
- 新增单测：`the_factory_layout_holds_every_entry_exactly_once`（三十一条一条不少、
  五条落在「其他」）、`the_old_single_section_layout_is_upgraded_once`（旧形状换四栏、
  再跑一次不动）。
- 真机前只剩出包与刷入。

# 0.8.0 · 首页自己编排、布局备份（移植自 skyward-pudding v0.5.13）

v0.5.13 六件事，逐条落在本仓库的树上。做法和上一版一样：**读上游怎么写的，按我们
自己的结构重写**，不是把上游的补丁打上来——我们的首页早就不是一张写死的行表了
（`Tasks` / `Record` / `Mount` / `Filesystems` / `Shutdown` 这几条上游没有），
`Frame.title` 我们还是 `Cow`，键盘那套也多一个 `chinese` 参数。

## 一、首页可以自建分类、任意排序，「其他」也能挪

新增 `crates/skyward-ui/src/app/home.rs`：

| 名字 | 是什么 |
|---|---|
| `Entry` | 27 个首页条目，`id` / `name` / `action` / `screen` / `icon` |
| `Section` | 一栏：`name` / `entries` / `icon` / `collapsed` |
| `default_sections` | 首次开机那四栏（系统与安装 / 数据与安全 / 外设与界面 / 关于） |
| `default_rest` | 「其他」里剩下的 |
| `normalize()` | 把「顶置 + 各栏 + 其他」过一遍，不重不漏 |
| `section_of` / `detach` | 找某条目在哪一栏 / 从原处摘掉 |
| `rest_is_default()` | 「其他」还是不是出厂那一套 |

`normalize()` 是这一版的核心：所有改动（挪进栏、挪出栏、删栏、改名、导入布局）
最后都过它一遍再落进 state。条目只会被移动，不会消失——「其他」被拖走、
某一栏被删掉，里面的条目回「其他」，不会跟着栏一起没。

上一版的 `Screen::Advanced` 整页拿掉了：它那 17 条现在是首页条目（`home::ADVANCED`），
页面本身、`Tile::Advanced`、搜索里那条 `Advanced` 全部删除。

## 二、分类、条目、「其他」、首页大字都能改名，搜索认新名字

- 条目：`Screen::EntryName`，写进 `state.entry_names`（`BTreeMap<id, 名字>`）。
- 分类 / 「其他」：`Screen::HomeSection`，写进 `Section::name` / `state.home_rest_name`。
- 首页大字：`Screen::HomeTitle`，写进 `state.home_title`，`Frame.title` 跟着换。
- 搜索：`search::find(query, l, names)` 把内置那 27 条先套一遍 `names` 再建索引，
  搜新名字能搜到，搜旧名字搜不到（除非新名字就是旧的）。`search::home_name()`
  给「这条在首页上叫什么」用。

## 三、布局备份：导出到任意目录，从任意 .json 导入

新增 `crates/skyward-ui/src/layout.rs`：

```json
{ "kind": "skyward-layout", "version": 1,
  "home_title": "…", "home_sections": [...], "home_top": [...],
  "home_rest": [...], "home_rest_name": "…", "home_rest_at": 2,
  "home_rest_collapsed": false, "entry_names": {...}, "tiles": [...] }
```

- 导出：`Effect::ExportLayout` → `/sdcard/Skyward/layout-<stamp>.json`，
  或者 `ExportLayoutTo{path}` 写到你挑的目录（`Screen::LayoutBrowse` 里挑）。
- 导入：`Screen::LayoutBrowse` 列 `layout-*.json`（`Effect::ReadLayouts`），
  点一行 → `Effect::ImportLayout{path}` → `Layout::apply(&mut state)`。
- `kind` 不对、`version` 不认识就当没读，不动现在的首页。

挑位置那一页复用的是文件管理那套 `Effect::ReadDir`，但页面读的是 `state.layout_dir`
而不是 `state.files`——所以 `App::set_files()` 现在按当前页分派：在
`Screen::LayoutBrowse` 上列出来的东西落进 `layout_dir`，别处还是落进 `files`。

## 四、文件传输点进独立页，开关状态说真话

`Screen::FileTransfer` 从设置页里独立出来（设置页那段删掉）。开关不再只是记住
「上次点了什么」，两个地方让它对上事实：

- `skyward/src/ui.rs` 的 `offer_storage()` 每次先把 `state.transfer_running`
  写成 `self.transfer.is_some()`，不一致就 `refresh()`。
- 页面上的「现在」按 `(transfer_running, data.storage_open())` 三种情况分别说实话：
  没开 / 开着但没连 / 连着。

`file_transfer()` 里原来的 `unreachable!` 改成纠偏：以实际跑着的服务为准，并
kmsg 记一行——开关被外部关掉时不再整页 panic。

## 五、磁贴：删「高级工具」，补新的，按开关与页面分两组

- `Tile::Advanced` 删除（它只有进那个已删页面一个用途）。
- 补 5 枚：`Decrypt` 解密数据、`SkywardUpdate` 版本更新、`Relabel` 文件标签、
  `HomeOrder` 首页排序、`Layout` 布局备份。`TILES` 30 → **34**。
- 上游这一步是「补八枚」，其中 `Serve` / `Avb` / `Update` 我们早就有了，
  `Charge` 本仓库没有充电那套，所以实际补 5 枚——功能对齐，枚数按我们的家底算。
  `Tile::left()` 现在是公开函数，「还剩下哪些能加」只在一处算。
- 「添加磁贴」面板按 `screen().is_none()`（开关与动作）/ `is_some()`（页面）
  分两段，每段 7 列，段与段之间多留一行标题的高度。编辑态的画布高度改由
  `candidate_height()` 现算，不跟着两段之间的空隙一起缩。

## 六、名字页点输入框闪退

根因在 `Action::TypeInto`：切字段时无条件 `self.refresh()`，而输入框的重绘路径
会回来再读一次 `adding`，切到一半的字段让那一页以为自己不在编辑态。现在只在
`a.field != field` 真的变了才刷新：

```rust
if let Some(a) = self.state.adding.as_mut()
    && a.field != field
{
    a.field = field;
    self.refresh();
}
```

新加的 `Screen::HomeSection` / `Screen::EntryName` / `Screen::HomeTitle` 三页
共用这套输入框，`Cap::Enter` 各自收口到 `HomeSectionDone` / `EntryNameDone` /
`HomeTitleDone`。

## 验证

- `cargo check --target aarch64-linux-android -p skyward-ui --tests -p skyward` 通过。
- 新增单测：`app/home.rs` 5 条（归一、摘取、出厂判定……）、`layout.rs` 3 条
  （往返、坏 JSON、版本不认）、`app/act.rs` 7 条（其他栏折叠、建栏删栏、
  拖动落点、名字页不闪退、首页大字、布局写读覆盖、挑位置页的目录）。
- 两版镜像重新出过，`sha256` 见 `output/SHA256SUMS`。

# 0.7.0 · Root 管理（移植自 skyward-pudding v0.5.9）

把 mariusarva/skyward-pudding v0.5.9 的 Root 管理搬到本仓库。两边的树同源
（都从 kirklin/skyward v0.5.0 分出来），所以是「新增一个 crate + 两个页面 + 接线」，
没有打上游补丁——我们的 WLAN、三语言、模块安装、AVB 都是自己的，直接 `patch` 会冲突。

## 入口与页面

- 高级页在「AVB 校验」下面多一行「Root 管理」；控制中心的磁贴候选里也多一枚
  `Root`（`TILES` 从 29 枚到 30 枚，默认摆法不变，它在「添加磁贴」里等着）。
- `Screen::Root`：KernelSU、Magisk、模块管理三行看现状；下面「在线安装」两张卡
  本身就是写入动作（滑动确认）。
- `Screen::KernelSu`：状态、在线最新（可升级 / 已是最新）、当前槽位、开机锁、
  版本、KMI 列表（默认按内核版本选中）、写入卡、恢复原厂。
- `Screen::KernelSuKmi`：只列 KMI，点一行就是选它，返回上一页。
- `Screen::Magisk`：状态、在线最新、目标分区（`init_boot` 还是 `boot`）、写入卡、
  恢复原厂。

## 素材全部在线取

`crates/skyward-root`（新增，零依赖）只有 KMI 表和取舍逻辑：

| KMI | Android | 内核 | 默认分区 |
|---|---|---|---|
| `android12-5.10` | 12 | 5.10 | `boot` |
| `android13-5.10` | 13 | 5.10 | `boot` |
| `android13-5.15` | 13 | 5.15 | `init_boot` |
| `android14-5.15` | 14 | 5.15 | `init_boot` |
| `android14-6.1` | 14 | 6.1 | `init_boot` |
| `android15-6.6` | 15 | 6.6 | `init_boot` |
| `android16-6.12` | 16 | 6.12 | `init_boot` |
| `android17-6.18` | 17 | 6.18 | `init_boot` |

写 Root 时才从 GitHub 取：`ksud-aarch64-linux-android`、`lkm-aarch64-<KMI>_kernelsu.ko`、
`KernelSU_*-release.apk`；Magisk 取 `Magisk-*.apk`（补丁器就在里面）。所以
ramdisk 体积不变——上游算过，8 个 KMI + ksud + 两个 APK 共 32.4 MiB，内置会把
ramdisk 从 53.7 顶到 81.1 MiB。

下载复用「在线更新本体」那一套：直连 + 8 个镜像前缀，`updates::by_speed` 并行测速后
按快慢依次试（为此把 `by_speed` 从私有改成 `pub(crate)`，`skyward-net::github::mirrors()`
新开出来）。每份文件 300 秒上限，整件事 420 秒上限（`root::Worker` 的 `DEADLINE`），
每 2 秒往内核日志写一条 `root: <name> N/M KiB`，日志里能看出走的是直连还是哪家镜像。

## 只升不降

`version_parts` 把 `v3.3.2`、`3.3.1-56-gcfc60f8d`、`27.0` 都拆成三段数字比较。
进页问一次 GitHub 最新版本，界面上写「可升级 / 已是最新」。两道闸：

1. 滑动确认时 `root_would_downgrade()` 拦一次，不新就只说一句「已是最新，不降级」；
2. 后端 `install_latest` 拿到 `tag_name` 后再比一次，不新就 `bail!`，一个字节都不写。

## 备份与写入

- 写入前先把原厂 boot 整份复制到 `/data/media/0/Skyward/root`，文件名叫
  `<stem>-<槽>-<target>-<时间戳>.img`；分区里已经带着 KernelSU/Magisk 的痕迹时，
  复用记录里那份**确认还是原厂**的备份（`stock=1` 且 sha256 对得上），不重复复制。
- KernelSU：把 `ksud` 与 `.ko` 写到 `/tmp/skyward-kernelsu`，跑
  `ksud boot-patch -b <分区> -m <ko> -o <目录> --out-name patched.img --kmi <KMI>`，
  检查产物是 boot 镜像、不超过分区大小，再 `image::flash` 写进当前槽。
- Magisk：从 APK 里解出 `magiskboot`、`magisk`、`magiskinit`、`init-ld`、
  `boot_patch.sh`、`util_functions.sh`，跑 `boot_patch.sh <分区>` 出 `new-boot.img`，
  同样检查后写入。
- 两边的管理器 APK 都落在内部存储 `Download/Skyward/KernelSU.apk` 或 `Magisk.apk`，
  **不调 `pm install`**，不会往桌面装 App。
- 记录写到 `Skyward/root/kernelsu.conf` / `magisk.conf`：`version`、`kmi`、
  `target`、`slot`、`backup`、`manager`、`sha256`、`stock`、`written`。
  「恢复原厂」就是读这份记录、核对 sha256、把备份 flash 回同一个分区，再记 `restored=1`。
- 分区选择 `target_partition`：先按 KMI 说的那个（`boot` / `init_boot`），
  再看这一版手机到底把 ramdisk 放在哪（`has_ramdisk` 读 boot 头），两处不一致时听手机的。

## 进度与取消

`root::Worker::bytes()` 给「已下 / 总共」，「写入」卡上写 `42% · 1.2 MiB/s`
（`write_state` 组装，速率由 `kernelsu_told` 每 0.5 秒算一次）。手指把卡滑回左端
（`unconfirmed`）就发 `Effect::CancelRoot`，`Worker::stop()` 置位，下载循环下一次读
就 `bail!("已取消")`；已经写出去的分区不回滚。失败时卡回到原位并写「写入未完成，
可以再滑一次」。

## 顺带补的三处底层

- `skyward_install::image::open()`：读 sparse 布局 + 展开成流 + `detect`，返回
  `Image { kind, layout }`。
- `skyward_install::image::ramdisk_holds()`：判 boot 镜像的 ramdisk 里有没有某个条目
  （KernelSU 看 `kernelsu.ko`，Magisk 看 `.backup/.magisk` 与 `overlay.d/sbin/magisk.xz`）。
- `skyward_net::github::mirrors()`：把原来私有的 8 个镜像前缀给别的下载路径共用。

## 没搬的部分

上游 v0.5.9 还有「刷机后自动修补新槽」（`AutoRoot` / `SetAutoRoot`，安装系统后、
重启前用已安装的 Root 修补新槽的 boot 镜像），它挂在安装流程里，与本次 Root 页面
不是一件事；本次只做用户列出的那一组（入口、两页、在线素材、备份、只升不降、
进度与取消）。上游另外合并的 Kinaxie 六项修复（服务复用、optional 服务、KeyMint
现场、解锁状态多处读、keep 双槽、快照合并门禁）本仓库此前已各自实现，这里未重复搬。

## 验证

- `cargo check --target aarch64-linux-android -p skyward --bin skyward`：通过。
- `cargo test -p skyward-root`：4 个测试全过（KMI 唯一、按内核与 Android 版本挑、
  分区跟着内核走、版本串解析）。
- `local_build.py --deliver`：八步全跑，`ALL CHECKS PASSED`，AVB 自洽。

### 真机（小米 17 Pro Max / popsicle，recovery_a）

出包 `sha256 8dd4d134…`，`dd` 写入后回读 md5 一致，重启 12 秒回 recovery。

| 项 | 结果 |
|---|---|
| 高级页「Root 管理」入口 | 在「AVB 校验」下一行，点进得去 |
| 控制中心磁贴候选 | 末行 `AVB / 无线传输 / 分区镜像 / Root`，30 枚齐 |
| Root 页 | KernelSU、Magisk、模块管理三行 + 两张在线写入卡 |
| KernelSU 页 | 已安装 `3.3.1-56-gcfc60f8d`、在线最新 `v3.3.1 · 已是最新`、槽位 A、已解锁 |
| KMI 列表 | 8 项齐，默认勾 `android16-6.12`（popsicle 内核 6.12，Android 17 回退到同内核最新一版） |
| Magisk 页 | 未安装、在线最新 `v31.1`、目标分区 `init_boot`、槽位 A |
| 只升不降 | 滑满卡 → toast「已是最新，不降级」，`dmesg` 无 `fetching`，`Skyward/root/` 未创建 |
| 互斥 | 装 Magisk 时 8 ms 内 `Failed("KernelSU is installed; restore its boot image before installing Magisk")` |
| 在线版本查询 | 开机 21 s 一次、进 Root 页再一次：`Some("v3.3.1") and Some("v31.1")` |

真机暴露并修掉两处：

1. Root 页第一行被版本串 `3.3.1-56-gcfc60f8d (uapi: 6) (32736)` 挤成 `K...`；
   `short_version` 只留第一段。
2. 没有 `kernelsu.conf` 时仍摆一行「已恢复」，点了必然失败（日志
   `no KernelSU backup record`）。`has_backup` 为假时改成一句说明，不给可点的行。

未验证（前置状态不满足）：真实下载进度与速率、滑回取消、备份/patch/写分区、
恢复原厂。这台机器的 KernelSU 由 KSU 管理器装入，没有本恢复模式的 `kernelsu.conf`；
要跑通整条写入链，需先有一台没有 Root 的机器，或手动把 `init_boot` 恢复原厂。

---

# 0.6.0

应用版本从并入布丁时的 `0.5.5` 升到 `0.6.0`（关于页、开机那行内核日志、`Cargo.lock`
一起上去）。这一版修的是无线网络页拉到最后时的底部。

## 无线网络

- **列表再长也能滚到底**。这一页把整个扫描结果一次画进画布，画布固定三屏：热点一多
  （几十个 2.4G/5G 同名网），列表尾、卡片底圆角和「添加网络」就落到画布外面，往下拉
  只能拉到一条被屏幕边缘切断的行，看着像「加载异常」。现在先数这一页要摆多少行，再按
  `content_top + 行数 × 行高` 要画布（至少三屏，最多六屏），`fit` 之后照旧按真画到的
  位置裁短。真机上 13 个热点时仍按三屏，底部圆角与「添加网络」照图二那样收得住。

---

# v3

开机到主页快 1.75 秒（popsicle 真机，7.22 s → 5.47 s，-24%）。五处改动，全部在
真机上逐项量过；解密页的进度条也同一版改了样子。

## 开机（4.09 s → 2.35 s）

- **ADSP 不再挡在解密前面**。`charge::raise_the_adsp()` 要等两段：先给正在读的固件
  0.7 s（`ADSP_GRACE`），再把没起来的那个叫起来，而叫它那一下要等固件从 `/firmware`
  读完——这台机上一共 1.36 s，以前全压在模块加载之后、页面前面。它只是充电页要用的
  （glink），和解密无关：现在分区挂好、ueventd 索引建好就起在另一条线上，和加载模块
  并行。真机上 ADSP 反而更早起（5.9 s → 4.78 s），micharge 仍在它之后启动。
- **定充电快慢的程序不再排在密钥链里**。micharge 与 batterysecret 读的是 ADSP 的
  glink，和解密不相干；它们在自己那条线上起（4.53 s 起、4.65 s 就绪），密钥链在
  `secure_element`/weaver 就绪时收尾（1.94 → 1.59 s）。
- **`goodix_core` 与 `nxp-nci` 挪到旁线**（配置里新增 `modules.beside`）。Goodix 的
  probe 在这台机（控制器是 Synaptics）上要重试到一秒上下才放弃，NXP 的 NFC 驱动起来
  还要读一遍芯片，恢复模式没有它们的页面：模块这一段 1.02 s → 0.63 s。触摸驱动
  `synaptics_tcm2` 仍留在前面等，面板（4.49 s）照旧先于页面可用。
  ——整份都挪到旁线试过（synaptics 也挪）：模块和密钥程序抢起来，qseecomd 自己那
  0.3 s 被拖长，页面反而晚了 0.26 s（5.48 → 5.73），所以只挪这两颗。
- **`kmsg` 不再每写一行都翻一遍 `/proc/mounts` 再开一次文件**。`keep_besides` 现在
  把第一个写得进去的文件（persist 上的 `skyward-boot.log`）留在手里，找一次用到底：
  模块加载那一批两百多行日志原本自己就要一秒。
- 真机时间表（旧 → 新）：modules 0.84 → 0.62 s、drivers 2.67 → 0.97 s、
  key programs 3.33 → 1.59 s、secure world ready 3.38 → 1.68 s、到主页 7.22 → 5.47 s。

## 解密

- **每一步都报耗时**（`skyward: opening the data partition: … took … s`）：页面只说
  「正在打开」，哪一步慢以前只能猜。这一趟整段 0.47 s：取分区密钥 0.042、dm 0.010、
  读文件系统名 0.024、挂载 0.045、共享密钥 0.055、各用户密钥 0.068、读屏锁 0.019、
  scrypt 0.015、安全世界核验 0.071、keystore2+GCM 0.021、放进 fscrypt 0.057，
  整段「用保存的密码开 user 0」0.167 s。
- **没有 made-up 用户时不再向安全世界要 note**。那份 note 只给「手机替它编了密码、
  藏在机主后面的用户」用；这一台没有，省掉 0.046 s。
- 共享密钥与各用户密钥**不能**并行：用户密钥所在的目录本身由共享密钥加密，先读它
  会 `ENOENT`（试过，解密当场失败）。
- 判断与顺序没改：开出的 `closed` 仍是 `[]`，`/data` 与 `/sdcard` 照旧可读。

## 解密页

- **进度条缩短到整行的 62% 并居中**，条头那个点由蓝改白（2026-11-25 用户要求）。
  高度、位置、百分比文字都没动。

---

# v2

真机全量点验之后的一批修正。用户直接报的三条都在这里（模块装不上、无线关掉再开不连、
AVB 页两张卡片贴死），全部在真机上验过。

## 模块安装

- **模块 zip 不再被当成刷机包**。文件管理里点一个既有 `module.prop` 又有
  `META-INF/com/google/android/update-binary` 的 zip（LSPosed 就是），以前会去跑那段
  update-binary，报「安装脚本运行失败，退出码为 1」。现在先看 zip 里有没有
  `module.prop`，有就按模块装：解进 `/data/adb/modules/<id>`，带 `customize.sh` 的
  照 Magisk 的方式跑一遍（`ui_print` / `abort` / `grep_prop` / `set_perm` 由这里给，
  脚本里那句 `unzip` 换成从已经解开的树上搬），装完页面报「模块已安装 / 下次启动时加载」。
- **XZ 压缩的条目能解了**。模块里的 `module.prop`、`customize.sh`、`lspd` 常用 XZ
  （zip method 95），toybox 的 `unzip` 只会 `compression method not supported: 95`。
  给 `zip` 打开 `xz` feature，整份包先由 recovery 解开。
- **`$MODPATH` 只放脚本自己 `extract` 的东西**。LSPosed 的 `customize.sh` 声明了
  `SKIPUNZIP=1`，Magisk / KernelSU 都只把它搬出来的文件放进模块目录；以前这里把整份
  zip 解进去，目录里多出 `lib/arm64-v8a/libframework.so`、`bin/arm64-v8a/dex2oat`、
  `machikado.arm` 这些原始路径副本，`lspd` 一启动就在 native 段 SIGSEGV（`code=139`）。
  现在拆成 stage（整份解开的 zip，给脚本里的 `unzip` 当源）与 `$MODPATH` 两个目录，
  装完的目录与 KernelSU 装的逐项一致。
- `set_perm` 补上第 5 个参数（SELinux context，LSPosed 给 `bin/dex2oat` 写的是
  `u:object_r:dex2oat_exec:s0`）。

## 无线

- **关掉再打开会自己连回来**。以前 `wlan_joined` 一旦置上，自动连接那一支就再也不进，
  radio 起来了却没人去连。现在按开关复位这一轮的状态，从名单第一张重新试。
- **首页照实说连不上的原因**：密码错、范围内没有这张、连接失败、拿不到 IP 各有各的
  说法，不再一律「正在连接」。
- 详情页里没扫到的网络，信号强度写「未知」，不写「极佳」。

## 界面

- **AVB 页**：「备份当前槽的 vbmeta」与下面那份备份列表之间补了一道卡片间距
  （`card_gap`），以前两张卡片上下贴死。
- **无线传输**：没连 WLAN 时不再显示 `http://<phone>:8080/` 这个字面占位符。
- **一个输入设备读失败不再让整块屏幕哑掉**：放掉那个设备、重扫 `/dev/input`、
  需要时补发按下，不牵连其它设备。

## 真机验过的

`recovery_a` 刷入后逐页点验；模块先用 KernelSU 卸载、再从 REC 重装，重启进系统
`lspd` 在跑、LSPosed 管理器显示「已激活 2.2.1 (7949)」、Xposed 模块在
`com.android.settings` 里完成 hook；WLAN 关 → 开 16 秒内连回 `F1_5G` 并拿到
`192.168.1.8`；AVB 页对齐；`logcat` 里 skyward 进程 0 条 E/F，`dmesg` 无
`oops/panic/BUG/watchdog/kasan`。

# v1

本仓库从零建立（旧的开发仓库已删除）。源码按当前功能整理过一遍：编译零警告、
没有 `allow(dead_code)` 兜着的死结构、没有一次性脚本，镜像功能与上一版的最终状态一致。

## 系统与安装

- **双系统**：主系统之外再装一套，启动时选；第二系统的第一个程序静态链接，不依赖任何库。
- **安装系统**：自写 payload applier —— 多线程解 xz / bz2 直写目标槽、不建 COW、
  并行读回校验、同会话补 root；支持 super 逻辑分区与 Android 稀疏镜像。
- **安装门槛**：写第一个字节之前把整包扫一遍，差量包、块大小不符、布局要变、
  分区装不下都在这里判掉；写不了的整包交给 `update_engine` 并说明原因。
- **备份与恢复**：按分区备份到内部存储或 U 盘，恢复时校验。
- **分区管理**：挂载、擦写、格式化，逻辑分区单独一页。
- **模块管理**：从 `vendor_boot` / `vendor_dlkm` / `vendor` / `system_dlkm` 取模块，按机型配置加载。
- **应用管理**：系统应用的停用 / 启用，停用的收在「已停用」页，点一下排 `enable` 回来。

## 数据与安全

- **解密 data**：原厂 ramdisk 缺的那层 HAL（`qseecomd`、keymint、gatekeeper、weaver、
  secure element、boot service）由 `resources/popsicle/recovery-hal.zip` 补进镜像，
  恢复出厂密码 / 图案 / PIN 都能解。
- **段位**：启动控制服务在 recovery 里起不来时，按当前运行的系统显示「A（当前）」。
- **充电设置**：三档（默认 / 快充 / 超快充）决定 recovery 启动哪些小米充电服务，
  另有电池温度上限。入口在「高级工具 → 充电」。
- **CPU 频率不动**：早先移植的 `adjust_cpu_governor.sh` 与整套调频代码已删除，
  内核的频率策略由原厂 `init.kernel.post_boot.sh` 决定。

## 外设与界面

- **触控**：双面板按分辨率打分选屏（主屏 1200×2608、副屏 976×596），后注册的更高分自动替换。
- **震动**：cs40l26 用 `FF_SINE` 的 BUZZGEN 发周期波，返回键与点击都有，强度可调。
- **录屏**：H.264 Baseline + MP4，分辨率 4 档 / 画质 3 档 / 帧率 4 档，定速出帧，
  可拖动的计时胶囊；`scripts/check_record.py` 不上手机就能验容器。
- **控制中心**：磁贴可拖拽排序、可移除，28 种任选，摆法存 `/metadata/skyward/tiles`。
- **文件管理**：「内部存储」旁一枚 `sdcard` 一步进 `/sdcard`；U 盘单独一页。
- **无线**：最多记 8 张网、最近优先，连不上换下一张、最多三轮；名单存 `/metadata/skyward/wlan`。
- **输入法**：中文 26 键打拼音（候选条一页 3 条），英文 26 键小写直落；
  密码、网址这类不收汉字的页始终小写。
- **首页设备卡**：名字下面一行四格 —— `当前槽位` / `数据分区` / `可用空间` / 电池。
  插着线时电池格带这一刻的功率（`100% / 充电中 · 7.9W`，充满也给），拔线只剩状态；
  点整卡或点读数都进设备详情，按住高亮用卡片自己的圆角。

## 出包

- 一条命令：`scripts/local_build.py` 跑完编译、取底包、补 HAL、打包、AVB、四项自检、算摘要。
- 两版品牌：品牌常量是编译期 `option_env!`，出官方版前先 `touch crates/skyward-ui/src/pages.rs`。
- CI：推 `main` 只编译自检；打 `v*` 标签出两版镜像、发 Release（两版 + `SHA256SUMS` + 版本说明）。
  运行记录的名写标签名 / 分支名，跑完把本 workflow 更早的运行删掉，列表只留一条。
- 可复现：同树同机重出逐字节相同。
