use super::ActiveTheme;
use gpui::{
    App, Axis, Hsla, IntoElement, ParentElement, PathBuilder, RenderOnce, Styled, Window, canvas,
    div, point, prelude::FluentBuilder, px,
};

#[derive(IntoElement)]
pub struct Divider {
    axis: Axis,
    color: Option<Hsla>,
    style: Style,
}

enum Style {
    Solid,
    Dashed,
}

impl Divider {
    pub fn vertical() -> Self {
        Self {
            axis: Axis::Vertical,
            color: None,
            style: Style::Solid,
        }
    }

    pub fn horizontal() -> Self {
        Self {
            axis: Axis::Horizontal,
            color: None,
            style: Style::Solid,
        }
    }

    pub fn dashed(mut self) -> Self {
        self.style = Style::Dashed;
        self
    }
}

impl RenderOnce for Divider {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(cx.theme().border);
        let width = px(1.5);
        div()
            .flex_none()
            .map(|this| match self.axis {
                Axis::Horizontal => this.h(width).w_full(),
                Axis::Vertical => this.w(width).h_full(),
            })
            .map(|this| match self.style {
                Style::Solid => this.bg(color),
                Style::Dashed => this.child(
                    canvas(
                        move |_, _, _| {},
                        move |bounds, _, window, _| {
                            let mut builder = PathBuilder::stroke(width).dash_array(&[px(5.)]);
                            let (start, end) = match self.axis {
                                Axis::Horizontal => {
                                    let x = bounds.origin.x;
                                    let y = bounds.origin.y + bounds.size.height / 2.0;
                                    (point(x, y), point(x + bounds.size.width, y))
                                }
                                Axis::Vertical => {
                                    let x = bounds.origin.x + bounds.size.width / 2.0;
                                    let y = bounds.origin.y;
                                    (point(x, y), point(x, y + bounds.size.height))
                                }
                            };
                            builder.move_to(start);
                            builder.line_to(end);
                            if let Ok(line) = builder.build() {
                                window.paint_path(line, color);
                            }
                        },
                    )
                    .absolute()
                    .size_full(),
                ),
            })
    }
}
