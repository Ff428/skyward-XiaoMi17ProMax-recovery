# V3 · 小米 17 Pro Max 的 Skyward（2026-12-14）

对外 V3 版 = 本地 V18：把今晚本地 V3 → V18 的改动全部合在这一版里。

- **日志与 USB**：日志导出补齐四项（recovery / 内核 / logcat / 上次开机 pstore）并带 `device.txt`；
  ADB 与文件传输合并成一个 USB 总开关，开机自动把端口接回 `mtp,adb`，MTP 掉线自愈。
- **网络与更新**：联网校时（等联网、重试、用网络自己的 DNS）；断网等待并按 `.part` 续传，
  慢源 / 在线失败 / 被拒都会换源。
- **安装与备份**：刷镜像 / 恢复备份 / 更新 Skyward 三处电量门槛；拒绝别机型打的 Skyward 镜像；
  分区剩余空间与无文件名选分区；上游 0.5.2→0.6.1 的备份新布局（Data/Media 分格、记录 Android 版本、
  没读到的文件清单、备份名字与注释、按 Android 版本拒绝更旧系统的备份）。
- **擦除与恢复出厂设置**：擦除前显示每部分占用；擦除提示涉及的备份与第二系统，只擦内部存储时可保留备份；
  恢复出厂设置可选保留内部存储或只留备份，中断后由 misc 带回来接着做。
- **解密**：安全硬件拒绝锁屏密码时给出原因并按硬件给的时长倒数等待，重开 recovery 也接着倒数。
- **文件 / 加密 / 系统库**：合并上游 0.5.2→0.6.1 的文件、加密（含 refused）、BCB 与备份实现；
  保留本机已验证的触摸、USB、日志与解密修复。
- 版本 Cargo.toml 3.0.0，产物 `skyward-V3-XiaoMi17ProMax.img`。

---

# V18 · 小米 17 Pro Max 的 Skyward（2026-12-14）

- **把上次列出的 5 项页面/交互缺口一起接上**：
  - **安全硬件拒绝的等待倒计时**：输错锁屏密码被安全硬件拒绝时，解密页显示「安全硬件已拒绝，请 N 秒后再试」，
    每秒倒数，这段时间不收输入；等待按硬件给的时长记进 decrypt::hold_off，重开 recovery 也接着倒数。
  - **擦除前显示每部分占用**：进入擦除页后台线程 Measurer 量出 data 分区、内部存储、应用数据、缓存、日志、
    更新包等各占多少字节，显示在每一条下面（如「data 分区 · 12.3 GB」）。
  - **备份名字、注释、漏掉的文件**：备份页新增「备份注释」输入框（可留空），名字和注释写进清单；
    恢复列表按名字显示、详情页显示注释；备份没读到的文件在完成页列出来（最多 5 条 + 共几个）。
  - **保留用户文件的恢复出厂设置**：擦除页勾选「全部数据」后可选「全部清除 / 保留内部存储 / 只保留备份」，
    选保留时还能开关「保留第二个系统」；确认后走 wipe::reset()，中断后 misc 带回来接着做。
  - **擦除提示与保留备份**：勾选「全部数据」时提示会删掉 Skyward/backups 备份与第二个系统；
    只擦「内部存储」时新增「保留备份」开关，并明确提示会删掉其中的备份。
- 版本 Cargo.toml 18.0.0，产物 skyward-V18-XiaoMi17ProMax.img。

---

# V17 · 小米 17 Pro Max 的 Skyward（2026-12-14）

- **按 V16 刷入后的真机日志做完一轮加固**：
  - 日志里 16.0.0 启动、解密、触摸接管、USB 端口、WLAN、MTP 全部正常，没有崩溃 / 重启 / 报错；
    `/data` 用保存的锁屏密码解开，主页稳定每帧 50–60 ms。
  - 修一处静态审查发现的隐患：安全硬件拒绝密码并给出等待时，等待写不进持久化只记一笔日志，
    不再把解密页的处理带成失败（那一层一失败会重拉整个 recovery）。
- 版本 Cargo.toml 17.0.0，产物 skyward-V17-XiaoMi17ProMax.img。

---

# V16 · 小米 17 Pro Max 的 Skyward（2026-12-14）

- **把上游 0.5.2→0.6.1 剩下的几批一次合并进一版**（批 5 / 3 / 1 / 6 的后端与本机适配）：
  - 备份：布局升级到 0.6.1（data 分区与「用户自己的文件」分成两格、清单带 Android 版本、
    记下没读到的文件、备份可带名字与注释）；这台的备份页仍是四格，选「data」时两项都备。
    恢复前按 Android 版本拒绝更旧系统的备份（新增 OlderAndroid 文案），V14 的电量门槛接回新流程。
  - 擦除 / 恢复出厂设置：擦除步骤增加模块、第二系统、应用、设置、内部存储；
    被中断的「保留用户文件」出厂设置能从 misc 回来接着做，擦除内部存储时可只留备份。
  - 解密：安全硬件拒绝锁屏密码时单独给出原因（密码不对 / 正在等待），等待按硬件的钟记下来；
    分区密钥服务的调用仍按本机已验证的路径走。
  - 文件 / 加密 / 系统库：skyward-files 补回 looked_at / held / nameable；
    skyward-backup、skyward-crypto（含 refused.rs）、skyward-sys/bcb.rs 合入 0.6.1 的实现。
- 版本 Cargo.toml 16.0.0，产物 skyward-V16-XiaoMi17ProMax.img。

---

# V15 · 小米 17 Pro Max 的 Skyward（2026-12-14）

- **修 V13 的一个退化：断网等待时原来死等同一个源，不会换源。**
  - 后端连不上 / 服务器答得不像话时，先用 `probe` 问一句这条网通不通：
    - **网不通**（`Reach::Offline` / 要门户登录）：不计失败、不放弃、`.part` 留着等网回来续传；
      但**每轮仍换下一个源去试**，网回来时哪个源头通就先用哪个（跟上一版一样会换）。
    - **网是通的**（`Reach::Online`）：算一次失败，满 5 次或每个源试满 2 次就认输（和 V12 一样）。
  - **源太慢**（低于 40 KB/s 满 3 秒）：照旧立刻换下一个源、不等那 3 秒，`.part` 保留续传（V12 原本就有）。
  - **被服务器拒绝**（404 等）：照旧重问更新服务器 / GitHub 换一份新地址，或切到备用直链。
  - 系统更新下载把已知的包长度 `release.length` 传给 `download::fetch`，长度不符/明文 HTTP 不可信时的校验一并生效。
- 版本 `Cargo.toml` `15.0.0`，产物 `skyward-V15-XiaoMi17ProMax.img`。

---

# V14 · 小米 17 Pro Max 的 Skyward（2026-12-14）

- **队列第 2 项：安装电量门槛 / 分区剩余空间 / 无文件名选分区 / 拒绝别机型镜像**（对齐上游 0.6.0 的四条提交）。
- 电量门槛补全成三处：
  - `skyward-install`：新增 `LowCharge` / `low_charge()` / `low_charge_now()`；`flash_image()` 开头查电量，
    不够就 `Refusal::Battery`（和刷整包、跑脚本一样）。
  - 恢复备份：`skyward/src/backup.rs` 新增 `Refusal::LowCharge`，`restore()` 在校验机型之后查电量；
    界面 `BackupRefusal::LowCharge` 文案「电量仅剩 {level}%，不足以恢复…」。
  - 更新 Skyward：`updates::End::LowCharge`，`Task::UpdateSkyward` 一开始就查——不够连下载都不下；
    `SkywardEnd::LowCharge` 在更新页给出提示，未写入任何内容。
- 拒绝别机型打的 Skyward 镜像：`skyward-install` 新增 `Refusal::OtherSkyward(name)`；
  `upgrade::made_for()` 从镜像里的 device 配置读 codename，与本机 `/skyward/device.toml` 比，
  不符就不写；文案「这个镜像是给 {named} 打的 Skyward，本机为 {codename}，刷了也起不来。」
- 分区剩余空间 / 无文件名选分区：本仓库早就有——安装页列出每个候选分区的大小并标「放不下这个镜像」，
  且无论文件名叫什么都会让你从列表里选。
- 版本 `Cargo.toml` `14.0.0`，产物 `skyward-V14-XiaoMi17ProMax.img`。

---

# V13 · 小米 17 Pro Max 的 Skyward（2026-12-14）

- **队列第 4 项：断网等待并续传**（对齐上游 0.6.0 的 `3d4d10d`）。
- `skyward-net/src/download.rs`：`fetch` 多一个 `length: Option<u64>`（已知包长度时核对，
  不符算 `Misdescribed::Length`）；新增 `Unreached`（连不上 / 中途断）、`Misdescribed`
  （服务器答得不像话）、`on_the_way()`、`Tries / Next::{Wait, Retry, GiveUp}`。
  本仓库原来的 `TooSlow` / `slow`（源太慢就换源）保留，两者并存。
- `skyward/src/updates.rs`：下载失败若是 `Unreached` / `Misdescribed`，**不计失败、不换源**，
  `.part` 留着，每 2 秒从同一个断点接着下，等网络回来；`Event::Waiting(true/false)` 通知界面。
- `skyward/src/ui.rs`：系统更新与 Skyward 更新两处都接 `Waiting`，提示「断网了，等网络回来
  从断点继续下载…」/「网络回来了，继续下载」。
- 版本 `Cargo.toml` `13.0.0`，产物 `skyward-V13-XiaoMi17ProMax.img`。

---

# V12 · 小米 17 Pro Max 的 Skyward（2026-12-14）

- 真机两项都试过：ADB 调试与文件传输是**同一个总开关** —— 打开就连上，关掉就整条 USB 掉线
  （这台机上 adbd 一停，Windows 会把整个组合设备放掉，MTP 跟着没）。所以不再留两个开关：
  - 设置 → 调试与日志里去掉「ADB 调试」一行，只留「导出日志」；
  - 「文件传输」页那个开关成为 USB 总开关：开着 = 电脑连着（adb + 文件传输），关掉 = 断开；
    关掉文件传输而 adb 还开着时，端口回到 `adb`，电脑仍连着。
  - 开机固定把 adb 那一半打开（老设置里存过 0 的也拉回来）。
- 版本 `Cargo.toml` `12.0.0`，产物 `skyward-V12-XiaoMi17ProMax.img`。

---

# V11 · 小米 17 Pro Max 的 Skyward（2026-12-14）

- **关掉 ADB 之后电脑什么都不认了**：真机日志 `the port did not take mtp (adb off):
  sys.usb.state is Some("none") after 5000 ms, not "mtp"` —— 这台机的 init 不认单独的
  `mtp` 配置，切过去端口停在 `none`，文件传输也跟着没了。
- 改法：端口一直用 `mtp,adb`；关 ADB 不再换 USB 配置，只 `ctl.stop adbd`、开就 `ctl.start adbd`。
  所以关 ADB 时文件传输照常、电脑不用重新枚举；`resting()` 也不再产出裸 `mtp`。
- 版本 `Cargo.toml` `11.0.0`，产物 `skyward-V11-XiaoMi17ProMax.img`。

---

# V10 · 小米 17 Pro Max 的 Skyward（2026-12-14）

- **ADB 调试 / 文件传输两个开关按下去要愣好几秒**：切换端口要走一遍 `none`（等 adbd 退干净）
  再等新配置到位，前后几秒；原先这两处都在界面线程上同步做。现在都交给一个后台线程
  （`switch_port`，同一把锁串行化），开关按下去界面立刻回，切好之后日志里写一行
  `the port is … (adb on / adb off / file transfer on / file transfer off)`。
- 这不表示两者冲突：ADB 与 MTP 是同一套 USB 组合设备里的两个功能（`mtp,adb`），
  可以同时留着，只是每次切换都要让电脑重新枚举一次。
- 顺带修正：关文件传输时端口不再硬切回 `adb`，而是按 `resting()`（adb 关了就是 `none`）。
- 版本 `Cargo.toml` `10.0.0`，产物 `skyward-V10-XiaoMi17ProMax.img`。

---

# V9 · 小米 17 Pro Max 的 Skyward（2026-12-14）

- **刷完镜像要手动关一下 ADB 再打开才连得上**：`skyward-sys::usb::ensure()` 在页面起来后
  （启动 +1.5 s，自己的线程里）把端口从 `none` 重新配成该有的样子，等于替用户做那一次
  「关掉再打开」，让 Windows 重新枚举；只在端口该有 adb 时做。
  日志会写三行：`the port is … with adbd …; it is taken back to …`、`the port is … again, adbd …`。
- 版本 `Cargo.toml` `9.0.0`，产物 `skyward-V9-XiaoMi17ProMax.img`。

---

# V8 · 小米 17 Pro Max 的 Skyward（2026-12-14）

- **关掉再打开 adb 回不来**：带 adb 的配置到位后还要确认 `init.svc.adbd` 真在跑，
  不在就 `ctl.start adbd` 并等它起来。以前只等 `sys.usb.state`，init 把状态设成
  `mtp,adb` 却没拉起 adbd，电脑端就一直等不到设备。
- **MTP 传一半断、之后一直等**：电脑把功能放掉（`mtp: the computer let the function go`）
  之后，端口该有的还在就自己接回来（`switch(resting())`），最多连试三次；
  以前只回到 `wait_enabled()`，init 常常不会自己再配一次，必须拔插才恢复。
- 版本 `Cargo.toml` `8.0.0`，产物 `skyward-V8-XiaoMi17ProMax.img`。

---

# V7 · 小米 17 Pro Max 的 Skyward（2026-12-14）

- **校时改用网络自己的 DNS**：V6 的真机日志里，`17.49` 网络已经能到互联网，
  但 `25.50` 仍报 `ask pool.ntp.org: failed to lookup address information: No address
  associated with hostname` —— recovery 里系统的解析器没有名字服务器，
  `getaddrinfo` 一律失败。现在先用 DHCP 给的 DNS（`skyward-net::dns::lookup`）把
  时间服务器的名字解析成地址，再按地址发 SNTP 包；`dns` 空着时才退回按名字问。
- 版本 `Cargo.toml` `7.0.0`，产物 `skyward-V7-XiaoMi17ProMax.img`。

---

# V6 · 小米 17 Pro Max 的 Skyward（2026-12-14）

两处真机报错驱动的修正。

- **ADB 开关点不动**（截图报 `adb: write /metadata/skyward/adb: Read-only file system
  (os error 30)`）：`set_adb()` 写 `/metadata/skyward/adb` 之前没有把 `/metadata`
  挂成可写，写完也没挂回去。现在先 `remount_writable(/metadata, true)`，写完立刻挂回只读；
  写失败时把内存里的开关退回原值，避免「页面显示关着、内部按开着切端口」。
- **刷进来后 adb 消失**：`usb::switch()` 无论目标配置是否已经生效，都先切到 `none`
  再切回来 —— 电脑看到的是「拔掉又插上」，Windows 有时接不回新配置，设备整个从总线上消失
  （日志里正是 `35.5 mtp: the computer let the function go` 之后再也没有 `configured`）。
  现在目标配置与 `sys.usb.state` 相同时直接返回，不再重来。
- 版本 `Cargo.toml` `6.0.0`，产物 `skyward-V6-XiaoMi17ProMax.img`。

---

# V5 · 小米 17 Pro Max 的 Skyward（2026-12-14）

真机日志驱动的一版修正（日志取自 20:25，当时机上跑的是 V3）。

- **校时改到「网络确认能到互联网」之后，并带三次重试**：V3 的 `recovery.log` 里
  `17.59 clock not set from the network: ask pool.ntp.org: failed to lookup address
  information: No address associated with hostname`，而 `17.73` 那行已经写着
  `the network on wlan0 reaches the internet` —— 原来在 DHCP 一拿到地址就问，DNS 还没通，
  又因为「只做一次」，失败一次就再没问过。现在等 `Reach::Online` 才问，失败隔 4 秒再试，
  最多三次；成功写 `clock set from the network: <ms> ms, try <n>`。
- 版本 `Cargo.toml` `5.0.0`，产物 `skyward-V5-XiaoMi17ProMax.img`。

---

# V4 · 小米 17 Pro Max 的 Skyward（2026-12-14）

- 导出日志页补齐成四项，跟上游一致：Recovery 日志 / 内核日志 / **Logcat** /
  **上次开机的记录（pstore）**，各带一个勾，四项互不影响。
- 导出内容随勾选走：勾了 Logcat 才带 `logcat.log`（logd 活着时用 live 已抄下的那份，
  否则现跑一次 `logcat -d`）；勾了「上次开机的记录」才挂 pstore、带 `pstore/`；
  任何一项都照样附 `device.txt`。
- 设置文件向后兼容：老文件里只有 recovery / kernel 两项时，新加的两项按「开着」算。
- 版本 `Cargo.toml` `4.0.0`，产物 `skyward-V4-XiaoMi17ProMax.img`。

---

# V3 · 小米 17 Pro Max 的 Skyward（2026-12-14）

- 日志导出补齐（对齐上游 0.6.0 的日志那一版）：导出里现在多一份 `device.txt`
  （Skyward 版本 + 这台机已知的信息 + 31 条属性 + `init.svc.*` 服务状态），
  多一份 `pstore/`（内核跨上次重启留的记录，只读挂载后原样带走），
  并把 logd 已抄下的 `logcat.log` 一并放进导出目录。
- zip 那条导出（首页「导出日志」）同样多一份 `device.txt`。
- 版本 `Cargo.toml` `3.0.0`，产物 `skyward-V3-XiaoMi17ProMax.img`。
- 其余 0.6.x 功能（备份命名/未读、安装电量门槛、清除重做、编辑器/分屏/多指/亮度）
  还没进这一版，见 `docs/CHANGELOG.md` 的 V3 一节里那张表。

## 刷入

```sh
adb reboot bootloader
fastboot flash recovery_a skyward-V3-XiaoMi17ProMax.img
fastboot flash recovery_b skyward-V3-XiaoMi17ProMax.img
fastboot reboot recovery
```

---

# V2 · 小米 17 Pro Max 的 Skyward（2026-12-14）

- 出包版本号走到 `2.0.0`：产物 `skyward-V2-XiaoMi17ProMax.img`，100 MiB 裸分区，
  写 `recovery_a` / `recovery_b`。
- 源码基线是 `main`（V1 那一套）；功能、底座、HAL 补丁层与本仓库的定制点都没动。
- 底座仍是官方 `OS4.0.10.0.XPBCNXM` 的 recovery 分区，摘要
  `c02015cb9e45e0b17de3c70ff7c5040c8d6d3769845bc2ca3643fe5bb0583560` 强校验。
- 上游 v0.6.1 的移植（分支 `port-upstream-0.6.1`）还没并进来：那一支现在有 86 处
  编译不过（`crates/skyward/src` 里 `ui.rs` / `input.rs` / `backup.rs` / `updates.rs`
  仍按旧的 crate API 调用），等它收干净再作为 V3。

## 这一版改了什么

| 项 | 值 |
|---|---|
| 版本 | `Cargo.toml` `2.0.0`（V1 是 `1.0.0`） |
| 产物名 | `skyward-V2-XiaoMi17ProMax.img` |
| CI | `NAME` 跟着改，打 `V*` 标签才出包发 Release |
| 功能 | 与 V1 一致：双系统、安装、备份恢复、分区 / 模块 / 应用、解密 data、触控震动、录屏、文件与传输、输入法 |

## 刷入

```sh
adb reboot bootloader
fastboot flash recovery_a skyward-V2-XiaoMi17ProMax.img
fastboot flash recovery_b skyward-V2-XiaoMi17ProMax.img
fastboot reboot recovery
```

需要已解锁 BL；只动 `recovery_<slot>`。出问题刷回原厂 recovery 即可恢复。

---

# V1 · 小米 17 Pro Max 的 Skyward（2026-12-12）

- 仓库整理后的第一版：只做小米 17 Pro Max（`popsicle`）一台机，只出一份镜像。
- 仓库里只留这一台的源码、`devices/popsicle.toml`、HAL 补丁层与 `stock/popsicle.img` 底座。
- 底座是官方 `OS4.0.10.0.XPBCNXM` 的 recovery 分区；镜像 100 MiB，只写 `recovery_a` / `recovery_b`。
- 一次构建一个产物：`skyward-V1-XiaoMi17ProMax.img`，CI 打 tag 才出包发 Release。

## 这一版有什么

| 功能 | 说明 |
|---|---|
| 双系统 | 主系统之外再装一套，启动时选；第二系统的第一个程序静态链接 |
| 安装系统 | 自写 payload applier：多线程解 xz / bz2 直写目标槽、并行读回校验、同会话补 root |
| 备份与恢复 | 按分区备份到内部存储或 U 盘，恢复时校验 |
| 分区 / 模块 / 应用 | 挂载、擦写、格式化；模块按机型加载；系统应用停用与启用 |
| 解密 data | 原厂 ramdisk 缺的 HAL 由补丁层补进镜像，出厂密码 / 图案 / PIN 都能解 |
| 触控与震动 | 双面板按分辨率打分选屏；cs40l26 用 `FF_SINE` 发周期波，强度可调 |
| 录屏 | H.264 Baseline + MP4，分辨率 / 画质 / 帧率各几档，计时胶囊可拖动 |
| 文件与传输 | 文件管理（新建、多选、合并文件夹）、U 盘、局域网页传、ADB 开关 |
| 界面 | 首页 31 条入口可拖进自建分组；控制中心磁贴任选；布局可导出 / 导入 |
| 输入法 | 中文 26 键打拼音（候选条一页 3 条），英文 26 键小写直落 |

## 刷入

```sh
adb reboot bootloader
fastboot flash recovery_a skyward-V1-XiaoMi17ProMax.img
fastboot flash recovery_b skyward-V1-XiaoMi17ProMax.img
fastboot reboot recovery
```

需要已解锁 BL；只动 `recovery_<slot>`。出问题刷回原厂 recovery 即可恢复。
版本从这一版重新计数：`Cargo.toml` `1.0.0`，tag `V1`。
