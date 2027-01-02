use std::f32::consts::{FRAC_PI_2, TAU};

use app_state::format::format_speed_table;
use core_model::{StatusFilter, UiLanguage};
use gpui::prelude::*;
use gpui::{Context, IntoElement, PathBuilder, canvas, div, point, px};

use ui_kit::{
    gpui_ext::{MONO_FONT_FAMILY, ThemeTokensExt, UiIcon, render_ui_icon, sidebar_section_title},
    theme::ThemeTokens,
};

use crate::i18n::tr;
use crate::{DEFAULT_SIDEBAR_WIDTH, TransguiWindow};

impl TransguiWindow {
    pub(crate) fn render_sidebar(
        &mut self,
        theme: &ThemeTokens,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let show_folders = self.state.config.show_folder_grouping;
        let show_trackers = self.state.config.show_tracker_grouping;
        let show_labels = self.state.config.show_label_grouping;

        let badge = |count: usize, active: bool, theme: &ThemeTokens| {
            div()
                .flex_shrink_0()
                .font_family(MONO_FONT_FAMILY)
                .text_size(px(12.0))
                .font_weight(if active {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::NORMAL
                })
                .text_color(if active {
                    theme.text_primary_color()
                } else {
                    theme.text_muted_color()
                })
                .child(format!("{}", count))
        };

        let status_chev = render_ui_icon(
            if self.status_section_open {
                UiIcon::ChevronDown
            } else {
                UiIcon::ChevronRight
            },
            theme.text_muted,
            12.0,
            &mut self.icon_cache,
            cx,
        );

        let no_group_filter = self.state.folder_filter.is_none()
            && self.state.tracker_filter.is_none()
            && self.state.label_filter.is_none();

        let mut status_rows = Vec::new();
        if self.status_section_open {
            for (idx, (filter, count)) in self.state.status_counts().into_iter().enumerate() {
                let active = no_group_filter && self.state.status_filter == filter;
                let (icon_kind, icon_hex) = match filter {
                    StatusFilter::All => (UiIcon::GridAll, if active { theme.text_primary } else { theme.text_muted }),
                    StatusFilter::Downloading => (UiIcon::ArrowDown, if active { theme.status_downloading } else { theme.text_muted }),
                    StatusFilter::Seeding => (UiIcon::ArrowUp, if active { theme.status_seeding } else { theme.text_muted }),
                    StatusFilter::Active => (UiIcon::ArrowsActive, if active { theme.text_primary } else { theme.text_muted }),
                    StatusFilter::Idle => (UiIcon::PauseIdle, if active { theme.text_primary } else { theme.text_muted }),
                    StatusFilter::Stopped => (UiIcon::StopSquare, if active { theme.text_primary } else { theme.text_muted }),
                    StatusFilter::Error => (UiIcon::AlertTriangle, if count > 0 || active { theme.status_error } else { theme.text_muted }),
                };

                let label = match lang {
                    UiLanguage::English => filter.label_en(),
                    UiLanguage::Chinese => filter.label_zh(),
                };
                let icon_el = render_ui_icon(icon_kind, icon_hex, 14.0, &mut self.icon_cache, cx);
                let mut row = div()
                    .id(("status-filter", idx))
                    .h(px(36.0))
                    .px(px(12.0))
                    .rounded(px(11.0))
                    .bg(theme.bg_surface_color())
                    .border_1()
                    .border_color(if active {
                        theme.status_seeding_color().alpha(0.55)
                    } else {
                        theme.border_subtle_color()
                    })
                    .shadow_sm()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .cursor_pointer()
                    .text_size(px(12.5))
                    .text_color(if active {
                        theme.text_primary_color()
                    } else {
                        theme.text_primary_color().alpha(0.82)
                    });
                if active {
                    row = row.font_weight(gpui::FontWeight::SEMIBOLD);
                } else {
                    row = row.hover(|s| s.border_color(theme.accent_primary_color().alpha(0.45)));
                }
                row = row
                    .child(
                        div()
                            .size(px(22.0))
                            .rounded(px(6.0))
                            .bg(theme.bg_elevated_color())
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_shrink_0()
                            .child(icon_el),
                    )
                    .child(div().flex_1().child(label))
                    .child(badge(count, active, theme))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.status_filter = filter;
                        this.state.folder_filter = None;
                        this.state.tracker_filter = None;
                        this.state.label_filter = None;
                        this.sync_selection_after_filter(cx);
                    }));
                status_rows.push(row);
            }
        }


        let (down_bps, up_bps) = self.state.total_speeds();
        let peak_bps = self
            .speed_history
            .iter()
            .map(|(d, u)| d.saturating_add(*u))
            .max()
            .unwrap_or(0)
            .max(1024 * 1024);
        let dial_ratio = if self.state.connected {
            (((down_bps.saturating_add(up_bps)) as f32) / (peak_bps as f32)).clamp(0.16, 0.96)
        } else {
            0.0
        };
        let main_speed_str = if down_bps > 0 {
            format_speed_table(down_bps)
        } else if up_bps > 0 {
            format_speed_table(up_bps)
        } else {
            "0 KB/s".to_string()
        };
        let sub_speed_str = format!(
            "↑ {} · {}",
            if up_bps > 0 {
                format_speed_table(up_bps)
            } else {
                "0 KB/s".to_string()
            },
            self.state.torrents.len()
        );
        let tick_color = theme.border_subtle_color();
        let track_color = theme.progress_track_color();
        // 图2风格：仪表盘圆弧始终使用深松绿
        let arc_color = theme.status_seeding_color();
        let knob_fill = theme.bg_surface_color();

        let dial_canvas = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let cx_f = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
                let cy_f = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;

                // 36 fine radial tick marks around outer circumference
                let mut ticks = PathBuilder::stroke(px(1.1));
                for i in 0..36 {
                    let a = (i as f32) * (TAU / 36.0);
                    let (sin_a, cos_a) = a.sin_cos();
                    let r_in = if i % 3 == 0 { 60.0 } else { 63.0 };
                    let r_out = 68.5;
                    ticks.move_to(point(px(cx_f + cos_a * r_in), px(cy_f + sin_a * r_in)));
                    ticks.line_to(point(px(cx_f + cos_a * r_out), px(cy_f + sin_a * r_out)));
                }
                if let Ok(path) = ticks.build() {
                    window.paint_path(path, tick_color);
                }

                // Full track ring
                let r_ring = 52.5;
                let mut track = PathBuilder::stroke(px(6.5));
                for i in 0..=48 {
                    let a = -FRAC_PI_2 + (i as f32 / 48.0) * TAU;
                    let pt = point(px(cx_f + a.cos() * r_ring), px(cy_f + a.sin() * r_ring));
                    if i == 0 {
                        track.move_to(pt);
                    } else {
                        track.line_to(pt);
                    }
                }
                if let Ok(path) = track.build() {
                    window.paint_path(path, track_color);
                }

                // Active progress arc + hollow ring knob
                if dial_ratio > 0.01 {
                    let segs = 40usize;
                    let sweep = dial_ratio * TAU;
                    let mut arc = PathBuilder::stroke(px(6.5));
                    for i in 0..=segs {
                        let a = -FRAC_PI_2 + (i as f32 / segs as f32) * sweep;
                        let pt = point(px(cx_f + a.cos() * r_ring), px(cy_f + a.sin() * r_ring));
                        if i == 0 {
                            arc.move_to(pt);
                        } else {
                            arc.line_to(pt);
                        }
                    }
                    if let Ok(path) = arc.build() {
                        window.paint_path(path, arc_color);
                    }

                    let end_a = -FRAC_PI_2 + sweep;
                    let kx = cx_f + end_a.cos() * r_ring;
                    let ky = cy_f + end_a.sin() * r_ring;
                    let kr = 5.5;
                    let mut fill_b = PathBuilder::fill();
                    let mut ring_b = PathBuilder::stroke(px(2.2));
                    for i in 0..=16 {
                        let a = (i as f32 / 16.0) * TAU;
                        let pt = point(px(kx + a.cos() * kr), px(ky + a.sin() * kr));
                        if i == 0 {
                            fill_b.move_to(pt);
                            ring_b.move_to(pt);
                        } else {
                            fill_b.line_to(pt);
                            ring_b.line_to(pt);
                        }
                    }
                    if let Ok(path) = fill_b.build() {
                        window.paint_path(path, knob_fill);
                    }
                    if let Ok(path) = ring_b.build() {
                        window.paint_path(path, arc_color);
                    }
                }
            },
        )
        .absolute()
        .inset_0()
        .size_full();

        let dial_card = div()
            .id("sidebar-speed-dial")
            .h(px(168.0))
            .w_full()
            .flex_shrink_0()
            .relative()
            .rounded(px(16.0))
            .bg(theme.bg_surface_color())
            .border_1()
            .border_color(theme.border_subtle_color())
            .shadow_sm()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(dial_canvas)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_size(px(20.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary_color())
                            .child(main_speed_str),
                    )
                    .child(
                        div()
                            .text_size(px(10.0))
                            .text_color(theme.text_muted_color())
                            .child(sub_speed_str),
                    ),
            );

        let profile_name = self.state.active_profile().name;
        let is_connecting = !self.state.manually_disconnected
            && !self.state.connected
            && self.is_polling
            && self.consecutive_poll_errors == 0;
        let conn_dot_color = if self.state.connected {
            theme.status_seeding_color()
        } else if is_connecting {
            theme.accent_primary_color()
        } else if self.state.manually_disconnected {
            theme.text_muted_color()
        } else {
            theme.status_error_color()
        };
        let srv_chev = render_ui_icon(
            UiIcon::ChevronDown,
            theme.text_muted,
            12.0,
            &mut self.icon_cache,
            cx,
        );
        // 左侧速度表盘上方的独立矩形服务器卡片（切换服务器 + 添加服务器按钮）
        let server_card = div()
            .id("sidebar-server-card")
            .h(px(42.0))
            .w_full()
            .flex_shrink_0()
            .rounded(px(13.0))
            .bg(theme.bg_surface_color())
            .border_1()
            .border_color(if self.server_menu_open {
                theme.accent_primary_color()
            } else {
                theme.border_subtle_color()
            })
            .shadow_sm()
            .px(px(10.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(6.0))
            .child(
                div()
                    .id("btn-server-menu")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .cursor_pointer()
                    .child(
                        div()
                            .size(px(14.0))
                            .rounded_full()
                            .flex_shrink_0()
                            .bg(conn_dot_color.alpha(0.18))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .size(px(8.0))
                                    .rounded_full()
                                    .bg(conn_dot_color),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(px(12.5))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(theme.text_primary_color())
                            .child(profile_name),
                    )
                    .child(srv_chev)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let was = this.server_menu_open;
                        this.close_all_popups();
                        this.server_menu_open = !was;
                        cx.notify();
                    })),
            );
        // 速度表盘下方的深色快捷操作栏（保持原位：+ / 开始 / 暂停 / 目录 / 校验）
        let dock_bg = if theme.is_dark {
            theme.bg_elevated_color()
        } else {
            theme.text_primary_color()
        };
        let dock_btn_bg = if theme.is_dark {
            theme.bg_surface_color()
        } else {
            theme.bg_surface_color().alpha(0.14)
        };
        let dock_btn_hover = if theme.is_dark {
            theme.bg_row_hover_color()
        } else {
            theme.bg_surface_color().alpha(0.24)
        };
        let dock_icon_hex = if theme.is_dark { theme.text_primary } else { theme.bg_surface };

        let dock_add_icon = render_ui_icon(UiIcon::Plus, if theme.is_dark { theme.text_primary } else { theme.bg_surface }, 16.0, &mut self.icon_cache, cx);
        let dock_play_icon =
            render_ui_icon(UiIcon::Play, dock_icon_hex, 15.0, &mut self.icon_cache, cx);
        let dock_pause_icon =
            render_ui_icon(UiIcon::Pause, dock_icon_hex, 15.0, &mut self.icon_cache, cx);
        let dock_folder_icon =
            render_ui_icon(UiIcon::Folder, dock_icon_hex, 15.0, &mut self.icon_cache, cx);
        let dock_verify_icon =
            render_ui_icon(UiIcon::Check, dock_icon_hex, 15.0, &mut self.icon_cache, cx);

        let dock_card = div()
            .id("sidebar-action-dock")
            .h(px(48.0))
            .w_full()
            .flex_shrink_0()
            .rounded(px(14.0))
            .bg(dock_bg)
            .px(px(6.0))
            .shadow_sm()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(5.0))
            .child(
                div()
                    .id("dock-btn-add")
                    .flex_1()
                    .h(px(36.0))
                    .rounded(px(9.0))
                    .bg(theme.accent_primary_color())
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.9))
                    .child(dock_add_icon)
                    .on_click(cx.listener(|this, _, _, cx| this.open_add_modal(cx))),
            )
            .child(
                div()
                    .id("dock-btn-start")
                    .flex_1()
                    .h(px(36.0))
                    .rounded(px(9.0))
                    .bg(dock_btn_bg)
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(dock_btn_hover))
                    .child(dock_play_icon)
                    .on_click(cx.listener(|this, _, _, cx| this.start_selected(cx))),
            )
            .child(
                div()
                    .id("dock-btn-pause")
                    .flex_1()
                    .h(px(36.0))
                    .rounded(px(9.0))
                    .bg(dock_btn_bg)
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(dock_btn_hover))
                    .child(dock_pause_icon)
                    .on_click(cx.listener(|this, _, _, cx| this.stop_selected(cx))),
            )
            .child(
                div()
                    .id("dock-btn-folder")
                    .flex_1()
                    .h(px(36.0))
                    .rounded(px(9.0))
                    .bg(dock_btn_bg)
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(dock_btn_hover))
                    .child(dock_folder_icon)
                    .on_click(cx.listener(|this, _, _, cx| this.open_containing_folder(cx))),
            )
            .child(
                div()
                    .id("dock-btn-verify")
                    .flex_1()
                    .h(px(36.0))
                    .rounded(px(9.0))
                    .bg(dock_btn_bg)
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(dock_btn_hover))
                    .child(dock_verify_icon)
                    .on_click(cx.listener(|this, _, _, cx| this.verify_selected(cx))),
            );

        let mut sidebar = div()
            .id("sidebar")
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .id("sidebar-hdr-status")
                    .px(px(6.0))
                    .pt(px(2.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.status_section_open = !this.status_section_open;
                        cx.notify();
                    }))
                    .child(sidebar_section_title(tr(lang, "STATUS", "状态"), theme))
                    .child(status_chev),
            )
            .child(div().flex().flex_col().gap(px(6.0)).children(status_rows));

        if show_folders {
            let folder_chev = render_ui_icon(
                if self.folder_section_open {
                    UiIcon::ChevronDown
                } else {
                    UiIcon::ChevronRight
                },
                theme.text_muted,
                12.0,
                &mut self.icon_cache,
                cx,
            );
            let mut folder_rows = Vec::new();
            if self.folder_section_open {
                for (idx, (full_path, leaf_name, count)) in
                    self.state.folder_groups().into_iter().enumerate()
                {
                    let active = self.state.folder_filter.as_deref() == Some(full_path.as_str());
                    let folder_icon = render_ui_icon(
                        UiIcon::Folder,
                        if active {
                            theme.accent_primary
                        } else {
                            theme.text_muted
                        },
                        14.0,
                        &mut self.icon_cache,
                        cx,
                    );
                    let full_for_click = full_path.clone();
                    let mut row = div()
                        .id(("folder-filter", idx))
                        .h(px(36.0))
                        .px(px(12.0))
                        .rounded(px(11.0))
                        .bg(theme.bg_surface_color())
                        .border_1()
                        .border_color(if active {
                            theme.status_seeding_color().alpha(0.55)
                        } else {
                            theme.border_subtle_color()
                        })
                        .shadow_sm()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .cursor_pointer()
                        .text_size(px(12.5))
                        .text_color(if active {
                            theme.text_primary_color()
                        } else {
                            theme.text_primary_color().alpha(0.82)
                        });
                    if active {
                        row = row.font_weight(gpui::FontWeight::SEMIBOLD);
                    } else {
                        row = row.hover(|s| s.border_color(theme.accent_primary_color().alpha(0.45)));
                    }
                    row = row
                        .child(
                            div()
                                .size(px(22.0))
                                .rounded(px(6.0))
                                .bg(theme.bg_elevated_color())
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_shrink_0()
                                .child(folder_icon),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(leaf_name),
                        )
                        .child(badge(count, active, theme))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.state.folder_filter.as_deref() == Some(full_for_click.as_str())
                            {
                                this.state.folder_filter = None;
                            } else {
                                this.state.status_filter = StatusFilter::All;
                                this.state.folder_filter = Some(full_for_click.clone());
                                this.state.tracker_filter = None;
                                this.state.label_filter = None;
                            }
                            this.sync_selection_after_filter(cx);
                        }));
                    folder_rows.push(row);
                }
            }
            sidebar = sidebar
                .child(
                    div()
                        .id("sidebar-hdr-folders")
                        .px(px(6.0))
                        .pt(px(6.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.folder_section_open = !this.folder_section_open;
                            cx.notify();
                        }))
                        .child(sidebar_section_title(
                            tr(lang, "FOLDER GROUPS", "目录分组"),
                            theme,
                        ))
                        .child(folder_chev),
                )
                .child(div().flex().flex_col().gap(px(6.0)).children(folder_rows));
        }

        if show_trackers {
            let tracker_chev = render_ui_icon(
                if self.tracker_section_open {
                    UiIcon::ChevronDown
                } else {
                    UiIcon::ChevronRight
                },
                theme.text_muted,
                12.0,
                &mut self.icon_cache,
                cx,
            );
            let mut tracker_rows = Vec::new();
            if self.tracker_section_open {
                for (idx, (tracker, count)) in self.state.tracker_groups().into_iter().enumerate() {
                    let active = self.state.tracker_filter.as_deref() == Some(tracker.as_str());
                    let tracker_for_click = tracker.clone();
                    let globe_icon = render_ui_icon(
                        UiIcon::Globe,
                        if active {
                            theme.accent_primary
                        } else {
                            theme.text_muted
                        },
                        13.0,
                        &mut self.icon_cache,
                        cx,
                    );
                    let mut row = div()
                        .id(("tracker-filter", idx))
                        .h(px(36.0))
                        .px(px(12.0))
                        .rounded(px(11.0))
                        .bg(theme.bg_surface_color())
                        .border_1()
                        .border_color(if active {
                            theme.status_seeding_color().alpha(0.55)
                        } else {
                            theme.border_subtle_color()
                        })
                        .shadow_sm()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .cursor_pointer()
                        .text_size(px(12.0))
                        .text_color(if active {
                            theme.text_primary_color()
                        } else {
                            theme.text_primary_color().alpha(0.82)
                        });
                    if active {
                        row = row.font_weight(gpui::FontWeight::SEMIBOLD);
                    } else {
                        row = row.hover(|s| s.border_color(theme.accent_primary_color().alpha(0.45)));
                    }
                    row = row
                        .child(
                            div()
                                .size(px(22.0))
                                .rounded(px(6.0))
                                .bg(theme.bg_elevated_color())
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_shrink_0()
                                .child(globe_icon),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(tracker),
                        )
                        .child(badge(count, active, theme))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.state.tracker_filter.as_deref()
                                == Some(tracker_for_click.as_str())
                            {
                                this.state.tracker_filter = None;
                            } else {
                                this.state.status_filter = StatusFilter::All;
                                this.state.folder_filter = None;
                                this.state.tracker_filter = Some(tracker_for_click.clone());
                                this.state.label_filter = None;
                            }
                            this.sync_selection_after_filter(cx);
                        }));
                    tracker_rows.push(row);
                }
            }
            sidebar = sidebar
                .child(
                    div()
                        .id("sidebar-hdr-trackers")
                        .px(px(6.0))
                        .pt(px(6.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.tracker_section_open = !this.tracker_section_open;
                            cx.notify();
                        }))
                        .child(sidebar_section_title(tr(lang, "TRACKERS", "TRACKERS"), theme))
                        .child(tracker_chev),
                )
                .child(div().flex().flex_col().gap(px(6.0)).children(tracker_rows));
        }

        // LABELS（Transmission 3+/4.1.5 原生标签分组：有标签时自动显示，无标签时保持与设计稿一致）
        let label_groups = self.state.label_groups();
        if show_labels && !label_groups.is_empty() {
            let label_chev = render_ui_icon(
                if self.label_section_open {
                    UiIcon::ChevronDown
                } else {
                    UiIcon::ChevronRight
                },
                theme.text_muted,
                12.0,
                &mut self.icon_cache,
                cx,
            );
            let mut label_rows = Vec::new();
            if self.label_section_open {
                for (idx, (lbl, count)) in label_groups.into_iter().enumerate() {
                    let active = self.state.label_filter.as_deref() == Some(lbl.as_str());
                    let lbl_click = lbl.clone();
                    let mut row = div()
                        .id(("label-filter", idx))
                        .h(px(36.0))
                        .px(px(12.0))
                        .rounded(px(11.0))
                        .bg(theme.bg_surface_color())
                        .border_1()
                        .border_color(if active {
                            theme.status_seeding_color().alpha(0.55)
                        } else {
                            theme.border_subtle_color()
                        })
                        .shadow_sm()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .cursor_pointer()
                        .text_size(px(12.0))
                        .text_color(if active {
                            theme.text_primary_color()
                        } else {
                            theme.text_primary_color().alpha(0.82)
                        });
                    if active {
                        row = row.font_weight(gpui::FontWeight::SEMIBOLD);
                    } else {
                        row = row.hover(|s| s.border_color(theme.accent_primary_color().alpha(0.45)));
                    }
                    row = row
                        .child(
                            div()
                                .size(px(22.0))
                                .rounded(px(6.0))
                                .bg(theme.bg_elevated_color())
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_shrink_0()
                                .text_size(px(11.0))
                                .text_color(if active {
                                    theme.accent_primary_color()
                                } else {
                                    theme.text_muted_color()
                                })
                                .child("#"),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(lbl),
                        )
                        .child(badge(count, active, theme))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.state.label_filter.as_deref() == Some(lbl_click.as_str()) {
                                this.state.label_filter = None;
                            } else {
                                this.state.status_filter = StatusFilter::All;
                                this.state.folder_filter = None;
                                this.state.tracker_filter = None;
                                this.state.label_filter = Some(lbl_click.clone());
                            }
                            this.sync_selection_after_filter(cx);
                        }));
                    label_rows.push(row);
                }
            }
            sidebar = sidebar
                .child(
                    div()
                        .id("sidebar-hdr-labels")
                        .px(px(6.0))
                        .pt(px(6.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.label_section_open = !this.label_section_open;
                            cx.notify();
                        }))
                        .child(sidebar_section_title(tr(lang, "LABELS", "标签"), theme))
                        .child(label_chev),
                )
                .child(div().flex().flex_col().gap(px(6.0)).children(label_rows));
        }

        div()
            .w(px(DEFAULT_SIDEBAR_WIDTH))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(server_card)
            .child(dial_card)
            .child(dock_card)
            .child(sidebar)
    }
}
