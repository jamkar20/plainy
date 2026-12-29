use std::sync::Arc;

use gpui::App;
use gpui_component::Theme;

pub const PAPER: u32 = 0xFAF9F6;

pub fn apply_paper_background(cx: &mut App) {
    Theme::update(cx, |theme| {
        let mut highlight = (*theme.highlight_theme).clone();
        highlight.style.editor_background = Some(gpui::rgb(PAPER).into());
        highlight.style.editor_gutter_background = Some(gpui::rgb(PAPER).into());
        theme.highlight_theme = Arc::new(highlight);
    });
}
