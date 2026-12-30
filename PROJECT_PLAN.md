# TransGUI-RS 项目计划书（供 Antigravity IDE 编译开发）

> 基于 `transmission-remote-gui/transgui` 全功能重构，参考 `shadijhade/glint` 的 **Pure Rust + GPUI** 分层架构与性能理念，打造面向 Windows 的现代原生 Transmission 远程客户端。

## 1. 项目定位与目标

* **项目名称**：`transgui-rs`

* **目标平台**：Windows 10/11（优先），架构预留 macOS / Linux 跨平台扩展能力

* **技术栈**：Rust Stable + **GPUI**（Direct3D 11 + DirectWrite + Win32 原生渲染）+ `tokio` + `reqwest` + `serde`

* **核心改进**：

  1. 彻底摆脱 Lazarus/Free Pascal 老年控件，解决大列表卡顿与 UI 陈旧问题。

  2. 原生支持 **3 套成对日/夜皮肤（共 7 个主题预设）**，一键切换且即时生效。

  3. 列表只渲染可视区域（虚拟化滚动），支持上千个种子高频轮询不掉帧。

  4. 密码改用 **Windows Credential Manager** 安全存储，并支持从旧版 `transgui.ini` 一键导入服务器配置与迁移 `GeoIP.dat` / `flags`。

## 2. UI 布局与交互规范（已定稿：方案 A）

保留经典 `transgui` 三段式肌肉记忆，去掉冗余菜单栏与双层工具栏，升级为现代效率工具质感：

```
┌──────────────────────────────────────────────────────────────────────┐
│ [Home ▾]  + Add  ▶ Start  ⏸ Pause  × Remove  ↑↓ Queue  ⚡Limit  ⚙  │
│           [ Search torrents...  Ctrl+K ]    [Theme ▾] ☾  ● Connected │
├──────────────┬───────────────────────────────────────────────────────┤
│ STATUS       │ [图标] 名称  │ 大小 │ 进度条 │ 状态 │ 种子 │ 连接 │ 下/上速 │ ETA │ 分享率 │
│  所有 (21)   │ [↓] ubuntu... │ 4.1G │ ████░  │ 下载 │  42  │  18  │ 482K/24K│ 1h  │  0.05  │
│  下载中 (5)  │ [↑] debian... │ 217M │ █████  │ 做种 │  0   │  16  │  0 /120K│ ∞   │  1.84  │
│  做种中 (16) │ ...（虚拟化列表，支持列宽拖拽/排序/隐藏/自定义）         │
│  活动 (6)    ├───────────────────────────────────────────────────────┤
│  空闲 (15)   │ 常规 │ Tracker │ 连接 │ 文件 │ 统计                     │
│  已停止 (0)  │ ████████████████████████████████████████░░░░  68.4%   │
│  错误 (0)    │ 状态 / 已上传 / 已下载 / 分享率 / Tracker / 保存路径 / Hash │
│              │                                                       │
│ FOLDER       │                                                       │
│  Pt (16)     │                                                       │
│  VV (5)      │                                                       │
│ TRACKERS     │                                                       │
│  t.hdhome... │                                                       │
├──────────────┴───────────────────────────────────────────────────────┤
│ Transmission 4.1.5 · 192.168.1.100 · ↓ 564 KB/s · ↑ 272 KB/s · 36.6G │
│                                        [Ctrl+N] Add  [F5] Refresh    │
└──────────────────────────────────────────────────────────────────────┘

```

### 2.1 必选细节要求

1. **名称列前置任务状态图标（16×16 矢量/SVG 图标）**：

   * 下载中（Downloading）：实心圆底 + 向下箭头 `↓`（`status_downloading` 色）

   * 做种中（Seeding）：实心圆底 + 向上箭头 `↑`（`status_seeding` 色）

   * 校验中（Checking）：圆环刷新/进度指示（`accent_primary` 色）

   * 排队中（Queued Down / Seed）：时钟图标（`status_muted` 色）

   * 已停止/暂停（Stopped）：圆底双竖线或方块（`status_muted` 色）

   * 异常/Tracker 错误（Error）：圆底感叹号 `!`（`status_error` 色）

2. **字体规范**：

   * UI 正文：`Inter`，中文回退 `Segoe UI` / `Microsoft YaHei UI`

   * 等宽数字列（大小、进度百分比、上下速、分享率、ETA、Hash、快捷键帽）：`Geist Mono` 或 `JetBrains Mono`，启用 `tabular-nums` 防止高频刷新时数字抖动。

3. **详情区可拖拽调整高度**，并支持双击行或按 `Space` 切换开始/暂停、`Ctrl+K` 弹出全局搜索/命令面板。

## 3. 主题系统规范（3 套成对皮肤 · 7 个预设）

在 `crates/ui-kit/src/theme.rs` 中定义统一的 `ThemeTokens` 结构体，通过设置页或顶部主题按钮实时切换（保存至本地配置文件）。

### 皮肤 1（默认组）：Raycast Coral / Linear ⇄ Coral Daylight

| Token | Linear（默认暗黑 A） | Raycast Coral（默认暗黑 B） | Coral Daylight（配套浅色） | 
| ----- | ----- | ----- | ----- | 
| `bg_canvas` | `#08090A` | `#111113` | `#F5F5F7` | 
| `bg_surface` | `#141517` | `#1C1C22` | `#FFFFFF` | 
| `border_subtle` | `#26272B` | `#2E2E38` | `#E4E4EA` | 
| `text_primary` | `#F3F4F6` | `#F5F5F7` | `#18181B` | 
| `text_muted` | `#8A8F98` | `#90909A` | `#6B7280` | 
| `accent_primary` | `#5E6AD2`（靛蓝） | `#FF6363`（珊瑚红） | `#E84C4C`（珊瑚红） | 
| `status_downloading` | `#5E6AD2` | `#FF6363` / `#60A5FA` | `#3B82F6` | 
| `status_seeding` | `#34A877` | `#2FBF84` | `#10B981` | 
| `status_error` | `#E5484D` | `#FF4D4F` | `#DC2626` | 
| `ambient_glow` | 极微弱靛蓝顶边光 | 顶部微弱珊瑚红晕 | 无（纯净纸感） | 

### 皮肤 2（第二套）：Kyoto Dusk ⇄ Notion

| Token | Kyoto Dusk（暗黑 · 青瓷暮蓝） | Notion（浅色 · 温润暖灰） | 
| ----- | ----- | ----- | 
| `bg_canvas` | `#0A0D0E` | `#F7F6F3` | 
| `bg_surface` | `#131B22` | `#FFFFFF` | 
| `border_subtle` | `#2B3A48` | `#E9E9E6` | 
| `text_primary` | `#E8D5B8`（灯笼暖米） | `#37352F`（暖墨） | 
| `text_muted` | `#7E8F99` | `#787774` | 
| `accent_primary` | `#5B8A85`（青瓷） | `#2383E2`（钴蓝） | 
| `status_downloading` | `#5B8A85` | `#2383E2` | 
| `status_seeding` | `#4E9A84` | `#2F9E66` | 
| `status_error` | `#D16B6B` | `#D44C47` | 
| `ambient_glow` | 暮蓝 `#273852` 渐变氛围 | 无 | 

### 皮肤 3（第三套）：Keynote Solar ⇄ Solar Daylight

| Token | Keynote Solar（暗黑 · 暖金落日橙） | Solar Daylight（浅色 · 暖金晨光） | 
| ----- | ----- | ----- | 
| `bg_canvas` | `#08080B` | `#FBF8F3` | 
| `bg_surface` | `#141824` | `#FFFFFF` | 
| `border_subtle` | `#2B334D` | `#EAE2D6` | 
| `text_primary` | `#F4D5A6`（暖金） | `#1F1A17`（暖褐黑） | 
| `text_muted` | `#9A8E80` | `#7A6E63` | 
| `accent_primary` | `#D6652E`（落日橙） | `#C95824`（灼橙） | 
| `status_downloading` | `#D6652E` | `#C95824` | 
| `status_seeding` | `#3EA87A` | `#2A9D6F` | 
| `status_error` | `#E05252` | `#C93B3B` | 
| `ambient_glow` | 午夜蓝 `#212D52` + 暖橙余晖 | 顶边极淡暖金晨曦 | 

> **暗黑/浅色切换逻辑**：界面提供两个控制——**皮肤组切换**（`Coral / Linear`、`Kyoto / Notion`、`Solar`）和 **日夜开关按钮**（🌙/☀），在皮肤组内一键切换对应的暗黑/浅色；在默认组下，设置页可指定默认暗黑偏好是 `Linear` 还是 `Raycast Coral`。

## 4. Cargo Workspace 多 Crate 架构（参考 `shadijhade/glint`）

建议项目存放于独立目录（例如 `/downloads/transgui-rs`），避免混入 `C:\Program Files\transgui` 程序运行目录：

```
transgui-rs/
├── Cargo.toml                  # Workspace 根配置
├── assets/
│   ├── icons/                  # 状态图标、工具栏线性 SVG
│   ├── flags/                  # 可从旧安装目录复用国旗图标
│   └── fonts/                  # Inter / Geist Mono（或系统回退）
└── crates/
    ├── core-model/             # 纯数据结构：Torrent, Tracker, Peer, FileEntry, Profile, ThemeId
    ├── rpc-core/               # Transmission JSON-RPC 异步客户端、Bencode 解析、GeoIP 查询
    ├── app-state/              # 状态机、定时轮询调度、筛选/排序/分组、配置持久化与旧 ini 导入
    ├── ui-kit/                 # ThemeTokens、状态图标组件、行内进度条、SearchBar、Keycap、Tabs
    ├── ui-views/               # 顶部工具栏、左侧栏、虚拟化列表、底部 5-Tab 详情区、弹窗、设置页
    └── app/                    # 入口 binary (transgui-rs.exe)、GPUI 启动、托盘、Toast 通知、Win32 集成

```

### 关键依赖建议

* **UI 框架**：`gpui`（Zed Industries 仓库/锁定稳定版本）

* **异步与网络**：`tokio`（multi-thread）、`reqwest`（rustls 或 native-tls，支持 Basic Auth 与代理）、`serde`、`serde_json`、`base64`

* **解析与工具**：`bendy` 或轻量自写 Bencode 解析器、`maxminddb`（及兼容旧版 `GeoIP.dat` 的 fallback）、`chrono`、`directories`、`toml`、`tracing`

* **Windows 平台**：`keyring`（对接 Windows Credential Manager）、`tray-icon`、`winrt-notification`（Toast 通知）、`windows`（协议/文件关联可选）

## 5. Transmission RPC 核心接口映射

| 功能模块 | RPC Method | 说明 | 
| ----- | ----- | ----- | 
| 连接握手 | 任意请求捕获 `409 Conflict` | 自动读取并缓存 `X-Transmission-Session-Id` 后重试 | 
| 会话信息 | `session-get` / `session-set` | 版本号、全局限速、替代速度（乌龟模式）、下载目录 | 
| 统计信息 | `session-stats` / `free-space` | 总上传/下载速度、磁盘剩余空间（状态栏展示） | 
| 种子列表 | `torrent-get`（增量/按需字段） | 列表轮询只请求轻量摘要字段，选中行才拉取 `files` / `peers` / `trackers` | 
| 添加任务 | `torrent-add` | 支持 `.torrent` Base64、磁力链接 `magnet:`、HTTP 种子 URL | 
| 控制操作 | `torrent-start` / `torrent-start-now` / `torrent-stop` / `torrent-verify` / `torrent-reannounce` | 单选/多选批量控制 | 
| 删除/移动 | `torrent-remove` / `torrent-set-location` / `torrent-rename-path` | 可选同时删除本地数据 | 
| 优先级/限速 | `torrent-set` | 文件 `files-wanted` / `files-unwanted` / `priority-*`、单种限速、Tracker 编辑 | 
| 队列管理 | `queue-move-top` / `up` / `down` / `bottom` | 配合顶部上下移按钮与快捷键 | 

## 6. 分阶段开发与验收计划

### Phase 1：基础骨架 + 主题系统 + MVP（第 1 阶段）

* \[ \] 搭建 `Cargo.toml` workspace 与 6 个 crate 骨架，在 Windows 环境跑通 `gpui` 空窗口编译。

* \[ \] 实现 `ui-kit` 主题系统（全部 3 套成对皮肤 / 7 个预设 + 运行时日夜切换）与 6 种任务状态矢量图标。

* \[ \] 实现 `rpc-core`：`X-Transmission-Session-Id` 握手、`session-get/stats`、`free-space`、`torrent-get/start/stop/remove/add`。

* \[ \] 实现方案 A 主界面：统一顶部工具栏、左侧状态/目录/Tracker 筛选栏、虚拟化种子列表（含前置状态图标 + 等宽数字 + 排序）、底部状态栏。

* **验收标准**：能连接你的 Transmission `4.1.5` 实例，流畅显示所有种子及状态图标，切换 3 套皮肤无闪烁，完成添加/开始/暂停/删除。

### Phase 2：详情面板与高频工作流（第 2 阶段）

* \[ \] 实现可拖拽高度的底部 5-Tab 详情面板：`常规`、`Tracker`（增删改/手动汇报）、`连接`（Peer + 国旗/GeoIP）、`文件`（树形勾选与优先级）、`统计`（实时速度折线图）。

* \[ \] 实现 `Ctrl+K` 全局模糊搜索与命令面板。

* \[ \] 实现多服务器连接配置管理（密码存入 Windows Credential Manager）及旧版 `transgui.ini` 一键导入。

* \[ \] 实现列显示/隐藏/拖拽宽窄/排序持久化、自定义快捷键。

* **验收标准**：完整覆盖日常 `transgui` 高频操作，无须再切回旧版客户端。

### Phase 3：Windows 桌面集成与打磨（第 3 阶段）

* \[ \] 系统托盘图标（最小化到托盘、右键快捷菜单、全局限速开关）。

* \[ \] 下载完成 Windows Toast 原生通知。

* \[ \] 注册 `.torrent` 文件关联与 `magnet:` 协议处理（支持单实例唤醒）。

* \[ \] Release 构建优化（开启 LTO、关闭多余调试符号）、打包与性能压测（1,000+ 种子滚动与轮询 CPU/内存占用）。

* **验收标准**：冷启动 < 0.5s，常驻内存低，日常替代原版 `transgui.exe`。

## 7. 给 Antigravity IDE 的环境前置清单

编译前请确认本机已安装：

1. **Rust Stable**（建议 `rustup update stable`）

2. **Visual Studio 2022 Build Tools**（勾选 **使用 C++ 的桌面开发** + 最新 **Windows 10/11 SDK**）

3. **Git**（用于拉取 `gpui` 依赖）

4. （可选）从 `C:\Program Files\transgui` 复制 `flags/` 与 `GeoIP.dat` 作为测试资源，**不要直接修改原安装目录**。