use std::collections::HashMap;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Div, IntoElement, ParentElement, RenderImage, Rgba, SharedString, Styled, div,
    img, px, relative, rgb,
};

use crate::status_icon::StatusIconKind;
use crate::theme::ThemeTokens;
use core_model::TorrentStatus;

pub const UI_FONT_FAMILY: &str = "Segoe UI";
pub const MONO_FONT_FAMILY: &str = "Cascadia Mono";

pub trait ThemeTokensExt {
    fn bg_canvas_color(&self) -> Rgba;
    fn bg_surface_color(&self) -> Rgba;
    fn bg_elevated_color(&self) -> Rgba;
    fn bg_row_selected_color(&self) -> Rgba;
    fn bg_row_hover_color(&self) -> Rgba;
    fn border_subtle_color(&self) -> Rgba;
    fn text_primary_color(&self) -> Rgba;
    fn text_muted_color(&self) -> Rgba;
    fn accent_primary_color(&self) -> Rgba;
    fn status_downloading_color(&self) -> Rgba;
    fn status_seeding_color(&self) -> Rgba;
    fn status_muted_color(&self) -> Rgba;
    fn status_error_color(&self) -> Rgba;
    fn progress_track_color(&self) -> Rgba;
    fn ambient_primary_color(&self) -> Option<Rgba>;
    fn ambient_secondary_color(&self) -> Option<Rgba>;
    fn status_color(&self, status: TorrentStatus) -> Rgba;
    fn text_on_accent_color(&self) -> Rgba;
    fn badge_text_color(&self) -> Rgba;
}

impl ThemeTokensExt for ThemeTokens {
    fn bg_canvas_color(&self) -> Rgba {
        rgb(self.bg_canvas)
    }

    fn bg_surface_color(&self) -> Rgba {
        rgb(self.bg_surface)
    }

    fn bg_elevated_color(&self) -> Rgba {
        rgb(self.bg_elevated)
    }

    fn bg_row_selected_color(&self) -> Rgba {
        rgb(self.bg_row_selected).alpha(self.bg_row_selected_alpha)
    }

    fn bg_row_hover_color(&self) -> Rgba {
        rgb(self.bg_row_selected).alpha((self.bg_row_selected_alpha * 0.55).clamp(0.03, 0.08))
    }

    fn border_subtle_color(&self) -> Rgba {
        rgb(self.border_subtle)
    }

    fn text_primary_color(&self) -> Rgba {
        rgb(self.text_primary)
    }

    fn text_muted_color(&self) -> Rgba {
        rgb(self.text_muted)
    }

    fn accent_primary_color(&self) -> Rgba {
        rgb(self.accent_primary)
    }

    fn status_downloading_color(&self) -> Rgba {
        rgb(self.status_downloading)
    }

    fn status_seeding_color(&self) -> Rgba {
        rgb(self.status_seeding)
    }

    fn status_muted_color(&self) -> Rgba {
        rgb(self.status_muted)
    }

    fn status_error_color(&self) -> Rgba {
        rgb(self.status_error)
    }

    fn progress_track_color(&self) -> Rgba {
        rgb(self.progress_track)
    }

    fn ambient_primary_color(&self) -> Option<Rgba> {
        self.ambient_glow
            .primary_hex
            .map(|hex| rgb(hex).alpha(self.ambient_glow.opacity))
    }

    fn ambient_secondary_color(&self) -> Option<Rgba> {
        self.ambient_glow
            .secondary_hex
            .map(|hex| rgb(hex).alpha(self.ambient_glow.opacity * 0.7))
    }

    fn status_color(&self, status: TorrentStatus) -> Rgba {
        match status {
            TorrentStatus::Downloading => self.status_downloading_color(),
            TorrentStatus::Seeding => self.status_seeding_color(),
            TorrentStatus::Checking => self.accent_primary_color(),
            TorrentStatus::CheckWait
            | TorrentStatus::DownloadWait
            | TorrentStatus::SeedWait
            | TorrentStatus::Stopped => self.status_muted_color(),
            TorrentStatus::Error => self.status_error_color(),
        }
    }

    fn text_on_accent_color(&self) -> Rgba {
        if self.is_dark {
            self.text_primary_color()
        } else {
            self.bg_surface_color()
        }
    }

    fn badge_text_color(&self) -> Rgba {
        if self.is_dark {
            self.bg_canvas_color()
        } else {
            self.bg_surface_color()
        }
    }
}

/// 严格读取项目根目录 `assets/icons/*.svg` 的 6 个前置状态图标源码（零修改原文件）
pub fn raw_svg_str(kind: StatusIconKind) -> &'static str {
    match kind {
        StatusIconKind::Downloading => include_str!("../../../assets/icons/downloading.svg"),
        StatusIconKind::Seeding => include_str!("../../../assets/icons/seeding.svg"),
        StatusIconKind::Checking => include_str!("../../../assets/icons/checking.svg"),
        StatusIconKind::Queued => include_str!("../../../assets/icons/queued.svg"),
        StatusIconKind::Stopped => include_str!("../../../assets/icons/stopped.svg"),
        StatusIconKind::Error => include_str!("../../../assets/icons/error.svg"),
    }
}

/// 工具栏 / 侧栏 / 标题栏线性矢量图标枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum UiIcon {
    AppLogo = 1,
    WinMin = 2,
    WinMax = 3,
    WinClose = 4,
    ChevronDown = 5,
    ChevronRight = 6,
    Plus = 7,
    Play = 8,
    Pause = 9,
    Close = 10,
    QueueUp = 11,
    QueueDown = 12,
    SpeedLimit = 13,
    Settings = 14,
    Search = 15,
    Moon = 16,
    Sun = 17,
    Theme = 18,
    GridAll = 19,
    ArrowDown = 20,
    ArrowUp = 21,
    ArrowsActive = 22,
    PauseIdle = 23,
    StopSquare = 24,
    AlertTriangle = 25,
    Folder = 26,
    Globe = 27,
    Refresh = 28,
    Eye = 29,
    EyeOff = 30,
    Check = 31,
    Trash = 32,
}

fn ui_icon_svg(icon: UiIcon) -> &'static str {
    match icon {
        UiIcon::AppLogo => r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><rect x="1.5" y="1.5" width="13" height="13" rx="3.2" stroke="currentColor" stroke-width="1.4"/><path d="M5.5 5.2H10.5M8 5.2V11.2M6.2 9.4L8 11.2L9.8 9.4" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
        UiIcon::WinMin => r#"<svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 14 14" fill="none"><path d="M3 7H11" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/></svg>"#,
        UiIcon::WinMax => r#"<svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 14 14" fill="none"><rect x="3.2" y="3.2" width="7.6" height="7.6" rx="1" stroke="currentColor" stroke-width="1.2"/></svg>"#,
        UiIcon::WinClose => r#"<svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 14 14" fill="none"><path d="M3.5 3.5L10.5 10.5M10.5 3.5L3.5 10.5" stroke="currentColor" stroke-width="1.25" stroke-linecap="round"/></svg>"#,
        UiIcon::ChevronDown => r#"<svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 14 14" fill="none"><path d="M3.5 5.25L7 8.75L10.5 5.25" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
        UiIcon::ChevronRight => r#"<svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 14 14" fill="none"><path d="M5.25 3.5L8.75 7L5.25 10.5" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
        UiIcon::Plus => r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 18 18" fill="none"><path d="M9 3.8V14.2M3.8 9H14.2" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg>"#,
        UiIcon::Play => r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 18 18" fill="none"><path d="M5.5 3.8L14 9L5.5 14.2V3.8Z" stroke="currentColor" stroke-width="1.45" stroke-linejoin="round"/></svg>"#,
        UiIcon::Pause => r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 18 18" fill="none"><rect x="5.2" y="3.8" width="2.6" height="10.4" rx="0.8" stroke="currentColor" stroke-width="1.4"/><rect x="10.2" y="3.8" width="2.6" height="10.4" rx="0.8" stroke="currentColor" stroke-width="1.4"/></svg>"#,
        UiIcon::Close => r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 18 18" fill="none"><path d="M4.8 4.8L13.2 13.2M13.2 4.8L4.8 13.2" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg>"#,
        UiIcon::QueueUp => r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 18 18" fill="none"><path d="M9 4.8L14.2 12.6H3.8L9 4.8Z" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/></svg>"#,
        UiIcon::QueueDown => r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 18 18" fill="none"><path d="M9 13.2L3.8 5.4H14.2L9 13.2Z" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/></svg>"#,
        UiIcon::SpeedLimit => r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 18 18" fill="none"><path d="M10.1 2.8L4.5 10.1H9L7.9 15.2L13.5 7.9H9L10.1 2.8Z" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/></svg>"#,
        UiIcon::Settings => r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none"><path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><circle cx="12" cy="12" r="3" stroke="currentColor" stroke-width="1.8"/></svg>"#,
        UiIcon::Search => r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><circle cx="7.2" cy="7.2" r="4.5" stroke="currentColor" stroke-width="1.4"/><path d="M10.7 10.7L13.6 13.6" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/></svg>"#,
        UiIcon::Moon => r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 18 18" fill="none"><path d="M13.8 11.4A5.8 5.8 0 0 1 6.6 4.2a5.8 5.8 0 1 0 7.2 7.2Z" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
        UiIcon::Sun => r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 18 18" fill="none"><circle cx="9" cy="9" r="3.1" stroke="currentColor" stroke-width="1.4"/><path d="M9 2.5V4M9 14V15.5M2.5 9H4M14 9H15.5M4.4 4.4L5.5 5.5M12.5 12.5L13.6 13.6M13.6 4.4L12.5 5.5M5.5 12.5L4.4 13.6" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/></svg>"#,
        UiIcon::Theme => r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 18 18" fill="none"><circle cx="9" cy="9" r="6.2" stroke="currentColor" stroke-width="1.4"/><circle cx="6.8" cy="7.2" r="1.0" fill="currentColor"/><circle cx="11.2" cy="7.2" r="1.0" fill="currentColor"/><circle cx="7.2" cy="11.3" r="1.0" fill="currentColor"/><circle cx="11.4" cy="11.0" r="1.2" stroke="currentColor" stroke-width="1.2"/></svg>"#,
        UiIcon::GridAll => r#"<svg xmlns="http://www.w3.org/2000/svg" width="15" height="15" viewBox="0 0 15 15" fill="none"><rect x="2" y="2" width="4.4" height="4.4" rx="1.1" stroke="currentColor" stroke-width="1.3"/><rect x="8.6" y="2" width="4.4" height="4.4" rx="1.1" stroke="currentColor" stroke-width="1.3"/><rect x="2" y="8.6" width="4.4" height="4.4" rx="1.1" stroke="currentColor" stroke-width="1.3"/><rect x="8.6" y="8.6" width="4.4" height="4.4" rx="1.1" stroke="currentColor" stroke-width="1.3"/></svg>"#,
        UiIcon::ArrowDown => r#"<svg xmlns="http://www.w3.org/2000/svg" width="15" height="15" viewBox="0 0 15 15" fill="none"><path d="M7.5 2.5V12.2M7.5 12.2L4.1 8.8M7.5 12.2L10.9 8.8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
        UiIcon::ArrowUp => r#"<svg xmlns="http://www.w3.org/2000/svg" width="15" height="15" viewBox="0 0 15 15" fill="none"><path d="M7.5 12.5V2.8M7.5 2.8L4.1 6.2M7.5 2.8L10.9 6.2" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
        UiIcon::ArrowsActive => r#"<svg xmlns="http://www.w3.org/2000/svg" width="15" height="15" viewBox="0 0 15 15" fill="none"><path d="M2.5 5.2H12.2M12.2 5.2L9.6 2.8M12.5 9.8H2.8M2.8 9.8L5.4 12.2" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
        UiIcon::PauseIdle => r#"<svg xmlns="http://www.w3.org/2000/svg" width="15" height="15" viewBox="0 0 15 15" fill="none"><path d="M5.4 3.5V11.5M9.6 3.5V11.5" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg>"#,
        UiIcon::StopSquare => r#"<svg xmlns="http://www.w3.org/2000/svg" width="15" height="15" viewBox="0 0 15 15" fill="none"><rect x="3.5" y="3.5" width="8" height="8" rx="1.6" fill="currentColor"/></svg>"#,
        UiIcon::AlertTriangle => r#"<svg xmlns="http://www.w3.org/2000/svg" width="15" height="15" viewBox="0 0 15 15" fill="none"><path d="M7.5 2.2L13.1 12.2H1.9L7.5 2.2Z" stroke="currentColor" stroke-width="1.35" stroke-linejoin="round"/><path d="M7.5 6.1V8.8" stroke="currentColor" stroke-width="1.35" stroke-linecap="round"/><circle cx="7.5" cy="10.6" r="0.7" fill="currentColor"/></svg>"#,
        UiIcon::Folder => r#"<svg xmlns="http://www.w3.org/2000/svg" width="15" height="15" viewBox="0 0 15 15" fill="none"><path d="M2.2 4.2C2.2 3.5 2.7 3 3.4 3H5.8L7 4.4H11.6C12.3 4.4 12.8 4.9 12.8 5.6V10.8C12.8 11.5 12.3 12 11.6 12H3.4C2.7 12 2.2 11.5 2.2 10.8V4.2Z" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"/></svg>"#,
        UiIcon::Globe => r#"<svg xmlns="http://www.w3.org/2000/svg" width="15" height="15" viewBox="0 0 15 15" fill="none"><circle cx="7.5" cy="7.5" r="5.3" stroke="currentColor" stroke-width="1.25"/><ellipse cx="7.5" cy="7.5" rx="2.5" ry="5.3" stroke="currentColor" stroke-width="1.15"/><path d="M2.4 7.5H12.6" stroke="currentColor" stroke-width="1.15"/></svg>"#,
        UiIcon::Refresh => r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M12.8 8A4.8 4.8 0 1 1 11.2 4.4M12.6 2.8V5.2H10.2" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
        UiIcon::Eye => r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M1.8 8C3.1 5.3 5.3 3.9 8 3.9C10.7 3.9 12.9 5.3 14.2 8C12.9 10.7 10.7 12.1 8 12.1C5.3 12.1 3.1 10.7 1.8 8Z" stroke="currentColor" stroke-width="1.35" stroke-linejoin="round"/><circle cx="8" cy="8" r="2.1" stroke="currentColor" stroke-width="1.35"/></svg>"#,
        UiIcon::EyeOff => r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M2.5 2.5L13.5 13.5" stroke="currentColor" stroke-width="1.35" stroke-linecap="round"/><path d="M6.4 4.2C6.9 4.0 7.4 3.9 8 3.9C10.7 3.9 12.9 5.3 14.2 8C13.7 9.1 12.9 10.0 12.0 10.7M9.6 11.8C9.1 12.0 8.6 12.1 8 12.1C5.3 12.1 3.1 10.7 1.8 8C2.4 6.8 3.2 5.8 4.2 5.1" stroke="currentColor" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
        UiIcon::Check => r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 18 18" fill="none"><path d="M3.8 9.4L7.3 12.9L14.2 5.6" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
        UiIcon::Trash => r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none"><path d="M4 7h16M9 7V5a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2M6.5 7l1 12.5a2 2 0 0 0 2 1.8h5a2 2 0 0 0 2-1.8L17.5 7M10 11.5v5.5M14 11.5v5.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
    }
}

#[derive(Default)]
pub struct StatusIconCache {
    status_images: HashMap<(u8, u32), Arc<RenderImage>>,
    ui_images: HashMap<(u8, u32), Arc<RenderImage>>,
}

impl StatusIconCache {
    pub fn get_or_render(
        &mut self,
        kind: StatusIconKind,
        theme: &ThemeTokens,
        cx: &App,
    ) -> Option<Arc<RenderImage>> {
        let tint = kind.tint_color(theme);
        let key = (kind as u8, tint);
        if let Some(image) = self.status_images.get(&key) {
            return Some(image.clone());
        }

        let colored = raw_svg_str(kind).replace("currentColor", &format!("#{:06X}", tint));
        let image = cx
            .svg_renderer()
            .render_single_frame(colored.as_bytes(), 2.0)
            .ok()?;
        self.status_images.insert(key, image.clone());
        Some(image)
    }

    pub fn get_or_render_ui(
        &mut self,
        icon: UiIcon,
        color_hex: u32,
        cx: &App,
    ) -> Option<Arc<RenderImage>> {
        let key = (icon as u8, color_hex);
        if let Some(image) = self.ui_images.get(&key) {
            return Some(image.clone());
        }

        let colored = ui_icon_svg(icon).replace("currentColor", &format!("#{:06X}", color_hex));
        let image = cx
            .svg_renderer()
            .render_single_frame(colored.as_bytes(), 2.0)
            .ok()?;
        self.ui_images.insert(key, image.clone());
        Some(image)
    }
}

pub fn render_status_icon(
    kind: StatusIconKind,
    theme: &ThemeTokens,
    cache: &mut StatusIconCache,
    cx: &App,
) -> AnyElement {
    if let Some(image) = cache.get_or_render(kind, theme, cx) {
        img(image).size(px(16.0)).flex_shrink_0().into_any_element()
    } else {
        div()
            .size(px(16.0))
            .rounded_full()
            .bg(rgb(kind.tint_color(theme)))
            .flex_shrink_0()
            .into_any_element()
    }
}

pub fn render_ui_icon(
    icon: UiIcon,
    color_hex: u32,
    size_px: f32,
    cache: &mut StatusIconCache,
    cx: &App,
) -> AnyElement {
    if let Some(image) = cache.get_or_render_ui(icon, color_hex, cx) {
        img(image)
            .size(px(size_px))
            .flex_shrink_0()
            .into_any_element()
    } else {
        div()
            .size(px(size_px))
            .flex_shrink_0()
            .into_any_element()
    }
}

pub fn progress_bar(
    percent_done: f32,
    fill_color: Rgba,
    theme: &ThemeTokens,
    height_px: f32,
) -> Div {
    div()
        .w_full()
        .h(px(height_px))
        .bg(theme.progress_track_color())
        .rounded_full()
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(relative(percent_done.clamp(0.0, 1.0)))
                .bg(fill_color)
                .rounded_full(),
        )
}

pub fn keycap(label: impl Into<SharedString>, theme: &ThemeTokens) -> Div {
    div()
        .px(px(6.0))
        .py(px(2.0))
        .bg(theme.bg_elevated_color())
        .border_1()
        .border_color(theme.border_subtle_color())
        .rounded(px(4.0))
        .font_family(MONO_FONT_FAMILY)
        .text_size(px(10.5))
        .text_color(theme.text_muted_color())
        .child(label.into())
}

pub fn status_pill(
    label: impl Into<SharedString>,
    dot_color: Rgba,
    theme: &ThemeTokens,
) -> Div {
    div()
        .h(px(30.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(7.0))
        .px(px(11.0))
        .bg(theme.bg_elevated_color())
        .border_1()
        .border_color(theme.border_subtle_color())
        .rounded(px(7.0))
        .text_size(px(12.0))
        .text_color(theme.text_primary_color())
        .child(div().size(px(7.0)).rounded_full().bg(dot_color))
        .child(label.into())
}

pub fn sidebar_section_title(title: impl Into<SharedString>, theme: &ThemeTokens) -> Div {
    div()
        .font_family(UI_FONT_FAMILY)
        .text_size(px(10.5))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme.text_muted_color())
        .child(title.into())
}
