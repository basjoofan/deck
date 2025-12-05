use super::{
    ActiveTheme, Button, Clickable, Divider, Icon, MenuBar, Popover, StyledExt, Theme, ThemeMode,
};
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
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
                    Button::new("Button About")
                        .icon(Icon::Info)
                        .label("About")
                        .on_click(|_, window, cx| {
                            println!("Button About clicked");
                            window.dispatch_action(Box::new(super::actions::About), cx);
                        }),
                )
                .child(
                    Button::new("Change Theme")
                        .icon(match cx.theme().mode {
                            ThemeMode::Light => Icon::Sun,
                            ThemeMode::Dark => Icon::Moon,
                        })
                        .label(match cx.theme().mode {
                            ThemeMode::Light => "Change to Dark",
                            ThemeMode::Dark => "Change to Light",
                        })
                        .on_click(|_, window, cx| {
                            let mode = match cx.theme().mode {
                                ThemeMode::Light => ThemeMode::Dark,
                                ThemeMode::Dark => ThemeMode::Light,
                            };
                            Theme::change(mode, Some(window), cx);
                        }),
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
                )
                .child(
                    div()
                        .size_full()
                        .child(Divider::horizontal().label("label")),
                ),
        )
    }
}
