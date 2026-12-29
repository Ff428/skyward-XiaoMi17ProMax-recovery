# Skyward · 小米 17 Pro Max 的第三方 recovery

只做一台机：小米 17 Pro Max（`popsicle`，双槽 A/B）。Rust 写的；源码、设备配置、HAL
补丁层、构建脚本都在这一个仓库里 —— 一条命令出包，同树同机逐字节可复现。

| 项 | 值 |
|---|---|
| 机型 | 小米 17 Pro Max（`popsicle`） |
| 底座 | 官方 `OS4.0.10.0.XPBCNXM` 的 recovery 分区（取自手机自己的分区） |
| 镜像 | `skyward-V6.2.1-XiaoMi17ProMax.img`，裸 100 MiB |
| 版本 | 对外 `V6.2.1`（Cargo `6.2.1`），按 `V7` … 迭代；`V<N>` 对应 `<N>.0.0`，修订版 `V<N>.<M>` 对应 `<N>.<M>.0` |
| 许可 | AGPL-3.0（上游 Skyward 的许可声明原样保留） |

基线是 [kirklin/skyward](https://github.com/kirklin/skyward)，
[mariusarva/skyward-pudding](https://github.com/mariusarva/skyward-pudding) 的功能已并入。
此后本仓库独立演进，不再同步上游。

## 能做什么

| 功能 | 说明 |
|---|---|
| 双系统 | 主系统之外再装一套，启动时选；第二系统的第一个程序静态链接，不依赖任何库 |
| 安装系统 | 自写 payload applier：多线程解 xz / bz2 直写目标槽、并行读回校验、同会话补 root；支持 super 逻辑分区与稀疏镜像 |
| 安装门槛 | 写第一个字节前把整包扫一遍，差量包、块大小不符、分区装不下都在这里判掉，写不了的交给 `update_engine` 并说明原因 |
| 备份与恢复 | 按分区备份到内部存储或 U 盘，恢复时校验 |
| 分区管理 | 挂载、擦写、格式化，逻辑分区单独一页 |
| 模块与应用 | 从 `vendor_boot` / `vendor_dlkm` / `vendor` / `system_dlkm` 取模块；系统应用停用 / 启用 |
| 解密 data | 原厂 ramdisk 缺的 HAL（`qseecomd`、keymint、gatekeeper、weaver、secure element、boot service）由补丁层补进镜像，出厂密码 / 图案 / PIN 都能解 |
| 触控与震动 | 双面板按分辨率打分选屏；cs40l26 用 `FF_SINE` 的 BUZZGEN 发周期波，强度可调 |
| 录屏 | H.264 Baseline + MP4，分辨率 / 画质 / 帧率各几档，定速出帧，计时胶囊可拖动 |
| 文件与传输 | 文件管理（新建、多选、合并文件夹）、U 盘、局域网页传文件、ADB 开关 |
| 界面 | 双主题：经典 / Madrid 皮肤即时切换（Madrid 含仪表盘首页、行动卡与工具格可编辑、四套底色、八强调色、自动夜间、内置壁纸、安装页 v2 与进度环）；经典首页 31 条入口可分组改名；控制中心磁贴任选；整套摆法导出 / 导入 `layout-*.json` |
| 输入法 | 中文 26 键打拼音（候选条一页 3 条），英文 26 键小写直落、Shift 一次性大写、双击 Shift 锁定大写（锁屏混合密码与 WLAN 密码同样能打大写）；密码、网址这类页不收汉字 |
| 出包 | `scripts/local_build.py` 一条命令跑完编译、补 HAL、打包、AVB、四项自检、算摘要 |

## 下载与刷入

到 [Releases](../../releases) 下 `.img` 与 `SHA256SUMS`，校验后：

```sh
adb reboot bootloader
fastboot flash recovery_a skyward-V6.2.1-XiaoMi17ProMax.img
fastboot flash recovery_b skyward-V6.2.1-XiaoMi17ProMax.img   # 两槽都写：这台机实际从 _b 起
fastboot reboot recovery
```

- 需要已解锁 BL；只动 `recovery_<slot>`，`boot` / `init_boot` 不碰
- 出问题刷回原厂 recovery 即可恢复
- recovery 里的「检查更新」问的是本仓库的 `V*` Release，下裸 `.img`，校验 SHA-256 后写两个槽

## 校验

Release 里的 `.img` 是 104857600 字节（100 MiB）：

```sh
sha256sum -c SHA256SUMS
```

同一棵树、同一台机器重出逐字节相同；本机与 CI 的工具链不同，字节会有差异、功能一致。
要 zip（给只吃 zip 的刷机工具）自己压，内容就是那个 img：

```sh
zip -9 -j skyward-V6.2.1-XiaoMi17ProMax.zip skyward-V6.2.1-XiaoMi17ProMax.img
```

## 从源码构建

```sh
rustup target add aarch64-linux-android        # Rust 1.100.0，由 rust-toolchain.toml 钉死
python scripts/local_build.py --deliver        # 出 out/skyward-V6.2.1-XiaoMi17ProMax.img，并复制到 ../output
```

- 需要：Rust 1.100.0、Android NDK r29、mingw 的 `dlltool.exe`、`lz4`（Python 包）。细节见 [docs/BUILD.md](docs/BUILD.md)
- CI：推 `main` 只做编译自检；打 `V*` 标签才出镜像并发布 Release（[.github/workflows/build.yml](.github/workflows/build.yml)）
- 新出一版要一起改四处：`Cargo.toml` 的 `version`、workflow 里的 `NAME`、`docs/whats-new.md`、`docs/CHANGELOG.md`，再 `cargo update --offline --workspace`

## 仓库结构

| 目录 | 内容 |
|---|---|
| `crates/` | 24 个 workspace 成员。主程序 `skyward`、界面与输入法 `skyward-ui`、打包器 `skyward-pack`、applier `skyward-install`，其余是分区 / AVB / 解密 / 备份 / 网络这些系统层 |
| `devices/` | `popsicle.toml`：这一台的设备配置（分区、服务、触控、马达、备份范围、底座版本） |
| `resources/` | `fonts/`（MiSansVF、KirkMono、两种 emoji）、`popsicle/recovery-hal.zip`（原厂 ramdisk 缺的 HAL 层） |
| `stock/` | `popsicle.img`：这台机原厂 recovery 分区（100 MiB），打包的底座 |
| `scripts/` | 出包与运维：`local_build.py`、`augment_stock.py`、`check_build.py`、`bump_stock.py`、`push.py` 等 |
| `third_party/` `vendor/` | AOSP 拼音引擎、二维码生成器 |
| `docs/` | [BUILD.md](docs/BUILD.md) 构建与打包、[使用.md](docs/使用.md) 刷入与各项功能、[CHANGELOG.md](docs/CHANGELOG.md) 版本记录 |

## 文档

| 想知道 | 看 |
|---|---|
| 怎么刷、怎么解密、录屏与充电怎么用 | [docs/使用.md](docs/使用.md) |
| 怎么编、怎么打包、AVB 怎么算、底座怎么升级 | [docs/BUILD.md](docs/BUILD.md) |
| 最新一版改了什么 | [docs/whats-new.md](docs/whats-new.md) |
| 每一版改了什么 | [docs/CHANGELOG.md](docs/CHANGELOG.md) |
| 接手这个仓库要先知道的事 | [AGENTS.md](AGENTS.md) |

## 出处

- 本体：[kirklin/skyward](https://github.com/kirklin/skyward)（GPL-3.0）
- 功能补丁：[mariusarva/skyward-pudding](https://github.com/mariusarva/skyward-pudding)
- 早期镜像与解密记录：[mariusarva/skyward-popsicle](https://github.com/mariusarva/skyward-popsicle)

许可证：[AGPL-3.0](LICENSE)。
