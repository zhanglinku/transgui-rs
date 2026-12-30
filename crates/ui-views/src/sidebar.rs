use core_model::{StatusFilter, UiLanguage};
use gpui::prelude::*;
use gpui::{Context, IntoElement, div, px};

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

        let badge = |count: usize, fill: Option<gpui::Rgba>, theme: &ThemeTokens| {
            let mut pill = div()
                .min_w(px(24.0))
                .h(px(19.0))
                .px(px(7.0))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .font_family(MONO_FONT_FAMILY)
                .text_size(px(10.5))
                .font_weight(gpui::FontWeight::SEMIBOLD);
            if let Some(bg) = fill {
                pill = pill.bg(bg).text_color(theme.badge_text_color());
            } else {
                pill = pill
                    .bg(theme.bg_elevated_color())
                    .text_color(theme.text_muted_color());
            }
            pill.child(format!("{}", count))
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
                let (icon_kind, icon_hex, badge_fill) = match filter {
                    StatusFilter::All => (
                        UiIcon::GridAll,
                        if active {
                            theme.text_primary
                        } else {
                            theme.text_muted
                        },
                        None,
                    ),
                    StatusFilter::Downloading => (
                        UiIcon::ArrowDown,
                        theme.status_downloading,
                        if count > 0 {
                            Some(theme.status_downloading_color())
                        } else {
                            None
                        },
                    ),
                    StatusFilter::Seeding => (
                        UiIcon::ArrowUp,
                        theme.status_seeding,
                        if count > 0 {
                            Some(theme.status_seeding_color())
                        } else {
                            None
                        },
                    ),
                    StatusFilter::Active => (UiIcon::ArrowsActive, theme.text_muted, None),
                    StatusFilter::Idle => (UiIcon::PauseIdle, theme.text_muted, None),
                    StatusFilter::Stopped => (UiIcon::StopSquare, theme.text_muted, None),
                    StatusFilter::Error => (
                        UiIcon::AlertTriangle,
                        theme.status_error,
                        if count > 0 {
                            Some(theme.status_error_color())
                        } else {
                            None
                        },
                    ),
                };

                let label = match lang {
                    UiLanguage::English => filter.label_en(),
                    UiLanguage::Chinese => filter.label_zh(),
                };
                let icon_el = render_ui_icon(icon_kind, icon_hex, 14.0, &mut self.icon_cache, cx);
                let mut row = div()
                    .id(("status-filter", idx))
                    .h(px(28.0))
                    .px(px(10.0))
                    .rounded(px(7.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(9.0))
                    .cursor_pointer()
                    .text_size(px(12.5))
                    .text_color(if active {
                        theme.text_primary_color()
                    } else {
                        theme.text_muted_color()
                    });
                if active {
                    row = row
                        .bg(theme.bg_row_selected_color())
                        .font_weight(gpui::FontWeight::MEDIUM);
                } else {
                    row = row.hover(|s| {
                        s.bg(theme.bg_row_hover_color())
                            .text_color(theme.text_primary_color())
                    });
                }
                row = row
                    .child(icon_el)
                    .child(div().flex_1().child(label))
                    .child(badge(count, badge_fill, theme))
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

        let section_sep = || {
            div()
                .h(px(1.0))
                .w_full()
                .my(px(6.0))
                .bg(theme.border_subtle_color().alpha(0.7))
        };

        let mut sidebar = div()
            .id("sidebar")
            .w(px(DEFAULT_SIDEBAR_WIDTH))
            .flex_shrink_0()
            .h_full()
            .bg(theme.bg_surface_color())
            .border_1()
            .border_color(theme.border_subtle_color())
            .rounded(px(10.0))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .p(px(10.0))
            .gap(px(2.0))
            .child(
                div()
                    .id("sidebar-hdr-status")
                    .px(px(8.0))
                    .py(px(5.0))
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
            .child(div().flex().flex_col().gap(px(2.0)).children(status_rows));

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
                        .h(px(28.0))
                        .px(px(10.0))
                        .rounded(px(7.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(9.0))
                        .cursor_pointer()
                        .text_size(px(12.5))
                        .text_color(if active {
                            theme.text_primary_color()
                        } else {
                            theme.text_muted_color()
                        });
                    if active {
                        row = row
                            .bg(theme.bg_row_selected_color())
                            .font_weight(gpui::FontWeight::MEDIUM);
                    } else {
                        row = row.hover(|s| {
                            s.bg(theme.bg_row_hover_color())
                                .text_color(theme.text_primary_color())
                        });
                    }
                    row = row
                        .child(folder_icon)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(leaf_name),
                        )
                        .child(badge(count, None, theme))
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
                .child(section_sep())
                .child(
                    div()
                        .id("sidebar-hdr-folders")
                        .px(px(8.0))
                        .py(px(5.0))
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
                .child(div().flex().flex_col().gap(px(2.0)).children(folder_rows));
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
                    let mut row = div()
                        .id(("tracker-filter", idx))
                        .h(px(28.0))
                        .px(px(10.0))
                        .rounded(px(7.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(9.0))
                        .cursor_pointer()
                        .text_size(px(12.0))
                        .text_color(if active {
                            theme.text_primary_color()
                        } else {
                            theme.text_muted_color()
                        });
                    if active {
                        row = row
                            .bg(theme.bg_row_selected_color())
                            .font_weight(gpui::FontWeight::MEDIUM);
                    } else {
                        row = row.hover(|s| {
                            s.bg(theme.bg_row_hover_color())
                                .text_color(theme.text_primary_color())
                        });
                    }
                    row = row
                        .child(
                            div()
                                .w(px(14.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_shrink_0()
                                .child(
                                    div()
                                        .size(px(6.5))
                                        .rounded_full()
                                        .bg(if active {
                                            theme.accent_primary_color()
                                        } else {
                                            theme.text_muted_color().alpha(0.7)
                                        }),
                                ),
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
                        .child(badge(count, None, theme))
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
                .child(section_sep())
                .child(
                    div()
                        .id("sidebar-hdr-trackers")
                        .px(px(8.0))
                        .py(px(5.0))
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
                .child(div().flex().flex_col().gap(px(2.0)).children(tracker_rows));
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
                        .h(px(28.0))
                        .px(px(10.0))
                        .rounded(px(7.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(9.0))
                        .cursor_pointer()
                        .text_size(px(12.0))
                        .text_color(if active {
                            theme.text_primary_color()
                        } else {
                            theme.text_muted_color()
                        });
                    if active {
                        row = row
                            .bg(theme.bg_row_selected_color())
                            .font_weight(gpui::FontWeight::MEDIUM);
                    } else {
                        row = row.hover(|s| {
                            s.bg(theme.bg_row_hover_color())
                                .text_color(theme.text_primary_color())
                        });
                    }
                    row = row
                        .child(
                            div()
                                .w(px(14.0))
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
                        .child(badge(count, None, theme))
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
                .child(section_sep())
                .child(
                    div()
                        .id("sidebar-hdr-labels")
                        .px(px(8.0))
                        .py(px(5.0))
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
                .child(div().flex().flex_col().gap(px(2.0)).children(label_rows));
        }

        sidebar
    }
}
