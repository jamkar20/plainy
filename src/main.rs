mod actions;
mod app;
mod icons;
mod keybindings;
mod language;
mod menus;
mod theme;
mod view_options;

use gpui::{
    App, AppContext, Bounds, QuitMode, TitlebarOptions, WindowBounds, WindowOptions, point, px,
    size,
};
use gpui_component::{Root, init as init_components};
use gpui_platform::application;

use crate::app::Plainy;

fn main() {
    application()
        // `AllAssets` لازم است چون آیکون‌های TextCursor و Braces در بسته پیش‌فرض نیستند.
        .with_assets(gpui_kit_assets::AllAssets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            init_components(cx);
            theme::apply_paper_background(cx);
            keybindings::init(cx);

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
