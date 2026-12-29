# 版本记录

对外版本从 `V1` 起，git tag 与镜像文件名都用这个号；Cargo 里 `V1` 记作 `1.0.0`。
2026-12-12 整理过仓库：此前 `V2` … `V36` 的历史连同多机型合一的构建一起清掉了，
这一版起只做小米 17 Pro Max（`popsicle`）一台机、只出一份镜像。

## V6.2.1 · 密码页大写输入修复（2026-12-29）

- 修复锁屏混合密码、WLAN 密码里打不出大写字母：这两类输入框此前按 Shift 只切键面，落进框里的始终是小写字母，含大写字母的锁屏密码在解密页永远验不过（安全硬件回「不认识这个密码」）。
- 锁屏解密页（混合密码键盘）与 WLAN 密码栏（`WlanPassword` 页、添加网络停在密码格）：Shift 一次性落大写，用完回小写；WLAN 密码页与添加网络密码格的键面按 Shift 显示大写层。网址、路径页维持只落小写不变。
- 版本 6.2.1，产物 skyward-V6.2.1-XiaoMi17ProMax.img。

## V6.2 · 录屏触控白点与页脚品牌（2026-12-28）

- 录屏页新增「显示触控白点」开关（`record_touch` 持久化）：录制时在手指处画白色圆点，跟手移动、松手 260 ms 淡出，画在合成帧上，屏幕与录屏视频都可见；关闭即不显示，录制中可切换。
- 安装页 v2 页脚改为 `卑鄙坑Baby Recovery`，与首页 Madrid 页脚统一。
- 版本 6.2.0，产物 skyward-V6.2-XiaoMi17ProMax.img。

## V6.1 · 编辑首页性能修复（2026-12-28）

- 编辑首页（Madrid）：拎起/放下改用行内「拎起中」标签 + 页顶固定提示条，不再改行高；只重画顶部行带（单帧 26–35 ms → 约 8 ms），候选列表与页脚复用缓存帧。
- 电池每秒读数抖动时，仅会画电池字段的页面整页重画；编辑首页等页面只重画状态栏，缓存帧照用。
- 编辑页画布按实际行数估算（上限六屏），候选列表长时不再被三屏截断；候选条目只筛一次。
- 版本 6.1.0，产物 skyward-V6.1-XiaoMi17ProMax.img。

## V6 · 双主题界面：经典 / Madrid 可切换（2026-12-28）

- 双主题：设置 →「界面风格」可切经典 / Madrid；Madrid 含四套底色（曜石/石墨/极夜/晨雾）、跟随配色 + 八种强调色、自动夜间（07:00–19:00 晨雾）、三套内置壁纸；快捷面板铅笔左侧新增固定「切换主题」按钮（经典 ↔ Madrid，不收起面板）。
- Madrid 首页仪表盘：设备卡（显示设备名，点进关于本机）、电池卡（充电功率，点进充电页）、摘要条、安装主卡、行动卡（上限 3）、工具格（上限 8）可排序/替换，新增「编辑首页」「全部功能」页。
- Madrid 安装页 v2 与安装进度页（进度环 + 四步 + 写盘断电警告卡）；外观页与内置壁纸页。
- 快捷面板：两皮肤共用经典磁贴控制中心；薄纱实心快路径；下拉回弹改 0.45 秒缓起缓停、拉满距离 240dp；修复 Madrid 皮肤快速滑动残影与经典壁纸漏出。
- CPU / Wi-Fi 温度（跳过 trip 阈值分区）、编译人员/编译时间；Root 状态开机即读（KernelSU / Magisk，数据分区挂载后自动复查），首页药丸显示 KernelSU 版本。
- 关于页字标 Skyward、署名 © 2026 卑鄙坑Baby、Madrid 首页页脚 卑鄙坑Baby Recovery。
- 版本 6.0.0，产物 skyward-V6-XiaoMi17ProMax.img。

## V5 · 解密页壁纸与首页点击修复（2026-12-15）

- 解密页支持壁纸：壁纸选中后在持久分区留一份副本，自动解密页 / 锁屏页在 `/sdcard` 未挂载时也能显示；去掉壁纸时一并清理 `wallpaper.jpg` / `wallpaper.png`。
- 修复启动后首页前几秒点不动、只能上下滑：电池与充电的实时电流/电压每秒抖动会让整页 `refresh()`，现在仅页面可见字段变化才整页重画，其余用轻量 `redraw`。
- 版本 5.0.0，产物 skyward-V5-XiaoMi17ProMax.img。

## V4 · 输入法修复与大写锁定（2026-12-15）

- 输入法整条链路修复：终端/编辑器中文输入、候选条命中与手势、换页/换格清拼音、非中文页小写、符号/123 返回字母、键面大写与 Shift、输入框拼音预览、18 条真机回归。
- 英文键盘双击 Shift 锁定大写（400 ms 内，再按 Shift / 切语言 / 换页 / 换格解锁）。
- 发布与构建修复：许可证元数据 AGPL-3.0-only、whats-new/CHANGELOG 版本归并、CI 发布说明精确校验与截取、测试门禁改为阻断、check_build 默认 1282 条、local_build 默认产物名与交付目录。
- 清理：KernelSU 假回退、未读测量事件、旧 ADB 开关与未使用代码；备份详情页列出清单中的未读文件。
- 上游同步：本地只读跟踪分支 upstream（kirklin/skyward，仅 v0.6.1 之后提交）。
- 版本 4.0.0，产物 skyward-V4-XiaoMi17ProMax.img。

## V3 · 对外发布版（2026-12-14）

- 对外 V3 = 本地 V18：把本地 V3–V18 的全部提交合成一版发布（Cargo 3.0.0，产物 skyward-V3-XiaoMi17ProMax.img）。
- 内容：日志导出四项与 device.txt；ADB/文件传输合并为 USB 总开关与开机自动接回；联网校时；
  断网等待续传与换源；安装电量门槛三处与拒绝别机型 Skyward 镜像；分区空间与无文件名选分区；
  上游 0.5.2→0.6.1 功能合并（备份新布局/名字与注释/漏文件清单与更旧 Android 拒绝、
  保留用户文件的恢复出厂设置、安全硬件拒绝等待倒计时、擦除前每部分占用、擦除提示与保留备份）；
  本机触摸 / USB / 解密修复。
- 下面「本地 V18」…「本地 V1」为本地迭代记录（内部版本号），内容已全部包含在本版中。

## 本地 V18 · 接上第 9–13 项（2026-12-14）

- skyward-ui：`Keep`（Nothing/Storage/Backups）、`Effect::FactoryReset { keep, systems, asked }`、
  `Effect::Wipe { chosen, keep_backups }`、`Effect::MeasureWipe`、`Effect::Backup { .., note }`；
  `Held` 增 `label`/`note`，`BackupEnd::Saved { name, left_out }`；`Data` 等待倒计时字段
  `hold_off`/`hold_off_left` 与 `unlock_held`/`set_hold_off`；擦除页保留选项与占用大小；
  备份页注释输入框（Naming::Note）；恢复页显示名字/注释；完成页列出未读文件。
- skyward/src/ui.rs：`reset()` 支持保留（keeping_reset → wipe::reset）、`wipe()` 传 keep_backups、
  `measure_wipe`/`measurer_told`/`stop_measuring`（Measurer 进 poll 集合）、`not_opened()` 返回等待毫秒并本地化文案、
  `show_closed()` 读回已保存的等待、`back_up()` 写 note、`held()` 读 label/note、`backup_end()` 带 left_out。
- 版本 18.0.0。

## 本地 V17 · 合并版刷入后的加固（2026-12-14）

- skyward/src/ui.rs：not_opened() 里 decrypt::hold_off 的失败只写 kmsg，不再向 decrypt_told 传播。
- V16 真机日志：16.0.0 recovery up → data 分区解开 → 主页稳定，无 panic / 无 effect 失败 / 无 USB 掉线。
- 版本 17.0.0。

## 本地 V16 · 批 5 / 3 / 1 / 6 合并版（2026-12-14）

- 以 up-052 为基线、把 0.6.1 的功能三方合并到本机源码；ui.rs / input.rs 保留本机已验证的
  触摸、USB、日志与解密修复，其余文件合入 0.6.1 的实现并逐处适配本机 skyward-ui 的 API。
- skyward/src/ui.rs：备份 4↔5 格映射、End::Saved { folder, unread }、解密 Unlocked { user, still }、
  Work::Reset 接线 wipe::reset()、Event::Size 与新增 Step 变体的页面映射、
  not_opened() 把安全硬件的等待写进 decrypt::hold_off。
- skyward/src/backup.rs：V14 的 Refusal::LowCharge 与恢复前电量检查接回 0.6.1 的 restore()。
- skyward-ui/src/app/backup.rs、fmt.rs：新增 BackupRefusal::OlderAndroid 及三语文案。
- skyward/src/decrypt.rs、wipe.rs：两处 open_without_credential 走 with_key_service（本机已验证路径）。
- skyward-files/src/lib.rs：补回 0.6.1 用到的 looked_at / held / nameable。
- 版本 16.0.0。

## 本地 V15 · 续传与换源合起来（2026-12-14）

- `skyward/src/updates.rs`：
  - `Task::Download` / `Task::UpdateSkyward` 多带 `probe`；`fetch()` 多带 `probe` 与 `length`，并新增
    `reaches()`（按 probe 判 `Reach::Online / Login / Offline`，独立线程 + 可被 stop 打断）。
  - 失败分支改用 `download::Tries::failed(gained, offline)`：
    - offline → `Next::Wait`：`Event::Waiting(true)`、不计失败、清零本轮 `sources_tried`；
    - 在线 → `Next::Retry` 计数（每源最多 2 次 + 5 次连续失败）、`Next::GiveUp` 认输；
    - offline 不再调用 `refused()`（门户替服务器答的不算拒绝）；一直等网的同一句日志只写一次。
  - 所有失败（含等网）都 `url = (url + 1) % urls.len()` 换下一个源；`TooSlow` 仍立刻换、不等 `BETWEEN`。
- `skyward/src/ui.rs`：两处启动任务带入 `cfg.wlan.probe`。
- 修正 V13 遗留：本地 `TRIES` 常量删掉，统一用 `download::Tries`（`download::TRIES = 5`）。
- 版本 `15.0.0`。

## 本地 V14 · 批 2：电量门槛与拒绝别机型镜像（2026-12-14）

- `skyward-install/src/lib.rs`：`LowCharge`、`low_charge()`、`low_charge_now()`。
- `skyward-install/src/run.rs`：`flash_image()` 开头 `short_of_charge`；`ImageKind::Boot` 时用
  `image::Layout::read` + `Expanded` + `upgrade::made_for` 比本机 codename，不符 → `Refusal::OtherSkyward`。
- `skyward-install/src/upgrade.rs`：新增 `made_for()`。
- `skyward/src/backup.rs`：`Refusal::LowCharge(skyward_install::LowCharge)`，`restore()` 查电量。
- `skyward/src/updates.rs`：`End::LowCharge`、`short_of_charge()`，`Task::UpdateSkyward` 先查后下。
- `skyward-ui`：`BackupRefusal::LowCharge`、`SkywardEnd::LowCharge` 及文案；`skyward/src/ui.rs` 三处映射。
- 版本 `14.0.0`。

## 本地 V13 · 断网等待并续传（队列第 4 项，2026-12-14）

- `skyward-net/src/download.rs`：合入上游 `Unreached` / `Misdescribed` / `on_the_way` /
  `Tries` / `Next` 与 `fetch(…, length, stop, slow, …)` 双参数版本；`head`/`get`/读 body
  的失败分别包成 `Unreached(...)`。
- `skyward/src/updates.rs`：`Event::Waiting(bool)` 新增；失败为 `Unreached|Misdescribed`
  时 `waiting=true` 并 2 秒一轮重试（`.part` 保留 → 从断点续传），成功拿到新字节后
  `Waiting(false)`；`download::fetch(..., None, stop, &slow, ...)`。
- `skyward/src/ui.rs`：两处 `updates::Event` 处理加 `Waiting` 提示。
- 版本 `13.0.0`。

## 本地 V12 · 两个开关合并成一个 USB 总开关（2026-12-14）

- `skyward-ui/src/pages.rs`：设置页去掉 `ADB 调试` 行；文件传输页副标题与脚注改成「USB 总开关」的说法。
- `skyward/src/main.rs`：开机固定 `set_adb(true)`，不再读 `kept_adb()`。
- 依据：真机反馈「两个都测了，功能一样，打开就连上、关闭就断连」。
- 版本 `12.0.0`。

## 本地 V11 · 关 ADB 保留文件传输（2026-12-14）

- `skyward-sys/src/usb.rs`：`resting()` 在文件传输开着时始终返回 `mtp,adb`（不再给裸 `mtp`）；
  新增 `adbd(on, timeout)`，`set_adb()` 写盘后只用 `ctl.start/stop adbd` 开关 adb 那一半；
  `set()` 里「带 adb 就拉起 adbd」只在 ADB 开关开着时生效。
- 依据：真机日志 `the port did not take mtp (adb off): sys.usb.state is Some("none") after 5000 ms`。
- 版本 `11.0.0`。

## 本地 V10 · 两个开关异步切换（2026-12-14）

- `skyward/src/ui.rs`：新增 `switch_port(config, why)`（后台线程 + `Mutex` 串行）；
  `Effect::SetAdb`、`file_transfer(true/false)`、启动时那次 `take_file_transfer` 都改走它，
  不再阻塞界面线程。
- `Transfer::stop()` 切回 `resting()` 而不是写死的 `adb`。
- 版本 `10.0.0`。

## 本地 V9 · 开机后自动把端口重配一次（2026-12-14）

- `skyward-sys/src/usb.rs`：新增 `ensure(timeout)` —— 端口该有 adb 时，`set("none")`
  再 `set(resting())`，逼电脑重新枚举；三行日志说明重配前后 `sys.usb.state` 与 `init.svc.adbd`。
- `skyward/src/main.rs`：`brought up in … s` 之后起一个线程，等 1.5 s 调一次 `ensure`。
- 依据：真机反馈「刷入新镜像后要关一下 ADB 再打开才会连上；以前刷完会自动连」。
- 版本 `9.0.0`。

## 本地 V8 · adb 回不来与 MTP 断线（2026-12-14）

- `skyward-sys/src/usb.rs`：`set()` 在配置含 `adb` 时确认 `init.svc.adbd` 为 `running`，
  否则 `ctl.start adbd` 并等（超时即报错）。
- `skyward-mtp/src/service.rs`：`Ended::Disconnected` 后若 `resting()` 仍含 `mtp`，
  主动 `switch` 接回，最多连续三次；每次接回写一行 `mtp: the port is taken back to …`。
- 依据：真机反馈（关掉 adb 打不回来、MTP 传一半断）与 `recovery.log`
  （`4.537 mtp: the computer let the function go` 之后直到 88 s 才再 `configured`）。
- 版本 `8.0.0`。

## 本地 V7 · 校时用自己的 DNS（2026-12-14）

- `skyward/src/ntp.rs`：`sync(servers, dns)` 先用 `skyward_net::dns::lookup` 解析主机名，
  再按 IP 发 SNTP；解析不出来才退回按名字问。
- `skyward/src/wlan.rs`：`sync_clock_once(dns)` 带上当下网络自己的 DNS 服务器。
- 依据：V6 真机 `recovery.log` 的 `17.494 reaches the internet` 与 `25.498 ... No address
  associated with hostname`。
- 版本 `7.0.0`。

## 本地 V6 · ADB 开关与端口切换（2026-12-14）

- `skyward-sys/src/usb.rs`：`set_adb()` 挂 `/metadata` 可写→写→挂回只读；失败回滚内存开关。
- `skyward-sys/src/usb.rs`：`switch()` 在 `sys.usb.state` 已是目标配置时直接返回，
  不再走 `none` 造成一次多余的重新枚举。
- 依据：真机截图（`Read-only file system (os error 30)`）与 `recovery.log`
  （`35.5 mtp: the computer let the function go`，其后无 `configured`）。
- 版本 `6.0.0`。

## 本地 V5 · 真机日志驱动的修正（2026-12-14）

- `skyward/src/wlan.rs`：`sync_clock_once()` 不再在 DHCP 绑定那一刻调用，改到
  `reached()` 判定 `Reach::Online` 时调用；内部三次重试、每次间隔 4 秒；成功时写
  `clock set from the network: … ms, try n`，三次都不成才写原来那行失败日志。
- 依据：`recovery.log` 17.59 s 的 DNS 解析失败与 17.73 s 的「网络已通」之间只差 0.14 s。
- 版本 `5.0.0`。

## 本地 V4 · 日志导出页补齐四项（2026-12-14）

- `skyward-ui`：`state.logs` 由 `[bool; 2]` 变成 `[bool; 4]`；`Effect::ExportLogs`
  多带 `system` 与 `last_start`；导出页多两行（Logcat、上次开机的记录），四行各自打勾；
  页脚补上 `device.txt` 的说明。
- `skyward-ui/settings.rs`：`LOGS` 由 `["recovery","kernel"]` 扩成四项；
  老设置文件里没有新名字时，新两项按开着读，升级后不会平白少两份。
- `skyward/src/ui.rs`：`export_logs` 按四个开关各写各的；`logcat()` 走
  `/system/bin/logcat -d -b main,system,crash -v threadtime -v year -v zone`；
  pstore 只在勾了「上次开机的记录」时挂载并带走。
- 版本 `4.0.0`。

## 本地 V3 · 日志导出补齐（2026-12-14）

对齐上游 0.6.0 那条「导出 logcat、上次启动内核留的记录、这台机已知的信息」。

**日志**

- `skyward-info`：新增 `REPORTED_PROPS`（31 条，不含序列号一类能区分同型号不同台机的属性）、
  `reported_props()`（再并上 `init.svc.*` 服务状态）、`DeviceInfo::report()`、
  `PSTORE` 与 `kept_records()`。
- `skyward/src/ui.rs`：`export_logs` 现在多写 `device.txt`，把 `pstore/` 里内核跨上次重启留的
  记录原样带走（只读挂载，挂不上就跳过并写内核日志），并把 `live/logcat.log` 一起放进导出目录。
- `skyward/src/live.rs`：zip 那条导出同样多一份 `device.txt`。

**版本**

- `Cargo.toml` `3.0.0`，产物 `skyward-V3-XiaoMi17ProMax.img`。

**还没进这一版**（按上游 0.6.0/0.6.1 的提交逐条对照）

| 待做 | 上游提交 | 落点 |
|---|---|---|
| 备份起名与备注、读不出来跳过、Media 分块、恢复跨槽提示 | `9110ad6` `588922b` `39a92f7` | `skyward-backup`（FORMAT 2/3、`Part::Media`、`Manifest.android/unread`）+ `skyward/src/backup.rs` + 备份页 |
| 安装电量门槛、分区剩余空间、无文件名选分区、拒绝别机型镜像 | `d4a5929` `89a1b09` `e11a570` `1e0a989` | `skyward-install`（`LowCharge` / `low_charge_now`）+ `skyward/src/ui.rs` + `skyward-ui/src/app/install.rs` |
| 恢复出厂重做（两种模式 + 占用预览） | `ea3d5c7` `b4fcf7a` | 新增 `skyward/src/reset.rs` + `wipe.rs` + 清除页 |
| 断网等待并续传 | `3d4d10d` | `skyward-net/src/download.rs` + `updates.rs` |
| 安全硬件降级说明与等待计数 | `548b607` | `skyward/src/decrypt.rs` + `skyward-ui/src/app/decrypt.rs` |
| 多指输入、光标落点、编辑器（撤销/选区/查找替换/行号）、宽屏分栏、亮度刻度 | `1e21eca` `5ff1679` `6d339d4` `baeec0e` | `skyward-ui`：`app/typing.rs`、`app/editing.rs`、`editor/`、`line.rs`、`slots.rs`、`app/split.rs`、`app/brightness.rs` |

这一批都要动 `crates/skyward-ui` 的页面层，而本仓库的 UI 是从另一条线演进过来的
（`pages.rs` 8790 行 vs 上游 3528 行），不是逐字 diff 能合的，得一项一项搬。

## 本地 V2 · 版本号走到 2.0.0（2026-12-14）

按 `main` 这一套源码重出一版，功能与 V1 相同，改的是版本号与产物名。

**版本**

- `Cargo.toml` `1.0.0` → `2.0.0`，`Cargo.lock` 各 workspace 成员跟着走。
- 产物 `skyward-V2-XiaoMi17ProMax.img`，CI 的 `NAME` 同步。
- 底座、HAL 补丁层、设备配置、`docs/使用.md` 一字未动。

**未并入**

- 上游 v0.6.1 的移植还在 `port-upstream-0.6.1` 分支上，当前 86 处编译不过
  （`crates/skyward/src` 的 `ui.rs` / `input.rs` / `backup.rs` / `updates.rs` 等仍按旧
  crate API 调用移植后的 `skyward-ui` / `skyward-backup` / `skyward-install`）。
  收干净之后作为 V3。

## 本地 V1 · 整理后的第一版（2026-12-12）

仓库重做：只留这一台机的源码、配置、HAL 层与底座，构建与发布各一条路。

**仓库**

- 设备配置只留 `devices/popsicle.toml`；其它机型的配置、HAL 补丁层、原厂底座全部移出。
- 构建只出这一台：`scripts/local_build.py` 不再拼多机型配置，镜像里只有 `popsicle.toml`。
- CI 去掉两版品牌、两套产物的分支：一次构建一个 `skyward-V<N>-XiaoMi17ProMax.img`。
- 品牌三串（首页大字、wordmark、署名）固定为 `Skyward`，本机与 CI 出的字一致。
- 文档按「一台机一条线」重写：README、`docs/BUILD.md`、`docs/使用.md`、`AGENTS.md`。

**镜像**

- 底座：官方 `OS4.0.10.0.XPBCNXM` 的 recovery 分区（`stock/popsicle.img`）。
- 功能与 `V36` 一致：双系统、安装系统（自写 applier）、备份恢复、分区 / 模块 / 应用管理、
  解密 data、双面板触控、震动、录屏、文件管理与局域网页传、ADB 开关、控制中心、
  首页编排与布局导入导出、26 键拼音、检查更新。
- 滑杆两端不再有黑直角，拖亮度不闪（`V35` / `V36` 的两处修法一并进来）。

**版本号从此重新开始**：`Cargo.toml` `1.0.0`、tag `V1`、产物 `skyward-V1-XiaoMi17ProMax.img`。
