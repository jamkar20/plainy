use gpui::{App, KeyBinding};

use crate::actions::*;

/// ثبت اکشن‌های سراسری و میان‌برهای صفحه‌کلید.
pub fn init(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());

    let (quit, line_numbers, status_bar) = if cfg!(target_os = "macos") {
        ("cmd-q", "cmd-shift-l", "cmd-shift-b")
    } else {
        ("ctrl-q", "ctrl-shift-l", "ctrl-shift-b")
    };
    let (zoom_in, zoom_in_plus, zoom_out, zoom_reset) = if cfg!(target_os = "macos") {
        ("cmd-=", "cmd-+", "cmd--", "cmd-0")
    } else {
        ("ctrl-=", "ctrl-+", "ctrl--", "ctrl-0")
    };

    cx.bind_keys([
        KeyBinding::new(zoom_in, ZoomIn, None),
        KeyBinding::new(zoom_in_plus, ZoomIn, None),
        KeyBinding::new(zoom_out, ZoomOut, None),
        KeyBinding::new(zoom_reset, ZoomReset, None),
        KeyBinding::new(quit, Quit, None),
        KeyBinding::new(line_numbers, ToggleLineNumbers, None),
        KeyBinding::new(status_bar, ToggleStatusBar, None),
        KeyBinding::new("alt-z", ToggleWordWrap, None),
    ]);
}
