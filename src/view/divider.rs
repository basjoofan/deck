use super::ActiveTheme;
use gpui::{
    App, Axis, Hsla, IntoElement, RenderOnce, Styled, Window, div, prelude::FluentBuilder, px,
};

#[derive(IntoElement)]
pub struct Divider {
    axis: Axis,
    color: Option<Hsla>,
}

impl Divider {
    pub fn vertical() -> Self {
        Self {
            axis: Axis::Vertical,
            color: None,
        }
    }

    pub fn horizontal() -> Self {
        Self {
            axis: Axis::Horizontal,
            color: None,
        }
    }
}

impl RenderOnce for Divider {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .flex_none()
            .map(|this| match self.axis {
                Axis::Vertical => this.w(px(1.5)).h_full(),
                Axis::Horizontal => this.h(px(1.5)).w_full(),
            })
            .bg(self.color.unwrap_or(cx.theme().border))
    }
}
