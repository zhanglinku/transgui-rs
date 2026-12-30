# TransGUI RS

**A modern, native Transmission client built with pure Rust + GPUI.**

<img width="1322" height="821" alt="image" src="https://github.com/user-attachments/assets/f5c6452f-5f6b-4195-b367-d5267f931695" />
<img width="1322" height="821" alt="image" src="https://github.com/user-attachments/assets/57ebb06c-65e1-4917-be35-98fc17716f43" />
基于 **纯 Rust + GPUI** 打造的现代原生 Transmission 远程客户端。

[![Rust](https://img.shields.io/badge/Rust-stable-orange?logo=rust)](https://www.rust-lang.org/)
[![GPUI](https://img.shields.io/badge/UI-GPUI-8A2BE2)](https://www.gpui.rs/)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
[![Releases](https://img.shields.io/github/v/release/zhanglinku/transgui-rs)](https://github.com/zhanglinku/transgui-rs/releases)

TransGUI RS is an independent, clean-room reimplementation of the classic
Transmission Remote GUI workflow, rendered with a GPU-accelerated native UI and driven
directly by the Transmission daemon's public JSON-RPC API.

## Features

- **Native GPU-accelerated UI** — built on GPUI for smooth, high-DPI rendering on
  Windows, macOS and Linux.
- **7 curated themes** — paired Light/Dark theme presets with a consistent design
  system.
- **100% classic Transmission Remote GUI workflow**:
  - Multi-server connection profiles.
  - `.torrent` & `magnet:` file association.
  - Atomic Save-As rename when adding torrents.
  - Per-file download checklist and wildcard template filter.
  - IPv4/IPv6 GeoIP lookup with country flags, supporting online and local hot-update.
  - Quick speed-limit controls.
  - Full context menu and keyboard shortcuts.
- **Portable `config.toml`** — all settings live in a single portable configuration
  file next to the executable.

## Download

Grab the latest release for your platform from the
[Releases page](https://github.com/zhanglinku/transgui-rs/releases):

| Platform | Package |
| --- | --- |
| Windows x64 | `TransGUI-RS-<tag>-windows-x86_64.zip` |
| macOS Apple Silicon | `TransGUI-RS-<tag>-macos-arm64.tar.gz` |
| macOS Intel | `TransGUI-RS-<tag>-macos-x86_64.tar.gz` |
| Linux x64 | `TransGUI-RS-<tag>-linux-x86_64.tar.gz` |

## Build from Source

Requirements: Rust stable toolchain and, on Windows, the Visual Studio C++ Build Tools.

```sh
cargo build --release --workspace
```

The binary is produced at `target/release/transgui-rs` (`transgui-rs.exe` on Windows).
Run it next to the bundled `assets/` directory (GeoIP database and country flags).

## Acknowledgements / Project Origin

- **Transmission Remote GUI** — this project is inspired by the classic
  [`transmission-remote-gui/transgui`](https://github.com/transmission-remote-gui/transgui)
  project created by **Yury Sidorov** and continued by its community. TransGUI RS is an
  independent clean-room reimplementation; no Pascal/Lazarus source code is copied or
  included here.
- **MaxMind GeoLite2** — this product includes GeoLite2 data created by MaxMind,
  available from <https://www.maxmind.com>, distributed under CC BY-SA 4.0.

See [NOTICE.md](NOTICE.md) for full third-party attributions.

## License

Released under the MIT License — see [LICENSE](LICENSE) for the full text and
[NOTICE.md](NOTICE.md) for third-party notices.
