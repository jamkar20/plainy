use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Styled, Window, WindowControlArea,
    div, px,
};
use gpui_component::{ActiveTheme, Icon, IconName, Sizable};

use super::Plainy;
use crate::icons::lucide_icon;
use crate::theme::PAPER;

impl Plainy {
    pub(super) fn render_topbar(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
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
}
