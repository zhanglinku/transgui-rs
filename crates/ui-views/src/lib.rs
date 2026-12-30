//! 方案 A（经典三栏现代化）视图模块骨架
//!
//! Antigravity IDE 在启用 `gpui` 后，按以下模块分别实现 GPUI Render：
//! - `toolbar`：服务器下拉、线性操作按钮、Ctrl+K 搜索框、皮肤组下拉、日夜切换、连接状态
//! - `sidebar`：STATUS 计数、FOLDER GROUPS、TRACKERS
//! - `torrent_table`：虚拟化列表（名称前必须渲染 16x16 `StatusIconKind` 图标 + tabular-nums 数字列）
//! - `inspector`：可拖拽高度的 5-Tab 详情区（常规 / Tracker / 连接 / 文件 / 统计）
//! - `statusbar`：Transmission 版本、主机地址、总上下速、可用磁盘空间、快捷键帽

pub const DEFAULT_INSPECTOR_MIN_HEIGHT: f32 = 160.0;
pub const DEFAULT_SIDEBAR_WIDTH: f32 = 216.0;
pub const STATUS_ICON_SIZE_PX: f32 = 16.0;

pub mod i18n;
mod inspector;
mod modals;
mod sidebar;
mod statusbar;
mod text_edit;
mod toolbar;
mod torrent_table;
pub mod window;
pub use window::{ActiveInput, ActiveModal, OpenTorrentItem, TransguiWindow};
