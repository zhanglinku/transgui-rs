use gpui::prelude::*;
use gpui::{Context, IntoElement, MouseButton, MouseDownEvent, div, px};

use app_state::format::{format_size_smart, format_speed_table};
use ui_kit::{
    gpui_ext::{MONO_FONT_FAMILY, ThemeTokensExt, keycap},
    theme::ThemeTokens,
};

use crate::i18n::tr;
use crate::TransguiWindow;

impl TransguiWindow {
    pub(crate) fn render_statusbar(
        &mut self,
        theme: &ThemeTokens,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let profile = self.state.active_profile();

        let version_text = if self.state.connected {
            self.state
                .server_version
                .as_ref()
                .map(|v| {
                    let clean = v.split_whitespace().next().unwrap_or(v);
                    format!("Transmission {}", clean)
                })
                .unwrap_or_else(|| "Transmission".to_string())
        } else {
            tr(lang, "Disconnected", "未连接").to_string()
        };

        let (down, up) = self.state.total_speeds();
        let down_color = if down > 0 {
            theme.status_downloading_color()
        } else {
            theme.text_muted_color()
        };
        let up_color = if up > 0 {
            theme.status_seeding_color()
        } else {
            theme.text_muted_color()
        };

        let info = self.state.session_info.as_ref();
        let down_lim_suffix = match info {
            Some(s) if s.alt_speed_enabled => format!(" [Alt {}K]", s.alt_speed_down_kbps),
            Some(s) if s.speed_limit_down_enabled => format!(" [{}K]", s.speed_limit_down_kbps),
            _ => String::new(),
        };
        let up_lim_suffix = match info {
            Some(s) if s.alt_speed_enabled => format!(" [Alt {}K]", s.alt_speed_up_kbps),
            Some(s) if s.speed_limit_up_enabled => format!(" [{}K]", s.speed_limit_up_kbps),
            _ => String::new(),
        };

        let dot = || {
            div()
                .text_color(theme.border_subtle_color())
                .child("·")
        };

        let mut left = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .child(div().child(version_text))
            .child(dot())
            .child(
                div()
                    .font_family(MONO_FONT_FAMILY)
                    .child(format!("{}:{}", profile.host, profile.port)),
            )
            .child(dot())
            .child(
                div()
                    .id("sb-down-speed")
                    .cursor_pointer()
                    .font_family(MONO_FONT_FAMILY)
                    .text_color(down_color)
                    .hover(|s| s.text_color(theme.text_primary_color()))
                    .child(format!(
                        "↓ {}{}",
                        format_speed_table(down),
                        down_lim_suffix
                    ))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                            let was_open = this.speed_menu.is_some();
                            this.close_all_popups();
                            if !was_open {
                                this.speed_menu = Some((ev.position, true));
                            }
                            cx.notify();
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                            this.close_all_popups();
                            this.speed_menu = Some((ev.position, true));
                            cx.notify();
                        }),
                    ),
            )
            .child(dot())
            .child(
                div()
                    .id("sb-up-speed")
                    .cursor_pointer()
                    .font_family(MONO_FONT_FAMILY)
                    .text_color(up_color)
                    .hover(|s| s.text_color(theme.text_primary_color()))
                    .child(format!("↑ {}{}", format_speed_table(up), up_lim_suffix))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                            let was_open = this.speed_menu.is_some();
                            this.close_all_popups();
                            if !was_open {
                                this.speed_menu = Some((ev.position, true));
                            }
                            cx.notify();
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                            this.close_all_popups();
                            this.speed_menu = Some((ev.position, true));
                            cx.notify();
                        }),
                    ),
            );

        if let Some(free) = self.state.free_space_bytes {
            left = left.child(dot()).child(
                div()
                    .font_family(MONO_FONT_FAMILY)
                    .child(format!(
                        "{} {}",
                        tr(lang, "Free", "可用"),
                        format_size_smart(free)
                    )),
            );
        }

        let (sel_count, sel_bytes, _) = self.state.selected_size_summary();
        if sel_count > 1 {
            left = left.child(dot()).child(
                div()
                    .font_family(MONO_FONT_FAMILY)
                    .text_color(theme.accent_primary_color())
                    .child(format!(
                        "{}: {} ({})",
                        tr(lang, "Selected", "已选"),
                        sel_count,
                        format_size_smart(sel_bytes)
                    )),
            );
        }

        if let Some(msg) = &self.status_message {
            left = left.child(dot()).child(
                div()
                    .text_color(theme.accent_primary_color())
                    .child(msg.clone()),
            );
        }

        let right = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .id("sb-add")
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(5.0))
                    .cursor_pointer()
                    .hover(|s| s.text_color(theme.text_primary_color()))
                    .on_click(cx.listener(|this, _, _, cx| this.open_add_modal(cx)))
                    .child(keycap("Ctrl+N", theme))
                    .child(tr(lang, "Add", "添加")),
            )
            .child(
                div()
                    .id("sb-refresh")
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(5.0))
                    .cursor_pointer()
                    .hover(|s| s.text_color(theme.text_primary_color()))
                    .on_click(cx.listener(|this, _, _, cx| this.trigger_poll(cx)))
                    .child(keycap("F5", theme))
                    .child(tr(lang, "Refresh", "刷新")),
            )
            .child(
                div()
                    .id("sb-settings")
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(5.0))
                    .cursor_pointer()
                    .hover(|s| s.text_color(theme.text_primary_color()))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open_transmission_options_modal(cx);
                    }))
                    .child(keycap("Alt+S", theme))
                    .child(tr(lang, "Settings", "设置")),
            );

        div()
            .w_full()
            .h(px(30.0))
            .flex_shrink_0()
            .bg(theme.bg_canvas_color())
            .border_t_1()
            .border_color(theme.border_subtle_color().alpha(0.65))
            .px(px(14.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .text_size(px(11.0))
            .text_color(theme.text_muted_color())
            .child(left)
            .child(right)
    }
}
