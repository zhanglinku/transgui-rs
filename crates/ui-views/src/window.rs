//! TransGUI-RS 根窗口：GPUI `TransguiWindow` 状态、Tokio RPC 轮询、
//! 多服务器连接管理器、完整原版 TransGUI 交互与键盘/鼠标事件，以及 Layout A 根 `Render`。
//!
//! 主题相关颜色一律通过 `ThemeTokensExt` 从 `ThemeTokens` 读取，零硬编码颜色。

use std::{cell::RefCell, path::PathBuf, rc::Rc, sync::Arc, time::Duration};

use app_state::torrent_meta::{LocalTorrentPreview, matches_template, parse_torrent_file};
use app_state::{AppConfig, AppState};
use core_model::{
    ColumnConfig, DefaultDarkVariant, ServerProfile, SkinGroup, ThemeId, TorrentStatus,
    UiLanguage,
};
use gpui::{
    Bounds, ContentMask, FocusHandle, Hsla, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, PathPromptOptions, Pixels, Render,
    ShapedLine, SharedString, Styled, TextAlign, TextRun, UniformListScrollHandle, Window,
    WindowControlArea, canvas, div, fill, font, point, px, size,
};
use gpui::prelude::*;
use gpui::Focusable;
use rpc_core::TransmissionClient;
use ui_kit::{
    StatusIconCache, ThemeTokens, ThemeTokensExt, UI_FONT_FAMILY, UiIcon, render_ui_icon,
};

use crate::i18n::tr;
use crate::text_edit::{
    InputLayoutCache, TextEditState, build_display_string, real_to_display_idx, word_range_at,
};
use crate::DEFAULT_INSPECTOR_MIN_HEIGHT;

/// 右键菜单二级子菜单
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextSubmenu {
    Priority,
    Queue,
}

/// 顶部经典主菜单栏分类（对齐原版 Torrent / 查看 / 工具 / 帮助）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopMenu {
    Torrent,
    View,
    Tools,
    Help,
}

/// 当前聚焦的输入框 / 输入目标
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ActiveInput {
    #[default]
    None,
    Search,
    AddUri,
    AddDownloadDir,
    AddTemplate,
    AddSaveAs,
    AddPeerLimit,
    // 多服务器连接管理器
    ConnName,
    ConnHost,
    ConnPort,
    ConnRpcPath,
    ConnUsername,
    ConnPassword,
    ConnProxyHost,
    ConnProxyPort,
    ConnProxyUser,
    ConnProxyPass,
    ConnPathMap,
    ConnDownSpeeds,
    ConnUpSpeeds,
    // 种子操作弹窗
    MoveLocationPath,
    AddTrackerUrl,
    EditTrackerUrl,
    RenameNewName,
    SetLabelsInput,
    // 种子属性弹窗
    PropDownLimit,
    PropUpLimit,
    PropSeedRatio,
    PropSeedIdle,
    PropPeerLimit,
    PropLabels,
    // Transmission 选项
    TxDownloadDir,
    TxIncompleteDir,
    TxSeedRatio,
    TxIdleMinutes,
    TxCacheSizeMb,
    TxPeerPort,
    TxPeerLimitGlobal,
    TxPeerLimitPerTorrent,
    TxSpeedDown,
    TxSpeedUp,
    TxAltDown,
    TxAltUp,
    TxDownloadQueueSize,
    TxSeedQueueSize,
    TxStalledMinutes,
    TxBlocklistUrl,
    // GeoIP 数据库更新弹窗
    GeoIpV4Url,
    GeoIpV6Url,
    // 应用程序选项
    AppPollSeconds,
    AppMinPollSeconds,
    AppMapRemote,
    AppMapLocal,
}

/// 外部传入（命令行打开 .torrent / magnet: 或单实例 IPC 转发）的待添加任务
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenTorrentItem {
    File(PathBuf),
    Uri(String),
}

/// 当前打开的模态框
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ActiveModal {
    #[default]
    None,
    AddTorrent {
        uri: String,
        pending_files: Vec<LocalTorrentPreview>,
        download_dir: String,
        template: String,
        save_as: String,
        start_immediately: bool,
        peer_limit: String,
    },
    RemoveConfirm {
        ids: Vec<i64>,
        name: String,
        delete_local_data: bool,
    },
    MoveLocation {
        ids: Vec<i64>,
        name: String,
        location: String,
        move_data: bool,
    },
    RenameTorrent {
        id: i64,
        old_path: String,
        new_name: String,
    },
    SetLabels {
        ids: Vec<i64>,
        title: String,
        labels: String,
    },
    AddTracker {
        torrent_id: i64,
        url: String,
    },
    EditTracker {
        torrent_id: i64,
        tracker_id: i64,
        url: String,
    },
    TorrentProperties {
        ids: Vec<i64>,
        title: String,
        honors_session_limits: bool,
        download_limited: bool,
        download_limit_kbps: String,
        upload_limited: bool,
        upload_limit_kbps: String,
        /// 0 = Global, 1 = Single, 2 = Unlimited
        seed_ratio_mode: i8,
        seed_ratio_limit: String,
        /// 0 = Global, 1 = Single, 2 = Unlimited
        seed_idle_mode: i8,
        seed_idle_limit: String,
        peer_limit: String,
        /// -1 = Low, 0 = Normal, 1 = High
        bandwidth_priority: i8,
        labels: String,
    },
    ConnectionManager {
        editing_id: Option<String>,
        is_new: bool,
        tab: u8,
        name: String,
        host: String,
        port: String,
        use_https: bool,
        rpc_path: String,
        username: String,
        password: String,
        use_proxy: bool,
        proxy_host: String,
        proxy_port: String,
        proxy_user: String,
        proxy_pass: String,
        path_map_text: String,
        down_speeds: String,
        up_speeds: String,
    },
    SetupColumns,
    GeoIpManager {
        v4_url: String,
        v6_url: String,
        updating: bool,
        status_text: Option<String>,
    },
    About,
    Shortcuts,
    TransmissionOptions {
        tab: u8,
        download_dir: String,
        rename_partial_files: bool,
        incomplete_dir_enabled: bool,
        incomplete_dir: String,
        seed_ratio_limited: bool,
        seed_ratio_limit: String,
        idle_seeding_limit_enabled: bool,
        idle_seeding_limit: String,
        cache_size_mb: String,
        peer_port: String,
        peer_port_random_on_start: bool,
        port_forwarding_enabled: bool,
        dht_enabled: bool,
        pex_enabled: bool,
        lpd_enabled: bool,
        utp_enabled: bool,
        encryption: String,
        peer_limit_global: String,
        peer_limit_per_torrent: String,
        speed_limit_down_enabled: bool,
        speed_limit_down_kbps: String,
        speed_limit_up_enabled: bool,
        speed_limit_up_kbps: String,
        alt_speed_down_kbps: String,
        alt_speed_up_kbps: String,
        download_queue_enabled: bool,
        download_queue_size: String,
        seed_queue_enabled: bool,
        seed_queue_size: String,
        queue_stalled_enabled: bool,
        queue_stalled_minutes: String,
        blocklist_enabled: bool,
        blocklist_url: String,
        blocklist_size: u64,
        blocklist_status: Option<String>,
        port_test_status: Option<String>,
    },
    AppOptions {
        tab: u8,
        poll_seconds: String,
        min_poll_seconds: String,
        use_avg_speed_eta: bool,
        show_add_dialog: bool,
        delete_torrent_after_add: bool,
        watch_clipboard: bool,
        map_remote: String,
        map_local: String,
    },
}

fn format_path_mappings_text(mappings: &[(String, String)]) -> String {
    mappings
        .iter()
        .map(|(r, l)| format!("{}={}", r, l))
        .collect::<Vec<_>>()
        .join("; ")
}

fn parse_path_mappings_text(raw: &str) -> Vec<(String, String)> {
    raw.split([';', '\n', '|'])
        .filter_map(|entry| {
            let trimmed = entry.trim();
            let eq = trimmed.find('=')?;
            let remote = trimmed[..eq].trim().to_string();
            let local = trimmed[eq + 1..].trim().to_string();
            if remote.is_empty() || local.is_empty() {
                None
            } else {
                Some((remote, local))
            }
        })
        .collect()
}

fn format_speeds_csv(speeds: &[u64]) -> String {
    speeds
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

fn parse_speeds_csv(raw: &str, fallback: Vec<u64>) -> Vec<u64> {
    let parsed: Vec<u64> = raw
        .split([',', ';', ' '])
        .filter_map(|s| s.trim().parse::<u64>().ok())
        .filter(|&v| v > 0)
        .collect();
    if parsed.is_empty() {
        fallback
    } else {
        parsed
    }
}

fn connection_modal_from_profile(
    profile: &ServerProfile,
    editing_id: Option<String>,
    is_new: bool,
) -> ActiveModal {
    ActiveModal::ConnectionManager {
        editing_id,
        is_new,
        tab: 0,
        name: profile.name.clone(),
        host: profile.host.clone(),
        port: profile.port.to_string(),
        use_https: profile.use_https,
        rpc_path: profile.rpc_path.clone(),
        username: profile.username.clone().unwrap_or_default(),
        password: profile.password.clone().unwrap_or_default(),
        use_proxy: profile.use_proxy,
        proxy_host: profile.proxy_host.clone(),
        proxy_port: if profile.proxy_port == 0 {
            "8080".to_string()
        } else {
            profile.proxy_port.to_string()
        },
        proxy_user: profile.proxy_username.clone().unwrap_or_default(),
        proxy_pass: profile.proxy_password.clone().unwrap_or_default(),
        path_map_text: format_path_mappings_text(&profile.path_mappings),
        down_speeds: format_speeds_csv(&profile.down_speed_presets_kbps),
        up_speeds: format_speeds_csv(&profile.up_speed_presets_kbps),
    }
}

/// 根窗口状态
pub struct TransguiWindow {
    pub state: AppState,
    pub icon_cache: StatusIconCache,
    pub runtime: Arc<tokio::runtime::Runtime>,
    pub list_scroll_handle: UniformListScrollHandle,
    pub focus_handle: FocusHandle,
    pub active_input: ActiveInput,
    pub modal: ActiveModal,
    pub skin_menu_open: bool,
    pub server_menu_open: bool,
    pub settings_menu_open: bool,
    pub active_top_menu: Option<TopMenu>,
    /// 快捷限速浮层：(鼠标点击坐标, 是否贴底向上展开)
    pub speed_menu: Option<(gpui::Point<Pixels>, bool)>,
    pub show_conn_password: bool,
    pub show_proxy_password: bool,
    /// 全局通用文本输入框光标、鼠标拖选、双击选词、水平滚动与 GPU 排版命中缓存
    pub text_edit: Rc<RefCell<TextEditState>>,
    /// Peers 列表排序列与方向（默认 7=下载速度 降序，与原版一致）
    pub peer_sort_col: u8,
    pub peer_sort_desc: bool,
    pub status_section_open: bool,
    pub folder_section_open: bool,
    pub tracker_section_open: bool,
    pub label_section_open: bool,
    /// 右键种子上下文菜单：(torrent_id, 屏幕坐标)
    pub context_menu: Option<(i64, gpui::Point<Pixels>)>,
    pub context_submenu: Option<ContextSubmenu>,
    pub status_message: Option<String>,
    pub inspector_height: f32,
    pub inspector_drag: Option<(Pixels, f32)>,
    pub is_polling: bool,
    pub last_click_torrent: Option<(i64, std::time::Instant)>,
    /// 轮询代数：每次切换/保存服务器配置后自增，用于丢弃旧配置的在途轮询结果
    pub poll_generation: u64,
    /// 持久化复用的 TransmissionClient（保持 HTTP Keep-Alive 与 Session-Id，避免每次重复 409 握手）
    pub rpc_client: TransmissionClient,
    /// 连续轮询失败次数（防止偶发抖动立刻闪烁 Offline）
    pub consecutive_poll_errors: u32,
    /// 下载/上传速度历史（用于速度曲线图），固定保留最近若干次轮询采样
    pub speed_history: std::collections::VecDeque<(u64, u64)>,
}

impl TransguiWindow {
    /// 构造根窗口状态（兼容无启动参数的默认入口）
    pub fn new(
        runtime: Arc<tokio::runtime::Runtime>,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) -> Self {
        Self::new_with_startup(runtime, Vec::new(), None, window, cx)
    }

    /// 构造根窗口状态，加载配置、处理命令行打开的 `.torrent` / `magnet:` 参数、监听单实例 IPC 并启动后台轮询
    pub fn new_with_startup(
        runtime: Arc<tokio::runtime::Runtime>,
        initial_items: Vec<OpenTorrentItem>,
        ipc_rx: Option<tokio::sync::mpsc::UnboundedReceiver<Vec<OpenTorrentItem>>>,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) -> Self {
        let config = AppConfig::load_or_default();
        let state = AppState::with_config(config);
        let inspector_height = state
            .config
            .inspector_height_px
            .clamp(DEFAULT_INSPECTOR_MIN_HEIGHT, 420.0);

        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);

        let rpc_client = TransmissionClient::from_profile(&state.active_profile());

        let mut this = Self {
            state,
            icon_cache: StatusIconCache::default(),
            runtime,
            list_scroll_handle: UniformListScrollHandle::new(),
            focus_handle,
            active_input: ActiveInput::None,
            modal: ActiveModal::None,
            skin_menu_open: false,
            server_menu_open: false,
            settings_menu_open: false,
            active_top_menu: None,
            speed_menu: None,
            show_conn_password: false,
            show_proxy_password: false,
            text_edit: Rc::new(RefCell::new(TextEditState::default())),
            peer_sort_col: 7,
            peer_sort_desc: true,
            status_section_open: true,
            folder_section_open: true,
            tracker_section_open: true,
            label_section_open: true,
            context_menu: None,
            context_submenu: None,
            status_message: None,
            inspector_height,
            inspector_drag: None,
            is_polling: false,
            last_click_torrent: None,
            poll_generation: 0,
            rpc_client,
            consecutive_poll_errors: 0,
            speed_history: std::collections::VecDeque::from(vec![(0, 0); 32]),
        };

        if !initial_items.is_empty() {
            this.handle_open_items(initial_items, Some(window), cx);
        }

        // 单实例 IPC 监听：已有实例运行时双击新 .torrent，立刻置顶窗口并弹出新增下载
        if let Some(mut rx) = ipc_rx {
            let win_handle = window.window_handle();
            cx.spawn(async move |this, cx| {
                while let Some(items) = rx.recv().await {
                    let _ = cx.update_window(win_handle, |_, window, cx| {
                        window.activate_window();
                        cx.activate(true);
                    });
                    if !items.is_empty() {
                        let _ = this.update(cx, |this, cx| {
                            this.handle_open_items(items, None, cx);
                        });
                    }
                }
            })
            .detach();
        }

        // 后台轮询循环：支持主动断开暂停、Keep-Alive 复用与防抖
        cx.spawn(async move |this, cx| {
            loop {
                let Ok((client, runtime, gen, selected_id, interval_ms, manually_disc)) =
                    this.read_with(cx, |this, _| {
                        (
                            this.rpc_client.clone(),
                            this.runtime.clone(),
                            this.poll_generation,
                            this.state.selected_torrent_id,
                            this.state.config.poll_interval_ms,
                            this.state.manually_disconnected,
                        )
                    })
                else {
                    break;
                };

                if manually_disc {
                    let _ = cx
                        .background_executor()
                        .timer(Duration::from_millis(interval_ms.max(1000)))
                        .await;
                    continue;
                }

                let _ = this.update(cx, |this, _| {
                    this.is_polling = true;
                });

                let (poll_result, detail_result) = {
                    let (tx, rx) = tokio::sync::oneshot::channel();
                    runtime.spawn(async move {
                        let snap = client.poll_snapshot().await;
                        let target_id = selected_id.or_else(|| {
                            snap.as_ref()
                                .ok()
                                .and_then(|s| s.torrents.first().map(|t| t.id))
                        });
                        let detail = match (&snap, target_id) {
                            (Ok(_), Some(id)) => client.fetch_torrent_detail(id).await.ok(),
                            _ => None,
                        };
                        let _ = tx.send((snap, detail));
                    });
                    rx.await.unwrap_or_else(|_| {
                        (
                            Err(rpc_core::RpcError::Remote(
                                "polling task channel closed".to_string(),
                            )),
                            None,
                        )
                    })
                };

                let _ = this.update(cx, |this, cx| {
                    this.is_polling = false;
                    if this.poll_generation != gen || this.state.manually_disconnected {
                        return;
                    }
                    this.apply_poll_result(poll_result, detail_result);
                    cx.notify();
                });

                let _ = cx
                    .background_executor()
                    .timer(Duration::from_millis(interval_ms))
                    .await;
            }
        })
        .detach();

        this
    }

    fn apply_poll_result(
        &mut self,
        poll_result: Result<rpc_core::PollSnapshot, rpc_core::RpcError>,
        detail_result: Option<core_model::TorrentDetail>,
    ) {
        match poll_result {
            Ok(snapshot) => {
                self.consecutive_poll_errors = 0;
                self.state.torrents = snapshot.torrents;
                // 清理已经不存在的已选 ID
                let existing: std::collections::HashSet<i64> =
                    self.state.torrents.iter().map(|t| t.id).collect();
                self.state
                    .selected_torrent_ids
                    .retain(|id| existing.contains(id));
                if let Some(sel) = self.state.selected_torrent_id {
                    if !existing.contains(&sel) {
                        self.state.selected_torrent_id =
                            self.state.selected_torrent_ids.iter().next().copied();
                    }
                }
                if self.state.selected_torrent_id.is_none() {
                    if let Some(first_id) =
                        self.state.filtered_torrents().first().map(|t| t.id)
                    {
                        self.state.select_single(first_id);
                    }
                }
                if let Some(detail) = detail_result {
                    if self.state.selected_torrent_id == Some(detail.torrent_id) {
                        self.state.selected_detail = Some(detail);
                    }
                }
                let session_dl_dir = snapshot.session.download_dir.clone();
                self.state.session_info = Some(snapshot.session);
                self.state.session_stats = Some(snapshot.stats);
                self.state.server_version = self
                    .state
                    .session_info
                    .as_ref()
                    .map(|s| s.version.clone());
                self.state.free_space_bytes = snapshot.free_space_bytes;
                self.state.connected = true;
                self.state.last_error = None;
                let (dl_now, ul_now) = self.state.total_speeds();
                if self.speed_history.len() >= 36 {
                    self.speed_history.pop_front();
                }
                self.speed_history.push_back((dl_now, ul_now));
                // 冷启动双击 .torrent 时，首次轮询完成后若下载目录为空则自动填入服务器默认目录
                if !session_dl_dir.is_empty() {
                    if let ActiveModal::AddTorrent { download_dir, .. } = &mut self.modal {
                        if download_dir.trim().is_empty() {
                            *download_dir = session_dl_dir;
                        }
                    }
                }
                if matches!(
                    self.status_message.as_deref(),
                    Some("Connecting..." | "正在连接..." | "Connection saved, connecting...")
                ) {
                    self.status_message = None;
                }
            }
            Err(error) => {
                self.consecutive_poll_errors = self.consecutive_poll_errors.saturating_add(1);
                self.state.last_error = Some(error.to_string());
                if !self.state.connected || self.consecutive_poll_errors >= 3 {
                    self.state.connected = false;
                }
            }
        }
    }

    pub fn close_all_popups(&mut self) {
        self.skin_menu_open = false;
        self.server_menu_open = false;
        self.settings_menu_open = false;
        self.active_top_menu = None;
        self.speed_menu = None;
        self.context_menu = None;
        self.context_submenu = None;
    }

    /// 当前主题 token
    pub fn theme(&self) -> ThemeTokens {
        ThemeTokens::from_id(self.state.config.active_theme)
    }

    /// 当前语言
    pub fn lang(&self) -> UiLanguage {
        self.state.config.language
    }

    /// 持久化配置
    pub fn persist_config(&self) {
        let _ = self.state.config.save();
    }

    /// 切换活动服务器配置时重建持久化 RPC 客户端
    pub fn rebuild_rpc_client(&mut self) {
        self.rpc_client = TransmissionClient::from_profile(&self.state.active_profile());
        self.consecutive_poll_errors = 0;
        self.poll_generation = self.poll_generation.wrapping_add(1);
    }

    /// 切换到指定服务器并立即连接
    pub fn switch_to_profile(&mut self, profile_id: &str, cx: &mut gpui::Context<Self>) {
        self.state.select_profile(profile_id);
        self.state.manually_disconnected = false;
        self.state.connected = false;
        self.state.torrents.clear();
        self.state.selected_torrent_id = None;
        self.state.selected_torrent_ids.clear();
        self.state.selected_detail = None;
        self.state.session_info = None;
        self.state.session_stats = None;
        self.state.free_space_bytes = None;
        self.speed_history = std::collections::VecDeque::from(vec![(0, 0); 32]);
        self.state.folder_filter = None;
        self.state.tracker_filter = None;
        self.state.label_filter = None;
        self.persist_config();
        self.close_all_popups();
        self.status_message = Some(tr(self.lang(), "Connecting...", "正在连接...").into());
        self.rebuild_rpc_client();
        cx.notify();
        self.trigger_poll(cx);
    }

    /// 主动断开当前服务器连接
    pub fn disconnect_server(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        self.state.manually_disconnected = true;
        self.state.connected = false;
        self.state.torrents.clear();
        self.state.selected_torrent_id = None;
        self.state.selected_torrent_ids.clear();
        self.state.selected_detail = None;
        self.state.session_info = None;
        self.state.session_stats = None;
        self.state.free_space_bytes = None;
        self.speed_history = std::collections::VecDeque::from(vec![(0, 0); 32]);
        self.poll_generation = self.poll_generation.wrapping_add(1);
        self.status_message = Some(tr(self.lang(), "Disconnected", "已断开连接").into());
        cx.notify();
    }

    /// 重新连接当前服务器
    pub fn reconnect_server(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        self.state.manually_disconnected = false;
        self.status_message = Some(tr(self.lang(), "Connecting...", "正在连接...").into());
        self.rebuild_rpc_client();
        cx.notify();
        self.trigger_poll(cx);
    }

    /// 立即触发一次轮询（异步，不阻塞 UI）
    pub fn trigger_poll(&mut self, cx: &mut gpui::Context<Self>) {
        if self.state.manually_disconnected {
            return;
        }
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        let gen = self.poll_generation;
        let selected_id = self.state.selected_torrent_id;

        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let snap = client.poll_snapshot().await;
                let target_id = selected_id.or_else(|| {
                    snap.as_ref()
                        .ok()
                        .and_then(|s| s.torrents.first().map(|t| t.id))
                });
                let detail = match (&snap, target_id) {
                    (Ok(_), Some(id)) => client.fetch_torrent_detail(id).await.ok(),
                    _ => None,
                };
                let _ = tx.send((snap, detail));
            });

            let (poll_result, detail_result) = rx.await.unwrap_or_else(|_| {
                (
                    Err(rpc_core::RpcError::Remote(
                        "polling task channel closed".to_string(),
                    )),
                    None,
                )
            });

            let _ = this.update(cx, |this, cx| {
                if this.poll_generation != gen || this.state.manually_disconnected {
                    return;
                }
                this.apply_poll_result(poll_result, detail_result);
                cx.notify();
            });
        })
        .detach();
    }

    /// 选中任务（支持单选 / Ctrl 多选 / Shift 范围选）并按需拉取详情
    pub fn select_torrent_with_mods(
        &mut self,
        id: i64,
        ctrl: bool,
        shift: bool,
        cx: &mut gpui::Context<Self>,
    ) {
        let prev_focus = self.state.selected_torrent_id;
        if shift {
            self.state.select_range(id);
        } else if ctrl {
            self.state.toggle_select(id);
        } else {
            self.state.select_single(id);
        }
        if self.state.selected_torrent_id != prev_focus {
            if let Some(new_focus) = self.state.selected_torrent_id {
                if self
                    .state
                    .selected_detail
                    .as_ref()
                    .is_some_and(|d| d.torrent_id != new_focus)
                {
                    self.state.selected_detail = None;
                }
                self.fetch_detail_for_selected(cx);
            }
        }
        cx.notify();
    }

    pub fn select_torrent(&mut self, id: i64, cx: &mut gpui::Context<Self>) {
        self.select_torrent_with_mods(id, false, false, cx);
    }

    /// 切换侧栏过滤条件后：若当前选中种子不在新列表中，自动选中第一条并刷新详情区
    pub fn sync_selection_after_filter(&mut self, cx: &mut gpui::Context<Self>) {
        let filtered_ids: Vec<i64> = self
            .state
            .filtered_torrents()
            .into_iter()
            .map(|t| t.id)
            .collect();
        let current_visible = self
            .state
            .selected_torrent_id
            .is_some_and(|id| filtered_ids.contains(&id));
        if !current_visible {
            if let Some(&first_id) = filtered_ids.first() {
                self.select_torrent(first_id, cx);
            } else {
                self.state.selected_torrent_id = None;
                self.state.selected_torrent_ids.clear();
                self.state.selected_detail = None;
                cx.notify();
            }
        } else {
            cx.notify();
        }
    }

    /// 按需拉取当前选中种子的完整详情（Tracker / Peers / Files）
    pub fn fetch_detail_for_selected(&mut self, cx: &mut gpui::Context<Self>) {
        let Some(id) = self.state.selected_torrent_id else {
            return;
        };
        if self.state.manually_disconnected {
            return;
        }
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let res = client.fetch_torrent_detail(id).await;
                let _ = tx.send(res);
            });
            if let Ok(Ok(detail)) = rx.await {
                let _ = this.update(cx, |this, cx| {
                    if this.state.selected_torrent_id == Some(detail.torrent_id) {
                        this.state.selected_detail = Some(detail);
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    // ==================== 多服务器连接管理器 ====================

    /// 打开多服务器连接管理器（默认编辑当前活动服务器）
    pub fn open_connection_manager_modal(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        self.show_conn_password = false;
        self.show_proxy_password = false;
        let profile = self.state.active_profile();
        let id = profile.id.clone();
        self.modal = connection_modal_from_profile(&profile, Some(id), false);
        self.focus_input(ActiveInput::ConnName, false);
        cx.notify();
    }

    /// 打开连接管理器并直接进入“新建服务器”模式（绝不覆盖已有服务器！）
    pub fn open_new_connection_modal(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        self.show_conn_password = false;
        self.show_proxy_password = false;
        let mut blank = ServerProfile::default();
        blank.id = String::new();
        blank.name = format!("Server {}", self.state.config.profiles.len() + 1);
        blank.host = String::new();
        self.modal = connection_modal_from_profile(&blank, None, true);
        self.focus_input(ActiveInput::ConnName, true);
        cx.notify();
    }

    /// 在连接管理器左侧点击某台服务器进行编辑
    pub fn conn_manager_select_profile(&mut self, id: &str, cx: &mut gpui::Context<Self>) {
        if let Some(profile) = self
            .state
            .config
            .profiles
            .iter()
            .find(|p| p.id == id)
            .cloned()
        {
            self.show_conn_password = false;
            self.show_proxy_password = false;
            self.modal = connection_modal_from_profile(&profile, Some(profile.id.clone()), false);
            self.focus_input(ActiveInput::ConnName, false);
            cx.notify();
        }
    }

    /// 在连接管理器中点击“+ New”新建一台服务器
    pub fn conn_manager_start_new(&mut self, cx: &mut gpui::Context<Self>) {
        self.show_conn_password = false;
        self.show_proxy_password = false;
        let mut blank = ServerProfile::default();
        blank.id = String::new();
        blank.name = format!("Server {}", self.state.config.profiles.len() + 1);
        blank.host = String::new();
        self.modal = connection_modal_from_profile(&blank, None, true);
        self.focus_input(ActiveInput::ConnName, true);
        cx.notify();
    }

    /// 复制当前正在编辑的服务器为新服务器
    pub fn conn_manager_duplicate(&mut self, cx: &mut gpui::Context<Self>) {
        let mut prof = match self.extract_connection_modal_profile() {
            Some(p) => p,
            None => return,
        };
        prof.name = format!("{} (Copy)", prof.name);
        let new_id = self.state.add_new_profile(prof);
        self.persist_config();
        if let Some(saved) = self
            .state
            .config
            .profiles
            .iter()
            .find(|p| p.id == new_id)
            .cloned()
        {
            self.modal = connection_modal_from_profile(&saved, Some(saved.id.clone()), false);
        }
        self.status_message = Some(tr(self.lang(), "Connection duplicated", "已复制服务器配置").into());
        cx.notify();
    }

    /// 删除当前选中的服务器配置（至少保留 1 台）
    pub fn conn_manager_delete(&mut self, cx: &mut gpui::Context<Self>) {
        let editing_id = match &self.modal {
            ActiveModal::ConnectionManager { editing_id, .. } => editing_id.clone(),
            _ => return,
        };
        let Some(id) = editing_id else {
            return;
        };
        if self.state.delete_profile(&id) {
            self.persist_config();
            let active = self.state.active_profile();
            self.modal = connection_modal_from_profile(&active, Some(active.id.clone()), false);
            self.rebuild_rpc_client();
            self.status_message = Some(tr(self.lang(), "Connection deleted", "已删除服务器配置").into());
            cx.notify();
            self.trigger_poll(cx);
        } else {
            self.status_message = Some(
                tr(
                    self.lang(),
                    "At least one connection must remain",
                    "至少需要保留一台服务器配置",
                )
                .into(),
            );
            cx.notify();
        }
    }

    fn extract_connection_modal_profile(&self) -> Option<ServerProfile> {
        let ActiveModal::ConnectionManager {
            editing_id,
            is_new,
            name,
            host,
            port,
            use_https,
            rpc_path,
            username,
            password,
            use_proxy,
            proxy_host,
            proxy_port,
            proxy_user,
            proxy_pass,
            path_map_text,
            down_speeds,
            up_speeds,
            ..
        } = &self.modal
        else {
            return None;
        };

        let host_trimmed = host.trim().to_string();
        if host_trimmed.is_empty() {
            return None;
        }
        let port_num = port.trim().parse::<u16>().unwrap_or(9091);
        let name_trimmed = if name.trim().is_empty() {
            host_trimmed.clone()
        } else {
            name.trim().to_string()
        };
        let rpc_clean = rpc_path.trim();
        let rpc_path_final = if rpc_clean.is_empty() {
            "/transmission/rpc".to_string()
        } else if rpc_clean.starts_with('/') {
            rpc_clean.to_string()
        } else {
            format!("/{}", rpc_clean)
        };
        let defaults = ServerProfile::default();
        let existing_history = editing_id
            .as_ref()
            .and_then(|eid| self.state.config.profiles.iter().find(|p| p.id == *eid))
            .map(|p| p.folder_history.clone())
            .unwrap_or_default();

        Some(ServerProfile {
            id: if *is_new {
                String::new()
            } else {
                editing_id.clone().unwrap_or_default()
            },
            name: name_trimmed,
            host: host_trimmed,
            port: port_num,
            use_https: *use_https,
            rpc_path: rpc_path_final,
            username: if username.trim().is_empty() {
                None
            } else {
                Some(username.trim().to_string())
            },
            password: if password.is_empty() {
                None
            } else {
                Some(password.clone())
            },
            use_proxy: *use_proxy,
            proxy_host: proxy_host.trim().to_string(),
            proxy_port: proxy_port.trim().parse::<u16>().unwrap_or(8080),
            proxy_username: if proxy_user.trim().is_empty() {
                None
            } else {
                Some(proxy_user.trim().to_string())
            },
            proxy_password: if proxy_pass.is_empty() {
                None
            } else {
                Some(proxy_pass.clone())
            },
            path_mappings: parse_path_mappings_text(path_map_text),
            folder_history: existing_history,
            down_speed_presets_kbps: parse_speeds_csv(
                down_speeds,
                defaults.down_speed_presets_kbps,
            ),
            up_speed_presets_kbps: parse_speeds_csv(up_speeds, defaults.up_speed_presets_kbps),
        })
    }

    /// 保存服务器配置（新增时追加，编辑时仅更新目标 ID；绝不误覆盖其他服务器！）
    pub fn conn_manager_save(&mut self, connect_now: bool, cx: &mut gpui::Context<Self>) {
        let is_new = match &self.modal {
            ActiveModal::ConnectionManager { is_new, .. } => *is_new,
            _ => return,
        };
        let Some(profile) = self.extract_connection_modal_profile() else {
            self.status_message = Some(
                tr(self.lang(), "Host address cannot be empty", "主机地址不能为空").into(),
            );
            cx.notify();
            return;
        };

        let saved_id = if is_new || profile.id.is_empty() {
            self.state.add_new_profile(profile)
        } else {
            self.state.upsert_profile(profile)
        };
        self.persist_config();

        if connect_now {
            self.modal = ActiveModal::None;
            self.active_input = ActiveInput::None;
            self.switch_to_profile(&saved_id, cx);
        } else {
            if let Some(saved) = self
                .state
                .config
                .profiles
                .iter()
                .find(|p| p.id == saved_id)
                .cloned()
            {
                self.modal = connection_modal_from_profile(&saved, Some(saved.id.clone()), false);
            }
            if saved_id == self.state.config.active_profile_id {
                self.rebuild_rpc_client();
                self.trigger_poll(cx);
            }
            self.status_message =
                Some(tr(self.lang(), "Connection saved", "已保存服务器配置").into());
            cx.notify();
        }
    }

    /// 自动扫描并只读导入原版 `transgui.ini` 中的所有服务器配置（不覆盖已有配置）
    pub fn import_from_transgui_ini_auto(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        let paths = app_state::transgui_ini::detect_default_ini_paths();
        if paths.is_empty() {
            self.browse_and_import_transgui_ini(cx);
            return;
        }
        let mut total_added = 0usize;
        let mut found_total = 0usize;
        for path in &paths {
            if let Ok(profiles) = app_state::transgui_ini::import_from_ini(path) {
                found_total += profiles.len();
                total_added += self.state.merge_imported_profiles(profiles);
            }
        }
        self.persist_config();
        let msg = if total_added > 0 {
            match self.lang() {
                UiLanguage::English => {
                    format!("Imported {} connection(s) from transgui.ini", total_added)
                }
                UiLanguage::Chinese => {
                    format!("已从 transgui.ini 导入 {} 个服务器配置", total_added)
                }
            }
        } else if found_total > 0 {
            tr(
                self.lang(),
                "All connections from transgui.ini already exist",
                "transgui.ini 中的服务器配置均已存在",
            )
            .to_string()
        } else {
            tr(
                self.lang(),
                "No connections found in transgui.ini",
                "未在 transgui.ini 中找到服务器配置",
            )
            .to_string()
        };
        self.status_message = Some(msg);
        cx.notify();
    }

    /// 打开文件选择器手动选择 `transgui.ini` 导入
    pub fn browse_and_import_transgui_ini(&mut self, cx: &mut gpui::Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Select transgui.ini".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let parsed = app_state::transgui_ini::import_from_ini(&path);
            let _ = this.update(cx, |this, cx| {
                match parsed {
                    Ok(profiles) => {
                        let added = this.state.merge_imported_profiles(profiles);
                        this.persist_config();
                        this.status_message = Some(match this.lang() {
                            UiLanguage::English => {
                                format!("Imported {} connection(s) from transgui.ini", added)
                            }
                            UiLanguage::Chinese => {
                                format!("已导入 {} 个服务器配置", added)
                            }
                        });
                    }
                    Err(e) => {
                        this.status_message = Some(format!("Import failed: {}", e));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    // ==================== 文件与 Tracker 操作 ====================

    pub fn toggle_file_wanted(
        &mut self,
        torrent_id: i64,
        index: usize,
        wanted: bool,
        cx: &mut gpui::Context<Self>,
    ) {
        if let Some(detail) = self.state.selected_detail.as_mut() {
            if detail.torrent_id == torrent_id {
                if let Some(f) = detail.files.iter_mut().find(|f| f.index == index) {
                    f.wanted = wanted;
                }
            }
        }
        cx.notify();
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let res = client
                    .torrent_set_files_wanted(torrent_id, &[index], wanted)
                    .await;
                let _ = tx.send(res);
            });
            if let Ok(Err(e)) = rx.await {
                let _ = this.update(cx, |this, cx| {
                    this.status_message = Some(format!("Failed to update file: {}", e));
                    cx.notify();
                });
            }
            let _ = this.update(cx, |this, cx| this.fetch_detail_for_selected(cx));
        })
        .detach();
    }

    pub fn set_all_files_wanted(
        &mut self,
        torrent_id: i64,
        wanted: bool,
        cx: &mut gpui::Context<Self>,
    ) {
        let indices: Vec<usize> = self
            .state
            .selected_detail
            .as_ref()
            .filter(|d| d.torrent_id == torrent_id)
            .map(|d| d.files.iter().map(|f| f.index).collect())
            .unwrap_or_default();
        if indices.is_empty() {
            return;
        }
        if let Some(detail) = self.state.selected_detail.as_mut() {
            for f in &mut detail.files {
                f.wanted = wanted;
            }
        }
        cx.notify();
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let res = client
                    .torrent_set_files_wanted(torrent_id, &indices, wanted)
                    .await;
                let _ = tx.send(res);
            });
            let _ = rx.await;
            let _ = this.update(cx, |this, cx| this.fetch_detail_for_selected(cx));
        })
        .detach();
    }

    pub fn cycle_file_priority(
        &mut self,
        torrent_id: i64,
        index: usize,
        current: i8,
        cx: &mut gpui::Context<Self>,
    ) {
        let next = match current {
            0 => 1,
            1 => -1,
            _ => 0,
        };
        if let Some(detail) = self.state.selected_detail.as_mut() {
            if detail.torrent_id == torrent_id {
                if let Some(f) = detail.files.iter_mut().find(|f| f.index == index) {
                    f.priority = next;
                }
            }
        }
        cx.notify();
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let res = client
                    .torrent_set_files_priority(torrent_id, &[index], next)
                    .await;
                let _ = tx.send(res);
            });
            let _ = rx.await;
            let _ = this.update(cx, |this, cx| this.fetch_detail_for_selected(cx));
        })
        .detach();
    }

    pub fn open_add_tracker_modal(&mut self, cx: &mut gpui::Context<Self>) {
        let Some(tid) = self.state.selected_torrent_id else {
            return;
        };
        self.modal = ActiveModal::AddTracker {
            torrent_id: tid,
            url: String::new(),
        };
        self.focus_input(ActiveInput::AddTrackerUrl, false);
        cx.notify();
    }

    pub fn submit_add_tracker(&mut self, cx: &mut gpui::Context<Self>) {
        let (torrent_id, url) = match self.modal.clone() {
            ActiveModal::AddTracker { torrent_id, url } => (torrent_id, url),
            _ => return,
        };
        let trimmed = url.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        self.modal = ActiveModal::None;
        self.active_input = ActiveInput::None;
        cx.notify();

        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let res = client.torrent_add_trackers(torrent_id, &[trimmed]).await;
                let _ = tx.send(res);
            });
            if let Ok(result) = rx.await {
                let _ = this.update(cx, |this, cx| {
                    match result {
                        Ok(()) => {
                            this.status_message =
                                Some(tr(this.lang(), "Tracker added", "已添加 Tracker").into())
                        }
                        Err(e) => this.status_message = Some(format!("Add tracker failed: {}", e)),
                    }
                    this.fetch_detail_for_selected(cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn open_edit_tracker_modal(
        &mut self,
        torrent_id: i64,
        tracker_id: i64,
        current_url: String,
        cx: &mut gpui::Context<Self>,
    ) {
        self.modal = ActiveModal::EditTracker {
            torrent_id,
            tracker_id,
            url: current_url,
        };
        self.focus_input(ActiveInput::EditTrackerUrl, false);
        cx.notify();
    }

    pub fn submit_edit_tracker(&mut self, cx: &mut gpui::Context<Self>) {
        let (torrent_id, tracker_id, url) = match self.modal.clone() {
            ActiveModal::EditTracker {
                torrent_id,
                tracker_id,
                url,
            } => (torrent_id, tracker_id, url),
            _ => return,
        };
        let trimmed = url.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        self.modal = ActiveModal::None;
        self.active_input = ActiveInput::None;
        cx.notify();

        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let res = client
                    .torrent_replace_tracker(torrent_id, tracker_id, &trimmed)
                    .await;
                let _ = tx.send(res);
            });
            if let Ok(result) = rx.await {
                let _ = this.update(cx, |this, cx| {
                    match result {
                        Ok(()) => {
                            this.status_message =
                                Some(tr(this.lang(), "Tracker updated", "已更新 Tracker").into())
                        }
                        Err(e) => {
                            this.status_message = Some(format!("Edit tracker failed: {}", e))
                        }
                    }
                    this.fetch_detail_for_selected(cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn remove_tracker(
        &mut self,
        torrent_id: i64,
        tracker_id: i64,
        cx: &mut gpui::Context<Self>,
    ) {
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let res = client
                    .torrent_remove_trackers(torrent_id, &[tracker_id])
                    .await;
                let _ = tx.send(res);
            });
            if let Ok(result) = rx.await {
                let _ = this.update(cx, |this, cx| {
                    match result {
                        Ok(()) => {
                            this.status_message =
                                Some(tr(this.lang(), "Tracker removed", "已移除 Tracker").into())
                        }
                        Err(e) => {
                            this.status_message = Some(format!("Remove tracker failed: {}", e))
                        }
                    }
                    this.fetch_detail_for_selected(cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    // ==================== 种子批量控制 ====================

    pub fn start_all_torrents(&mut self, cx: &mut gpui::Context<Self>) {
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.torrent_start_all().await);
            });
            let _ = rx.await;
            let _ = this.update(cx, |this, cx| {
                this.status_message =
                    Some(tr(this.lang(), "Started all torrents", "已启动全部任务").into());
                this.trigger_poll(cx);
            });
        })
        .detach();
    }

    pub fn stop_all_torrents(&mut self, cx: &mut gpui::Context<Self>) {
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.torrent_stop_all().await);
            });
            let _ = rx.await;
            let _ = this.update(cx, |this, cx| {
                this.status_message =
                    Some(tr(this.lang(), "Paused all torrents", "已暂停全部任务").into());
                this.trigger_poll(cx);
            });
        })
        .detach();
    }

    /// 处理外部打开的 `.torrent` 文件或 `magnet:` / HTTP(S) 链接（支持冷启动、单实例 IPC 与文件选择器）
    pub fn handle_open_items(
        &mut self,
        items: Vec<OpenTorrentItem>,
        window: Option<&mut Window>,
        cx: &mut gpui::Context<Self>,
    ) {
        if let Some(w) = window {
            w.activate_window();
        }
        if items.is_empty() {
            return;
        }
        let mut new_files: Vec<LocalTorrentPreview> = Vec::new();
        let mut new_uris: Vec<String> = Vec::new();
        for item in items {
            match item {
                OpenTorrentItem::File(p) => {
                    if !new_files.iter().any(|f| f.path == p) {
                        new_files.push(parse_torrent_file(&p));
                    }
                }
                OpenTorrentItem::Uri(u) => {
                    let trimmed = u.trim().to_string();
                    if !trimmed.is_empty() && !new_uris.contains(&trimmed) {
                        new_uris.push(trimmed);
                    }
                }
            }
        }
        if new_files.is_empty() && new_uris.is_empty() {
            return;
        }

        self.close_all_popups();

        let default_dir = self
            .state
            .active_profile()
            .folder_history
            .first()
            .cloned()
            .or_else(|| {
                self.state
                    .session_info
                    .as_ref()
                    .map(|s| s.download_dir.clone())
            })
            .unwrap_or_default();

        // 若用户已关闭“添加新 Torrent 时显示下载选项”，直接静默提交
        if !self.state.config.show_add_dialog {
            let dir_opt = if default_dir.trim().is_empty() {
                None
            } else {
                Some(default_dir)
            };
            self.dispatch_add_torrents(new_files, new_uris, dir_opt, None, false, None, cx);
            return;
        }

        // 若当前已经打开 AddTorrent 弹窗，则把新文件/链接追加进去；否则弹出新增下载窗口
        if let ActiveModal::AddTorrent {
            uri,
            pending_files,
            download_dir,
            save_as,
            ..
        } = &mut self.modal
        {
            for f in new_files {
                if !pending_files.iter().any(|x| x.path == f.path) {
                    if pending_files.is_empty() && save_as.trim().is_empty() {
                        *save_as = f.display_name.clone();
                    }
                    pending_files.push(f);
                }
            }
            for u in new_uris {
                if !uri.is_empty() {
                    uri.push('\n');
                }
                uri.push_str(&u);
            }
            if download_dir.trim().is_empty() {
                *download_dir = default_dir;
            }
            self.focus_input(ActiveInput::AddSaveAs, false);
        } else {
            let has_files = !new_files.is_empty();
            let initial_save_as = if new_files.len() == 1 {
                new_files[0].display_name.clone()
            } else {
                String::new()
            };
            self.modal = ActiveModal::AddTorrent {
                uri: new_uris.join("\n"),
                pending_files: new_files,
                download_dir: default_dir,
                template: String::new(),
                save_as: initial_save_as,
                start_immediately: true,
                peer_limit: String::new(),
            };
            self.focus_input(
                if has_files {
                    ActiveInput::AddSaveAs
                } else {
                    ActiveInput::AddUri
                },
                false,
            );
        }
        cx.notify();
    }

    /// 对当前添加种子弹窗中的文件列表应用通配符筛选模板（如 `*.mp4;*.mkv`）
    pub fn apply_add_torrent_template(&mut self, cx: &mut gpui::Context<Self>) {
        if let ActiveModal::AddTorrent {
            pending_files,
            template,
            ..
        } = &mut self.modal
        {
            let pat = template.trim().to_string();
            for preview in pending_files.iter_mut() {
                for f in &mut preview.files {
                    f.wanted = matches_template(&f.path, &pat);
                }
            }
        }
        cx.notify();
    }

    /// 异步向 Transmission 提交本地 `.torrent` 文件列表（含勾选文件与「另存为」原子重命名）与 Magnet/URL 列表
    #[allow(clippy::too_many_arguments)]
    fn dispatch_add_torrents(
        &mut self,
        pending_files: Vec<LocalTorrentPreview>,
        uris: Vec<String>,
        dir_opt: Option<String>,
        save_as_opt: Option<String>,
        paused: bool,
        peer_lim: Option<u64>,
        cx: &mut gpui::Context<Self>,
    ) {
        if let Some(ref d) = dir_opt {
            self.state.record_folder_history(d);
            self.persist_config();
        }
        let delete_after = self.state.config.delete_torrent_after_add;
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        let single_file = pending_files.len() == 1;

        cx.spawn(async move |this, cx| {
            let mut ok_count = 0usize;
            let mut last_err: Option<String> = None;

            for preview in pending_files {
                let path = preview.path.clone();
                let orig_name = preview.display_name.clone();
                let wanted_indices: Vec<usize> = preview
                    .files
                    .iter()
                    .filter(|f| f.wanted)
                    .map(|f| f.index)
                    .collect();
                let unwanted_indices: Vec<usize> = preview
                    .files
                    .iter()
                    .filter(|f| !f.wanted)
                    .map(|f| f.index)
                    .collect();
                let has_partial = !preview.files.is_empty() && !unwanted_indices.is_empty();

                // 仅当单个种子且用户修改了「另存为」名称时，先暂停添加 → 原子重命名 → 若勾选开始则立即启动
                let custom_name = if single_file {
                    save_as_opt
                        .as_deref()
                        .map(|s| s.trim())
                        .filter(|s| !s.is_empty() && *s != orig_name.as_str())
                        .map(|s| s.to_string())
                } else {
                    None
                };

                match std::fs::read(&path) {
                    Ok(bytes) => {
                        let cli = client.clone();
                        let d = dir_opt.clone();
                        let w_opt = if has_partial { Some(wanted_indices) } else { None };
                        let uw_opt = if has_partial { Some(unwanted_indices) } else { None };
                        let need_rename = custom_name.is_some();
                        let add_paused = paused || need_rename;
                        let custom_name_clone = custom_name.clone();
                        let (tx, rx) = tokio::sync::oneshot::channel();
                        runtime.spawn(async move {
                            let add_res = cli
                                .torrent_add_metainfo_opts(
                                    &bytes,
                                    d.as_deref(),
                                    add_paused,
                                    peer_lim,
                                    w_opt.as_deref(),
                                    uw_opt.as_deref(),
                                )
                                .await;
                            let final_res = match add_res {
                                Ok(val) => {
                                    if let Some(new_name) = custom_name_clone {
                                        if let Some(tid) =
                                            TransmissionClient::extract_added_torrent_id(&val)
                                        {
                                            let rename_res = cli
                                                .torrent_rename_path(tid, &orig_name, &new_name)
                                                .await;
                                            if !paused {
                                                let _ = cli.torrent_start(&[tid]).await;
                                            }
                                            rename_res.map(|_| val)
                                        } else {
                                            Ok(val)
                                        }
                                    } else {
                                        Ok(val)
                                    }
                                }
                                Err(e) => Err(e),
                            };
                            let _ = tx.send(final_res);
                        });
                        match rx.await {
                            Ok(Ok(_)) => {
                                ok_count += 1;
                                if delete_after {
                                    let _ = std::fs::remove_file(&path);
                                }
                            }
                            Ok(Err(e)) => last_err = Some(e.to_string()),
                            Err(_) => last_err = Some("RPC channel closed".into()),
                        }
                    }
                    Err(e) => last_err = Some(format!("{}: {}", path.display(), e)),
                }
            }

            for item in uris {
                let cli = client.clone();
                let d = dir_opt.clone();
                let (tx, rx) = tokio::sync::oneshot::channel();
                runtime.spawn(async move {
                    let r = cli
                        .torrent_add_uri_opts(&item, d.as_deref(), paused, peer_lim)
                        .await;
                    let _ = tx.send(r);
                });
                match rx.await {
                    Ok(Ok(_)) => ok_count += 1,
                    Ok(Err(e)) => last_err = Some(e.to_string()),
                    Err(_) => last_err = Some("RPC channel closed".into()),
                }
            }

            let _ = this.update(cx, |this, cx| {
                if let Some(err) = last_err {
                    this.status_message = Some(format!("Added {}, error: {}", ok_count, err));
                } else if ok_count > 0 {
                    this.status_message = Some(match this.lang() {
                        UiLanguage::English => format!("Added {} torrent(s)", ok_count),
                        UiLanguage::Chinese => format!("已添加 {} 个任务", ok_count),
                    });
                }
                this.trigger_poll(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn selected_ids(&self) -> Vec<i64> {
        self.state.selected_ids_vec()
    }

    /// 切换选中任务的启动/停止状态
    pub fn toggle_start_stop_selected(&mut self, cx: &mut gpui::Context<Self>) {
        if let Some(torrent) = self.state.selected_torrent() {
            if torrent.status == TorrentStatus::Stopped {
                self.start_selected(cx);
            } else {
                self.stop_selected(cx);
            }
        }
    }

    pub fn start_selected(&mut self, cx: &mut gpui::Context<Self>) {
        let ids = self.selected_ids();
        if ids.is_empty() {
            return;
        }
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.torrent_start(&ids).await);
            });
            let result = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(()) => {
                        this.status_message =
                            Some(tr(this.lang(), "Started selected", "已启动选中任务").into())
                    }
                    Err(e) => this.status_message = Some(format!("Start failed: {}", e)),
                }
                this.trigger_poll(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn start_now_selected(&mut self, cx: &mut gpui::Context<Self>) {
        let ids = self.selected_ids();
        if ids.is_empty() {
            return;
        }
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.torrent_start_now(&ids).await);
            });
            let result = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(()) => {
                        this.status_message = Some(
                            tr(this.lang(), "Force started selected", "已强制立即开始选中任务")
                                .into(),
                        )
                    }
                    Err(e) => this.status_message = Some(format!("Force start failed: {}", e)),
                }
                this.trigger_poll(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn stop_selected(&mut self, cx: &mut gpui::Context<Self>) {
        let ids = self.selected_ids();
        if ids.is_empty() {
            return;
        }
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.torrent_stop(&ids).await);
            });
            let result = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(()) => {
                        this.status_message =
                            Some(tr(this.lang(), "Paused selected", "已暂停选中任务").into())
                    }
                    Err(e) => this.status_message = Some(format!("Pause failed: {}", e)),
                }
                this.trigger_poll(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn verify_selected(&mut self, cx: &mut gpui::Context<Self>) {
        let ids = self.selected_ids();
        if ids.is_empty() {
            return;
        }
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.torrent_verify(&ids).await);
            });
            let result = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(()) => {
                        this.status_message =
                            Some(tr(this.lang(), "Queued verification", "已加入校验队列").into())
                    }
                    Err(e) => this.status_message = Some(format!("Verify failed: {}", e)),
                }
                this.trigger_poll(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn reannounce_selected(&mut self, cx: &mut gpui::Context<Self>) {
        let ids = self.selected_ids();
        if ids.is_empty() {
            return;
        }
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.torrent_reannounce(&ids).await);
            });
            let result = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(()) => {
                        this.status_message = Some(
                            tr(
                                this.lang(),
                                "Reannounced to trackers",
                                "已重新向 Tracker 汇报",
                            )
                            .into(),
                        )
                    }
                    Err(e) => this.status_message = Some(format!("Reannounce failed: {}", e)),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn queue_move_selected(&mut self, up: bool, cx: &mut gpui::Context<Self>) {
        let ids = self.selected_ids();
        if ids.is_empty() {
            return;
        }
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let result = if up {
                    client.queue_move_up(&ids).await
                } else {
                    client.queue_move_down(&ids).await
                };
                let _ = tx.send(result);
            });
            let result = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                if let Err(e) = result {
                    this.status_message = Some(format!("Queue move failed: {}", e));
                }
                this.trigger_poll(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn queue_move_edge_selected(&mut self, top: bool, cx: &mut gpui::Context<Self>) {
        let ids = self.selected_ids();
        if ids.is_empty() {
            return;
        }
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let result = if top {
                    client.queue_move_top(&ids).await
                } else {
                    client.queue_move_bottom(&ids).await
                };
                let _ = tx.send(result);
            });
            let result = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                if let Err(e) = result {
                    this.status_message = Some(format!("Queue move failed: {}", e));
                }
                this.trigger_poll(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// 切换备用速度（alt-speed）
    pub fn toggle_alt_speed(&mut self, cx: &mut gpui::Context<Self>) {
        let enabled = !self
            .state
            .session_info
            .as_ref()
            .map(|s| s.alt_speed_enabled)
            .unwrap_or_default();
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.set_alt_speed_enabled(enabled).await);
            });
            let result = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                if let Some(info) = this.state.session_info.as_mut() {
                    info.alt_speed_enabled = enabled;
                }
                match result {
                    Ok(()) => {
                        this.status_message = Some(if enabled {
                            tr(this.lang(), "Alt speed enabled", "已启用备用限速").into()
                        } else {
                            tr(this.lang(), "Alt speed disabled", "已关闭备用限速").into()
                        });
                    }
                    Err(e) => this.status_message = Some(format!("Alt speed error: {}", e)),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 快捷设置全局下载/上传限速（`None` 表示不限速）
    pub fn set_global_speed_limit(
        &mut self,
        is_download: bool,
        limit_kbps: Option<u64>,
        cx: &mut gpui::Context<Self>,
    ) {
        self.speed_menu = None;
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.set_global_speed_limit(is_download, limit_kbps).await);
            });
            let res = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(()) => {
                        if let Some(info) = this.state.session_info.as_mut() {
                            if is_download {
                                info.speed_limit_down_enabled = limit_kbps.is_some();
                                if let Some(k) = limit_kbps {
                                    info.speed_limit_down_kbps = k;
                                }
                            } else {
                                info.speed_limit_up_enabled = limit_kbps.is_some();
                                if let Some(k) = limit_kbps {
                                    info.speed_limit_up_kbps = k;
                                }
                            }
                        }
                        let dir_label = if is_download { "Download" } else { "Upload" };
                        this.status_message = Some(match limit_kbps {
                            Some(k) => format!("{} limit: {} KB/s", dir_label, k),
                            None => format!("{} limit: Unlimited", dir_label),
                        });
                    }
                    Err(e) => this.status_message = Some(format!("Speed limit error: {}", e)),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 复制选中全部种子的磁力链接（支持多选）
    pub fn copy_magnet_links(&mut self, cx: &mut gpui::Context<Self>) {
        self.context_menu = None;
        let ids = self.selected_ids();
        let links: Vec<String> = self
            .state
            .torrents
            .iter()
            .filter(|t| ids.contains(&t.id))
            .map(|t| {
                if !t.magnet_link.trim().is_empty() {
                    t.magnet_link.clone()
                } else {
                    format!("magnet:?xt=urn:btih:{}&dn={}", t.hash_string, t.name)
                }
            })
            .collect();
        if links.is_empty() {
            return;
        }
        let count = links.len();
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(links.join("\n")));
        self.status_message = Some(match self.lang() {
            UiLanguage::English => format!("Copied {} magnet link(s)", count),
            UiLanguage::Chinese => format!("已复制 {} 条磁力链接", count),
        });
        cx.notify();
    }

    /// 直接“打开”选中种子对应的本地映射文件或文件夹（与原版首项「打开」一致）
    pub fn open_torrent_item(&mut self, cx: &mut gpui::Context<Self>) {
        self.context_menu = None;
        self.context_submenu = None;
        let Some(t) = self.state.selected_torrent().cloned() else {
            return;
        };
        if let Some(local_dir) = self.state.resolve_local_path(&t.download_dir) {
            let candidate = PathBuf::from(&local_dir).join(&t.name);
            let target = if candidate.exists() {
                candidate
            } else {
                PathBuf::from(&local_dir)
            };
            let res = if target.is_file() {
                #[cfg(target_os = "windows")]
                let mut cmd = {
                    use std::os::windows::process::CommandExt;
                    let mut c = std::process::Command::new("cmd");
                    c.creation_flags(0x0800_0000);
                    c
                };
                #[cfg(target_os = "windows")]
                {
                    cmd.args(["/C", "start", "", &target.display().to_string()]);
                    cmd.spawn()
                }
                #[cfg(not(target_os = "windows"))]
                std::process::Command::new("cmd")
                    .args(["/C", "start", "", &target.display().to_string()])
                    .spawn()
            } else {
                std::process::Command::new("explorer.exe")
                    .arg(&target)
                    .spawn()
            };
            match res {
                Ok(_) => self.status_message = Some(format!("Opened {}", target.display())),
                Err(e) => self.status_message = Some(format!("Failed to open: {}", e)),
            }
        } else {
            self.status_message = Some(
                tr(
                    self.lang(),
                    "No local Path Mapping configured (set it in Connection Manager → Proxy & Paths)",
                    "未配置路径映射（请在「连接管理器 → 代理、路径与限速」中配置远程到本地映射）",
                )
                .into(),
            );
        }
        cx.notify();
    }

    /// 批量设置选中种子的带宽优先级（-1=低, 0=中, 1=高）
    pub fn set_bandwidth_priority_selected(&mut self, priority: i8, cx: &mut gpui::Context<Self>) {
        self.context_menu = None;
        self.context_submenu = None;
        let ids = self.selected_ids();
        if ids.is_empty() {
            return;
        }
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        let args = serde_json::json!({ "bandwidthPriority": priority });
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.torrent_set(&ids, args).await);
            });
            let res = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                let lang = this.lang();
                match res {
                    Ok(()) => {
                        let lbl = match priority {
                            1 => tr(lang, "High", "高"),
                            -1 => tr(lang, "Low", "低"),
                            _ => tr(lang, "Normal", "中"),
                        };
                        this.status_message = Some(format!(
                            "{}: {}",
                            tr(lang, "Priority set", "已设置优先级"),
                            lbl
                        ));
                    }
                    Err(e) => this.status_message = Some(format!("Set priority failed: {}", e)),
                }
                this.trigger_poll(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// 打开快捷「设置标签」(F7) 弹窗
    pub fn open_set_labels_modal(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        let ids = self.selected_ids();
        if ids.is_empty() {
            return;
        }
        let first = self
            .state
            .selected_torrent()
            .cloned()
            .or_else(|| self.state.torrents.iter().find(|t| t.id == ids[0]).cloned());
        let Some(t) = first else {
            return;
        };
        let title = if ids.len() == 1 {
            t.name
        } else {
            format!("{} selected torrents", ids.len())
        };
        self.modal = ActiveModal::SetLabels {
            ids,
            title,
            labels: t.labels.join(", "),
        };
        self.focus_input(ActiveInput::SetLabelsInput, false);
        cx.notify();
    }

    pub fn submit_set_labels(&mut self, cx: &mut gpui::Context<Self>) {
        let (ids, labels) = match self.modal.clone() {
            ActiveModal::SetLabels { ids, labels, .. } => (ids, labels),
            _ => return,
        };
        let parsed: Vec<String> = labels
            .split([',', ';'])
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        self.modal = ActiveModal::None;
        self.active_input = ActiveInput::None;
        cx.notify();

        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        let args = serde_json::json!({ "labels": parsed });
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.torrent_set(&ids, args).await);
            });
            let res = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(()) => {
                        this.status_message =
                            Some(tr(this.lang(), "Labels updated", "已更新标签").into())
                    }
                    Err(e) => this.status_message = Some(format!("Set labels failed: {}", e)),
                }
                this.trigger_poll(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// 在 Windows 资源管理器中打开本地映射后的目录
    pub fn open_containing_folder(&mut self, cx: &mut gpui::Context<Self>) {
        self.context_menu = None;
        let Some(t) = self.state.selected_torrent().cloned() else {
            return;
        };
        if let Some(local_dir) = self.state.resolve_local_path(&t.download_dir) {
            let candidate = PathBuf::from(&local_dir).join(&t.name);
            let target = if candidate.exists() {
                candidate
            } else {
                PathBuf::from(&local_dir)
            };
            let res = if target.is_file() {
                std::process::Command::new("explorer.exe")
                    .arg(format!("/select,{}", target.display()))
                    .spawn()
            } else {
                std::process::Command::new("explorer.exe")
                    .arg(&target)
                    .spawn()
            };
            match res {
                Ok(_) => {
                    self.status_message = Some(format!("Opened {}", target.display()));
                }
                Err(e) => {
                    self.status_message = Some(format!("Failed to open folder: {}", e));
                }
            }
        } else {
            self.status_message = Some(
                tr(
                    self.lang(),
                    "No local Path Mapping configured (set it in Connection Manager → Proxy & Paths)",
                    "未配置路径映射（请在「连接管理器 → 代理与路径」中配置远程到本地映射）",
                )
                .into(),
            );
        }
        cx.notify();
    }

    // ==================== 种子弹窗：添加 / 删除 / 移动 / 重命名 / 属性 ====================

    pub fn open_add_modal(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        let default_dir = self
            .state
            .active_profile()
            .folder_history
            .first()
            .cloned()
            .or_else(|| {
                self.state
                    .session_info
                    .as_ref()
                    .map(|s| s.download_dir.clone())
            })
            .unwrap_or_default();
        self.modal = ActiveModal::AddTorrent {
            uri: String::new(),
            pending_files: Vec::new(),
            download_dir: default_dir,
            template: String::new(),
            save_as: String::new(),
            start_immediately: true,
            peer_limit: String::new(),
        };
        self.focus_input(ActiveInput::AddUri, false);
        cx.notify();
    }

    /// 调用 Windows 原生文件选择器选择本地 `.torrent` 文件，并载入“添加种子”弹窗（或按配置直接添加）
    pub fn pick_and_add_torrent_file(&mut self, cx: &mut gpui::Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Select .torrent file(s)".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let items: Vec<OpenTorrentItem> = paths
                .into_iter()
                .map(OpenTorrentItem::File)
                .collect();
            let _ = this.update(cx, |this, cx| {
                this.handle_open_items(items, None, cx);
            });
        })
        .detach();
    }

    pub fn submit_add_torrent(&mut self, cx: &mut gpui::Context<Self>) {
        let (uri, pending_files, download_dir, save_as, start_immediately, peer_limit) =
            match self.modal.clone() {
                ActiveModal::AddTorrent {
                    uri,
                    pending_files,
                    download_dir,
                    save_as,
                    start_immediately,
                    peer_limit,
                    ..
                } => (
                    uri,
                    pending_files,
                    download_dir,
                    save_as,
                    start_immediately,
                    peer_limit,
                ),
                _ => return,
            };
        let uris: Vec<String> = uri
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        if uris.is_empty() && pending_files.is_empty() {
            self.status_message = Some(
                tr(
                    self.lang(),
                    "Please enter a Magnet/URL or select a .torrent file",
                    "请输入磁力链接 / URL 或选择 .torrent 文件",
                )
                .into(),
            );
            cx.notify();
            return;
        }
        let paused = !start_immediately;
        let peer_lim = peer_limit.trim().parse::<u64>().ok().filter(|&v| v > 0);
        let dir_opt = if download_dir.trim().is_empty() {
            None
        } else {
            Some(download_dir.trim().to_string())
        };
        let save_as_opt = if save_as.trim().is_empty() {
            None
        } else {
            Some(save_as.trim().to_string())
        };

        self.modal = ActiveModal::None;
        self.active_input = ActiveInput::None;
        self.text_edit.borrow_mut().dragging = None;
        cx.notify();
        self.dispatch_add_torrents(
            pending_files,
            uris,
            dir_opt,
            save_as_opt,
            paused,
            peer_lim,
            cx,
        );
    }

    pub fn open_remove_modal(&mut self, cx: &mut gpui::Context<Self>) {
        self.open_remove_modal_with_delete(false, cx);
    }

    pub fn open_remove_modal_with_delete(
        &mut self,
        delete_local_data: bool,
        cx: &mut gpui::Context<Self>,
    ) {
        self.close_all_popups();
        let ids = self.selected_ids();
        if ids.is_empty() {
            return;
        }
        let name = if ids.len() == 1 {
            self.state
                .torrents
                .iter()
                .find(|t| t.id == ids[0])
                .map(|t| t.name.clone())
                .unwrap_or_else(|| format!("#{}", ids[0]))
        } else {
            match self.lang() {
                UiLanguage::English => format!("{} selected torrents", ids.len()),
                UiLanguage::Chinese => format!("已选中的 {} 个任务", ids.len()),
            }
        };
        self.modal = ActiveModal::RemoveConfirm {
            ids,
            name,
            delete_local_data,
        };
        self.active_input = ActiveInput::None;
        cx.notify();
    }

    pub fn confirm_remove_torrent(&mut self, cx: &mut gpui::Context<Self>) {
        let (ids, name, delete_local_data) = match self.modal.clone() {
            ActiveModal::RemoveConfirm {
                ids,
                name,
                delete_local_data,
            } => (ids, name, delete_local_data),
            _ => return,
        };
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        let ids_removed = ids.clone();
        self.modal = ActiveModal::None;
        self.active_input = ActiveInput::None;
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.torrent_remove(&ids, delete_local_data).await);
            });
            let result = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(()) => {
                        this.status_message = Some(format!("Removed: {}", name));
                        for id in &ids_removed {
                            this.state.selected_torrent_ids.remove(id);
                            if this.state.selected_torrent_id == Some(*id) {
                                this.state.selected_torrent_id = None;
                            }
                        }
                    }
                    Err(e) => this.status_message = Some(format!("Remove failed: {}", e)),
                }
                this.trigger_poll(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn open_move_location_modal(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        let ids = self.selected_ids();
        if ids.is_empty() {
            return;
        }
        let first = self
            .state
            .selected_torrent()
            .cloned()
            .or_else(|| self.state.torrents.iter().find(|t| t.id == ids[0]).cloned());
        let Some(t) = first else {
            return;
        };
        let name = if ids.len() == 1 {
            t.name
        } else {
            format!("{} selected torrents", ids.len())
        };
        self.modal = ActiveModal::MoveLocation {
            ids,
            name,
            location: t.download_dir,
            move_data: true,
        };
        self.focus_input(ActiveInput::MoveLocationPath, false);
        cx.notify();
    }

    pub fn submit_move_location(&mut self, cx: &mut gpui::Context<Self>) {
        let (ids, location, move_data) = match self.modal.clone() {
            ActiveModal::MoveLocation {
                ids,
                location,
                move_data,
                ..
            } => (ids, location, move_data),
            _ => return,
        };
        let location = location.trim().to_string();
        if location.is_empty() {
            return;
        }
        self.state.record_folder_history(&location);
        self.persist_config();
        self.modal = ActiveModal::None;
        self.active_input = ActiveInput::None;
        self.status_message =
            Some(tr(self.lang(), "Updating data location...", "正在更新数据位置...").into());
        cx.notify();

        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(
                    client
                        .torrent_set_location(&ids, &location, move_data)
                        .await,
                );
            });
            let res = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(()) => {
                        this.status_message =
                            Some(tr(this.lang(), "Data location updated", "已更新数据位置").into())
                    }
                    Err(e) => this.status_message = Some(format!("Set location failed: {}", e)),
                }
                this.trigger_poll(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// 打开重命名弹窗 (`F2`)
    pub fn open_rename_modal(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        let Some(t) = self.state.selected_torrent().cloned() else {
            return;
        };
        self.modal = ActiveModal::RenameTorrent {
            id: t.id,
            old_path: t.name.clone(),
            new_name: t.name,
        };
        self.focus_input(ActiveInput::RenameNewName, false);
        cx.notify();
    }

    pub fn submit_rename(&mut self, cx: &mut gpui::Context<Self>) {
        let (id, old_path, new_name) = match self.modal.clone() {
            ActiveModal::RenameTorrent {
                id,
                old_path,
                new_name,
            } => (id, old_path, new_name),
            _ => return,
        };
        let trimmed = new_name.trim().to_string();
        if trimmed.is_empty() || trimmed == old_path {
            self.modal = ActiveModal::None;
            self.active_input = ActiveInput::None;
            cx.notify();
            return;
        }
        self.modal = ActiveModal::None;
        self.active_input = ActiveInput::None;
        cx.notify();

        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.torrent_rename_path(id, &old_path, &trimmed).await);
            });
            let res = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(()) => {
                        this.status_message =
                            Some(tr(this.lang(), "Renamed torrent", "已完成重命名").into())
                    }
                    Err(e) => this.status_message = Some(format!("Rename failed: {}", e)),
                }
                this.trigger_poll(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// 打开种子属性弹窗 (`Alt+Enter`)：单种限速、分享率、空闲时间、优先级、最大连接数、标签
    pub fn open_torrent_properties_modal(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        let ids = self.selected_ids();
        if ids.is_empty() {
            return;
        }
        let first = self
            .state
            .selected_torrent()
            .cloned()
            .or_else(|| self.state.torrents.iter().find(|t| t.id == ids[0]).cloned());
        let Some(t) = first else {
            return;
        };
        let title = if ids.len() == 1 {
            t.name.clone()
        } else {
            format!("{} selected torrents", ids.len())
        };
        self.modal = ActiveModal::TorrentProperties {
            ids,
            title,
            honors_session_limits: t.honors_session_limits,
            download_limited: t.download_limited,
            download_limit_kbps: t.download_limit_kbps.to_string(),
            upload_limited: t.upload_limited,
            upload_limit_kbps: t.upload_limit_kbps.to_string(),
            seed_ratio_mode: t.seed_ratio_mode,
            seed_ratio_limit: format!("{:.2}", t.seed_ratio_limit),
            seed_idle_mode: t.seed_idle_mode,
            seed_idle_limit: t.seed_idle_limit.to_string(),
            peer_limit: t.peer_limit.to_string(),
            bandwidth_priority: t.bandwidth_priority,
            labels: t.labels.join(", "),
        };
        self.active_input = ActiveInput::None;
        cx.notify();
    }

    pub fn submit_torrent_properties(&mut self, cx: &mut gpui::Context<Self>) {
        let modal = self.modal.clone();
        let ActiveModal::TorrentProperties {
            ids,
            honors_session_limits,
            download_limited,
            download_limit_kbps,
            upload_limited,
            upload_limit_kbps,
            seed_ratio_mode,
            seed_ratio_limit,
            seed_idle_mode,
            seed_idle_limit,
            peer_limit,
            bandwidth_priority,
            labels,
            ..
        } = modal
        else {
            return;
        };

        let parsed_labels: Vec<String> = labels
            .split([',', ';'])
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let args = serde_json::json!({
            "honorsSessionLimits": honors_session_limits,
            "downloadLimited": download_limited,
            "downloadLimit": download_limit_kbps.trim().parse::<u64>().unwrap_or(0),
            "uploadLimited": upload_limited,
            "uploadLimit": upload_limit_kbps.trim().parse::<u64>().unwrap_or(0),
            "seedRatioMode": seed_ratio_mode,
            "seedRatioLimit": seed_ratio_limit.trim().parse::<f64>().unwrap_or(2.0),
            "seedIdleMode": seed_idle_mode,
            "seedIdleLimit": seed_idle_limit.trim().parse::<u64>().unwrap_or(30),
            "peer-limit": peer_limit.trim().parse::<u64>().unwrap_or(50),
            "bandwidthPriority": bandwidth_priority,
            "labels": parsed_labels,
        });

        self.modal = ActiveModal::None;
        self.active_input = ActiveInput::None;
        cx.notify();

        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.torrent_set(&ids, args).await);
            });
            let res = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(()) => {
                        this.status_message = Some(
                            tr(this.lang(), "Torrent properties saved", "已保存种子属性").into(),
                        )
                    }
                    Err(e) => {
                        this.status_message = Some(format!("Save properties failed: {}", e))
                    }
                }
                this.trigger_poll(cx);
                cx.notify();
            });
        })
        .detach();
    }

    // ==================== 列配置 / 视图选项 / 语言 ====================

    pub fn open_setup_columns_modal(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        self.modal = ActiveModal::SetupColumns;
        self.active_input = ActiveInput::None;
        cx.notify();
    }

    pub fn toggle_column_visible(&mut self, index: usize, cx: &mut gpui::Context<Self>) {
        if let Some(col) = self.state.config.columns.get_mut(index) {
            // Name 列始终保持可见，防止空表
            if col.id == core_model::SortColumn::Name {
                return;
            }
            col.visible = !col.visible;
            self.persist_config();
            cx.notify();
        }
    }

    pub fn move_column_order(&mut self, index: usize, up: bool, cx: &mut gpui::Context<Self>) {
        let len = self.state.config.columns.len();
        if up && index > 0 {
            self.state.config.columns.swap(index, index - 1);
            self.persist_config();
            cx.notify();
        } else if !up && index + 1 < len {
            self.state.config.columns.swap(index, index + 1);
            self.persist_config();
            cx.notify();
        }
    }

    pub fn reset_columns_default(&mut self, cx: &mut gpui::Context<Self>) {
        self.state.config.columns = ColumnConfig::default_columns();
        self.persist_config();
        cx.notify();
    }

    pub fn toggle_language(&mut self, cx: &mut gpui::Context<Self>) {
        self.state.config.language = match self.state.config.language {
            UiLanguage::English => UiLanguage::Chinese,
            UiLanguage::Chinese => UiLanguage::English,
        };
        self.persist_config();
        cx.notify();
    }

    // ==================== GeoIP IPv4/IPv6 数据库手动更新 & 关于 / 快捷键 ====================

    pub fn open_geoip_manager_modal(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        self.modal = ActiveModal::GeoIpManager {
            v4_url: self.state.config.geoip_v4_url.clone(),
            v6_url: self.state.config.geoip_v6_url.clone(),
            updating: false,
            status_text: None,
        };
        self.active_input = ActiveInput::None;
        cx.notify();
    }

    pub fn start_geoip_online_update(&mut self, cx: &mut gpui::Context<Self>) {
        let lang = self.lang();
        let (v4_url, v6_url) = match &mut self.modal {
            ActiveModal::GeoIpManager {
                v4_url,
                v6_url,
                updating,
                status_text,
            } => {
                if *updating {
                    return;
                }
                *updating = true;
                *status_text = Some(
                    tr(
                        lang,
                        "Downloading GeoIP IPv4 & IPv6 databases...",
                        "正在下载 GeoIP IPv4 / IPv6 数据库...",
                    )
                    .into(),
                );
                (v4_url.clone(), v6_url.clone())
            }
            _ => return,
        };
        self.state.config.geoip_v4_url = v4_url.clone();
        self.state.config.geoip_v6_url = v6_url.clone();
        self.persist_config();
        cx.notify();

        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let res = rpc_core::geoip::download_and_install_geoip(&v4_url, &v6_url).await;
                let _ = tx.send(res);
            });
            let res = rx
                .await
                .unwrap_or_else(|_| Err("GeoIP update task cancelled".into()));
            let _ = this.update(cx, |this, cx| {
                if let ActiveModal::GeoIpManager {
                    updating,
                    status_text,
                    ..
                } = &mut this.modal
                {
                    *updating = false;
                    match res {
                        Ok((_, summary)) => {
                            *status_text = Some(format!("✓ {}", summary));
                            this.status_message = Some(summary);
                        }
                        Err(e) => {
                            *status_text = Some(format!("× {}", e));
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn import_local_geoip(&mut self, is_v6: bool, cx: &mut gpui::Context<Self>) {
        let prompt_txt = if is_v6 {
            "Select GeoIPv6.dat or GeoIPv6.dat.gz"
        } else {
            "Select GeoIP.dat or GeoIP.dat.gz"
        };
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(prompt_txt.into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let res = rpc_core::geoip::import_local_geoip_file(&path, is_v6);
            let _ = this.update(cx, |this, cx| {
                let msg = match res {
                    Ok(_) => {
                        if is_v6 {
                            "✓ Imported and reloaded GeoIPv6.dat".to_string()
                        } else {
                            "✓ Imported and reloaded GeoIP.dat".to_string()
                        }
                    }
                    Err(e) => format!("× Import failed: {}", e),
                };
                if let ActiveModal::GeoIpManager { status_text, .. } = &mut this.modal {
                    *status_text = Some(msg.clone());
                }
                this.status_message = Some(msg);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn open_about_modal(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        self.modal = ActiveModal::About;
        self.active_input = ActiveInput::None;
        cx.notify();
    }

    #[allow(dead_code)]
    pub fn open_shortcuts_modal(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        self.modal = ActiveModal::Shortcuts;
        self.active_input = ActiveInput::None;
        cx.notify();
    }

    pub fn open_external_url(&mut self, url: &str, cx: &mut gpui::Context<Self>) {
        self.active_top_menu = None;
        cx.open_url(url);
        cx.notify();
    }

    pub fn run_quick_blocklist_update(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        self.status_message =
            Some(tr(self.lang(), "Updating IP blocklist...", "正在更新 IP 黑名单...").into());
        cx.notify();
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.blocklist_update().await);
            });
            let res = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                this.status_message = Some(match res {
                    Ok(n) => format!("Blocklist updated: {} rules", n),
                    Err(e) => format!("Blocklist update failed: {}", e),
                });
                cx.notify();
            });
        })
        .detach();
    }

    pub fn run_quick_port_test(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        self.status_message = Some(tr(self.lang(), "Testing incoming port...", "正在测试传入端口...").into());
        cx.notify();
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.port_test().await);
            });
            let res = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                let lang = this.lang();
                this.status_message = Some(match res {
                    Ok(true) => tr(lang, "✓ Incoming port is open", "✓ 传入端口已开放").into(),
                    Ok(false) => tr(lang, "× Incoming port is closed", "× 传入端口未开放").into(),
                    Err(e) => format!("Port test failed: {}", e),
                });
                cx.notify();
            });
        })
        .detach();
    }

    // ==================== Transmission 远程选项 & 应用选项 ====================

    pub fn open_transmission_options_modal(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        let info = self.state.session_info.clone().unwrap_or_default();
        self.modal = ActiveModal::TransmissionOptions {
            tab: 0,
            download_dir: info.download_dir,
            rename_partial_files: info.rename_partial_files,
            incomplete_dir_enabled: info.incomplete_dir_enabled,
            incomplete_dir: info.incomplete_dir,
            seed_ratio_limited: info.seed_ratio_limited,
            seed_ratio_limit: format!("{:.2}", info.seed_ratio_limit),
            idle_seeding_limit_enabled: info.idle_seeding_limit_enabled,
            idle_seeding_limit: info.idle_seeding_limit.to_string(),
            cache_size_mb: info.cache_size_mb.to_string(),
            peer_port: info.peer_port.to_string(),
            peer_port_random_on_start: info.peer_port_random_on_start,
            port_forwarding_enabled: info.port_forwarding_enabled,
            dht_enabled: info.dht_enabled,
            pex_enabled: info.pex_enabled,
            lpd_enabled: info.lpd_enabled,
            utp_enabled: info.utp_enabled,
            encryption: if info.encryption.is_empty() {
                "preferred".to_string()
            } else {
                info.encryption
            },
            peer_limit_global: info.peer_limit_global.to_string(),
            peer_limit_per_torrent: info.peer_limit_per_torrent.to_string(),
            speed_limit_down_enabled: info.speed_limit_down_enabled,
            speed_limit_down_kbps: info.speed_limit_down_kbps.to_string(),
            speed_limit_up_enabled: info.speed_limit_up_enabled,
            speed_limit_up_kbps: info.speed_limit_up_kbps.to_string(),
            alt_speed_down_kbps: info.alt_speed_down_kbps.to_string(),
            alt_speed_up_kbps: info.alt_speed_up_kbps.to_string(),
            download_queue_enabled: info.download_queue_enabled,
            download_queue_size: info.download_queue_size.to_string(),
            seed_queue_enabled: info.seed_queue_enabled,
            seed_queue_size: info.seed_queue_size.to_string(),
            queue_stalled_enabled: info.queue_stalled_enabled,
            queue_stalled_minutes: info.queue_stalled_minutes.to_string(),
            blocklist_enabled: info.blocklist_enabled,
            blocklist_url: info.blocklist_url,
            blocklist_size: info.blocklist_size,
            blocklist_status: None,
            port_test_status: None,
        };
        self.active_input = ActiveInput::None;
        cx.notify();
    }

    pub fn run_port_test(&mut self, cx: &mut gpui::Context<Self>) {
        let lang = self.lang();
        if let ActiveModal::TransmissionOptions {
            port_test_status, ..
        } = &mut self.modal
        {
            *port_test_status = Some(tr(lang, "Testing port...", "正在测试端口...").into());
        }
        cx.notify();
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.port_test().await);
            });
            let res = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                let lang = this.lang();
                if let ActiveModal::TransmissionOptions {
                    port_test_status, ..
                } = &mut this.modal
                {
                    *port_test_status = Some(match res {
                        Ok(true) => tr(lang, "✓ Port is open", "✓ 端口已开放").into(),
                        Ok(false) => tr(lang, "× Port is closed", "× 端口未开放").into(),
                        Err(e) => format!("Test failed: {}", e),
                    });
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn run_blocklist_update(&mut self, cx: &mut gpui::Context<Self>) {
        let lang = self.lang();
        if let ActiveModal::TransmissionOptions {
            blocklist_status, ..
        } = &mut self.modal
        {
            *blocklist_status =
                Some(tr(lang, "Updating blocklist...", "正在更新黑名单...").into());
        }
        cx.notify();
        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.blocklist_update().await);
            });
            let res = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                if let ActiveModal::TransmissionOptions {
                    blocklist_size,
                    blocklist_status,
                    ..
                } = &mut this.modal
                {
                    match res {
                        Ok(count) => {
                            *blocklist_size = count;
                            *blocklist_status =
                                Some(format!("✓ Updated: {} rules", count));
                        }
                        Err(e) => {
                            *blocklist_status = Some(format!("Update failed: {}", e));
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn submit_transmission_options(&mut self, cx: &mut gpui::Context<Self>) {
        let modal = self.modal.clone();
        let ActiveModal::TransmissionOptions {
            download_dir,
            rename_partial_files,
            incomplete_dir_enabled,
            incomplete_dir,
            seed_ratio_limited,
            seed_ratio_limit,
            idle_seeding_limit_enabled,
            idle_seeding_limit,
            cache_size_mb,
            peer_port,
            peer_port_random_on_start,
            port_forwarding_enabled,
            dht_enabled,
            pex_enabled,
            lpd_enabled,
            utp_enabled,
            encryption,
            peer_limit_global,
            peer_limit_per_torrent,
            speed_limit_down_enabled,
            speed_limit_down_kbps,
            speed_limit_up_enabled,
            speed_limit_up_kbps,
            alt_speed_down_kbps,
            alt_speed_up_kbps,
            download_queue_enabled,
            download_queue_size,
            seed_queue_enabled,
            seed_queue_size,
            queue_stalled_enabled,
            queue_stalled_minutes,
            blocklist_enabled,
            blocklist_url,
            ..
        } = modal
        else {
            return;
        };

        let args = serde_json::json!({
            "download-dir": download_dir.trim(),
            "rename-partial-files": rename_partial_files,
            "incomplete-dir-enabled": incomplete_dir_enabled,
            "incomplete-dir": incomplete_dir.trim(),
            "seedRatioLimited": seed_ratio_limited,
            "seedRatioLimit": seed_ratio_limit.trim().parse::<f64>().unwrap_or(2.0),
            "idle-seeding-limit-enabled": idle_seeding_limit_enabled,
            "idle-seeding-limit": idle_seeding_limit.trim().parse::<u64>().unwrap_or(30),
            "cache-size-mb": cache_size_mb.trim().parse::<u64>().unwrap_or(4),
            "peer-port": peer_port.trim().parse::<u16>().unwrap_or(51413),
            "peer-port-random-on-start": peer_port_random_on_start,
            "port-forwarding-enabled": port_forwarding_enabled,
            "dht-enabled": dht_enabled,
            "pex-enabled": pex_enabled,
            "lpd-enabled": lpd_enabled,
            "utp-enabled": utp_enabled,
            "encryption": encryption,
            "peer-limit-global": peer_limit_global.trim().parse::<u64>().unwrap_or(200),
            "peer-limit-per-torrent": peer_limit_per_torrent.trim().parse::<u64>().unwrap_or(50),
            "speed-limit-down-enabled": speed_limit_down_enabled,
            "speed-limit-down": speed_limit_down_kbps.trim().parse::<u64>().unwrap_or(0),
            "speed-limit-up-enabled": speed_limit_up_enabled,
            "speed-limit-up": speed_limit_up_kbps.trim().parse::<u64>().unwrap_or(0),
            "alt-speed-down": alt_speed_down_kbps.trim().parse::<u64>().unwrap_or(50),
            "alt-speed-up": alt_speed_up_kbps.trim().parse::<u64>().unwrap_or(50),
            "download-queue-enabled": download_queue_enabled,
            "download-queue-size": download_queue_size.trim().parse::<u64>().unwrap_or(5),
            "seed-queue-enabled": seed_queue_enabled,
            "seed-queue-size": seed_queue_size.trim().parse::<u64>().unwrap_or(10),
            "queue-stalled-enabled": queue_stalled_enabled,
            "queue-stalled-minutes": queue_stalled_minutes.trim().parse::<u64>().unwrap_or(30),
            "blocklist-enabled": blocklist_enabled,
            "blocklist-url": blocklist_url.trim(),
        });

        self.modal = ActiveModal::None;
        self.active_input = ActiveInput::None;
        self.status_message = Some(
            tr(
                self.lang(),
                "Saving Transmission options...",
                "正在保存 Transmission 远程选项...",
            )
            .into(),
        );
        cx.notify();

        let client = self.rpc_client.clone();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = tx.send(client.session_set(args).await);
            });
            let res = rx
                .await
                .unwrap_or_else(|_| Err(rpc_core::RpcError::Remote("RPC channel closed".into())));
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(()) => {
                        this.status_message = Some(
                            tr(
                                this.lang(),
                                "Transmission options saved",
                                "已保存 Transmission 远程选项",
                            )
                            .into(),
                        )
                    }
                    Err(e) => this.status_message = Some(format!("Save options failed: {}", e)),
                }
                this.trigger_poll(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn open_app_options_modal(&mut self, cx: &mut gpui::Context<Self>) {
        self.close_all_popups();
        let cfg = &self.state.config;
        let (map_remote, map_local) = cfg.path_mappings.first().cloned().unwrap_or_default();
        self.modal = ActiveModal::AppOptions {
            tab: 0,
            poll_seconds: (cfg.poll_interval_ms / 1000).max(1).to_string(),
            min_poll_seconds: (cfg.minimized_poll_interval_ms / 1000).max(1).to_string(),
            use_avg_speed_eta: cfg.use_avg_speed_eta,
            show_add_dialog: cfg.show_add_dialog,
            delete_torrent_after_add: cfg.delete_torrent_after_add,
            watch_clipboard: cfg.watch_clipboard,
            map_remote,
            map_local,
        };
        self.active_input = ActiveInput::None;
        cx.notify();
    }

    pub fn submit_app_options(&mut self, cx: &mut gpui::Context<Self>) {
        let modal = self.modal.clone();
        let ActiveModal::AppOptions {
            poll_seconds,
            min_poll_seconds,
            use_avg_speed_eta,
            show_add_dialog,
            delete_torrent_after_add,
            watch_clipboard,
            map_remote,
            map_local,
            ..
        } = modal
        else {
            return;
        };

        let poll_ms = poll_seconds.trim().parse::<u64>().unwrap_or(2).clamp(1, 300) * 1000;
        let min_poll_ms =
            min_poll_seconds.trim().parse::<u64>().unwrap_or(20).clamp(1, 600) * 1000;
        self.state.config.poll_interval_ms = poll_ms;
        self.state.config.minimized_poll_interval_ms = min_poll_ms;
        self.state.config.use_avg_speed_eta = use_avg_speed_eta;
        self.state.config.show_add_dialog = show_add_dialog;
        self.state.config.delete_torrent_after_add = delete_torrent_after_add;
        self.state.config.watch_clipboard = watch_clipboard;
        if !map_remote.trim().is_empty() && !map_local.trim().is_empty() {
            self.state.config.path_mappings =
                vec![(map_remote.trim().to_string(), map_local.trim().to_string())];
        } else {
            self.state.config.path_mappings.clear();
        }
        self.persist_config();
        self.modal = ActiveModal::None;
        self.active_input = ActiveInput::None;
        self.status_message = Some(
            tr(self.lang(), "Application options saved", "已保存应用程序选项").into(),
        );
        cx.notify();
    }

    // ==================== 皮肤与日夜切换 ====================

    pub fn select_skin_group(&mut self, group: SkinGroup, cx: &mut gpui::Context<Self>) {
        self.state.set_skin_group(group);
        self.skin_menu_open = false;
        self.persist_config();
        cx.notify();
    }

    pub fn set_default_dark_variant(
        &mut self,
        variant: DefaultDarkVariant,
        cx: &mut gpui::Context<Self>,
    ) {
        self.state.set_default_dark_variant(variant);
        self.persist_config();
        cx.notify();
    }

    pub fn select_theme_preset(&mut self, theme_id: ThemeId, cx: &mut gpui::Context<Self>) {
        self.state.set_theme(theme_id);
        self.persist_config();
        cx.notify();
    }

    pub fn toggle_dark_light(&mut self, cx: &mut gpui::Context<Self>) {
        self.state.toggle_dark_light();
        self.persist_config();
        cx.notify();
    }

    // ==================== 文本输入控件 ====================

    /// 聚焦到指定输入框并初始化光标（`select_all = true` 时全选整段文本）
    pub fn focus_input(&mut self, target: ActiveInput, select_all: bool) {
        self.active_input = target;
        let text = self.input_text_clone(target);
        let mut ed = self.text_edit.borrow_mut();
        ed.dragging = None;
        if select_all {
            ed.select_all(&text);
            ed.scroll_x = 0.0;
        } else {
            ed.set_cursor_to_end(&text);
        }
    }

    fn input_text_clone(&mut self, target: ActiveInput) -> String {
        let saved = self.active_input;
        self.active_input = target;
        let out = self
            .active_input_text_mut()
            .map(|s| s.clone())
            .unwrap_or_default();
        self.active_input = saved;
        out
    }

    /// 渲染带 GPU 精确选区高亮、光标与水平滚动的单行文本画布（全应用输入框与搜索栏共用）
    pub fn render_selectable_text_canvas(
        &self,
        target: ActiveInput,
        value: &str,
        placeholder: &'static str,
        effective_masked: bool,
        theme: &ThemeTokens,
    ) -> gpui::Canvas<(Option<ShapedLine>, Option<ShapedLine>, f32, Option<(f32, f32)>, Option<f32>)> {
        let focused = self.active_input == target;
        let real_value = value.to_string();
        let display_str = build_display_string(&real_value, effective_masked);
        let placeholder_str = placeholder.to_string();
        let text_color: Hsla = theme.text_primary_color().into();
        let muted_color: Hsla = theme.text_muted_color().into();
        let sel_bg = theme.accent_primary_color().alpha(0.32);
        let caret_color = theme.accent_primary_color();
        let edit_rc = self.text_edit.clone();

        canvas(
            move |bounds, window, _cx| {
                let ui_font = font(UI_FONT_FAMILY);
                let font_size = px(12.0);
                let shaped = if display_str.is_empty() {
                    window.text_system().shape_line(
                        SharedString::from(""),
                        font_size,
                        &[],
                        None,
                    )
                } else {
                    window.text_system().shape_line(
                        SharedString::from(display_str.clone()),
                        font_size,
                        &[TextRun {
                            len: display_str.len(),
                            font: ui_font.clone(),
                            color: text_color,
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        }],
                        None,
                    )
                };

                let placeholder_line = if display_str.is_empty() && !placeholder_str.is_empty() {
                    Some(window.text_system().shape_line(
                        SharedString::from(placeholder_str.clone()),
                        font_size,
                        &[TextRun {
                            len: placeholder_str.len(),
                            font: ui_font,
                            color: muted_color,
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        }],
                        None,
                    ))
                } else {
                    None
                };

                let vw = f32::from(bounds.size.width);
                let line_w = f32::from(shaped.width());
                let (scroll_x, sel_px, caret_px) = {
                    let mut ed = edit_rc.borrow_mut();
                    if focused {
                        let disp_cursor =
                            real_to_display_idx(&real_value, ed.cursor, effective_masked);
                        let cx_px = f32::from(shaped.x_for_index(disp_cursor));
                        ed.ensure_cursor_visible(cx_px, line_w, vw);
                        let sx = ed.scroll_x;
                        let (lo, hi) = ed.selection_range(&real_value);
                        let sel_range = if lo < hi {
                            let d_lo = real_to_display_idx(&real_value, lo, effective_masked);
                            let d_hi = real_to_display_idx(&real_value, hi, effective_masked);
                            Some((
                                f32::from(shaped.x_for_index(d_lo)),
                                f32::from(shaped.x_for_index(d_hi)),
                            ))
                        } else {
                            None
                        };
                        ed.layouts.insert(
                            target,
                            InputLayoutCache {
                                bounds,
                                line: shaped.clone(),
                                scroll_x: sx,
                                masked: effective_masked,
                            },
                        );
                        (sx, sel_range, Some(cx_px))
                    } else {
                        ed.layouts.insert(
                            target,
                            InputLayoutCache {
                                bounds,
                                line: shaped.clone(),
                                scroll_x: 0.0,
                                masked: effective_masked,
                            },
                        );
                        (0.0, None, None)
                    }
                };

                (
                    if display_str.is_empty() {
                        None
                    } else {
                        Some(shaped)
                    },
                    placeholder_line,
                    scroll_x,
                    sel_px,
                    caret_px,
                )
            },
            move |bounds, (text_line, ph_line, scroll_x, sel_px, caret_px), window, cx| {
                let line_height = px(18.0);
                let text_y = bounds.origin.y + (bounds.size.height - line_height) * 0.5;
                window.with_content_mask(Some(ContentMask { bounds }), |window| {
                    // 1. 选区高亮背景
                    if let Some((x0, x1)) = sel_px {
                        let sx = bounds.origin.x + px(x0 - scroll_x);
                        let sw = px((x1 - x0).max(2.0));
                        let sel_bounds = Bounds::new(
                            point(sx, bounds.origin.y + px(5.0)),
                            size(sw, (bounds.size.height - px(10.0)).max(px(14.0))),
                        );
                        window.paint_quad(fill(sel_bounds, sel_bg));
                    }

                    // 2. 文本或占位符
                    if let Some(line) = text_line {
                        let _ = line.paint(
                            point(bounds.origin.x - px(scroll_x), text_y),
                            line_height,
                            TextAlign::Left,
                            None,
                            window,
                            cx,
                        );
                    } else if let Some(ph) = ph_line {
                        let _ = ph.paint(
                            point(bounds.origin.x, text_y),
                            line_height,
                            TextAlign::Left,
                            None,
                            window,
                            cx,
                        );
                    }

                    // 3. 光标竖线
                    if let Some(cx_px) = caret_px {
                        let caret_x = bounds.origin.x + px((cx_px - scroll_x).max(0.0));
                        let caret_h = px(14.0);
                        let caret_y = bounds.origin.y + (bounds.size.height - caret_h) * 0.5;
                        let caret_bounds = Bounds::new(
                            point(caret_x, caret_y),
                            size(px(1.5), caret_h),
                        );
                        window.paint_quad(fill(caret_bounds, caret_color));
                    }
                });
            },
        )
        .flex_1()
        .min_w_0()
        .h_full()
    }

    /// 鼠标按下输入框：精确落点光标、Shift 扩选、双击选词、三击全选、开启鼠标拖拽选区
    pub fn handle_text_input_mouse_down(
        &mut self,
        target: ActiveInput,
        ev: &MouseDownEvent,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let was_focused = self.active_input == target;
        self.active_input = target;
        self.focus_handle.focus(window, cx);
        let text = self.input_text_clone(target);

        let now = std::time::Instant::now();
        let mut ed = self.text_edit.borrow_mut();
        let idx = ed.hit_test_x(target, &text, ev.position.x);

        let click_count = match ed.last_click {
            Some((prev_t, prev_time, prev_cnt))
                if prev_t == target && now.duration_since(prev_time).as_millis() <= 380 =>
            {
                if prev_cnt >= 3 { 1 } else { prev_cnt + 1 }
            }
            _ => 1,
        };
        ed.last_click = Some((target, now, click_count));

        if ev.modifiers.shift && was_focused {
            ed.move_to(&text, idx, true);
            ed.dragging = Some(target);
        } else if click_count == 2 {
            let (ws, we) = word_range_at(&text, idx);
            ed.anchor = ws;
            ed.cursor = we;
            ed.dragging = None;
        } else if click_count >= 3 {
            ed.select_all(&text);
            ed.dragging = None;
        } else {
            ed.anchor = idx;
            ed.cursor = idx;
            ed.dragging = Some(target);
        }
        drop(ed);
        cx.stop_propagation();
        cx.notify();
    }

    pub fn render_text_input_box(
        &mut self,
        id: &'static str,
        value: &str,
        placeholder: &'static str,
        target: ActiveInput,
        masked: bool,
        theme: &ThemeTokens,
        cx: &mut gpui::Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let focused = self.active_input == target;
        let border_color = if focused {
            theme.accent_primary_color()
        } else {
            theme.border_subtle_color()
        };
        let is_password_field =
            masked && matches!(target, ActiveInput::ConnPassword | ActiveInput::ConnProxyPass);
        let revealed = match target {
            ActiveInput::ConnPassword => self.show_conn_password,
            ActiveInput::ConnProxyPass => self.show_proxy_password,
            _ => false,
        };
        let effective_masked = masked && !revealed;
        let is_empty = value.is_empty();

        let text_canvas = self.render_selectable_text_canvas(
            target,
            value,
            placeholder,
            effective_masked,
            theme,
        );

        let mut input = div()
            .id(id)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .w_full()
            .h(px(32.0))
            .px(px(10.0))
            .bg(theme.bg_canvas_color())
            .border_1()
            .border_color(border_color)
            .rounded(px(6.0))
            .font_family(UI_FONT_FAMILY)
            .text_size(px(12.0))
            .cursor_text()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                    this.handle_text_input_mouse_down(target, ev, window, cx);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.text_edit.borrow_mut().dragging = None;
                }),
            )
            .child(text_canvas);

        // 在「另存为」和「保存目录」非空时提供一键清空 ×，方便快速改名
        if !is_empty && matches!(target, ActiveInput::AddSaveAs | ActiveInput::AddDownloadDir) {
            let clear_id: &'static str = match target {
                ActiveInput::AddSaveAs => "btn-clear-save-as",
                _ => "btn-clear-add-dir",
            };
            input = input.child(
                div()
                    .id(clear_id)
                    .w(px(20.0))
                    .h(px(20.0))
                    .flex_shrink_0()
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .text_size(px(13.0))
                    .text_color(theme.text_muted_color())
                    .hover(|s| {
                        s.bg(theme.bg_row_hover_color())
                            .text_color(theme.text_primary_color())
                    })
                    .child("×")
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.active_input = target;
                        if let Some(val) = this.active_input_text_mut() {
                            val.clear();
                        }
                        this.text_edit.borrow_mut().set_cursor_to_end("");
                        cx.stop_propagation();
                        cx.notify();
                    })),
            );
        }

        if is_password_field {
            let eye_icon = render_ui_icon(
                if revealed { UiIcon::EyeOff } else { UiIcon::Eye },
                if revealed {
                    theme.accent_primary
                } else {
                    theme.text_muted
                },
                15.0,
                &mut self.icon_cache,
                cx,
            );
            let eye_id: &'static str = match target {
                ActiveInput::ConnPassword => "btn-eye-conn-pass",
                ActiveInput::ConnProxyPass => "btn-eye-proxy-pass",
                _ => "btn-eye-pass",
            };
            input = input.child(
                div()
                    .id(eye_id)
                    .w(px(22.0))
                    .h(px(22.0))
                    .flex_shrink_0()
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.bg_row_hover_color()))
                    .child(eye_icon)
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        match target {
                            ActiveInput::ConnPassword => {
                                this.show_conn_password = !this.show_conn_password;
                            }
                            ActiveInput::ConnProxyPass => {
                                this.show_proxy_password = !this.show_proxy_password;
                            }
                            _ => {}
                        }
                        cx.stop_propagation();
                        cx.notify();
                    })),
            );
        }

        input
    }

    /// 返回当前模态框从上到下、从左到右的输入框 Tab 顺序
    fn modal_input_order(&self) -> Vec<ActiveInput> {
        match &self.modal {
            ActiveModal::ConnectionManager { tab, .. } => {
                if *tab == 0 {
                    vec![
                        ActiveInput::ConnName,
                        ActiveInput::ConnHost,
                        ActiveInput::ConnPort,
                        ActiveInput::ConnRpcPath,
                        ActiveInput::ConnUsername,
                        ActiveInput::ConnPassword,
                    ]
                } else {
                    vec![
                        ActiveInput::ConnProxyHost,
                        ActiveInput::ConnProxyPort,
                        ActiveInput::ConnProxyUser,
                        ActiveInput::ConnProxyPass,
                        ActiveInput::ConnPathMap,
                        ActiveInput::ConnDownSpeeds,
                        ActiveInput::ConnUpSpeeds,
                    ]
                }
            }
            ActiveModal::AddTorrent { pending_files, .. } => {
                if pending_files.is_empty() {
                    vec![
                        ActiveInput::AddUri,
                        ActiveInput::AddDownloadDir,
                        ActiveInput::AddPeerLimit,
                    ]
                } else {
                    vec![
                        ActiveInput::AddDownloadDir,
                        ActiveInput::AddTemplate,
                        ActiveInput::AddSaveAs,
                        ActiveInput::AddPeerLimit,
                    ]
                }
            }
            ActiveModal::MoveLocation { .. } => vec![ActiveInput::MoveLocationPath],
            ActiveModal::RenameTorrent { .. } => vec![ActiveInput::RenameNewName],
            ActiveModal::SetLabels { .. } => vec![ActiveInput::SetLabelsInput],
            ActiveModal::AddTracker { .. } => vec![ActiveInput::AddTrackerUrl],
            ActiveModal::EditTracker { .. } => vec![ActiveInput::EditTrackerUrl],
            ActiveModal::TorrentProperties { .. } => vec![
                ActiveInput::PropDownLimit,
                ActiveInput::PropUpLimit,
                ActiveInput::PropSeedRatio,
                ActiveInput::PropSeedIdle,
                ActiveInput::PropPeerLimit,
                ActiveInput::PropLabels,
            ],
            ActiveModal::TransmissionOptions { tab, .. } => match *tab {
                0 => vec![
                    ActiveInput::TxDownloadDir,
                    ActiveInput::TxIncompleteDir,
                    ActiveInput::TxSeedRatio,
                    ActiveInput::TxIdleMinutes,
                    ActiveInput::TxCacheSizeMb,
                ],
                1 => vec![
                    ActiveInput::TxPeerPort,
                    ActiveInput::TxPeerLimitGlobal,
                    ActiveInput::TxPeerLimitPerTorrent,
                ],
                2 => vec![
                    ActiveInput::TxSpeedDown,
                    ActiveInput::TxSpeedUp,
                    ActiveInput::TxAltDown,
                    ActiveInput::TxAltUp,
                ],
                _ => vec![
                    ActiveInput::TxDownloadQueueSize,
                    ActiveInput::TxSeedQueueSize,
                    ActiveInput::TxStalledMinutes,
                    ActiveInput::TxBlocklistUrl,
                ],
            },
            ActiveModal::AppOptions { tab, .. } => {
                if *tab == 0 {
                    vec![ActiveInput::AppPollSeconds, ActiveInput::AppMinPollSeconds]
                } else {
                    vec![ActiveInput::AppMapRemote, ActiveInput::AppMapLocal]
                }
            }
            ActiveModal::GeoIpManager { .. } => {
                vec![ActiveInput::GeoIpV4Url, ActiveInput::GeoIpV6Url]
            }
            ActiveModal::None
            | ActiveModal::RemoveConfirm { .. }
            | ActiveModal::SetupColumns
            | ActiveModal::About
            | ActiveModal::Shortcuts => Vec::new(),
        }
    }

    fn cycle_modal_input(&mut self, reverse: bool) -> bool {
        let order = self.modal_input_order();
        if order.is_empty() {
            return false;
        }
        let next = match order.iter().position(|&x| x == self.active_input) {
            Some(idx) => {
                if reverse {
                    if idx == 0 {
                        order.len() - 1
                    } else {
                        idx - 1
                    }
                } else {
                    (idx + 1) % order.len()
                }
            }
            None => {
                if reverse {
                    order.len() - 1
                } else {
                    0
                }
            }
        };
        self.focus_input(order[next], true);
        true
    }

    fn active_input_text_mut(&mut self) -> Option<&mut String> {
        match self.active_input {
            ActiveInput::None => None,
            ActiveInput::Search => Some(&mut self.state.search_query),
            ActiveInput::AddUri => match &mut self.modal {
                ActiveModal::AddTorrent { uri, .. } => Some(uri),
                _ => None,
            },
            ActiveInput::AddDownloadDir => match &mut self.modal {
                ActiveModal::AddTorrent { download_dir, .. } => Some(download_dir),
                _ => None,
            },
            ActiveInput::AddTemplate => match &mut self.modal {
                ActiveModal::AddTorrent { template, .. } => Some(template),
                _ => None,
            },
            ActiveInput::AddSaveAs => match &mut self.modal {
                ActiveModal::AddTorrent { save_as, .. } => Some(save_as),
                _ => None,
            },
            ActiveInput::AddPeerLimit => match &mut self.modal {
                ActiveModal::AddTorrent { peer_limit, .. } => Some(peer_limit),
                _ => None,
            },
            ActiveInput::ConnName => match &mut self.modal {
                ActiveModal::ConnectionManager { name, .. } => Some(name),
                _ => None,
            },
            ActiveInput::ConnHost => match &mut self.modal {
                ActiveModal::ConnectionManager { host, .. } => Some(host),
                _ => None,
            },
            ActiveInput::ConnPort => match &mut self.modal {
                ActiveModal::ConnectionManager { port, .. } => Some(port),
                _ => None,
            },
            ActiveInput::ConnRpcPath => match &mut self.modal {
                ActiveModal::ConnectionManager { rpc_path, .. } => Some(rpc_path),
                _ => None,
            },
            ActiveInput::ConnUsername => match &mut self.modal {
                ActiveModal::ConnectionManager { username, .. } => Some(username),
                _ => None,
            },
            ActiveInput::ConnPassword => match &mut self.modal {
                ActiveModal::ConnectionManager { password, .. } => Some(password),
                _ => None,
            },
            ActiveInput::ConnProxyHost => match &mut self.modal {
                ActiveModal::ConnectionManager { proxy_host, .. } => Some(proxy_host),
                _ => None,
            },
            ActiveInput::ConnProxyPort => match &mut self.modal {
                ActiveModal::ConnectionManager { proxy_port, .. } => Some(proxy_port),
                _ => None,
            },
            ActiveInput::ConnProxyUser => match &mut self.modal {
                ActiveModal::ConnectionManager { proxy_user, .. } => Some(proxy_user),
                _ => None,
            },
            ActiveInput::ConnProxyPass => match &mut self.modal {
                ActiveModal::ConnectionManager { proxy_pass, .. } => Some(proxy_pass),
                _ => None,
            },
            ActiveInput::ConnPathMap => match &mut self.modal {
                ActiveModal::ConnectionManager { path_map_text, .. } => Some(path_map_text),
                _ => None,
            },
            ActiveInput::ConnDownSpeeds => match &mut self.modal {
                ActiveModal::ConnectionManager { down_speeds, .. } => Some(down_speeds),
                _ => None,
            },
            ActiveInput::ConnUpSpeeds => match &mut self.modal {
                ActiveModal::ConnectionManager { up_speeds, .. } => Some(up_speeds),
                _ => None,
            },
            ActiveInput::MoveLocationPath => match &mut self.modal {
                ActiveModal::MoveLocation { location, .. } => Some(location),
                _ => None,
            },
            ActiveInput::AddTrackerUrl => match &mut self.modal {
                ActiveModal::AddTracker { url, .. } => Some(url),
                _ => None,
            },
            ActiveInput::EditTrackerUrl => match &mut self.modal {
                ActiveModal::EditTracker { url, .. } => Some(url),
                _ => None,
            },
            ActiveInput::RenameNewName => match &mut self.modal {
                ActiveModal::RenameTorrent { new_name, .. } => Some(new_name),
                _ => None,
            },
            ActiveInput::SetLabelsInput => match &mut self.modal {
                ActiveModal::SetLabels { labels, .. } => Some(labels),
                _ => None,
            },
            ActiveInput::PropDownLimit => match &mut self.modal {
                ActiveModal::TorrentProperties {
                    download_limit_kbps,
                    ..
                } => Some(download_limit_kbps),
                _ => None,
            },
            ActiveInput::PropUpLimit => match &mut self.modal {
                ActiveModal::TorrentProperties {
                    upload_limit_kbps, ..
                } => Some(upload_limit_kbps),
                _ => None,
            },
            ActiveInput::PropSeedRatio => match &mut self.modal {
                ActiveModal::TorrentProperties {
                    seed_ratio_limit, ..
                } => Some(seed_ratio_limit),
                _ => None,
            },
            ActiveInput::PropSeedIdle => match &mut self.modal {
                ActiveModal::TorrentProperties {
                    seed_idle_limit, ..
                } => Some(seed_idle_limit),
                _ => None,
            },
            ActiveInput::PropPeerLimit => match &mut self.modal {
                ActiveModal::TorrentProperties { peer_limit, .. } => Some(peer_limit),
                _ => None,
            },
            ActiveInput::PropLabels => match &mut self.modal {
                ActiveModal::TorrentProperties { labels, .. } => Some(labels),
                _ => None,
            },
            ActiveInput::TxDownloadDir => match &mut self.modal {
                ActiveModal::TransmissionOptions { download_dir, .. } => Some(download_dir),
                _ => None,
            },
            ActiveInput::TxIncompleteDir => match &mut self.modal {
                ActiveModal::TransmissionOptions { incomplete_dir, .. } => Some(incomplete_dir),
                _ => None,
            },
            ActiveInput::TxSeedRatio => match &mut self.modal {
                ActiveModal::TransmissionOptions {
                    seed_ratio_limit, ..
                } => Some(seed_ratio_limit),
                _ => None,
            },
            ActiveInput::TxIdleMinutes => match &mut self.modal {
                ActiveModal::TransmissionOptions {
                    idle_seeding_limit, ..
                } => Some(idle_seeding_limit),
                _ => None,
            },
            ActiveInput::TxCacheSizeMb => match &mut self.modal {
                ActiveModal::TransmissionOptions { cache_size_mb, .. } => Some(cache_size_mb),
                _ => None,
            },
            ActiveInput::TxPeerPort => match &mut self.modal {
                ActiveModal::TransmissionOptions { peer_port, .. } => Some(peer_port),
                _ => None,
            },
            ActiveInput::TxPeerLimitGlobal => match &mut self.modal {
                ActiveModal::TransmissionOptions {
                    peer_limit_global, ..
                } => Some(peer_limit_global),
                _ => None,
            },
            ActiveInput::TxPeerLimitPerTorrent => match &mut self.modal {
                ActiveModal::TransmissionOptions {
                    peer_limit_per_torrent,
                    ..
                } => Some(peer_limit_per_torrent),
                _ => None,
            },
            ActiveInput::TxSpeedDown => match &mut self.modal {
                ActiveModal::TransmissionOptions {
                    speed_limit_down_kbps,
                    ..
                } => Some(speed_limit_down_kbps),
                _ => None,
            },
            ActiveInput::TxSpeedUp => match &mut self.modal {
                ActiveModal::TransmissionOptions {
                    speed_limit_up_kbps,
                    ..
                } => Some(speed_limit_up_kbps),
                _ => None,
            },
            ActiveInput::TxAltDown => match &mut self.modal {
                ActiveModal::TransmissionOptions {
                    alt_speed_down_kbps,
                    ..
                } => Some(alt_speed_down_kbps),
                _ => None,
            },
            ActiveInput::TxAltUp => match &mut self.modal {
                ActiveModal::TransmissionOptions {
                    alt_speed_up_kbps, ..
                } => Some(alt_speed_up_kbps),
                _ => None,
            },
            ActiveInput::TxDownloadQueueSize => match &mut self.modal {
                ActiveModal::TransmissionOptions {
                    download_queue_size,
                    ..
                } => Some(download_queue_size),
                _ => None,
            },
            ActiveInput::TxSeedQueueSize => match &mut self.modal {
                ActiveModal::TransmissionOptions {
                    seed_queue_size, ..
                } => Some(seed_queue_size),
                _ => None,
            },
            ActiveInput::TxStalledMinutes => match &mut self.modal {
                ActiveModal::TransmissionOptions {
                    queue_stalled_minutes,
                    ..
                } => Some(queue_stalled_minutes),
                _ => None,
            },
            ActiveInput::TxBlocklistUrl => match &mut self.modal {
                ActiveModal::TransmissionOptions { blocklist_url, .. } => Some(blocklist_url),
                _ => None,
            },
            ActiveInput::GeoIpV4Url => match &mut self.modal {
                ActiveModal::GeoIpManager { v4_url, .. } => Some(v4_url),
                _ => None,
            },
            ActiveInput::GeoIpV6Url => match &mut self.modal {
                ActiveModal::GeoIpManager { v6_url, .. } => Some(v6_url),
                _ => None,
            },
            ActiveInput::AppPollSeconds => match &mut self.modal {
                ActiveModal::AppOptions { poll_seconds, .. } => Some(poll_seconds),
                _ => None,
            },
            ActiveInput::AppMinPollSeconds => match &mut self.modal {
                ActiveModal::AppOptions {
                    min_poll_seconds, ..
                } => Some(min_poll_seconds),
                _ => None,
            },
            ActiveInput::AppMapRemote => match &mut self.modal {
                ActiveModal::AppOptions { map_remote, .. } => Some(map_remote),
                _ => None,
            },
            ActiveInput::AppMapLocal => match &mut self.modal {
                ActiveModal::AppOptions { map_local, .. } => Some(map_local),
                _ => None,
            },
        }
    }

    fn move_torrent_selection(
        &mut self,
        delta: i64,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let selected_id = self.state.selected_torrent_id;
        let new_id = {
            let visible = self.state.filtered_torrents();
            if visible.is_empty() {
                return;
            }
            let current_index = selected_id.and_then(|id| visible.iter().position(|t| t.id == id));
            let next_index = match current_index {
                Some(index) => {
                    let next = index as i64 + delta;
                    next.clamp(0, visible.len() as i64 - 1) as usize
                }
                None if delta >= 0 => 0,
                None => visible.len() - 1,
            };
            visible[next_index].id
        };

        if self.state.selected_torrent_id != Some(new_id) {
            self.select_torrent(new_id, cx);
            self.focus_handle.focus(window, cx);
        }
    }

    // ==================== 完整快捷键（对齐原版 TransGUI） ====================

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let keystroke = &event.keystroke;
        let modifiers = keystroke.modifiers;
        // macOS 上 Cmd 与 Windows/Linux 的 Ctrl 行为一致
        let ctrl = modifiers.control || modifiers.platform;
        let key = keystroke.key.as_str();

        if ctrl && key.eq_ignore_ascii_case("k") {
            self.focus_input(ActiveInput::Search, true);
            self.focus_handle.focus(window, cx);
            cx.notify();
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("n") {
            self.open_add_modal(cx);
            return;
        }
        if modifiers.alt && key.eq_ignore_ascii_case("s") {
            self.open_transmission_options_modal(cx);
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("f9") {
            self.open_app_options_modal(cx);
            return;
        }
        if key.eq_ignore_ascii_case("f5") {
            self.trigger_poll(cx);
            return;
        }
        if key.eq_ignore_ascii_case("tab") {
            if self.cycle_modal_input(modifiers.shift) {
                cx.notify();
            }
            cx.stop_propagation();
            return;
        }
        if key.eq_ignore_ascii_case("escape") {
            if self.active_input != ActiveInput::None {
                self.active_input = ActiveInput::None;
            } else {
                self.close_all_popups();
                self.modal = ActiveModal::None;
            }
            cx.notify();
            return;
        }

        // Ctrl+Enter 打开所在文件夹（对齐右键菜单）
        if ctrl
            && key.eq_ignore_ascii_case("enter")
            && self.modal == ActiveModal::None
            && self.active_input == ActiveInput::None
        {
            self.open_containing_folder(cx);
            return;
        }

        // Alt+Enter 打开选中种子属性
        if modifiers.alt
            && key.eq_ignore_ascii_case("enter")
            && self.modal == ActiveModal::None
        {
            self.open_torrent_properties_modal(cx);
            return;
        }

        if key.eq_ignore_ascii_case("enter") {
            match self.modal.clone() {
                ActiveModal::AddTorrent { .. } => self.submit_add_torrent(cx),
                ActiveModal::RemoveConfirm { .. } => self.confirm_remove_torrent(cx),
                ActiveModal::ConnectionManager { .. } => self.conn_manager_save(true, cx),
                ActiveModal::MoveLocation { .. } => self.submit_move_location(cx),
                ActiveModal::RenameTorrent { .. } => self.submit_rename(cx),
                ActiveModal::SetLabels { .. } => self.submit_set_labels(cx),
                ActiveModal::AddTracker { .. } => self.submit_add_tracker(cx),
                ActiveModal::EditTracker { .. } => self.submit_edit_tracker(cx),
                ActiveModal::TorrentProperties { .. } => self.submit_torrent_properties(cx),
                ActiveModal::TransmissionOptions { .. } => self.submit_transmission_options(cx),
                ActiveModal::AppOptions { .. } => self.submit_app_options(cx),
                ActiveModal::SetupColumns | ActiveModal::About | ActiveModal::Shortcuts => {
                    self.modal = ActiveModal::None;
                }
                ActiveModal::GeoIpManager { .. } => {
                    self.start_geoip_online_update(cx);
                }
                ActiveModal::None => {
                    if self.active_input == ActiveInput::Search {
                        self.active_input = ActiveInput::None;
                        self.focus_handle.focus(window, cx);
                    }
                }
            }
            cx.notify();
            return;
        }

        // 文本输入框聚焦时的完整原生编辑键盘交互（选区、剪切/复制/粘贴、方向键、Home/End、Ctrl 按词跳）
        if self.active_input != ActiveInput::None {
            if ctrl && key.eq_ignore_ascii_case("a") {
                let text = self.input_text_clone(self.active_input);
                self.text_edit.borrow_mut().select_all(&text);
                cx.stop_propagation();
                cx.notify();
                return;
            }
            if ctrl && key.eq_ignore_ascii_case("c") {
                let text = self.input_text_clone(self.active_input);
                let ed = self.text_edit.borrow();
                let to_copy = if ed.has_selection(&text) {
                    ed.selected_text(&text).to_string()
                } else {
                    text
                };
                drop(ed);
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(to_copy));
                cx.stop_propagation();
                return;
            }
            if ctrl && key.eq_ignore_ascii_case("x") {
                let edit_rc = self.text_edit.clone();
                if let Some(value) = self.active_input_text_mut() {
                    let mut ed = edit_rc.borrow_mut();
                    let cut = if ed.has_selection(value) {
                        let s = ed.selected_text(value).to_string();
                        ed.replace_selection(value, "");
                        s
                    } else {
                        let s = value.clone();
                        value.clear();
                        ed.set_cursor_to_end("");
                        s
                    };
                    drop(ed);
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(cut));
                    cx.notify();
                }
                cx.stop_propagation();
                return;
            }
            if ctrl && key.eq_ignore_ascii_case("v") {
                if let Some(paste_txt) = cx
                    .read_from_clipboard()
                    .and_then(|clipboard| clipboard.text())
                {
                    let edit_rc = self.text_edit.clone();
                    if let Some(value) = self.active_input_text_mut() {
                        edit_rc.borrow_mut().replace_selection(value, &paste_txt);
                        cx.notify();
                    }
                }
                return;
            }
            if ctrl && key.eq_ignore_ascii_case("u") {
                let edit_rc = self.text_edit.clone();
                if let Some(value) = self.active_input_text_mut() {
                    value.clear();
                    edit_rc.borrow_mut().set_cursor_to_end("");
                    cx.notify();
                }
                return;
            }
            if key.eq_ignore_ascii_case("left") {
                let text = self.input_text_clone(self.active_input);
                self.text_edit
                    .borrow_mut()
                    .move_left(&text, ctrl, modifiers.shift);
                cx.stop_propagation();
                cx.notify();
                return;
            }
            if key.eq_ignore_ascii_case("right") {
                let text = self.input_text_clone(self.active_input);
                self.text_edit
                    .borrow_mut()
                    .move_right(&text, ctrl, modifiers.shift);
                cx.stop_propagation();
                cx.notify();
                return;
            }
            if key.eq_ignore_ascii_case("home") {
                let text = self.input_text_clone(self.active_input);
                self.text_edit
                    .borrow_mut()
                    .move_to(&text, 0, modifiers.shift);
                cx.stop_propagation();
                cx.notify();
                return;
            }
            if key.eq_ignore_ascii_case("end") {
                let text = self.input_text_clone(self.active_input);
                self.text_edit
                    .borrow_mut()
                    .move_to(&text, text.len(), modifiers.shift);
                cx.stop_propagation();
                cx.notify();
                return;
            }
            if key.eq_ignore_ascii_case("backspace") {
                let edit_rc = self.text_edit.clone();
                if let Some(value) = self.active_input_text_mut() {
                    edit_rc.borrow_mut().backspace(value);
                    cx.notify();
                }
                return;
            }
            if key.eq_ignore_ascii_case("delete") {
                let edit_rc = self.text_edit.clone();
                if let Some(value) = self.active_input_text_mut() {
                    edit_rc.borrow_mut().delete_forward(value);
                    cx.notify();
                }
                return;
            }
        }

        if self.active_input == ActiveInput::None && self.modal == ActiveModal::None {
            if ctrl && key.eq_ignore_ascii_case("a") {
                self.state.select_all_filtered();
                cx.notify();
                return;
            }
            if ctrl && key.eq_ignore_ascii_case("r") {
                self.reannounce_selected(cx);
                return;
            }
            if key.eq_ignore_ascii_case("f2") {
                self.open_rename_modal(cx);
                return;
            }
            if key.eq_ignore_ascii_case("f3") {
                if modifiers.shift {
                    self.start_now_selected(cx);
                } else {
                    self.start_selected(cx);
                }
                return;
            }
            if key.eq_ignore_ascii_case("f4") {
                self.stop_selected(cx);
                return;
            }
            if key.eq_ignore_ascii_case("f6") {
                self.open_move_location_modal(cx);
                return;
            }
            if key.eq_ignore_ascii_case("f7") {
                self.open_set_labels_modal(cx);
                return;
            }
            match key {
                "space" => {
                    self.toggle_start_stop_selected(cx);
                    return;
                }
                "up" => {
                    self.move_torrent_selection(-1, window, cx);
                    return;
                }
                "down" => {
                    self.move_torrent_selection(1, window, cx);
                    return;
                }
                "delete" => {
                    self.open_remove_modal_with_delete(modifiers.shift, cx);
                    return;
                }
                _ => {}
            }
        }

        if self.active_input != ActiveInput::None && !ctrl && !modifiers.alt {
            if let Some(character) = keystroke.key_char.clone() {
                if !character.is_empty() {
                    let edit_rc = self.text_edit.clone();
                    if let Some(value) = self.active_input_text_mut() {
                        edit_rc.borrow_mut().replace_selection(value, &character);
                        cx.notify();
                    }
                }
            }
        }
    }

    fn handle_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let left_held = event.pressed_button == Some(MouseButton::Left);
        if !left_held {
            self.text_edit.borrow_mut().dragging = None;
            if self.inspector_drag.take().is_some() {
                self.state.config.inspector_height_px = self.inspector_height;
                self.persist_config();
            }
            return;
        }
        let drag_target = self.text_edit.borrow().dragging;
        if let Some(target) = drag_target {
            let text = self.input_text_clone(target);
            let mut ed = self.text_edit.borrow_mut();
            let idx = ed.hit_test_x(target, &text, event.position.x);
            if ed.cursor != idx {
                ed.cursor = idx;
                drop(ed);
                cx.notify();
            }
            return;
        }
        if let Some((start_y, start_height)) = self.inspector_drag {
            let height = (start_height - f32::from(event.position.y - start_y))
                .clamp(DEFAULT_INSPECTOR_MIN_HEIGHT, 440.0);
            self.inspector_height = height;
            cx.notify();
        }
    }

    fn handle_mouse_up(
        &mut self,
        _event: &MouseUpEvent,
        _window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        if self.text_edit.borrow_mut().dragging.take().is_some() {
            cx.notify();
        }
        if self.inspector_drag.take().is_some() {
            self.state.config.inspector_height_px = self.inspector_height;
            self.persist_config();
            cx.notify();
        }
    }

    fn render_titlebar(
        &mut self,
        theme: &ThemeTokens,
        cx: &mut gpui::Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        static APP_ICON: std::sync::OnceLock<std::sync::Arc<gpui::Image>> =
            std::sync::OnceLock::new();
        let app_icon = APP_ICON
            .get_or_init(|| {
                std::sync::Arc::new(gpui::Image::from_bytes(
                    gpui::ImageFormat::Png,
                    include_bytes!("../../../assets/app-icon.png").to_vec(),
                ))
            })
            .clone();
        let min_icon =
            render_ui_icon(UiIcon::WinMin, theme.text_muted, 13.0, &mut self.icon_cache, cx);
        let max_icon =
            render_ui_icon(UiIcon::WinMax, theme.text_muted, 13.0, &mut self.icon_cache, cx);
        let close_icon = render_ui_icon(
            UiIcon::WinClose,
            theme.text_muted,
            13.0,
            &mut self.icon_cache,
            cx,
        );
        // macOS 使用原生红绿灯，不渲染右侧 Windows 窗口按钮
        let win_buttons: Option<gpui::Div> = if cfg!(target_os = "macos") {
            None
        } else {
            Some(
                div()
                    .h(px(34.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .child(
                        div()
                            .id("win-btn-min")
                            .w(px(42.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .window_control_area(WindowControlArea::Min)
                            .hover(|s| s.bg(theme.bg_row_hover_color()))
                            .on_click(|_, window, _| window.minimize_window())
                            .child(min_icon),
                    )
                    .child(
                        div()
                            .id("win-btn-max")
                            .w(px(42.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .window_control_area(WindowControlArea::Max)
                            .hover(|s| s.bg(theme.bg_row_hover_color()))
                            .on_click(|_, window, _| window.zoom_window())
                            .child(max_icon),
                    )
                    .child(
                        div()
                            .id("win-btn-close")
                            .w(px(44.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .window_control_area(WindowControlArea::Close)
                            .hover(|s| s.bg(theme.status_error_color().alpha(0.85)))
                            .on_click(|_, window, _| window.remove_window())
                            .child(close_icon),
                    )
            )
        };

        let active_menu = self.active_top_menu;
        let menu_items = [
            (TopMenu::Torrent, "menu-bar-torrent", "Torrent"),
            (TopMenu::View, "menu-bar-view", tr(lang, "View", "查看")),
            (TopMenu::Tools, "menu-bar-tools", tr(lang, "Tools", "工具")),
            (TopMenu::Help, "menu-bar-help", tr(lang, "Help", "帮助")),
        ];

        let menubar = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(2.0))
            .children(menu_items.into_iter().map(|(kind, id, label)| {
                let open = active_menu == Some(kind);
                div()
                    .id(id)
                    .h(px(20.0))
                    .px(px(6.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .text_size(px(11.5))
                    .bg(if open {
                        theme.bg_row_selected_color()
                    } else {
                        theme.bg_canvas_color()
                    })
                    .text_color(if open {
                        theme.accent_primary_color()
                    } else {
                        theme.text_muted_color()
                    })
                    .hover(|s| {
                        s.bg(theme.bg_row_hover_color())
                            .text_color(theme.text_primary_color())
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let was = this.active_top_menu == Some(kind);
                        this.close_all_popups();
                        if !was {
                            this.active_top_menu = Some(kind);
                        }
                        cx.stop_propagation();
                        cx.notify();
                    }))
                    .on_mouse_move(cx.listener(move |this, _, _, cx| {
                        if this.active_top_menu.is_some() && this.active_top_menu != Some(kind) {
                            this.active_top_menu = Some(kind);
                            cx.notify();
                        }
                    }))
                    .child(label)
            }));

        let center_pill = self.render_center_toolbar_pill(theme, cx);

        div()
            .h(px(86.0))
            .w_full()
            .flex_shrink_0()
            .bg(theme.bg_canvas_color())
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .h_full()
                    .pt(px(12.0))
                    .pl(if cfg!(target_os = "macos") {
                        px(76.0)
                    } else {
                        px(14.0)
                    })
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .flex_shrink_0()
                    .child(
                        div()
                            .id("titlebar-logo-badge")
                            .size(px(34.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_shrink_0()
                            .window_control_area(WindowControlArea::Drag)
                            .child(gpui::img(app_icon).size(px(34.0))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .justify_center()
                            .gap(px(1.0))
                            .child(
                                div()
                                    .id("titlebar-brand")
                                    .px(px(6.0))
                                    .text_size(px(14.5))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme.text_primary_color())
                                    .window_control_area(WindowControlArea::Drag)
                                    .child("TransGUI RS"),
                            )
                            .child(menubar),
                    ),
            )
            .child(
                div()
                    .id("titlebar-drag-left")
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(div().pt(px(12.0)).flex_shrink_0().child(center_pill))
            .child(
                div()
                    .id("titlebar-drag-right")
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(
                div()
                    .h_full()
                    .flex()
                    .flex_row()
                    .items_start()
                    .flex_shrink_0()
                    .when_some(win_buttons, |d, b| d.child(b)),
            )
    }
}

impl Focusable for TransguiWindow {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for TransguiWindow {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = self.theme();
        let viewport = window.viewport_size();
        let show_filter = self.state.config.show_filter_pane;
        let show_info = self.state.config.show_info_pane;
        let show_status = self.state.config.show_status_bar;

        let mut root = div()
            .id("transgui-root")
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.bg_canvas_color())
            .text_color(theme.text_primary_color())
            .font_family(UI_FONT_FAMILY)
            .text_size(px(13.0))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.active_input == ActiveInput::Search {
                        this.active_input = ActiveInput::None;
                        cx.notify();
                    }
                }),
            )
            .on_mouse_move(cx.listener(Self::handle_mouse_move))
            .on_mouse_up(gpui::MouseButton::Left, cx.listener(Self::handle_mouse_up))
            .on_mouse_up_out(gpui::MouseButton::Left, cx.listener(Self::handle_mouse_up));

        if let Some(glow) = theme.ambient_primary_color() {
            root = root.child(div().h(px(2.0)).w_full().flex_shrink_0().bg(glow));
        }

        root = root.child(self.render_titlebar(&theme, cx));

        let mut right_pane = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .child(self.render_torrent_table(&theme, cx));
        if show_info {
            right_pane = right_pane.child(self.render_inspector(&theme, cx));
        }

        let mut middle = div()
            .flex()
            .flex_row()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .px(px(12.0))
            .pt(px(0.0))
            .pb(px(10.0))
            .gap(px(12.0));
        if show_filter {
            middle = middle.child(self.render_sidebar(&theme, cx));
        }
        middle = middle.child(right_pane);
        root = root.child(middle);

        if show_status {
            root = root.child(self.render_statusbar(&theme, cx));
        }

        if let Some(dropdown) = self.render_dropdowns(&theme, viewport, cx) {
            root = root.child(dropdown);
        }
        if let Some(modal) = self.render_modals(&theme, cx) {
            root = root.child(modal);
        }

        root
    }
}

pub(crate) fn render_checkbox(checked: bool, theme: &ThemeTokens) -> gpui::Div {
    div()
        .w(px(15.0))
        .h(px(15.0))
        .flex_shrink_0()
        .rounded(px(3.5))
        .border_1()
        .border_color(if checked {
            theme.accent_primary_color()
        } else {
            theme.border_subtle_color()
        })
        .bg(if checked {
            theme.accent_primary_color()
        } else {
            theme.bg_canvas_color()
        })
        .flex()
        .items_center()
        .justify_center()
        .when(checked, |d| {
            d.text_size(px(10.5))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_on_accent_color())
                .child("✓")
        })
}
