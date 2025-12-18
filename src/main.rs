mod view;

use gpui::Application;
use view::{Assets, Workspace};

fn main() {
    let app = Application::new().with_assets(Assets);
    app.run(move |cx| {
        let options = Workspace::init(cx);
        cx.activate(true);
        cx.spawn(async move |cx| {
            cx.open_window(options, Workspace::root)
                .expect("Failed to open window");
        })
        .detach();
    });
}
