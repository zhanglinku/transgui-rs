use std::f32::consts::TAU;

use gpui::prelude::*;
use gpui::{
    Context, MouseButton, MouseDownEvent, PathBuilder, SharedString, canvas, div, img, point, px,
};
use ui_kit::{MONO_FONT_FAMILY, ThemeTokens, ThemeTokensExt, progress_bar};

use app_state::format::{
    format_bytes, format_duration, format_percent, format_ratio, format_size_smart,
    format_speed_table, format_thousands,
};
use core_model::{InspectorTab, TorrentStatus, UiLanguage};

use crate::i18n::tr;
use crate::window::TransguiWindow;

impl TransguiWindow {
    pub(crate) fn render_inspector(
        &mut self,
        theme: &ThemeTokens,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let selected = self.state.selected_torrent().cloned();
        let detail = self
            .state
            .selected_detail
            .as_ref()
            .filter(|d| selected.as_ref().is_some_and(|t| t.id == d.torrent_id))
            .cloned();
        let active_tab = self.state.active_tab;
        let inspector_height = self.inspector_height;

        let tab_bar = div()
            .h(px(42.0))
            .w_full()
            .flex_shrink_0()
            .px(px(14.0))
            .when(active_tab != InspectorTab::General, |d| {
                d.border_b_1().border_color(theme.border_subtle_color())
            })
            .flex()
            .flex_row()
            .items_center()
            .child(
                div()
                    .p(px(3.0))
                    .rounded_full()
                    .bg(theme.bg_elevated_color())
                    .border_1()
                    .border_color(theme.border_subtle_color().alpha(0.6))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(2.0))
                    .children(InspectorTab::all().into_iter().map(|tab| {
                        let is_active = active_tab == tab;
                        let suffix = match (&detail, tab) {
                            (Some(d), InspectorTab::Tracker) if !d.trackers.is_empty() => {
                                format!(" ({})", d.trackers.len())
                            }
                            (Some(d), InspectorTab::Peers) if !d.peers.is_empty() => {
                                format!(" ({})", d.peers.len())
                            }
                            (Some(d), InspectorTab::Files) if !d.files.is_empty() => {
                                format!(" ({})", d.files.len())
                            }
                            _ => String::new(),
                        };
                        let base_label = match lang {
                            UiLanguage::English => tab.label_en(),
                            UiLanguage::Chinese => tab.label_zh(),
                        };
                        let label = format!("{}{}", base_label, suffix);
                        div()
                            .id(SharedString::from(format!("inspector-tab-{:?}", tab)))
                            .h(px(26.0))
                            .px(px(12.0))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .cursor_pointer()
                            .text_size(px(12.0))
                            .when(is_active, |d| {
                                d.bg(if theme.is_dark {
                                    theme.accent_primary_color()
                                } else {
                                    theme.text_primary_color()
                                })
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(theme.text_on_accent_color())
                            })
                            .when(!is_active, |d| {
                                d.text_color(theme.text_muted_color())
                                    .hover(|s| s.text_color(theme.text_primary_color()))
                            })
                            .child(label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.state.active_tab = tab;
                                this.fetch_detail_for_selected(cx);
                                cx.notify();
                            }))
                    })),
            );

        let kv_row = |label: &'static str, value: String, mono: bool, theme: &ThemeTokens| {
            let mut val_div = div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(12.0))
                .text_color(theme.text_primary_color());
            if mono {
                val_div = val_div.font_family(MONO_FONT_FAMILY);
            }
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .min_w_0()
                .child(
                    div()
                        .w(px(84.0))
                        .flex_shrink_0()
                        .text_size(px(12.0))
                        .text_color(theme.text_muted_color())
                        .child(label),
                )
                .child(val_div.child(value))
        };

        let small_btn =
            |id: &'static str, label: &'static str, accent: bool, theme: &ThemeTokens| {
                div()
                    .id(id)
                    .h(px(26.0))
                    .px(px(10.0))
                    .rounded(px(5.0))
                    .border_1()
                    .border_color(if accent {
                        theme.accent_primary_color()
                    } else {
                        theme.border_subtle_color()
                    })
                    .bg(if accent {
                        theme.accent_primary_color()
                    } else {
                        theme.bg_elevated_color()
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .text_size(px(11.5))
                    .text_color(if accent {
                        theme.text_on_accent_color()
                    } else {
                        theme.text_primary_color()
                    })
                    .hover(|s| s.opacity(0.88))
                    .child(label)
            };

        let mut content = div()
            .id("inspector-content")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(16.0))
            .py(px(10.0))
            .flex()
            .flex_col()
            .gap(px(10.0));

        if let Some(t) = selected {
            match active_tab {
                InspectorTab::General => {
                    let status_detail = match t.status {
                        TorrentStatus::Downloading => {
                            if t.seeders_total >= 0 {
                                format!(
                                    "Downloading from {} of {} seeds ({} peers connected)",
                                    t.peers_sending_to_us,
                                    t.seeders_total,
                                    t.peers_sending_to_us + t.peers_getting_from_us
                                )
                            } else {
                                format!(
                                    "Downloading ({} seeds, {} peers connected)",
                                    t.peers_sending_to_us, t.peers_getting_from_us
                                )
                            }
                        }
                        TorrentStatus::Seeding => {
                            if t.leechers_total >= 0 {
                                format!(
                                    "Seeding to {} of {} peers",
                                    t.peers_getting_from_us, t.leechers_total
                                )
                            } else {
                                format!("Seeding to {} peers", t.peers_getting_from_us)
                            }
                        }
                        TorrentStatus::Error => format!("Error: {}", t.error_string),
                        other => match lang {
                            UiLanguage::English => other.label_en().to_string(),
                            UiLanguage::Chinese => other.label_zh().to_string(),
                        },
                    };

                    let pieces_text = if t.piece_count > 0 && t.piece_size > 0 {
                        let have_pieces = if t.left_until_done == 0 && t.percent_done >= 0.9995 {
                            t.piece_count
                        } else {
                            (t.have_valid / t.piece_size).min(t.piece_count)
                        };
                        format!(
                            "{} x {} (have {})",
                            format_thousands(t.piece_count),
                            format_bytes(t.piece_size),
                            format_thousands(have_pieces)
                        )
                    } else {
                        "—".to_string()
                    };

                    // 脱敏：隐藏私密 PT passkey 等查询参数
                    let tracker_url = if !t.primary_tracker_announce.is_empty() {
                        t.primary_tracker_announce
                            .split('?')
                            .next()
                            .unwrap_or(&t.primary_tracker_announce)
                            .to_string()
                    } else if !t.primary_tracker.is_empty() {
                        t.primary_tracker.clone()
                    } else {
                        "—".to_string()
                    };

                    let mut left_col = div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(kv_row(tr(lang, "Status", "状态"), status_detail, false, theme))
                        .child(kv_row(
                            tr(lang, "Uploaded", "已上传"),
                            format_size_smart(t.uploaded_ever),
                            true,
                            theme,
                        ))
                        .child(kv_row(
                            tr(lang, "Downloaded", "已下载"),
                            format!(
                                "{} ({})",
                                format_size_smart(t.downloaded_ever),
                                format_percent(t.percent_done)
                            ),
                            true,
                            theme,
                        ))
                        .child(kv_row(
                            tr(lang, "Ratio", "分享率"),
                            format_ratio(t.upload_ratio),
                            true,
                            theme,
                        ));

                    if !t.labels.is_empty() {
                        left_col = left_col.child(kv_row(
                            tr(lang, "Labels", "标签"),
                            t.labels.join(", "),
                            false,
                            theme,
                        ));
                    }

                    let mut right_col = div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(kv_row("Tracker", tracker_url, true, theme))
                        .child(kv_row(
                            tr(lang, "Save Path", "保存路径"),
                            t.download_dir.clone(),
                            true,
                            theme,
                        ))
                        .child(kv_row("Hash", t.hash_string.clone(), true, theme))
                        .child(kv_row(
                            tr(lang, "Pieces", "分块"),
                            pieces_text,
                            true,
                            theme,
                        ));

                    if !t.comment.trim().is_empty() {
                        right_col = right_col.child(kv_row(
                            tr(lang, "Comment", "备注"),
                            t.comment.clone(),
                            false,
                            theme,
                        ));
                    }

                    content = content
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(12.0))
                                .w_full()
                                .child(div().flex_1().child(progress_bar(
                                    t.percent_done,
                                    theme.status_color(t.status),
                                    theme,
                                    7.0,
                                )))
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(theme.text_primary_color())
                                        .child(format_percent(t.percent_done)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_start()
                                .gap(px(24.0))
                                .w_full()
                                .child(left_col)
                                .child(right_col),
                        );


                    if !t.error_string.is_empty() {
                        content = content.child(
                            div()
                                .px(px(10.0))
                                .py(px(6.0))
                                .rounded(px(6.0))
                                .bg(theme.status_error_color().alpha(0.12))
                                .border_1()
                                .border_color(theme.status_error_color().alpha(0.35))
                                .text_size(px(11.5))
                                .text_color(theme.status_error_color())
                                .child(t.error_string.clone()),
                        );
                    }
                }

                InspectorTab::Tracker => {
                    let tid = t.id;
                    let actions = div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            small_btn(
                                "insp-add-tracker",
                                tr(lang, "+ Add Tracker", "+ 添加 Tracker"),
                                true,
                                theme,
                            )
                            .on_click(
                                cx.listener(|this, _, _, cx| this.open_add_tracker_modal(cx)),
                            ),
                        )
                        .child(
                            small_btn(
                                "insp-reannounce",
                                tr(lang, "↻ Reannounce", "↻ 重新汇报"),
                                false,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.reannounce_selected(cx))),
                        );

                    let mut table = div().flex().flex_col().w_full().gap(px(2.0));
                    table = table.child(
                        div()
                            .h(px(26.0))
                            .px(px(8.0))
                            .bg(theme.bg_elevated_color())
                            .rounded(px(5.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .text_size(px(11.0))
                            .text_color(theme.text_muted_color())
                            .child(div().w(px(36.0)).flex_shrink_0().child("Tier"))
                            .child(div().flex_1().min_w_0().child("Tracker URL"))
                            .child(
                                div()
                                    .w(px(170.0))
                                    .flex_shrink_0()
                                    .child(tr(lang, "Status", "状态")),
                            )
                            .child(
                                div()
                                    .w(px(48.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .justify_end()
                                    .child(tr(lang, "Seeds", "种子")),
                            )
                            .child(
                                div()
                                    .w(px(48.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .justify_end()
                                    .child(tr(lang, "Peers", "下载")),
                            )
                            .child(
                                div()
                                    .w(px(48.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .justify_end()
                                    .child(tr(lang, "Done", "完成")),
                            )
                            .child(div().w(px(64.0)).flex_shrink_0()),
                    );

                    if let Some(d) = detail {
                        if d.trackers.is_empty() {
                            table = table.child(
                                div()
                                    .py(px(12.0))
                                    .text_size(px(12.0))
                                    .text_color(theme.text_muted_color())
                                    .child(tr(lang, "No trackers", "无 Tracker")),
                            );
                        } else {
                            for (idx, tr_item) in d.trackers.into_iter().enumerate() {
                                let tr_id = tr_item.id;
                                let full_announce_for_edit = tr_item.announce.clone();
                                let masked_announce = tr_item
                                    .announce
                                    .split('?')
                                    .next()
                                    .unwrap_or(&tr_item.announce)
                                    .to_string();
                                let status_str = if tr_item.last_announce_result.is_empty() {
                                    if tr_item.last_announce_succeeded {
                                        "Working".to_string()
                                    } else {
                                        "—".to_string()
                                    }
                                } else {
                                    tr_item.last_announce_result.clone()
                                };
                                let seeds_txt = if tr_item.seeder_count >= 0 {
                                    tr_item.seeder_count.to_string()
                                } else {
                                    "—".to_string()
                                };
                                let peers_txt = if tr_item.leecher_count >= 0 {
                                    tr_item.leecher_count.to_string()
                                } else {
                                    "—".to_string()
                                };
                                let dl_txt = if tr_item.download_count >= 0 {
                                    tr_item.download_count.to_string()
                                } else {
                                    "—".to_string()
                                };
                                table = table.child(
                                    div()
                                        .h(px(28.0))
                                        .px(px(8.0))
                                        .border_b_1()
                                        .border_color(theme.border_subtle_color().alpha(0.4))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.0))
                                        .text_size(px(11.5))
                                        .child(
                                            div()
                                                .w(px(36.0))
                                                .flex_shrink_0()
                                                .font_family(MONO_FONT_FAMILY)
                                                .text_color(theme.text_muted_color())
                                                .child(format!("#{}", tr_item.tier)),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .text_ellipsis()
                                                .font_family(MONO_FONT_FAMILY)
                                                .text_color(theme.text_primary_color())
                                                .child(masked_announce),
                                        )
                                        .child(
                                            div()
                                                .w(px(170.0))
                                                .flex_shrink_0()
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .text_ellipsis()
                                                .text_color(if tr_item.last_announce_succeeded {
                                                    theme.status_seeding_color()
                                                } else {
                                                    theme.text_muted_color()
                                                })
                                                .child(status_str),
                                        )
                                        .child(
                                            div()
                                                .w(px(48.0))
                                                .flex_shrink_0()
                                                .flex()
                                                .justify_end()
                                                .font_family(MONO_FONT_FAMILY)
                                                .child(seeds_txt),
                                        )
                                        .child(
                                            div()
                                                .w(px(48.0))
                                                .flex_shrink_0()
                                                .flex()
                                                .justify_end()
                                                .font_family(MONO_FONT_FAMILY)
                                                .child(peers_txt),
                                        )
                                        .child(
                                            div()
                                                .w(px(48.0))
                                                .flex_shrink_0()
                                                .flex()
                                                .justify_end()
                                                .font_family(MONO_FONT_FAMILY)
                                                .child(dl_txt),
                                        )
                                        .child(
                                            div()
                                                .w(px(64.0))
                                                .flex_shrink_0()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_end()
                                                .gap(px(8.0))
                                                .child(
                                                    div()
                                                        .id(("edit-tracker", idx))
                                                        .cursor_pointer()
                                                        .text_size(px(11.0))
                                                        .text_color(theme.accent_primary_color())
                                                        .hover(|s| s.opacity(0.8))
                                                        .child(tr(lang, "Edit", "编辑"))
                                                        .on_click(cx.listener(
                                                            move |this, _, _, cx| {
                                                                this.open_edit_tracker_modal(
                                                                    tid,
                                                                    tr_id,
                                                                    full_announce_for_edit.clone(),
                                                                    cx,
                                                                );
                                                            },
                                                        )),
                                                )
                                                .child(
                                                    div()
                                                        .id(("rm-tracker", idx))
                                                        .cursor_pointer()
                                                        .text_color(theme.text_muted_color())
                                                        .hover(|s| {
                                                            s.text_color(theme.status_error_color())
                                                        })
                                                        .child("×")
                                                        .on_click(cx.listener(
                                                            move |this, _, _, cx| {
                                                                this.remove_tracker(tid, tr_id, cx);
                                                            },
                                                        )),
                                                ),
                                        ),
                                );
                            }
                        }
                    } else {
                        table = table.child(
                            div()
                                .py(px(10.0))
                                .text_size(px(12.0))
                                .text_color(theme.text_muted_color())
                                .child(tr(lang, "Loading tracker stats...", "正在加载 Tracker...")),
                        );
                    }

                    content = content.child(actions).child(table);
                }

                InspectorTab::Peers => {
                    let resolve_country = self.state.config.resolve_country;
                    let show_flag = self.state.config.show_country_flag;
                    let sort_col = self.peer_sort_col;
                    let sort_desc = self.peer_sort_desc;

                    let peer_hdr = |col_idx: u8, label: &'static str, width: f32, right: bool, flex: bool| {
                        let active = sort_col == col_idx;
                        let arrow = if active {
                            if sort_desc { " ▼" } else { " ▲" }
                        } else {
                            ""
                        };
                        let mut el = div()
                            .id(("peer-hdr", col_idx as usize))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .whitespace_nowrap()
                            .text_color(if active {
                                theme.accent_primary_color()
                            } else {
                                theme.text_muted_color()
                            })
                            .hover(|s| s.text_color(theme.text_primary_color()))
                            .child(format!("{}{}", label, arrow))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if this.peer_sort_col == col_idx {
                                    this.peer_sort_desc = !this.peer_sort_desc;
                                } else {
                                    this.peer_sort_col = col_idx;
                                    this.peer_sort_desc = matches!(col_idx, 5 | 6 | 7);
                                }
                                cx.notify();
                            }));
                        if flex {
                            el = el.flex_1().min_w_0();
                        } else {
                            el = el.w(px(width)).flex_shrink_0();
                        }
                        if right {
                            el = el.justify_end();
                        }
                        el
                    };

                    let mut table = div().flex().flex_col().w_full().gap(px(2.0));
                    table = table.child(
                        div()
                            .h(px(26.0))
                            .px(px(8.0))
                            .bg(theme.bg_elevated_color())
                            .rounded(px(5.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .text_size(px(11.0))
                            .child(peer_hdr(0, tr(lang, "Host", "主机"), 190.0, false, false))
                            .child(peer_hdr(1, tr(lang, "Port", "端口"), 54.0, true, false))
                            .child(peer_hdr(2, tr(lang, "Country", "国家/地区"), 108.0, false, false))
                            .child(peer_hdr(3, tr(lang, "Client", "客户端"), 0.0, false, true))
                            .child(peer_hdr(4, tr(lang, "Flags", "标志"), 58.0, false, false))
                            .child(peer_hdr(5, tr(lang, "Progress", "进度"), 58.0, true, false))
                            .child(peer_hdr(6, tr(lang, "Up Speed", "上传速度"), 78.0, true, false))
                            .child(peer_hdr(7, tr(lang, "Down Speed", "下载速度"), 78.0, true, false))
                            .child(
                                div()
                                    .w(px(52.0))
                                    .flex_shrink_0()
                                    .text_color(theme.text_muted_color())
                                    .child("Proto"),
                            ),
                    );

                    if let Some(d) = detail {
                        if d.peers.is_empty() {
                            table = table.child(
                                div()
                                    .py(px(14.0))
                                    .text_size(px(12.0))
                                    .text_color(theme.text_muted_color())
                                    .child(tr(lang, "No active peers connected", "暂无已连接用户")),
                            );
                        } else {
                            let mut rows_data: Vec<(
                                core_model::PeerEntry,
                                Option<rpc_core::geoip::GeoIpMatch>,
                            )> = d
                                .peers
                                .into_iter()
                                .map(|p| {
                                    let geo = if resolve_country {
                                        rpc_core::geoip::lookup_geoip_for_str(&p.address)
                                    } else {
                                        None
                                    };
                                    (p, geo)
                                })
                                .collect();

                            rows_data.sort_by(|(a, ga), (b, gb)| {
                                let ord = match sort_col {
                                    0 => a.address.cmp(&b.address),
                                    1 => a.port.cmp(&b.port),
                                    2 => {
                                        let ca = ga.map(|g| g.name_en).unwrap_or("");
                                        let cb = gb.map(|g| g.name_en).unwrap_or("");
                                        ca.cmp(cb)
                                    }
                                    3 => a.client_name.cmp(&b.client_name),
                                    4 => a.flag_str.cmp(&b.flag_str),
                                    5 => a
                                        .progress
                                        .partial_cmp(&b.progress)
                                        .unwrap_or(std::cmp::Ordering::Equal),
                                    6 => a
                                        .rate_to_peer
                                        .cmp(&b.rate_to_peer)
                                        .then(a.rate_to_client.cmp(&b.rate_to_client)),
                                    _ => a
                                        .rate_to_client
                                        .cmp(&b.rate_to_client)
                                        .then(a.rate_to_peer.cmp(&b.rate_to_peer))
                                        .then(
                                            a.progress
                                                .partial_cmp(&b.progress)
                                                .unwrap_or(std::cmp::Ordering::Equal),
                                        ),
                                };
                                if sort_desc { ord.reverse() } else { ord }
                            });

                            for (p, geo) in rows_data {
                                let country_label = match geo {
                                    Some(g) => match lang {
                                        UiLanguage::English => g.name_en,
                                        UiLanguage::Chinese => g.name_zh,
                                    },
                                    None => "—",
                                };
                                let flag_path = if resolve_country && show_flag {
                                    geo.and_then(|g| rpc_core::geoip::find_flag_path(g.code))
                                } else {
                                    None
                                };
                                let proto = match (p.is_encrypted, p.is_utp) {
                                    (true, true) => "ENC/uTP",
                                    (true, false) => "ENC",
                                    (false, true) => "uTP",
                                    (false, false) => "TCP",
                                };

                                let mut host_cell = div()
                                    .w(px(190.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.0))
                                    .overflow_hidden();
                                if let Some(fp) = flag_path {
                                    host_cell = host_cell.child(
                                        img(fp)
                                            .w(px(16.0))
                                            .h(px(11.0))
                                            .flex_shrink_0()
                                            .rounded(px(1.5)),
                                    );
                                } else if resolve_country && show_flag {
                                    host_cell = host_cell.child(
                                        div().w(px(16.0)).h(px(11.0)).flex_shrink_0(),
                                    );
                                }
                                host_cell = host_cell.child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .font_family(MONO_FONT_FAMILY)
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_ellipsis()
                                        .child(p.address),
                                );

                                table = table.child(
                                    div()
                                        .h(px(26.0))
                                        .px(px(8.0))
                                        .border_b_1()
                                        .border_color(theme.border_subtle_color().alpha(0.4))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(10.0))
                                        .text_size(px(11.5))
                                        .child(host_cell)
                                        .child(
                                            div()
                                                .w(px(54.0))
                                                .flex_shrink_0()
                                                .flex()
                                                .justify_end()
                                                .font_family(MONO_FONT_FAMILY)
                                                .text_color(theme.text_muted_color())
                                                .child(p.port.to_string()),
                                        )
                                        .child(
                                            div()
                                                .w(px(108.0))
                                                .flex_shrink_0()
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .text_ellipsis()
                                                .text_color(if geo.is_some() {
                                                    theme.text_primary_color()
                                                } else {
                                                    theme.text_muted_color()
                                                })
                                                .child(country_label),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .text_ellipsis()
                                                .child(p.client_name),
                                        )
                                        .child(
                                            div()
                                                .w(px(58.0))
                                                .flex_shrink_0()
                                                .font_family(MONO_FONT_FAMILY)
                                                .text_color(theme.text_muted_color())
                                                .child(p.flag_str),
                                        )
                                        .child(
                                            div()
                                                .w(px(58.0))
                                                .flex_shrink_0()
                                                .flex()
                                                .justify_end()
                                                .font_family(MONO_FONT_FAMILY)
                                                .child(format_percent(p.progress)),
                                        )
                                        .child(
                                            div()
                                                .w(px(78.0))
                                                .flex_shrink_0()
                                                .flex()
                                                .justify_end()
                                                .text_color(if p.rate_to_peer > 0 {
                                                    theme.status_seeding_color()
                                                } else {
                                                    theme.text_muted_color()
                                                })
                                                .child(format_speed_table(p.rate_to_peer)),
                                        )
                                        .child(
                                            div()
                                                .w(px(78.0))
                                                .flex_shrink_0()
                                                .flex()
                                                .justify_end()
                                                .text_color(if p.rate_to_client > 0 {
                                                    theme.status_downloading_color()
                                                } else {
                                                    theme.text_muted_color()
                                                })
                                                .child(format_speed_table(p.rate_to_client)),
                                        )
                                        .child(
                                            div()
                                                .w(px(52.0))
                                                .flex_shrink_0()
                                                .font_family(MONO_FONT_FAMILY)
                                                .text_size(px(10.5))
                                                .text_color(theme.text_muted_color())
                                                .child(proto),
                                        ),
                                );
                            }
                        }
                    } else {
                        table = table.child(
                            div()
                                .py(px(10.0))
                                .text_size(px(12.0))
                                .text_color(theme.text_muted_color())
                                .child(tr(lang, "Loading peers...", "正在加载连接列表...")),
                        );
                    }

                    content = content.child(table);
                }

                InspectorTab::Files => {
                    let tid = t.id;
                    let actions = div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            small_btn(
                                "insp-files-all",
                                tr(lang, "Select All", "全选"),
                                false,
                                theme,
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_all_files_wanted(tid, true, cx);
                            })),
                        )
                        .child(
                            small_btn(
                                "insp-files-none",
                                tr(lang, "Deselect All", "取消全选"),
                                false,
                                theme,
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_all_files_wanted(tid, false, cx);
                            })),
                        )
                        .child(
                            small_btn(
                                "insp-files-verify",
                                tr(lang, "Verify Data", "校验数据"),
                                false,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.verify_selected(cx))),
                        )
                        .child(
                            small_btn(
                                "insp-files-open-dir",
                                tr(lang, "Open Folder", "打开文件夹"),
                                false,
                                theme,
                            )
                            .on_click(
                                cx.listener(|this, _, _, cx| this.open_containing_folder(cx)),
                            ),
                        );

                    let mut table = div().flex().flex_col().w_full().gap(px(2.0));
                    table = table.child(
                        div()
                            .h(px(26.0))
                            .px(px(8.0))
                            .bg(theme.bg_elevated_color())
                            .rounded(px(5.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .text_size(px(11.0))
                            .text_color(theme.text_muted_color())
                            .child(div().w(px(24.0)).flex_shrink_0().child("DL"))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(tr(lang, "File Path", "文件路径")),
                            )
                            .child(
                                div()
                                    .w(px(82.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .justify_end()
                                    .child(tr(lang, "Size", "大小")),
                            )
                            .child(
                                div()
                                    .w(px(64.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .justify_end()
                                    .child(tr(lang, "Done", "进度")),
                            )
                            .child(
                                div()
                                    .w(px(66.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .justify_center()
                                    .child(tr(lang, "Priority", "优先级")),
                            ),
                    );

                    if let Some(d) = detail {
                        if d.files.is_empty() {
                            table = table.child(
                                div()
                                    .py(px(12.0))
                                    .text_size(px(12.0))
                                    .text_color(theme.text_muted_color())
                                    .child(tr(
                                        lang,
                                        "No file metadata available",
                                        "暂无文件元数据",
                                    )),
                            );
                        } else {
                            for f in d.files.into_iter().take(200) {
                                let idx = f.index;
                                let wanted = f.wanted;
                                let prio = f.priority;
                                let pct = if f.length > 0 {
                                    (f.bytes_completed as f32 / f.length as f32).clamp(0.0, 1.0)
                                } else {
                                    1.0
                                };
                                let (prio_label, prio_color) = match prio {
                                    p if p > 0 => (
                                        tr(lang, "High", "高"),
                                        theme.accent_primary_color(),
                                    ),
                                    p if p < 0 => {
                                        (tr(lang, "Low", "低"), theme.text_muted_color())
                                    }
                                    _ => (
                                        tr(lang, "Normal", "普通"),
                                        theme.text_primary_color(),
                                    ),
                                };
                                table = table.child(
                                    div()
                                        .h(px(28.0))
                                        .px(px(8.0))
                                        .border_b_1()
                                        .border_color(theme.border_subtle_color().alpha(0.4))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(10.0))
                                        .text_size(px(11.5))
                                        .child(
                                            div()
                                                .id(("file-want", idx))
                                                .w(px(24.0))
                                                .flex_shrink_0()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .cursor_pointer()
                                                .text_color(if wanted {
                                                    theme.accent_primary_color()
                                                } else {
                                                    theme.text_muted_color()
                                                })
                                                .child(if wanted { "☑" } else { "☐" })
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.toggle_file_wanted(tid, idx, !wanted, cx);
                                                })),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .text_ellipsis()
                                                .text_color(if wanted {
                                                    theme.text_primary_color()
                                                } else {
                                                    theme.text_muted_color()
                                                })
                                                .child(f.name),
                                        )
                                        .child(
                                            div()
                                                .w(px(82.0))
                                                .flex_shrink_0()
                                                .flex()
                                                .justify_end()
                                                .font_family(MONO_FONT_FAMILY)
                                                .child(format_size_smart(f.length)),
                                        )
                                        .child(
                                            div()
                                                .w(px(64.0))
                                                .flex_shrink_0()
                                                .flex()
                                                .justify_end()
                                                .font_family(MONO_FONT_FAMILY)
                                                .text_color(if pct >= 0.9995 {
                                                    theme.status_seeding_color()
                                                } else {
                                                    theme.text_muted_color()
                                                })
                                                .child(format_percent(pct)),
                                        )
                                        .child(
                                            div()
                                                .id(("file-prio", idx))
                                                .w(px(66.0))
                                                .h(px(20.0))
                                                .flex_shrink_0()
                                                .rounded(px(4.0))
                                                .bg(theme.bg_elevated_color())
                                                .border_1()
                                                .border_color(theme.border_subtle_color())
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .cursor_pointer()
                                                .text_size(px(10.5))
                                                .text_color(prio_color)
                                                .child(prio_label)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.cycle_file_priority(tid, idx, prio, cx);
                                                })),
                                        ),
                                );
                            }
                        }
                    } else {
                        table = table.child(
                            div()
                                .py(px(10.0))
                                .text_size(px(12.0))
                                .text_color(theme.text_muted_color())
                                .child(tr(lang, "Loading files...", "正在加载文件列表...")),
                        );
                    }

                    content = content.child(actions).child(table);
                }

                InspectorTab::Stats => {
                    if let Some(stats) = &self.state.session_stats {
                        let cur = &stats.current_stats;
                        let cum = &stats.cumulative_stats;
                        let cur_ratio = if cur.downloaded_bytes > 0 {
                            cur.uploaded_bytes as f32 / cur.downloaded_bytes as f32
                        } else {
                            0.0
                        };
                        let cum_ratio = if cum.downloaded_bytes > 0 {
                            cum.uploaded_bytes as f32 / cum.downloaded_bytes as f32
                        } else {
                            0.0
                        };

                        let card = |heading: &'static str, rows: Vec<(&'static str, String)>| {
                            let mut c = div()
                                .flex_1()
                                .min_w_0()
                                .p(px(12.0))
                                .rounded(px(8.0))
                                .bg(theme.bg_elevated_color())
                                .border_1()
                                .border_color(theme.border_subtle_color())
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(theme.accent_primary_color())
                                        .pb(px(2.0))
                                        .child(heading),
                                );
                            for (k, v) in rows {
                                c = c.child(kv_row(k, v, true, theme));
                            }
                            c
                        };

                        content = content.child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(14.0))
                                .w_full()
                                .child(card(
                                    tr(lang, "CURRENT SESSION", "当前会话"),
                                    vec![
                                        (
                                            tr(lang, "Downloaded", "已下载"),
                                            format_size_smart(cur.downloaded_bytes),
                                        ),
                                        (
                                            tr(lang, "Uploaded", "已上传"),
                                            format_size_smart(cur.uploaded_bytes),
                                        ),
                                        (tr(lang, "Ratio", "分享率"), format_ratio(cur_ratio)),
                                        (
                                            tr(lang, "Active Time", "活跃时长"),
                                            format_duration(cur.seconds_active),
                                        ),
                                        (
                                            tr(lang, "Torrents", "任务数"),
                                            format!(
                                                "{} active / {} paused",
                                                stats.active_torrent_count,
                                                stats.paused_torrent_count
                                            ),
                                        ),
                                    ],
                                ))
                                .child(card(
                                    tr(lang, "ALL-TIME CUMULATIVE", "历史总计"),
                                    vec![
                                        (
                                            tr(lang, "Downloaded", "总下载"),
                                            format_size_smart(cum.downloaded_bytes),
                                        ),
                                        (
                                            tr(lang, "Uploaded", "总上传"),
                                            format_size_smart(cum.uploaded_bytes),
                                        ),
                                        (tr(lang, "Ratio", "总分享率"), format_ratio(cum_ratio)),
                                        (
                                            tr(lang, "Active Time", "累计时长"),
                                            format_duration(cum.seconds_active),
                                        ),
                                        (
                                            tr(lang, "Sessions", "启动次数"),
                                            format_thousands(cum.session_count),
                                        ),
                                    ],
                                )),
                        );
                    } else {
                        content = content.child(
                            div()
                                .text_size(px(12.0))
                                .text_color(theme.text_muted_color())
                                .child(tr(
                                    lang,
                                    "Connect to Transmission to view session statistics.",
                                    "连接 Transmission 后即可查看会话统计信息。",
                                )),
                        );
                    }
                }
            }
        } else {
            content = content.child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(12.5))
                    .text_color(theme.text_muted_color())
                    .child(tr(
                        lang,
                        "Select a torrent to inspect details",
                        "选择一个种子以查看详情",
                    )),
            );
        }

        // 顶部 12px 透明拖拽分隔缝 + 极简双线手柄（与 5 张设计稿完全一致）
        let splitter = div()
            .id("inspector-splitter")
            .h(px(12.0))
            .w_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(2.0))
            .cursor_row_resize()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, _, _| {
                    this.inspector_drag = Some((ev.position.y, this.inspector_height));
                }),
            )
            .child(
                div()
                    .w(px(28.0))
                    .h(px(1.5))
                    .rounded_full()
                    .bg(theme.border_subtle_color()),
            )
            .child(
                div()
                    .w(px(28.0))
                    .h(px(1.5))
                    .rounded_full()
                    .bg(theme.border_subtle_color()),
            );

        let right_chart_pane = if active_tab == InspectorTab::General {
            let history: Vec<(u64, u64)> = self.speed_history.iter().copied().collect();
            let peak_g = history
                .iter()
                .map(|(d, u)| (*d).max(*u))
                .max()
                .unwrap_or(0)
                .max(64 * 1024);
            let (cur_dl, cur_ul) = self.state.total_speeds();
            let dl_lbl = if cur_dl > 0 {
                format_speed_table(cur_dl)
            } else {
                "0".into()
            };
            let ul_lbl = if cur_ul > 0 {
                format_speed_table(cur_ul)
            } else {
                "0".into()
            };
            let grid_c = theme.border_subtle_color().alpha(0.5);
            let dl_c = theme.accent_primary_color();
            let ul_c = theme.status_seeding_color();
            let dot_fill = theme.bg_surface_color();

            let graph_canvas = canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let w = f32::from(bounds.size.width);
                    let h = f32::from(bounds.size.height);
                    let x0 = f32::from(bounds.origin.x);
                    let y0 = f32::from(bounds.origin.y);
                    let gw = w;
                    let gh = h;

                    // 4x5 faint grid
                    let mut grid = PathBuilder::stroke(px(1.0));
                    for i in 1..4 {
                        let gx = x0 + gw * (i as f32 / 4.0);
                        grid.move_to(point(px(gx), px(y0)));
                        grid.line_to(point(px(gx), px(y0 + gh)));
                    }
                    for j in 1..5 {
                        let gy = y0 + gh * (j as f32 / 5.0);
                        grid.move_to(point(px(x0), px(gy)));
                        grid.line_to(point(px(x0 + gw), px(gy)));
                    }
                    if let Ok(path) = grid.build() {
                        window.paint_path(path, grid_c);
                    }

                    let n = history.len();
                    if n >= 2 {
                        let smooth = |vals: &Vec<u64>| -> Vec<f32> {
                            let mut out = Vec::with_capacity(vals.len());
                            for i in 0..vals.len() {
                                let prev = vals[i.saturating_sub(1)] as f32;
                                let cur = vals[i] as f32;
                                let next = vals
                                    .get(i + 1)
                                    .map(|v| *v as f32)
                                    .unwrap_or(vals[vals.len() - 1] as f32);
                                out.push((prev + cur * 2.0 + next) / 4.0);
                            }
                            out
                        };
                        let ul_smooth = smooth(&history.iter().map(|(_, u)| *u).collect());
                        let dl_smooth = smooth(&history.iter().map(|(d, _)| *d).collect());

                        let mut paint_series = |vals: &Vec<f32>, col: gpui::Rgba| {
                            let m = vals.len();
                            let pad_y = 6.0_f32;
                            let plot_h = (gh - pad_y * 2.0).max(8.0);
                            let pts: Vec<(f32, f32)> = vals
                                .iter()
                                .enumerate()
                                .map(|(i, v)| {
                                    let px_x = x0 + gw * (i as f32 / (m - 1).max(1) as f32);
                                    let norm = (*v / (peak_g as f32)).clamp(0.0, 1.0);
                                    let px_y = y0 + pad_y + plot_h * (1.0 - norm);
                                    (px_x, px_y)
                                })
                                .collect();

                            // Catmull-Rom 平滑插值，还原图2的流畅曲线
                            let sub = 8usize;
                            let mut pb = PathBuilder::stroke(px(2.4));
                            let mut last_pt = point(px(pts[0].0), px(pts[0].1));
                            pb.move_to(last_pt);
                            for i in 0..pts.len() - 1 {
                                let p0 = pts[i.saturating_sub(1)];
                                let p1 = pts[i];
                                let p2 = pts[i + 1];
                                let p3 = pts[(i + 2).min(pts.len() - 1)];
                                for s in 1..=sub {
                                    let t = s as f32 / sub as f32;
                                    let t2 = t * t;
                                    let t3 = t2 * t;
                                    let cx_i = 0.5
                                        * ((2.0 * p1.0)
                                            + (-p0.0 + p2.0) * t
                                            + (2.0 * p0.0 - 5.0 * p1.0 + 4.0 * p2.0 - p3.0) * t2
                                            + (-p0.0 + 3.0 * p1.0 - 3.0 * p2.0 + p3.0) * t3);
                                    let cy_i = (0.5
                                        * ((2.0 * p1.1)
                                            + (-p0.1 + p2.1) * t
                                            + (2.0 * p0.1 - 5.0 * p1.1 + 4.0 * p2.1 - p3.1) * t2
                                            + (-p0.1 + 3.0 * p1.1 - 3.0 * p2.1 + p3.1) * t3))
                                        .clamp(y0 + pad_y, y0 + gh - pad_y);
                                    let pt = point(px(cx_i), px(cy_i));
                                    pb.line_to(pt);
                                    last_pt = pt;
                                }
                            }
                            if let Ok(path) = pb.build() {
                                window.paint_path(path, col);
                            }
                            // Hollow ring node at latest sample
                            let lx = f32::from(last_pt.x);
                            let ly = f32::from(last_pt.y);
                            let r = 4.0;
                            let mut fb = PathBuilder::fill();
                            let mut rb = PathBuilder::stroke(px(1.8));
                            for i in 0..=14 {
                                let a = (i as f32 / 14.0) * TAU;
                                let pt = point(px(lx + a.cos() * r), px(ly + a.sin() * r));
                                if i == 0 {
                                    fb.move_to(pt);
                                    rb.move_to(pt);
                                } else {
                                    fb.line_to(pt);
                                    rb.line_to(pt);
                                }
                            }
                            if let Ok(path) = fb.build() {
                                window.paint_path(path, dot_fill);
                            }
                            if let Ok(path) = rb.build() {
                                window.paint_path(path, col);
                            }
                        };
                        paint_series(&ul_smooth, ul_c);
                        paint_series(&dl_smooth, dl_c);
                    }
                },
            )
            .flex_1()
            .w_full();

            Some(
                div()
                    .w(px(360.0))
                    .flex_shrink_0()
                    .h_full()
                    .px(px(18.0))
                    .py(px(14.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(theme.text_primary_color())
                                    .child(tr(lang, "Speed Chart", "速度图表")),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .text_size(px(11.0))
                                    .child(div().text_color(dl_c).child(format!("↓ {}", dl_lbl)))
                                    .child(div().text_color(ul_c).child(format!("↑ {}", ul_lbl))),
                            ),
                    )
                    .child(graph_canvas),
            )
        } else {
            None
        };

        let panel = if let Some(chart) = right_chart_pane {
            div()
                .h(px(inspector_height))
                .w_full()
                .flex_shrink_0()
                .bg(theme.bg_surface_color())
                .border_1()
                .border_color(theme.border_subtle_color())
                .rounded(px(16.0))
                .shadow_sm()
                .overflow_hidden()
                .flex()
                .flex_row()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .flex()
                        .flex_col()
                        .child(tab_bar)
                        .child(content),
                )
                .child(div().w(px(1.0)).h_full().bg(theme.border_subtle_color()))
                .child(chart)
        } else {
            div()
                .h(px(inspector_height))
                .w_full()
                .flex_shrink_0()
                .bg(theme.bg_surface_color())
                .border_1()
                .border_color(theme.border_subtle_color())
                .rounded(px(16.0))
                .shadow_sm()
                .overflow_hidden()
                .flex()
                .flex_col()
                .child(tab_bar)
                .child(content)
        };

        div()
            .flex()
            .flex_col()
            .w_full()
            .flex_shrink_0()
            .child(splitter)
            .child(panel)
    }
}
