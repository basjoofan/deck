use super::{MenuBar, Icon, StyledExt};
use gpui::{
    App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    Styled, Window, black, div, green, svg,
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
        div()
            .v_flex()
            .child(self.bar.clone())
            .child("Hello, World!")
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
                svg()
                    .size_4()
                    .flex_none()
                    .path(Icon::Minimize.path())
                    .text_color(black())
                    .hover(|this| this.text_color(green())),
            )
    }
}
