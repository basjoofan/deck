use super::{
    ActiveTheme, Button, Clickable, Divider, Icon, MenuBar, Popover, StyledExt, Theme, ThemeMode,
};
use gpui::{
    AnyElement, App, AppContext, Bounds, Context, DefiniteLength, Div, DragMoveEvent, ElementId,
    Entity, Half, InteractiveElement, IntoElement, ParentElement, Pixels, Point, Render,
    RenderOnce, StatefulInteractiveElement, Styled, Window, canvas, div, prelude::FluentBuilder,
    px, relative, size,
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
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .v_flex()
            .size_full()
            .child(self.bar.clone())
            .child(ResizablePanel::new(
                "left",
                relative(0.2),
                div().size_full().bg(gpui::red()).child("left"),
                div()
                    .h_flex()
                    .size_full()
                    .child(
                        div()
                            .flex_none()
                            .w_1_2()
                            .h_full()
                            .child(play(cx))
                            .bg(gpui::yellow())
                            .child({
                                canvas(
                                    |bounds, _, _| {
                                        println!("center yellow bounds: {:?}", bounds);
                                    },
                                    |_, _, _, _| {},
                                )
                                .absolute()
                                .size_full()
                            }),
                    )
                    // .child(Divider::vertical())
                    .bg(gpui::green())
                    .child({
                        canvas(
                            |bounds, _, _| {
                                println!("all green bounds: {:?}", bounds);
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_full()
                    })
                    .child(div().size_full().child("right").bg(gpui::black()).child({
                        canvas(
                            |bounds, _, _| {
                                println!("right black bounds: {:?}", bounds);
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_full()
                    })),
            ))
    }
}

fn play(cx: &mut Context<Layout>) -> Div {
    div()
        .v_flex()
        .gap_2()
        .child(div().child("Hello, World!"))
        .child(
            div()
                .h_flex()
                .flex_wrap()
                .justify_center()
                .items_center()
                .w_full()
                .gap_4()
                .child(Button::new("Button Icon 1").ghost().icon(Icon::Github))
                .child(
                    Button::new("Button Label")
                        .label("Github")
                        .primary()
                        .on_click(|_, _, _| {
                            println!("Button Github clicked");
                        }),
                )
                .child(
                    Button::new("Button Icon Label 1")
                        .icon(Icon::Github)
                        .label("Github"),
                ),
        )
        .child(Button::new("Button Icon 2").ghost().icon(Icon::Github))
        .child(Button::new("Button Label").primary().label("Github"))
        .child(
            Button::new("Button Icon Label 2")
                .icon(Icon::Github)
                .label("Github"),
        )
        .child(
            Button::new("Button About")
                .icon(Icon::Info)
                .label("About")
                .on_click(|_, window, cx| {
                    println!("Button About clicked");
                    window.dispatch_action(Box::new(super::actions::About), cx);
                }),
        )
        .child(
            Button::new("Change Theme")
                .icon(match cx.theme().mode {
                    ThemeMode::Light => Icon::Sun,
                    ThemeMode::Dark => Icon::Moon,
                })
                .label(match cx.theme().mode {
                    ThemeMode::Light => "Change to Dark",
                    ThemeMode::Dark => "Change to Light",
                })
                .on_click(|_, window, cx| {
                    let mode = match cx.theme().mode {
                        ThemeMode::Light => ThemeMode::Dark,
                        ThemeMode::Dark => ThemeMode::Light,
                    };
                    Theme::change(mode, Some(window), cx);
                }),
        )
        .child(
            div()
                .h_flex()
                .flex_wrap()
                .justify_center()
                .items_center()
                .w_full()
                .gap_4()
                .child(
                    Popover::new("Popover")
                        .trigger(Button::new("Button Popover").label("Popover"))
                        .child("Hello, this is a Popover.")
                        .child("You can put any content here."),
                ),
        )
        .child(
            div()
                .size_full()
                .child(Divider::horizontal().label("label")),
        )
}

#[derive(IntoElement)]
struct ResizablePanel {
    id: ElementId,
    initial: DefiniteLength,
    left: AnyElement,
    right: AnyElement,
}

impl ResizablePanel {
    pub fn new(
        id: impl Into<ElementId>,
        initial: DefiniteLength,
        left: impl IntoElement,
        right: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            initial: initial,
            left: left.into_any_element(),
            right: right.into_any_element(),
        }
    }
}

impl RenderOnce for ResizablePanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| ResizableState::default());
        let width = state.read(cx).width;
        div().size_full().child(
            div()
                .h_flex()
                .size_full()
                .child({
                    canvas(
                        |bounds, _, _| {
                            println!("ResizablePanel bounds: {:?}", bounds);
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full()
                })
                .child(
                    div()
                        .flex_none()
                        .map(|this| match width {
                            Some(width) => this.flex_basis(width),
                            None => this.w(self.initial),
                        })
                        .h_full()
                        .child(self.left)
                        .child({
                            canvas(
                                {
                                    let state = state.clone();
                                    move |bounds, _, cx| {
                                        state.update(cx, |state, _| {
                                            state.bounds = bounds;
                                        })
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
                        .id(self.id)
                        .flex_none()
                        .flex_basis(px(4.))
                        .h_full()
                        .bg(cx.theme().background)
                        .cursor_col_resize()
                        .justify_center()
                        .child(div().h_full().w(px(1.5)).bg(cx.theme().border))
                        .on_drag(
                            ResizableDrag::new(),
                            |drag: &ResizableDrag, position, _, cx| {
                                cx.new(|_| drag.position(position))
                            },
                        )
                        .on_drag_move(move |drag: &DragMoveEvent<ResizableDrag>, _, cx| {
                            state.update(cx, |state, _| {
                                let width = drag.event.position.x - state.bounds.left();
                                state.width = Some(width);
                            });
                        }),
                )
                .child(div().size_full().child(self.right)),
        )
    }
}

#[derive(Default)]
struct ResizableState {
    width: Option<Pixels>,
    bounds: Bounds<Pixels>,
}

#[derive(Clone, Copy)]
struct ResizableDrag {
    visible: bool,
    position: Point<Pixels>,
}

impl ResizableDrag {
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
}

impl Render for ResizableDrag {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
                    .when(self.visible, |this| {
                        this.bg(cx.theme().primary_hover.opacity(0.5)).shadow_md()
                    }),
            )
    }
}
