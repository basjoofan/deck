use super::{ActiveTheme, Bar, Theme, actions};
use gpui::{
    AnyView, App, Bounds, Context, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowKind, WindowOptions, div,
};

pub struct Workspace {
    view: AnyView,
}

impl Workspace {
    pub fn new(view: AnyView, _: &mut Window, _: &mut Context<Self>) -> Self {
        Self { view }
    }

    pub fn init(cx: &mut App) -> WindowOptions {
        Theme::init(cx);
        actions::init(cx);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        Self::options(cx)
    }

    fn options(cx: &mut App) -> WindowOptions {
        let window_bounds = cx.primary_display().map(|display| {
            let mut size = display.bounds().size;
            println!("Display size: {:?}", size);
            size.width = size.width * 0.8;
            size.height = size.height * 0.8;
            let bounds = Bounds::centered(None, size, cx);
            WindowBounds::Windowed(bounds)
        });
        WindowOptions {
            window_bounds,
            titlebar: Bar::options(),
            kind: WindowKind::Normal,
            ..Default::default()
        }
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
            .child({
                gpui::canvas(
                    |bounds, _, _| {
                        println!("Workspace bounds: {:?}", bounds);
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full()
            })
    }
}
