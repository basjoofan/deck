mod view;

use gpui::{AppContext, Application, WindowOptions};
use view::{Assets, Bar, Layout, Root};

fn main() {
    let app = Application::new().with_assets(Assets);
    app.run(move |cx| {
        Root::init(cx);
        cx.activate(true);
        cx.spawn(async move |cx| {
            let options = WindowOptions {
                titlebar: Bar::options(),
                ..Default::default()
            };
            cx.open_window(options, |window, cx| {
                let view = Layout::new(window, cx);
                cx.new(|cx| Root::new(view.into(), window, cx))
            })
            .expect("Failed to open window");
        })
        .detach();
    });
}
