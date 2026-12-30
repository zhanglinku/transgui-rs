//! 轻量零依赖纯 Rust Bencode `.torrent` 元数据解析器，用于在“添加种子”弹窗中预览
//! 种子名称（另存为默认值）、总大小、文件清单与通配符筛选。

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalTorrentFile {
    pub index: usize,
    pub path: String,
    pub length: u64,
    pub wanted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalTorrentPreview {
    pub path: PathBuf,
    pub display_name: String,
    pub total_size: u64,
    pub file_count: usize,
    pub files: Vec<LocalTorrentFile>,
}

impl LocalTorrentPreview {
    pub fn selected_size(&self) -> u64 {
        if self.files.is_empty() {
            return self.total_size;
        }
        self.files
            .iter()
            .filter(|f| f.wanted)
            .map(|f| f.length)
            .sum()
    }

    pub fn selected_count(&self) -> usize {
        if self.files.is_empty() {
            return self.file_count;
        }
        self.files.iter().filter(|f| f.wanted).count()
    }
}

/// 简单通配符匹配（支持 `*`、`?`，多模板用分号 `;`、逗号 `,` 或空格分隔，大小写不敏感）
pub fn matches_template(filename: &str, template: &str) -> bool {
    let patterns: Vec<&str> = template
        .split([';', ',', ' '])
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if patterns.is_empty() {
        return true;
    }
    let text = filename.to_lowercase();
    let leaf = text.rsplit(['/', '\\']).next().unwrap_or(&text);
    patterns.into_iter().any(|pat| {
        let p = pat.to_lowercase();
        wildcard_match(p.as_bytes(), text.as_bytes())
            || wildcard_match(p.as_bytes(), leaf.as_bytes())
    })
}

fn wildcard_match(pat: &[u8], text: &[u8]) -> bool {
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star_idx, mut match_idx) = (None, 0usize);
    while ti < text.len() {
        if pi < pat.len() && (pat[pi] == b'?' || pat[pi] == text[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < pat.len() && pat[pi] == b'*' {
            star_idx = Some(pi);
            match_idx = ti;
            pi += 1;
        } else if let Some(si) = star_idx {
            pi = si + 1;
            match_idx += 1;
            ti = match_idx;
        } else {
            return false;
        }
    }
    while pi < pat.len() && pat[pi] == b'*' {
        pi += 1;
    }
    pi == pat.len()
}

#[derive(Debug)]
enum BVal<'a> {
    Int(i64),
    Bytes(&'a [u8]),
    List(Vec<BVal<'a>>),
    Dict(Vec<(&'a [u8], BVal<'a>)>),
}

impl<'a> BVal<'a> {
    fn dict_get(&self, key: &[u8]) -> Option<&BVal<'a>> {
        match self {
            BVal::Dict(entries) => entries.iter().find(|(k, _)| *k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn as_str_lossy(&self) -> Option<String> {
        match self {
            BVal::Bytes(b) => Some(String::from_utf8_lossy(b).into_owned()),
            _ => None,
        }
    }

    fn as_u64(&self) -> Option<u64> {
        match self {
            BVal::Int(n) if *n >= 0 => Some(*n as u64),
            _ => None,
        }
    }
}

fn parse_bencode<'a>(data: &'a [u8], pos: &mut usize, depth: usize) -> Option<BVal<'a>> {
    if depth > 64 || *pos >= data.len() {
        return None;
    }
    match data[*pos] {
        b'i' => {
            *pos += 1;
            let start = *pos;
            while *pos < data.len() && data[*pos] != b'e' {
                *pos += 1;
            }
            if *pos >= data.len() {
                return None;
            }
            let num_str = std::str::from_utf8(&data[start..*pos]).ok()?;
            let val = num_str.parse::<i64>().ok()?;
            *pos += 1;
            Some(BVal::Int(val))
        }
        b'l' => {
            *pos += 1;
            let mut items = Vec::new();
            while *pos < data.len() && data[*pos] != b'e' {
                items.push(parse_bencode(data, pos, depth + 1)?);
            }
            if *pos >= data.len() {
                return None;
            }
            *pos += 1;
            Some(BVal::List(items))
        }
        b'd' => {
            *pos += 1;
            let mut entries = Vec::new();
            while *pos < data.len() && data[*pos] != b'e' {
                let key = match parse_bencode(data, pos, depth + 1)? {
                    BVal::Bytes(b) => b,
                    _ => return None,
                };
                let val = if key == b"pieces" {
                    skip_bencode_bytes(data, pos)?;
                    BVal::Bytes(&[])
                } else {
                    parse_bencode(data, pos, depth + 1)?
                };
                entries.push((key, val));
            }
            if *pos >= data.len() {
                return None;
            }
            *pos += 1;
            Some(BVal::Dict(entries))
        }
        b'0'..=b'9' => {
            let start = *pos;
            while *pos < data.len() && data[*pos] != b':' {
                *pos += 1;
            }
            if *pos >= data.len() {
                return None;
            }
            let len_str = std::str::from_utf8(&data[start..*pos]).ok()?;
            let len = len_str.parse::<usize>().ok()?;
            *pos += 1;
            let end = pos.checked_add(len)?;
            if end > data.len() {
                return None;
            }
            let slice = &data[*pos..end];
            *pos = end;
            Some(BVal::Bytes(slice))
        }
        _ => None,
    }
}

fn skip_bencode_bytes(data: &[u8], pos: &mut usize) -> Option<()> {
    let start = *pos;
    while *pos < data.len() && data[*pos] != b':' {
        *pos += 1;
    }
    if *pos >= data.len() {
        return None;
    }
    let len_str = std::str::from_utf8(&data[start..*pos]).ok()?;
    let len = len_str.parse::<usize>().ok()?;
    *pos += 1;
    let end = pos.checked_add(len)?;
    if end > data.len() {
        return None;
    }
    *pos = end;
    Some(())
}

/// 从内存字节解析 `.torrent` 预览元数据与文件列表
pub fn parse_torrent_bytes(path: &Path, bytes: &[u8]) -> LocalTorrentPreview {
    let fallback_name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());

    let mut pos = 0usize;
    if let Some(root) = parse_bencode(bytes, &mut pos, 0) {
        if let Some(info) = root.dict_get(b"info") {
            let display_name = info
                .dict_get(b"name.utf-8")
                .and_then(|v| v.as_str_lossy())
                .or_else(|| info.dict_get(b"name").and_then(|v| v.as_str_lossy()))
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| fallback_name.clone());

            if let Some(BVal::List(raw_files)) = info.dict_get(b"files") {
                let mut files = Vec::with_capacity(raw_files.len());
                let mut total_size = 0u64;
                for (index, f) in raw_files.iter().enumerate() {
                    let length = f
                        .dict_get(b"length")
                        .and_then(|l| l.as_u64())
                        .unwrap_or(0);
                    total_size = total_size.saturating_add(length);
                    let path_parts = f
                        .dict_get(b"path.utf-8")
                        .or_else(|| f.dict_get(b"path"))
                        .and_then(|v| match v {
                            BVal::List(parts) => Some(
                                parts
                                    .iter()
                                    .filter_map(|p| p.as_str_lossy())
                                    .collect::<Vec<_>>()
                                    .join("/"),
                            ),
                            _ => None,
                        })
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| format!("file_{}", index + 1));
                    files.push(LocalTorrentFile {
                        index,
                        path: path_parts,
                        length,
                        wanted: true,
                    });
                }
                let file_count = files.len();
                return LocalTorrentPreview {
                    path: path.to_path_buf(),
                    display_name,
                    total_size,
                    file_count,
                    files,
                };
            }
            if let Some(length) = info.dict_get(b"length").and_then(|l| l.as_u64()) {
                return LocalTorrentPreview {
                    path: path.to_path_buf(),
                    display_name: display_name.clone(),
                    total_size: length,
                    file_count: 1,
                    files: vec![LocalTorrentFile {
                        index: 0,
                        path: display_name,
                        length,
                        wanted: true,
                    }],
                };
            }
            return LocalTorrentPreview {
                path: path.to_path_buf(),
                display_name,
                total_size: 0,
                file_count: 0,
                files: Vec::new(),
            };
        }
    }

    LocalTorrentPreview {
        path: path.to_path_buf(),
        display_name: fallback_name,
        total_size: 0,
        file_count: 0,
        files: Vec::new(),
    }
}

/// 读取磁盘上的 `.torrent` 文件并提取预览信息与文件清单（永不失败）
pub fn parse_torrent_file(path: &Path) -> LocalTorrentPreview {
    match std::fs::read(path) {
        Ok(bytes) => parse_torrent_bytes(path, &bytes),
        Err(_) => LocalTorrentPreview {
            path: path.to_path_buf(),
            display_name: path
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.display().to_string()),
            total_size: 0,
            file_count: 0,
            files: Vec::new(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_and_multi_file_torrent_metadata() {
        let single = b"d4:infod6:lengthi1048576e4:name10:ubuntu.iso6:pieces4:abcdee";
        let preview = parse_torrent_bytes(Path::new("test.torrent"), single);
        assert_eq!(preview.display_name, "ubuntu.iso");
        assert_eq!(preview.total_size, 1_048_576);
        assert_eq!(preview.file_count, 1);
        assert_eq!(preview.files.len(), 1);
        assert_eq!(preview.files[0].path, "ubuntu.iso");

        let multi = b"d4:infod5:filesld6:lengthi500e4:pathl5:a.mkveed6:lengthi1500e4:pathl3:sub5:b.srteee4:name5:Movieee";
        let preview2 = parse_torrent_bytes(Path::new("movie.torrent"), multi);
        assert_eq!(preview2.display_name, "Movie");
        assert_eq!(preview2.total_size, 2000);
        assert_eq!(preview2.file_count, 2);
        assert_eq!(preview2.files[0].path, "a.mkv");
        assert_eq!(preview2.files[1].path, "sub/b.srt");
        assert!(matches_template("sub/b.srt", "*.srt"));
        assert!(matches_template("a.mkv", "*.mp4;*.mkv"));
        assert!(!matches_template("ad.html", "*.mp4;*.mkv"));
    }
}
