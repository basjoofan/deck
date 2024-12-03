use crate::view::traits::Clickable;

use super::{Button, Icon, MenuBar, Popover, StyledExt};
use gpui::{
    App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div,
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
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().v_flex().child(self.bar.clone()).child(
            div()
                .v_flex()
                .gap_2()
                .child(div().child("Hello, World!"))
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
                        .h_flex()
                        .flex_wrap()
                        .justify_center()
                        .items_center()
                        .w_full()
                        .gap_4()
                        .child(
                            Popover::new("Popover")
                                .trigger(Button::new("Button Popover").label("Popover"))
                                .child("Hello, this is a Popover.")
                                .child("You can put any content here."),
                        ),
                ),
        )
    }
}
