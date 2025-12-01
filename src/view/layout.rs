use crate::view::traits::Clickable;

use super::{ActiveTheme, Button, Icon, MenuBar, StyledExt};
use gpui::{
    App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, blue,
    div, green, red, relative, svg,
};

pub struct Layout {
    bar: Entity<MenuBar>,
}

impl Layout {
    pub fn new(window: &mut Window, cx: &mut App) -> Entity<Self> {
        let bar = MenuBar::new(window, cx);
        cx.new(|_| Self { bar })
    }
}

impl Render for Layout {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().v_flex().child(self.bar.clone()).child(
            div()
                .v_flex()
                .gap_2()
                .child(div().child("Hello, World!").bg(blue()))
                .child(
                    div()
                        .bg(green())
                        .h_flex()
                        .justify_center()
                        .gap_2()
                        .font_family("Segoe MDL2 Assets")
                        .child("\u{e921}")
                        .child("\u{e923}")
                        .child("\u{e922}")
                        .child("\u{e8bb}"),
                )
                .child(
                    div()
                        .h_flex()
                        .flex_wrap()
                        .justify_center()
                        .items_center()
                        .w_full()
                        .gap_4()
                        .child(Button::new("Button Icon 1").ghost().icon(Icon::Github))
                        .child(
                            Button::new("Button Label")
                                .label("Github")
                                .primary()
                                .on_click(|_, _, _| {
                                    println!("Button Github clicked");
                                }),
                        )
                        .child(
                            Button::new("Button Icon Label 1")
                                .icon(Icon::Github)
                                .label("Github"),
                        ),
                )
                .child(Button::new("Button Icon 2").ghost().icon(Icon::Github))
                .child(Button::new("Button Label").primary().label("Github"))
                .child(
                    Button::new("Button Icon Label 2")
                        .icon(Icon::Github)
                        .label("Github"),
                )
                .child(
                    div()
                        // .h_flex()
                        .flex_none()
                        .justify_center()
                        .gap_2()
                        .p_2()
                        .child(
                            svg()
                                .size_4()
                                .flex_none()
                                .path(Icon::Github.path())
                                .text_color(cx.theme().secondary_foreground)
                                .bg(red()),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .bg(blue())
                                .line_height(relative(1.))
                                .child("label"),
                        )
                        .bg(green()),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .bg(blue())
                        .line_height(relative(1.))
                        .child("label"),
                )
                .child(
                    div().flex().bg(red()).child(
                        div()
                            .flex()
                            .p_2()
                            .bg(blue())
                            .child(div().child("label").bg(green())),
                        // .child("label"))
                    ),
                ),
        )
    }
}
