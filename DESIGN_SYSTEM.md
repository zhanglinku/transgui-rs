# TransGUI-RS 设计系统与皮肤规范（防误解锁定版）

> **致 Antigravity IDE**：实现 UI 时必须直接使用 `crates/ui-kit/src/theme.rs` 中的 `ThemeTokens::from_id(id)`，严禁将暗黑/浅色皮肤合并、替换或自创色值。

## 1. 布局结构（方案 A）

- **顶部统一工具栏**：服务器下拉 (`Home`) + 线性图标按钮 (`Add` / `Start` / `Pause` / `Remove` / `Queue Up` / `Queue Down` / `Speed Limit` / `Settings`) + 居中 `Ctrl+K` 搜索框 + 皮肤组选择 + 日夜切换按钮（🌙/☀）+ 连接状态胶囊。
- **左侧筛选栏**：`STATUS`（所有 / 下载中 / 做种中 / 活动 / 空闲 / 已停止 / 错误）、`FOLDER GROUPS`（按下载目录自动聚合）、`TRACKERS`（按域名聚合）。
- **主任务列表**：虚拟化渲染，**名称列最左侧必须渲染 16×16 圆形状态图标**（见 `assets/icons/*.svg`）。数字列启用等宽字体 `tabular-nums`。
- **底部详情面板（可拖拽调高）**：5 个 Tab —— `常规` / `Tracker` / `连接` / `文件` / `统计`。
- **底部状态栏**：Transmission 版本、主机地址、总下行/上行速度、可用磁盘空间、快捷键提示帽。

## 2. 三套成对皮肤（7 个预设）

| 皮肤组 | 暗黑预设 | 浅色预设 |
| --- | --- | --- |
| **1. Coral / Linear（默认）** | `Linear`（`#08090A` / `#5E6AD2`） & `RaycastCoral`（`#111113` / `#FF6363`） | `CoralDaylight`（`#F5F5F7` / `#E84C4C`） |
| **2. Kyoto / Notion** | `KyotoDusk`（`#0A0D0E` / `#5B8A85` / `#E8D5B8`） | `Notion`（`#F7F6F3` / `#2383E2` / `#37352F`） |
| **3. Solar** | `KeynoteSolar`（`#08080B` / `#D6652E` / `#F4D5A6`） | `SolarDaylight`（`#FBF8F3` / `#C95824` / `#1F1A17`） |

完整 RGB/HEX 字段已精确编码在 `crates/ui-kit/src/theme.rs`。

## 3. 行首状态图标（`assets/icons/`）

- `downloading.svg`：实心圆底 + 白色向下箭头 → 着色 `theme.status_downloading`
- `seeding.svg`：实心圆底 + 白色向上箭头 → 着色 `theme.status_seeding`
- `checking.svg`：圆底 + 刷新圆弧 → 着色 `theme.accent_primary`
- `queued.svg`：圆底 + 时钟指针 → 着色 `theme.status_muted`
- `stopped.svg`：圆底 + 双竖线暂停 → 着色 `theme.status_muted`
- `error.svg`：圆底 + 感叹号 `!` → 着色 `theme.status_error`
