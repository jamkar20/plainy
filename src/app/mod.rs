mod status_bar;
mod topbar;
mod zoom;

use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, Styled,
    Subscription, Window, div, px,
};
use gpui_component::input::{Editor, EditorState, InputEvent};
use gpui_component::menu::AppMenuBar;

use crate::actions::*;
use crate::language::{SyntaxLanguage, apply_language_to_state, for_each_syntax_lang};
use crate::menus::{context_menu, set_menus};
use crate::theme::PAPER;
use crate::view_options::ViewOptions;

use self::zoom::{BASE_FONT_SIZE, ZOOM_DEFAULT};

pub struct Plainy {
    editor: Entity<EditorState>,
    menu_bar: Entity<AppMenuBar>,
    view: ViewOptions,
    /// درصد بزرگ‌نمایی متن ویرایشگر.
    zoom: u32,
    /// مسافت اسکرول جمع‌شدهٔ تاچ‌پد برای زوم.
    wheel_accum: f32,
    words: usize,
    chars: usize,
    _subscriptions: Vec<Subscription>,
}

impl Plainy {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let view = ViewOptions {
            line_numbers: true,
            status_bar: true,
            word_wrap: true,
            language: SyntaxLanguage::Plain,
        };

        let editor = cx.new(|cx| {
            let mut state = EditorState::new(window, cx)
                .line_number(view.line_numbers)
                .soft_wrap(view.word_wrap)
                .folding(false)
                .indent_guides(false)
                .placeholder("Start writing...");

            apply_language_to_state(&mut state, view.language, cx);
            state
        });

        let subscriptions = vec![
            cx.observe(&editor, |_, _, cx| cx.notify()),
            cx.subscribe(
                &editor,
                |this: &mut Self, editor, event: &InputEvent, cx| {
                    if matches!(event, InputEvent::Change) {
                        let text = editor.read(cx).value();
                        this.words = text.split_whitespace().count();
                        this.chars = text.chars().count();
                        cx.notify();
                    }
                },
            ),
        ];

        editor.update(cx, |state, cx| state.focus(window, cx));

        let menu_bar = AppMenuBar::new(cx);
        set_menus(view, &menu_bar, cx);

        Self {
            editor,
            menu_bar,
            view,
            zoom: ZOOM_DEFAULT,
            wheel_accum: 0.0,
            words: 0,
            chars: 0,
            _subscriptions: subscriptions,
        }
    }

    fn toggle_line_numbers(
        &mut self,
        _: &ToggleLineNumbers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.view.line_numbers = !self.view.line_numbers;
        let value = self.view.line_numbers;
        self.editor
            .update(cx, |state, cx| state.set_line_number(value, window, cx));
        self.view_changed(cx);
    }

    fn toggle_word_wrap(
        &mut self,
        _: &ToggleWordWrap,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.view.word_wrap = !self.view.word_wrap;
        let value = self.view.word_wrap;
        self.editor
            .update(cx, |state, cx| state.set_soft_wrap(value, window, cx));
        self.view_changed(cx);
    }

    fn toggle_status_bar(&mut self, _: &ToggleStatusBar, _: &mut Window, cx: &mut Context<Self>) {
        self.view.status_bar = !self.view.status_bar;
        self.view_changed(cx);
    }

    fn set_language(&mut self, lang: SyntaxLanguage, window: &mut Window, cx: &mut Context<Self>) {
        self.view.language = lang;
        self.editor.update(cx, |state, cx| {
            apply_language_to_state(state, lang, cx);
            // بعد از انتخاب از منو، فوکوس به ویرایشگر برگردد.
            state.focus(window, cx);
            cx.notify();
        });
        self.view_changed(cx);
    }

    fn view_changed(&mut self, cx: &mut Context<Self>) {
        set_menus(self.view, &self.menu_bar, cx);
        cx.notify();
    }
}

impl Render for Plainy {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.view;
        let editor = self.editor.clone();

        let mut root = div()
            .flex()
            .flex_col()
            .size_full()
            .bg(gpui::rgb(PAPER))
            .on_action(cx.listener(Self::toggle_line_numbers))
            .on_action(cx.listener(Self::toggle_status_bar))
            .on_action(cx.listener(Self::toggle_word_wrap))
            .on_action(cx.listener(Self::zoom_in))
            .on_action(cx.listener(Self::zoom_out))
            .on_action(cx.listener(Self::zoom_reset))
            .child(self.render_topbar(window, cx));

        macro_rules! bind_syntax_actions {
            ($root:ident, $cx:ident, $(($lang:expr, $action:ident)),* $(,)?) => {
                $(
                    $root = $root.on_action(
                        $cx.listener(|this, _action: &$action, window, cx| {
                            this.set_language($lang, window, cx);
                        }),
                    );
                )*
            };
        }
        for_each_syntax_lang!(bind_syntax_actions, root, cx);

        let font_size = BASE_FONT_SIZE * self.zoom as f32 / 100.0;
        root = root.child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .child(
                    Editor::new(&self.editor)
                        .appearance(false)
                        .text_size(px(font_size))
                        .h_full()
                        .context_menu(move |menu, _window, cx| {
                            let has_selection = !editor.read(cx).selected_range().is_empty();
                            context_menu(menu, has_selection, view)
                        }),
                )
                .child(self.render_wheel_zoom(cx)),
        );

        if view.status_bar {
            root = root.child(self.render_status_bar(cx));
        }

        root
    }
}
