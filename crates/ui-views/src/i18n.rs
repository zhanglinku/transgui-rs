use core_model::UiLanguage;

/// 轻量中英双语文案选择：默认 English 对齐 5 张设计稿，可在设置菜单一键切换为简体中文
#[inline]
pub fn tr(lang: UiLanguage, en: &'static str, zh: &'static str) -> &'static str {
    match lang {
        UiLanguage::English => en,
        UiLanguage::Chinese => zh,
    }
}
