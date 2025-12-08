mod view;

use gpui::{AppContext, Application};
use view::{Assets, Layout, Workspace};

fn main() {
    let app = Application::new().with_assets(Assets);
    app.run(move |cx| {
        let options = Workspace::init(cx);
        cx.activate(true);
        cx.spawn(async move |cx| {
            cx.open_window(options, |window, cx| {
                let view = Layout::new(window, cx);
                cx.new(|cx| Workspace::new(view.into(), window, cx))
            })
            .expect("Failed to open window");
        })
        .detach();
    });
}
