use super::{ActiveTheme, Icon, Platform, StyledExt, Workspace, actions::*};
use gpui::{
    App, AppContext, Context, ElementId, Entity, Hsla, InteractiveElement, IntoElement, Menu,
    MenuItem, MouseButton, OwnedMenu, ParentElement, Pixels, PromptLevel, Render, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, TitlebarOptions, Window, WindowControlArea,
    div, point, prelude::FluentBuilder, px, svg,
};

pub struct Bar {
    menus: Vec<OwnedMenu>,
}

impl Bar {
    pub fn new(_: &mut Window, cx: &mut App) -> Entity<Self> {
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
        cx.on_action(|_: &Quit, cx: &mut App| {
            cx.quit();
        });
        cx.on_action(|_: &About, cx: &mut App| {
            match cx.active_window().and_then(|w| w.downcast::<Workspace>()) {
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
        let menus = cx.get_menus().unwrap_or_default();
        cx.new(|_| Self { menus })
    }

    fn on_action_settings(&mut self, _: &Settings, _: &mut Window, _: &mut Context<Self>) {
        println!("on action settings...");
    }

    pub fn height(window: &mut Window) -> Pixels {
        (1.75 * window.rem_size()).max(px(34.))
    }

    pub fn options() -> Option<TitlebarOptions> {
        Some(TitlebarOptions {
            title: Some(SharedString::from(env!("CARGO_BIN_NAME"))),
            appears_transparent: true,
            traffic_light_position: Some(point(px(9.0), px(9.0))),
        })
    }
}

impl Render for Bar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("bar")
            .h_flex()
            .w_full()
            .h(Self::height(window))
            .border_b_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .window_control_area(WindowControlArea::Drag)
            // Note: On Windows the title bar behavior is handled by the platform implementation.
            .when(Platform::mac(), |this| {
                this.on_click(|event, window, _| {
                    if event.click_count() == 2 {
                        window.titlebar_double_click();
                    }
                })
                // Magic macOS traffic lights
                .pl(px(71.))
            })
            .when(Platform::linux(), |this| {
                this.on_click(|event, window, _| {
                    if event.click_count() == 2 {
                        window.zoom_window();
                    }
                })
            })
            .child(div().h_flex().h_full().justify_start().child("left"))
            .child(
                div()
                    .h_flex()
                    .h_full()
                    .justify_end()
                    .flex_auto()
                    .child("right"),
            )
            .child(
                div()
                    .h_flex()
                    .h_full()
                    .when(!window.is_fullscreen(), |this| match Platform::platform() {
                        Platform::Mac => this,
                        Platform::Linux | Platform::Windows => this.child(WindowControls::new()),
                    }),
            )
        // div()
        // .bg(red())
        //     .on_action(cx.listener(Self::on_action_about))
        //     .on_action(cx.listener(Self::on_action_settings))
        //     .id("bar")
        //     .child(
        //         div()
        //             // .child(
        //             //     div().flex().items_center().child(
        //             //         Button::new("menu")
        //             //             .ghost()
        //             //             .icon(IconName::Menu)
        //             //             .popup_menu(|menu, window, cx| {
        //             //                 menu.submenu("File", window, cx, |menu, _, _| {
        //             //                     menu.menu("New", Box::new(New))
        //             //                         .menu("Open", Box::new(Open))
        //             //                         .separator()
        //             //                         .menu("Close", Box::new(Close))
        //             //                 })
        //             //                 .submenu(
        //             //                     "Help",
        //             //                     window,
        //             //                     cx,
        //             //                     |menu, _, _| {
        //             //                         menu.scrollable().menu("About", Box::new(About))
        //             //                     },
        //             //                 )
        //             //             })
        //             //             .anchor(Corner::TopLeft),
        //             //     ),
        //             // )
        //             .child(format!("{} menus", self.menus.len()))
        //             .child(
        //                 div()
        //                     .flex()
        //                     .items_center()
        //                     .justify_end()
        //                     .px_2()
        //                     .gap_2()
        //                     // .child(
        //                     //     Button::new("settings")
        //                     //         .ghost()
        //                     //         .icon(IconName::Settings)
        //                     //         .popup_menu(
        //                     //             |menu: gpui_component::popup_menu::PopupMenu,
        //                     //              window,
        //                     //              cx| {
        //                     //                 menu.menu_with_icon(
        //                     //                     "Settings",
        //                     //                     IconName::Settings,
        //                     //                     Box::new(Settings),
        //                     //                 )
        //                     //                 .menu_with_icon(
        //                     //                     "About",
        //                     //                     IconName::Info,
        //                     //                     Box::new(About),
        //                     //                 )
        //                     //                 .submenu(
        //                     //                     "Help",
        //                     //                     window,
        //                     //                     cx,
        //                     //                     |menu, _, _| menu.menu("About", Box::new(About)),
        //                     //                 )
        //                     //             },
        //                     //         )
        //                     //         .anchor(Corner::TopRight),
        //                     // )
        //                     // .child(
        //                     //     Button::new("github")
        //                     //         .icon(IconName::GitHub)
        //                     //         .ghost()
        //                     //         .on_click(|_, _, cx| {
        //                     //             cx.open_url("https://github.com/longbridge/gpui-component")
        //                     //         }),
        //                     // ),
        //             )
        //             .text_color(red()),
        //     )
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
enum WindowControlType {
    Minimize,
    Restore,
    Maximize,
    Close,
}

impl WindowControlType {
    fn icon(&self) -> Icon {
        match self {
            WindowControlType::Minimize => Icon::Minimize,
            WindowControlType::Restore => Icon::Restore,
            WindowControlType::Maximize => Icon::Maximize,
            WindowControlType::Close => Icon::Close,
        }
    }

    fn area(&self) -> WindowControlArea {
        match self {
            WindowControlType::Minimize => WindowControlArea::Min,
            WindowControlType::Maximize | WindowControlType::Restore => WindowControlArea::Max,
            WindowControlType::Close => WindowControlArea::Close,
        }
    }

    fn invoke(&self, window: &mut Window) {
        match self {
            WindowControlType::Minimize => window.minimize_window(),
            WindowControlType::Restore => window.zoom_window(),
            WindowControlType::Maximize => window.zoom_window(),
            WindowControlType::Close => window.remove_window(),
        }
    }

    fn hover_color(&self, cx: &mut App) -> Hsla {
        match self {
            WindowControlType::Close => cx.theme().danger_hover,
            _ => cx.theme().secondary_hover,
        }
    }

    fn active_color(&self, cx: &mut App) -> Hsla {
        match self {
            WindowControlType::Close => cx.theme().danger_active,
            _ => cx.theme().secondary_active,
        }
    }
}

#[derive(IntoElement)]
struct WindowControl {
    id: ElementId,
    control: WindowControlType,
}

impl WindowControl {
    fn new(id: impl Into<ElementId>, control: WindowControlType) -> Self {
        Self {
            id: id.into(),
            control,
        }
    }
}

impl RenderOnce for WindowControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .h_flex()
            .id(self.id)
            .justify_center()
            .content_center()
            .occlude()
            .size(Bar::height(window))
            .child(
                svg()
                    .size_4()
                    .flex_none()
                    .path(self.control.icon().path())
                    .text_color(cx.theme().secondary_foreground),
            )
            .hover(|this| this.bg(self.control.hover_color(cx)))
            .active(|this| this.bg(self.control.active_color(cx)))
            .on_mouse_move(|_, _, cx| cx.stop_propagation())
            .when(Platform::linux(), |this| {
                this.on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    self.control.invoke(window);
                })
            })
            .when(Platform::windows(), |this| {
                this.window_control_area(self.control.area())
            })
    }
}

#[derive(IntoElement)]
struct WindowControls;

impl WindowControls {
    fn new() -> Self {
        Self {}
    }
}

impl RenderOnce for WindowControls {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .h_flex()
            .h_full()
            .id("window-controls")
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(WindowControl::new("minimize", WindowControlType::Minimize))
            .child(WindowControl::new(
                "maximize-or-restore",
                match window.is_maximized() {
                    true => WindowControlType::Restore,
                    false => WindowControlType::Maximize,
                },
            ))
            .child(WindowControl::new("close", WindowControlType::Close))
    }
}
