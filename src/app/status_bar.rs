use gpui::{Action, Anchor, Context, Focusable, ParentElement, Styled, div, px};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::menu::DropdownMenu;
use gpui_component::status_bar::StatusBar;
use gpui_component::{ActiveTheme, Icon, IconName, RopeExt, Sizable};
use gpui_kit_assets::IconName as Lucide;

use super::Plainy;
use crate::actions::*;
use crate::icons::lucide_icon;
use crate::language::{SyntaxLanguage, for_each_syntax_lang};

impl Plainy {
    pub(super) fn render_status_bar(&self, cx: &mut Context<Self>) -> StatusBar {
        let editor = self.editor.read(cx);
        let position = editor.cursor_position();
        let selected = editor.selected_value().chars().count();
        let lines = editor.text().lines_len();
        let focus = editor.focus_handle(cx);
        let muted = cx.theme().muted_foreground;
        let language = self.view.language;

        let mut bar = StatusBar::new().left(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(lucide_icon(Lucide::TextCursor, muted, 13.0))
                .child(format!(
                    "Ln {}, Col {}",
                    position.line + 1,
                    position.character + 1
                )),
        );
        if selected > 0 {
            bar = bar.left(format!("{selected} selected"));
        }

        // انتخاب زبان: با کلیک، فهرست زبان‌ها رو به بالا باز می‌شود.
        let language_picker = Button::new("language-picker")
            .ghost()
            .xsmall()
            .icon(Icon::new(Lucide::Braces))
            .label(language.label())
            .dropdown_menu_with_anchor(Anchor::BottomRight, move |mut menu, _, _| {
                menu = menu
                    .action_context(focus.clone())
                    .scrollable(true)
                    .max_h(px(360.0));
                macro_rules! push_popup {
                    ($menu:ident, $selected:ident, $(($lang:expr, $action:expr)),* $(,)?) => {
                        $(
                            $menu = $menu.menu_with_check(
                                $lang.label(),
                                $selected == $lang,
                                $action.boxed_clone(),
                            );
                        )*
                    };
                }
                for_each_syntax_lang!(push_popup, menu, language);
                menu
            });

        let zoom_controls = div()
            .flex()
            .items_center()
            .child(
                Button::new("zoom-out")
                    .ghost()
                    .xsmall()
                    .icon(Icon::new(IconName::Minus))
                    .tooltip("Zoom Out")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.zoom_out(&ZoomOut, window, cx);
                    })),
            )
            .child(
                Button::new("zoom-reset")
                    .ghost()
                    .xsmall()
                    .label(format!("{}%", self.zoom))
                    .tooltip("Reset Zoom")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.zoom_reset(&ZoomReset, window, cx);
                    })),
            )
            .child(
                Button::new("zoom-in")
                    .ghost()
                    .xsmall()
                    .icon(Icon::new(IconName::Plus))
                    .tooltip("Zoom In")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.zoom_in(&ZoomIn, window, cx);
                    })),
            );

        bar.right(language_picker)
            .right(format!("{lines} lines"))
            .right(format!("{} words", self.words))
            .right(format!("{} chars", self.chars))
            .right(zoom_controls)
    }
}
