#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use app_state::AppConfig;
use gpui::{Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size};
use ui_views::{OpenTorrentItem, TransguiWindow};

const IPC_MAGIC: &str = "TRANSGUI_RS_IPC_V1";

fn ipc_port_file() -> PathBuf {
    AppConfig::config_path()
        .and_then(|p| p.parent().map(|d| d.join("instance.port")))
        .unwrap_or_else(|| std::env::temp_dir().join("transgui-rs-instance.port"))
}

/// 解析 Windows 文件关联 / 命令行传入的 `.torrent` 文件与 `magnet:` / HTTP(S) 链接
fn parse_cli_items() -> Vec<OpenTorrentItem> {
    let mut items = Vec::new();
    for raw in std::env::args_os().skip(1) {
        let lossy = raw.to_string_lossy();
        let trimmed = lossy.trim().trim_matches('"');
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("magnet:")
            || lower.starts_with("http://")
            || lower.starts_with("https://")
        {
            items.push(OpenTorrentItem::Uri(trimmed.to_string()));
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("file:///")
            .or_else(|| trimmed.strip_prefix("FILE:///"))
        {
            let decoded = rest.replace("%20", " ");
            #[cfg(target_os = "windows")]
            let path = PathBuf::from(decoded.replace('/', "\\"));
            #[cfg(not(target_os = "windows"))]
            let path = PathBuf::from(format!("/{}", decoded));
            items.push(OpenTorrentItem::File(path));
            continue;
        }
        let path = PathBuf::from(&raw);
        let is_torrent_ext = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("torrent"));
        if path.is_file() || is_torrent_ext {
            items.push(OpenTorrentItem::File(path));
        }
    }
    items
}

/// 若已有实例正在运行，把 `.torrent` / `magnet:` 通过本机回环 IPC 转发给它并置顶窗口
fn try_forward_to_running_instance(items: &[OpenTorrentItem]) -> bool {
    let port_file = ipc_port_file();
    let Ok(port_raw) = std::fs::read_to_string(&port_file) else {
        return false;
    };
    let Ok(port) = port_raw.trim().parse::<u16>() else {
        return false;
    };
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(250)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(500)));

    let mut payload = String::from(IPC_MAGIC);
    payload.push('\n');
    for item in items {
        match item {
            OpenTorrentItem::File(p) => {
                payload.push_str("FILE:");
                payload.push_str(&p.to_string_lossy());
                payload.push('\n');
            }
            OpenTorrentItem::Uri(u) => {
                payload.push_str("URI:");
                payload.push_str(u);
                payload.push('\n');
            }
        }
    }
    payload.push_str("END\n");

    if stream.write_all(payload.as_bytes()).is_err() || stream.flush().is_err() {
        return false;
    }

    let mut resp = String::new();
    let mut reader = BufReader::new(stream);
    reader.read_line(&mut resp).is_ok() && resp.trim() == "OK"
}

/// 启动本机回环单实例 IPC 监听线程，接收后续双击 `.torrent` 文件的转发请求
fn start_ipc_listener() -> Option<tokio::sync::mpsc::UnboundedReceiver<Vec<OpenTorrentItem>>> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).ok()?;
    let port = listener.local_addr().ok()?.port();
    let port_file = ipc_port_file();
    if let Some(parent) = port_file.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(&port_file, port.to_string());

    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    std::thread::Builder::new()
        .name("transgui-ipc".into())
        .spawn(move || {
            for conn in listener.incoming().flatten() {
                let _ = conn.set_read_timeout(Some(Duration::from_millis(500)));
                let _ = conn.set_write_timeout(Some(Duration::from_millis(500)));
                let mut reader = BufReader::new(&conn);
                let mut header = String::new();
                if reader.read_line(&mut header).is_err() || header.trim() != IPC_MAGIC {
                    continue;
                }
                let mut items = Vec::new();
                loop {
                    let mut line = String::new();
                    match reader.read_line(&mut line) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {
                            let trimmed = line.trim_end_matches(['\r', '\n']);
                            if trimmed == "END" {
                                break;
                            }
                            if let Some(p) = trimmed.strip_prefix("FILE:") {
                                if !p.is_empty() {
                                    items.push(OpenTorrentItem::File(PathBuf::from(p)));
                                }
                            } else if let Some(u) = trimmed.strip_prefix("URI:") {
                                if !u.is_empty() {
                                    items.push(OpenTorrentItem::Uri(u.to_string()));
                                }
                            }
                        }
                    }
                }
                let mut writer = &conn;
                let _ = writer.write_all(b"OK\n");
                let _ = writer.flush();
                if tx.send(items).is_err() {
                    break;
                }
            }
        })
        .ok()?;
    Some(rx)
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let cli_items = parse_cli_items();
    // 若主程序已在运行：直接转发待打开的 .torrent / magnet: 并置顶原窗口，不重复多开
    if try_forward_to_running_instance(&cli_items) {
        return Ok(());
    }

    let ipc_rx = start_ipc_listener();
    let runtime = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?,
    );

    gpui_platform::application().run(move |cx: &mut gpui::App| {
        cx.on_window_closed(|cx, _window_id| {
            if cx.windows().is_empty() {
                let _ = std::fs::remove_file(ipc_port_file());
                cx.quit();
            }
        })
        .detach();

        let bounds = Bounds::centered(None, size(px(1320.0), px(820.0)), cx);
        let rt = runtime.clone();
        let startup_items = cli_items.clone();
        let mut startup_rx = ipc_rx;
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("TransGUI RS".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |window, cx| {
                let rx = startup_rx.take();
                cx.new(|cx| TransguiWindow::new_with_startup(rt, startup_items, rx, window, cx))
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });

    Ok(())
}
