use serde::{Deserialize, Serialize};

/// 3 套成对皮肤组
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SkinGroup {
    /// 默认组：Linear / Raycast Coral ⇄ Coral Daylight
    #[default]
    CoralLinear,
    /// 第二套：Kyoto Dusk ⇄ Notion
    KyotoNotion,
    /// 第三套：Keynote Solar ⇄ Solar Daylight
    Solar,
}

impl SkinGroup {
    /// 全部 3 套皮肤组（用于设置页遍历）
    pub fn all() -> [SkinGroup; 3] {
        [SkinGroup::CoralLinear, SkinGroup::KyotoNotion, SkinGroup::Solar]
    }

    /// 英文标签
    pub fn label(self) -> &'static str {
        match self {
            SkinGroup::CoralLinear => "Coral / Linear",
            SkinGroup::KyotoNotion => "Kyoto / Notion",
            SkinGroup::Solar => "Solar",
        }
    }
}

/// 默认组下的暗黑偏好
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DefaultDarkVariant {
    #[default]
    Linear,
    RaycastCoral,
}

impl DefaultDarkVariant {
    /// 英文标签
    pub fn label(self) -> &'static str {
        match self {
            DefaultDarkVariant::Linear => "Linear",
            DefaultDarkVariant::RaycastCoral => "Raycast Coral",
        }
    }
}

/// 全部 7 个主题预设 ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeId {
    #[default]
    Linear,
    RaycastCoral,
    CoralDaylight,
    KyotoDusk,
    Notion,
    KeynoteSolar,
    SolarDaylight,
}

impl ThemeId {
    pub fn is_dark(self) -> bool {
        matches!(
            self,
            ThemeId::Linear
                | ThemeId::RaycastCoral
                | ThemeId::KyotoDusk
                | ThemeId::KeynoteSolar
        )
    }

    pub fn display_name(self) -> &'static str {
        match self {
            ThemeId::Linear => "Linear（暗黑 · 曜石靛蓝）",
            ThemeId::RaycastCoral => "Raycast Coral（暗黑 · 毛玻璃珊瑚）",
            ThemeId::CoralDaylight => "Coral Daylight（浅色 · 柔雾暖白）",
            ThemeId::KyotoDusk => "Kyoto Dusk（暗黑 · 青瓷暮蓝）",
            ThemeId::Notion => "Notion（浅色 · 温润暖灰）",
            ThemeId::KeynoteSolar => "Keynote Solar（暗黑 · 暖金落日橙）",
            ThemeId::SolarDaylight => "Solar Daylight（浅色 · 暖金晨光）",
        }
    }

    /// 在所属皮肤组内切换日/夜
    pub fn toggle_mode(self, default_dark: DefaultDarkVariant) -> Self {
        match self {
            ThemeId::Linear | ThemeId::RaycastCoral => ThemeId::CoralDaylight,
            ThemeId::CoralDaylight => match default_dark {
                DefaultDarkVariant::Linear => ThemeId::Linear,
                DefaultDarkVariant::RaycastCoral => ThemeId::RaycastCoral,
            },
            ThemeId::KyotoDusk => ThemeId::Notion,
            ThemeId::Notion => ThemeId::KyotoDusk,
            ThemeId::KeynoteSolar => ThemeId::SolarDaylight,
            ThemeId::SolarDaylight => ThemeId::KeynoteSolar,
        }
    }

    pub fn skin_group(self) -> SkinGroup {
        match self {
            ThemeId::Linear | ThemeId::RaycastCoral | ThemeId::CoralDaylight => {
                SkinGroup::CoralLinear
            }
            ThemeId::KyotoDusk | ThemeId::Notion => SkinGroup::KyotoNotion,
            ThemeId::KeynoteSolar | ThemeId::SolarDaylight => SkinGroup::Solar,
        }
    }

    pub fn from_group(group: SkinGroup, dark: bool, default_dark: DefaultDarkVariant) -> Self {
        match (group, dark) {
            (SkinGroup::CoralLinear, true) => match default_dark {
                DefaultDarkVariant::Linear => ThemeId::Linear,
                DefaultDarkVariant::RaycastCoral => ThemeId::RaycastCoral,
            },
            (SkinGroup::CoralLinear, false) => ThemeId::CoralDaylight,
            (SkinGroup::KyotoNotion, true) => ThemeId::KyotoDusk,
            (SkinGroup::KyotoNotion, false) => ThemeId::Notion,
            (SkinGroup::Solar, true) => ThemeId::KeynoteSolar,
            (SkinGroup::Solar, false) => ThemeId::SolarDaylight,
        }
    }
}

/// 对应 Transmission RPC 的 torrent status 枚举 + 错误态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TorrentStatus {
    Stopped,
    CheckWait,
    Checking,
    DownloadWait,
    Downloading,
    SeedWait,
    Seeding,
    Error,
}

impl TorrentStatus {
    pub fn from_transmission_code(code: i64, has_error: bool) -> Self {
        if has_error {
            return TorrentStatus::Error;
        }
        match code {
            0 => TorrentStatus::Stopped,
            1 => TorrentStatus::CheckWait,
            2 => TorrentStatus::Checking,
            3 => TorrentStatus::DownloadWait,
            4 => TorrentStatus::Downloading,
            5 => TorrentStatus::SeedWait,
            6 => TorrentStatus::Seeding,
            _ => TorrentStatus::Stopped,
        }
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            TorrentStatus::Stopped => "已停止",
            TorrentStatus::CheckWait => "等待校验",
            TorrentStatus::Checking => "校验中",
            TorrentStatus::DownloadWait => "等待下载",
            TorrentStatus::Downloading => "下载中",
            TorrentStatus::SeedWait => "等待做种",
            TorrentStatus::Seeding => "做种中",
            TorrentStatus::Error => "错误",
        }
    }

    pub fn label_en(self) -> &'static str {
        match self {
            TorrentStatus::Stopped => "Stopped",
            TorrentStatus::CheckWait => "Check Wait",
            TorrentStatus::Checking => "Checking",
            TorrentStatus::DownloadWait => "Queued",
            TorrentStatus::Downloading => "Downloading",
            TorrentStatus::SeedWait => "Queued Seed",
            TorrentStatus::Seeding => "Seeding",
            TorrentStatus::Error => "Error",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum UiLanguage {
    #[default]
    English,
    Chinese,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TorrentSummary {
    pub id: i64,
    pub hash_string: String,
    pub name: String,
    pub status: TorrentStatus,
    pub total_size: u64,
    pub percent_done: f32,
    pub rate_download: u64,
    pub rate_upload: u64,
    pub upload_ratio: f32,
    pub eta_seconds: i64,
    pub peers_sending_to_us: u32,
    pub peers_getting_from_us: u32,
    pub download_dir: String,
    pub primary_tracker: String,
    #[serde(default)]
    pub primary_tracker_announce: String,
    pub error_string: String,
    pub labels: Vec<String>,
    pub uploaded_ever: u64,
    pub downloaded_ever: u64,
    pub queue_position: i64,
    pub added_date: i64,
    pub trackers: Vec<String>,
    #[serde(default)]
    pub seeders_total: i64,
    #[serde(default)]
    pub leechers_total: i64,
    #[serde(default)]
    pub piece_count: u64,
    #[serde(default)]
    pub piece_size: u64,
    #[serde(default)]
    pub have_valid: u64,
    #[serde(default)]
    pub left_until_done: u64,
    #[serde(default)]
    pub done_date: i64,
    #[serde(default)]
    pub creator: String,
    #[serde(default)]
    pub comment: String,
    #[serde(default)]
    pub magnet_link: String,
    #[serde(default)]
    pub bandwidth_priority: i8,
    #[serde(default)]
    pub download_limited: bool,
    #[serde(default)]
    pub download_limit_kbps: u64,
    #[serde(default)]
    pub upload_limited: bool,
    #[serde(default)]
    pub upload_limit_kbps: u64,
    #[serde(default = "default_true_model")]
    pub honors_session_limits: bool,
    #[serde(default)]
    pub seed_ratio_mode: i8,
    #[serde(default)]
    pub seed_ratio_limit: f64,
    #[serde(default)]
    pub seed_idle_mode: i8,
    #[serde(default)]
    pub seed_idle_limit: u64,
    #[serde(default)]
    pub peer_limit: u64,
}

fn default_true_model() -> bool {
    true
}

fn default_down_speeds() -> Vec<u64> {
    vec![50, 100, 250, 500, 1000, 2000, 5000]
}

fn default_up_speeds() -> Vec<u64> {
    vec![20, 50, 100, 250, 500, 1000, 2000]
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackerEntry {
    pub id: i64,
    pub tier: u32,
    pub announce: String,
    pub host: String,
    pub last_announce_result: String,
    pub last_announce_succeeded: bool,
    pub seeder_count: i64,
    pub leecher_count: i64,
    pub download_count: i64,
    pub next_announce_time: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PeerEntry {
    pub address: String,
    pub port: u16,
    pub client_name: String,
    pub flag_str: String,
    pub progress: f32,
    pub rate_to_client: u64,
    pub rate_to_peer: u64,
    pub is_encrypted: bool,
    pub is_utp: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TorrentFileEntry {
    pub index: usize,
    pub name: String,
    pub length: u64,
    pub bytes_completed: u64,
    pub wanted: bool,
    /// -1 = Low, 0 = Normal, 1 = High
    pub priority: i8,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TorrentDetail {
    pub torrent_id: i64,
    pub trackers: Vec<TrackerEntry>,
    pub peers: Vec<PeerEntry>,
    pub files: Vec<TorrentFileEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerProfile {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub use_https: bool,
    pub rpc_path: String,
    pub username: Option<String>,
    /// 持久化保存密码
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub use_proxy: bool,
    #[serde(default)]
    pub proxy_host: String,
    #[serde(default)]
    pub proxy_port: u16,
    #[serde(default)]
    pub proxy_username: Option<String>,
    #[serde(default)]
    pub proxy_password: Option<String>,
    /// 单服务器远程路径 -> 本地路径映射（如 `/downloads` -> `\\nas\downloads`）
    #[serde(default)]
    pub path_mappings: Vec<(String, String)>,
    /// 该服务器最近使用的下载目录历史（Add Torrent 目录快速选择）
    #[serde(default)]
    pub folder_history: Vec<String>,
    #[serde(default = "default_down_speeds")]
    pub down_speed_presets_kbps: Vec<u64>,
    #[serde(default = "default_up_speeds")]
    pub up_speed_presets_kbps: Vec<u64>,
}

impl Default for ServerProfile {
    fn default() -> Self {
        Self {
            id: "home".to_string(),
            name: "Home".to_string(),
            host: "127.0.0.1".to_string(),
            port: 9091,
            use_https: false,
            rpc_path: "/transmission/rpc".to_string(),
            username: None,
            password: None,
            use_proxy: false,
            proxy_host: String::new(),
            proxy_port: 8080,
            proxy_username: None,
            proxy_password: None,
            path_mappings: Vec::new(),
            folder_history: Vec::new(),
            down_speed_presets_kbps: default_down_speeds(),
            up_speed_presets_kbps: default_up_speeds(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum InspectorTab {
    #[default]
    General,
    Tracker,
    Peers,
    Files,
    Stats,
}

impl InspectorTab {
    /// 全部 5 个检查器标签页
    pub fn all() -> [InspectorTab; 5] {
        [
            InspectorTab::General,
            InspectorTab::Tracker,
            InspectorTab::Peers,
            InspectorTab::Files,
            InspectorTab::Stats,
        ]
    }

    /// 中文标签
    pub fn label_zh(self) -> &'static str {
        match self {
            InspectorTab::General => "常规",
            InspectorTab::Tracker => "Tracker",
            InspectorTab::Peers => "连接",
            InspectorTab::Files => "文件",
            InspectorTab::Stats => "统计",
        }
    }

    pub fn label_en(self) -> &'static str {
        match self {
            InspectorTab::General => "General",
            InspectorTab::Tracker => "Tracker",
            InspectorTab::Peers => "Peers",
            InspectorTab::Files => "Files",
            InspectorTab::Stats => "Stats",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum StatusFilter {
    #[default]
    All,
    Downloading,
    Seeding,
    Active,
    Idle,
    Stopped,
    Error,
}

impl StatusFilter {
    /// 全部 7 个状态过滤项（顺序即侧栏展示顺序）
    pub fn all() -> [StatusFilter; 7] {
        [
            StatusFilter::All,
            StatusFilter::Downloading,
            StatusFilter::Seeding,
            StatusFilter::Active,
            StatusFilter::Idle,
            StatusFilter::Stopped,
            StatusFilter::Error,
        ]
    }

    /// 中文标签
    pub fn label_zh(self) -> &'static str {
        match self {
            StatusFilter::All => "所有",
            StatusFilter::Downloading => "下载中",
            StatusFilter::Seeding => "做种中",
            StatusFilter::Active => "活动",
            StatusFilter::Idle => "空闲",
            StatusFilter::Stopped => "已停止",
            StatusFilter::Error => "错误",
        }
    }

    pub fn label_en(self) -> &'static str {
        match self {
            StatusFilter::All => "All",
            StatusFilter::Downloading => "Downloading",
            StatusFilter::Seeding => "Seeding",
            StatusFilter::Active => "Active",
            StatusFilter::Idle => "Idle",
            StatusFilter::Stopped => "Stopped",
            StatusFilter::Error => "Error",
        }
    }
}

/// 排序列（对应表格列，涵盖原版 transgui 全部常用列）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SortColumn {
    Name,
    Size,
    Progress,
    #[default]
    Status,
    Seeds,
    Peers,
    DownloadSpeed,
    UploadSpeed,
    Eta,
    Ratio,
    Uploaded,
    Downloaded,
    SizeLeft,
    QueuePosition,
    AddedDate,
    DoneDate,
    Tracker,
    SavePath,
    Labels,
}

impl SortColumn {
    pub fn all() -> [SortColumn; 19] {
        [
            SortColumn::Name,
            SortColumn::Size,
            SortColumn::Progress,
            SortColumn::Status,
            SortColumn::Seeds,
            SortColumn::Peers,
            SortColumn::DownloadSpeed,
            SortColumn::UploadSpeed,
            SortColumn::Eta,
            SortColumn::Ratio,
            SortColumn::Uploaded,
            SortColumn::Downloaded,
            SortColumn::SizeLeft,
            SortColumn::QueuePosition,
            SortColumn::AddedDate,
            SortColumn::DoneDate,
            SortColumn::Tracker,
            SortColumn::SavePath,
            SortColumn::Labels,
        ]
    }

    pub fn label_en(self) -> &'static str {
        match self {
            SortColumn::Name => "Name",
            SortColumn::Size => "Size",
            SortColumn::Progress => "Progress",
            SortColumn::Status => "Status",
            SortColumn::Seeds => "Seeds",
            SortColumn::Peers => "Peers",
            SortColumn::DownloadSpeed => "Down",
            SortColumn::UploadSpeed => "Up",
            SortColumn::Eta => "ETA",
            SortColumn::Ratio => "Ratio",
            SortColumn::Uploaded => "Uploaded",
            SortColumn::Downloaded => "Downloaded",
            SortColumn::SizeLeft => "Remaining",
            SortColumn::QueuePosition => "#",
            SortColumn::AddedDate => "Added On",
            SortColumn::DoneDate => "Completed",
            SortColumn::Tracker => "Tracker",
            SortColumn::SavePath => "Save Path",
            SortColumn::Labels => "Labels",
        }
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            SortColumn::Name => "名称",
            SortColumn::Size => "大小",
            SortColumn::Progress => "进度",
            SortColumn::Status => "状态",
            SortColumn::Seeds => "种子",
            SortColumn::Peers => "连接",
            SortColumn::DownloadSpeed => "下载",
            SortColumn::UploadSpeed => "上传",
            SortColumn::Eta => "剩余时间",
            SortColumn::Ratio => "分享率",
            SortColumn::Uploaded => "已上传",
            SortColumn::Downloaded => "已下载",
            SortColumn::SizeLeft => "剩余大小",
            SortColumn::QueuePosition => "队列",
            SortColumn::AddedDate => "添加时间",
            SortColumn::DoneDate => "完成时间",
            SortColumn::Tracker => "Tracker",
            SortColumn::SavePath => "保存路径",
            SortColumn::Labels => "标签",
        }
    }

    pub fn default_width(self) -> f32 {
        match self {
            SortColumn::Name => 210.0,
            SortColumn::Size => 72.0,
            SortColumn::Progress => 142.0,
            SortColumn::Status => 82.0,
            SortColumn::Seeds => 64.0,
            SortColumn::Peers => 64.0,
            SortColumn::DownloadSpeed => 74.0,
            SortColumn::UploadSpeed => 74.0,
            SortColumn::Eta => 58.0,
            SortColumn::Ratio => 48.0,
            SortColumn::Uploaded => 78.0,
            SortColumn::Downloaded => 78.0,
            SortColumn::SizeLeft => 78.0,
            SortColumn::QueuePosition => 42.0,
            SortColumn::AddedDate => 128.0,
            SortColumn::DoneDate => 128.0,
            SortColumn::Tracker => 130.0,
            SortColumn::SavePath => 150.0,
            SortColumn::Labels => 100.0,
        }
    }

    pub fn default_visible(self) -> bool {
        matches!(
            self,
            SortColumn::Name
                | SortColumn::Size
                | SortColumn::Progress
                | SortColumn::Status
                | SortColumn::Seeds
                | SortColumn::Peers
                | SortColumn::DownloadSpeed
                | SortColumn::UploadSpeed
                | SortColumn::Eta
                | SortColumn::Ratio
        )
    }

    pub fn is_right_aligned(self) -> bool {
        matches!(
            self,
            SortColumn::Size
                | SortColumn::Seeds
                | SortColumn::Peers
                | SortColumn::DownloadSpeed
                | SortColumn::UploadSpeed
                | SortColumn::Eta
                | SortColumn::Ratio
                | SortColumn::Uploaded
                | SortColumn::Downloaded
                | SortColumn::SizeLeft
                | SortColumn::QueuePosition
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnConfig {
    pub id: SortColumn,
    pub visible: bool,
    pub width: f32,
}

impl ColumnConfig {
    pub fn default_columns() -> Vec<ColumnConfig> {
        SortColumn::all()
            .into_iter()
            .map(|id| ColumnConfig {
                id,
                visible: id.default_visible(),
                width: id.default_width(),
            })
            .collect()
    }
}

/// 排序方向
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SortDirection {
    #[default]
    Asc,
    Desc,
}

/// `session-get` 完整快照（对齐原版 Transmission 选项：下载 / 网络 / 带宽 / 队列）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SessionInfo {
    pub version: String,
    pub download_dir: String,
    pub rename_partial_files: bool,
    pub incomplete_dir_enabled: bool,
    pub incomplete_dir: String,
    pub seed_ratio_limited: bool,
    pub seed_ratio_limit: f64,
    pub idle_seeding_limit_enabled: bool,
    pub idle_seeding_limit: u64,
    pub cache_size_mb: u64,
    // 网络 (WAN)
    pub peer_port: u16,
    pub peer_port_random_on_start: bool,
    pub port_forwarding_enabled: bool,
    pub dht_enabled: bool,
    pub pex_enabled: bool,
    pub lpd_enabled: bool,
    pub utp_enabled: bool,
    pub encryption: String,
    pub peer_limit_global: u64,
    pub peer_limit_per_torrent: u64,
    // 带宽
    pub alt_speed_enabled: bool,
    pub alt_speed_down_kbps: u64,
    pub alt_speed_up_kbps: u64,
    pub speed_limit_down_enabled: bool,
    pub speed_limit_down_kbps: u64,
    pub speed_limit_up_enabled: bool,
    pub speed_limit_up_kbps: u64,
    // 队列
    pub download_queue_enabled: bool,
    pub download_queue_size: u64,
    pub seed_queue_enabled: bool,
    pub seed_queue_size: u64,
    pub queue_stalled_enabled: bool,
    pub queue_stalled_minutes: u64,
    // 黑名单
    #[serde(default)]
    pub blocklist_enabled: bool,
    #[serde(default)]
    pub blocklist_size: u64,
    #[serde(default)]
    pub blocklist_url: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransferStats {
    pub uploaded_bytes: u64,
    pub downloaded_bytes: u64,
    pub files_added: u64,
    pub session_count: u64,
    pub seconds_active: u64,
}

/// `session-stats` 快照
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SessionStats {
    pub active_torrent_count: u32,
    pub paused_torrent_count: u32,
    pub torrent_count: u32,
    pub download_speed: u64,
    pub upload_speed: u64,
    #[serde(default)]
    pub current_stats: TransferStats,
    #[serde(default)]
    pub cumulative_stats: TransferStats,
}
