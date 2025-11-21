use super::{ActiveTheme, StyledExt, TitleBar};
use gpui::{
    App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div,
};

pub struct Panel {
    bar: Entity<TitleBar>,
}

impl Panel {
    pub fn new(window: &mut Window, cx: &mut App) -> Entity<Self> {
        let bar = TitleBar::new(window, cx, "Settings");
        cx.new(|_| Self { bar })
    }
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let base_size = cx.theme().font_size;
        window.set_rem_size(base_size);
        div()
            .size_full()
            .font_family(cx.theme().font_family.clone())
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .v_flex()
            .child(self.bar.clone())
            .child("Settings Items")
    }
}
