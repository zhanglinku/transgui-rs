# TransGUI RS

**TransGUI RS v0.2.0** — a modern, native Transmission client built with pure Rust + GPUI.

**TransGUI RS v0.2.0** — 基于纯 Rust + GPUI 打造的现代原生 Transmission 远程客户端。

[![Rust](https://img.shields.io/badge/Rust-stable-orange?logo=rust)](https://www.rust-lang.org/)
[![GPUI](https://img.shields.io/badge/UI-GPUI-8A2BE2)](https://www.gpui.rs/)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
[![Releases](https://img.shields.io/github/v/release/zhanglinku/transgui-rs)](https://github.com/zhanglinku/transgui-rs/releases)

TransGUI RS is an independent, clean-room reimplementation of the classic Transmission Remote GUI workflow, rendered with a GPU-accelerated native UI and driven directly by the Transmission daemon's public JSON-RPC API. It targets full Transmission 4.x parity.

TransGUI RS 是经典 Transmission Remote GUI 工作流的独立、洁净室（clean-room）重新实现，采用 GPU 加速的原生界面，直接通过 Transmission 守护进程的公开 JSON-RPC API 驱动，目标是与 Transmission 4.x 完全兼容。

## Screenshots / 界面截图

### Light / 浅色

![TransGUI RS light theme](docs/screenshots/light.png)

### Dark / 深色

![TransGUI RS dark theme](docs/screenshots/dark.png)

## Highlights — v0.2.0 Tactile Swiss-Industrial UI / v0.2.0 触感瑞士工业风界面

- **Radial speed dial / 径向速度表盘** — download and upload speeds at a glance, with a tactile, instrument-like dial.
- **5-tile quick dock / 5 格快捷坞** — one-tap access to the most common actions.
- **Floating pill toolbar / 悬浮胶囊工具栏** — a compact, floating toolbar that stays out of the way.
- **Live dual-curve speed chart / 实时双曲线速度图** — download and upload curves drawn live.
- **Scannable torrent table / 易扫读的任务表格** — virtualized rows, status icons, and tabular numerals for fast scanning.
- **7 curated light/dark themes / 7 套精选浅色/深色主题** — paired Light/Dark presets built on a consistent design system.
- **Portable `config.toml` / 便携式 `config.toml`** — all settings live in a single portable configuration file next to the executable.
- **IPv4/IPv6 GeoIP + flags / IPv4/IPv6 GeoIP + 国旗** — peer country lookup with flag icons, supporting online and local hot-update.
- **Full Transmission 4.x parity / 与 Transmission 4.x 完全兼容** — multi-server profiles, `.torrent` & `magnet:` handling, per-file selection, queue and speed-limit controls, full context menus and keyboard shortcuts.

## Features / 功能特性

- **Native GPU-accelerated UI / 原生 GPU 加速界面** — built on GPUI for smooth, high-DPI rendering on Windows, macOS and Linux。
- **7 curated themes / 7 套精选主题** — paired Light/Dark theme presets with a consistent design system。浅色/深色成对的主题预设，遵循统一的设计系统。
- **100% classic Transmission Remote GUI workflow / 100% 经典 Transmission Remote GUI 工作流**:
  - Multi-server connection profiles / 多服务器连接配置。
  - `.torrent` & `magnet:` file association / `.torrent` 与 `magnet:` 文件关联。
  - Atomic Save-As rename when adding torrents / 添加任务时原子化的另存为重命名。
  - Per-file download checklist and wildcard template filter / 按文件下载清单与通配符模板过滤。
  - IPv4/IPv6 GeoIP lookup with country flags, supporting online and local hot-update / IPv4/IPv6 GeoIP 查询与国旗显示，支持在线与本地热更新。
  - Quick speed-limit controls / 快速限速控制。
  - Full context menu and keyboard shortcuts / 完整右键菜单与键盘快捷键。
- **Portable `config.toml` / 便携式 `config.toml`** — all settings live in a single portable configuration file next to the executable。所有设置都保存在可执行文件旁的单个便携配置文件中。

## Download / 下载

Grab the latest release for your platform from the [Releases page](https://github.com/zhanglinku/transgui-rs/releases):

从 [Releases 发布页](https://github.com/zhanglinku/transgui-rs/releases) 获取适用于你平台的最新版本：

| Platform / 平台 | Package / 安装包 |
| --- | --- |
| Windows x64 | `TransGUI-RS-<tag>-windows-x86_64.zip` |
| macOS Apple Silicon | `TransGUI-RS-<tag>-macos-arm64.tar.gz` |
| macOS Intel | `TransGUI-RS-<tag>-macos-x86_64.tar.gz` |
| Linux x64 | `TransGUI-RS-<tag>-linux-x86_64.tar.gz` |

Direct link / 直接下载： <https://github.com/zhanglinku/transgui-rs/releases>

## Build from Source / 从源码构建

Requirements / 构建要求: Rust stable toolchain and, on Windows, the Visual Studio C++ Build Tools。需要 Rust stable 工具链；在 Windows 上还需要 Visual Studio C++ Build Tools。

```sh
cargo build --release --workspace
```

To run the test suite / 运行测试：

```sh
cargo test --release --workspace
```

The binary is produced at `target/release/transgui-rs` (`transgui-rs.exe` on Windows). Run it next to the bundled `assets/` directory (GeoIP database and country flags).

构建产物位于 `target/release/transgui-rs`（Windows 上为 `transgui-rs.exe`）。请将其与内置的 `assets/` 目录（GeoIP 数据库与国旗）放在一起运行。

## Acknowledgements / Project Origin / 致谢与项目来源

- **Transmission Remote GUI** — this project is inspired by the classic [`transmission-remote-gui/transgui`](https://github.com/transmission-remote-gui/transgui) project created by **Yury Sidorov** and continued by its community. TransGUI RS is an independent clean-room reimplementation; no Pascal/Lazarus source code is copied or included here.
  本项目灵感来自经典的 [`transmission-remote-gui/transgui`](https://github.com/transmission-remote-gui/transgui) 项目，该项目由 **Yury Sidorov** 创建并由社区持续维护。TransGUI RS 是独立的洁净室重新实现，未复制或包含任何 Pascal/Lazarus 源代码。
- **Transmission** — "Transmission" is a trademark of the Transmission Project (<https://transmissionbt.com/>). TransGUI RS is an independent third-party client and is not affiliated with or endorsed by the Transmission Project。
  “Transmission”是 Transmission Project（<https://transmissionbt.com/>）的商标。TransGUI RS 是独立的第三方客户端，与 Transmission Project 无隶属或背书关系。
- **MaxMind GeoLite2** — this product includes GeoLite2 data created by MaxMind, available from <https://www.maxmind.com>, distributed under CC BY-SA 4.0.
  本产品包含 MaxMind 提供的 GeoLite2 数据，来源 <https://www.maxmind.com>，以 CC BY-SA 4.0 许可证分发。

See [NOTICE.md](NOTICE.md) for full third-party attributions. 完整的第三方署名请参阅 [NOTICE.md](NOTICE.md)。

## License / 许可证

Released under the MIT License — see [LICENSE](LICENSE) for the full text and [NOTICE.md](NOTICE.md) for third-party notices.

采用 MIT 许可证发布 — 完整文本请参阅 [LICENSE](LICENSE)，第三方声明请参阅 [NOTICE.md](NOTICE.md)。
