//! 通用单行可编辑文本框核心逻辑：UTF-8/中文安全的光标定位、鼠标拖选、双击选词、三击全选、
//! 方向键/Shift 选区、剪切/复制/粘贴、水平自动滚动与 GPU `ShapedLine` 像素级命中计算。

use std::collections::HashMap;
use std::time::Instant;

use gpui::{Bounds, Pixels, ShapedLine};

use crate::window::ActiveInput;

const MASK_CHAR: &str = "•";

/// 每个渲染中的输入框在最近一帧的精确排版缓存（用于鼠标点击与拖选命中）
#[derive(Clone)]
pub struct InputLayoutCache {
    pub bounds: Bounds<Pixels>,
    pub line: ShapedLine,
    pub scroll_x: f32,
    pub masked: bool,
}

/// 全局当前聚焦输入框的选区与鼠标拖拽状态
#[derive(Default)]
pub struct TextEditState {
    /// 选区锚点（UTF-8 字节偏移）
    pub anchor: usize,
    /// 当前光标位置（UTF-8 字节偏移）
    pub cursor: usize,
    /// 当前活动输入框的水平滚动偏移（像素）
    pub scroll_x: f32,
    /// 正在用鼠标拖选文字的输入框
    pub dragging: Option<ActiveInput>,
    /// 连续点击追踪（双击选词 / 三击全选）
    pub last_click: Option<(ActiveInput, Instant, u8)>,
    /// 最近一帧每个输入框的排版几何缓存
    pub layouts: HashMap<ActiveInput, InputLayoutCache>,
}

/// 将任意字节偏移收敛到合法的 UTF-8 字符边界
pub fn clamp_char_boundary(s: &str, mut idx: usize) -> usize {
    if idx >= s.len() {
        return s.len();
    }
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

/// 上一个 UTF-8 字符起始字节偏移
pub fn prev_char_boundary(s: &str, idx: usize) -> usize {
    let cur = clamp_char_boundary(s, idx);
    if cur == 0 {
        return 0;
    }
    s[..cur]
        .char_indices()
        .next_back()
        .map(|(i, _)| i)
        .unwrap_or(0)
}

/// 下一个 UTF-8 字符起始字节偏移
pub fn next_char_boundary(s: &str, idx: usize) -> usize {
    let cur = clamp_char_boundary(s, idx);
    if cur >= s.len() {
        return s.len();
    }
    let ch = s[cur..].chars().next().unwrap();
    cur + ch.len_utf8()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CharClass {
    Whitespace,
    AsciiWord,
    UnicodeWord,
    Punct,
}

fn char_class(c: char) -> CharClass {
    if c.is_whitespace() {
        CharClass::Whitespace
    } else if c.is_ascii_alphanumeric() || c == '_' {
        CharClass::AsciiWord
    } else if c.is_alphanumeric() {
        CharClass::UnicodeWord
    } else {
        CharClass::Punct
    }
}

/// 计算指定字节位置所在词/段的范围 `(start, end)`（用于双击选词）
pub fn word_range_at(s: &str, byte_idx: usize) -> (usize, usize) {
    if s.is_empty() {
        return (0, 0);
    }
    let mut idx = clamp_char_boundary(s, byte_idx);
    if idx == s.len() {
        idx = prev_char_boundary(s, idx);
    }
    let target_ch = match s[idx..].chars().next() {
        Some(c) => c,
        None => return (0, s.len()),
    };
    let cls = char_class(target_ch);

    let mut start = idx;
    for (i, c) in s[..idx].char_indices().rev() {
        if char_class(c) == cls {
            start = i;
        } else {
            break;
        }
    }
    let mut end = idx + target_ch.len_utf8();
    for (rel, c) in s[end..].char_indices() {
        if char_class(c) == cls {
            end = idx + target_ch.len_utf8() + rel + c.len_utf8();
        } else {
            break;
        }
    }
    (start, end)
}

/// 按词向左跳跃（Ctrl+Left）
pub fn prev_word_boundary(s: &str, idx: usize) -> usize {
    let mut cur = clamp_char_boundary(s, idx);
    if cur == 0 {
        return 0;
    }
    // 跳过光标左侧空白
    while cur > 0 {
        let prev = prev_char_boundary(s, cur);
        let ch = s[prev..cur].chars().next().unwrap();
        if char_class(ch) != CharClass::Whitespace {
            break;
        }
        cur = prev;
    }
    if cur == 0 {
        return 0;
    }
    let prev = prev_char_boundary(s, cur);
    let cls = char_class(s[prev..cur].chars().next().unwrap());
    cur = prev;
    while cur > 0 {
        let p = prev_char_boundary(s, cur);
        let ch = s[p..cur].chars().next().unwrap();
        if char_class(ch) != cls {
            break;
        }
        cur = p;
    }
    cur
}

/// 按词向右跳跃（Ctrl+Right）
pub fn next_word_boundary(s: &str, idx: usize) -> usize {
    let mut cur = clamp_char_boundary(s, idx);
    if cur >= s.len() {
        return s.len();
    }
    let first = s[cur..].chars().next().unwrap();
    let cls = char_class(first);
    cur += first.len_utf8();
    while cur < s.len() {
        let ch = s[cur..].chars().next().unwrap();
        if char_class(ch) != cls {
            break;
        }
        cur += ch.len_utf8();
    }
    while cur < s.len() {
        let ch = s[cur..].chars().next().unwrap();
        if char_class(ch) != CharClass::Whitespace {
            break;
        }
        cur += ch.len_utf8();
    }
    cur
}

/// 构造用于单行 GPU shaping 的显示字符串（替换换行符，并在掩码模式转为 `•`）
pub fn build_display_string(real: &str, masked: bool) -> String {
    if masked {
        MASK_CHAR.repeat(real.chars().count())
    } else {
        real.chars()
            .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
            .collect()
    }
}

/// 将真实文本中的 UTF-8 字节偏移映射到显示字符串中的字节偏移
pub fn real_to_display_idx(real: &str, real_byte: usize, masked: bool) -> usize {
    let clamped = clamp_char_boundary(real, real_byte);
    if masked {
        real[..clamped].chars().count() * MASK_CHAR.len()
    } else {
        clamped
    }
}

/// 将显示字符串中的 UTF-8 字节偏移映射回真实文本中的字节偏移
pub fn display_to_real_idx(real: &str, disp_byte: usize, masked: bool) -> usize {
    if masked {
        let char_pos = disp_byte / MASK_CHAR.len();
        real.char_indices()
            .nth(char_pos)
            .map(|(i, _)| i)
            .unwrap_or(real.len())
    } else {
        clamp_char_boundary(real, disp_byte)
    }
}

impl TextEditState {
    /// 选中区间 `(start, end)`（保证 `start <= end` 且都在合法字符边界）
    pub fn selection_range(&self, text: &str) -> (usize, usize) {
        let a = clamp_char_boundary(text, self.anchor);
        let c = clamp_char_boundary(text, self.cursor);
        if a <= c { (a, c) } else { (c, a) }
    }

    pub fn has_selection(&self, text: &str) -> bool {
        let (lo, hi) = self.selection_range(text);
        lo != hi
    }

    pub fn selected_text<'a>(&self, text: &'a str) -> &'a str {
        let (lo, hi) = self.selection_range(text);
        &text[lo..hi]
    }

    pub fn set_cursor_to_end(&mut self, text: &str) {
        let end = text.len();
        self.anchor = end;
        self.cursor = end;
        self.scroll_x = 0.0;
    }

    pub fn select_all(&mut self, text: &str) {
        self.anchor = 0;
        self.cursor = text.len();
    }

    /// 移动光标（支持 `extend = Shift` 扩展选区）
    pub fn move_to(&mut self, text: &str, new_pos: usize, extend: bool) {
        let pos = clamp_char_boundary(text, new_pos);
        self.cursor = pos;
        if !extend {
            self.anchor = pos;
        }
    }

    pub fn move_left(&mut self, text: &str, word: bool, extend: bool) {
        let (lo, hi) = self.selection_range(text);
        if !extend && lo != hi {
            self.anchor = lo;
            self.cursor = lo;
            return;
        }
        let next = if word {
            prev_word_boundary(text, self.cursor)
        } else {
            prev_char_boundary(text, self.cursor)
        };
        self.move_to(text, next, extend);
    }

    pub fn move_right(&mut self, text: &str, word: bool, extend: bool) {
        let (lo, hi) = self.selection_range(text);
        if !extend && lo != hi {
            self.anchor = hi;
            self.cursor = hi;
            return;
        }
        let next = if word {
            next_word_boundary(text, self.cursor)
        } else {
            next_char_boundary(text, self.cursor)
        };
        self.move_to(text, next, extend);
    }

    /// 在光标处插入（或替换当前选区）
    pub fn replace_selection(&mut self, text: &mut String, insert: &str) {
        let (lo, hi) = self.selection_range(text);
        text.replace_range(lo..hi, insert);
        let new_pos = lo + insert.len();
        self.anchor = new_pos;
        self.cursor = new_pos;
    }

    /// 退格删除：有选区时删选区，无选区时删光标前一个字符
    pub fn backspace(&mut self, text: &mut String) {
        let (lo, hi) = self.selection_range(text);
        if lo != hi {
            text.replace_range(lo..hi, "");
            self.anchor = lo;
            self.cursor = lo;
        } else if lo > 0 {
            let prev = prev_char_boundary(text, lo);
            text.replace_range(prev..lo, "");
            self.anchor = prev;
            self.cursor = prev;
        }
    }

    /// Delete 键删除：有选区时删选区，无选区时删光标后一个字符
    pub fn delete_forward(&mut self, text: &mut String) {
        let (lo, hi) = self.selection_range(text);
        if lo != hi {
            text.replace_range(lo..hi, "");
            self.anchor = lo;
            self.cursor = lo;
        } else if lo < text.len() {
            let next = next_char_boundary(text, lo);
            text.replace_range(lo..next, "");
            self.anchor = lo;
            self.cursor = lo;
        }
    }

    /// 根据鼠标屏幕 X 坐标，借助 GPU `ShapedLine` 精确换算真实字符串的字符边界偏移
    pub fn hit_test_x(&self, target: ActiveInput, text: &str, screen_x: Pixels) -> usize {
        let Some(cache) = self.layouts.get(&target) else {
            return text.len();
        };
        let rel_x = f32::from(screen_x - cache.bounds.origin.x) + cache.scroll_x;
        let disp_idx = cache.line.closest_index_for_x(gpui::px(rel_x.max(0.0)));
        display_to_real_idx(text, disp_idx, cache.masked)
    }

    /// 根据当前光标像素位置和视口宽度平滑调整 `scroll_x`，确保光标始终可见
    pub fn ensure_cursor_visible(&mut self, cursor_x: f32, line_width: f32, viewport_width: f32) {
        if viewport_width <= 4.0 || line_width <= viewport_width {
            self.scroll_x = 0.0;
            return;
        }
        let max_scroll = (line_width - viewport_width + 6.0).max(0.0);
        if cursor_x - self.scroll_x > viewport_width - 4.0 {
            self.scroll_x = (cursor_x - viewport_width + 6.0).clamp(0.0, max_scroll);
        } else if cursor_x < self.scroll_x + 2.0 {
            self.scroll_x = (cursor_x - 4.0).clamp(0.0, max_scroll);
        } else {
            self.scroll_x = self.scroll_x.clamp(0.0, max_scroll);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_cjk_selection_replace_backspace_delete_and_word_select() {
        let mut s = "[给阿嬷的情书].Dear.You.2026".to_string();
        let mut ed = TextEditState::default();

        // 双击中文片段
        let cn_idx = s.find("阿").unwrap();
        let (ws, we) = word_range_at(&s, cn_idx);
        assert_eq!(&s[ws..we], "给阿嬷的情书");

        // 双击英文片段
        let en_idx = s.find("Dear").unwrap() + 1;
        let (es, ee) = word_range_at(&s, en_idx);
        assert_eq!(&s[es..ee], "Dear");

        // 选中后缀并删除
        let dot_idx = s.find(".Dear").unwrap();
        ed.anchor = dot_idx;
        ed.cursor = s.len();
        assert_eq!(ed.selected_text(&s), ".Dear.You.2026");
        ed.backspace(&mut s);
        assert_eq!(s, "[给阿嬷的情书]");

        // 光标左移一个中文字符并插入
        ed.move_left(&s, false, false);
        ed.replace_selection(&mut s, "-4K");
        assert_eq!(s, "[给阿嬷的情书-4K]");

        // Delete 键删掉后面的 ']'
        ed.delete_forward(&mut s);
        assert_eq!(s, "[给阿嬷的情书-4K");
    }

    #[test]
    fn masked_password_index_roundtrip() {
        let pw = "a密码Z";
        let disp = build_display_string(pw, true);
        assert_eq!(disp, "••••");
        for (byte_i, _) in pw.char_indices() {
            let d = real_to_display_idx(pw, byte_i, true);
            assert_eq!(display_to_real_idx(pw, d, true), byte_i);
        }
        assert_eq!(
            display_to_real_idx(pw, real_to_display_idx(pw, pw.len(), true), true),
            pw.len()
        );
    }
}
