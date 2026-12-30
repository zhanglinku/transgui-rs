pub mod geoip;

use base64::Engine;
use core_model::{
    PeerEntry, ServerProfile, SessionInfo, SessionStats, TorrentDetail, TorrentFileEntry,
    TorrentSummary, TrackerEntry, TransferStats,
};
use reqwest::{header, Client, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

pub const SESSION_ID_HEADER: &str = "X-Transmission-Session-Id";

#[derive(Debug, Error)]
pub enum RpcError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("RPC error response: {0}")]
    Remote(String),
    #[error("Missing X-Transmission-Session-Id header on 409 response")]
    MissingSessionId,
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Serialize)]
struct RpcRequest {
    method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    arguments: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct RpcResponse {
    pub result: String,
    #[serde(default)]
    pub arguments: Value,
}

/// 单轮轮询的完整快照：会话信息 + 统计 + 任务列表 + 下载目录剩余空间
#[derive(Debug, Clone)]
pub struct PollSnapshot {
    pub session: SessionInfo,
    pub stats: SessionStats,
    pub torrents: Vec<TorrentSummary>,
    pub free_space_bytes: Option<u64>,
}

/// 从 `trackerStats[].host` / `announce` 中提取可读的 tracker 主机名。
///
/// 去掉 scheme、`/path`、`:port`，转小写；无法解析时返回 `None`。
fn extract_tracker_host(raw: &str) -> Option<String> {
    let mut s = raw.trim();
    for scheme in ["https://", "http://", "wss://", "udp://"] {
        if let Some(rest) = s.strip_prefix(scheme) {
            s = rest;
            break;
        }
    }
    if let Some(idx) = s.find('/') {
        s = &s[..idx];
    }
    if let Some(idx) = s.rfind(':') {
        let rest = &s[idx + 1..];
        if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) {
            s = &s[..idx];
        }
    }
    let host = s.trim().to_lowercase();
    if host.is_empty() {
        None
    } else {
        Some(host)
    }
}

fn parse_session_info(v: Value) -> SessionInfo {
    SessionInfo {
        version: v["version"].as_str().unwrap_or("").to_string(),
        download_dir: v["download-dir"].as_str().unwrap_or("").to_string(),
        rename_partial_files: v["rename-partial-files"].as_bool().unwrap_or_default(),
        incomplete_dir_enabled: v["incomplete-dir-enabled"].as_bool().unwrap_or_default(),
        incomplete_dir: v["incomplete-dir"].as_str().unwrap_or("").to_string(),
        seed_ratio_limited: v["seedRatioLimited"].as_bool().unwrap_or_default(),
        seed_ratio_limit: v["seedRatioLimit"].as_f64().unwrap_or(2.0),
        idle_seeding_limit_enabled: v["idle-seeding-limit-enabled"].as_bool().unwrap_or_default(),
        idle_seeding_limit: v["idle-seeding-limit"].as_u64().unwrap_or(30),
        cache_size_mb: v["cache-size-mb"].as_u64().unwrap_or(4),
        peer_port: v["peer-port"].as_u64().unwrap_or(51413) as u16,
        peer_port_random_on_start: v["peer-port-random-on-start"].as_bool().unwrap_or_default(),
        port_forwarding_enabled: v["port-forwarding-enabled"].as_bool().unwrap_or_default(),
        dht_enabled: v["dht-enabled"].as_bool().unwrap_or(true),
        pex_enabled: v["pex-enabled"].as_bool().unwrap_or(true),
        lpd_enabled: v["lpd-enabled"].as_bool().unwrap_or_default(),
        utp_enabled: v["utp-enabled"].as_bool().unwrap_or(true),
        encryption: v["encryption"].as_str().unwrap_or("preferred").to_string(),
        peer_limit_global: v["peer-limit-global"].as_u64().unwrap_or(200),
        peer_limit_per_torrent: v["peer-limit-per-torrent"].as_u64().unwrap_or(50),
        alt_speed_enabled: v["alt-speed-enabled"].as_bool().unwrap_or_default(),
        alt_speed_down_kbps: v["alt-speed-down"].as_u64().unwrap_or_default(),
        alt_speed_up_kbps: v["alt-speed-up"].as_u64().unwrap_or_default(),
        speed_limit_down_enabled: v["speed-limit-down-enabled"]
            .as_bool()
            .unwrap_or_default(),
        speed_limit_down_kbps: v["speed-limit-down"].as_u64().unwrap_or_default(),
        speed_limit_up_enabled: v["speed-limit-up-enabled"]
            .as_bool()
            .unwrap_or_default(),
        speed_limit_up_kbps: v["speed-limit-up"].as_u64().unwrap_or_default(),
        download_queue_enabled: v["download-queue-enabled"].as_bool().unwrap_or(true),
        download_queue_size: v["download-queue-size"].as_u64().unwrap_or(5),
        seed_queue_enabled: v["seed-queue-enabled"].as_bool().unwrap_or_default(),
        seed_queue_size: v["seed-queue-size"].as_u64().unwrap_or(10),
        queue_stalled_enabled: v["queue-stalled-enabled"].as_bool().unwrap_or(true),
        queue_stalled_minutes: v["queue-stalled-minutes"].as_u64().unwrap_or(30),
        blocklist_enabled: v["blocklist-enabled"].as_bool().unwrap_or_default(),
        blocklist_size: v["blocklist-size"].as_u64().unwrap_or_default(),
        blocklist_url: v["blocklist-url"].as_str().unwrap_or("").to_string(),
    }
}

fn parse_transfer_stats(v: &Value) -> TransferStats {
    TransferStats {
        uploaded_bytes: v["uploadedBytes"].as_u64().unwrap_or_default(),
        downloaded_bytes: v["downloadedBytes"].as_u64().unwrap_or_default(),
        files_added: v["filesAdded"].as_u64().unwrap_or_default(),
        session_count: v["sessionCount"].as_u64().unwrap_or_default(),
        seconds_active: v["secondsActive"].as_u64().unwrap_or_default(),
    }
}

fn parse_session_stats(v: Value) -> SessionStats {
    SessionStats {
        active_torrent_count: v["activeTorrentCount"].as_u64().unwrap_or_default() as u32,
        paused_torrent_count: v["pausedTorrentCount"].as_u64().unwrap_or_default() as u32,
        torrent_count: v["torrentCount"].as_u64().unwrap_or_default() as u32,
        download_speed: v["downloadSpeed"].as_u64().unwrap_or_default(),
        upload_speed: v["uploadSpeed"].as_u64().unwrap_or_default(),
        current_stats: parse_transfer_stats(&v["current-stats"]),
        cumulative_stats: parse_transfer_stats(&v["cumulative-stats"]),
    }
}

#[derive(Clone)]
pub struct TransmissionClient {
    http: Client,
    endpoint: String,
    username: Option<String>,
    password: Option<String>,
    session_id: Arc<RwLock<Option<String>>>,
}

impl TransmissionClient {
    pub fn from_profile(profile: &ServerProfile) -> Self {
        let scheme = if profile.use_https { "https" } else { "http" };
        let path = if profile.rpc_path.starts_with('/') {
            profile.rpc_path.clone()
        } else {
            format!("/{}", profile.rpc_path)
        };
        let endpoint = format!("{}://{}:{}{}", scheme, profile.host, profile.port, path);
        // 10s 超时，避免 UI 轮询被卡死的 Transmission 拖住；支持按服务器配置代理
        let mut builder = Client::builder()
            .connect_timeout(std::time::Duration::from_secs(5))
            .timeout(std::time::Duration::from_secs(12))
            .pool_idle_timeout(std::time::Duration::from_secs(15));
        if profile.use_proxy && !profile.proxy_host.trim().is_empty() {
            let proxy_url = format!(
                "http://{}:{}",
                profile.proxy_host.trim(),
                if profile.proxy_port == 0 {
                    8080
                } else {
                    profile.proxy_port
                }
            );
            if let Ok(mut proxy) = reqwest::Proxy::all(&proxy_url) {
                if let Some(ref puser) = profile.proxy_username {
                    if !puser.is_empty() {
                        proxy = proxy.basic_auth(
                            puser,
                            profile.proxy_password.as_deref().unwrap_or(""),
                        );
                    }
                }
                builder = builder.proxy(proxy);
            }
        }
        let http = builder.build().unwrap_or_else(|_| Client::new());
        Self {
            http,
            endpoint,
            username: profile.username.clone(),
            password: profile.password.clone(),
            session_id: Arc::new(RwLock::new(None)),
        }
    }

    /// 当前 RPC endpoint
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    /// 执行 JSON-RPC 调用，自动处理 409 Conflict + X-Transmission-Session-Id 握手重试
    pub async fn call(&self, method: &str, arguments: Option<Value>) -> Result<Value, RpcError> {
        let payload = RpcRequest {
            method: method.to_string(),
            arguments,
        };

        for attempt in 0..3 {
            let mut req = self.http.post(&self.endpoint).json(&payload);
            if let Some(ref sid) = *self.session_id.read().await {
                req = req.header(SESSION_ID_HEADER, sid);
            }
            if let Some(ref user) = self.username {
                req = req.basic_auth(user, self.password.as_deref());
            }

            let resp = match req.send().await {
                Ok(r) => r,
                Err(err)
                    if attempt < 2 && (err.is_connect() || err.is_request() || err.is_body()) =>
                {
                    continue;
                }
                Err(err) => return Err(err.into()),
            };
            if resp.status() == StatusCode::CONFLICT {
                let sid = resp
                    .headers()
                    .get(SESSION_ID_HEADER)
                    .and_then(|v| v.to_str().ok())
                    .map(|s| s.to_string())
                    .ok_or(RpcError::MissingSessionId)?;
                *self.session_id.write().await = Some(sid);
                continue;
            }

            let body: RpcResponse = resp.error_for_status()?.json().await?;
            if body.result != "success" {
                return Err(RpcError::Remote(body.result));
            }
            return Ok(body.arguments);
        }

        Err(RpcError::MissingSessionId)
    }

    pub async fn session_get(&self) -> Result<Value, RpcError> {
        self.call("session-get", None).await
    }

    pub async fn session_stats(&self) -> Result<Value, RpcError> {
        self.call("session-stats", None).await
    }

    pub async fn free_space(&self, path: &str) -> Result<Value, RpcError> {
        self.call("free-space", Some(json!({ "path": path }))).await
    }

    pub async fn fetch_session_info(&self) -> Result<SessionInfo, RpcError> {
        Ok(parse_session_info(self.session_get().await?))
    }

    pub async fn fetch_session_stats(&self) -> Result<SessionStats, RpcError> {
        Ok(parse_session_stats(self.session_stats().await?))
    }

    /// 下载目录剩余空间（字节）
    pub async fn fetch_free_space(&self, path: &str) -> Result<u64, RpcError> {
        let v = self.free_space(path).await?;
        Ok(v["size-bytes"].as_u64().unwrap_or_default())
    }

    pub async fn set_alt_speed_enabled(&self, enabled: bool) -> Result<(), RpcError> {
        self.call("session-set", Some(json!({ "alt-speed-enabled": enabled })))
            .await?;
        Ok(())
    }

    pub async fn torrent_start(&self, ids: &[i64]) -> Result<(), RpcError> {
        self.call("torrent-start", Some(json!({ "ids": ids }))).await?;
        Ok(())
    }

    pub async fn torrent_stop(&self, ids: &[i64]) -> Result<(), RpcError> {
        self.call("torrent-stop", Some(json!({ "ids": ids }))).await?;
        Ok(())
    }

    pub async fn torrent_start_all(&self) -> Result<(), RpcError> {
        self.call("torrent-start", None).await?;
        Ok(())
    }

    pub async fn torrent_stop_all(&self) -> Result<(), RpcError> {
        self.call("torrent-stop", None).await?;
        Ok(())
    }

    pub async fn torrent_set_files_wanted(
        &self,
        id: i64,
        indices: &[usize],
        wanted: bool,
    ) -> Result<(), RpcError> {
        let key = if wanted {
            "files-wanted"
        } else {
            "files-unwanted"
        };
        self.call("torrent-set", Some(json!({ "ids": [id], key: indices })))
            .await?;
        Ok(())
    }

    pub async fn torrent_set_files_priority(
        &self,
        id: i64,
        indices: &[usize],
        priority: i8,
    ) -> Result<(), RpcError> {
        let key = match priority {
            p if p > 0 => "priority-high",
            p if p < 0 => "priority-low",
            _ => "priority-normal",
        };
        self.call("torrent-set", Some(json!({ "ids": [id], key: indices })))
            .await?;
        Ok(())
    }

    pub async fn torrent_add_trackers(&self, id: i64, urls: &[String]) -> Result<(), RpcError> {
        self.call(
            "torrent-set",
            Some(json!({ "ids": [id], "trackerAdd": urls })),
        )
        .await?;
        Ok(())
    }

    pub async fn torrent_remove_trackers(
        &self,
        id: i64,
        tracker_ids: &[i64],
    ) -> Result<(), RpcError> {
        self.call(
            "torrent-set",
            Some(json!({ "ids": [id], "trackerRemove": tracker_ids })),
        )
        .await?;
        Ok(())
    }

    pub async fn torrent_replace_tracker(
        &self,
        id: i64,
        tracker_id: i64,
        new_url: &str,
    ) -> Result<(), RpcError> {
        self.call(
            "torrent-set",
            Some(json!({ "ids": [id], "trackerReplace": [tracker_id, new_url] })),
        )
        .await?;
        Ok(())
    }

    pub async fn torrent_set(&self, ids: &[i64], mut args: Value) -> Result<(), RpcError> {
        if let Some(obj) = args.as_object_mut() {
            obj.insert("ids".to_string(), json!(ids));
        }
        self.call("torrent-set", Some(args)).await?;
        Ok(())
    }

    pub async fn torrent_rename_path(
        &self,
        id: i64,
        path: &str,
        new_name: &str,
    ) -> Result<(), RpcError> {
        self.call(
            "torrent-rename-path",
            Some(json!({ "ids": [id], "path": path, "name": new_name })),
        )
        .await?;
        Ok(())
    }

    pub async fn blocklist_update(&self) -> Result<u64, RpcError> {
        let v = self.call("blocklist-update", None).await?;
        Ok(v["blocklist-size"].as_u64().unwrap_or_default())
    }

    pub async fn set_global_speed_limit(
        &self,
        is_download: bool,
        limit_kbps: Option<u64>,
    ) -> Result<(), RpcError> {
        let args = match (is_download, limit_kbps) {
            (true, Some(k)) => json!({ "speed-limit-down-enabled": true, "speed-limit-down": k }),
            (true, None) => json!({ "speed-limit-down-enabled": false }),
            (false, Some(k)) => json!({ "speed-limit-up-enabled": true, "speed-limit-up": k }),
            (false, None) => json!({ "speed-limit-up-enabled": false }),
        };
        self.call("session-set", Some(args)).await?;
        Ok(())
    }

    pub async fn torrent_add_uri_opts(
        &self,
        uri: &str,
        download_dir: Option<&str>,
        paused: bool,
        peer_limit: Option<u64>,
    ) -> Result<Value, RpcError> {
        let mut args = json!({ "filename": uri, "paused": paused });
        if let Some(dir) = download_dir {
            if !dir.trim().is_empty() {
                args["download-dir"] = json!(dir.trim());
            }
        }
        if let Some(pl) = peer_limit {
            if pl > 0 {
                args["peer-limit"] = json!(pl);
            }
        }
        self.call("torrent-add", Some(args)).await
    }

    pub async fn torrent_add_metainfo_opts(
        &self,
        torrent_bytes: &[u8],
        download_dir: Option<&str>,
        paused: bool,
        peer_limit: Option<u64>,
        files_wanted: Option<&[usize]>,
        files_unwanted: Option<&[usize]>,
    ) -> Result<Value, RpcError> {
        let encoded = base64::engine::general_purpose::STANDARD.encode(torrent_bytes);
        let mut args = json!({ "metainfo": encoded, "paused": paused });
        if let Some(dir) = download_dir {
            if !dir.trim().is_empty() {
                args["download-dir"] = json!(dir.trim());
            }
        }
        if let Some(pl) = peer_limit {
            if pl > 0 {
                args["peer-limit"] = json!(pl);
            }
        }
        if let Some(w) = files_wanted {
            if !w.is_empty() {
                args["files-wanted"] = json!(w);
            }
        }
        if let Some(uw) = files_unwanted {
            if !uw.is_empty() {
                args["files-unwanted"] = json!(uw);
            }
        }
        self.call("torrent-add", Some(args)).await
    }

    /// 从 `torrent-add` 响应中提取新加入（或已存在）的种子 ID
    pub fn extract_added_torrent_id(resp: &Value) -> Option<i64> {
        resp.get("torrent-added")
            .and_then(|v| v.get("id"))
            .and_then(|v| v.as_i64())
            .or_else(|| {
                resp.get("torrent-duplicate")
                    .and_then(|v| v.get("id"))
                    .and_then(|v| v.as_i64())
            })
    }

    pub async fn fetch_torrent_detail(&self, id: i64) -> Result<TorrentDetail, RpcError> {
        let fields = json!(["id", "trackerStats", "peers", "files", "fileStats"]);
        let args = self
            .call("torrent-get", Some(json!({ "ids": [id], "fields": fields })))
            .await?;
        let Some(t) = args
            .get("torrents")
            .and_then(|v| v.as_array())
            .and_then(|a| a.first())
        else {
            return Ok(TorrentDetail {
                torrent_id: id,
                ..Default::default()
            });
        };

        let mut trackers = Vec::new();
        if let Some(arr) = t["trackerStats"].as_array() {
            for tr in arr {
                let announce = tr["announce"].as_str().unwrap_or("").to_string();
                let host = tr["host"]
                    .as_str()
                    .and_then(extract_tracker_host)
                    .or_else(|| extract_tracker_host(&announce))
                    .unwrap_or_default();
                trackers.push(TrackerEntry {
                    id: tr["id"].as_i64().unwrap_or_default(),
                    tier: tr["tier"].as_u64().unwrap_or_default() as u32,
                    announce,
                    host,
                    last_announce_result: tr["lastAnnounceResult"]
                        .as_str()
                        .unwrap_or("")
                        .to_string(),
                    last_announce_succeeded: tr["lastAnnounceSucceeded"]
                        .as_bool()
                        .unwrap_or(false),
                    seeder_count: tr["seederCount"].as_i64().unwrap_or(-1),
                    leecher_count: tr["leecherCount"].as_i64().unwrap_or(-1),
                    download_count: tr["downloadCount"].as_i64().unwrap_or(-1),
                    next_announce_time: tr["nextAnnounceTime"].as_i64().unwrap_or(0),
                });
            }
        }

        let mut peers = Vec::new();
        if let Some(arr) = t["peers"].as_array() {
            for p in arr {
                peers.push(PeerEntry {
                    address: p["address"].as_str().unwrap_or("").to_string(),
                    port: p["port"].as_u64().unwrap_or_default() as u16,
                    client_name: p["clientName"].as_str().unwrap_or("").to_string(),
                    flag_str: p["flagStr"].as_str().unwrap_or("").to_string(),
                    progress: p["progress"].as_f64().unwrap_or_default() as f32,
                    rate_to_client: p["rateToClient"].as_u64().unwrap_or_default(),
                    rate_to_peer: p["rateToPeer"].as_u64().unwrap_or_default(),
                    is_encrypted: p["isEncrypted"].as_bool().unwrap_or(false),
                    is_utp: p["isUTP"].as_bool().unwrap_or(false),
                });
            }
        }

        let mut files = Vec::new();
        let files_arr = t["files"].as_array();
        let stats_arr = t["fileStats"].as_array();
        if let Some(farr) = files_arr {
            for (index, f) in farr.iter().enumerate() {
                let st = stats_arr.and_then(|sa| sa.get(index));
                files.push(TorrentFileEntry {
                    index,
                    name: f["name"].as_str().unwrap_or("").to_string(),
                    length: f["length"].as_u64().unwrap_or_default(),
                    bytes_completed: f["bytesCompleted"].as_u64().unwrap_or_default(),
                    wanted: st.and_then(|s| s["wanted"].as_bool()).unwrap_or(true),
                    priority: st.and_then(|s| s["priority"].as_i64()).unwrap_or(0) as i8,
                });
            }
        }

        Ok(TorrentDetail {
            torrent_id: id,
            trackers,
            peers,
            files,
        })
    }

    pub async fn torrent_start_now(&self, ids: &[i64]) -> Result<(), RpcError> {
        self.call("torrent-start-now", Some(json!({ "ids": ids })))
            .await?;
        Ok(())
    }

    pub async fn torrent_verify(&self, ids: &[i64]) -> Result<(), RpcError> {
        self.call("torrent-verify", Some(json!({ "ids": ids }))).await?;
        Ok(())
    }

    pub async fn torrent_reannounce(&self, ids: &[i64]) -> Result<(), RpcError> {
        self.call("torrent-reannounce", Some(json!({ "ids": ids })))
            .await?;
        Ok(())
    }

    pub async fn queue_move_top(&self, ids: &[i64]) -> Result<(), RpcError> {
        self.call("queue-move-top", Some(json!({ "ids": ids })))
            .await?;
        Ok(())
    }

    pub async fn queue_move_up(&self, ids: &[i64]) -> Result<(), RpcError> {
        self.call("queue-move-up", Some(json!({ "ids": ids }))).await?;
        Ok(())
    }

    pub async fn queue_move_down(&self, ids: &[i64]) -> Result<(), RpcError> {
        self.call("queue-move-down", Some(json!({ "ids": ids })))
            .await?;
        Ok(())
    }

    pub async fn queue_move_bottom(&self, ids: &[i64]) -> Result<(), RpcError> {
        self.call("queue-move-bottom", Some(json!({ "ids": ids })))
            .await?;
        Ok(())
    }

    pub async fn torrent_set_location(
        &self,
        ids: &[i64],
        location: &str,
        move_data: bool,
    ) -> Result<(), RpcError> {
        self.call(
            "torrent-set-location",
            Some(json!({
                "ids": ids,
                "location": location,
                "move": move_data,
            })),
        )
        .await?;
        Ok(())
    }

    pub async fn session_set(&self, args: Value) -> Result<(), RpcError> {
        self.call("session-set", Some(args)).await?;
        Ok(())
    }

    pub async fn port_test(&self) -> Result<bool, RpcError> {
        let v = self.call("port-test", None).await?;
        Ok(v["port-is-open"].as_bool().unwrap_or_default())
    }

    pub async fn torrent_remove(&self, ids: &[i64], delete_local_data: bool) -> Result<(), RpcError> {
        self.call(
            "torrent-remove",
            Some(json!({ "ids": ids, "delete-local-data": delete_local_data })),
        )
        .await?;
        Ok(())
    }

    pub async fn torrent_add_magnet(&self, magnet: &str) -> Result<Value, RpcError> {
        self.call("torrent-add", Some(json!({ "filename": magnet }))).await
    }

    /// 添加 .torrent 文件（base64 编码后的 metainfo）
    pub async fn torrent_add_metainfo(
        &self,
        torrent_bytes: &[u8],
        download_dir: Option<&str>,
    ) -> Result<Value, RpcError> {
        let encoded = base64::engine::general_purpose::STANDARD.encode(torrent_bytes);
        let mut args = json!({ "metainfo": encoded });
        if let Some(dir) = download_dir {
            args["download-dir"] = json!(dir);
        }
        self.call("torrent-add", Some(args)).await
    }

    /// 通过 magnet / info-hash URI 添加任务
    pub async fn torrent_add_uri(
        &self,
        uri: &str,
        download_dir: Option<&str>,
    ) -> Result<Value, RpcError> {
        let mut args = json!({ "filename": uri });
        if let Some(dir) = download_dir {
            args["download-dir"] = json!(dir);
        }
        self.call("torrent-add", Some(args)).await
    }

    pub async fn fetch_torrent_summaries(&self) -> Result<Vec<TorrentSummary>, RpcError> {
        let fields = json!([
            "id", "hashString", "name", "status", "totalSize", "percentDone",
            "rateDownload", "rateUpload", "uploadRatio", "eta",
            "peersSendingToUs", "peersGettingFromUs", "downloadDir",
            "errorString", "labels", "trackerStats",
            "uploadedEver", "downloadedEver", "queuePosition", "addedDate",
            "pieceCount", "pieceSize", "haveValid", "leftUntilDone",
            "doneDate", "creator", "comment",
            "magnetLink", "bandwidthPriority",
            "downloadLimited", "downloadLimit", "uploadLimited", "uploadLimit",
            "honorsSessionLimits", "seedRatioMode", "seedRatioLimit",
            "seedIdleMode", "seedIdleLimit", "peer-limit"
        ]);
        let args = self
            .call("torrent-get", Some(json!({ "fields": fields })))
            .await?;

        let arr = args
            .get("torrents")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let mut list = Vec::with_capacity(arr.len());
        for t in arr {
            let err_str = t["errorString"].as_str().unwrap_or("").to_string();
            let status = core_model::TorrentStatus::from_transmission_code(
                t["status"].as_i64().unwrap_or(0),
                !err_str.is_empty(),
            );

            // 收集去重后的 tracker 主机名、主 announce URL，以及集群最大 seeder/leecher 数
            let mut trackers: Vec<String> = Vec::new();
            let mut primary_tracker_announce = String::new();
            let mut seeders_total: i64 = -1;
            let mut leechers_total: i64 = -1;
            if let Some(stats) = t["trackerStats"].as_array() {
                for entry in stats {
                    if primary_tracker_announce.is_empty() {
                        if let Some(ann) = entry["announce"].as_str() {
                            if !ann.is_empty() {
                                primary_tracker_announce = ann.to_string();
                            }
                        }
                    }
                    if let Some(sc) = entry["seederCount"].as_i64() {
                        if sc >= 0 {
                            seeders_total = seeders_total.max(sc);
                        }
                    }
                    if let Some(lc) = entry["leecherCount"].as_i64() {
                        if lc >= 0 {
                            leechers_total = leechers_total.max(lc);
                        }
                    }
                    let raw = entry["host"]
                        .as_str()
                        .map(|s| s.to_string())
                        .or_else(|| entry["announce"].as_str().map(|s| s.to_string()));
                    if let Some(host) = raw.and_then(|r| extract_tracker_host(&r)) {
                        if !trackers.contains(&host) {
                            trackers.push(host);
                        }
                    }
                }
            }
            let primary_tracker = trackers.first().cloned().unwrap_or_default();

            let labels = t["labels"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();

            list.push(TorrentSummary {
                id: t["id"].as_i64().unwrap_or_default(),
                hash_string: t["hashString"].as_str().unwrap_or("").to_string(),
                name: t["name"].as_str().unwrap_or("").to_string(),
                status,
                total_size: t["totalSize"].as_u64().unwrap_or_default(),
                percent_done: t["percentDone"].as_f64().unwrap_or_default() as f32,
                rate_download: t["rateDownload"].as_u64().unwrap_or_default(),
                rate_upload: t["rateUpload"].as_u64().unwrap_or_default(),
                upload_ratio: t["uploadRatio"].as_f64().unwrap_or_default() as f32,
                eta_seconds: t["eta"].as_i64().unwrap_or(-1),
                peers_sending_to_us: t["peersSendingToUs"].as_u64().unwrap_or_default() as u32,
                peers_getting_from_us: t["peersGettingFromUs"].as_u64().unwrap_or_default() as u32,
                download_dir: t["downloadDir"].as_str().unwrap_or("").to_string(),
                primary_tracker,
                primary_tracker_announce,
                error_string: err_str,
                labels,
                uploaded_ever: t["uploadedEver"].as_u64().unwrap_or_default(),
                downloaded_ever: t["downloadedEver"].as_u64().unwrap_or_default(),
                queue_position: t["queuePosition"].as_i64().unwrap_or_default(),
                added_date: t["addedDate"].as_i64().unwrap_or_default(),
                trackers,
                seeders_total,
                leechers_total,
                piece_count: t["pieceCount"].as_u64().unwrap_or_default(),
                piece_size: t["pieceSize"].as_u64().unwrap_or_default(),
                have_valid: t["haveValid"].as_u64().unwrap_or_default(),
                left_until_done: t["leftUntilDone"].as_u64().unwrap_or_default(),
                done_date: t["doneDate"].as_i64().unwrap_or_default(),
                creator: t["creator"].as_str().unwrap_or("").to_string(),
                comment: t["comment"].as_str().unwrap_or("").to_string(),
                magnet_link: t["magnetLink"].as_str().unwrap_or("").to_string(),
                bandwidth_priority: t["bandwidthPriority"].as_i64().unwrap_or(0) as i8,
                download_limited: t["downloadLimited"].as_bool().unwrap_or_default(),
                download_limit_kbps: t["downloadLimit"].as_u64().unwrap_or_default(),
                upload_limited: t["uploadLimited"].as_bool().unwrap_or_default(),
                upload_limit_kbps: t["uploadLimit"].as_u64().unwrap_or_default(),
                honors_session_limits: t["honorsSessionLimits"].as_bool().unwrap_or(true),
                seed_ratio_mode: t["seedRatioMode"].as_i64().unwrap_or(0) as i8,
                seed_ratio_limit: t["seedRatioLimit"].as_f64().unwrap_or(2.0),
                seed_idle_mode: t["seedIdleMode"].as_i64().unwrap_or(0) as i8,
                seed_idle_limit: t["seedIdleLimit"].as_u64().unwrap_or(30),
                peer_limit: t["peer-limit"].as_u64().unwrap_or(50),
            });
        }

        // 确保使用 header 避免未使用 warning
        let _ = header::CONTENT_TYPE;
        Ok(list)
    }

    /// 拉取完整快照；`free_space_bytes` 仅在下限目录非空时尝试获取
    pub async fn poll_snapshot(&self) -> Result<PollSnapshot, RpcError> {
        let session = self.fetch_session_info().await?;
        let stats = self.fetch_session_stats().await.unwrap_or_default();
        let torrents = self.fetch_torrent_summaries().await?;
        let free_space_bytes = if !session.download_dir.is_empty() {
            self.fetch_free_space(&session.download_dir).await.ok()
        } else {
            None
        };
        Ok(PollSnapshot {
            session,
            stats,
            torrents,
            free_space_bytes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::extract_tracker_host;

    #[test]
    fn extracts_hosts_from_various_formats() {
        assert_eq!(
            extract_tracker_host("http://tracker.example.com:2710/announce"),
            Some("tracker.example.com".to_string())
        );
        assert_eq!(
            extract_tracker_host("https://Tracker.Example.Org:443/announce.php"),
            Some("tracker.example.org".to_string())
        );
        assert_eq!(
            extract_tracker_host("udp://tracker.local:1337/announce"),
            Some("tracker.local".to_string())
        );
        assert_eq!(
            extract_tracker_host("wss://tracker.example.com:8080/announce"),
            Some("tracker.example.com".to_string())
        );
        assert_eq!(
            extract_tracker_host("  tracker.example.com  "),
            Some("tracker.example.com".to_string())
        );
        assert_eq!(extract_tracker_host(""), None);
        assert_eq!(extract_tracker_host("https://"), None);
        assert_eq!(extract_tracker_host("http:///announce"), None);
    }
}
