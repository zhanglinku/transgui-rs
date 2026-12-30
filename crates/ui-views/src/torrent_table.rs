use std::sync::Arc;

use gpui::prelude::*;
use gpui::{AnyElement, Context, MouseButton, MouseDownEvent, div, px, uniform_list};
use ui_kit::{
    MONO_FONT_FAMILY, StatusIconKind, ThemeTokens, ThemeTokensExt, progress_bar,
    render_status_icon,
};

use app_state::format::{
    format_eta, format_percent_compact, format_ratio, format_size_smart, format_speed_table,
    format_timestamp,
};
use core_model::{ColumnConfig, SortColumn, UiLanguage};

use crate::i18n::tr;
use crate::window::TransguiWindow;

impl TransguiWindow {
    pub(crate) fn render_torrent_table(
        &mut self,
        theme: &ThemeTokens,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let visible_cols: Vec<ColumnConfig> = self
            .state
            .config
            .columns
            .iter()
            .filter(|c| c.visible)
            .cloned()
            .collect();

        let header_cells: Vec<AnyElement> = visible_cols
            .iter()
            .enumerate()
            .map(|(idx, col_cfg)| {
                let col = col_cfg.id;
                let active = self.state.sort_column == col;
                let indicator = if active {
                    match self.state.sort_direction {
                        core_model::SortDirection::Asc => " ▲",
                        core_model::SortDirection::Desc => " ▼",
                    }
                } else {
                    ""
                };
                let label = match lang {
                    UiLanguage::English => col.label_en(),
                    UiLanguage::Chinese => col.label_zh(),
                };
                let mut header = div()
                    .id(("torrent-sort-header", idx))
                    .h_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .cursor_pointer()
                    .whitespace_nowrap()
                    .text_size(px(12.0))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(if active {
                        theme.accent_primary_color()
                    } else {
                        theme.text_muted_color()
                    })
                    .hover(|s| s.text_color(theme.text_primary_color()))
                    .child(format!("{}{}", label, indicator));

                if col == SortColumn::Name {
                    header = header.flex_1().min_w(px(210.0));
                } else if col == SortColumn::Progress {
                    header = header.w(px(col_cfg.width)).pr(px(8.0)).flex_shrink_0();
                } else {
                    header = header.w(px(col_cfg.width)).flex_shrink_0();
                    if col.is_right_aligned() {
                        header = header.justify_end();
                    }
                }
                header
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.toggle_sort(col);
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();

        let header_bar = div()
            .id("torrent-table-header")
            .h(px(36.0))
            .w_full()
            .flex_shrink_0()
            .bg(theme.bg_elevated_color().alpha(0.65))
            .border_b_1()
            .border_color(theme.border_subtle_color())
            .px(px(14.0))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(10.0))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, _, _, cx| {
                    this.open_setup_columns_modal(cx);
                }),
            )
            .children(header_cells);

        let filtered_list: Arc<Vec<core_model::TorrentSummary>> = Arc::new(
            self.state
                .filtered_torrents()
                .into_iter()
                .cloned()
                .collect(),
        );
        let row_count = filtered_list.len();
        let body = if row_count == 0 {
            if !self.state.connected {
                let profile = self.state.active_profile();
                let endpoint = format!("{}:{}", profile.host, profile.port);
                let title_txt = if self.state.manually_disconnected {
                    tr(lang, "Disconnected from Transmission", "已断开 Transmission 连接")
                } else {
                    tr(lang, "Not Connected to Transmission", "未连接到 Transmission 服务器")
                };
                let mut card = div()
                    .w(px(460.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.0))
                    .p(px(24.0))
                    .bg(theme.bg_elevated_color())
                    .border_1()
                    .border_color(theme.border_subtle_color())
                    .rounded(px(10.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme.text_primary_color())
                            .child(title_txt),
                    )
                    .child(
                        div()
                            .font_family(MONO_FONT_FAMILY)
                            .text_size(px(12.0))
                            .text_color(theme.text_muted_color())
                            .child(format!("{} ({})", profile.name, endpoint)),
                    );
                if let Some(err) = self.state.last_error.clone() {
                    if !self.state.manually_disconnected {
                        card = card.child(
                            div()
                                .text_size(px(11.5))
                                .text_color(theme.status_error_color())
                                .child(err),
                        );
                    }
                }
                let is_manual_disc = self.state.manually_disconnected;
                card = card.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .mt(px(4.0))
                        .child(
                            div()
                                .id("empty-config-srv")
                                .px(px(12.0))
                                .py(px(7.0))
                                .bg(theme.accent_primary_color())
                                .rounded(px(7.0))
                                .cursor_pointer()
                                .text_size(px(12.0))
                                .text_color(theme.text_on_accent_color())
                                .child(tr(lang, "Manage Connections", "管理服务器"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.open_connection_manager_modal(cx);
                                })),
                        )
                        .child(
                            div()
                                .id("empty-import-ini")
                                .px(px(12.0))
                                .py(px(7.0))
                                .bg(theme.bg_surface_color())
                                .border_1()
                                .border_color(theme.border_subtle_color())
                                .rounded(px(7.0))
                                .cursor_pointer()
                                .text_size(px(12.0))
                                .text_color(theme.text_primary_color())
                                .child(tr(lang, "Import transgui.ini", "导入 transgui.ini"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.import_from_transgui_ini_auto(cx);
                                })),
                        )
                        .child(
                            div()
                                .id("empty-retry-poll")
                                .px(px(12.0))
                                .py(px(7.0))
                                .bg(theme.bg_surface_color())
                                .border_1()
                                .border_color(theme.border_subtle_color())
                                .rounded(px(7.0))
                                .cursor_pointer()
                                .text_size(px(12.0))
                                .text_color(theme.text_primary_color())
                                .child(if is_manual_disc {
                                    tr(lang, "Reconnect", "重新连接")
                                } else {
                                    tr(lang, "Retry", "重试")
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if is_manual_disc {
                                        this.reconnect_server(cx);
                                    } else {
                                        this.trigger_poll(cx);
                                    }
                                })),
                        ),
                );
                div()
                    .flex_1()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(card)
                    .into_any_element()
            } else {
                div()
                    .flex_1()
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(12.0))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .text_color(theme.text_muted_color())
                            .child(tr(lang, "No matching torrents", "没有符合条件的种子")),
                    )
                    .child(
                        div()
                            .id("add-torrent-empty-state")
                            .px(px(14.0))
                            .py(px(7.0))
                            .bg(theme.accent_primary_color())
                            .rounded(px(7.0))
                            .cursor_pointer()
                            .text_size(px(12.0))
                            .text_color(theme.text_on_accent_color())
                            .child(tr(lang, "+ Add Torrent", "+ 添加种子"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_add_modal(cx);
                            })),
                    )
                    .into_any_element()
            }
        } else {
            let cols_for_rows = visible_cols;
            let list_for_rows = filtered_list.clone();
            uniform_list(
                "torrent-list",
                row_count,
                cx.processor(move |this, range: std::ops::Range<usize>, _window, cx| {
                    let theme = this.theme();
                    let lang = this.lang();
                    let end = range.end.min(list_for_rows.len());
                    let start = range.start.min(end);
                    let visible = &list_for_rows[start..end];

                    let mut rows = Vec::with_capacity(visible.len());
                    for (offset, t) in visible.iter().enumerate() {
                        let row_idx = start + offset;
                        let selected = this.state.is_selected(t.id);
                        let click_id = t.id;
                        let status_color = theme.status_color(t.status);

                        let mut row = div()
                            .id(("torrent-row", row_idx))
                            .relative()
                            .h(px(38.0))
                            .w_full()
                            .px(px(14.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .border_b_1()
                            .border_color(theme.border_subtle_color().alpha(0.45))
                            .cursor_pointer()
                            .text_size(px(12.5))
                            .text_color(theme.text_primary_color());

                        if selected {
                            row = row.bg(theme.bg_row_selected_color()).child(
                                div()
                                    .absolute()
                                    .left(px(0.0))
                                    .top(px(4.0))
                                    .bottom(px(4.0))
                                    .w(px(2.5))
                                    .rounded_full()
                                    .bg(theme.accent_primary_color()),
                            );
                        } else {
                            row = row.hover(|s| s.bg(theme.bg_row_hover_color()));
                        }

                        row = row
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                                    let ctrl = ev.modifiers.control;
                                    let shift = ev.modifiers.shift;
                                    let now = std::time::Instant::now();
                                    let is_double = !ctrl
                                        && !shift
                                        && this.last_click_torrent.is_some_and(
                                            |(prev_id, prev_t)| {
                                                prev_id == click_id
                                                    && now.duration_since(prev_t).as_millis() <= 350
                                            },
                                        );
                                    this.select_torrent_with_mods(click_id, ctrl, shift, cx);
                                    if is_double {
                                        this.last_click_torrent = None;
                                        this.toggle_start_stop_selected(cx);
                                    } else {
                                        this.last_click_torrent = Some((click_id, now));
                                    }
                                }),
                            )
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                                    if !this.state.is_selected(click_id) {
                                        this.select_torrent(click_id, cx);
                                    } else {
                                        this.state.selected_torrent_id = Some(click_id);
                                    }
                                    this.close_all_popups();
                                    this.context_menu = Some((click_id, ev.position));
                                    cx.notify();
                                }),
                            );

                        for col_cfg in &cols_for_rows {
                            let cell: AnyElement = match col_cfg.id {
                                SortColumn::Name => {
                                    let icon_el = render_status_icon(
                                        StatusIconKind::from_status(t.status),
                                        &theme,
                                        &mut this.icon_cache,
                                        cx,
                                    );
                                    div()
                                        .flex_1()
                                        .min_w(px(210.0))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(9.0))
                                        .overflow_hidden()
                                        .child(icon_el)
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .text_ellipsis()
                                                .child(t.name.clone()),
                                        )
                                        .into_any_element()
                                }
                                SortColumn::Size => div()
                                    .w(px(col_cfg.width))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .whitespace_nowrap()
                                    .font_family(MONO_FONT_FAMILY)
                                    .text_size(px(12.0))
                                    .text_color(theme.text_primary_color())
                                    .child(format_size_smart(t.total_size))
                                    .into_any_element(),
                                SortColumn::Progress => div()
                                    .w(px(col_cfg.width))
                                    .pr(px(8.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(div().flex_1().child(progress_bar(
                                        t.percent_done,
                                        status_color,
                                        &theme,
                                        6.0,
                                    )))
                                    .child(
                                        div()
                                            .w(px(38.0))
                                            .flex_shrink_0()
                                            .flex()
                                            .justify_end()
                                            .whitespace_nowrap()
                                            .font_family(MONO_FONT_FAMILY)
                                            .text_size(px(11.5))
                                            .text_color(status_color)
                                            .child(format_percent_compact(t.percent_done)),
                                    )
                                    .into_any_element(),
                                SortColumn::Status => {
                                    let status_txt = match lang {
                                        UiLanguage::English => t.status.label_en(),
                                        UiLanguage::Chinese => t.status.label_zh(),
                                    };
                                    div()
                                        .w(px(col_cfg.width))
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .whitespace_nowrap()
                                        .text_size(px(12.0))
                                        .text_color(theme.text_primary_color())
                                        .child(status_txt)
                                        .into_any_element()
                                }
                                SortColumn::Seeds => {
                                    let seeds_str = if t.seeders_total >= 0 {
                                        format!("{} ({})", t.peers_sending_to_us, t.seeders_total)
                                    } else {
                                        format!("{}", t.peers_sending_to_us)
                                    };
                                    div()
                                        .w(px(col_cfg.width))
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .justify_end()
                                        .whitespace_nowrap()
                                        .font_family(MONO_FONT_FAMILY)
                                        .text_size(px(12.0))
                                        .text_color(theme.text_primary_color())
                                        .child(seeds_str)
                                        .into_any_element()
                                }
                                SortColumn::Peers => {
                                    let peers_str = if t.leechers_total >= 0 {
                                        format!(
                                            "{} ({})",
                                            t.peers_getting_from_us, t.leechers_total
                                        )
                                    } else {
                                        format!("{}", t.peers_getting_from_us)
                                    };
                                    div()
                                        .w(px(col_cfg.width))
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .justify_end()
                                        .whitespace_nowrap()
                                        .font_family(MONO_FONT_FAMILY)
                                        .text_size(px(12.0))
                                        .text_color(theme.text_primary_color())
                                        .child(peers_str)
                                        .into_any_element()
                                }
                                SortColumn::DownloadSpeed => div()
                                    .w(px(col_cfg.width))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .whitespace_nowrap()
                                    .font_family(MONO_FONT_FAMILY)
                                    .text_size(px(12.0))
                                    .text_color(if t.rate_download > 0 {
                                        theme.status_downloading_color()
                                    } else {
                                        theme.text_muted_color()
                                    })
                                    .child(format_speed_table(t.rate_download))
                                    .into_any_element(),
                                SortColumn::UploadSpeed => div()
                                    .w(px(col_cfg.width))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .whitespace_nowrap()
                                    .font_family(MONO_FONT_FAMILY)
                                    .text_size(px(12.0))
                                    .text_color(if t.rate_upload > 0 {
                                        theme.status_seeding_color()
                                    } else {
                                        theme.text_muted_color()
                                    })
                                    .child(format_speed_table(t.rate_upload))
                                    .into_any_element(),
                                SortColumn::Eta => div()
                                    .w(px(col_cfg.width))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .whitespace_nowrap()
                                    .font_family(MONO_FONT_FAMILY)
                                    .text_size(px(12.0))
                                    .text_color(theme.text_muted_color())
                                    .child(format_eta(t.eta_seconds))
                                    .into_any_element(),
                                SortColumn::Ratio => div()
                                    .w(px(col_cfg.width))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .whitespace_nowrap()
                                    .font_family(MONO_FONT_FAMILY)
                                    .text_size(px(12.0))
                                    .text_color(theme.text_primary_color())
                                    .child(format_ratio(t.upload_ratio))
                                    .into_any_element(),
                                SortColumn::Uploaded => div()
                                    .w(px(col_cfg.width))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .whitespace_nowrap()
                                    .font_family(MONO_FONT_FAMILY)
                                    .text_size(px(12.0))
                                    .text_color(theme.text_primary_color())
                                    .child(format_size_smart(t.uploaded_ever))
                                    .into_any_element(),
                                SortColumn::Downloaded => div()
                                    .w(px(col_cfg.width))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .whitespace_nowrap()
                                    .font_family(MONO_FONT_FAMILY)
                                    .text_size(px(12.0))
                                    .text_color(theme.text_primary_color())
                                    .child(format_size_smart(t.downloaded_ever))
                                    .into_any_element(),
                                SortColumn::SizeLeft => div()
                                    .w(px(col_cfg.width))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .whitespace_nowrap()
                                    .font_family(MONO_FONT_FAMILY)
                                    .text_size(px(12.0))
                                    .text_color(theme.text_muted_color())
                                    .child(format_size_smart(t.left_until_done))
                                    .into_any_element(),
                                SortColumn::QueuePosition => div()
                                    .w(px(col_cfg.width))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .whitespace_nowrap()
                                    .font_family(MONO_FONT_FAMILY)
                                    .text_size(px(12.0))
                                    .text_color(theme.text_muted_color())
                                    .child(format!("{}", t.queue_position + 1))
                                    .into_any_element(),
                                SortColumn::AddedDate => div()
                                    .w(px(col_cfg.width))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .whitespace_nowrap()
                                    .font_family(MONO_FONT_FAMILY)
                                    .text_size(px(11.5))
                                    .text_color(theme.text_muted_color())
                                    .child(format_timestamp(t.added_date))
                                    .into_any_element(),
                                SortColumn::DoneDate => div()
                                    .w(px(col_cfg.width))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .whitespace_nowrap()
                                    .font_family(MONO_FONT_FAMILY)
                                    .text_size(px(11.5))
                                    .text_color(theme.text_muted_color())
                                    .child(format_timestamp(t.done_date))
                                    .into_any_element(),
                                SortColumn::Tracker => div()
                                    .w(px(col_cfg.width))
                                    .flex_shrink_0()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .text_size(px(12.0))
                                    .text_color(theme.text_muted_color())
                                    .child(t.primary_tracker.clone())
                                    .into_any_element(),
                                SortColumn::SavePath => div()
                                    .w(px(col_cfg.width))
                                    .flex_shrink_0()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .font_family(MONO_FONT_FAMILY)
                                    .text_size(px(11.5))
                                    .text_color(theme.text_muted_color())
                                    .child(t.download_dir.clone())
                                    .into_any_element(),
                                SortColumn::Labels => div()
                                    .w(px(col_cfg.width))
                                    .flex_shrink_0()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .text_size(px(11.5))
                                    .text_color(theme.accent_primary_color())
                                    .child(t.labels.join(", "))
                                    .into_any_element(),
                            };
                            row = row.child(cell);
                        }

                        rows.push(row);
                    }
                    rows
                }),
            )
            .track_scroll(&self.list_scroll_handle)
            .flex_1()
            .w_full()
            .into_any_element()
        };

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .bg(theme.bg_surface_color())
            .border_1()
            .border_color(theme.border_subtle_color())
            .rounded(px(10.0))
            .overflow_hidden()
            .child(header_bar)
            .child(body)
    }
}
