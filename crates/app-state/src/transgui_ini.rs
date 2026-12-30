//! 只读导入原版 Transmission Remote GUI (`transgui.ini`) 的多服务器配置、路径映射、限速档位与目录历史。
//! 绝不修改原版 `transgui.ini` 文件，绝不在日志中回显明文密码。

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use core_model::ServerProfile;

/// 探测本机常见的原版 `transgui.ini` 位置（按优先顺序，仅做只读探测）
pub fn detect_default_ini_paths() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let p = PathBuf::from(local)
            .join("Transmission Remote GUI")
            .join("transgui.ini");
        if p.is_file() {
            candidates.push(p);
        }
    }
    if let Ok(roaming) = std::env::var("APPDATA") {
        let p = PathBuf::from(roaming)
            .join("Transmission Remote GUI")
            .join("transgui.ini");
        if p.is_file() && !candidates.contains(&p) {
            candidates.push(p);
        }
    }
    let install_ini = PathBuf::from(r"C:\Program Files\transgui\transgui.ini");
    if install_ini.is_file() && !candidates.contains(&install_ini) {
        candidates.push(install_ini);
    }
    candidates
}

fn parse_ini_sections(content: &str) -> HashMap<String, HashMap<String, String>> {
    let mut sections: HashMap<String, HashMap<String, String>> = HashMap::new();
    let mut current_section = String::new();
    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            current_section = line[1..line.len() - 1].trim().to_string();
            sections.entry(current_section.clone()).or_default();
        } else if let Some(eq) = line.find('=') {
            let key = line[..eq].trim().to_string();
            let val = line[eq + 1..].trim().to_string();
            sections
                .entry(current_section.clone())
                .or_default()
                .insert(key, val);
        }
    }
    sections
}

fn parse_bool(val: Option<&String>) -> bool {
    val.map(|v| {
        let l = v.trim().to_ascii_lowercase();
        l == "1" || l == "true" || l == "yes"
    })
    .unwrap_or(false)
}

fn parse_speeds(val: Option<&String>, fallback: Vec<u64>) -> Vec<u64> {
    let Some(raw) = val else {
        return fallback;
    };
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

fn parse_path_map(val: Option<&String>) -> Vec<(String, String)> {
    let Some(raw) = val else {
        return Vec::new();
    };
    raw.replace("\\n", "\n")
        .split(['\n', '~', '|'])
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

fn slugify_id(name: &str) -> String {
    let mut slug: String = name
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
    let slug = slug.trim_matches('-').to_string();
    if slug.is_empty() {
        "server".to_string()
    } else {
        slug
    }
}

fn decode_transgui_password(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    // 原版 transgui 对保存的密码可能明文或经简单编码，若含不可打印字节则保留原文
    Some(trimmed.to_string())
}

fn build_profile_from_section(
    name: &str,
    sec: &HashMap<String, String>,
    add_sec: Option<&HashMap<String, String>>,
) -> Option<ServerProfile> {
    let host = sec.get("Host").map(|s| s.trim()).unwrap_or("");
    if host.is_empty() {
        return None;
    }
    let defaults = ServerProfile::default();
    let port = sec
        .get("Port")
        .and_then(|s| s.trim().parse::<u16>().ok())
        .unwrap_or(9091);
    let rpc_path = sec
        .get("RPCPath")
        .or_else(|| sec.get("RpcPath"))
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| {
            if s.starts_with('/') {
                s.to_string()
            } else {
                format!("/{}", s)
            }
        })
        .unwrap_or_else(|| "/transmission/rpc".to_string());

    let username = sec
        .get("UserName")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let password = sec
        .get("Password")
        .and_then(|s| decode_transgui_password(s));

    let mut folder_history = Vec::new();
    if let Some(add) = add_sec {
        if let Some(last) = add.get("LastDownloadDir").map(|s| s.trim()).filter(|s| !s.is_empty()) {
            folder_history.push(last.to_string());
        }
        let count = add
            .get("FolderCount")
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(16)
            .min(50);
        for i in 0..count {
            if let Some(dir) = add.get(&format!("Folder{}", i)).map(|s| s.trim()) {
                if !dir.is_empty() && !folder_history.iter().any(|d| d == dir) {
                    folder_history.push(dir.to_string());
                }
            }
        }
    }

    Some(ServerProfile {
        id: slugify_id(name),
        name: name.to_string(),
        host: host.to_string(),
        port,
        use_https: parse_bool(sec.get("UseSSL")),
        rpc_path,
        username,
        password,
        use_proxy: parse_bool(sec.get("UseProxy")),
        proxy_host: sec.get("ProxyHost").cloned().unwrap_or_default(),
        proxy_port: sec
            .get("ProxyPort")
            .and_then(|s| s.trim().parse::<u16>().ok())
            .unwrap_or(8080),
        proxy_username: sec
            .get("ProxyUser")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        proxy_password: sec
            .get("ProxyPass")
            .and_then(|s| decode_transgui_password(s)),
        path_mappings: parse_path_map(sec.get("PathMap")),
        folder_history,
        down_speed_presets_kbps: parse_speeds(
            sec.get("DownSpeeds"),
            defaults.down_speed_presets_kbps,
        ),
        up_speed_presets_kbps: parse_speeds(sec.get("UpSpeeds"), defaults.up_speed_presets_kbps),
    })
}

/// 从指定 `transgui.ini` 文件解析所有已配置的连接
pub fn import_from_ini(path: &Path) -> Result<Vec<ServerProfile>, String> {
    let raw = std::fs::read(path).map_err(|e| format!("Failed to read {}: {}", path.display(), e))?;
    let content = String::from_utf8_lossy(&raw);
    let sections = parse_ini_sections(&content);

    let mut host_names: Vec<String> = Vec::new();
    if let Some(hosts_sec) = sections.get("Hosts") {
        let count = hosts_sec
            .get("Count")
            .and_then(|s| s.trim().parse::<usize>().ok())
            .unwrap_or(0);
        for i in 1..=count.max(20) {
            if let Some(name) = hosts_sec.get(&format!("Host{}", i)) {
                let trimmed = name.trim();
                if !trimmed.is_empty() && !host_names.iter().any(|h| h == trimmed) {
                    host_names.push(trimmed.to_string());
                }
            }
        }
    }

    // 兜底：扫描所有 `[Connection.<Name>]` 节
    for sec_name in sections.keys() {
        if let Some(rest) = sec_name.strip_prefix("Connection.") {
            let trimmed = rest.trim();
            if !trimmed.is_empty() && !host_names.iter().any(|h| h == trimmed) {
                host_names.push(trimmed.to_string());
            }
        }
    }

    let mut profiles = Vec::new();
    for name in host_names {
        let sec_key = format!("Connection.{}", name);
        if let Some(sec) = sections.get(&sec_key) {
            let add_key = format!("AddTorrent.{}", name);
            if let Some(profile) = build_profile_from_section(&name, sec, sections.get(&add_key)) {
                profiles.push(profile);
            }
        }
    }

    // 兼容默认单节 `[Connection]`
    if let Some(default_sec) = sections.get("Connection") {
        if let Some(profile) = build_profile_from_section("Default", default_sec, None) {
            let dup = profiles.iter().any(|p| {
                p.host.eq_ignore_ascii_case(&profile.host)
                    && p.port == profile.port
                    && p.rpc_path == profile.rpc_path
            });
            if !dup {
                profiles.push(profile);
            }
        }
    }

    Ok(profiles)
}
