use super::{ActiveTheme, StyledExt, actions::*};
use gpui::{
    App, AppContext, Context, Entity, InteractiveElement, IntoElement, Menu, MenuItem, MouseButton,
    OwnedMenu, OwnedMenuItem, ParentElement, Render, Styled, Window, div,
};

pub struct Menus {
    menus: Vec<OwnedMenu>,
}

impl Menus {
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
        let menus = cx.get_menus().unwrap_or_default();
        cx.new(|_| Self { menus })
    }
}

impl Render for Menus {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut menus = div().v_flex();
        for menu in &self.menus {
            menus = menus.child(menu.name.clone());
            for item in &menu.items {
                match item {
                    OwnedMenuItem::Action { name, action, .. } => {
                        let action = action.boxed_clone();
                        menus = menus.child(
                            div()
                                .child(name.clone())
                                .on_mouse_down(MouseButton::Left, {
                                    move |_, window, cx| {
                                        window.dispatch_action(action.boxed_clone(), cx);
                                    }
                                })
                                .hover(|this| this.bg(cx.theme().secondary_hover)),
                        )
                    }
                    OwnedMenuItem::Separator => menus = menus.child("~~~~~~~~~~~~~~~~"),
                    _ => {}
                }
            }
        }
        menus
    }
}
