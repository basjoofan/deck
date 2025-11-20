use super::{ActiveTheme, Theme};
use gpui::{AnyView, App, Context, IntoElement, ParentElement, Render, Styled, Window, div};

pub struct Workspace {
    view: AnyView,
}

impl Workspace {
    pub fn new(view: AnyView, _: &mut Window, _: &mut Context<Self>) -> Self {
        Self { view }
    }

    pub fn init(cx: &mut App) {
        Theme::init(cx);
        cx.on_window_closed(|cx| {
            println!("on_window_closed...");
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let base_size = cx.theme().font_size;
        window.set_rem_size(base_size);
        div()
            .relative()
            .size_full()
            .font_family(cx.theme().font_family.clone())
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(self.view.clone())
    }
}
