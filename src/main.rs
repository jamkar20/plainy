use std::sync::Arc;

use gpui::{
    Action, Anchor, App, AppContext, Bounds, Context, DispatchPhase, Entity, Focusable,
    HitboxBehavior, InteractiveElement, IntoElement, KeyBinding, Menu, MenuItem, ParentElement,
    QuitMode, Render, ScrollDelta, ScrollEvent, Styled, Subscription, TitlebarOptions, Window,
    WindowBounds, WindowControlArea, WindowOptions, actions, canvas, div, point, px, size,
};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::input::{
    Copy, Cut, Editor, EditorState, InputEvent, Paste, Redo, Search, SelectAll, Undo,
};
use gpui_component::menu::{AppMenuBar, DropdownMenu};
use gpui_component::native_menu::NativeMenu;
use gpui_component::status_bar::StatusBar;
use gpui_component::{
    ActiveTheme, GlobalState, Icon, IconName, Root, RopeExt, Sizable, Theme,
    init as init_components,
};
use gpui_kit_assets::{IconName as Lucide, IconNamed};
use gpui_platform::application;

actions!(
    plainy,
    [
        Quit,
        ToggleLineNumbers,
        ToggleStatusBar,
        ToggleWordWrap,
        ZoomIn,
        ZoomOut,
        ZoomReset,
        SetLangPlain,
        SetLangC,
        SetLangCpp,
        SetLangCSharp,
        SetLangJava,
        SetLangGo,
        SetLangRust,
        SetLangJavaScript,
        SetLangTypeScript,
        SetLangHtml,
        SetLangCss,
        SetLangJsx,
        SetLangTsx,
        SetLangJson,
        SetLangYaml,
        SetLangYml,
        SetLangToml,
        SetLangPython,
    ]
);

const PAPER: u32 = 0xFAF9F6;

const BASE_FONT_SIZE: f32 = 16.0;
const ZOOM_DEFAULT: u32 = 100;
const ZOOM_MIN: u32 = 50;
const ZOOM_MAX: u32 = 300;
const ZOOM_STEP: u32 = 10;
const WHEEL_PIXELS_PER_STEP: f32 = 40.0;

fn lucide_icon(name: impl IconNamed, color: gpui::Hsla, size_px: f32) -> Icon {
    Icon::new(name).text_color(color).with_size(px(size_px))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SyntaxLanguage {
    Plain,
    C,
    Cpp,
    CSharp,
    Java,
    Go,
    Rust,
    JavaScript,
    TypeScript,
    Html,
    Css,
    Jsx,
    Tsx,
    Json,
    Yaml,
    Yml,
    Toml,
    Python,
}

impl SyntaxLanguage {
    const fn label(self) -> &'static str {
        match self {
            Self::Plain => "Plain Text",
            Self::C => "C",
            Self::Cpp => "C++",
            Self::CSharp => "C#",
            Self::Java => "Java",
            Self::Go => "Go",
            Self::Rust => "Rust",
            Self::JavaScript => "JavaScript",
            Self::TypeScript => "TypeScript",
            Self::Html => "HTML",
            Self::Css => "CSS",
            Self::Jsx => "JSX",
            Self::Tsx => "TSX",
            Self::Json => "JSON",
            Self::Yaml => "YAML",
            Self::Yml => "YML",
            Self::Toml => "TOML",
            Self::Python => "Python",
        }
    }

    /// شناسه رایج برای رجیستری‌های هایلایتر (مثل tree-sitter / syntect / gpui_component).
    const fn language_id(self) -> &'static str {
        match self {
            Self::Plain => "text",
            Self::C => "c",
            Self::Cpp => "cpp",
            Self::CSharp => "csharp",
            Self::Java => "java",
            Self::Go => "go",
            Self::Rust => "rust",
            Self::JavaScript => "javascript",
            Self::TypeScript => "typescript",
            Self::Html => "html",
            Self::Css => "css",
            Self::Jsx => "jsx",
            Self::Tsx => "tsx",
            Self::Json => "json",
            Self::Yaml | Self::Yml => "yaml",
            Self::Toml => "toml",
            Self::Python => "python",
        }
    }

    /// تشخیص خودکار زبان از روی پسوند فایل (در صورت باز کردن فایل در آینده).
    #[allow(dead_code)]
    fn from_extension(ext: &str) -> Self {
        match ext.to_ascii_lowercase().as_str() {
            "c" | "h" => Self::C,
            "cpp" | "cc" | "cxx" | "hpp" | "hxx" => Self::Cpp,
            "cs" => Self::CSharp,
            "java" => Self::Java,
            "go" => Self::Go,
            "rs" => Self::Rust,
            "js" | "mjs" | "cjs" => Self::JavaScript,
            "ts" | "mts" | "cts" => Self::TypeScript,
            "html" | "htm" => Self::Html,
            "css" => Self::Css,
            "jsx" => Self::Jsx,
            "tsx" => Self::Tsx,
            "json" => Self::Json,
            "yaml" => Self::Yaml,
            "yml" => Self::Yml,
            "toml" => Self::Toml,
            "py" => Self::Python,
            _ => Self::Plain,
        }
    }
}

macro_rules! for_each_syntax_lang {
    ($macro:ident, $($arg:tt),* $(,)?) => {
        $macro!(
            $($arg,)*
            (SyntaxLanguage::Plain, SetLangPlain),
            (SyntaxLanguage::C, SetLangC),
            (SyntaxLanguage::Cpp, SetLangCpp),
            (SyntaxLanguage::CSharp, SetLangCSharp),
            (SyntaxLanguage::Java, SetLangJava),
            (SyntaxLanguage::Go, SetLangGo),
            (SyntaxLanguage::Rust, SetLangRust),
            (SyntaxLanguage::JavaScript, SetLangJavaScript),
            (SyntaxLanguage::TypeScript, SetLangTypeScript),
            (SyntaxLanguage::Html, SetLangHtml),
            (SyntaxLanguage::Css, SetLangCss),
            (SyntaxLanguage::Jsx, SetLangJsx),
            (SyntaxLanguage::Tsx, SetLangTsx),
            (SyntaxLanguage::Json, SetLangJson),
            (SyntaxLanguage::Yaml, SetLangYaml),
            (SyntaxLanguage::Yml, SetLangYml),
            (SyntaxLanguage::Toml, SetLangToml),
            (SyntaxLanguage::Python, SetLangPython),
        );
    };
}

#[derive(Clone, Copy)]
struct ViewOptions {
    line_numbers: bool,
    status_bar: bool,
    word_wrap: bool,
    language: SyntaxLanguage,
}

struct Plainy {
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
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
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

    fn set_zoom(&mut self, zoom: u32, cx: &mut Context<Self>) {
        let zoom = zoom.clamp(ZOOM_MIN, ZOOM_MAX);
        if zoom != self.zoom {
            self.zoom = zoom;
            cx.notify();
        }
    }

    fn zoom_in(&mut self, _: &ZoomIn, _: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(self.zoom + ZOOM_STEP, cx);
    }

    fn zoom_out(&mut self, _: &ZoomOut, _: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(self.zoom.saturating_sub(ZOOM_STEP), cx);
    }

    fn zoom_reset(&mut self, _: &ZoomReset, _: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(ZOOM_DEFAULT, cx);
    }

    /// زوم با Ctrl + اسکرول (در macOS با Cmd). رویداد در فاز Capture گرفته می‌شود
    /// تا ویرایشگر هم‌زمان اسکرول نکند.
    fn render_wheel_zoom(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |_, hitbox, window, _| {
                window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture
                        || !event.modifiers.secondary(cx)
                        || !hitbox.should_handle_scroll(window)
                    {
                        return;
                    }
                    let delta = event.delta;
                    this.update(cx, |this, cx| {
                        // هر پلهٔ چرخ ماوس یک قدم زوم است؛ تاچ‌پد رویدادهای ریز و
                        // پشت‌سرهم می‌فرستد، پس تا رسیدن به آستانه جمع می‌شوند.
                        let steps = match delta {
                            ScrollDelta::Lines(lines) => lines.y,
                            ScrollDelta::Pixels(pixels) => {
                                this.wheel_accum += f32::from(pixels.y);
                                if this.wheel_accum.abs() < WHEEL_PIXELS_PER_STEP {
                                    return;
                                }
                                std::mem::take(&mut this.wheel_accum)
                            }
                        };
                        if steps > 0.0 {
                            this.set_zoom(this.zoom + ZOOM_STEP, cx);
                        } else if steps < 0.0 {
                            this.set_zoom(this.zoom.saturating_sub(ZOOM_STEP), cx);
                        }
                    });
                    cx.stop_propagation();
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    fn view_changed(&mut self, cx: &mut Context<Self>) {
        set_menus(self.view, &self.menu_bar, cx);
        cx.notify();
    }

    fn render_topbar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_zoomed = window.is_maximized();
        let icon_color = cx.theme().foreground;

        let mut bar = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .h(px(36.0))
            .w_full()
            .bg(gpui::rgb(PAPER))
            .border_b_1()
            .border_color(cx.theme().border);

        let mut left = div().flex().items_center().gap_2().px(px(6.0));
        if cfg!(target_os = "macos") {
            left = left.pl(px(68.0));
        } else {
            left = left.child(self.menu_bar.clone());
        }
        left = left
            .child(lucide_icon(
                IconName::FileText,
                cx.theme().muted_foreground,
                15.0,
            ))
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(cx.theme().muted_foreground)
                    .child("Plainy"),
            );

        let drag_spacer = div()
            .flex_1()
            .h_full()
            .window_control_area(WindowControlArea::Drag);

        bar = bar.child(left).child(drag_spacer);

        if cfg!(target_os = "windows") {
            // کلیک این دکمه‌ها را خود ویندوز از روی `window_control_area` انجام می‌دهد
            // (بزرگ‌کردن و بازگرداندن، و منوی Snap).
            let control = |area: WindowControlArea, icon: IconName| {
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(46.0))
                    .h_full()
                    .text_color(icon_color)
                    .window_control_area(area)
                    .child(Icon::new(icon).with_size(px(14.0)))
            };
            let secondary = cx.theme().secondary;

            let controls = div()
                .flex()
                .items_center()
                .h_full()
                .child(
                    control(WindowControlArea::Min, IconName::WindowMinimize)
                        .hover(move |s| s.bg(secondary)),
                )
                .child(
                    control(
                        WindowControlArea::Max,
                        if is_zoomed {
                            IconName::WindowRestore
                        } else {
                            IconName::WindowMaximize
                        },
                    )
                    .hover(move |s| s.bg(secondary)),
                )
                .child(
                    control(WindowControlArea::Close, IconName::WindowClose)
                        .hover(|s| s.bg(gpui::rgb(0xE81123)).text_color(gpui::white())),
                );

            bar = bar.child(controls);
        }

        bar
    }

    fn render_status_bar(&self, cx: &mut Context<Self>) -> StatusBar {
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

/// نقطه اتصال زبان انتخاب‌شده به `EditorState`.
/// در نسخه `gpui_component` خود متد متناظر (مثلاً `set_highlighter`) را در اینجا فراخوانی کنید.
fn apply_language_to_state(
    state: &mut EditorState,
    lang: SyntaxLanguage,
    cx: &mut Context<EditorState>,
) {
    state.set_highlighter(lang.language_id(), cx);
}

fn push_syntax_menu_items(items: &mut Vec<MenuItem>, selected: SyntaxLanguage) {
    macro_rules! push_items {
        ($items:ident, $selected:ident, $(($lang:expr, $action:expr)),* $(,)?) => {
            $(
                $items.push(
                    MenuItem::action($lang.label(), $action).checked($lang == $selected),
                );
            )*
        };
    }
    for_each_syntax_lang!(push_items, items, selected);
}

fn build_syntax_submenu(selected: SyntaxLanguage) -> NativeMenu {
    let mut submenu = NativeMenu::new();
    macro_rules! push_native {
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
    for_each_syntax_lang!(push_native, submenu, selected);
    submenu
}

fn set_menus(view: ViewOptions, menu_bar: &Entity<AppMenuBar>, cx: &mut App) {
    cx.set_menus(build_menus(view));
    let owned = build_menus(view).into_iter().map(Menu::owned).collect();
    GlobalState::global_mut(cx).set_app_menus(owned);
    menu_bar.update(cx, |menu_bar, cx| menu_bar.reload(cx));
}

fn menu(name: &'static str, items: Vec<MenuItem>) -> Menu {
    Menu {
        name: name.into(),
        items,
        disabled: false,
    }
}

fn build_menus(view: ViewOptions) -> Vec<Menu> {
    let mut syntax_items = Vec::new();
    push_syntax_menu_items(&mut syntax_items, view.language);

    vec![
        menu("Plainy", vec![MenuItem::action("Quit", Quit)]),
        menu(
            "Edit",
            vec![
                MenuItem::action("Undo", Undo),
                MenuItem::action("Redo", Redo),
                MenuItem::separator(),
                MenuItem::action("Cut", Cut),
                MenuItem::action("Copy", Copy),
                MenuItem::action("Paste", Paste),
                MenuItem::separator(),
                MenuItem::action("Select All", SelectAll),
                MenuItem::action("Find", Search),
            ],
        ),
        menu(
            "View",
            vec![
                MenuItem::action("Line Numbers", ToggleLineNumbers).checked(view.line_numbers),
                MenuItem::action("Status Bar", ToggleStatusBar).checked(view.status_bar),
                MenuItem::action("Word Wrap", ToggleWordWrap).checked(view.word_wrap),
                MenuItem::separator(),
                MenuItem::action("Zoom In", ZoomIn),
                MenuItem::action("Zoom Out", ZoomOut),
                MenuItem::action("Reset Zoom", ZoomReset),
            ],
        ),
        menu("Syntax", syntax_items),
    ]
}

fn context_menu(menu: NativeMenu, has_selection: bool, view: ViewOptions) -> NativeMenu {
    let action = |action: &dyn Action| action.boxed_clone();
    let syntax_submenu = build_syntax_submenu(view.language);

    menu.menu("Undo", action(&Undo))
        .menu("Redo", action(&Redo))
        .separator()
        .menu_with_disabled("Cut", !has_selection, action(&Cut))
        .menu_with_disabled("Copy", !has_selection, action(&Copy))
        .menu("Paste", action(&Paste))
        .menu("Select All", action(&SelectAll))
        .separator()
        .menu("Find", action(&Search))
        .separator()
        .submenu("Syntax", syntax_submenu)
        .separator()
        .submenu(
            "View",
            NativeMenu::new()
                .menu_with_check(
                    "Line Numbers",
                    view.line_numbers,
                    action(&ToggleLineNumbers),
                )
                .menu_with_check("Status Bar", view.status_bar, action(&ToggleStatusBar))
                .menu_with_check("Word Wrap", view.word_wrap, action(&ToggleWordWrap))
                .separator()
                .menu("Zoom In", action(&ZoomIn))
                .menu("Zoom Out", action(&ZoomOut))
                .menu("Reset Zoom", action(&ZoomReset)),
        )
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

fn apply_paper_background(cx: &mut App) {
    Theme::update(cx, |theme| {
        let mut highlight = (*theme.highlight_theme).clone();
        highlight.style.editor_background = Some(gpui::rgb(PAPER).into());
        highlight.style.editor_gutter_background = Some(gpui::rgb(PAPER).into());
        theme.highlight_theme = Arc::new(highlight);
    });
}

fn main() {
    application()
        // `AllAssets` لازم است چون آیکون‌های TextCursor و Braces در بسته پیش‌فرض نیستند.
        .with_assets(gpui_kit_assets::AllAssets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            init_components(cx);
            apply_paper_background(cx);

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

            let bounds = Bounds::centered(None, size(px(900.0), px(620.0)), cx);

            let window_options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Plainy".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(12.0), px(10.0))),
                }),
                ..Default::default()
            };

            let window = cx.open_window(window_options, |window, cx| {
                let view = cx.new(|cx| Plainy::new(window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            });

            cx.spawn(async move |_cx| {
                window.await.expect("failed to open window");
            })
            .detach();
            cx.activate(true);
        });
}