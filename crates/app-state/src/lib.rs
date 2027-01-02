pub mod torrent_meta;
pub mod transgui_ini;

use std::collections::BTreeSet;

use core_model::{
    ColumnConfig, DefaultDarkVariant, InspectorTab, ServerProfile, SessionInfo, SessionStats,
    SkinGroup, SortColumn, SortDirection, StatusFilter, ThemeId, TorrentDetail, TorrentStatus,
    TorrentSummary, UiLanguage,
};
use serde::{Deserialize, Serialize};

/// 人机可读格式化助手（纯函数，无副作用）
pub mod format {
    const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];

    /// 字节数 -> 人类可读（如 `1.5 MB`）
    pub fn format_bytes(bytes: u64) -> String {
        if bytes == 0 {
            return "0 B".to_string();
        }
        let mut value = bytes as f64;
        let mut unit = 0usize;
        while value >= 1024.0 && unit < UNITS.len() - 1 {
            value /= 1024.0;
            unit += 1;
        }
        if unit == 0 {
            format!("{} {}", bytes, UNITS[unit])
        } else {
            format!("{:.1} {}", value, UNITS[unit])
        }
    }

    /// 速度（字节/秒）-> 人类可读（如 `512.0 KB/s`）
    pub fn format_speed(bytes_per_sec: u64) -> String {
        format!("{}/s", format_bytes(bytes_per_sec))
    }

    /// 剩余时间（秒）-> 单行紧凑可读形式；负数表示未知
    pub fn format_eta(eta_seconds: i64) -> String {
        if eta_seconds < 0 {
            return "∞".to_string();
        }
        if eta_seconds < 60 {
            return format!("{}s", eta_seconds);
        }
        if eta_seconds < 3600 {
            return format!("{}m {}s", eta_seconds / 60, eta_seconds % 60);
        }
        if eta_seconds < 86400 {
            return format!(
                "{}h {}m",
                eta_seconds / 3600,
                (eta_seconds % 3600) / 60
            );
        }
        format!(
            "{}d {}h",
            eta_seconds / 86400,
            (eta_seconds % 86400) / 3600
        )
    }

    /// 表格剩余时间格式化：未知（<0）时留空，避免满屏 `∞`
    pub fn format_eta_table(eta_seconds: i64) -> String {
        if eta_seconds < 0 {
            String::new()
        } else {
            format_eta(eta_seconds)
        }
    }

    /// 分享率，保留 2 位小数；NaN 显示 `—`，负数（无限）显示 `∞`
    pub fn format_ratio(ratio: f32) -> String {
        if ratio.is_nan() {
            return "—".to_string();
        }
        if ratio < 0.0 {
            return "∞".to_string();
        }
        format!("{:.2}", ratio)
    }

    /// 完成度（0.0..=1.0）-> 百分比字符串
    pub fn format_percent(percent_done: f32) -> String {
        let clamped = percent_done.clamp(0.0, 1.0);
        format!("{:.1}%", clamped * 100.0)
    }

    /// 紧凑百分比：100% 不带小数，其余 1 位小数（与设计稿一致）
    pub fn format_percent_compact(percent_done: f32) -> String {
        let clamped = percent_done.clamp(0.0, 1.0);
        if clamped >= 0.9995 {
            "100%".to_string()
        } else {
            format!("{:.1}%", clamped * 100.0)
        }
    }

    /// 表格速度格式化：0 速留空让活跃任务一目了然；低于 1 KB/s 统一显示 `0.x KB/s`（不显示 B/s）
    pub fn format_speed_table(bytes_per_sec: u64) -> String {
        if bytes_per_sec == 0 {
            return String::new();
        }
        let kb = bytes_per_sec as f64 / 1024.0;
        if kb < 1024.0 {
            if kb >= 100.0 {
                format!("{:.0} KB/s", kb)
            } else {
                format!("{:.1} KB/s", kb.max(0.1))
            }
        } else {
            let mb = kb / 1024.0;
            if mb < 1024.0 {
                format!("{:.2} MB/s", mb)
            } else {
                format!("{:.2} GB/s", mb / 1024.0)
            }
        }
    }

    /// 字节大小（设计稿风格：<10 GB 保留 2 位，其余 1 位）
    pub fn format_size_smart(bytes: u64) -> String {
        if bytes == 0 {
            return "0 B".to_string();
        }
        const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
        let mut value = bytes as f64;
        let mut unit = 0usize;
        while value >= 1024.0 && unit < UNITS.len() - 1 {
            value /= 1024.0;
            unit += 1;
        }
        if unit == 0 {
            format!("{} B", bytes)
        } else if unit >= 3 && value < 10.0 {
            format!("{:.2} {}", value, UNITS[unit])
        } else {
            format!("{:.1} {}", value, UNITS[unit])
        }
    }

    /// 千分位整数格式（如 1,054）
    pub fn format_thousands(n: u64) -> String {
        let s = n.to_string();
        let bytes = s.as_bytes();
        let mut out = String::with_capacity(s.len() + s.len() / 3);
        for (i, &b) in bytes.iter().enumerate() {
            if i > 0 && (bytes.len() - i) % 3 == 0 {
                out.push(',');
            }
            out.push(b as char);
        }
        out
    }

    /// 时长（秒）-> `14d 6h 22m`
    pub fn format_duration(seconds: u64) -> String {
        if seconds < 60 {
            return format!("{}s", seconds);
        }
        let mins = seconds / 60;
        if mins < 60 {
            return format!("{}m {}s", mins, seconds % 60);
        }
        let hours = mins / 60;
        if hours < 24 {
            return format!("{}h {}m", hours, mins % 60);
        }
        let days = hours / 24;
        format!("{}d {}h {}m", days, hours % 24, mins % 60)
    }

    /// Unix 时间戳（秒）-> `YYYY-MM-DD HH:MM`（UTC+8 本地估算，零外部 crate 依赖）
    pub fn format_timestamp(ts: i64) -> String {
        if ts <= 0 {
            return "—".to_string();
        }
        // 使用公历算法转换 UTC+8（中国标准时间）
        let secs = ts + 8 * 3600;
        let days = secs.div_euclid(86400);
        let rem = secs.rem_euclid(86400);
        let hour = rem / 3600;
        let min = (rem % 3600) / 60;
        // Howard Hinnant civil_from_days
        let z = days + 719468;
        let era = if z >= 0 { z } else { z - 146096 } / 146097;
        let doe = (z - era * 146097) as u64;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let y = yoe as i64 + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = if m <= 2 { y + 1 } else { y };
        format!("{:04}-{:02}-{:02} {:02}:{:02}", year, m, d, hour, min)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub active_theme: ThemeId,
    pub default_dark_variant: DefaultDarkVariant,
    pub poll_interval_ms: u64,
    #[serde(default = "default_minimized_poll_ms")]
    pub minimized_poll_interval_ms: u64,
    pub inspector_height_px: f32,
    pub profiles: Vec<ServerProfile>,
    #[serde(default = "default_active_profile_id")]
    pub active_profile_id: String,
    #[serde(default = "default_true")]
    pub use_avg_speed_eta: bool,
    #[serde(default = "default_true")]
    pub show_add_dialog: bool,
    #[serde(default)]
    pub delete_torrent_after_add: bool,
    #[serde(default)]
    pub watch_clipboard: bool,
    /// 远程路径 -> 本地路径映射（如 /downloads/Pt -> Z:\Pt）
    #[serde(default)]
    pub path_mappings: Vec<(String, String)>,
    #[serde(default)]
    pub language: UiLanguage,
    #[serde(default = "default_true")]
    pub show_filter_pane: bool,
    #[serde(default = "default_true")]
    pub show_info_pane: bool,
    #[serde(default = "default_true")]
    pub show_status_bar: bool,
    #[serde(default = "default_true")]
    pub show_folder_grouping: bool,
    #[serde(default = "default_true")]
    pub show_tracker_grouping: bool,
    #[serde(default = "default_true")]
    pub show_label_grouping: bool,
    #[serde(default = "default_true")]
    pub resolve_country: bool,
    #[serde(default = "default_true")]
    pub show_country_flag: bool,
    #[serde(default = "default_geoip_v4_url")]
    pub geoip_v4_url: String,
    #[serde(default = "default_geoip_v6_url")]
    pub geoip_v6_url: String,
    #[serde(default = "ColumnConfig::default_columns")]
    pub columns: Vec<ColumnConfig>,
}

fn default_geoip_v4_url() -> String {
    "https://mailfud.org/geoip-legacy/GeoIP.dat.gz".to_string()
}

fn default_geoip_v6_url() -> String {
    "https://mailfud.org/geoip-legacy/GeoIPv6.dat.gz".to_string()
}

fn default_active_profile_id() -> String {
    "home".to_string()
}

fn default_minimized_poll_ms() -> u64 {
    20_000
}

fn default_true() -> bool {
    true
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            active_theme: ThemeId::Linear,
            default_dark_variant: DefaultDarkVariant::Linear,
            poll_interval_ms: 2000,
            minimized_poll_interval_ms: 20_000,
            inspector_height_px: 238.0,
            profiles: vec![ServerProfile::default()],
            active_profile_id: "home".to_string(),
            use_avg_speed_eta: true,
            show_add_dialog: true,
            delete_torrent_after_add: false,
            watch_clipboard: false,
            path_mappings: Vec::new(),
            language: UiLanguage::English,
            show_filter_pane: true,
            show_info_pane: true,
            show_status_bar: true,
            show_folder_grouping: true,
            show_tracker_grouping: true,
            show_label_grouping: true,
            resolve_country: true,
            show_country_flag: true,
            geoip_v4_url: default_geoip_v4_url(),
            geoip_v6_url: default_geoip_v6_url(),
            columns: ColumnConfig::default_columns(),
        }
    }
}

impl AppConfig {
    /// 便携模式配置文件路径：优先保存在程序可执行文件所在目录的 `config.toml`；
    /// 若目录只读（如 macOS `.app` 包内或系统目录）则回退到旧版应用数据目录或当前目录
    pub fn config_path() -> Option<std::path::PathBuf> {
        if let Some(exe_dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
            let in_macos_bundle = cfg!(target_os = "macos")
                && exe_dir.to_string_lossy().contains(".app/Contents/MacOS");
            if !in_macos_bundle {
                let candidate = exe_dir.join("config.toml");
                if candidate.exists() || Self::dir_is_writable(&exe_dir) {
                    return Some(candidate);
                }
            }
        }
        Self::legacy_appdata_config_path()
            .or_else(|| std::env::current_dir().ok().map(|dir| dir.join("config.toml")))
    }

    fn dir_is_writable(dir: &std::path::Path) -> bool {
        let probe = dir.join(".transgui_write_probe");
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&probe) {
            Ok(_) => {
                let _ = std::fs::remove_file(&probe);
                true
            }
            Err(_) => false,
        }
    }

    /// 旧版 `%APPDATA%` 配置路径（仅用于首次切换便携模式时自动迁移）
    fn legacy_appdata_config_path() -> Option<std::path::PathBuf> {
        directories::ProjectDirs::from("io", "transgui", "transgui-rs")
            .map(|dirs| dirs.config_dir().join("config.toml"))
    }

    /// 读取 TOML 配置；若程序目录尚无 `config.toml` 则自动从旧版 `%APPDATA%` 迁移过来，
    /// 文件缺失或损坏时回退默认值，并保证 `profiles` 非空
    pub fn load_or_default() -> Self {
        let mut migrated = false;
        let loaded = Self::config_path()
            .and_then(|path| {
                let raw = std::fs::read_to_string(&path).ok()?;
                toml::from_str::<Self>(&raw).ok()
            })
            .or_else(|| {
                let legacy = Self::legacy_appdata_config_path()?;
                let raw = std::fs::read_to_string(&legacy).ok()?;
                let cfg = toml::from_str::<Self>(&raw).ok()?;
                migrated = true;
                Some(cfg)
            });

        let mut config = loaded.unwrap_or_else(Self::default);
        if config.profiles.is_empty() {
            config.profiles = vec![ServerProfile::default()];
        }
        if !config.profiles.iter().any(|p| p.id == config.active_profile_id) {
            config.active_profile_id = config.profiles.first().map(|p| p.id.clone()).unwrap_or_default();
        }
        // 确保配置中补全所有 19 列定义（升级旧版 config.toml 时不丢列）
        for col in SortColumn::all() {
            if !config.columns.iter().any(|c| c.id == col) {
                config.columns.push(ColumnConfig {
                    id: col,
                    visible: col.default_visible(),
                    width: col.default_width(),
                });
            }
        }
        if migrated {
            let _ = config.save();
        }
        config
    }

    /// 序列化为 TOML 并写入配置文件（自动创建父目录）
    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::config_path().ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "no config directory available",
            )
        })?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let data = toml::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        std::fs::write(path, data)
    }
}

#[derive(Debug, Default)]
pub struct AppState {
    pub config: AppConfig,
    pub torrents: Vec<TorrentSummary>,
    pub selected_torrent_id: Option<i64>,
    pub selected_torrent_ids: BTreeSet<i64>,
    pub selected_detail: Option<TorrentDetail>,
    pub status_filter: StatusFilter,
    pub folder_filter: Option<String>,
    pub tracker_filter: Option<String>,
    pub label_filter: Option<String>,
    pub search_query: String,
    pub active_tab: InspectorTab,
    pub server_version: Option<String>,
    pub free_space_bytes: Option<u64>,
    pub connected: bool,
    pub manually_disconnected: bool,
    pub sort_column: SortColumn,
    pub sort_direction: SortDirection,
    pub session_info: Option<SessionInfo>,
    pub session_stats: Option<SessionStats>,
    pub last_error: Option<String>,
}

fn status_sort_rank(status: TorrentStatus) -> u8 {
    match status {
        TorrentStatus::Downloading => 0,
        TorrentStatus::DownloadWait => 1,
        TorrentStatus::Checking => 2,
        TorrentStatus::CheckWait => 3,
        TorrentStatus::Error => 4,
        TorrentStatus::SeedWait => 5,
        TorrentStatus::Seeding => 6,
        TorrentStatus::Stopped => 7,
    }
}

impl AppState {
    pub fn with_config(config: AppConfig) -> Self {
        Self {
            config,
            ..Default::default()
        }
    }

    /// 当前选中的服务配置（id 不存在时回退到第一个）
    pub fn active_profile(&self) -> ServerProfile {
        self.config
            .profiles
            .iter()
            .find(|p| p.id == self.config.active_profile_id)
            .or_else(|| self.config.profiles.first())
            .cloned()
            .unwrap_or_default()
    }

    pub fn active_profile_mut(&mut self) -> &mut ServerProfile {
        let id = self.config.active_profile_id.clone();
        if self.config.profiles.is_empty() {
            panic!("config.profiles must contain at least one profile");
        }
        let idx = self
            .config
            .profiles
            .iter()
            .position(|p| p.id == id)
            .unwrap_or(0);
        &mut self.config.profiles[idx]
    }

    /// 切换活动 profile；id 不存在时忽略
    pub fn select_profile(&mut self, profile_id: &str) {
        if self.config.profiles.iter().any(|p| p.id == profile_id) {
            self.config.active_profile_id = profile_id.to_string();
        }
    }

    /// 生成不重复的 profile id
    pub fn unique_profile_id(&self, base_name: &str) -> String {
        let mut slug: String = base_name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        while slug.contains("--") {
            slug = slug.replace("--", "-");
        }
        let base = slug.trim_matches('-');
        let base = if base.is_empty() { "server" } else { base };
        if !self.config.profiles.iter().any(|p| p.id == base) {
            return base.to_string();
        }
        let mut idx = 2usize;
        loop {
            let cand = format!("{}-{}", base, idx);
            if !self.config.profiles.iter().any(|p| p.id == cand) {
                return cand;
            }
            idx += 1;
        }
    }

    /// 新增一台服务器配置（绝不覆盖已有配置！），返回新 id
    pub fn add_new_profile(&mut self, mut profile: ServerProfile) -> String {
        let id = self.unique_profile_id(&profile.name);
        profile.id = id.clone();
        self.config.profiles.push(profile);
        id
    }

    /// 按 id 更新已有服务器配置；若 id 不存在则作为新服务器追加
    pub fn upsert_profile(&mut self, profile: ServerProfile) -> String {
        if let Some(existing) = self.config.profiles.iter_mut().find(|p| p.id == profile.id) {
            *existing = profile.clone();
            profile.id
        } else {
            self.add_new_profile(profile)
        }
    }

    /// 删除指定 id 的服务器配置（至少保留 1 台）
    pub fn delete_profile(&mut self, id: &str) -> bool {
        if self.config.profiles.len() <= 1 {
            return false;
        }
        let before = self.config.profiles.len();
        self.config.profiles.retain(|p| p.id != id);
        if self.config.profiles.len() == before {
            return false;
        }
        if self.config.active_profile_id == id {
            if let Some(first) = self.config.profiles.first() {
                self.config.active_profile_id = first.id.clone();
            }
        }
        true
    }

    /// 合并从原版 `transgui.ini` 导入的服务器列表（按 host:port/rpc_path 去重，绝不覆盖已有配置），返回新增数量
    pub fn merge_imported_profiles(&mut self, imported: Vec<ServerProfile>) -> usize {
        let mut added = 0usize;
        for mut prof in imported {
            let exists = self.config.profiles.iter().any(|p| {
                p.host.eq_ignore_ascii_case(&prof.host)
                    && p.port == prof.port
                    && p.rpc_path == prof.rpc_path
            });
            if !exists {
                let id = self.unique_profile_id(&prof.name);
                prof.id = id;
                self.config.profiles.push(prof);
                added += 1;
            }
        }
        added
    }

    /// 记录最近使用的下载目录到当前活动服务器历史（上限 16 条）
    pub fn record_folder_history(&mut self, dir: &str) {
        let trimmed = dir.trim();
        if trimmed.is_empty() {
            return;
        }
        let prof = self.active_profile_mut();
        prof.folder_history.retain(|d| d != trimmed);
        prof.folder_history.insert(0, trimmed.to_string());
        prof.folder_history.truncate(16);
    }

    /// 多选操作：单选、Ctrl 反选、Shift 范围选、Ctrl+A 全选
    pub fn select_single(&mut self, id: i64) {
        self.selected_torrent_ids.clear();
        self.selected_torrent_ids.insert(id);
        self.selected_torrent_id = Some(id);
    }

    pub fn toggle_select(&mut self, id: i64) {
        if self.selected_torrent_ids.contains(&id) {
            self.selected_torrent_ids.remove(&id);
            if self.selected_torrent_id == Some(id) {
                self.selected_torrent_id = self.selected_torrent_ids.iter().next().copied();
            }
        } else {
            self.selected_torrent_ids.insert(id);
            self.selected_torrent_id = Some(id);
        }
    }

    pub fn select_range(&mut self, target_id: i64) {
        let ordered: Vec<i64> = self.filtered_torrents().iter().map(|t| t.id).collect();
        let Some(target_idx) = ordered.iter().position(|&x| x == target_id) else {
            self.select_single(target_id);
            return;
        };
        let anchor_idx = self
            .selected_torrent_id
            .and_then(|aid| ordered.iter().position(|&x| x == aid))
            .unwrap_or(target_idx);
        let (lo, hi) = if anchor_idx <= target_idx {
            (anchor_idx, target_idx)
        } else {
            (target_idx, anchor_idx)
        };
        for &id in &ordered[lo..=hi] {
            self.selected_torrent_ids.insert(id);
        }
        self.selected_torrent_id = Some(target_id);
    }

    pub fn select_all_filtered(&mut self) {
        let ids: Vec<i64> = self.filtered_torrents().iter().map(|t| t.id).collect();
        self.selected_torrent_ids = ids.iter().copied().collect();
        if self.selected_torrent_id.is_none()
            || !self
                .selected_torrent_id
                .is_some_and(|id| self.selected_torrent_ids.contains(&id))
        {
            self.selected_torrent_id = ids.first().copied();
        }
    }

    pub fn is_selected(&self, id: i64) -> bool {
        self.selected_torrent_ids.contains(&id) || self.selected_torrent_id == Some(id)
    }

    pub fn selected_ids_vec(&self) -> Vec<i64> {
        if !self.selected_torrent_ids.is_empty() {
            self.selected_torrent_ids.iter().copied().collect()
        } else {
            self.selected_torrent_id.into_iter().collect()
        }
    }

    /// 选中任务总大小统计：`(选中数, 总大小, 剩余大小)`
    pub fn selected_size_summary(&self) -> (usize, u64, u64) {
        let ids = self.selected_ids_vec();
        let mut total = 0u64;
        let mut left = 0u64;
        let mut count = 0usize;
        for t in &self.torrents {
            if ids.contains(&t.id) {
                count += 1;
                total = total.saturating_add(t.total_size);
                left = left.saturating_add(t.left_until_done);
            }
        }
        (count, total, left)
    }

    /// 将远程路径按当前服务器（优先）及全局 PathMap 映射为本机 Windows 路径
    pub fn resolve_local_path(&self, remote_path: &str) -> Option<String> {
        let norm_remote = remote_path.trim().replace('\\', "/");
        let prof = self.active_profile();
        let mappings = prof
            .path_mappings
            .iter()
            .chain(self.config.path_mappings.iter());
        for (r_prefix, l_prefix) in mappings {
            let rp = r_prefix.trim().replace('\\', "/");
            let rp_clean = rp.trim_end_matches('/');
            if rp_clean.is_empty() {
                continue;
            }
            if norm_remote == rp_clean {
                return Some(l_prefix.trim().to_string());
            }
            if let Some(rest) = norm_remote.strip_prefix(&format!("{}/", rp_clean)) {
                let sep = if l_prefix.contains('\\') || l_prefix.contains(':') {
                    '\\'
                } else {
                    '/'
                };
                let lp = l_prefix.trim().trim_end_matches(['/', '\\']);
                let tail = if sep == '\\' {
                    rest.replace('/', "\\")
                } else {
                    rest.to_string()
                };
                return Some(format!("{}{}{}", lp, sep, tail));
            }
        }
        // 若本身就是 Windows 本地盘符或 UNC 路径，直接返回
        if remote_path.starts_with(r"\\") || remote_path.get(1..2) == Some(":") {
            return Some(remote_path.to_string());
        }
        None
    }

    /// 按标签聚合：`(label, 任务数)`
    pub fn label_groups(&self) -> Vec<(String, usize)> {
        let mut groups: Vec<(String, usize)> = Vec::new();
        for t in &self.torrents {
            for label in &t.labels {
                let l = label.trim();
                if l.is_empty() {
                    continue;
                }
                if let Some(entry) = groups.iter_mut().find(|(x, _)| x == l) {
                    entry.1 += 1;
                } else {
                    groups.push((l.to_string(), 1));
                }
            }
        }
        groups.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        groups
    }

    /// 设置默认组的暗黑变体；若当前就在 CoralLinear 暗色下，同步更新 active_theme
    pub fn set_default_dark_variant(&mut self, variant: DefaultDarkVariant) {
        self.config.default_dark_variant = variant;
        if self.config.active_theme.skin_group() == SkinGroup::CoralLinear
            && self.config.active_theme.is_dark()
        {
            self.config.active_theme = ThemeId::from_group(
                SkinGroup::CoralLinear,
                true,
                self.config.default_dark_variant,
            );
        }
    }

    /// 点击表头排序：同列翻转方向，异列重新升序（速度/大小/进度/比率默认降序）
    pub fn toggle_sort(&mut self, col: SortColumn) {
        if self.sort_column == col {
            self.sort_direction = match self.sort_direction {
                SortDirection::Asc => SortDirection::Desc,
                SortDirection::Desc => SortDirection::Asc,
            };
            return;
        }
        self.sort_column = col;
        self.sort_direction = match col {
            SortColumn::Size
            | SortColumn::Progress
            | SortColumn::DownloadSpeed
            | SortColumn::UploadSpeed
            | SortColumn::Ratio => SortDirection::Desc,
            _ => SortDirection::Asc,
        };
    }

    /// 状态过滤
    pub fn matches_status_filter(t: &TorrentSummary, filter: StatusFilter) -> bool {
        match filter {
            StatusFilter::All => true,
            StatusFilter::Downloading => matches!(
                t.status,
                TorrentStatus::Downloading
                    | TorrentStatus::DownloadWait
                    | TorrentStatus::Checking
                    | TorrentStatus::CheckWait
            ),
            StatusFilter::Seeding => {
                matches!(t.status, TorrentStatus::Seeding | TorrentStatus::SeedWait)
            }
            StatusFilter::Active => t.rate_download > 0 || t.rate_upload > 0,
            StatusFilter::Idle => {
                t.rate_download == 0
                    && t.rate_upload == 0
                    && !matches!(t.status, TorrentStatus::Stopped | TorrentStatus::Error)
            }
            StatusFilter::Stopped => t.status == TorrentStatus::Stopped,
            StatusFilter::Error => t.status == TorrentStatus::Error,
        }
    }

    /// 7 个状态过滤器的任务计数
    pub fn status_counts(&self) -> [(StatusFilter, usize); 7] {
        let all = StatusFilter::all();
        let mut counts = [(StatusFilter::All, 0usize); 7];
        for (idx, &filter) in all.iter().enumerate() {
            let count = self
                .torrents
                .iter()
                .filter(|t| Self::matches_status_filter(t, filter))
                .count();
            counts[idx] = (filter, count);
        }
        counts
    }

    /// 按下载目录聚合：`(完整路径, 末级目录名, 任务数)`，计数降序、名称升序
    pub fn folder_groups(&self) -> Vec<(String, String, usize)> {
        let mut groups: Vec<(String, String, usize)> = Vec::new();
        for t in &self.torrents {
            let full = t.download_dir.trim().to_string();
            if full.is_empty() {
                continue;
            }
            let leaf = full
                .trim_end_matches(['/', '\\'])
                .rsplit(['/', '\\'])
                .next()
                .unwrap_or(full.as_str())
                .to_string();
            if let Some(entry) = groups.iter_mut().find(|(path, _, _)| *path == full) {
                entry.2 += 1;
            } else {
                groups.push((full.clone(), leaf, 1));
            }
        }
        groups.sort_by(|a, b| b.2.cmp(&a.2).then(a.1.cmp(&b.1)));
        groups
    }

    /// 按 tracker 主机聚合：`(host, 任务数)`，计数降序、host 升序
    pub fn tracker_groups(&self) -> Vec<(String, usize)> {
        let mut groups: Vec<(String, usize)> = Vec::new();
        for t in &self.torrents {
            let host = if !t.primary_tracker.is_empty() {
                t.primary_tracker.as_str()
            } else {
                t.trackers.first().map(|s| s.as_str()).unwrap_or("")
            };
            if host.is_empty() {
                continue;
            }
            if let Some(entry) = groups.iter_mut().find(|(h, _)| h == host) {
                entry.1 += 1;
            } else {
                groups.push((host.to_string(), 1));
            }
        }
        groups.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        groups
    }

    /// 应用状态/文件夹/tracker/搜索过滤并按当前排序列排序
    pub fn filtered_torrents(&self) -> Vec<&TorrentSummary> {
        let query = self.search_query.trim().to_lowercase();
        let folder = self
            .folder_filter
            .as_ref()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let tracker = self
            .tracker_filter
            .as_ref()
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty());

        let label_f = self
            .label_filter
            .as_ref()
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty());

        let mut list: Vec<&TorrentSummary> = self
            .torrents
            .iter()
            .filter(|t| Self::matches_status_filter(t, self.status_filter))
            .filter(|t| {
                folder.as_ref().is_none_or(|f| {
                    t.download_dir.trim() == f.as_str()
                        || t.download_dir
                            .trim_end_matches(['/', '\\'])
                            .rsplit(['/', '\\'])
                            .next()
                            == Some(f.as_str())
                })
            })
            .filter(|t| {
                tracker.as_ref().is_none_or(|f| {
                    t.primary_tracker.eq_ignore_ascii_case(f.as_str())
                        || t.trackers
                            .iter()
                            .any(|h| h.eq_ignore_ascii_case(f.as_str()))
                })
            })
            .filter(|t| {
                label_f
                    .as_ref()
                    .is_none_or(|lf| t.labels.iter().any(|l| l.eq_ignore_ascii_case(lf)))
            })
            .filter(|t| {
                if query.is_empty() {
                    true
                } else {
                    t.name.to_lowercase().contains(&query)
                        || t.hash_string.to_lowercase().contains(&query)
                        || t.download_dir.to_lowercase().contains(&query)
                        || t.primary_tracker.to_lowercase().contains(&query)
                        || t.labels.iter().any(|l| l.to_lowercase().contains(&query))
                }
            })
            .collect();

        let desc = self.sort_direction == SortDirection::Desc;
        list.sort_by(|a, b| {
            let ord = match self.sort_column {
                SortColumn::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                SortColumn::Size => a.total_size.cmp(&b.total_size),
                SortColumn::Progress => a.percent_done.total_cmp(&b.percent_done),
                SortColumn::Status => status_sort_rank(a.status)
                    .cmp(&status_sort_rank(b.status))
                    .then_with(|| b.percent_done.total_cmp(&a.percent_done))
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
                SortColumn::Seeds => a.peers_sending_to_us.cmp(&b.peers_sending_to_us),
                SortColumn::Peers => a.peers_getting_from_us.cmp(&b.peers_getting_from_us),
                SortColumn::DownloadSpeed => a.rate_download.cmp(&b.rate_download),
                SortColumn::UploadSpeed => a.rate_upload.cmp(&b.rate_upload),
                SortColumn::Eta => a.eta_seconds.cmp(&b.eta_seconds),
                SortColumn::Ratio => a.upload_ratio.total_cmp(&b.upload_ratio),
                SortColumn::Uploaded => a.uploaded_ever.cmp(&b.uploaded_ever),
                SortColumn::Downloaded => a.downloaded_ever.cmp(&b.downloaded_ever),
                SortColumn::SizeLeft => a.left_until_done.cmp(&b.left_until_done),
                SortColumn::QueuePosition => a.queue_position.cmp(&b.queue_position),
                SortColumn::AddedDate => a.added_date.cmp(&b.added_date),
                SortColumn::DoneDate => a.done_date.cmp(&b.done_date),
                SortColumn::Tracker => a
                    .primary_tracker
                    .to_lowercase()
                    .cmp(&b.primary_tracker.to_lowercase()),
                SortColumn::SavePath => a
                    .download_dir
                    .to_lowercase()
                    .cmp(&b.download_dir.to_lowercase()),
                SortColumn::Labels => a.labels.join(",").cmp(&b.labels.join(",")),
            };
            if desc {
                ord.reverse()
            } else {
                ord
            }
        });
        list
    }

    pub fn selected_torrent(&self) -> Option<&TorrentSummary> {
        let id = self.selected_torrent_id?;
        self.torrents.iter().find(|t| t.id == id)
    }

    /// 当前活动任务的上传/下载速度合计（bytes/s）
    pub fn total_speeds(&self) -> (u64, u64) {
        self.torrents
            .iter()
            .fold((0u64, 0u64), |(down, up), t| {
                (down + t.rate_download, up + t.rate_upload)
            })
    }

    pub fn set_skin_group(&mut self, group: SkinGroup) {
        let dark = self.config.active_theme.is_dark();
        self.config.active_theme =
            ThemeId::from_group(group, dark, self.config.default_dark_variant);
    }

    pub fn toggle_dark_light(&mut self) {
        self.config.active_theme = self
            .config
            .active_theme
            .toggle_mode(self.config.default_dark_variant);
    }

    pub fn set_theme(&mut self, id: ThemeId) {
        self.config.active_theme = id;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_model::{SortColumn, SortDirection, StatusFilter, TorrentStatus};

    fn summary(id: i64, name: &str, status: TorrentStatus, down: u64, up: u64) -> TorrentSummary {
        TorrentSummary {
            id,
            hash_string: format!("hash-{}", id),
            name: name.to_string(),
            status,
            total_size: 1000,
            percent_done: 0.5,
            rate_download: down,
            rate_upload: up,
            upload_ratio: 1.0,
            eta_seconds: 60,
            peers_sending_to_us: 1,
            peers_getting_from_us: 2,
            download_dir: "D:/Downloads/Movie".to_string(),
            primary_tracker: "tracker.example.com".to_string(),
            primary_tracker_announce: "https://tracker.example.com/announce".to_string(),
            error_string: String::new(),
            labels: vec![],
            uploaded_ever: 0,
            downloaded_ever: 0,
            queue_position: 0,
            added_date: 0,
            trackers: vec!["tracker.example.com".to_string()],
            seeders_total: 10,
            leechers_total: 5,
            piece_count: 100,
            piece_size: 4_194_304,
            have_valid: 500,
            left_until_done: 500,
            done_date: 0,
            creator: String::new(),
            comment: String::new(),
            magnet_link: String::new(),
            bandwidth_priority: 0,
            download_limited: false,
            download_limit_kbps: 0,
            upload_limited: false,
            upload_limit_kbps: 0,
            honors_session_limits: true,
            seed_ratio_mode: 0,
            seed_ratio_limit: 2.0,
            seed_idle_mode: 0,
            seed_idle_limit: 30,
            peer_limit: 50,
        }
    }

    fn state_with(torrents: Vec<TorrentSummary>) -> AppState {
        AppState {
            torrents,
            ..Default::default()
        }
    }

    #[test]
    fn theme_toggling_and_skin_groups() {
        let mut state = AppState::default();
        assert_eq!(state.config.active_theme, ThemeId::Linear);

        state.toggle_dark_light();
        assert_eq!(state.config.active_theme, ThemeId::CoralDaylight);
        state.toggle_dark_light();
        assert_eq!(state.config.active_theme, ThemeId::Linear);

        state.set_skin_group(SkinGroup::KyotoNotion);
        assert_eq!(state.config.active_theme, ThemeId::KyotoDusk);
        state.toggle_dark_light();
        assert_eq!(state.config.active_theme, ThemeId::Notion);

        state.set_skin_group(SkinGroup::Solar);
        assert_eq!(state.config.active_theme, ThemeId::SolarDaylight);
        state.toggle_dark_light();
        assert_eq!(state.config.active_theme, ThemeId::KeynoteSolar);

        // 切回 Coral 暗黑，并验证默认暗黑变体同步
        state.set_skin_group(SkinGroup::CoralLinear);
        state.toggle_dark_light(); // -> daylight
        state.toggle_dark_light(); // -> dark
        assert_eq!(state.config.active_theme, ThemeId::Linear);
        state.set_default_dark_variant(DefaultDarkVariant::RaycastCoral);
        assert_eq!(state.config.active_theme, ThemeId::RaycastCoral);
        state.toggle_dark_light();
        assert_eq!(state.config.active_theme, ThemeId::CoralDaylight);
        state.toggle_dark_light();
        assert_eq!(state.config.active_theme, ThemeId::RaycastCoral);
    }

    #[test]
    fn profile_selection_and_config_roundtrip() {
        let mut config = AppConfig::default();
        config.profiles.push(ServerProfile {
            id: "work".to_string(),
            name: "Work".to_string(),
            ..Default::default()
        });
        let mut state = AppState::with_config(config);
        assert_eq!(state.active_profile().id, "home");
        state.select_profile("work");
        assert_eq!(state.active_profile().id, "work");
        assert_eq!(state.active_profile_mut().name, "Work");
        state.select_profile("missing");
        assert_eq!(state.active_profile().id, "work");
    }

    #[test]
    fn status_filter_and_counts() {
        let state = state_with(vec![
            summary(1, "a", TorrentStatus::Downloading, 100, 0),
            summary(2, "b", TorrentStatus::Seeding, 0, 100),
            summary(3, "c", TorrentStatus::Stopped, 0, 0),
            summary(4, "d", TorrentStatus::Error, 0, 0),
            summary(5, "e", TorrentStatus::Checking, 0, 0),
            summary(6, "f", TorrentStatus::SeedWait, 0, 0),
        ]);
        let counts = state.status_counts();
        let get = |f: StatusFilter| counts.iter().find(|(x, _)| *x == f).unwrap().1;
        assert_eq!(get(StatusFilter::All), 6);
        assert_eq!(get(StatusFilter::Downloading), 2);
        assert_eq!(get(StatusFilter::Seeding), 2);
        assert_eq!(get(StatusFilter::Active), 2);
        assert_eq!(get(StatusFilter::Stopped), 1);
        assert_eq!(get(StatusFilter::Error), 1);
        assert_eq!(state.filtered_torrents().len(), 6);
    }

    #[test]
    fn folder_tracker_search_filters() {
        let t1 = summary(1, "Ubuntu", TorrentStatus::Downloading, 100, 0);
        let mut t2 = summary(2, "Debian", TorrentStatus::Seeding, 0, 100);
        t2.download_dir = "D:/Downloads/Other".to_string();
        t2.primary_tracker = "other.example.com".to_string();
        t2.trackers = vec!["other.example.com".to_string()];
        let state = state_with(vec![t1.clone(), t2.clone()]);

        assert_eq!(state.folder_groups()[0].0, "D:/Downloads/Movie");
        assert_eq!(state.folder_groups()[1].0, "D:/Downloads/Other");
        assert_eq!(state.folder_groups().len(), 2);
        assert_eq!(state.tracker_groups().len(), 2);

        let state = AppState {
            folder_filter: Some("Other".to_string()),
            ..state_with(vec![summary(1, "x", TorrentStatus::Downloading, 0, 0)])
        };
        assert_eq!(state.filtered_torrents().len(), 0);

        let state = AppState {
            folder_filter: Some("Movie".to_string()),
            ..state_with(vec![summary(1, "x", TorrentStatus::Downloading, 0, 0)])
        };
        assert_eq!(state.filtered_torrents().len(), 1);

        let state = AppState {
            tracker_filter: Some("other.example.com".to_string()),
            ..state_with(vec![t1.clone(), t2.clone()])
        };
        assert_eq!(state.filtered_torrents().len(), 1);

        let state = AppState {
            search_query: "ubuntu".to_string(),
            ..state_with(vec![t1.clone(), t2.clone()])
        };
        let filtered = state.filtered_torrents();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].name, "Ubuntu");

        let state = AppState {
            search_query: "hash-2".to_string(),
            ..state_with(vec![t1.clone(), t2.clone()])
        };
        assert_eq!(state.filtered_torrents()[0].id, 2);
    }

    #[test]
    fn sorting_toggles_column_and_direction() {
        let t_small = |id, name: &str, size: u64, speed: u64| TorrentSummary {
            id,
            name: name.to_string(),
            total_size: size,
            rate_download: speed,
            ..summary(0, "base", TorrentStatus::Downloading, 0, 0)
        };
        let state = AppState {
            sort_column: SortColumn::Size,
            sort_direction: SortDirection::Desc,
            torrents: vec![
                t_small(1, "small", 100, 100),
                t_small(2, "big", 9999, 500),
            ],
            ..Default::default()
        };
        assert_eq!(state.filtered_torrents()[0].id, 2);

        let state = AppState {
            sort_column: SortColumn::DownloadSpeed,
            sort_direction: SortDirection::Asc,
            ..state
        };
        assert_eq!(state.filtered_torrents()[0].id, 1);

        let mut state = AppState::default();
        assert_eq!(state.sort_column, SortColumn::Status);
        assert_eq!(state.sort_direction, SortDirection::Asc);
        state.toggle_sort(SortColumn::Status);
        assert_eq!(state.sort_column, SortColumn::Status);
        assert_eq!(state.sort_direction, SortDirection::Desc);
        state.toggle_sort(SortColumn::Status);
        assert_eq!(state.sort_direction, SortDirection::Asc);
        state.toggle_sort(SortColumn::DownloadSpeed);
        assert_eq!(state.sort_column, SortColumn::DownloadSpeed);
        assert_eq!(state.sort_direction, SortDirection::Desc);
    }

    #[test]
    fn selection_and_total_speeds() {
        let state = state_with(vec![
            summary(1, "a", TorrentStatus::Downloading, 100, 10),
            summary(2, "b", TorrentStatus::Seeding, 0, 20),
        ]);
        assert!(state.selected_torrent().is_none());
        let state = AppState {
            selected_torrent_id: Some(2),
            ..state
        };
        assert_eq!(state.selected_torrent().unwrap().id, 2);
        assert_eq!(state.total_speeds(), (100, 30));
    }

    #[test]
    fn formatting_helpers() {
        assert_eq!(format::format_bytes(0), "0 B");
        assert_eq!(format::format_bytes(999), "999 B");
        assert_eq!(format::format_bytes(1024), "1.0 KB");
        assert_eq!(format::format_bytes(1536), "1.5 KB");
        assert_eq!(format::format_bytes(5 * 1024 * 1024), "5.0 MB");
        assert_eq!(format::format_bytes(1024 * 1024 * 1024 * 3 / 2), "1.5 GB");

        assert_eq!(format::format_speed(0), "0 B/s");
        assert_eq!(format::format_speed(1024), "1.0 KB/s");
        assert_eq!(format::format_speed(1024 * 1024 / 2), "512.0 KB/s");

        assert_eq!(format::format_speed_table(0), "");
        assert_eq!(format::format_speed_table(500), "0.5 KB/s");
        assert_eq!(format::format_speed_table(1024), "1.0 KB/s");
        assert_eq!(format::format_speed_table(1024 * 1024), "1.00 MB/s");

        assert_eq!(format::format_eta_table(-1), "");
        assert_eq!(format::format_eta_table(60), "1m 0s");

        assert_eq!(format::format_eta(-1), "∞");
        assert_eq!(format::format_eta(0), "0s");
        assert_eq!(format::format_eta(59), "59s");
        assert_eq!(format::format_eta(60), "1m 0s");
        assert_eq!(format::format_eta(3665), "1h 1m");
        assert_eq!(format::format_eta(90000), "1d 1h");

        assert_eq!(format::format_ratio(0.0), "0.00");
        assert_eq!(format::format_ratio(1.5), "1.50");

        assert_eq!(format::format_percent(0.5), "50.0%");
        assert_eq!(format::format_percent(1.0), "100.0%");
        assert_eq!(format::format_percent(-0.1), "0.0%");
    }

    #[test]
    fn multi_server_crud_never_overwrites_existing_profiles() {
        let mut state = AppState::default();
        assert_eq!(state.config.profiles.len(), 1);
        assert_eq!(state.config.profiles[0].name, "Home");

        // 添加第二台服务器（Beelink）绝不能覆盖 Home
        let beelink_id = state.add_new_profile(ServerProfile {
            id: String::new(),
            name: "Beelink".to_string(),
            host: "192.168.1.100".to_string(),
            port: 9091,
            ..Default::default()
        });
        assert_eq!(state.config.profiles.len(), 2);
        assert_eq!(state.config.profiles[0].name, "Home");
        assert_eq!(state.config.profiles[1].id, beelink_id);
        assert_eq!(state.config.profiles[1].host, "192.168.1.100");

        // 同名新增自动分配唯一 id，不覆盖已有
        let dup_id = state.add_new_profile(ServerProfile {
            id: String::new(),
            name: "Beelink".to_string(),
            host: "192.168.2.7".to_string(),
            port: 9091,
            ..Default::default()
        });
        assert_ne!(dup_id, beelink_id);
        assert_eq!(state.config.profiles.len(), 3);

        // 删除一台后仍保留其他两台，删到最后一台受保护不可删
        assert!(state.delete_profile(&dup_id));
        assert_eq!(state.config.profiles.len(), 2);
        assert!(state.delete_profile(&beelink_id));
        assert_eq!(state.config.profiles.len(), 1);
        assert!(!state.delete_profile("home"));
        assert_eq!(state.config.profiles.len(), 1);
    }

    #[test]
    fn multi_select_and_path_mapping() {
        let mut state = state_with(vec![
            summary(1, "Alpha", TorrentStatus::Downloading, 100, 0),
            summary(2, "Beta", TorrentStatus::Seeding, 0, 50),
            summary(3, "Gamma", TorrentStatus::Stopped, 0, 0),
        ]);
        state.select_single(1);
        assert_eq!(state.selected_ids_vec(), vec![1]);
        state.select_range(3);
        assert_eq!(state.selected_ids_vec(), vec![1, 2, 3]);
        state.toggle_select(2);
        assert_eq!(state.selected_ids_vec(), vec![1, 3]);
        state.select_all_filtered();
        assert_eq!(state.selected_ids_vec(), vec![1, 2, 3]);
        let (cnt, total, _) = state.selected_size_summary();
        assert_eq!(cnt, 3);
        assert_eq!(total, 3000);

        state.active_profile_mut().path_mappings =
            vec![("/downloads/Pt".to_string(), r"\\192.168.1.100\Pt".to_string())];
        assert_eq!(
            state.resolve_local_path("/downloads/Pt/Movie"),
            Some(r"\\192.168.1.100\Pt\Movie".to_string())
        );
        assert_eq!(
            state.resolve_local_path("/downloads/Pt"),
            Some(r"\\192.168.1.100\Pt".to_string())
        );
    }

    #[test]
    fn transgui_ini_importer_parses_hosts_and_deduplicates() {
        let tmp = std::env::temp_dir().join("transgui_rs_test_import.ini");
        let sample = r#"[Hosts]
Count=2
Host1=Home
Host2=Beelink

[Connection.Home]
Host=192.168.1.100
Port=9091
UseSSL=0
RPCPath=/transmission/rpc
UserName=admin
PathMap=/downloads/Pt=\\192.168.1.100\Pt
DownSpeeds=100,500,2000

[AddTorrent.Home]
LastDownloadDir=/downloads/Pt
FolderCount=2
Folder0=/downloads/Pt
Folder1=/downloads/VV

[Connection.Beelink]
Host=192.168.1.101
Port=9091
UseSSL=1
"#;
        std::fs::write(&tmp, sample).unwrap();
        let imported = transgui_ini::import_from_ini(&tmp).unwrap();
        let _ = std::fs::remove_file(&tmp);
        assert_eq!(imported.len(), 2);
        assert_eq!(imported[0].name, "Home");
        assert_eq!(imported[0].host, "192.168.1.100");
        assert_eq!(imported[0].folder_history, vec!["/downloads/Pt", "/downloads/VV"]);
        assert_eq!(imported[0].down_speed_presets_kbps, vec![100, 500, 2000]);
        assert_eq!(imported[1].name, "Beelink");
        assert!(imported[1].use_https);

        let mut state = AppState::default();
        // 默认已有 name="Home" (127.0.0.1)，但 host 不同；name="Home" 会去重，只新增 Beelink；
        // 把默认改为不同名后则全部导入
        state.config.profiles[0].name = "Local".to_string();
        let added = state.merge_imported_profiles(imported.clone());
        assert_eq!(added, 2);
        assert_eq!(state.config.profiles.len(), 3);
        let added_again = state.merge_imported_profiles(imported);
        assert_eq!(added_again, 0);
    }
}
