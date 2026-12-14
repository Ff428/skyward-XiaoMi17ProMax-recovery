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
