use gpui::{
    Context, DispatchPhase, HitboxBehavior, IntoElement, ScrollDelta, ScrollEvent, Styled, Window,
    canvas,
};

use super::Plainy;
use crate::actions::{ZoomIn, ZoomOut, ZoomReset};

pub(super) const BASE_FONT_SIZE: f32 = 16.0;
pub(super) const ZOOM_DEFAULT: u32 = 100;
const ZOOM_MIN: u32 = 50;
const ZOOM_MAX: u32 = 300;
const ZOOM_STEP: u32 = 10;
const WHEEL_PIXELS_PER_STEP: f32 = 40.0;

impl Plainy {
    fn set_zoom(&mut self, zoom: u32, cx: &mut Context<Self>) {
        let zoom = zoom.clamp(ZOOM_MIN, ZOOM_MAX);
        if zoom != self.zoom {
            self.zoom = zoom;
            cx.notify();
        }
    }

    pub(super) fn zoom_in(&mut self, _: &ZoomIn, _: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(self.zoom + ZOOM_STEP, cx);
    }

    pub(super) fn zoom_out(&mut self, _: &ZoomOut, _: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(self.zoom.saturating_sub(ZOOM_STEP), cx);
    }

    pub(super) fn zoom_reset(&mut self, _: &ZoomReset, _: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(ZOOM_DEFAULT, cx);
    }

    /// زوم با Ctrl + اسکرول (در macOS با Cmd). رویداد در فاز Capture گرفته می‌شود
    /// تا ویرایشگر هم‌زمان اسکرول نکند.
    pub(super) fn render_wheel_zoom(&self, cx: &mut Context<Self>) -> impl IntoElement {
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
}
