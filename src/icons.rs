use gpui::{Styled, px};
use gpui_component::{Icon, Sizable};
use gpui_kit_assets::IconNamed;

pub fn lucide_icon(name: impl IconNamed, color: gpui::Hsla, size_px: f32) -> Icon {
    Icon::new(name).text_color(color).with_size(px(size_px))
}
