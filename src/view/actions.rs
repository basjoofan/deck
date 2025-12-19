use gpui::{App, KeyBinding, Menu, MenuItem, PromptLevel, actions};
use gpui_component::Root;

actions! {
    menu,
    [
        About,
        Check,
        Settings,
        Quit,
        New,
        Open,
        Close,
        Documentation,
        Report,
        ToggleFullScreen
    ]
}

pub fn init(cx: &mut App) {
    cx.set_menus(vec![
        Menu {
            name: env!("CARGO_BIN_NAME").into(),
            items: vec![
                MenuItem::action("About", About),
                MenuItem::action("Check for updates...", Check),
                MenuItem::Separator,
                MenuItem::action("Settings", Settings),
                MenuItem::Separator,
                MenuItem::action("Quit", Quit),
            ],
        },
        Menu {
            name: "File".into(),
            items: vec![
                MenuItem::action("New", New),
                MenuItem::action("Open...", Open),
                MenuItem::Separator,
                MenuItem::action("Close", Close),
            ],
        },
        Menu {
            name: "Help".into(),
            items: vec![
                MenuItem::action("Documentation", Documentation),
                MenuItem::action("Report issue", Report),
            ],
        },
    ]);

    cx.on_action(|_: &About, cx: &mut App| {
        match cx.active_window().and_then(|w| w.downcast::<Root>()) {
            Some(workspace) => {
                cx.defer(move |cx| {
                    workspace
                        .update(cx, |_, window, cx| {
                            let name = env!("CARGO_BIN_NAME");
                            let version = env!("CARGO_PKG_VERSION");
                            let message = format!("{name} {version}");
                            let detail = option_env!("GIT_COMMIT_SHA").unwrap_or("no sha");
                            let prompt = window.prompt(
                                PromptLevel::Info,
                                &message,
                                Some(detail),
                                &["Copy", "OK"],
                                cx,
                            );
                            cx.spawn(async move |_, cx| {
                                if let Ok(0) = prompt.await {
                                    let content = format!("{}\n{}", message, detail);
                                    cx.update(|cx| {
                                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                            content,
                                        ));
                                    })
                                    .ok();
                                }
                            })
                            .detach();
                        })
                        .expect("Failed to update window");
                });
            }
            None => {
                println!("no active window...");
            }
        }
    });

    cx.on_action(|_: &Quit, cx: &mut App| {
        cx.quit();
    });

    cx.bind_keys([
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-q", Quit, None),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("alt-f4", Quit, None),
    ]);
}
