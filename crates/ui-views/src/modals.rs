//! 模态框渲染：多服务器连接管理器、添加种子、种子属性、重命名、移动位置、
//! 添加/编辑 Tracker、自定义列表列、Transmission 远程选项与应用程序选项。
//!
//! 颜色一律通过 `ThemeTokensExt` 从 `ThemeTokens` 读取，零硬编码颜色。

use app_state::format::{format_size_smart, format_timestamp};
use core_model::{SortColumn, UiLanguage};
use gpui::prelude::*;
use gpui::{AnyElement, Context, SharedString, div, px};
use ui_kit::{MONO_FONT_FAMILY, ThemeTokens, ThemeTokensExt, UI_FONT_FAMILY};

use crate::i18n::tr;
use crate::window::{ActiveInput, ActiveModal, TransguiWindow};

impl TransguiWindow {
    fn field_row(
        &mut self,
        label: &str,
        id: &'static str,
        value: &str,
        placeholder: &'static str,
        target: ActiveInput,
        masked: bool,
        theme: &ThemeTokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(4.0))
            .w_full()
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(theme.text_muted_color())
                    .child(SharedString::from(label.to_string())),
            )
            .child(
                self.render_text_input_box(id, value, placeholder, target, masked, theme, cx)
                    .into_any_element(),
            )
            .into_any_element()
    }

    fn modal_cancel_button(
        &self,
        id: &'static str,
        theme: &ThemeTokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let lang = self.lang();
        div()
            .id(id)
            .px(px(12.0))
            .py(px(7.0))
            .bg(theme.bg_elevated_color())
            .border_1()
            .border_color(theme.border_subtle_color())
            .rounded(px(6.0))
            .cursor_pointer()
            .text_size(px(12.0))
            .text_color(theme.text_primary_color())
            .hover(|s| s.bg(theme.bg_row_hover_color()))
            .child(tr(lang, "Cancel", "取消"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.modal = ActiveModal::None;
                this.active_input = ActiveInput::None;
                cx.notify();
            }))
            .into_any_element()
    }

    pub(crate) fn render_modals(
        &mut self,
        theme: &ThemeTokens,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let modal = self.modal.clone();
        if matches!(modal, ActiveModal::None) {
            return None;
        }
        let lang = self.lang();

        let title = |text: &'static str| {
            div()
                .text_size(px(15.5))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.text_primary_color())
                .child(SharedString::from(text))
        };

        let primary_button = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .px(px(12.0))
                .py(px(7.0))
                .bg(theme.accent_primary_color())
                .rounded(px(6.0))
                .cursor_pointer()
                .text_size(px(12.0))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(theme.text_on_accent_color())
                .hover(|s| s.opacity(0.9))
                .child(label)
        };

        let secondary_button = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .px(px(11.0))
                .py(px(6.5))
                .bg(theme.bg_elevated_color())
                .border_1()
                .border_color(theme.border_subtle_color())
                .rounded(px(6.0))
                .cursor_pointer()
                .text_size(px(12.0))
                .text_color(theme.text_primary_color())
                .hover(|s| s.bg(theme.bg_row_hover_color()))
                .child(label)
        };

        let toggle_button = |id: &'static str, label: &'static str| {
            let (has_box, checked, clean_label) = if let Some(rest) = label.strip_prefix("[✓] ") {
                (true, true, rest)
            } else if let Some(rest) = label.strip_prefix("[ ] ") {
                (true, false, rest)
            } else {
                (false, false, label)
            };
            let mut btn = div()
                .id(id)
                .px(px(10.0))
                .py(px(6.0))
                .bg(theme.bg_elevated_color())
                .border_1()
                .border_color(theme.border_subtle_color())
                .rounded(px(5.0))
                .cursor_pointer()
                .text_size(px(12.0))
                .text_color(theme.text_primary_color())
                .hover(|s| s.bg(theme.bg_row_hover_color()));
            if has_box {
                btn = btn
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(crate::window::render_checkbox(checked, theme))
                    .child(clean_label);
            } else {
                btn = btn.child(clean_label);
            }
            btn
        };

        let footer = |left: AnyElement, right: AnyElement| {
            div()
                .flex()
                .flex_row()
                .justify_end()
                .items_center()
                .gap(px(8.0))
                .mt(px(4.0))
                .child(left)
                .child(right)
        };

        let dialog = match modal {
            ActiveModal::None => return None,

            // ==================== 1. 多服务器连接管理器 ====================
            ActiveModal::ConnectionManager {
                editing_id,
                is_new,
                tab,
                name,
                host,
                port,
                use_https,
                rpc_path,
                username,
                password,
                use_proxy,
                proxy_host,
                proxy_port,
                proxy_user,
                proxy_pass,
                path_map_text,
                down_speeds,
                up_speeds,
            } => {
                let profiles = self.state.config.profiles.clone();
                let active_profile_id = self.state.config.active_profile_id.clone();
                let can_delete = profiles.len() > 1 && editing_id.is_some() && !is_new;

                let mut list_items = div().id("conn-mgr-list").flex().flex_col().gap(px(4.0)).flex_1().overflow_y_scroll();
                for (idx, p) in profiles.into_iter().enumerate() {
                    let is_editing = !is_new && editing_id.as_deref() == Some(p.id.as_str());
                    let is_active = p.id == active_profile_id;
                    let pid = p.id.clone();
                    let sub = format!("{}:{}", p.host, p.port);
                    list_items = list_items.child(
                        div()
                            .id(("conn-mgr-item", idx))
                            .px(px(10.0))
                            .py(px(8.0))
                            .rounded(px(6.0))
                            .cursor_pointer()
                            .border_1()
                            .border_color(if is_editing {
                                theme.accent_primary_color()
                            } else {
                                theme.border_subtle_color().alpha(0.5)
                            })
                            .bg(if is_editing {
                                theme.bg_row_selected_color()
                            } else {
                                theme.bg_elevated_color()
                            })
                            .hover(|s| s.bg(theme.bg_row_hover_color()))
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.conn_manager_select_profile(&pid, cx);
                            }))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .text_color(theme.text_primary_color())
                                            .child(p.name),
                                    )
                                    .when(is_active, |d| {
                                        d.child(
                                            div()
                                                .size(px(7.0))
                                                .rounded_full()
                                                .bg(theme.status_seeding_color()),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .font_family(MONO_FONT_FAMILY)
                                    .text_size(px(10.5))
                                    .text_color(theme.text_muted_color())
                                    .child(sub),
                            ),
                    );
                }

                let left_col = div()
                    .w(px(220.0))
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .pr(px(14.0))
                    .border_r_1()
                    .border_color(theme.border_subtle_color())
                    .child(
                        div()
                            .text_size(px(11.0))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme.text_muted_color())
                            .child(tr(lang, "CONNECTIONS", "服务器列表")),
                    )
                    .child(list_items)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .id("conn-btn-new")
                                    .flex_1()
                                    .py(px(6.0))
                                    .rounded(px(6.0))
                                    .bg(theme.accent_primary_color())
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .text_size(px(11.5))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(theme.text_on_accent_color())
                                    .child(tr(lang, "+ New", "+ 新建"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.conn_manager_start_new(cx);
                                    })),
                            )
                            .child(
                                div()
                                    .id("conn-btn-dup")
                                    .px(px(9.0))
                                    .py(px(6.0))
                                    .rounded(px(6.0))
                                    .bg(theme.bg_elevated_color())
                                    .border_1()
                                    .border_color(theme.border_subtle_color())
                                    .cursor_pointer()
                                    .text_size(px(11.5))
                                    .text_color(theme.text_primary_color())
                                    .child(tr(lang, "Dup", "复制"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.conn_manager_duplicate(cx);
                                    })),
                            )
                            .child(
                                div()
                                    .id("conn-btn-del")
                                    .px(px(9.0))
                                    .py(px(6.0))
                                    .rounded(px(6.0))
                                    .bg(theme.bg_elevated_color())
                                    .border_1()
                                    .border_color(theme.border_subtle_color())
                                    .cursor_pointer()
                                    .text_size(px(11.5))
                                    .text_color(if can_delete {
                                        theme.status_error_color()
                                    } else {
                                        theme.text_muted_color().alpha(0.45)
                                    })
                                    .child(tr(lang, "Del", "删除"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if can_delete {
                                            this.conn_manager_delete(cx);
                                        }
                                    })),
                            ),
                    );

                let tab_labels = [
                    tr(lang, "Connection", "连接参数"),
                    tr(lang, "Proxy & Paths", "代理、路径与限速"),
                ];
                let tab_bar = div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(theme.border_subtle_color())
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(16.0))
                            .children(tab_labels.into_iter().enumerate().map(|(idx, lbl)| {
                                let active = tab == idx as u8;
                                div()
                                    .id(("conn-tab", idx))
                                    .pb(px(7.0))
                                    .border_b_2()
                                    .border_color(if active {
                                        theme.accent_primary_color()
                                    } else {
                                        theme.bg_surface_color().alpha(0.0)
                                    })
                                    .text_size(px(12.0))
                                    .font_weight(if active {
                                        gpui::FontWeight::SEMIBOLD
                                    } else {
                                        gpui::FontWeight::NORMAL
                                    })
                                    .text_color(if active {
                                        theme.accent_primary_color()
                                    } else {
                                        theme.text_muted_color()
                                    })
                                    .cursor_pointer()
                                    .child(lbl)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if let ActiveModal::ConnectionManager { tab, .. } =
                                            &mut this.modal
                                        {
                                            *tab = idx as u8;
                                        }
                                        cx.notify();
                                    }))
                            })),
                    )
                    .when(is_new, |d| {
                        d.child(
                            div()
                                .pb(px(6.0))
                                .text_size(px(11.0))
                                .text_color(theme.accent_primary_color())
                                .child(tr(lang, "Creating New Server", "新建服务器（不会覆盖已有）")),
                        )
                    });

                let mut form_body = div().flex().flex_col().gap(px(10.0)).flex_1();
                if tab == 0 {
                    form_body = form_body
                        .child(self.field_row(
                            tr(lang, "Connection Name", "连接名称"),
                            "conn-name",
                            &name,
                            "Home / NAS / Office",
                            ActiveInput::ConnName,
                            false,
                            theme,
                            cx,
                        ))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(10.0))
                                .child(div().flex_1().child(self.field_row(
                                    tr(lang, "Remote Host", "主机地址"),
                                    "conn-host",
                                    &host,
                                    "192.168.1.100 or domain",
                                    ActiveInput::ConnHost,
                                    false,
                                    theme,
                                    cx,
                                )))
                                .child(div().w(px(100.0)).flex_shrink_0().child(self.field_row(
                                    tr(lang, "Port", "端口"),
                                    "conn-port",
                                    &port,
                                    "9091",
                                    ActiveInput::ConnPort,
                                    false,
                                    theme,
                                    cx,
                                ))),
                        )
                        .child(self.field_row(
                            "RPC Path",
                            "conn-rpc",
                            &rpc_path,
                            "/transmission/rpc",
                            ActiveInput::ConnRpcPath,
                            false,
                            theme,
                            cx,
                        ))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(10.0))
                                .child(div().flex_1().child(self.field_row(
                                    tr(lang, "Username", "用户名"),
                                    "conn-user",
                                    &username,
                                    "Optional",
                                    ActiveInput::ConnUsername,
                                    false,
                                    theme,
                                    cx,
                                )))
                                .child(div().flex_1().child(self.field_row(
                                    tr(lang, "Password", "密码"),
                                    "conn-pass",
                                    &password,
                                    "Optional",
                                    ActiveInput::ConnPassword,
                                    true,
                                    theme,
                                    cx,
                                ))),
                        )
                        .child(
                            toggle_button(
                                "conn-ssl",
                                if use_https {
                                    tr(lang, "[✓] Use SSL (HTTPS)", "[✓] 使用 SSL (HTTPS)")
                                } else {
                                    tr(lang, "[ ] Use SSL (HTTPS)", "[ ] 使用 SSL (HTTPS)")
                                },
                            )
                            .w(px(220.0))
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let ActiveModal::ConnectionManager { use_https, .. } =
                                    &mut this.modal
                                {
                                    *use_https = !*use_https;
                                }
                                cx.notify();
                            })),
                        );
                } else {
                    form_body = form_body
                        .child(
                            toggle_button(
                                "conn-use-proxy",
                                if use_proxy {
                                    tr(lang, "[✓] Connect via HTTP Proxy", "[✓] 启用 HTTP 代理")
                                } else {
                                    tr(lang, "[ ] Connect via HTTP Proxy", "[ ] 启用 HTTP 代理")
                                },
                            )
                            .w(px(240.0))
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let ActiveModal::ConnectionManager { use_proxy, .. } =
                                    &mut this.modal
                                {
                                    *use_proxy = !*use_proxy;
                                }
                                cx.notify();
                            })),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(10.0))
                                .child(div().flex_1().child(self.field_row(
                                    tr(lang, "Proxy Host", "代理主机"),
                                    "conn-px-host",
                                    &proxy_host,
                                    "127.0.0.1",
                                    ActiveInput::ConnProxyHost,
                                    false,
                                    theme,
                                    cx,
                                )))
                                .child(div().w(px(96.0)).flex_shrink_0().child(self.field_row(
                                    tr(lang, "Proxy Port", "代理端口"),
                                    "conn-px-port",
                                    &proxy_port,
                                    "8080",
                                    ActiveInput::ConnProxyPort,
                                    false,
                                    theme,
                                    cx,
                                ))),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(10.0))
                                .child(div().flex_1().child(self.field_row(
                                    tr(lang, "Proxy User", "代理用户名"),
                                    "conn-px-user",
                                    &proxy_user,
                                    "Optional",
                                    ActiveInput::ConnProxyUser,
                                    false,
                                    theme,
                                    cx,
                                )))
                                .child(div().flex_1().child(self.field_row(
                                    tr(lang, "Proxy Password", "代理密码"),
                                    "conn-px-pass",
                                    &proxy_pass,
                                    "Optional",
                                    ActiveInput::ConnProxyPass,
                                    true,
                                    theme,
                                    cx,
                                ))),
                        )
                        .child(self.field_row(
                            tr(
                                lang,
                                "Path Mappings (remote=local; separate multiple with ';')",
                                "路径映射 (远程=本地，多组用分号 ; 分隔)",
                            ),
                            "conn-path-map",
                            &path_map_text,
                            r"/downloads=\\nas\downloads",
                            ActiveInput::ConnPathMap,
                            false,
                            theme,
                            cx,
                        ))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(10.0))
                                .child(div().flex_1().child(self.field_row(
                                    tr(lang, "Down Speed Presets (KB/s)", "快捷下载限速档位 (KB/s)"),
                                    "conn-dl-spd",
                                    &down_speeds,
                                    "50, 100, 250, 500, 1000, 2000",
                                    ActiveInput::ConnDownSpeeds,
                                    false,
                                    theme,
                                    cx,
                                )))
                                .child(div().flex_1().child(self.field_row(
                                    tr(lang, "Up Speed Presets (KB/s)", "快捷上传限速档位 (KB/s)"),
                                    "conn-ul-spd",
                                    &up_speeds,
                                    "20, 50, 100, 250, 500, 1000",
                                    ActiveInput::ConnUpSpeeds,
                                    false,
                                    theme,
                                    cx,
                                ))),
                        );
                }

                let right_col = div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(tab_bar)
                    .child(form_body)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_end()
                            .items_center()
                            .gap(px(8.0))
                            .pt(px(6.0))
                            .child(self.modal_cancel_button("conn-cancel", theme, cx))
                            .child(
                                secondary_button("conn-save-only", tr(lang, "Save", "仅保存"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.conn_manager_save(false, cx);
                                    })),
                            )
                            .child(
                                primary_button(
                                    "conn-save-connect",
                                    tr(lang, "Save & Connect", "保存并连接"),
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.conn_manager_save(true, cx);
                                })),
                            ),
                    );

                div()
                    .id("modal-card")
                    .w(px(720.0))
                    .h(px(470.0))
                    .bg(theme.bg_surface_color())
                    .border_1()
                    .border_color(theme.border_subtle_color())
                    .rounded(px(10.0))
                    .p(px(18.0))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(title(tr(
                        lang,
                        "Connection Manager",
                        "多服务器连接管理器",
                    )))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_1()
                            .min_h_0()
                            .gap(px(16.0))
                            .child(left_col)
                            .child(right_col),
                    )
            }

            // ==================== 2. 添加新 Torrent（另存为自定义文件名 + Template 筛选 + 文件勾选 + 目录历史） ====================
            ActiveModal::AddTorrent {
                uri,
                pending_files,
                download_dir,
                template,
                save_as,
                start_immediately,
                peer_limit,
            } => {
                let history = self.state.active_profile().folder_history;
                let free_space = self.state.free_space_bytes;
                let has_files = !pending_files.is_empty();
                let single_preview = if pending_files.len() == 1 {
                    pending_files.first().cloned()
                } else {
                    None
                };
                let modal_heading = match &single_preview {
                    Some(p) => format!(
                        "{} - {}",
                        tr(lang, "Add New Torrent", "添加新 Torrent"),
                        p.display_name
                    ),
                    None if has_files => format!(
                        "{} ({})",
                        tr(lang, "Add Torrent Files", "批量添加种子文件"),
                        pending_files.len()
                    ),
                    None => tr(
                        lang,
                        "Add Torrent (Magnet / URL / File)",
                        "添加种子 (磁力链接 / URL / 本地文件)",
                    )
                    .to_string(),
                };

                let mut card = div()
                    .id("modal-card")
                    .w(px(if has_files { 620.0 } else { 540.0 }))
                    .max_h(px(740.0))
                    .bg(theme.bg_surface_color())
                    .border_1()
                    .border_color(theme.border_subtle_color())
                    .rounded(px(10.0))
                    .p(px(20.0))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .text_size(px(15.0))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme.text_primary_color())
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(modal_heading),
                    );

                // 无本地文件时展示 Magnet / URL 输入框
                if !has_files {
                    card = card.child(self.field_row(
                        tr(
                            lang,
                            "Magnet Link / Torrent URL (supports multi-line paste)",
                            "磁力链接 / 种子 URL（支持多行批量粘贴）",
                        ),
                        "input-add-uri",
                        &uri,
                        "magnet:?xt=urn:btih:... or http(s)://...",
                        ActiveInput::AddUri,
                        false,
                        theme,
                        cx,
                    ));
                }

                // 多个本地种子文件时展示文件列表卡片
                if pending_files.len() > 1 {
                    let mut file_list = div()
                        .id("add-pending-files")
                        .max_h(px(130.0))
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .gap(px(5.0));
                    for (idx, preview) in pending_files.iter().enumerate() {
                        let meta_line = if preview.total_size > 0 {
                            format!(
                                "{} · {} {}",
                                format_size_smart(preview.total_size),
                                preview.file_count,
                                tr(lang, "file(s)", "个文件")
                            )
                        } else {
                            preview.path.display().to_string()
                        };
                        file_list = file_list.child(
                            div()
                                .px(px(10.0))
                                .py(px(6.0))
                                .rounded(px(6.0))
                                .bg(theme.bg_elevated_color())
                                .border_1()
                                .border_color(theme.accent_primary_color().alpha(0.45))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .child(
                                            div()
                                                .text_size(px(12.0))
                                                .font_weight(gpui::FontWeight::MEDIUM)
                                                .text_color(theme.text_primary_color())
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .text_ellipsis()
                                                .child(preview.display_name.clone()),
                                        )
                                        .child(
                                            div()
                                                .font_family(MONO_FONT_FAMILY)
                                                .text_size(px(10.5))
                                                .text_color(theme.text_muted_color())
                                                .child(meta_line),
                                        ),
                                )
                                .child(
                                    div()
                                        .id(("rm-pending-file", idx))
                                        .w(px(22.0))
                                        .h(px(22.0))
                                        .flex_shrink_0()
                                        .rounded(px(4.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .text_color(theme.text_muted_color())
                                        .hover(|s| {
                                            s.bg(theme.bg_row_hover_color())
                                                .text_color(theme.status_error_color())
                                        })
                                        .child("×")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if let ActiveModal::AddTorrent {
                                                pending_files,
                                                save_as,
                                                ..
                                            } = &mut this.modal
                                            {
                                                if idx < pending_files.len() {
                                                    pending_files.remove(idx);
                                                }
                                                if pending_files.len() == 1 {
                                                    *save_as =
                                                        pending_files[0].display_name.clone();
                                                }
                                            }
                                            cx.notify();
                                        })),
                                ),
                        );
                    }
                    card = card.child(file_list);
                }

                // 保存目录 + 快捷目录历史
                card = card.child(self.field_row(
                    tr(lang, "Destination Folder", "保存目录"),
                    "input-add-dir",
                    &download_dir,
                    "Leave empty for server default folder",
                    ActiveInput::AddDownloadDir,
                    false,
                    theme,
                    cx,
                ));

                if !history.is_empty() {
                    card = card.child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(5.0))
                            .children(history.into_iter().take(6).enumerate().map(|(i, dir)| {
                                let d_click = dir.clone();
                                div()
                                    .id(("add-hist-dir", i))
                                    .px(px(8.0))
                                    .py(px(3.0))
                                    .rounded(px(5.0))
                                    .bg(theme.bg_elevated_color())
                                    .border_1()
                                    .border_color(theme.border_subtle_color())
                                    .cursor_pointer()
                                    .font_family(MONO_FONT_FAMILY)
                                    .text_size(px(10.5))
                                    .text_color(theme.text_muted_color())
                                    .hover(|s| {
                                        s.text_color(theme.text_primary_color())
                                            .border_color(theme.accent_primary_color())
                                    })
                                    .child(dir)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if let ActiveModal::AddTorrent { download_dir, .. } =
                                            &mut this.modal
                                        {
                                            *download_dir = d_click.clone();
                                        }
                                        cx.notify();
                                    }))
                            })),
                    );
                }

                // 本地单种子：显示 Template 筛选 + 「另存为」自定义文件名 + Torrent 内容文件勾选列表
                if let Some(preview) = single_preview {
                    card = card
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_end()
                                .gap(px(8.0))
                                .child(div().flex_1().child(self.field_row(
                                    tr(lang, "Template (e.g. *.mp4;*.mkv)", "Template (筛选模板，如 *.mp4;*.mkv)"),
                                    "input-add-tpl",
                                    &template,
                                    "*.mp4;*.mkv",
                                    ActiveInput::AddTemplate,
                                    false,
                                    theme,
                                    cx,
                                )))
                                .child(
                                    div()
                                        .id("btn-apply-tpl")
                                        .h(px(32.0))
                                        .px(px(11.0))
                                        .rounded(px(6.0))
                                        .bg(theme.bg_elevated_color())
                                        .border_1()
                                        .border_color(theme.border_subtle_color())
                                        .flex()
                                        .items_center()
                                        .cursor_pointer()
                                        .text_size(px(11.5))
                                        .text_color(theme.text_primary_color())
                                        .hover(|s| s.bg(theme.bg_row_hover_color()))
                                        .child(tr(lang, "Match", "匹配选中"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.apply_add_torrent_template(cx);
                                        })),
                                ),
                        )
                        .child(self.field_row(
                            tr(
                                lang,
                                "Save as (custom folder/file name, Ctrl+A to replace)",
                                "另存为（自定义保存文件名/目录名，支持 Ctrl+A 全选替换）",
                            ),
                            "input-add-save-as",
                            &save_as,
                            "Custom name (leave unchanged to keep original)",
                            ActiveInput::AddSaveAs,
                            false,
                            theme,
                            cx,
                        ));

                    // Torrent 内容勾选列表（与原版完全一致）
                    if !preview.files.is_empty() {
                        let sel_size = preview.selected_size();
                        let tot_size = preview.total_size;
                        let sel_cnt = preview.selected_count();
                        let tot_cnt = preview.files.len();
                        let size_summary = format!(
                            "{}: {} / {} ({}/{})",
                            tr(lang, "Size", "大小"),
                            format_size_smart(sel_size),
                            format_size_smart(tot_size),
                            sel_cnt,
                            tot_cnt
                        );
                        let free_str = free_space.map(|b| {
                            format!(
                                "{}: {}",
                                tr(lang, "Free disk space", "可用磁盘空间"),
                                format_size_smart(b)
                            )
                        });

                        let mut files_box = div()
                            .id("add-torrent-files-list")
                            .max_h(px(180.0))
                            .overflow_y_scroll()
                            .flex()
                            .flex_col()
                            .gap(px(2.0));
                        for (f_idx, f) in preview.files.iter().take(200).enumerate() {
                            let wanted = f.wanted;
                            files_box = files_box.child(
                                div()
                                    .id(("add-file-row", f_idx))
                                    .h(px(26.0))
                                    .px(px(8.0))
                                    .rounded(px(4.0))
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.bg_row_hover_color()))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .text_size(px(11.5))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if let ActiveModal::AddTorrent { pending_files, .. } =
                                            &mut this.modal
                                        {
                                            if let Some(p0) = pending_files.first_mut() {
                                                if let Some(entry) = p0.files.get_mut(f_idx) {
                                                    entry.wanted = !entry.wanted;
                                                }
                                            }
                                        }
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .w(px(16.0))
                                            .flex_shrink_0()
                                            .text_color(if wanted {
                                                theme.accent_primary_color()
                                            } else {
                                                theme.text_muted_color()
                                            })
                                            .child(if wanted { "☑" } else { "☐" }),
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
                                            .child(f.path.clone()),
                                    )
                                    .child(
                                        div()
                                            .w(px(74.0))
                                            .flex_shrink_0()
                                            .flex()
                                            .justify_end()
                                            .font_family(MONO_FONT_FAMILY)
                                            .text_size(px(11.0))
                                            .text_color(theme.text_muted_color())
                                            .child(format_size_smart(f.length)),
                                    ),
                            );
                        }

                        card = card.child(
                            div()
                                .p(px(10.0))
                                .rounded(px(8.0))
                                .bg(theme.bg_elevated_color())
                                .border_1()
                                .border_color(theme.border_subtle_color())
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap(px(1.0))
                                                .child(
                                                    div()
                                                        .font_family(MONO_FONT_FAMILY)
                                                        .text_size(px(11.0))
                                                        .text_color(theme.text_primary_color())
                                                        .child(size_summary),
                                                )
                                                .children(free_str.map(|fs| {
                                                    div()
                                                        .font_family(MONO_FONT_FAMILY)
                                                        .text_size(px(10.5))
                                                        .text_color(theme.text_muted_color())
                                                        .child(fs)
                                                })),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .gap(px(6.0))
                                                .child(
                                                    secondary_button(
                                                        "add-files-all",
                                                        tr(lang, "Select All", "全选"),
                                                    )
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        if let ActiveModal::AddTorrent {
                                                            pending_files,
                                                            ..
                                                        } = &mut this.modal
                                                        {
                                                            if let Some(p0) =
                                                                pending_files.first_mut()
                                                            {
                                                                for f in &mut p0.files {
                                                                    f.wanted = true;
                                                                }
                                                            }
                                                        }
                                                        cx.notify();
                                                    })),
                                                )
                                                .child(
                                                    secondary_button(
                                                        "add-files-none",
                                                        tr(lang, "Select None", "取消选择"),
                                                    )
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        if let ActiveModal::AddTorrent {
                                                            pending_files,
                                                            ..
                                                        } = &mut this.modal
                                                        {
                                                            if let Some(p0) =
                                                                pending_files.first_mut()
                                                            {
                                                                for f in &mut p0.files {
                                                                    f.wanted = false;
                                                                }
                                                            }
                                                        }
                                                        cx.notify();
                                                    })),
                                                ),
                                        ),
                                )
                                .child(div().h(px(1.0)).w_full().bg(theme.border_subtle_color()))
                                .child(files_box),
                        );
                    }
                }

                card.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_end()
                        .gap(px(10.0))
                        .child(
                            toggle_button(
                                "toggle-add-start",
                                if start_immediately {
                                    tr(lang, "[✓] Start torrent", "[✓] 开始 Torrent")
                                } else {
                                    tr(lang, "[ ] Start torrent", "[ ] 开始 Torrent")
                                },
                            )
                            .flex_1()
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let ActiveModal::AddTorrent {
                                    start_immediately, ..
                                } = &mut this.modal
                                {
                                    *start_immediately = !*start_immediately;
                                }
                                cx.notify();
                            })),
                        )
                        .child(div().w(px(136.0)).flex_shrink_0().child(self.field_row(
                            tr(lang, "Peer Limit", "连接限制"),
                            "input-add-peers",
                            &peer_limit,
                            "50",
                            ActiveInput::AddPeerLimit,
                            false,
                            theme,
                            cx,
                        ))),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .pt(px(2.0))
                        .child(
                            div()
                                .id("btn-browse-torrent")
                                .px(px(10.0))
                                .py(px(6.0))
                                .rounded(px(6.0))
                                .bg(theme.bg_elevated_color())
                                .border_1()
                                .border_color(theme.border_subtle_color())
                                .cursor_pointer()
                                .text_size(px(11.5))
                                .text_color(theme.accent_primary_color())
                                .hover(|s| s.border_color(theme.accent_primary_color()))
                                .child(tr(lang, "Browse .torrent...", "选择 .torrent 文件..."))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.pick_and_add_torrent_file(cx);
                                })),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(self.modal_cancel_button("add-torrent-cancel", theme, cx))
                                .child(
                                    primary_button(
                                        "submit-add-torrent",
                                        tr(lang, "OK", "确定"),
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.submit_add_torrent(cx);
                                    })),
                                ),
                        ),
                )
            }

            // ==================== 3. 添加 / 编辑 Tracker ====================
            ActiveModal::AddTracker { url, .. } => div()
                .id("modal-card")
                .w(px(480.0))
                .bg(theme.bg_surface_color())
                .border_1()
                .border_color(theme.border_subtle_color())
                .rounded(px(10.0))
                .p(px(20.0))
                .shadow_lg()
                .flex()
                .flex_col()
                .gap(px(14.0))
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(title(tr(lang, "Add Tracker URL", "添加 Tracker")))
                .child(self.field_row(
                    "Tracker Announce URL",
                    "input-add-tracker-url",
                    &url,
                    "https://tracker.example.com/announce",
                    ActiveInput::AddTrackerUrl,
                    false,
                    theme,
                    cx,
                ))
                .child(footer(
                    self.modal_cancel_button("add-tracker-cancel", theme, cx),
                    primary_button("submit-add-tracker", tr(lang, "Add Tracker", "添加"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.submit_add_tracker(cx);
                        }))
                        .into_any_element(),
                )),

            ActiveModal::EditTracker { url, .. } => div()
                .id("modal-card")
                .w(px(500.0))
                .bg(theme.bg_surface_color())
                .border_1()
                .border_color(theme.border_subtle_color())
                .rounded(px(10.0))
                .p(px(20.0))
                .shadow_lg()
                .flex()
                .flex_col()
                .gap(px(14.0))
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(title(tr(lang, "Edit Tracker URL", "编辑 Tracker 地址")))
                .child(self.field_row(
                    "Tracker Announce URL",
                    "input-edit-tracker-url",
                    &url,
                    "https://tracker.example.com/announce",
                    ActiveInput::EditTrackerUrl,
                    false,
                    theme,
                    cx,
                ))
                .child(footer(
                    self.modal_cancel_button("edit-tracker-cancel", theme, cx),
                    primary_button("submit-edit-tracker", tr(lang, "Update", "更新"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.submit_edit_tracker(cx);
                        }))
                        .into_any_element(),
                )),

            // ==================== 4. 重命名种子 (`F2`) & 设置标签 (`F7`) ====================
            ActiveModal::SetLabels {
                title: lbl_title,
                labels,
                ..
            } => div()
                .id("modal-card")
                .w(px(460.0))
                .bg(theme.bg_surface_color())
                .border_1()
                .border_color(theme.border_subtle_color())
                .rounded(px(10.0))
                .p(px(20.0))
                .shadow_lg()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(title(tr(lang, "Set Labels", "设置标签 (Set labels)")))
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(theme.text_muted_color())
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(lbl_title),
                )
                .child(self.field_row(
                    tr(lang, "Labels (comma separated)", "标签（多个用英文逗号分隔）"),
                    "input-set-labels",
                    &labels,
                    "pt, movies, 4k",
                    ActiveInput::SetLabelsInput,
                    false,
                    theme,
                    cx,
                ))
                .child(footer(
                    self.modal_cancel_button("set-labels-cancel", theme, cx),
                    primary_button("submit-set-labels", tr(lang, "OK", "确定"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.submit_set_labels(cx);
                        }))
                        .into_any_element(),
                )),

            ActiveModal::RenameTorrent {
                old_path, new_name, ..
            } => div()
                .id("modal-card")
                .w(px(480.0))
                .bg(theme.bg_surface_color())
                .border_1()
                .border_color(theme.border_subtle_color())
                .rounded(px(10.0))
                .p(px(20.0))
                .shadow_lg()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(title(tr(lang, "Rename Torrent", "重命名种子")))
                .child(
                    div()
                        .font_family(MONO_FONT_FAMILY)
                        .text_size(px(11.5))
                        .text_color(theme.text_muted_color())
                        .child(old_path),
                )
                .child(self.field_row(
                    tr(lang, "New Name", "新名称"),
                    "input-rename-new",
                    &new_name,
                    "Enter new torrent name",
                    ActiveInput::RenameNewName,
                    false,
                    theme,
                    cx,
                ))
                .child(footer(
                    self.modal_cancel_button("rename-cancel", theme, cx),
                    primary_button("submit-rename", tr(lang, "Rename", "重命名"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.submit_rename(cx);
                        }))
                        .into_any_element(),
                )),

            // ==================== 5. 种子属性 (`Alt+Enter`) ====================
            ActiveModal::TorrentProperties {
                title: prop_title,
                honors_session_limits,
                download_limited,
                download_limit_kbps,
                upload_limited,
                upload_limit_kbps,
                seed_ratio_mode,
                seed_ratio_limit,
                seed_idle_mode,
                seed_idle_limit,
                peer_limit,
                bandwidth_priority,
                labels,
                ..
            } => {
                let ratio_mode_label = match seed_ratio_mode {
                    1 => tr(lang, "Ratio Mode: Single", "分享率模式：单种设定"),
                    2 => tr(lang, "Ratio Mode: Unlimited", "分享率模式：无限制"),
                    _ => tr(lang, "Ratio Mode: Global", "分享率模式：跟随全局"),
                };
                let idle_mode_label = match seed_idle_mode {
                    1 => tr(lang, "Idle Mode: Single", "空闲停止：单种设定"),
                    2 => tr(lang, "Idle Mode: Unlimited", "空闲停止：无限制"),
                    _ => tr(lang, "Idle Mode: Global", "空闲停止：跟随全局"),
                };

                let prio_row = {
                    let prio_btn = |id: &'static str, lbl: &'static str, val: i8| {
                        let active = bandwidth_priority == val;
                        div()
                            .id(id)
                            .flex_1()
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .border_1()
                            .border_color(if active {
                                theme.accent_primary_color()
                            } else {
                                theme.border_subtle_color()
                            })
                            .bg(if active {
                                theme.bg_row_selected_color()
                            } else {
                                theme.bg_elevated_color()
                            })
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .text_size(px(12.0))
                            .text_color(if active {
                                theme.accent_primary_color()
                            } else {
                                theme.text_primary_color()
                            })
                            .child(lbl)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let ActiveModal::TorrentProperties {
                                    bandwidth_priority, ..
                                } = &mut this.modal
                                {
                                    *bandwidth_priority = val;
                                }
                                cx.notify();
                            }))
                    };
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(8.0))
                        .child(prio_btn("prop-prio-low", tr(lang, "Low", "低"), -1))
                        .child(prio_btn("prop-prio-norm", tr(lang, "Normal", "普通"), 0))
                        .child(prio_btn("prop-prio-high", tr(lang, "High", "高"), 1))
                };

                div()
                    .id("modal-card")
                    .w(px(540.0))
                    .bg(theme.bg_surface_color())
                    .border_1()
                    .border_color(theme.border_subtle_color())
                    .rounded(px(10.0))
                    .p(px(20.0))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(px(11.0))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(title(tr(lang, "Torrent Properties", "种子属性")))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(theme.text_muted_color())
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(prop_title),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(theme.text_muted_color())
                                    .child(tr(lang, "Bandwidth Priority", "带宽优先级")),
                            )
                            .child(prio_row),
                    )
                    .child(
                        toggle_button(
                            "prop-honors",
                            if honors_session_limits {
                                tr(
                                    lang,
                                    "[✓] Honor global session speed limits",
                                    "[✓] 遵循全局会话速度限制",
                                )
                            } else {
                                tr(
                                    lang,
                                    "[ ] Honor global session speed limits",
                                    "[ ] 遵循全局会话速度限制",
                                )
                            },
                        )
                        .w_full()
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let ActiveModal::TorrentProperties {
                                honors_session_limits,
                                ..
                            } = &mut this.modal
                            {
                                *honors_session_limits = !*honors_session_limits;
                            }
                            cx.notify();
                        })),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_end()
                            .gap(px(8.0))
                            .child(
                                toggle_button(
                                    "prop-dl-en",
                                    if download_limited {
                                        tr(lang, "[✓] Limit download", "[✓] 限制下载速度")
                                    } else {
                                        tr(lang, "[ ] Limit download", "[ ] 限制下载速度")
                                    },
                                )
                                .w(px(185.0))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let ActiveModal::TorrentProperties {
                                        download_limited, ..
                                    } = &mut this.modal
                                    {
                                        *download_limited = !*download_limited;
                                    }
                                    cx.notify();
                                })),
                            )
                            .child(div().flex_1().child(self.field_row(
                                "KB/s",
                                "prop-dl-kbps",
                                &download_limit_kbps,
                                "0",
                                ActiveInput::PropDownLimit,
                                false,
                                theme,
                                cx,
                            ))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_end()
                            .gap(px(8.0))
                            .child(
                                toggle_button(
                                    "prop-ul-en",
                                    if upload_limited {
                                        tr(lang, "[✓] Limit upload", "[✓] 限制上传速度")
                                    } else {
                                        tr(lang, "[ ] Limit upload", "[ ] 限制上传速度")
                                    },
                                )
                                .w(px(185.0))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let ActiveModal::TorrentProperties {
                                        upload_limited, ..
                                    } = &mut this.modal
                                    {
                                        *upload_limited = !*upload_limited;
                                    }
                                    cx.notify();
                                })),
                            )
                            .child(div().flex_1().child(self.field_row(
                                "KB/s",
                                "prop-ul-kbps",
                                &upload_limit_kbps,
                                "0",
                                ActiveInput::PropUpLimit,
                                false,
                                theme,
                                cx,
                            ))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_end()
                            .gap(px(8.0))
                            .child(
                                toggle_button("prop-ratio-mode", ratio_mode_label)
                                    .w(px(210.0))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if let ActiveModal::TorrentProperties {
                                            seed_ratio_mode,
                                            ..
                                        } = &mut this.modal
                                        {
                                            *seed_ratio_mode = (*seed_ratio_mode + 1) % 3;
                                        }
                                        cx.notify();
                                    })),
                            )
                            .child(div().flex_1().child(self.field_row(
                                tr(lang, "Ratio Limit", "分享率上限"),
                                "prop-ratio-val",
                                &seed_ratio_limit,
                                "2.00",
                                ActiveInput::PropSeedRatio,
                                false,
                                theme,
                                cx,
                            ))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_end()
                            .gap(px(8.0))
                            .child(
                                toggle_button("prop-idle-mode", idle_mode_label)
                                    .w(px(210.0))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if let ActiveModal::TorrentProperties {
                                            seed_idle_mode, ..
                                        } = &mut this.modal
                                        {
                                            *seed_idle_mode = (*seed_idle_mode + 1) % 3;
                                        }
                                        cx.notify();
                                    })),
                            )
                            .child(div().flex_1().child(self.field_row(
                                tr(lang, "Idle Minutes", "空闲分钟"),
                                "prop-idle-val",
                                &seed_idle_limit,
                                "30",
                                ActiveInput::PropSeedIdle,
                                false,
                                theme,
                                cx,
                            ))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(10.0))
                            .child(div().w(px(130.0)).flex_shrink_0().child(self.field_row(
                                tr(lang, "Max Peers", "最大连接数"),
                                "prop-peers",
                                &peer_limit,
                                "50",
                                ActiveInput::PropPeerLimit,
                                false,
                                theme,
                                cx,
                            )))
                            .child(div().flex_1().child(self.field_row(
                                tr(lang, "Labels (comma separated)", "标签（英文逗号分隔）"),
                                "prop-labels",
                                &labels,
                                "pt, movies, 4k",
                                ActiveInput::PropLabels,
                                false,
                                theme,
                                cx,
                            ))),
                    )
                    .child(footer(
                        self.modal_cancel_button("prop-cancel", theme, cx),
                        primary_button("prop-save", tr(lang, "Apply", "应用"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.submit_torrent_properties(cx);
                            }))
                            .into_any_element(),
                    ))
            }

            // ==================== 6. 自定义列表列（19 列开关 + 上下排序） ====================
            ActiveModal::SetupColumns => {
                let cols = self.state.config.columns.clone();
                let total = cols.len();
                let mut rows = div()
                    .id("setup-cols-list")
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .max_h(px(360.0))
                    .overflow_y_scroll();

                for (idx, col) in cols.into_iter().enumerate() {
                    let is_name = col.id == SortColumn::Name;
                    let col_lbl = match lang {
                        UiLanguage::English => col.id.label_en(),
                        UiLanguage::Chinese => col.id.label_zh(),
                    };
                    rows = rows.child(
                        div()
                            .h(px(30.0))
                            .px(px(10.0))
                            .rounded(px(6.0))
                            .bg(theme.bg_elevated_color())
                            .border_1()
                            .border_color(theme.border_subtle_color().alpha(0.6))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .id(("col-toggle", idx))
                                    .flex_1()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .cursor_pointer()
                                    .text_size(px(12.0))
                                    .text_color(if col.visible {
                                        theme.text_primary_color()
                                    } else {
                                        theme.text_muted_color()
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.toggle_column_visible(idx, cx);
                                    }))
                                    .child(
                                        div()
                                            .text_color(if col.visible {
                                                theme.accent_primary_color()
                                            } else {
                                                theme.text_muted_color()
                                            })
                                            .child(if col.visible { "☑" } else { "☐" }),
                                    )
                                    .child(col_lbl)
                                    .when(is_name, |d| {
                                        d.child(
                                            div()
                                                .text_size(px(10.5))
                                                .text_color(theme.text_muted_color())
                                                .child(tr(lang, "(Required)", "（必选）")),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .id(("col-up", idx))
                                            .w(px(24.0))
                                            .h(px(22.0))
                                            .rounded(px(4.0))
                                            .bg(theme.bg_surface_color())
                                            .border_1()
                                            .border_color(theme.border_subtle_color())
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .text_size(px(11.0))
                                            .text_color(if idx > 0 {
                                                theme.text_primary_color()
                                            } else {
                                                theme.text_muted_color().alpha(0.35)
                                            })
                                            .child("↑")
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.move_column_order(idx, true, cx);
                                            })),
                                    )
                                    .child(
                                        div()
                                            .id(("col-down", idx))
                                            .w(px(24.0))
                                            .h(px(22.0))
                                            .rounded(px(4.0))
                                            .bg(theme.bg_surface_color())
                                            .border_1()
                                            .border_color(theme.border_subtle_color())
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .text_size(px(11.0))
                                            .text_color(if idx + 1 < total {
                                                theme.text_primary_color()
                                            } else {
                                                theme.text_muted_color().alpha(0.35)
                                            })
                                            .child("↓")
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.move_column_order(idx, false, cx);
                                            })),
                                    ),
                            ),
                    );
                }

                div()
                    .id("modal-card")
                    .w(px(440.0))
                    .bg(theme.bg_surface_color())
                    .border_1()
                    .border_color(theme.border_subtle_color())
                    .rounded(px(10.0))
                    .p(px(20.0))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(title(tr(lang, "Setup Columns", "自定义列表列")))
                    .child(rows)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_between()
                            .items_center()
                            .pt(px(4.0))
                            .child(
                                secondary_button(
                                    "cols-reset",
                                    tr(lang, "Reset Defaults", "恢复默认 10 列"),
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.reset_columns_default(cx);
                                })),
                            )
                            .child(
                                primary_button("cols-done", tr(lang, "Done", "完成")).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.modal = ActiveModal::None;
                                        cx.notify();
                                    }),
                                ),
                            ),
                    )
            }

            // ==================== 6b. GeoIP 数据库管理与手动更新 ====================
            ActiveModal::GeoIpManager {
                v4_url,
                v6_url,
                updating,
                status_text,
            } => {
                let db = rpc_core::geoip::geoip_status();
                let resolve_on = self.state.config.resolve_country;
                let flag_on = self.state.config.show_country_flag;
                let fmt_db = |info: &rpc_core::geoip::GeoIpFileInfo| match &info.path {
                    Some(p) => format!(
                        "{} ({}, {})",
                        p.display(),
                        format_size_smart(info.size_bytes),
                        format_timestamp(info.modified_ts)
                    ),
                    None => tr(lang, "Not loaded", "未加载").to_string(),
                };
                let flags_info = match &db.flags_dir {
                    Some(p) => p.display().to_string(),
                    None => tr(lang, "Not found", "未找到").to_string(),
                };

                div()
                    .id("modal-card")
                    .w(px(580.0))
                    .bg(theme.bg_surface_color())
                    .border_1()
                    .border_color(theme.border_subtle_color())
                    .rounded(px(10.0))
                    .p(px(20.0))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(title(tr(
                        lang,
                        "GeoIP Database Manager (IPv4 & IPv6)",
                        "GeoIP 数据库管理与更新 (IPv4 & IPv6)",
                    )))
                    .child(
                        div()
                            .p(px(12.0))
                            .rounded(px(8.0))
                            .bg(theme.bg_elevated_color())
                            .border_1()
                            .border_color(theme.border_subtle_color())
                            .flex()
                            .flex_col()
                            .gap(px(5.0))
                            .text_size(px(11.5))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .w(px(72.0))
                                            .flex_shrink_0()
                                            .text_color(theme.text_muted_color())
                                            .child("IPv4 DB"),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .font_family(MONO_FONT_FAMILY)
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .text_ellipsis()
                                            .text_color(theme.text_primary_color())
                                            .child(fmt_db(&db.v4)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .w(px(72.0))
                                            .flex_shrink_0()
                                            .text_color(theme.text_muted_color())
                                            .child("IPv6 DB"),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .font_family(MONO_FONT_FAMILY)
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .text_ellipsis()
                                            .text_color(theme.text_primary_color())
                                            .child(fmt_db(&db.v6)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .w(px(72.0))
                                            .flex_shrink_0()
                                            .text_color(theme.text_muted_color())
                                            .child(tr(lang, "Flags Dir", "旗帜目录")),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .font_family(MONO_FONT_FAMILY)
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .text_ellipsis()
                                            .text_color(theme.text_muted_color())
                                            .child(flags_info),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(8.0))
                            .child(
                                toggle_button(
                                    "geo-toggle-resolve",
                                    if resolve_on {
                                        tr(lang, "[✓] Resolve Country", "[✓] 解析所在国家/地区")
                                    } else {
                                        tr(lang, "[ ] Resolve Country", "[ ] 解析所在国家/地区")
                                    },
                                )
                                .flex_1()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.config.resolve_country =
                                        !this.state.config.resolve_country;
                                    this.persist_config();
                                    cx.notify();
                                })),
                            )
                            .child(
                                toggle_button(
                                    "geo-toggle-flag",
                                    if flag_on {
                                        tr(lang, "[✓] Show Country Flag", "[✓] 显示旗帜图标")
                                    } else {
                                        tr(lang, "[ ] Show Country Flag", "[ ] 显示旗帜图标")
                                    },
                                )
                                .flex_1()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.config.show_country_flag =
                                        !this.state.config.show_country_flag;
                                    this.persist_config();
                                    cx.notify();
                                })),
                            ),
                    )
                    .child(self.field_row(
                        tr(lang, "IPv4 GeoIP.dat / .dat.gz URL", "IPv4 GeoIP.dat / .dat.gz 更新地址"),
                        "input-geo-v4",
                        &v4_url,
                        rpc_core::geoip::DEFAULT_GEOIP_V4_URL,
                        ActiveInput::GeoIpV4Url,
                        false,
                        theme,
                        cx,
                    ))
                    .child(self.field_row(
                        tr(lang, "IPv6 GeoIPv6.dat / .dat.gz URL", "IPv6 GeoIPv6.dat / .dat.gz 更新地址"),
                        "input-geo-v6",
                        &v6_url,
                        rpc_core::geoip::DEFAULT_GEOIP_V6_URL,
                        ActiveInput::GeoIpV6Url,
                        false,
                        theme,
                        cx,
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                secondary_button(
                                    "geo-import-v4",
                                    tr(lang, "Import Local IPv4...", "导入本地 IPv4..."),
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.import_local_geoip(false, cx);
                                })),
                            )
                            .child(
                                secondary_button(
                                    "geo-import-v6",
                                    tr(lang, "Import Local IPv6...", "导入本地 IPv6..."),
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.import_local_geoip(true, cx);
                                })),
                            )
                            .child(
                                secondary_button(
                                    "geo-reload",
                                    tr(lang, "Reload", "重新加载"),
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let _ = rpc_core::geoip::reload_geoip_db();
                                    let cur_lang = this.lang();
                                    if let ActiveModal::GeoIpManager { status_text, .. } =
                                        &mut this.modal
                                    {
                                        *status_text = Some(
                                            tr(cur_lang, "✓ Reloaded local GeoIP databases", "✓ 已重新加载本地 GeoIP 库")
                                                .into(),
                                        );
                                    }
                                    cx.notify();
                                })),
                            ),
                    )
                    .children(status_text.map(|msg| {
                        div()
                            .text_size(px(11.5))
                            .text_color(theme.accent_primary_color())
                            .child(msg)
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_between()
                            .items_center()
                            .pt(px(4.0))
                            .child(
                                secondary_button(
                                    "geo-reset-urls",
                                    tr(lang, "Default URLs", "恢复默认地址"),
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let ActiveModal::GeoIpManager { v4_url, v6_url, .. } =
                                        &mut this.modal
                                    {
                                        *v4_url = rpc_core::geoip::DEFAULT_GEOIP_V4_URL.to_string();
                                        *v6_url = rpc_core::geoip::DEFAULT_GEOIP_V6_URL.to_string();
                                    }
                                    cx.notify();
                                })),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(px(8.0))
                                    .child(self.modal_cancel_button("geo-close", theme, cx))
                                    .child(
                                        primary_button(
                                            "geo-update-now",
                                            if updating {
                                                tr(lang, "Updating...", "更新中...")
                                            } else {
                                                tr(lang, "Update Online", "立即在线更新")
                                            },
                                        )
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.start_geoip_online_update(cx);
                                        })),
                                    ),
                            ),
                    )
            }

            // ==================== 6c. 快捷键一览 & 关于 ====================
            ActiveModal::Shortcuts => {
                let rows = [
                    ("Ctrl+K", tr(lang, "Focus Search Bar", "聚焦搜索框")),
                    ("Ctrl+N", tr(lang, "Add Torrent (Magnet / URL / File)", "添加种子")),
                    ("Ctrl+A", tr(lang, "Select All Filtered Torrents", "全选当前列表")),
                    ("Ctrl+Click / Shift+Click", tr(lang, "Multi-Select / Range Select", "多选 / 范围选择")),
                    ("Space / Double-Click", tr(lang, "Start / Pause Selected", "开始 / 暂停选中任务")),
                    ("Alt+Enter", tr(lang, "Torrent Properties", "种子属性")),
                    ("F2", tr(lang, "Rename Torrent", "重命名种子")),
                    ("Delete / Shift+Delete", tr(lang, "Remove / Remove & Delete Data", "移除 / 移除并删除本地数据")),
                    ("F5", tr(lang, "Refresh Now", "立即刷新")),
                    ("Alt+S", tr(lang, "Transmission Options", "Transmission 远程选项")),
                    ("Ctrl+F9", tr(lang, "Application Options", "应用程序选项")),
                    ("Tab / Shift+Tab", tr(lang, "Next / Previous Input Field", "弹窗内输入框顺序切换")),
                ];
                div()
                    .id("modal-card")
                    .w(px(480.0))
                    .bg(theme.bg_surface_color())
                    .border_1()
                    .border_color(theme.border_subtle_color())
                    .rounded(px(10.0))
                    .p(px(20.0))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(title(tr(lang, "Keyboard Shortcuts", "快捷键一览")))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(5.0))
                            .children(rows.into_iter().map(|(k, desc)| {
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .py(px(3.0))
                                    .border_b_1()
                                    .border_color(theme.border_subtle_color().alpha(0.4))
                                    .text_size(px(12.0))
                                    .child(
                                        div()
                                            .font_family(MONO_FONT_FAMILY)
                                            .text_color(theme.accent_primary_color())
                                            .child(k),
                                    )
                                    .child(div().text_color(theme.text_primary_color()).child(desc))
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .pt(px(4.0))
                            .child(
                                primary_button("shortcuts-ok", tr(lang, "Close", "关闭")).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.modal = ActiveModal::None;
                                        cx.notify();
                                    }),
                                ),
                            ),
                    )
            }

            ActiveModal::About => {
                let db = rpc_core::geoip::geoip_status();
                let cfg_path = app_state::AppConfig::config_path()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "—".to_string());
                let geo_summary = format!(
                    "IPv4: {} | IPv6: {}",
                    if db.v4.path.is_some() {
                        format_size_smart(db.v4.size_bytes)
                    } else {
                        "N/A".to_string()
                    },
                    if db.v6.path.is_some() {
                        format_size_smart(db.v6.size_bytes)
                    } else {
                        "N/A".to_string()
                    }
                );
                div()
                    .id("modal-card")
                    .w(px(460.0))
                    .bg(theme.bg_surface_color())
                    .border_1()
                    .border_color(theme.border_subtle_color())
                    .rounded(px(10.0))
                    .p(px(22.0))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(title("TransGUI RS v0.1.0 · MIT License"))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(theme.text_muted_color())
                            .child(tr(
                                lang,
                                "Native Pure-Rust + GPUI 0.3.0 Transmission Remote GUI client.",
                                "基于纯 Rust + GPUI 0.3.0 构建的原生 Transmission 远程客户端。",
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(theme.text_muted_color())
                            .child("GitHub: https://github.com/zhanglinku/transgui-rs"),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme.text_muted_color())
                            .child(tr(
                                lang,
                                "Inspired by Transmission Remote GUI (transmission-remote-gui/transgui, Yury Sidorov & contributors) — clean-room Rust + GPUI reimplementation.",
                                "致敬经典开源项目 Transmission Remote GUI (Yury Sidorov 及社区) — 基于 Rust + GPUI 独立重写。",
                            )),
                    )
                    .child(
                        div()
                            .p(px(12.0))
                            .rounded(px(8.0))
                            .bg(theme.bg_elevated_color())
                            .border_1()
                            .border_color(theme.border_subtle_color())
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .text_size(px(11.5))
                            .child(format!("Engine: Rust + GPUI 0.3.0 · Transmission RPC 4.1.5"))
                            .child(format!("GeoIP: {}", geo_summary))
                            .child(tr(
                                lang,
                                "GeoIP: Includes GeoLite2 data created by MaxMind (https://www.maxmind.com, CC BY-SA 4.0).",
                                "GeoIP：包含 MaxMind 提供的 GeoLite2 数据（CC BY-SA 4.0）。",
                            ))
                            .child(format!("Config: {}", cfg_path)),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .child(
                                primary_button("about-ok", tr(lang, "OK", "确定")).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.modal = ActiveModal::None;
                                        cx.notify();
                                    }),
                                ),
                            ),
                    )
            }

            // ==================== 7. 删除确认 ====================
            ActiveModal::RemoveConfirm {
                name,
                delete_local_data,
                ..
            } => div()
                .id("modal-card")
                .w(px(460.0))
                .bg(theme.bg_surface_color())
                .border_1()
                .border_color(theme.border_subtle_color())
                .rounded(px(10.0))
                .p(px(20.0))
                .shadow_lg()
                .flex()
                .flex_col()
                .gap(px(14.0))
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(title(tr(lang, "Remove Torrent", "删除种子")))
                .child(
                    div()
                        .text_size(px(13.0))
                        .text_color(theme.text_primary_color())
                        .child(name),
                )
                .child(
                    toggle_button(
                        "toggle-delete-local-data",
                        if delete_local_data {
                            tr(lang, "[✓] Also delete local data files", "[✓] 同时删除本地数据")
                        } else {
                            tr(lang, "[ ] Also delete local data files", "[ ] 同时删除本地数据")
                        },
                    )
                    .w_full()
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let ActiveModal::RemoveConfirm {
                            delete_local_data, ..
                        } = &mut this.modal
                        {
                            *delete_local_data = !*delete_local_data;
                        }
                        cx.notify();
                    })),
                )
                .child(footer(
                    self.modal_cancel_button("remove-torrent-cancel", theme, cx),
                    div()
                        .id("confirm-remove-torrent")
                        .px(px(12.0))
                        .py(px(7.0))
                        .bg(theme.status_error_color())
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .text_size(px(12.0))
                        .text_color(theme.text_on_accent_color())
                        .child(tr(lang, "Remove", "确认删除"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.confirm_remove_torrent(cx);
                        }))
                        .into_any_element(),
                )),

            // ==================== 8. 移动数据位置 ====================
            ActiveModal::MoveLocation {
                name,
                location,
                move_data,
                ..
            } => {
                let history = self.state.active_profile().folder_history;
                let mut card = div()
                    .id("modal-card")
                    .w(px(500.0))
                    .bg(theme.bg_surface_color())
                    .border_1()
                    .border_color(theme.border_subtle_color())
                    .rounded(px(10.0))
                    .p(px(20.0))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(title(tr(lang, "Set Data Location", "移动数据位置")))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(theme.text_muted_color())
                            .child(SharedString::from(name)),
                    )
                    .child(self.field_row(
                        tr(lang, "New Location (remote host path)", "新保存路径（远程主机目录）"),
                        "input-move-loc",
                        &location,
                        "/downloads",
                        ActiveInput::MoveLocationPath,
                        false,
                        theme,
                        cx,
                    ));

                if !history.is_empty() {
                    card = card.child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(6.0))
                            .children(history.into_iter().take(6).enumerate().map(|(i, dir)| {
                                let d_click = dir.clone();
                                div()
                                    .id(("move-hist-dir", i))
                                    .px(px(8.0))
                                    .py(px(3.0))
                                    .rounded(px(5.0))
                                    .bg(theme.bg_elevated_color())
                                    .border_1()
                                    .border_color(theme.border_subtle_color())
                                    .cursor_pointer()
                                    .font_family(MONO_FONT_FAMILY)
                                    .text_size(px(10.5))
                                    .text_color(theme.text_muted_color())
                                    .hover(|s| s.text_color(theme.text_primary_color()))
                                    .child(dir)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if let ActiveModal::MoveLocation { location, .. } =
                                            &mut this.modal
                                        {
                                            *location = d_click.clone();
                                        }
                                        cx.notify();
                                    }))
                            })),
                    );
                }

                card.child(
                    toggle_button(
                        "toggle-move-data",
                        if move_data {
                            tr(
                                lang,
                                "[✓] Move existing data files to new location",
                                "[✓] 同时移动现有数据文件",
                            )
                        } else {
                            tr(
                                lang,
                                "[ ] Move existing data files (search only)",
                                "[ ] 同时移动现有数据文件（仅查找新位置）",
                            )
                        },
                    )
                    .w_full()
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let ActiveModal::MoveLocation { move_data, .. } = &mut this.modal {
                            *move_data = !*move_data;
                        }
                        cx.notify();
                    })),
                )
                .child(footer(
                    self.modal_cancel_button("move-loc-cancel", theme, cx),
                    primary_button("submit-move-loc", tr(lang, "Set Location", "确定移动"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.submit_move_location(cx);
                        }))
                        .into_any_element(),
                ))
            }

            // ==================== 9. Transmission 远程选项（含加密与黑名单更新） ====================
            ActiveModal::TransmissionOptions {
                tab,
                download_dir,
                rename_partial_files,
                incomplete_dir_enabled,
                incomplete_dir,
                seed_ratio_limited,
                seed_ratio_limit,
                idle_seeding_limit_enabled,
                idle_seeding_limit,
                cache_size_mb,
                peer_port,
                peer_port_random_on_start,
                port_forwarding_enabled,
                dht_enabled,
                pex_enabled,
                lpd_enabled,
                utp_enabled,
                encryption,
                peer_limit_global,
                peer_limit_per_torrent,
                speed_limit_down_enabled,
                speed_limit_down_kbps,
                speed_limit_up_enabled,
                speed_limit_up_kbps,
                alt_speed_down_kbps,
                alt_speed_up_kbps,
                download_queue_enabled,
                download_queue_size,
                seed_queue_enabled,
                seed_queue_size,
                queue_stalled_enabled,
                queue_stalled_minutes,
                blocklist_enabled,
                blocklist_url,
                blocklist_size,
                blocklist_status,
                port_test_status,
            } => {
                let tabs = [
                    tr(lang, "Download", "下载"),
                    tr(lang, "Network", "网络"),
                    tr(lang, "Bandwidth", "带宽"),
                    tr(lang, "Queue & Blocklist", "队列与黑名单"),
                ];
                let tab_row = div()
                    .flex()
                    .flex_row()
                    .gap(px(16.0))
                    .border_b_1()
                    .border_color(theme.border_subtle_color())
                    .children(tabs.into_iter().enumerate().map(|(idx, label)| {
                        let active = tab == idx as u8;
                        div()
                            .id(("tx-opt-tab", idx))
                            .pb(px(8.0))
                            .border_b_2()
                            .border_color(if active {
                                theme.accent_primary_color()
                            } else {
                                theme.bg_surface_color().alpha(0.0)
                            })
                            .text_size(px(12.0))
                            .font_weight(if active {
                                gpui::FontWeight::SEMIBOLD
                            } else {
                                gpui::FontWeight::NORMAL
                            })
                            .text_color(if active {
                                theme.accent_primary_color()
                            } else {
                                theme.text_muted_color()
                            })
                            .cursor_pointer()
                            .child(label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let ActiveModal::TransmissionOptions { tab, .. } = &mut this.modal
                                {
                                    *tab = idx as u8;
                                }
                                cx.notify();
                            }))
                    }));

                let mut body = div().flex().flex_col().gap(px(10.0)).w_full();
                match tab {
                    0 => {
                        body = body
                            .child(self.field_row(
                                tr(lang, "Default Download Folder", "默认下载文件夹"),
                                "tx-dl-dir",
                                &download_dir,
                                "/downloads/complete",
                                ActiveInput::TxDownloadDir,
                                false,
                                theme,
                                cx,
                            ))
                            .child(
                                toggle_button(
                                    "tx-part",
                                    if rename_partial_files {
                                        tr(
                                            lang,
                                            "[✓] Append .part to incomplete files",
                                            "[✓] 未完成文件添加 .part 后缀",
                                        )
                                    } else {
                                        tr(
                                            lang,
                                            "[ ] Append .part to incomplete files",
                                            "[ ] 未完成文件添加 .part 后缀",
                                        )
                                    },
                                )
                                .w_full()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let ActiveModal::TransmissionOptions {
                                        rename_partial_files,
                                        ..
                                    } = &mut this.modal
                                    {
                                        *rename_partial_files = !*rename_partial_files;
                                    }
                                    cx.notify();
                                })),
                            )
                            .child(
                                toggle_button(
                                    "tx-inc-en",
                                    if incomplete_dir_enabled {
                                        tr(lang, "[✓] Use incomplete folder", "[✓] 启用未完成目录")
                                    } else {
                                        tr(lang, "[ ] Use incomplete folder", "[ ] 启用未完成目录")
                                    },
                                )
                                .w_full()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let ActiveModal::TransmissionOptions {
                                        incomplete_dir_enabled,
                                        ..
                                    } = &mut this.modal
                                    {
                                        *incomplete_dir_enabled = !*incomplete_dir_enabled;
                                    }
                                    cx.notify();
                                })),
                            )
                            .child(self.field_row(
                                tr(lang, "Incomplete Folder", "未完成目录"),
                                "tx-inc-dir",
                                &incomplete_dir,
                                "/downloads/incomplete",
                                ActiveInput::TxIncompleteDir,
                                false,
                                theme,
                                cx,
                            ))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_end()
                                    .gap(px(8.0))
                                    .child(
                                        toggle_button(
                                            "tx-ratio-en",
                                            if seed_ratio_limited {
                                                tr(lang, "[✓] Stop seeding at ratio", "[✓] 限制做种分享率")
                                            } else {
                                                tr(lang, "[ ] Stop seeding at ratio", "[ ] 限制做种分享率")
                                            },
                                        )
                                        .w(px(210.0))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let ActiveModal::TransmissionOptions {
                                                seed_ratio_limited,
                                                ..
                                            } = &mut this.modal
                                            {
                                                *seed_ratio_limited = !*seed_ratio_limited;
                                            }
                                            cx.notify();
                                        })),
                                    )
                                    .child(div().flex_1().child(self.field_row(
                                        tr(lang, "Ratio Limit", "分享率上限"),
                                        "tx-ratio-val",
                                        &seed_ratio_limit,
                                        "2.00",
                                        ActiveInput::TxSeedRatio,
                                        false,
                                        theme,
                                        cx,
                                    ))),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_end()
                                    .gap(px(8.0))
                                    .child(
                                        toggle_button(
                                            "tx-idle-en",
                                            if idle_seeding_limit_enabled {
                                                tr(lang, "[✓] Stop seeding if idle", "[✓] 空闲停止做种")
                                            } else {
                                                tr(lang, "[ ] Stop seeding if idle", "[ ] 空闲停止做种")
                                            },
                                        )
                                        .w(px(210.0))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let ActiveModal::TransmissionOptions {
                                                idle_seeding_limit_enabled,
                                                ..
                                            } = &mut this.modal
                                            {
                                                *idle_seeding_limit_enabled =
                                                    !*idle_seeding_limit_enabled;
                                            }
                                            cx.notify();
                                        })),
                                    )
                                    .child(div().flex_1().child(self.field_row(
                                        tr(lang, "Idle Minutes", "空闲分钟"),
                                        "tx-idle-val",
                                        &idle_seeding_limit,
                                        "30",
                                        ActiveInput::TxIdleMinutes,
                                        false,
                                        theme,
                                        cx,
                                    ))),
                            )
                            .child(self.field_row(
                                tr(lang, "Disk Cache Size (MB)", "磁盘缓存大小 (MB)"),
                                "tx-cache-mb",
                                &cache_size_mb,
                                "4",
                                ActiveInput::TxCacheSizeMb,
                                false,
                                theme,
                                cx,
                            ));
                    }
                    1 => {
                        let enc_label = match encryption.as_str() {
                            "required" => tr(lang, "Encryption: Required", "加密模式：强制加密 (Required)"),
                            "tolerated" => tr(lang, "Encryption: Tolerated", "加密模式：允许明文 (Tolerated)"),
                            _ => tr(lang, "Encryption: Preferred", "加密模式：优先加密 (Preferred)"),
                        };
                        body = body
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_end()
                                    .gap(px(8.0))
                                    .child(div().flex_1().child(self.field_row(
                                        tr(lang, "Incoming Peer Port", "传入连接端口"),
                                        "tx-port",
                                        &peer_port,
                                        "51413",
                                        ActiveInput::TxPeerPort,
                                        false,
                                        theme,
                                        cx,
                                    )))
                                    .child(
                                        div()
                                            .id("btn-port-test")
                                            .h(px(32.0))
                                            .px(px(12.0))
                                            .bg(theme.bg_elevated_color())
                                            .border_1()
                                            .border_color(theme.border_subtle_color())
                                            .rounded(px(6.0))
                                            .flex()
                                            .items_center()
                                            .cursor_pointer()
                                            .text_size(px(12.0))
                                            .child(tr(lang, "Test Port", "测试端口"))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.run_port_test(cx);
                                            })),
                                    ),
                            )
                            .children(port_test_status.map(|s| {
                                div()
                                    .text_size(px(11.0))
                                    .text_color(theme.accent_primary_color())
                                    .child(s)
                            }))
                            .child(
                                toggle_button(
                                    "tx-rand-port",
                                    if peer_port_random_on_start {
                                        tr(lang, "[✓] Randomize port on launch", "[✓] 启动时随机端口")
                                    } else {
                                        tr(lang, "[ ] Randomize port on launch", "[ ] 启动时随机端口")
                                    },
                                )
                                .w_full()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let ActiveModal::TransmissionOptions {
                                        peer_port_random_on_start,
                                        ..
                                    } = &mut this.modal
                                    {
                                        *peer_port_random_on_start = !*peer_port_random_on_start;
                                    }
                                    cx.notify();
                                })),
                            )
                            .child(
                                toggle_button(
                                    "tx-upnp",
                                    if port_forwarding_enabled {
                                        tr(
                                            lang,
                                            "[✓] Enable UPnP / NAT-PMP port forwarding",
                                            "[✓] 启用 UPnP / NAT-PMP 端口转发",
                                        )
                                    } else {
                                        tr(
                                            lang,
                                            "[ ] Enable UPnP / NAT-PMP port forwarding",
                                            "[ ] 启用 UPnP / NAT-PMP 端口转发",
                                        )
                                    },
                                )
                                .w_full()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let ActiveModal::TransmissionOptions {
                                        port_forwarding_enabled,
                                        ..
                                    } = &mut this.modal
                                    {
                                        *port_forwarding_enabled = !*port_forwarding_enabled;
                                    }
                                    cx.notify();
                                })),
                            )
                            .child(
                                toggle_button("tx-enc-cycle", enc_label)
                                    .w_full()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if let ActiveModal::TransmissionOptions {
                                            encryption, ..
                                        } = &mut this.modal
                                        {
                                            *encryption = match encryption.as_str() {
                                                "preferred" => "required".to_string(),
                                                "required" => "tolerated".to_string(),
                                                _ => "preferred".to_string(),
                                            };
                                        }
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(px(8.0))
                                    .child(
                                        toggle_button(
                                            "tx-dht",
                                            if dht_enabled { "[✓] DHT" } else { "[ ] DHT" },
                                        )
                                        .flex_1()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let ActiveModal::TransmissionOptions {
                                                dht_enabled,
                                                ..
                                            } = &mut this.modal
                                            {
                                                *dht_enabled = !*dht_enabled;
                                            }
                                            cx.notify();
                                        })),
                                    )
                                    .child(
                                        toggle_button(
                                            "tx-pex",
                                            if pex_enabled { "[✓] PEX" } else { "[ ] PEX" },
                                        )
                                        .flex_1()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let ActiveModal::TransmissionOptions {
                                                pex_enabled,
                                                ..
                                            } = &mut this.modal
                                            {
                                                *pex_enabled = !*pex_enabled;
                                            }
                                            cx.notify();
                                        })),
                                    )
                                    .child(
                                        toggle_button(
                                            "tx-lpd",
                                            if lpd_enabled { "[✓] LPD" } else { "[ ] LPD" },
                                        )
                                        .flex_1()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let ActiveModal::TransmissionOptions {
                                                lpd_enabled,
                                                ..
                                            } = &mut this.modal
                                            {
                                                *lpd_enabled = !*lpd_enabled;
                                            }
                                            cx.notify();
                                        })),
                                    )
                                    .child(
                                        toggle_button(
                                            "tx-utp",
                                            if utp_enabled { "[✓] µTP" } else { "[ ] µTP" },
                                        )
                                        .flex_1()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let ActiveModal::TransmissionOptions {
                                                utp_enabled,
                                                ..
                                            } = &mut this.modal
                                            {
                                                *utp_enabled = !*utp_enabled;
                                            }
                                            cx.notify();
                                        })),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(px(8.0))
                                    .child(div().flex_1().child(self.field_row(
                                        tr(lang, "Global Max Peers", "全局最大连接数"),
                                        "tx-peer-global",
                                        &peer_limit_global,
                                        "200",
                                        ActiveInput::TxPeerLimitGlobal,
                                        false,
                                        theme,
                                        cx,
                                    )))
                                    .child(div().flex_1().child(self.field_row(
                                        tr(lang, "Max Peers Per Torrent", "单种最大连接数"),
                                        "tx-peer-single",
                                        &peer_limit_per_torrent,
                                        "50",
                                        ActiveInput::TxPeerLimitPerTorrent,
                                        false,
                                        theme,
                                        cx,
                                    ))),
                            );
                    }
                    2 => {
                        body = body
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_end()
                                    .gap(px(8.0))
                                    .child(
                                        toggle_button(
                                            "tx-dl-lim-en",
                                            if speed_limit_down_enabled {
                                                tr(lang, "[✓] Limit download", "[✓] 限制下载速度")
                                            } else {
                                                tr(lang, "[ ] Limit download", "[ ] 限制下载速度")
                                            },
                                        )
                                        .w(px(195.0))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let ActiveModal::TransmissionOptions {
                                                speed_limit_down_enabled,
                                                ..
                                            } = &mut this.modal
                                            {
                                                *speed_limit_down_enabled =
                                                    !*speed_limit_down_enabled;
                                            }
                                            cx.notify();
                                        })),
                                    )
                                    .child(div().flex_1().child(self.field_row(
                                        tr(lang, "Download Limit (KB/s)", "下载限速 (KB/s)"),
                                        "tx-dl-lim",
                                        &speed_limit_down_kbps,
                                        "0",
                                        ActiveInput::TxSpeedDown,
                                        false,
                                        theme,
                                        cx,
                                    ))),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_end()
                                    .gap(px(8.0))
                                    .child(
                                        toggle_button(
                                            "tx-ul-lim-en",
                                            if speed_limit_up_enabled {
                                                tr(lang, "[✓] Limit upload", "[✓] 限制上传速度")
                                            } else {
                                                tr(lang, "[ ] Limit upload", "[ ] 限制上传速度")
                                            },
                                        )
                                        .w(px(195.0))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let ActiveModal::TransmissionOptions {
                                                speed_limit_up_enabled,
                                                ..
                                            } = &mut this.modal
                                            {
                                                *speed_limit_up_enabled = !*speed_limit_up_enabled;
                                            }
                                            cx.notify();
                                        })),
                                    )
                                    .child(div().flex_1().child(self.field_row(
                                        tr(lang, "Upload Limit (KB/s)", "上传限速 (KB/s)"),
                                        "tx-ul-lim",
                                        &speed_limit_up_kbps,
                                        "0",
                                        ActiveInput::TxSpeedUp,
                                        false,
                                        theme,
                                        cx,
                                    ))),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(px(8.0))
                                    .child(div().flex_1().child(self.field_row(
                                        tr(lang, "Alt Down Limit (KB/s)", "备用下载限速 (KB/s)"),
                                        "tx-alt-dl",
                                        &alt_speed_down_kbps,
                                        "50",
                                        ActiveInput::TxAltDown,
                                        false,
                                        theme,
                                        cx,
                                    )))
                                    .child(div().flex_1().child(self.field_row(
                                        tr(lang, "Alt Up Limit (KB/s)", "备用上传限速 (KB/s)"),
                                        "tx-alt-ul",
                                        &alt_speed_up_kbps,
                                        "50",
                                        ActiveInput::TxAltUp,
                                        false,
                                        theme,
                                        cx,
                                    ))),
                            );
                    }
                    _ => {
                        body = body
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_end()
                                    .gap(px(8.0))
                                    .child(
                                        toggle_button(
                                            "tx-dq-en",
                                            if download_queue_enabled {
                                                tr(lang, "[✓] Download queue", "[✓] 启用下载队列")
                                            } else {
                                                tr(lang, "[ ] Download queue", "[ ] 启用下载队列")
                                            },
                                        )
                                        .w(px(195.0))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let ActiveModal::TransmissionOptions {
                                                download_queue_enabled,
                                                ..
                                            } = &mut this.modal
                                            {
                                                *download_queue_enabled = !*download_queue_enabled;
                                            }
                                            cx.notify();
                                        })),
                                    )
                                    .child(div().flex_1().child(self.field_row(
                                        tr(lang, "Max Active Downloads", "最大同时下载数"),
                                        "tx-dq-size",
                                        &download_queue_size,
                                        "5",
                                        ActiveInput::TxDownloadQueueSize,
                                        false,
                                        theme,
                                        cx,
                                    ))),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_end()
                                    .gap(px(8.0))
                                    .child(
                                        toggle_button(
                                            "tx-sq-en",
                                            if seed_queue_enabled {
                                                tr(lang, "[✓] Seed queue", "[✓] 启用做种队列")
                                            } else {
                                                tr(lang, "[ ] Seed queue", "[ ] 启用做种队列")
                                            },
                                        )
                                        .w(px(195.0))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let ActiveModal::TransmissionOptions {
                                                seed_queue_enabled,
                                                ..
                                            } = &mut this.modal
                                            {
                                                *seed_queue_enabled = !*seed_queue_enabled;
                                            }
                                            cx.notify();
                                        })),
                                    )
                                    .child(div().flex_1().child(self.field_row(
                                        tr(lang, "Max Active Seeds", "最大同时做种数"),
                                        "tx-sq-size",
                                        &seed_queue_size,
                                        "10",
                                        ActiveInput::TxSeedQueueSize,
                                        false,
                                        theme,
                                        cx,
                                    ))),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_end()
                                    .gap(px(8.0))
                                    .child(
                                        toggle_button(
                                            "tx-stall-en",
                                            if queue_stalled_enabled {
                                                tr(lang, "[✓] Stalled queue timeout", "[✓] 停滞移出队列")
                                            } else {
                                                tr(lang, "[ ] Stalled queue timeout", "[ ] 停滞移出队列")
                                            },
                                        )
                                        .w(px(195.0))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let ActiveModal::TransmissionOptions {
                                                queue_stalled_enabled,
                                                ..
                                            } = &mut this.modal
                                            {
                                                *queue_stalled_enabled = !*queue_stalled_enabled;
                                            }
                                            cx.notify();
                                        })),
                                    )
                                    .child(div().flex_1().child(self.field_row(
                                        tr(lang, "Stalled Minutes", "无响应超时 (分钟)"),
                                        "tx-stall-min",
                                        &queue_stalled_minutes,
                                        "30",
                                        ActiveInput::TxStalledMinutes,
                                        false,
                                        theme,
                                        cx,
                                    ))),
                            )
                            .child(div().h(px(1.0)).w_full().bg(theme.border_subtle_color()))
                            .child(
                                toggle_button(
                                    "tx-blk-en",
                                    if blocklist_enabled {
                                        tr(lang, "[✓] Enable IP Blocklist", "[✓] 启用 IP 黑名单")
                                    } else {
                                        tr(lang, "[ ] Enable IP Blocklist", "[ ] 启用 IP 黑名单")
                                    },
                                )
                                .w_full()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let ActiveModal::TransmissionOptions {
                                        blocklist_enabled, ..
                                    } = &mut this.modal
                                    {
                                        *blocklist_enabled = !*blocklist_enabled;
                                    }
                                    cx.notify();
                                })),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_end()
                                    .gap(px(8.0))
                                    .child(div().flex_1().child(self.field_row(
                                        tr(lang, "Blocklist URL", "黑名单订阅地址"),
                                        "tx-blk-url",
                                        &blocklist_url,
                                        "https://...",
                                        ActiveInput::TxBlocklistUrl,
                                        false,
                                        theme,
                                        cx,
                                    )))
                                    .child(
                                        div()
                                            .id("btn-blk-update")
                                            .h(px(32.0))
                                            .px(px(11.0))
                                            .bg(theme.bg_elevated_color())
                                            .border_1()
                                            .border_color(theme.border_subtle_color())
                                            .rounded(px(6.0))
                                            .flex()
                                            .items_center()
                                            .cursor_pointer()
                                            .text_size(px(11.5))
                                            .text_color(theme.accent_primary_color())
                                            .child(tr(lang, "Update", "更新黑名单"))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.run_blocklist_update(cx);
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(theme.text_muted_color())
                                    .child(blocklist_status.unwrap_or_else(|| {
                                        format!(
                                            "{}: {}",
                                            tr(lang, "Blocklist rules", "当前规则数"),
                                            blocklist_size
                                        )
                                    })),
                            );
                    }
                }

                div()
                    .id("modal-card")
                    .w(px(560.0))
                    .bg(theme.bg_surface_color())
                    .border_1()
                    .border_color(theme.border_subtle_color())
                    .rounded(px(10.0))
                    .p(px(20.0))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(title(tr(lang, "Transmission Options", "Transmission 选项")))
                    .child(tab_row)
                    .child(body)
                    .child(footer(
                        self.modal_cancel_button("tx-opt-cancel", theme, cx),
                        primary_button("submit-tx-opt", tr(lang, "Save", "确定"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.submit_transmission_options(cx);
                            }))
                            .into_any_element(),
                    ))
            }

            // ==================== 10. 应用程序选项 ====================
            ActiveModal::AppOptions {
                tab,
                poll_seconds,
                min_poll_seconds,
                use_avg_speed_eta,
                show_add_dialog,
                delete_torrent_after_add,
                watch_clipboard,
                map_remote,
                map_local,
            } => {
                let tabs = [
                    tr(lang, "General", "常规"),
                    tr(lang, "Global Path Mapping", "全局路径映射"),
                ];
                let tab_row = div()
                    .flex()
                    .flex_row()
                    .gap(px(16.0))
                    .border_b_1()
                    .border_color(theme.border_subtle_color())
                    .children(tabs.into_iter().enumerate().map(|(idx, label)| {
                        let active = tab == idx as u8;
                        div()
                            .id(("app-opt-tab", idx))
                            .pb(px(8.0))
                            .border_b_2()
                            .border_color(if active {
                                theme.accent_primary_color()
                            } else {
                                theme.bg_surface_color().alpha(0.0)
                            })
                            .text_size(px(12.0))
                            .font_weight(if active {
                                gpui::FontWeight::SEMIBOLD
                            } else {
                                gpui::FontWeight::NORMAL
                            })
                            .text_color(if active {
                                theme.accent_primary_color()
                            } else {
                                theme.text_muted_color()
                            })
                            .cursor_pointer()
                            .child(label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let ActiveModal::AppOptions { tab, .. } = &mut this.modal {
                                    *tab = idx as u8;
                                }
                                cx.notify();
                            }))
                    }));

                let mut body = div().flex().flex_col().gap(px(10.0)).w_full();
                if tab == 0 {
                    body = body
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(8.0))
                                .child(div().flex_1().child(self.field_row(
                                    tr(lang, "Refresh Interval (sec)", "数据刷新频率 (秒)"),
                                    "app-poll-sec",
                                    &poll_seconds,
                                    "2",
                                    ActiveInput::AppPollSeconds,
                                    false,
                                    theme,
                                    cx,
                                )))
                                .child(div().flex_1().child(self.field_row(
                                    tr(lang, "Minimized Refresh (sec)", "最小化刷新频率 (秒)"),
                                    "app-min-poll-sec",
                                    &min_poll_seconds,
                                    "20",
                                    ActiveInput::AppMinPollSeconds,
                                    false,
                                    theme,
                                    cx,
                                ))),
                        )
                        .child(
                            toggle_button(
                                "app-lang-toggle",
                                match lang {
                                    UiLanguage::English => "Interface Language: English (click to switch to 简体中文)",
                                    UiLanguage::Chinese => "界面语言：简体中文（点击切换为 English）",
                                },
                            )
                            .w_full()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_language(cx);
                            })),
                        )
                        .child(
                            toggle_button(
                                "app-avg-eta",
                                if use_avg_speed_eta {
                                    tr(
                                        lang,
                                        "[✓] Use average speed for ETA calculation",
                                        "[✓] 计算剩余时间时使用平均传输速度",
                                    )
                                } else {
                                    tr(
                                        lang,
                                        "[ ] Use average speed for ETA calculation",
                                        "[ ] 计算剩余时间时使用平均传输速度",
                                    )
                                },
                            )
                            .w_full()
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let ActiveModal::AppOptions {
                                    use_avg_speed_eta, ..
                                } = &mut this.modal
                                {
                                    *use_avg_speed_eta = !*use_avg_speed_eta;
                                }
                                cx.notify();
                            })),
                        )
                        .child(
                            toggle_button(
                                "app-show-add",
                                if show_add_dialog {
                                    tr(
                                        lang,
                                        "[✓] Show options dialog when adding torrent",
                                        "[✓] 添加新 Torrent 时显示下载选项",
                                    )
                                } else {
                                    tr(
                                        lang,
                                        "[ ] Show options dialog when adding torrent",
                                        "[ ] 添加新 Torrent 时显示下载选项",
                                    )
                                },
                            )
                            .w_full()
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let ActiveModal::AppOptions {
                                    show_add_dialog, ..
                                } = &mut this.modal
                                {
                                    *show_add_dialog = !*show_add_dialog;
                                }
                                cx.notify();
                            })),
                        )
                        .child(
                            toggle_button(
                                "app-del-tor",
                                if delete_torrent_after_add {
                                    tr(
                                        lang,
                                        "[✓] Delete .torrent file after successful add",
                                        "[✓] 成功添加任务后删除 .torrent 文件",
                                    )
                                } else {
                                    tr(
                                        lang,
                                        "[ ] Delete .torrent file after successful add",
                                        "[ ] 成功添加任务后删除 .torrent 文件",
                                    )
                                },
                            )
                            .w_full()
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let ActiveModal::AppOptions {
                                    delete_torrent_after_add,
                                    ..
                                } = &mut this.modal
                                {
                                    *delete_torrent_after_add = !*delete_torrent_after_add;
                                }
                                cx.notify();
                            })),
                        )
                        .child(
                            toggle_button(
                                "app-watch-clip",
                                if watch_clipboard {
                                    tr(
                                        lang,
                                        "[✓] Watch clipboard for magnet / torrent links",
                                        "[✓] 自动监测剪贴板中的磁力链接",
                                    )
                                } else {
                                    tr(
                                        lang,
                                        "[ ] Watch clipboard for magnet / torrent links",
                                        "[ ] 自动监测剪贴板中的磁力链接",
                                    )
                                },
                            )
                            .w_full()
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let ActiveModal::AppOptions {
                                    watch_clipboard, ..
                                } = &mut this.modal
                                {
                                    *watch_clipboard = !*watch_clipboard;
                                }
                                cx.notify();
                            })),
                        );
                } else {
                    body = body
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(theme.text_muted_color())
                                .child(tr(
                                    lang,
                                    "Fallback remote-to-local path mapping (per-server mappings in Connection Manager take precedence).",
                                    "全局兜底路径映射（在「连接管理器 → 代理与路径」中可按单台服务器分别配置多条映射）。",
                                )),
                        )
                        .child(self.field_row(
                            tr(lang, "Remote Path Prefix", "远程路径前缀"),
                            "app-map-remote",
                            &map_remote,
                            "/downloads",
                            ActiveInput::AppMapRemote,
                            false,
                            theme,
                            cx,
                        ))
                        .child(self.field_row(
                            tr(lang, "Local Path Prefix", "本地路径前缀"),
                            "app-map-local",
                            &map_local,
                            r"\\nas\downloads",
                            ActiveInput::AppMapLocal,
                            false,
                            theme,
                            cx,
                        ));
                }

                div()
                    .id("modal-card")
                    .w(px(500.0))
                    .bg(theme.bg_surface_color())
                    .border_1()
                    .border_color(theme.border_subtle_color())
                    .rounded(px(10.0))
                    .p(px(20.0))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(title(tr(lang, "Application Options", "应用程序选项")))
                    .child(tab_row)
                    .child(body)
                    .child(footer(
                        self.modal_cancel_button("app-opt-cancel", theme, cx),
                        primary_button("submit-app-opt", tr(lang, "Save", "确定"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.submit_app_options(cx);
                            }))
                            .into_any_element(),
                    ))
            }
        };

        let dialog = dialog.on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        });

        Some(
            div()
                .id("modal-backdrop")
                .absolute()
                .inset_0()
                .bg(theme.bg_canvas_color().alpha(0.72))
                .flex()
                .items_center()
                .justify_center()
                .font_family(UI_FONT_FAMILY)
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.text_edit.borrow_mut().dragging = None;
                        // 仅允许纯信息展示弹窗点击空白遮罩关闭；添加种子与所有表单弹窗需点「取消」或按 Esc 关闭，防止误点丢失输入
                        if matches!(this.modal, ActiveModal::About | ActiveModal::Shortcuts) {
                            this.modal = ActiveModal::None;
                            this.active_input = ActiveInput::None;
                            cx.notify();
                        }
                    }),
                )
                .child(dialog)
                .into_any_element(),
        )
    }
}
