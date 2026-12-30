//! 纯 Rust IPv4 + IPv6 GeoIP 国家/地区解析、国旗路径解析与手动在线/本地热更新引擎。
//! 兼容原版 Transmission Remote GUI 的 `GeoIP.dat`（IPv4）与 `GeoIPv6.dat`（IPv6），
//! 支持 `.dat` 与 `.dat.gz` 自动解压校验并热重载内存索引，零外部 C 依赖。

use std::collections::HashMap;
use std::io::Read;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::{Path, PathBuf};
use std::sync::{OnceLock, RwLock};
use std::time::UNIX_EPOCH;

const COUNTRY_BEGIN: u32 = 16_776_960; // 0xFFFF00

pub const DEFAULT_GEOIP_V4_URL: &str = "https://mailfud.org/geoip-legacy/GeoIP.dat.gz";
pub const DEFAULT_GEOIP_V6_URL: &str = "https://mailfud.org/geoip-legacy/GeoIPv6.dat.gz";

static COUNTRY_CODES: [&str; 256] = [
    "--", "AP", "EU", "AD", "AE", "AF", "AG", "AI", "AL", "AM", "CW", "AO", "AQ", "AR", "AS", "AT",
    "AU", "AW", "AZ", "BA", "BB", "BD", "BE", "BF", "BG", "BH", "BI", "BJ", "BM", "BN", "BO", "BR",
    "BS", "BT", "BV", "BW", "BY", "BZ", "CA", "CC", "CD", "CF", "CG", "CH", "CI", "CK", "CL", "CM",
    "CN", "CO", "CR", "CU", "CV", "CX", "CY", "CZ", "DE", "DJ", "DK", "DM", "DO", "DZ", "EC", "EE",
    "EG", "EH", "ER", "ES", "ET", "FI", "FJ", "FK", "FM", "FO", "FR", "SX", "GA", "GB", "GD", "GE",
    "GF", "GH", "GI", "GL", "GM", "GN", "GP", "GQ", "GR", "GS", "GT", "GU", "GW", "GY", "HK", "HM",
    "HN", "HR", "HT", "HU", "ID", "IE", "IL", "IN", "IO", "IQ", "IR", "IS", "IT", "JM", "JO", "JP",
    "KE", "KG", "KH", "KI", "KM", "KN", "KP", "KR", "KW", "KY", "KZ", "LA", "LB", "LC", "LI", "LK",
    "LR", "LS", "LT", "LU", "LV", "LY", "MA", "MC", "MD", "MG", "MH", "MK", "ML", "MM", "MN", "MO",
    "MP", "MQ", "MR", "MS", "MT", "MU", "MV", "MW", "MX", "MY", "MZ", "NA", "NC", "NE", "NF", "NG",
    "NI", "NL", "NO", "NP", "NR", "NU", "NZ", "OM", "PA", "PE", "PF", "PG", "PH", "PK", "PL", "PM",
    "PN", "PR", "PS", "PT", "PW", "PY", "QA", "RE", "RO", "RU", "RW", "SA", "SB", "SC", "SD", "SE",
    "SG", "SH", "SI", "SJ", "SK", "SL", "SM", "SN", "SO", "SR", "ST", "SV", "SY", "SZ", "TC", "TD",
    "TF", "TG", "TH", "TJ", "TK", "TM", "TN", "TO", "TL", "TR", "TT", "TV", "TW", "TZ", "UA", "UG",
    "UM", "US", "UY", "UZ", "VA", "VC", "VE", "VG", "VI", "VN", "VU", "WF", "WS", "YE", "YT", "RS",
    "ZA", "ZM", "ME", "ZW", "A1", "A2", "O1", "AX", "GG", "IM", "JE", "BL", "MF", "BQ", "SS", "O1",
];

static COUNTRY_NAMES_EN: [&str; 256] = [
    "Unknown", "Asia/Pacific", "Europe", "Andorra", "United Arab Emirates", "Afghanistan",
    "Antigua and Barbuda", "Anguilla", "Albania", "Armenia", "Curacao", "Angola", "Antarctica",
    "Argentina", "American Samoa", "Austria", "Australia", "Aruba", "Azerbaijan",
    "Bosnia and Herzegovina", "Barbados", "Bangladesh", "Belgium", "Burkina Faso", "Bulgaria",
    "Bahrain", "Burundi", "Benin", "Bermuda", "Brunei", "Bolivia", "Brazil", "Bahamas", "Bhutan",
    "Bouvet Island", "Botswana", "Belarus", "Belize", "Canada", "Cocos Islands", "DR Congo",
    "Central African Republic", "Congo", "Switzerland", "Cote d'Ivoire", "Cook Islands", "Chile",
    "Cameroon", "China", "Colombia", "Costa Rica", "Cuba", "Cape Verde", "Christmas Island",
    "Cyprus", "Czech Republic", "Germany", "Djibouti", "Denmark", "Dominica", "Dominican Republic",
    "Algeria", "Ecuador", "Estonia", "Egypt", "Western Sahara", "Eritrea", "Spain", "Ethiopia",
    "Finland", "Fiji", "Falkland Islands", "Micronesia", "Faroe Islands", "France", "Sint Maarten",
    "Gabon", "United Kingdom", "Grenada", "Georgia", "French Guiana", "Ghana", "Gibraltar",
    "Greenland", "Gambia", "Guinea", "Guadeloupe", "Equatorial Guinea", "Greece", "South Georgia",
    "Guatemala", "Guam", "Guinea-Bissau", "Guyana", "Hong Kong", "Heard Island", "Honduras",
    "Croatia", "Haiti", "Hungary", "Indonesia", "Ireland", "Israel", "India",
    "British Indian Ocean Territory", "Iraq", "Iran", "Iceland", "Italy", "Jamaica", "Jordan",
    "Japan", "Kenya", "Kyrgyzstan", "Cambodia", "Kiribati", "Comoros", "Saint Kitts and Nevis",
    "North Korea", "South Korea", "Kuwait", "Cayman Islands", "Kazakhstan", "Laos", "Lebanon",
    "Saint Lucia", "Liechtenstein", "Sri Lanka", "Liberia", "Lesotho", "Lithuania", "Luxembourg",
    "Latvia", "Libya", "Morocco", "Monaco", "Moldova", "Madagascar", "Marshall Islands",
    "North Macedonia", "Mali", "Myanmar", "Mongolia", "Macau", "Northern Mariana Islands",
    "Martinique", "Mauritania", "Montserrat", "Malta", "Mauritius", "Maldives", "Malawi", "Mexico",
    "Malaysia", "Mozambique", "Namibia", "New Caledonia", "Niger", "Norfolk Island", "Nigeria",
    "Nicaragua", "Netherlands", "Norway", "Nepal", "Nauru", "Niue", "New Zealand", "Oman", "Panama",
    "Peru", "French Polynesia", "Papua New Guinea", "Philippines", "Pakistan", "Poland",
    "Saint Pierre and Miquelon", "Pitcairn Islands", "Puerto Rico", "Palestine", "Portugal",
    "Palau", "Paraguay", "Qatar", "Reunion", "Romania", "Russia", "Rwanda", "Saudi Arabia",
    "Solomon Islands", "Seychelles", "Sudan", "Sweden", "Singapore", "Saint Helena", "Slovenia",
    "Svalbard", "Slovakia", "Sierra Leone", "San Marino", "Senegal", "Somalia", "Suriname",
    "Sao Tome and Principe", "El Salvador", "Syria", "Eswatini", "Turks and Caicos", "Chad",
    "French Southern Territories", "Togo", "Thailand", "Tajikistan", "Tokelau", "Turkmenistan",
    "Tunisia", "Tonga", "Timor-Leste", "Turkey", "Trinidad and Tobago", "Tuvalu", "Taiwan",
    "Tanzania", "Ukraine", "Uganda", "US Minor Outlying Islands", "United States", "Uruguay",
    "Uzbekistan", "Vatican City", "Saint Vincent", "Venezuela", "British Virgin Islands",
    "US Virgin Islands", "Vietnam", "Vanuatu", "Wallis and Futuna", "Samoa", "Yemen", "Mayotte",
    "Serbia", "South Africa", "Zambia", "Montenegro", "Zimbabwe", "Anonymous Proxy",
    "Satellite Provider", "Other", "Aland Islands", "Guernsey", "Isle of Man", "Jersey",
    "Saint Barthelemy", "Saint Martin", "Bonaire", "South Sudan", "Other",
];

fn country_name_zh(code: &str, fallback_en: &'static str) -> &'static str {
    match code {
        "LAN" => "局域网",
        "CN" => "中国",
        "HK" => "中国香港",
        "TW" => "中国台湾",
        "MO" => "中国澳门",
        "JP" => "日本",
        "KR" => "韩国",
        "SG" => "新加坡",
        "MY" => "马来西亚",
        "TH" => "泰国",
        "VN" => "越南",
        "PH" => "菲律宾",
        "ID" => "印度尼西亚",
        "IN" => "印度",
        "US" => "美国",
        "CA" => "加拿大",
        "MX" => "墨西哥",
        "BR" => "巴西",
        "AR" => "阿根廷",
        "GB" => "英国",
        "DE" => "德国",
        "FR" => "法国",
        "NL" => "荷兰",
        "IT" => "意大利",
        "ES" => "西班牙",
        "PT" => "葡萄牙",
        "CH" => "瑞士",
        "SE" => "瑞典",
        "NO" => "挪威",
        "FI" => "芬兰",
        "DK" => "丹麦",
        "PL" => "波兰",
        "CZ" => "捷克",
        "AT" => "奥地利",
        "BE" => "比利时",
        "IE" => "爱尔兰",
        "RU" => "俄罗斯",
        "UA" => "乌克兰",
        "TR" => "土耳其",
        "AU" => "澳大利亚",
        "NZ" => "新西兰",
        "ZA" => "南非",
        "AE" => "阿联酋",
        "IL" => "以色列",
        "RO" => "罗马尼亚",
        "HU" => "匈牙利",
        "GR" => "希腊",
        "BG" => "保加利亚",
        "LU" => "卢森堡",
        "IS" => "冰岛",
        "KP" => "朝鲜",
        "KZ" => "哈萨克斯坦",
        "AP" => "亚太地区",
        "EU" => "欧洲",
        _ => fallback_en,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GeoIpMatch {
    pub code: &'static str,
    pub name_en: &'static str,
    pub name_zh: &'static str,
}

#[derive(Debug, Clone, Default)]
pub struct GeoIpFileInfo {
    pub path: Option<PathBuf>,
    pub size_bytes: u64,
    pub modified_ts: i64,
}

#[derive(Debug, Clone, Default)]
pub struct GeoIpDbStatus {
    pub v4: GeoIpFileInfo,
    pub v6: GeoIpFileInfo,
    pub flags_dir: Option<PathBuf>,
}

struct GeoIpTable {
    data: Vec<u8>,
    info: GeoIpFileInfo,
}

impl GeoIpTable {
    fn from_path(path: PathBuf) -> Option<Self> {
        let data = std::fs::read(&path).ok()?;
        if data.len() < 1024 {
            return None;
        }
        let meta = std::fs::metadata(&path).ok();
        let size_bytes = data.len() as u64;
        let modified_ts = meta
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        Some(Self {
            data,
            info: GeoIpFileInfo {
                path: Some(path),
                size_bytes,
                modified_ts,
            },
        })
    }

    fn lookup_bits(&self, bits: u128, bit_count: u32) -> Option<GeoIpMatch> {
        let mut offset: u32 = 0;
        for depth in (0..bit_count).rev() {
            let base = (offset as usize).checked_mul(6)?;
            if base + 6 > self.data.len() {
                return None;
            }
            let bit = ((bits >> depth) & 1) as usize;
            let idx = if bit == 0 { base } else { base + 3 };
            let next = (self.data[idx] as u32)
                | ((self.data[idx + 1] as u32) << 8)
                | ((self.data[idx + 2] as u32) << 16);
            if next >= COUNTRY_BEGIN {
                let country_id = (next - COUNTRY_BEGIN) as usize;
                let code = COUNTRY_CODES.get(country_id).copied().unwrap_or("--");
                if code == "--" {
                    return None;
                }
                let name_en = COUNTRY_NAMES_EN
                    .get(country_id)
                    .copied()
                    .unwrap_or(code);
                let name_zh = country_name_zh(code, name_en);
                return Some(GeoIpMatch {
                    code,
                    name_en,
                    name_zh,
                });
            }
            offset = next;
        }
        None
    }

    fn lookup_v4(&self, ip: Ipv4Addr) -> Option<GeoIpMatch> {
        self.lookup_bits(u32::from(ip) as u128, 32)
    }

    fn lookup_v6(&self, ip: Ipv6Addr) -> Option<GeoIpMatch> {
        self.lookup_bits(u128::from(ip), 128)
    }
}

struct GeoIpBundle {
    v4: Option<GeoIpTable>,
    v6: Option<GeoIpTable>,
    flags_dir: Option<PathBuf>,
    /// 启动/重载时一次性扫描好的国旗路径索引，渲染 Peers 时零磁盘 I/O
    flag_paths: HashMap<String, PathBuf>,
}

/// 用户可写 GeoIP 存储目录（便携模式：保存在程序所在目录的 `geoip/`，手动更新或导入的 `.dat` 优先于内置资源；
/// macOS `.app` 包内则回退到 `~/Library/Application Support/transgui-rs/geoip`，保证 `/Applications` 安装时仍可更新）
pub fn user_geoip_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if cfg!(target_os = "macos") && dir.to_string_lossy().contains(".app/Contents/MacOS") {
                if let Some(home) = std::env::var_os("HOME") {
                    return PathBuf::from(home)
                        .join("Library")
                        .join("Application Support")
                        .join("transgui-rs")
                        .join("geoip");
                }
            }
            return dir.join("geoip");
        }
    }
    PathBuf::from("geoip")
}

fn candidate_geoip_paths(filename: &str) -> Vec<PathBuf> {
    let mut list = vec![user_geoip_dir().join(filename)];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            list.push(dir.join("geoip").join(filename));
            list.push(dir.join("assets").join("geoip").join(filename));
            list.push(dir.join(filename));
            // 兼容 macOS .app 包：Resources/assets/geoip
            if let Some(contents) = dir.parent() {
                list.push(contents.join("Resources").join("assets").join("geoip").join(filename));
            }
            // 兼容 target\debug\transgui-rs.exe 从任意目录启动（如双击 .torrent）
            if let Some(ws) = dir.parent().and_then(|p| p.parent()) {
                list.push(ws.join("assets").join("geoip").join(filename));
            }
        }
    }
    list.push(PathBuf::from("assets").join("geoip").join(filename));
    list.push(PathBuf::from("assets").join(filename));
    list.push(PathBuf::from(r"C:\Program Files\transgui").join(filename));
    list
}

fn detect_flags_dir() -> Option<PathBuf> {
    let mut list = vec![user_geoip_dir().join("flags")];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            list.push(dir.join("assets").join("flags"));
            list.push(dir.join("flags"));
            // 兼容 macOS .app 包：Resources/assets/flags
            if let Some(contents) = dir.parent() {
                list.push(contents.join("Resources").join("assets").join("flags"));
            }
            if let Some(ws) = dir.parent().and_then(|p| p.parent()) {
                list.push(ws.join("assets").join("flags"));
            }
        }
    }
    list.push(PathBuf::from("assets").join("flags"));
    list.push(PathBuf::from(r"C:\Program Files\transgui\flags"));
    list.into_iter().find(|p| p.is_dir())
}

impl GeoIpBundle {
    fn load() -> Self {
        let v4 = candidate_geoip_paths("GeoIP.dat")
            .into_iter()
            .find_map(GeoIpTable::from_path);
        let v6 = candidate_geoip_paths("GeoIPv6.dat")
            .into_iter()
            .find_map(GeoIpTable::from_path);
        let flags_dir = detect_flags_dir();
        let mut flag_paths = HashMap::new();
        if let Some(ref dir) = flags_dir {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.extension()
                        .and_then(|e| e.to_str())
                        .is_some_and(|e| e.eq_ignore_ascii_case("png"))
                    {
                        if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                            flag_paths.insert(stem.to_ascii_lowercase(), p);
                        }
                    }
                }
            }
        }
        Self {
            v4,
            v6,
            flags_dir,
            flag_paths,
        }
    }

    fn lookup_ip(&self, ip: IpAddr) -> Option<GeoIpMatch> {
        match ip {
            IpAddr::V4(v4) => {
                if v4.is_private() || v4.is_loopback() || v4.is_link_local() {
                    return Some(GeoIpMatch {
                        code: "LAN",
                        name_en: "Local Network",
                        name_zh: "局域网",
                    });
                }
                self.v4.as_ref().and_then(|db| db.lookup_v4(v4))
            }
            IpAddr::V6(v6) => {
                if let Some(mapped) = v6.to_ipv4_mapped() {
                    return self.lookup_ip(IpAddr::V4(mapped));
                }
                let seg0 = v6.segments()[0];
                let is_local_v6 = v6.is_loopback()
                    || (seg0 & 0xfe00) == 0xfc00 // fc00::/7 ULA
                    || (seg0 & 0xffc0) == 0xfe80; // fe80::/10 link-local
                if is_local_v6 {
                    return Some(GeoIpMatch {
                        code: "LAN",
                        name_en: "Local Network",
                        name_zh: "局域网",
                    });
                }
                self.v6.as_ref().and_then(|db| db.lookup_v6(v6))
            }
        }
    }
}

static GLOBAL_GEOIP: OnceLock<RwLock<GeoIpBundle>> = OnceLock::new();

fn store() -> &'static RwLock<GeoIpBundle> {
    GLOBAL_GEOIP.get_or_init(|| RwLock::new(GeoIpBundle::load()))
}

/// 热重载内存中的 IPv4 + IPv6 GeoIP 数据库与国旗目录
pub fn reload_geoip_db() -> GeoIpDbStatus {
    let fresh = GeoIpBundle::load();
    let status = GeoIpDbStatus {
        v4: fresh.v4.as_ref().map(|t| t.info.clone()).unwrap_or_default(),
        v6: fresh.v6.as_ref().map(|t| t.info.clone()).unwrap_or_default(),
        flags_dir: fresh.flags_dir.clone(),
    };
    if let Ok(mut guard) = store().write() {
        *guard = fresh;
    }
    status
}

/// 获取当前已加载的 GeoIP 数据库状态
pub fn geoip_status() -> GeoIpDbStatus {
    match store().read() {
        Ok(guard) => GeoIpDbStatus {
            v4: guard.v4.as_ref().map(|t| t.info.clone()).unwrap_or_default(),
            v6: guard.v6.as_ref().map(|t| t.info.clone()).unwrap_or_default(),
            flags_dir: guard.flags_dir.clone(),
        },
        Err(_) => GeoIpDbStatus::default(),
    }
}

/// 解析 IPv4 或 IPv6 地址（兼容带方括号 `[240e:...]` 形式），返回国家代码与中英文名称
pub fn lookup_geoip_for_str(address: &str) -> Option<GeoIpMatch> {
    let cleaned = address.trim().trim_start_matches('[').trim_end_matches(']');
    let ip: IpAddr = cleaned.parse().ok()?;
    store().read().ok()?.lookup_ip(ip)
}

/// 兼容旧调用：仅返回 2 位国家码
pub fn lookup_country_for_str(address: &str) -> Option<&'static str> {
    lookup_geoip_for_str(address).map(|m| m.code)
}

/// 根据 2 位国家码查找对应 PNG 国旗文件路径（纯内存 O(1) 查表，零磁盘 syscall）
pub fn find_flag_path(code: &str) -> Option<PathBuf> {
    if code.len() != 2 {
        return None;
    }
    let key = code.to_ascii_lowercase();
    store().read().ok()?.flag_paths.get(&key).cloned()
}

fn maybe_gunzip(raw: &[u8]) -> Result<Vec<u8>, String> {
    if raw.len() >= 2 && raw[0] == 0x1F && raw[1] == 0x8B {
        let mut decoder = flate2::read::GzDecoder::new(raw);
        let mut out = Vec::new();
        decoder
            .read_to_end(&mut out)
            .map_err(|e| format!("Failed to decompress .gz GeoIP file: {}", e))?;
        Ok(out)
    } else {
        Ok(raw.to_vec())
    }
}

fn validate_geoip_bytes(bytes: &[u8], is_v6: bool) -> Result<(), String> {
    if bytes.len() < 64 * 1024 {
        return Err(format!(
            "GeoIP file too small ({} bytes), invalid database",
            bytes.len()
        ));
    }
    let probe = GeoIpTable {
        data: bytes.to_vec(),
        info: GeoIpFileInfo::default(),
    };
    let ok = if is_v6 {
        probe
            .lookup_v6("2001:4860:4860::8888".parse().unwrap())
            .is_some()
            || probe
                .lookup_v6("2400:3200::1".parse().unwrap())
                .is_some()
    } else {
        probe.lookup_v4(Ipv4Addr::new(8, 8, 8, 8)).is_some()
            || probe.lookup_v4(Ipv4Addr::new(1, 1, 1, 1)).is_some()
    };
    if !ok {
        return Err("File failed GeoIP radix-tree validation".to_string());
    }
    Ok(())
}

/// 从本地路径导入 `.dat` 或 `.dat.gz` GeoIP 数据库并热重载
pub fn import_local_geoip_file(src: &Path, is_v6: bool) -> Result<GeoIpDbStatus, String> {
    let raw = std::fs::read(src).map_err(|e| format!("Read failed: {}", e))?;
    let bytes = maybe_gunzip(&raw)?;
    validate_geoip_bytes(&bytes, is_v6)?;
    let dst_dir = user_geoip_dir();
    std::fs::create_dir_all(&dst_dir).map_err(|e| format!("Create dir failed: {}", e))?;
    let filename = if is_v6 { "GeoIPv6.dat" } else { "GeoIP.dat" };
    std::fs::write(dst_dir.join(filename), &bytes).map_err(|e| format!("Write failed: {}", e))?;
    Ok(reload_geoip_db())
}

/// 在线下载并更新 IPv4 / IPv6 GeoIP 数据库（支持 `.dat` 和 `.dat.gz`），校验后原子写入并热重载
pub async fn download_and_install_geoip(
    v4_url: &str,
    v6_url: &str,
) -> Result<(GeoIpDbStatus, String), String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .user_agent("TransGUI-RS/0.1")
        .build()
        .map_err(|e| format!("HTTP client error: {}", e))?;

    let dst_dir = user_geoip_dir();
    std::fs::create_dir_all(&dst_dir).map_err(|e| format!("Create dir failed: {}", e))?;

    let mut updated_parts = Vec::new();
    let mut errors = Vec::new();

    for (url, is_v6, name) in [
        (v4_url.trim(), false, "GeoIP.dat"),
        (v6_url.trim(), true, "GeoIPv6.dat"),
    ] {
        if url.is_empty() {
            continue;
        }
        match client.get(url).send().await {
            Ok(resp) => match resp.error_for_status() {
                Ok(ok_resp) => match ok_resp.bytes().await {
                    Ok(raw) => match maybe_gunzip(&raw)
                        .and_then(|b| validate_geoip_bytes(&b, is_v6).map(|_| b))
                    {
                        Ok(bytes) => {
                            let tmp_path = dst_dir.join(format!("{}.tmp", name));
                            let final_path = dst_dir.join(name);
                            if let Err(e) = std::fs::write(&tmp_path, &bytes)
                                .and_then(|_| std::fs::rename(&tmp_path, &final_path))
                            {
                                errors.push(format!("{}: {}", name, e));
                            } else {
                                updated_parts.push(format!(
                                    "{} ({:.1} MB)",
                                    name,
                                    bytes.len() as f64 / (1024.0 * 1024.0)
                                ));
                            }
                        }
                        Err(e) => errors.push(format!("{}: {}", name, e)),
                    },
                    Err(e) => errors.push(format!("{}: {}", name, e)),
                },
                Err(e) => errors.push(format!("{}: {}", name, e)),
            },
            Err(e) => errors.push(format!("{}: {}", name, e)),
        }
    }

    let status = reload_geoip_db();
    if updated_parts.is_empty() {
        Err(if errors.is_empty() {
            "No GeoIP URL configured".to_string()
        } else {
            errors.join("; ")
        })
    } else if errors.is_empty() {
        Ok((status, format!("Updated: {}", updated_parts.join(", "))))
    } else {
        Ok((
            status,
            format!(
                "Updated: {} (warnings: {})",
                updated_parts.join(", "),
                errors.join("; ")
            ),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_ipv4_and_ipv6_from_workspace_databases() {
        // 确保从工作区根目录或 crate 目录运行时能找到拷贝好的 GeoIP.dat & GeoIPv6.dat
        let ws_v4 = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/geoip/GeoIP.dat");
        let ws_v6 = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/geoip/GeoIPv6.dat");
        if ws_v4.is_file() {
            let db4 = GeoIpTable::from_path(ws_v4).expect("load GeoIP.dat");
            let cn = db4.lookup_v4(Ipv4Addr::new(27, 38, 113, 63)).expect("CN v4");
            assert_eq!(cn.code, "CN");
            assert_eq!(cn.name_en, "China");
            assert_eq!(cn.name_zh, "中国");
        }
        if ws_v6.is_file() {
            let db6 = GeoIpTable::from_path(ws_v6).expect("load GeoIPv6.dat");
            let cn6 = db6
                .lookup_v6("240e:b81:877:b400::1".parse().unwrap())
                .expect("CN v6");
            assert_eq!(cn6.code, "CN");
            assert_eq!(cn6.name_en, "China");
            let tw6 = db6
                .lookup_v6("2001:b011:380a::1".parse().unwrap())
                .expect("TW v6");
            assert_eq!(tw6.code, "TW");
            assert_eq!(tw6.name_en, "Taiwan");
        }
    }
}
