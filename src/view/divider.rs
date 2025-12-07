use super::ActiveTheme;
use gpui::{
    App, Axis, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::FluentBuilder, px,
};

#[derive(IntoElement)]
pub struct Divider {
    label: Option<SharedString>,
    axis: Axis,
    color: Option<Hsla>,
}

impl Divider {
    pub fn vertical() -> Self {
        Self {
            axis: Axis::Vertical,
            label: None,
            color: None,
        }
    }

    pub fn horizontal() -> Self {
        Self {
            axis: Axis::Horizontal,
            label: None,
            color: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for Divider {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .when(self.axis == Axis::Vertical, |this| this.h_full())
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .absolute()
                    .bg(self.color.unwrap_or(cx.theme().border))
                    .map(|this| match self.axis {
                        Axis::Vertical => this.w(px(1.5)).h_full(),
                        Axis::Horizontal => this.h(px(1.5)).w_full(),
                    }),
            )
            .when_some(self.label, |this, label| {
                this.child(
                    div()
                        .px_2()
                        .py_1()
                        .mx_auto()
                        .text_xs()
                        .bg(cx.theme().background)
                        .text_color(cx.theme().muted_foreground)
                        .child(label),
                )
            })
    }
}
