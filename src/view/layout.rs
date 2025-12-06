use super::{
    ActiveTheme, Button, Clickable, Divider, Icon, MenuBar, Popover, StyledExt, Theme, ThemeMode,
};
use gpui::{
    App, AppContext, Bounds, Context, CursorStyle, DragMoveEvent, Empty, Entity, Half, InteractiveElement, IntoElement, IsZero, MouseMoveEvent, ParentElement, Pixels, Point, Render, StatefulInteractiveElement, Styled, Window, black, blue, bounds, canvas, div, green, prelude::FluentBuilder, px, red, size, yellow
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = window.use_keyed_state("layout-left", cx, |_, _| ResizeState::default());
        let width = state.read(cx).width;
        div().v_flex().size_full().child(self.bar.clone()).child(
            div()
                .h_flex()
                .size_full()
                .child(
                    div()
                        .flex_none()
                        .map(|this| match width {
                            Some(width) => this.flex_basis(width),
                            None => this.w_1_5(),
                        })
                        .h_full()
                        .child("left")
                        .child({
                            canvas(
                                {
                                    let state = state.clone();
                                    move |bounds, _, cx| {
                                        state.update(cx, |state, cx| {
                                            println!("left bounds: {:?}", bounds);
                                            state.bounds = bounds;
                                            if state.width.is_none() {
                                                state.width = Some(bounds.size.width);
                                            }
                                        })
                                    }
                                },
                                |_, _, _, _| {},
                            )
                            .size_full()
                        })
                        .bg(red()),
                )
                .child(
                    div()
                        .id("resize-left")
                        .flex()
                        .flex_none()
                        .flex_basis(px(4.))
                        .h_full()
                        .bg(cx.theme().background)
                        .cursor_col_resize()
                        .justify_center()
                        .child(div().h_full().w(px(1.)).bg(cx.theme().border))
                        .on_drag(
                            ResizeDrag::new(),
                            move |resize_drag: &ResizeDrag, position, _, cx| {
                                println!("on drag: {:?}", position);
                                cx.new(|_| resize_drag.position(position))
                            },
                        )
                        .on_drag_move(cx.listener(move |_, drag: &DragMoveEvent<ResizeDrag>, _, cx| {
                            let event = &drag.event;
                            let resize_drag = drag.dragged_item();
                            println!("drag move: {event:?}, {resize_drag:?}");
                            state.update(cx, |state, _| {
                                let width = event.position.x - state.bounds.left();
                                println!("drag width: {:?}", width);
                                state.width = Some(width);
                            });
                        }))
                        .child({
                            canvas(
                                {
                                    move |bounds, _, cx| {
                                        println!("resize bounds: {:?}", bounds);
                                    }
                                },
                                |_, _, _, _| {},
                            )
                            .absolute()
                            .size_full()
                        }),
                )
                .child(
                    div()
                        .h_flex()
                        .size_full()
                        .child(div().h_full().w_1_2().child("center").bg(yellow()))
                        .child(Divider::vertical())
                        .child(div().h_full().w_1_2().child("right").bg(blue())),
                ),
        )
        // div()
        //     .v_flex()
        //     .gap_2()
        //     .child(div().child("Hello, World!"))
        //     .child(
        //         div()
        //             .h_flex()
        //             .flex_wrap()
        //             .justify_center()
        //             .items_center()
        //             .w_full()
        //             .gap_4()
        //             .child(Button::new("Button Icon 1").ghost().icon(Icon::Github))
        //             .child(
        //                 Button::new("Button Label")
        //                     .label("Github")
        //                     .primary()
        //                     .on_click(|_, _, _| {
        //                         println!("Button Github clicked");
        //                     }),
        //             )
        //             .child(
        //                 Button::new("Button Icon Label 1")
        //                     .icon(Icon::Github)
        //                     .label("Github"),
        //             ),
        //     )
        //     .child(Button::new("Button Icon 2").ghost().icon(Icon::Github))
        //     .child(Button::new("Button Label").primary().label("Github"))
        //     .child(
        //         Button::new("Button Icon Label 2")
        //             .icon(Icon::Github)
        //             .label("Github"),
        //     )
        //     .child(
        //         Button::new("Button About")
        //             .icon(Icon::Info)
        //             .label("About")
        //             .on_click(|_, window, cx| {
        //                 println!("Button About clicked");
        //                 window.dispatch_action(Box::new(super::actions::About), cx);
        //             }),
        //     )
        //     .child(
        //         Button::new("Change Theme")
        //             .icon(match cx.theme().mode {
        //                 ThemeMode::Light => Icon::Sun,
        //                 ThemeMode::Dark => Icon::Moon,
        //             })
        //             .label(match cx.theme().mode {
        //                 ThemeMode::Light => "Change to Dark",
        //                 ThemeMode::Dark => "Change to Light",
        //             })
        //             .on_click(|_, window, cx| {
        //                 let mode = match cx.theme().mode {
        //                     ThemeMode::Light => ThemeMode::Dark,
        //                     ThemeMode::Dark => ThemeMode::Light,
        //                 };
        //                 Theme::change(mode, Some(window), cx);
        //             }),
        //     )
        //     .child(
        //         div()
        //             .h_flex()
        //             .flex_wrap()
        //             .justify_center()
        //             .items_center()
        //             .w_full()
        //             .gap_4()
        //             .child(
        //                 Popover::new("Popover")
        //                     .trigger(Button::new("Button Popover").label("Popover"))
        //                     .child("Hello, this is a Popover.")
        //                     .child("You can put any content here."),
        //             ),
        //     )
        //     .child(
        //         div()
        //             .size_full()
        //             .child(Divider::horizontal().label("label")),
        //     ),
    }
}

#[derive(Default)]
struct ResizeState {
    width: Option<Pixels>,
    bounds: Bounds<Pixels>,
}

#[derive(Clone, Copy)]
struct ResizeDrag {
    visible: bool,
    position: Point<Pixels>,
}

impl ResizeDrag {
    fn new() -> Self {
        Self {
            visible: false,
            position: Point::default(),
        }
    }

    fn position(mut self, position: Point<Pixels>) -> Self {
        self.position = position;
        self
    }

    fn visible(mut self) -> Self {
        self.visible = true;
        self
    }
}

impl Render for ResizeDrag {
    fn render(&mut self, _: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let size = size(px(120.), px(50.));
        div()
            .pl(self.position.x - size.width.half())
            .pt(self.position.y - size.height.half())
            .child(
                div()
                    .flex()
                    .justify_center()
                    .items_center()
                    .w(size.width)
                    .h(size.height)
                    .bg(cx.theme().primary_hover.opacity(0.5))
                    .text_color(gpui::white())
                    .text_xs()
                    .shadow_md(),
            )
    }
}
