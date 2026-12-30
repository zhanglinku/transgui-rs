use core_model::ThemeId;

/// 顶边/背景微弱氛围光配置（用于 GPUI 渲染柔和渐变晕染）
#[derive(Debug, Clone, Copy)]
pub struct AmbientGlow {
    /// None 表示纯净无光晕（如浅色 Notion / Coral Daylight）
    pub primary_hex: Option<u32>,
    pub secondary_hex: Option<u32>,
    pub opacity: f32,
}

/// 统一的 TransGUI-RS 皮肤 Token 结构
/// 严禁 Antigravity IDE 在 UI 组件中硬编码任何颜色，全部从本结构体读取。
#[derive(Debug, Clone, Copy)]
pub struct ThemeTokens {
    pub id: ThemeId,
    pub is_dark: bool,
    /// 窗口底层背景色
    pub bg_canvas: u32,
    /// 面板/卡片/列表/详情区背景色
    pub bg_surface: u32,
    /// 侧边栏/工具栏次级浮层色
    pub bg_elevated: u32,
    /// 选中行高亮背景（叠加透明度）
    pub bg_row_selected: u32,
    pub bg_row_selected_alpha: f32,
    /// 1px 描边 / 玻璃高光边框
    pub border_subtle: u32,
    /// 主文字颜色
    pub text_primary: u32,
    /// 次要文字/表头/单位颜色
    pub text_muted: u32,
    /// 主题主强调色（焦点框、活动 Tab、主按钮）
    pub accent_primary: u32,
    /// 状态色：下载中（进度条 + 行首 ↓ 图标）
    pub status_downloading: u32,
    /// 状态色：做种完成 100%（进度条 + 行首 ↑ 图标）
    pub status_seeding: u32,
    /// 状态色：暂停/空闲/排队（行首图标 + 标签）
    pub status_muted: u32,
    /// 状态色：错误/Tracker 异常（行首 ! 图标）
    pub status_error: u32,
    /// 进度条未填充底轨
    pub progress_track: u32,
    /// 顶边氛围光
    pub ambient_glow: AmbientGlow,
}

impl ThemeTokens {
    pub fn from_id(id: ThemeId) -> Self {
        match id {
            // ── 皮肤 1（默认组）──────────────────────────────────────────
            ThemeId::Linear => Self {
                id,
                is_dark: true,
                bg_canvas: 0x08090A,
                bg_surface: 0x141517,
                bg_elevated: 0x1B1D21,
                bg_row_selected: 0xFFFFFF,
                bg_row_selected_alpha: 0.08,
                border_subtle: 0x26272B,
                text_primary: 0xF3F4F6,
                text_muted: 0x8A8F98,
                accent_primary: 0x5E6AD2,
                status_downloading: 0x5E6AD2,
                status_seeding: 0x34A877,
                status_muted: 0x6B7280,
                status_error: 0xE5484D,
                progress_track: 0x26272B,
                ambient_glow: AmbientGlow {
                    primary_hex: Some(0x5E6AD2),
                    secondary_hex: None,
                    opacity: 0.08,
                },
            },
            ThemeId::RaycastCoral => Self {
                id,
                is_dark: true,
                bg_canvas: 0x111113,
                bg_surface: 0x1C1C22,
                bg_elevated: 0x23232B,
                bg_row_selected: 0xFFFFFF,
                bg_row_selected_alpha: 0.10,
                border_subtle: 0x2E2E38,
                text_primary: 0xF5F5F7,
                text_muted: 0x90909A,
                accent_primary: 0xFF6363,
                status_downloading: 0xFF6363,
                status_seeding: 0x2FBF84,
                status_muted: 0x6B7280,
                status_error: 0xFF4D4F,
                progress_track: 0x2E2E38,
                ambient_glow: AmbientGlow {
                    primary_hex: Some(0xFF6363),
                    secondary_hex: None,
                    opacity: 0.12,
                },
            },
            ThemeId::CoralDaylight => Self {
                id,
                is_dark: false,
                bg_canvas: 0xF5F5F7,
                bg_surface: 0xFFFFFF,
                bg_elevated: 0xFAFAFC,
                bg_row_selected: 0xE84C4C,
                bg_row_selected_alpha: 0.08,
                border_subtle: 0xE4E4EA,
                text_primary: 0x18181B,
                text_muted: 0x6B7280,
                accent_primary: 0xE84C4C,
                status_downloading: 0x3B82F6,
                status_seeding: 0x10B981,
                status_muted: 0x9CA3AF,
                status_error: 0xDC2626,
                progress_track: 0xE4E4EA,
                ambient_glow: AmbientGlow {
                    primary_hex: None,
                    secondary_hex: None,
                    opacity: 0.0,
                },
            },

            // ── 皮肤 2（第二套：Kyoto Dusk ⇄ Notion）────────────────────
            ThemeId::KyotoDusk => Self {
                id,
                is_dark: true,
                bg_canvas: 0x0A0D0E,
                bg_surface: 0x131B22,
                bg_elevated: 0x1A2530,
                bg_row_selected: 0xE8D5B8,
                bg_row_selected_alpha: 0.10,
                border_subtle: 0x2B3A48,
                text_primary: 0xE8D5B8,
                text_muted: 0x7E8F99,
                accent_primary: 0x5B8A85,
                status_downloading: 0x5B8A85,
                status_seeding: 0x4E9A84,
                status_muted: 0x647480,
                status_error: 0xD16B6B,
                progress_track: 0x22303D,
                ambient_glow: AmbientGlow {
                    primary_hex: Some(0x273852),
                    secondary_hex: Some(0x5B8A85),
                    opacity: 0.22,
                },
            },
            ThemeId::Notion => Self {
                id,
                is_dark: false,
                bg_canvas: 0xF7F6F3,
                bg_surface: 0xFFFFFF,
                bg_elevated: 0xF1F0EC,
                bg_row_selected: 0x2383E2,
                bg_row_selected_alpha: 0.08,
                border_subtle: 0xE9E9E6,
                text_primary: 0x37352F,
                text_muted: 0x787774,
                accent_primary: 0x2383E2,
                status_downloading: 0x2383E2,
                status_seeding: 0x2F9E66,
                status_muted: 0x9B9A97,
                status_error: 0xD44C47,
                progress_track: 0xE9E9E6,
                ambient_glow: AmbientGlow {
                    primary_hex: None,
                    secondary_hex: None,
                    opacity: 0.0,
                },
            },

            // ── 皮肤 3（第三套：Keynote Solar ⇄ Solar Daylight）──────────
            ThemeId::KeynoteSolar => Self {
                id,
                is_dark: true,
                bg_canvas: 0x08080B,
                bg_surface: 0x141824,
                bg_elevated: 0x1C2233,
                bg_row_selected: 0xF4D5A6,
                bg_row_selected_alpha: 0.10,
                border_subtle: 0x2B334D,
                text_primary: 0xF4D5A6,
                text_muted: 0x9A8E80,
                accent_primary: 0xD6652E,
                status_downloading: 0xD6652E,
                status_seeding: 0x3EA87A,
                status_muted: 0x6E7382,
                status_error: 0xE05252,
                progress_track: 0x232B42,
                ambient_glow: AmbientGlow {
                    primary_hex: Some(0xD6652E),
                    secondary_hex: Some(0x212D52),
                    opacity: 0.18,
                },
            },
            ThemeId::SolarDaylight => Self {
                id,
                is_dark: false,
                bg_canvas: 0xFBF8F3,
                bg_surface: 0xFFFFFF,
                bg_elevated: 0xF4EFE7,
                bg_row_selected: 0xC95824,
                bg_row_selected_alpha: 0.08,
                border_subtle: 0xEAE2D6,
                text_primary: 0x1F1A17,
                text_muted: 0x7A6E63,
                accent_primary: 0xC95824,
                status_downloading: 0xC95824,
                status_seeding: 0x2A9D6F,
                status_muted: 0x9A8F84,
                status_error: 0xC93B3B,
                progress_track: 0xEAE2D6,
                ambient_glow: AmbientGlow {
                    primary_hex: Some(0xF4D5A6),
                    secondary_hex: None,
                    opacity: 0.18,
                },
            },
        }
    }

    pub fn all_presets() -> [ThemeTokens; 7] {
        [
            Self::from_id(ThemeId::Linear),
            Self::from_id(ThemeId::RaycastCoral),
            Self::from_id(ThemeId::CoralDaylight),
            Self::from_id(ThemeId::KyotoDusk),
            Self::from_id(ThemeId::Notion),
            Self::from_id(ThemeId::KeynoteSolar),
            Self::from_id(ThemeId::SolarDaylight),
        ]
    }
}
