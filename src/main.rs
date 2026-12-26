use gpui::{
    App, AppContext, Bounds, Context, Entity, IntoElement, ParentElement, QuitMode, Render, Styled,
    Window, WindowBounds, WindowOptions, div, px, size,
};
use gpui_component::input::{Textarea, TextareaState};
use gpui_component::{Root, init as init_components};
use gpui_platform::application;

struct Plainy {
    textarea: Entity<TextareaState>,
}

impl Plainy {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let textarea = cx.new(|cx| TextareaState::new(window, cx).placeholder("Start writing..."));

        textarea.update(cx, |state, cx| state.focus(window, cx));

        Self { textarea }
    }
}

impl Render for Plainy {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(gpui::rgb(0xFAF9F6))
            .p(px(24.0))
            .child(
                Textarea::new(&self.textarea)
                    .appearance(false)
                    .text_size(px(16.0))
                    .size_full(),
            )
    }
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            init_components(cx);

            let bounds = Bounds::centered(None, size(px(900.0), px(620.0)), cx);

            let window_options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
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
