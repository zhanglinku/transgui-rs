use core_model::{DefaultDarkVariant, SkinGroup, ThemeId, UiLanguage};
use gpui::prelude::*;
use gpui::{AnyElement, Context, MouseButton, MouseDownEvent, Stateful, div, px};
use ui_kit::{
    MONO_FONT_FAMILY, ThemeTokens, ThemeTokensExt, UiIcon, keycap, render_ui_icon, status_pill,
};

use crate::i18n::tr;
use crate::window::{ActiveInput, ContextSubmenu, TopMenu, TransguiWindow};

impl TransguiWindow {
    fn toolbar_action_btn(
        &mut self,
        id: &'static str,
        icon: UiIcon,
        label: &'static str,
        active: bool,
        theme: &ThemeTokens,
        cx: &mut Context<Self>,
    ) -> Stateful<gpui::Div> {
        let icon_hex = if active {
            theme.accent_primary
        } else {
            theme.text_primary
        };
        let label_color = if active {
            theme.accent_primary_color()
        } else {
            theme.text_muted_color()
        };
        let svg_el = render_ui_icon(icon, icon_hex, 17.0, &mut self.icon_cache, cx);

        let mut btn = div()
            .id(id)
            .h(px(46.0))
            .min_w(px(52.0))
            .px(px(8.0))
            .rounded(px(7.0))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(4.0))
            .flex_shrink_0()
            .cursor_pointer()
            .hover(|s| s.bg(theme.bg_row_hover_color()))
            .child(svg_el)
            .child(
                div()
                    .text_size(px(10.5))
                    .whitespace_nowrap()
                    .text_color(label_color)
                    .child(label),
            );
        if active {
            btn = btn.bg(theme.bg_row_selected_color());
        }
        btn
    }

    pub(crate) fn render_toolbar(
        &mut self,
        theme: &ThemeTokens,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let divider = |theme: &ThemeTokens| {
            div()
                .w(px(1.0))
                .h(px(28.0))
                .mx(px(4.0))
                .flex_shrink_0()
                .bg(theme.border_subtle_color().alpha(0.75))
        };

        let chevron = render_ui_icon(
            UiIcon::ChevronDown,
            theme.text_muted,
            13.0,
            &mut self.icon_cache,
            cx,
        );
        let profile_name = self.state.active_profile().name;

        let btn_add = self
            .toolbar_action_btn(
                "btn-add",
                UiIcon::Plus,
                tr(lang, "Add Torrent", "添加种子"),
                false,
                theme,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.open_add_modal(cx)));
        let btn_start = self
            .toolbar_action_btn(
                "btn-start",
                UiIcon::Play,
                tr(lang, "Start", "开始"),
                false,
                theme,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.start_selected(cx)));
        let btn_pause = self
            .toolbar_action_btn(
                "btn-pause",
                UiIcon::Pause,
                tr(lang, "Pause", "暂停"),
                false,
                theme,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.stop_selected(cx)));
        let btn_remove = self
            .toolbar_action_btn(
                "btn-remove",
                UiIcon::Close,
                tr(lang, "Remove", "删除"),
                false,
                theme,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.open_remove_modal(cx)));
        let btn_q_up = self
            .toolbar_action_btn(
                "btn-q-up",
                UiIcon::QueueUp,
                tr(lang, "Queue Up", "上移队列"),
                false,
                theme,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.queue_move_selected(true, cx)));
        let btn_q_down = self
            .toolbar_action_btn(
                "btn-q-down",
                UiIcon::QueueDown,
                tr(lang, "Queue Down", "下移队列"),
                false,
                theme,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.queue_move_selected(false, cx)));
        let btn_settings = self
            .toolbar_action_btn(
                "btn-settings",
                UiIcon::Settings,
                tr(lang, "Settings", "设置"),
                self.settings_menu_open,
                theme,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                let was = this.settings_menu_open;
                this.close_all_popups();
                this.settings_menu_open = !was;
                cx.notify();
            }));

        let left = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(2.0))
            .flex_shrink_0()
            .child(
                div()
                    .id("btn-server-menu")
                    .h(px(34.0))
                    .min_w(px(92.0))
                    .px(px(12.0))
                    .mr(px(4.0))
                    .rounded(px(7.0))
                    .border_1()
                    .cursor_pointer()
                    .text_size(px(12.5))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .bg(theme.bg_elevated_color())
                    .border_color(theme.border_subtle_color())
                    .text_color(theme.text_primary_color())
                    .hover(|s| s.border_color(theme.accent_primary_color().alpha(0.6)))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .flex_shrink_0()
                    .whitespace_nowrap()
                    .child(profile_name)
                    .child(chevron)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let was = this.server_menu_open;
                        this.close_all_popups();
                        this.server_menu_open = !was;
                        cx.notify();
                    })),
            )
            .child(divider(theme))
            .child(btn_add)
            .child(btn_start)
            .child(btn_pause)
            .child(btn_remove)
            .child(divider(theme))
            .child(btn_q_up)
            .child(btn_q_down)
            .child(divider(theme))
            .child(btn_settings);

        let search_focused = self.active_input == ActiveInput::Search;
        let search_empty = self.state.search_query.is_empty();
        let search_icon =
            render_ui_icon(UiIcon::Search, theme.text_muted, 14.0, &mut self.icon_cache, cx);
        let search_canvas = self.render_selectable_text_canvas(
            ActiveInput::Search,
            &self.state.search_query,
            tr(lang, "Search torrents...", "搜索种子 / Hash / 标签..."),
            false,
            theme,
        );

        let mut search = div()
            .id("toolbar-search")
            .flex_1()
            .min_w(px(170.0))
            .max_w(px(280.0))
            .h(px(34.0))
            .px(px(10.0))
            .rounded(px(8.0))
            .bg(if theme.is_dark {
                theme.bg_canvas_color()
            } else {
                theme.bg_elevated_color()
            })
            .border_1()
            .border_color(if search_focused {
                theme.accent_primary_color()
            } else {
                theme.border_subtle_color()
            })
            .flex()
            .flex_row()
            .items_center()
            .gap(px(7.0))
            .cursor_text()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                    this.handle_text_input_mouse_down(ActiveInput::Search, ev, window, cx);
                }),
            )
            .child(search_icon)
            .child(search_canvas);

        if !search_empty {
            search = search.child(
                div()
                    .id("btn-clear-search")
                    .cursor_pointer()
                    .text_size(px(13.0))
                    .text_color(theme.text_muted_color())
                    .hover(|s| s.text_color(theme.text_primary_color()))
                    .child("×")
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.search_query.clear();
                        this.text_edit.borrow_mut().set_cursor_to_end("");
                        cx.notify();
                    })),
            );
        }
        let search = search.child(keycap("Ctrl+K", theme));

        let day_night_icon = render_ui_icon(
            if theme.is_dark {
                UiIcon::Moon
            } else {
                UiIcon::Sun
            },
            theme.text_primary,
            17.0,
            &mut self.icon_cache,
            cx,
        );
        let theme_icon = render_ui_icon(
            UiIcon::Theme,
            if self.skin_menu_open {
                theme.accent_primary
            } else {
                theme.text_primary
            },
            17.0,
            &mut self.icon_cache,
            cx,
        );

        let is_connecting = !self.state.manually_disconnected
            && !self.state.connected
            && self.is_polling
            && self.consecutive_poll_errors == 0;
        let conn_label = if self.state.manually_disconnected {
            tr(lang, "Disconnected", "已断开")
        } else if self.state.connected {
            tr(lang, "Connected", "已连接")
        } else if is_connecting {
            tr(lang, "Connecting...", "连接中...")
        } else {
            tr(lang, "Offline", "离线")
        };
        let conn_dot_color = if self.state.connected {
            theme.status_seeding_color()
        } else if is_connecting {
            theme.accent_primary_color()
        } else if self.state.manually_disconnected {
            theme.text_muted_color()
        } else {
            theme.status_error_color()
        };

        let right = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .flex_shrink_0()
            .child(
                div()
                    .id("btn-day-night")
                    .w(px(32.0))
                    .h(px(32.0))
                    .rounded(px(7.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.bg_row_hover_color()))
                    .child(day_night_icon)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_dark_light(cx))),
            )
            .child(
                div()
                    .id("btn-conn-pill")
                    .cursor_pointer()
                    .child(status_pill(conn_label, conn_dot_color, theme))
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.state.manually_disconnected {
                            this.reconnect_server(cx);
                        } else if this.state.connected {
                            this.trigger_poll(cx);
                        } else {
                            this.open_connection_manager_modal(cx);
                        }
                    })),
            )
            .child(
                div()
                    .id("btn-skin-group")
                    .relative()
                    .w(px(32.0))
                    .h(px(32.0))
                    .rounded(px(7.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .when(self.skin_menu_open, |d| d.bg(theme.bg_row_selected_color()))
                    .hover(|s| s.bg(theme.bg_row_hover_color()))
                    .child(theme_icon)
                    .child(
                        div()
                            .absolute()
                            .bottom(px(5.0))
                            .right(px(5.0))
                            .size(px(6.0))
                            .rounded_full()
                            .bg(theme.accent_primary_color()),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        let was = this.skin_menu_open;
                        this.close_all_popups();
                        this.skin_menu_open = !was;
                        cx.notify();
                    })),
            );

        div()
            .h(px(60.0))
            .mx(px(12.0))
            .mt(px(2.0))
            .flex_shrink_0()
            .bg(theme.bg_surface_color())
            .border_1()
            .border_color(theme.border_subtle_color())
            .rounded(px(10.0))
            .px(px(14.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(left)
            .child(search)
            .child(right)
    }

    pub(crate) fn render_dropdowns(
        &mut self,
        theme: &ThemeTokens,
        viewport: gpui::Size<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.skin_menu_open
            && !self.server_menu_open
            && !self.settings_menu_open
            && self.active_top_menu.is_none()
            && self.speed_menu.is_none()
            && self.context_menu.is_none()
        {
            return None;
        }

        let lang = self.lang();
        let mut children: Vec<AnyElement> = vec![div()
            .id("dropdown-backdrop")
            .absolute()
            .inset_0()
            .on_click(cx.listener(|this, _, _, cx| {
                this.close_all_popups();
                cx.notify();
            }))
            .into_any_element()];

        // 0. 顶部经典 4 菜单栏下拉（Torrent / 查看(V) / 工具(O) / 帮助(H)）
        if let Some(top_menu) = self.active_top_menu {
            let m_item = |id: &'static str, label: String, danger: bool| {
                div()
                    .id(id)
                    .px(px(10.0))
                    .py(px(5.5))
                    .rounded(px(5.0))
                    .cursor_pointer()
                    .text_size(px(12.0))
                    .text_color(if danger {
                        theme.status_error_color()
                    } else {
                        theme.text_primary_color()
                    })
                    .hover(|s| s.bg(theme.bg_row_hover_color()))
                    .child(label)
            };
            let m_sep = || {
                div()
                    .h(px(1.0))
                    .w_full()
                    .my(px(3.0))
                    .bg(theme.border_subtle_color())
            };
            let chk = |on: bool, label: &str| {
                if on {
                    format!("✓  {}", label)
                } else {
                    format!("    {}", label)
                }
            };

            let panel = match top_menu {
                TopMenu::Torrent => {
                    let is_disc = self.state.manually_disconnected;
                    div()
                        .id("top-menu-torrent-panel")
                        .absolute()
                        .top(px(34.0))
                        .left(px(116.0))
                        .w(px(252.0))
                        .max_h(px(580.0))
                        .overflow_y_scroll()
                        .bg(theme.bg_surface_color())
                        .border_1()
                        .border_color(theme.border_subtle_color())
                        .rounded(px(9.0))
                        .p(px(6.0))
                        .shadow_lg()
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(
                            m_item(
                                "tm-add-file",
                                tr(lang, "Open .torrent File...", "打开 .torrent 文件...").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_top_menu = None;
                                this.pick_and_add_torrent_file(cx);
                            })),
                        )
                        .child(
                            m_item(
                                "tm-add-link",
                                tr(lang, "Add Torrent Link... (Ctrl+N)", "添加 Torrent 链接... (Ctrl+N)")
                                    .into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_add_modal(cx);
                            })),
                        )
                        .child(m_sep())
                        .child(
                            m_item("tm-start", tr(lang, "Start", "开始 Torrent").into(), false)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.active_top_menu = None;
                                    this.start_selected(cx);
                                })),
                        )
                        .child(
                            m_item(
                                "tm-force-start",
                                tr(lang, "Force Start", "强制开始").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_top_menu = None;
                                this.start_now_selected(cx);
                            })),
                        )
                        .child(
                            m_item("tm-stop", tr(lang, "Stop / Pause", "停止 Torrent").into(), false)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.active_top_menu = None;
                                    this.stop_selected(cx);
                                })),
                        )
                        .child(
                            m_item(
                                "tm-start-all",
                                tr(lang, "Start All Torrents", "开始所有 Torrent").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_top_menu = None;
                                this.start_all_torrents(cx);
                            })),
                        )
                        .child(
                            m_item(
                                "tm-stop-all",
                                tr(lang, "Stop All Torrents", "停止所有 Torrent").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_top_menu = None;
                                this.stop_all_torrents(cx);
                            })),
                        )
                        .child(m_sep())
                        .child(
                            m_item(
                                "tm-verify",
                                tr(lang, "Verify Local Data", "校验 Torrent").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_top_menu = None;
                                this.verify_selected(cx);
                            })),
                        )
                        .child(
                            m_item(
                                "tm-reannounce",
                                tr(lang, "Reannounce (Get More Peers)", "重新汇报 (获取更多连接)")
                                    .into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_top_menu = None;
                                this.reannounce_selected(cx);
                            })),
                        )
                        .child(
                            m_item(
                                "tm-q-top",
                                tr(lang, "Move to Top of Queue", "队列移到最前").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_top_menu = None;
                                this.queue_move_edge_selected(true, cx);
                            })),
                        )
                        .child(
                            m_item(
                                "tm-q-bottom",
                                tr(lang, "Move to Bottom of Queue", "队列移到最后").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_top_menu = None;
                                this.queue_move_edge_selected(false, cx);
                            })),
                        )
                        .child(m_sep())
                        .child(
                            m_item(
                                "tm-set-loc",
                                tr(lang, "Set Data Location...", "设置数据位置...").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_move_location_modal(cx);
                            })),
                        )
                        .child(
                            m_item("tm-rename", tr(lang, "Rename... (F2)", "重命名... (F2)").into(), false)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.open_rename_modal(cx);
                                })),
                        )
                        .child(
                            m_item(
                                "tm-open-dir",
                                tr(lang, "Open Containing Folder", "打开所在文件夹").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_top_menu = None;
                                this.open_containing_folder(cx);
                            })),
                        )
                        .child(
                            m_item(
                                "tm-copy-mag",
                                tr(lang, "Copy Magnet Link(s)", "复制磁力链接").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_top_menu = None;
                                this.copy_magnet_links(cx);
                            })),
                        )
                        .child(
                            m_item(
                                "tm-props",
                                tr(lang, "Properties... (Alt+Enter)", "Torrent 属性... (Alt+Enter)")
                                    .into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_torrent_properties_modal(cx);
                            })),
                        )
                        .child(m_sep())
                        .child(
                            m_item(
                                "tm-remove",
                                tr(lang, "Remove Torrent (Del)", "删除 Torrent (Del)").into(),
                                true,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_remove_modal_with_delete(false, cx);
                            })),
                        )
                        .child(
                            m_item(
                                "tm-remove-data",
                                tr(lang, "Remove & Delete Data (Shift+Del)", "删除 Torrent 和数据")
                                    .into(),
                                true,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_remove_modal_with_delete(true, cx);
                            })),
                        )
                        .child(m_sep())
                        .child(
                            m_item(
                                "tm-new-conn",
                                tr(lang, "New Connection...", "新建连接配置...").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_new_connection_modal(cx);
                            })),
                        )
                        .child(
                            m_item(
                                "tm-manage-conn",
                                tr(lang, "Manage Connections...", "管理连接配置...").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_connection_manager_modal(cx);
                            })),
                        )
                        .child(
                            m_item(
                                "tm-disc",
                                if is_disc {
                                    tr(lang, "Reconnect", "重新连接").into()
                                } else {
                                    tr(lang, "Disconnect", "断开连接").into()
                                },
                                false,
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if is_disc {
                                    this.reconnect_server(cx);
                                } else {
                                    this.disconnect_server(cx);
                                }
                            })),
                        )
                        .child(
                            m_item("tm-exit", tr(lang, "Exit", "退出(X)").into(), false).on_click(
                                |_, window, _| {
                                    window.remove_window();
                                },
                            ),
                        )
                }

                TopMenu::View => {
                    let cfg = &self.state.config;
                    div()
                        .id("top-menu-view-panel")
                        .absolute()
                        .top(px(34.0))
                        .left(px(176.0))
                        .w(px(244.0))
                        .bg(theme.bg_surface_color())
                        .border_1()
                        .border_color(theme.border_subtle_color())
                        .rounded(px(9.0))
                        .p(px(6.0))
                        .shadow_lg()
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(
                            m_item("vm-refresh", tr(lang, "Refresh (F5)", "刷新 (F5)").into(), false)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.active_top_menu = None;
                                    this.trigger_poll(cx);
                                })),
                        )
                        .child(m_sep())
                        .child(
                            m_item(
                                "vm-filter",
                                chk(cfg.show_filter_pane, tr(lang, "Filter Pane", "导航栏")),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.config.show_filter_pane =
                                    !this.state.config.show_filter_pane;
                                this.persist_config();
                                cx.notify();
                            })),
                        )
                        .child(
                            m_item(
                                "vm-info",
                                chk(cfg.show_info_pane, tr(lang, "Info Pane", "信息面板")),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.config.show_info_pane =
                                    !this.state.config.show_info_pane;
                                this.persist_config();
                                cx.notify();
                            })),
                        )
                        .child(
                            m_item(
                                "vm-status",
                                chk(cfg.show_status_bar, tr(lang, "Status Bar", "状态栏")),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.config.show_status_bar =
                                    !this.state.config.show_status_bar;
                                this.persist_config();
                                cx.notify();
                            })),
                        )
                        .child(m_sep())
                        .child(
                            m_item(
                                "vm-folders",
                                chk(cfg.show_folder_grouping, tr(lang, "Folder Grouping", "文件夹分布")),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.config.show_folder_grouping =
                                    !this.state.config.show_folder_grouping;
                                this.persist_config();
                                cx.notify();
                            })),
                        )
                        .child(
                            m_item(
                                "vm-trackers",
                                chk(
                                    cfg.show_tracker_grouping,
                                    tr(lang, "Tracker Grouping", "Tracker 分布"),
                                ),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.config.show_tracker_grouping =
                                    !this.state.config.show_tracker_grouping;
                                this.persist_config();
                                cx.notify();
                            })),
                        )
                        .child(
                            m_item(
                                "vm-labels",
                                chk(cfg.show_label_grouping, tr(lang, "Label Grouping", "标签分布")),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.config.show_label_grouping =
                                    !this.state.config.show_label_grouping;
                                this.persist_config();
                                cx.notify();
                            })),
                        )
                        .child(m_sep())
                        .child(
                            m_item(
                                "vm-resolve-geo",
                                chk(cfg.resolve_country, tr(lang, "Resolve Country", "解析所在国家/地区")),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.config.resolve_country =
                                    !this.state.config.resolve_country;
                                this.persist_config();
                                cx.notify();
                            })),
                        )
                        .child(
                            m_item(
                                "vm-show-flag",
                                chk(cfg.show_country_flag, tr(lang, "Show Country Flag", "显示旗帜图标")),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.config.show_country_flag =
                                    !this.state.config.show_country_flag;
                                this.persist_config();
                                cx.notify();
                            })),
                        )
                        .child(m_sep())
                        .child(
                            m_item(
                                "vm-cols",
                                tr(lang, "Setup Columns...", "设置显示字段...").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_setup_columns_modal(cx);
                            })),
                        )
                        .child(
                            m_item(
                                "vm-dark-light",
                                tr(lang, "Toggle Light / Dark", "切换日间 / 夜间模式").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_top_menu = None;
                                this.toggle_dark_light(cx);
                            })),
                        )
                        .child(
                            m_item(
                                "vm-lang",
                                match lang {
                                    UiLanguage::English => "Language: English → 简体中文".into(),
                                    UiLanguage::Chinese => "界面语言：简体中文 → English".into(),
                                },
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_language(cx);
                            })),
                        )
                }

                TopMenu::Tools => {
                    let alt_on = self
                        .state
                        .session_info
                        .as_ref()
                        .is_some_and(|s| s.alt_speed_enabled);
                    div()
                        .id("top-menu-tools-panel")
                        .absolute()
                        .top(px(34.0))
                        .left(px(236.0))
                        .w(px(248.0))
                        .bg(theme.bg_surface_color())
                        .border_1()
                        .border_color(theme.border_subtle_color())
                        .rounded(px(9.0))
                        .p(px(6.0))
                        .shadow_lg()
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(
                            m_item(
                                "tl-tx-opts",
                                tr(lang, "Transmission Options... (Alt+S)", "Transmission 选项... (Alt+S)")
                                    .into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_transmission_options_modal(cx);
                            })),
                        )
                        .child(
                            m_item(
                                "tl-app-opts",
                                tr(lang, "Application Options... (Ctrl+F9)", "应用程序选项... (Ctrl+F9)")
                                    .into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_app_options_modal(cx);
                            })),
                        )
                        .child(m_sep())
                        .child(
                            m_item(
                                "tl-conn-mgr",
                                tr(lang, "Manage Connections...", "管理连接配置...").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_connection_manager_modal(cx);
                            })),
                        )
                        .child(
                            m_item(
                                "tl-import-ini",
                                tr(lang, "Import from transgui.ini", "从原版 transgui.ini 导入")
                                    .into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.import_from_transgui_ini_auto(cx);
                            })),
                        )
                        .child(m_sep())
                        .child(
                            m_item(
                                "tl-geoip",
                                tr(lang, "Update GeoIP Database...", "更新 GeoIP 数据库...").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_geoip_manager_modal(cx);
                            })),
                        )
                        .child(
                            m_item(
                                "tl-blocklist",
                                tr(lang, "Update Blocklist", "更新黑名单").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.run_quick_blocklist_update(cx);
                            })),
                        )
                        .child(
                            m_item(
                                "tl-port-test",
                                tr(lang, "Test Incoming Port", "测试端口").into(),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.run_quick_port_test(cx);
                            })),
                        )
                        .child(
                            m_item(
                                "tl-alt-speed",
                                chk(alt_on, tr(lang, "Use Alternate Speed", "使用备用带宽设置")),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_top_menu = None;
                                this.toggle_alt_speed(cx);
                            })),
                        )
                }

                TopMenu::Help => div()
                    .id("top-menu-help-panel")
                    .absolute()
                    .top(px(34.0))
                    .left(px(296.0))
                    .w(px(220.0))
                    .bg(theme.bg_surface_color())
                    .border_1()
                    .border_color(theme.border_subtle_color())
                    .rounded(px(9.0))
                    .p(px(6.0))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(px(1.0))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        m_item(
                            "hm-check-update",
                            tr(lang, "Check for Updates", "检查更新").into(),
                            false,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_external_url(
                                "https://github.com/zhanglinku/transgui-rs/releases/latest",
                                cx,
                            );
                        })),
                    )
                    .child(
                        m_item(
                            "hm-homepage",
                            tr(lang, "Visit Homepage", "访问主页").into(),
                            false,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_external_url("https://github.com/zhanglinku/transgui-rs", cx);
                        })),
                    )
                    .child(
                        m_item(
                            "hm-dev-site",
                            tr(lang, "Development Website", "开发网站").into(),
                            false,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_external_url(
                                "https://github.com/zhanglinku/transgui-rs/issues",
                                cx,
                            );
                        })),
                    )
                    .child(m_sep())
                    .child(
                        m_item(
                            "hm-about",
                            tr(lang, "About...", "关于(A)...").into(),
                            false,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_about_modal(cx);
                        })),
                    ),
            };
            children.push(panel.into_any_element());
        }

        // 1. 皮肤组与 7 主题预设面板
        if self.skin_menu_open {
            let mut panel = div()
                .id("skin-dropdown-panel")
                .absolute()
                .top(px(98.0))
                .right(px(14.0))
                .w(px(292.0))
                .max_h(px(540.0))
                .overflow_y_scroll()
                .bg(theme.bg_surface_color())
                .border_1()
                .border_color(theme.border_subtle_color())
                .rounded(px(10.0))
                .p(px(12.0))
                .shadow_lg()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .on_click(|_, _, cx| cx.stop_propagation());

            panel = panel.child(
                div()
                    .text_size(px(10.5))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.text_muted_color())
                    .pb(px(2.0))
                    .child(tr(lang, "SKIN GROUPS", "皮肤组")),
            );

            for (idx, group) in SkinGroup::all().into_iter().enumerate() {
                let preview = ThemeTokens::from_id(ThemeId::from_group(
                    group,
                    theme.is_dark,
                    self.state.config.default_dark_variant,
                ));
                let active = self.state.config.active_theme.skin_group() == group;
                panel = panel.child(
                    div()
                        .id(("skin-group-opt", idx))
                        .px(px(9.0))
                        .py(px(7.0))
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .bg(if active {
                            theme.bg_row_selected_color()
                        } else {
                            theme.bg_surface_color()
                        })
                        .hover(|s| s.bg(theme.bg_row_hover_color()))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .text_size(px(12.0))
                        .text_color(theme.text_primary_color())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.select_skin_group(group, cx);
                        }))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .size(px(10.0))
                                        .rounded_full()
                                        .bg(preview.accent_primary_color()),
                                )
                                .child(group.label()),
                        )
                        .when(active, |d| {
                            d.child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(theme.accent_primary_color())
                                    .child(tr(lang, "Active", "当前")),
                            )
                        }),
                );
            }

            panel = panel
                .child(div().h(px(1.0)).w_full().my(px(4.0)).bg(theme.border_subtle_color()))
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_muted_color())
                        .child(tr(
                            lang,
                            "DEFAULT DARK VARIANT (CORAL / LINEAR)",
                            "默认暗黑变体 (CORAL / LINEAR)",
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(6.0))
                        .child(
                            div()
                                .id("dark-var-linear")
                                .flex_1()
                                .py(px(6.0))
                                .rounded(px(6.0))
                                .border_1()
                                .border_color(
                                    if self.state.config.default_dark_variant
                                        == DefaultDarkVariant::Linear
                                    {
                                        theme.accent_primary_color()
                                    } else {
                                        theme.border_subtle_color()
                                    },
                                )
                                .bg(theme.bg_elevated_color())
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .text_size(px(11.5))
                                .text_color(theme.text_primary_color())
                                .child("Linear")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.set_default_dark_variant(DefaultDarkVariant::Linear, cx);
                                })),
                        )
                        .child(
                            div()
                                .id("dark-var-coral")
                                .flex_1()
                                .py(px(6.0))
                                .rounded(px(6.0))
                                .border_1()
                                .border_color(
                                    if self.state.config.default_dark_variant
                                        == DefaultDarkVariant::RaycastCoral
                                    {
                                        theme.accent_primary_color()
                                    } else {
                                        theme.border_subtle_color()
                                    },
                                )
                                .bg(theme.bg_elevated_color())
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .text_size(px(11.5))
                                .text_color(theme.text_primary_color())
                                .child("Raycast Coral")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.set_default_dark_variant(
                                        DefaultDarkVariant::RaycastCoral,
                                        cx,
                                    );
                                })),
                        ),
                )
                .child(div().h(px(1.0)).w_full().my(px(4.0)).bg(theme.border_subtle_color()))
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_muted_color())
                        .child(tr(lang, "ALL 7 THEME PRESETS", "全部 7 套主题预设")),
                );

            for (idx, preset) in ThemeTokens::all_presets().into_iter().enumerate() {
                let selected = self.state.config.active_theme == preset.id;
                panel = panel.child(
                    div()
                        .id(("theme-preset-opt", idx))
                        .px(px(9.0))
                        .py(px(6.0))
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .bg(if selected {
                            theme.bg_row_selected_color()
                        } else {
                            theme.bg_surface_color()
                        })
                        .hover(|s| s.bg(theme.bg_row_hover_color()))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .text_size(px(12.0))
                        .text_color(theme.text_primary_color())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.select_theme_preset(preset.id, cx);
                            this.skin_menu_open = false;
                            cx.notify();
                        }))
                        .child(
                            div()
                                .size(px(12.0))
                                .rounded_full()
                                .border_1()
                                .border_color(preset.border_subtle_color())
                                .bg(preset.bg_canvas_color())
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    div()
                                        .size(px(6.0))
                                        .rounded_full()
                                        .bg(preset.accent_primary_color()),
                                ),
                        )
                        .child(preset.id.display_name()),
                );
            }

            children.push(panel.into_any_element());
        }

        // 2. 多服务器下拉菜单（支持一键切换、新建服务器、管理连接、导入原版 transgui.ini、断开/重连）
        if self.server_menu_open {
            let mut panel = div()
                .id("server-dropdown-panel")
                .absolute()
                .top(px(98.0))
                .left(px(14.0))
                .w(px(276.0))
                .max_h(px(460.0))
                .overflow_y_scroll()
                .bg(theme.bg_surface_color())
                .border_1()
                .border_color(theme.border_subtle_color())
                .rounded(px(10.0))
                .p(px(8.0))
                .shadow_lg()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .on_click(|_, _, cx| cx.stop_propagation());

            panel = panel.child(
                div()
                    .px(px(10.0))
                    .py(px(3.0))
                    .text_size(px(10.5))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.text_muted_color())
                    .child(tr(lang, "SAVED CONNECTIONS", "已保存服务器")),
            );

            for (idx, profile) in self.state.config.profiles.clone().into_iter().enumerate() {
                let active = profile.id == self.state.config.active_profile_id;
                let pid = profile.id.clone();
                let addr = format!("{}:{}", profile.host, profile.port);
                panel = panel.child(
                    div()
                        .id(("profile-item", idx))
                        .cursor_pointer()
                        .px(px(10.0))
                        .py(px(7.0))
                        .rounded(px(6.0))
                        .bg(if active {
                            theme.bg_row_selected_color()
                        } else {
                            theme.bg_surface_color()
                        })
                        .hover(|s| s.bg(theme.bg_row_hover_color()))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .text_size(px(12.0))
                        .text_color(theme.text_primary_color())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.switch_to_profile(&pid, cx);
                        }))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .min_w_0()
                                .overflow_hidden()
                                .child(
                                    div()
                                        .w(px(12.0))
                                        .text_color(theme.accent_primary_color())
                                        .child(if active { "✓" } else { "" }),
                                )
                                .child(
                                    div()
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_ellipsis()
                                        .child(profile.name),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .font_family(MONO_FONT_FAMILY)
                                .text_size(px(10.5))
                                .text_color(theme.text_muted_color())
                                .child(addr),
                        ),
                );
            }

            let disc_label = if self.state.manually_disconnected {
                tr(lang, "Reconnect", "重新连接")
            } else {
                tr(lang, "Disconnect", "断开连接")
            };
            let is_disc = self.state.manually_disconnected;

            panel = panel
                .child(div().h(px(1.0)).w_full().my(px(4.0)).bg(theme.border_subtle_color()))
                .child(
                    div()
                        .id("btn-srv-add-new")
                        .cursor_pointer()
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(theme.accent_primary_color())
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded(px(6.0))
                        .hover(|s| s.bg(theme.bg_row_hover_color()))
                        .child(tr(lang, "+ New Connection...", "+ 添加新服务器..."))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_new_connection_modal(cx);
                        })),
                )
                .child(
                    div()
                        .id("btn-srv-manage")
                        .cursor_pointer()
                        .text_size(px(12.0))
                        .text_color(theme.text_primary_color())
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded(px(6.0))
                        .hover(|s| s.bg(theme.bg_row_hover_color()))
                        .child(tr(lang, "Manage Connections...", "管理服务器连接..."))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_connection_manager_modal(cx);
                        })),
                )
                .child(div().h(px(1.0)).w_full().my(px(4.0)).bg(theme.border_subtle_color()))
                .child(
                    div()
                        .id("btn-srv-disconnect")
                        .cursor_pointer()
                        .text_size(px(12.0))
                        .text_color(if is_disc {
                            theme.status_seeding_color()
                        } else {
                            theme.text_muted_color()
                        })
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded(px(6.0))
                        .hover(|s| s.bg(theme.bg_row_hover_color()))
                        .child(disc_label)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if is_disc {
                                this.reconnect_server(cx);
                            } else {
                                this.disconnect_server(cx);
                            }
                        })),
                );

            children.push(panel.into_any_element());
        }

        // 3. 快捷限速档位浮层（紧贴鼠标点击处展开：底部状态栏向上弹出，设置菜单向下弹出）
        if let Some((pos, anchor_bottom)) = self.speed_menu {
            let profile = self.state.active_profile();
            let info = self.state.session_info.clone().unwrap_or_default();
            let down_presets = profile.down_speed_presets_kbps.clone();
            let up_presets = profile.up_speed_presets_kbps.clone();

            let mut dl_col = div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(3.0))
                        .text_size(px(10.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.status_downloading_color())
                        .child(tr(lang, "DOWNLOAD LIMIT", "下载限速")),
                )
                .child(
                    div()
                        .id("spd-dl-unlim")
                        .px(px(8.0))
                        .py(px(5.0))
                        .rounded(px(5.0))
                        .cursor_pointer()
                        .text_size(px(11.5))
                        .bg(if !info.speed_limit_down_enabled {
                            theme.bg_row_selected_color()
                        } else {
                            theme.bg_surface_color()
                        })
                        .hover(|s| s.bg(theme.bg_row_hover_color()))
                        .child(tr(lang, "Unlimited", "不限速"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.set_global_speed_limit(true, None, cx);
                        })),
                );
            for (i, kbps) in down_presets.into_iter().enumerate() {
                let active = info.speed_limit_down_enabled && info.speed_limit_down_kbps == kbps;
                dl_col = dl_col.child(
                    div()
                        .id(("spd-dl", i))
                        .px(px(8.0))
                        .py(px(5.0))
                        .rounded(px(5.0))
                        .cursor_pointer()
                        .font_family(MONO_FONT_FAMILY)
                        .text_size(px(11.5))
                        .bg(if active {
                            theme.bg_row_selected_color()
                        } else {
                            theme.bg_surface_color()
                        })
                        .text_color(if active {
                            theme.accent_primary_color()
                        } else {
                            theme.text_primary_color()
                        })
                        .hover(|s| s.bg(theme.bg_row_hover_color()))
                        .child(format!("{} KB/s", kbps))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.set_global_speed_limit(true, Some(kbps), cx);
                        })),
                );
            }

            let mut ul_col = div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(3.0))
                        .text_size(px(10.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.status_seeding_color())
                        .child(tr(lang, "UPLOAD LIMIT", "上传限速")),
                )
                .child(
                    div()
                        .id("spd-ul-unlim")
                        .px(px(8.0))
                        .py(px(5.0))
                        .rounded(px(5.0))
                        .cursor_pointer()
                        .text_size(px(11.5))
                        .bg(if !info.speed_limit_up_enabled {
                            theme.bg_row_selected_color()
                        } else {
                            theme.bg_surface_color()
                        })
                        .hover(|s| s.bg(theme.bg_row_hover_color()))
                        .child(tr(lang, "Unlimited", "不限速"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.set_global_speed_limit(false, None, cx);
                        })),
                );
            for (i, kbps) in up_presets.into_iter().enumerate() {
                let active = info.speed_limit_up_enabled && info.speed_limit_up_kbps == kbps;
                ul_col = ul_col.child(
                    div()
                        .id(("spd-ul", i))
                        .px(px(8.0))
                        .py(px(5.0))
                        .rounded(px(5.0))
                        .cursor_pointer()
                        .font_family(MONO_FONT_FAMILY)
                        .text_size(px(11.5))
                        .bg(if active {
                            theme.bg_row_selected_color()
                        } else {
                            theme.bg_surface_color()
                        })
                        .text_color(if active {
                            theme.accent_primary_color()
                        } else {
                            theme.text_primary_color()
                        })
                        .hover(|s| s.bg(theme.bg_row_hover_color()))
                        .child(format!("{} KB/s", kbps))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.set_global_speed_limit(false, Some(kbps), cx);
                        })),
                );
            }

            let alt_txt = format!(
                "{} (↓{} / ↑{} KB/s)",
                tr(lang, "Alt Speed (Turtle)", "备用限速（乌龟模式）"),
                info.alt_speed_down_kbps,
                info.alt_speed_up_kbps
            );

            let left_x = (f32::from(pos.x) - 32.0).max(12.0);
            let mut panel = div()
                .id("speed-limit-panel")
                .absolute()
                .left(px(left_x))
                .w(px(280.0))
                .bg(theme.bg_surface_color())
                .border_1()
                .border_color(theme.border_subtle_color())
                .rounded(px(10.0))
                .p(px(10.0))
                .shadow_lg()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(div().flex().flex_row().gap(px(8.0)).child(dl_col).child(ul_col))
                .child(div().h(px(1.0)).w_full().bg(theme.border_subtle_color()))
                .child(
                    div()
                        .id("spd-toggle-alt")
                        .px(px(8.0))
                        .py(px(6.0))
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .bg(if info.alt_speed_enabled {
                            theme.bg_row_selected_color()
                        } else {
                            theme.bg_elevated_color()
                        })
                        .hover(|s| s.bg(theme.bg_row_hover_color()))
                        .text_size(px(11.5))
                        .text_color(if info.alt_speed_enabled {
                            theme.accent_primary_color()
                        } else {
                            theme.text_primary_color()
                        })
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(crate::window::render_checkbox(info.alt_speed_enabled, theme))
                        .child(alt_txt)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.speed_menu = None;
                            this.toggle_alt_speed(cx);
                        })),
                );
            if anchor_bottom {
                panel = panel.bottom(px(36.0));
            } else {
                panel = panel.top(pos.y);
            }
            children.push(panel.into_any_element());
        }

        // 4. 设置菜单（仅保留远程选项、应用选项与 GeoIP 3 项）
        if self.settings_menu_open {
            let item = |id: &'static str, label: String| {
                div()
                    .id(id)
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .text_size(px(12.0))
                    .text_color(theme.text_primary_color())
                    .hover(|s| s.bg(theme.bg_row_hover_color()))
                    .child(label)
            };

            let panel = div()
                .id("settings-dropdown-panel")
                .absolute()
                .top(px(98.0))
                .left(px(430.0))
                .w(px(248.0))
                .max_h(px(540.0))
                .overflow_y_scroll()
                .bg(theme.bg_surface_color())
                .border_1()
                .border_color(theme.border_subtle_color())
                .rounded(px(10.0))
                .p(px(8.0))
                .shadow_lg()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(
                    item(
                        "menu-tr-opts",
                        tr(lang, "Transmission Options...", "Transmission 远程选项...").into(),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open_transmission_options_modal(cx);
                    })),
                )
                .child(
                    item(
                        "menu-app-opts",
                        tr(lang, "Application Options...", "应用程序选项...").into(),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open_app_options_modal(cx);
                    })),
                )
                .child(
                    item(
                        "menu-geoip-upd",
                        tr(lang, "Update GeoIP Database...", "更新 GeoIP 数据库...").into(),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open_geoip_manager_modal(cx);
                    })),
                );
            children.push(panel.into_any_element());
        }

        // 5. 种子右键上下文菜单（严格按原版 transgui 顺序、分隔线、快捷键与 优先级/队列 二级子菜单）
        if let Some((_tid, pos)) = self.context_menu {
            let selected_snapshot = self.state.selected_torrent().cloned();
            let sel_count = self.selected_ids().len();
            let cur_prio = selected_snapshot.as_ref().map(|t| t.bandwidth_priority).unwrap_or(0);
            let active_sub = self.context_submenu;

            let menu_w = 248.0f32;
            let est_h = if sel_count > 1 { 515.0f32 } else { 490.0f32 };
            let vp_w = f32::from(viewport.width).max(600.0);
            let vp_h = f32::from(viewport.height).max(400.0);
            let menu_x = f32::from(pos.x).min((vp_w - menu_w - 10.0).max(8.0)).max(8.0);
            let menu_y = f32::from(pos.y).min((vp_h - est_h - 10.0).max(36.0)).max(36.0);

            let menu_row = |id: &'static str,
                            label: &'static str,
                            shortcut: &'static str,
                            bold: bool,
                            danger: bool,
                            icon: Option<AnyElement>| {
                let mut left_box = div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .min_w_0();
                if let Some(ic) = icon {
                    left_box = left_box.child(ic);
                } else {
                    left_box = left_box.child(div().w(px(14.0)).flex_shrink_0());
                }
                let mut lbl_el = div().child(label);
                if bold {
                    lbl_el = lbl_el.font_weight(gpui::FontWeight::SEMIBOLD);
                }
                left_box = left_box.child(lbl_el);

                let mut row = div()
                    .id(id)
                    .h(px(26.0))
                    .px(px(8.0))
                    .rounded(px(5.0))
                    .cursor_pointer()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .text_size(px(12.0))
                    .text_color(if danger {
                        theme.status_error_color()
                    } else {
                        theme.text_primary_color()
                    })
                    .hover(|s| s.bg(theme.bg_row_hover_color()))
                    .child(left_box);

                if !shortcut.is_empty() {
                    row = row.child(
                        div()
                            .flex_shrink_0()
                            .text_size(px(11.0))
                            .text_color(theme.text_muted_color())
                            .child(shortcut),
                    );
                }
                row
            };

            let sep = || {
                div()
                    .h(px(1.0))
                    .w_full()
                    .my(px(3.0))
                    .bg(theme.border_subtle_color())
            };

            let ic_open = render_ui_icon(UiIcon::AppLogo, theme.accent_primary, 14.0, &mut self.icon_cache, cx);
            let ic_folder = render_ui_icon(UiIcon::Folder, theme.text_muted, 14.0, &mut self.icon_cache, cx);
            let ic_play = render_ui_icon(UiIcon::Play, theme.status_seeding, 14.0, &mut self.icon_cache, cx);
            let ic_force = render_ui_icon(UiIcon::ArrowUp, theme.status_seeding, 14.0, &mut self.icon_cache, cx);
            let ic_pause = render_ui_icon(UiIcon::Pause, theme.text_muted, 14.0, &mut self.icon_cache, cx);
            let ic_rm = render_ui_icon(UiIcon::Close, theme.status_error, 14.0, &mut self.icon_cache, cx);

            let mut menu = div()
                .id("torrent-context-menu")
                .absolute()
                .left(px(menu_x))
                .top(px(menu_y))
                .w(px(menu_w))
                .max_h(px(vp_h - 44.0))
                .overflow_y_scroll()
                .bg(theme.bg_surface_color())
                .border_1()
                .border_color(theme.border_subtle_color())
                .rounded(px(8.0))
                .p(px(6.0))
                .shadow_lg()
                .flex()
                .flex_col()
                .gap(px(1.0))
                .on_click(|_, _, cx| cx.stop_propagation());

            if sel_count > 1 {
                menu = menu
                    .child(
                        div()
                            .px(px(10.0))
                            .py(px(3.0))
                            .text_size(px(10.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme.accent_primary_color())
                            .child(format!(
                                "{} {}",
                                sel_count,
                                tr(lang, "torrents selected", "个已选中任务")
                            )),
                    )
                    .child(sep());
            }

            menu = menu
                // 1. 打开
                .child(
                    menu_row("ctx-open", tr(lang, "Open", "打开"), "", true, false, Some(ic_open))
                        .on_mouse_move(cx.listener(|this, _, _, cx| {
                            if this.context_submenu.take().is_some() {
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_torrent_item(cx);
                        })),
                )
                // 2. 打开所在文件夹 (Ctrl+Enter)
                .child(
                    menu_row(
                        "ctx-open-folder",
                        tr(lang, "Open containing folder", "打开所在文件夹"),
                        "Ctrl+Enter",
                        false,
                        false,
                        Some(ic_folder),
                    )
                    .on_mouse_move(cx.listener(|this, _, _, cx| {
                        if this.context_submenu.take().is_some() {
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open_containing_folder(cx);
                    })),
                )
                .child(sep())
                // 3. 开始 (F3)
                .child(
                    menu_row("ctx-start", tr(lang, "Start", "开始"), "F3", false, false, Some(ic_play))
                        .on_mouse_move(cx.listener(|this, _, _, cx| {
                            if this.context_submenu.take().is_some() {
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.close_all_popups();
                            this.start_selected(cx);
                        })),
                )
                // 4. 强制开始 (Shift+F3)
                .child(
                    menu_row(
                        "ctx-start-now",
                        tr(lang, "Force start", "强制开始"),
                        "Shift+F3",
                        false,
                        false,
                        Some(ic_force),
                    )
                    .on_mouse_move(cx.listener(|this, _, _, cx| {
                        if this.context_submenu.take().is_some() {
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.close_all_popups();
                        this.start_now_selected(cx);
                    })),
                )
                // 5. 停止 (F4)
                .child(
                    menu_row("ctx-stop", tr(lang, "Stop", "停止"), "F4", false, false, Some(ic_pause))
                        .on_mouse_move(cx.listener(|this, _, _, cx| {
                            if this.context_submenu.take().is_some() {
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.close_all_popups();
                            this.stop_selected(cx);
                        })),
                )
                // 6. 删除 (Del)
                .child(
                    menu_row("ctx-remove", tr(lang, "Remove", "删除"), "Del", false, true, Some(ic_rm))
                        .on_mouse_move(cx.listener(|this, _, _, cx| {
                            if this.context_submenu.take().is_some() {
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_remove_modal_with_delete(false, cx);
                        })),
                )
                // 7. 删除 Torrent 和数据 (Shift+Del)
                .child(
                    menu_row(
                        "ctx-remove-data",
                        tr(lang, "Remove torrent and Data", "删除 Torrent 和数据"),
                        "Shift+Del",
                        false,
                        true,
                        None,
                    )
                    .on_mouse_move(cx.listener(|this, _, _, cx| {
                        if this.context_submenu.take().is_some() {
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open_remove_modal_with_delete(true, cx);
                    })),
                )
                .child(sep())
                // 8. 优先级 >
                .child(
                    menu_row("ctx-prio-sub", tr(lang, "Priority", "优先级"), "›", false, false, None)
                        .when(active_sub == Some(ContextSubmenu::Priority), |d| {
                            d.bg(theme.bg_row_selected_color())
                        })
                        .on_mouse_move(cx.listener(|this, _, _, cx| {
                            if this.context_submenu != Some(ContextSubmenu::Priority) {
                                this.context_submenu = Some(ContextSubmenu::Priority);
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.context_submenu = Some(ContextSubmenu::Priority);
                            cx.notify();
                        })),
                )
                // 9. 队列 >
                .child(
                    menu_row("ctx-queue-sub", tr(lang, "Queue", "队列"), "›", false, false, None)
                        .when(active_sub == Some(ContextSubmenu::Queue), |d| {
                            d.bg(theme.bg_row_selected_color())
                        })
                        .on_mouse_move(cx.listener(|this, _, _, cx| {
                            if this.context_submenu != Some(ContextSubmenu::Queue) {
                                this.context_submenu = Some(ContextSubmenu::Queue);
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.context_submenu = Some(ContextSubmenu::Queue);
                            cx.notify();
                        })),
                )
                // 10. 重新汇报 (获取更多连接) (Ctrl+R)
                .child(
                    menu_row(
                        "ctx-reannounce",
                        tr(lang, "Reannounce (get more peers)", "重新汇报 (获取更多连接)"),
                        "Ctrl+R",
                        false,
                        false,
                        None,
                    )
                    .on_mouse_move(cx.listener(|this, _, _, cx| {
                        if this.context_submenu.take().is_some() {
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.close_all_popups();
                        this.reannounce_selected(cx);
                    })),
                )
                // 11. 校验(V)
                .child(
                    menu_row("ctx-verify", tr(lang, "Verify", "校验(V)"), "", false, false, None)
                        .on_mouse_move(cx.listener(|this, _, _, cx| {
                            if this.context_submenu.take().is_some() {
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.close_all_popups();
                            this.verify_selected(cx);
                        })),
                )
                // 12. 复制磁力链接
                .child(
                    menu_row(
                        "ctx-copy-magnet",
                        tr(lang, "Copy Magnet Link(s)", "复制磁力链接"),
                        "",
                        false,
                        false,
                        None,
                    )
                    .on_mouse_move(cx.listener(|this, _, _, cx| {
                        if this.context_submenu.take().is_some() {
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.copy_magnet_links(cx);
                    })),
                )
                // 13. 设置数据位置... (F6)
                .child(
                    menu_row(
                        "ctx-move-loc",
                        tr(lang, "Set data location...", "设置数据位置..."),
                        "F6",
                        false,
                        false,
                        None,
                    )
                    .on_mouse_move(cx.listener(|this, _, _, cx| {
                        if this.context_submenu.take().is_some() {
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open_move_location_modal(cx);
                    })),
                )
                // 14. Set labels... (F7)
                .child(
                    menu_row(
                        "ctx-set-labels",
                        tr(lang, "Set labels...", "Set labels..."),
                        "F7",
                        false,
                        false,
                        None,
                    )
                    .on_mouse_move(cx.listener(|this, _, _, cx| {
                        if this.context_submenu.take().is_some() {
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open_set_labels_modal(cx);
                    })),
                )
                // 15. 重命名 (F2)
                .child(
                    menu_row("ctx-rename", tr(lang, "Rename", "重命名"), "F2", false, false, None)
                        .on_mouse_move(cx.listener(|this, _, _, cx| {
                            if this.context_submenu.take().is_some() {
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_rename_modal(cx);
                        })),
                )
                .child(sep())
                // 16. 属性... (Alt+Enter)
                .child(
                    menu_row(
                        "ctx-props",
                        tr(lang, "Properties...", "属性..."),
                        "Alt+Enter",
                        false,
                        false,
                        None,
                    )
                    .on_mouse_move(cx.listener(|this, _, _, cx| {
                        if this.context_submenu.take().is_some() {
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open_torrent_properties_modal(cx);
                    })),
                )
                .child(sep())
                // 17. 设置显示字段...
                .child(
                    menu_row(
                        "ctx-setup-cols",
                        tr(lang, "Setup columns...", "设置显示字段..."),
                        "",
                        false,
                        false,
                        None,
                    )
                    .on_mouse_move(cx.listener(|this, _, _, cx| {
                        if this.context_submenu.take().is_some() {
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open_setup_columns_modal(cx);
                    })),
                );

            children.push(menu.into_any_element());

            // 二级子菜单浮层：优先级 / 队列
            if let Some(sub) = active_sub {
                let sub_w = 160.0f32;
                let sub_x = if menu_x + menu_w + sub_w + 12.0 <= vp_w {
                    menu_x + menu_w - 2.0
                } else {
                    (menu_x - sub_w + 2.0).max(8.0)
                };
                let extra_hdr = if sel_count > 1 { 28.0f32 } else { 0.0 };
                let sub_y = match sub {
                    ContextSubmenu::Priority => menu_y + extra_hdr + 206.0,
                    ContextSubmenu::Queue => menu_y + extra_hdr + 233.0,
                }
                .min((vp_h - 140.0).max(36.0));

                let sub_item = |id: &'static str, label: String| {
                    div()
                        .id(id)
                        .h(px(26.0))
                        .px(px(10.0))
                        .rounded(px(5.0))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .text_size(px(12.0))
                        .text_color(theme.text_primary_color())
                        .hover(|s| s.bg(theme.bg_row_hover_color()))
                        .child(label)
                };

                let sub_panel = match sub {
                    ContextSubmenu::Priority => {
                        let mark = |v: i8, lbl: &str| {
                            if cur_prio == v {
                                format!("✓  {}", lbl)
                            } else {
                                format!("    {}", lbl)
                            }
                        };
                        div()
                            .id("ctx-submenu-prio")
                            .absolute()
                            .left(px(sub_x))
                            .top(px(sub_y))
                            .w(px(sub_w))
                            .bg(theme.bg_surface_color())
                            .border_1()
                            .border_color(theme.border_subtle_color())
                            .rounded(px(8.0))
                            .p(px(5.0))
                            .shadow_lg()
                            .flex()
                            .flex_col()
                            .gap(px(1.0))
                            .on_click(|_, _, cx| cx.stop_propagation())
                            .child(sub_item("sub-prio-hi", mark(1, tr(lang, "High", "高"))).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.set_bandwidth_priority_selected(1, cx);
                                }),
                            ))
                            .child(
                                sub_item("sub-prio-norm", mark(0, tr(lang, "Normal", "中"))).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.set_bandwidth_priority_selected(0, cx);
                                    }),
                                ),
                            )
                            .child(sub_item("sub-prio-lo", mark(-1, tr(lang, "Low", "低"))).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.set_bandwidth_priority_selected(-1, cx);
                                }),
                            ))
                    }
                    ContextSubmenu::Queue => div()
                        .id("ctx-submenu-queue")
                        .absolute()
                        .left(px(sub_x))
                        .top(px(sub_y))
                        .w(px(sub_w))
                        .bg(theme.bg_surface_color())
                        .border_1()
                        .border_color(theme.border_subtle_color())
                        .rounded(px(8.0))
                        .p(px(5.0))
                        .shadow_lg()
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(
                            sub_item("sub-q-top", tr(lang, "Move top", "移到最前").into())
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_all_popups();
                                    this.queue_move_edge_selected(true, cx);
                                })),
                        )
                        .child(
                            sub_item("sub-q-up", tr(lang, "Move up", "上移").into()).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.close_all_popups();
                                    this.queue_move_selected(true, cx);
                                }),
                            ),
                        )
                        .child(
                            sub_item("sub-q-down", tr(lang, "Move down", "下移").into()).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.close_all_popups();
                                    this.queue_move_selected(false, cx);
                                }),
                            ),
                        )
                        .child(
                            sub_item("sub-q-bot", tr(lang, "Move bottom", "移到最后").into())
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_all_popups();
                                    this.queue_move_edge_selected(false, cx);
                                })),
                        ),
                };
                children.push(sub_panel.into_any_element());
            }
        }

        Some(div().absolute().inset_0().children(children).into_any_element())
    }
}
