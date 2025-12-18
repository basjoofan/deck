use super::{Icon, Runtime, actions};
use gpui::{
    App, AppContext, AsyncApp, Bounds, Context, Entity, IntoElement, ParentElement, Render,
    SharedString, Styled, TitlebarOptions, Window, WindowBounds, WindowKind, WindowOptions,
    actions, div, point, prelude::FluentBuilder, px,
};
use gpui_component::{
    ActiveTheme, IndexPath, Root, Sizable, StyledExt, Theme, ThemeMode, TitleBar,
    button::{Button, ButtonVariants},
    divider::Divider,
    input::{Input, InputState},
    menu::AppMenuBar,
    resizable::{h_resizable, resizable_panel},
    select::{Select, SelectState},
};
use lib::Record;

pub struct Workspace {
    menu_bar: Entity<AppMenuBar>,
    center: Entity<Center>,
    right: Entity<Right>,
}

impl Workspace {
    pub fn root(window: &mut Window, cx: &mut App) -> Entity<Root> {
        let view = Self::new(window, cx);
        cx.new(|cx| Root::new(view, window, cx))
    }

    pub fn new(window: &mut Window, cx: &mut App) -> Entity<Self> {
        let menu_bar = AppMenuBar::new(window, cx);
        let right = Right::new(window, cx);
        let center = Center::new(right.clone(), window, cx);

        cx.new(|_| Self {
            menu_bar,
            center,
            right,
        })
    }

    pub fn init(cx: &mut App) -> WindowOptions {
        gpui_component::init(cx);
        actions::init(cx);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        Runtime::init(cx);
        Theme::change(ThemeMode::Light, None, cx);
        Self::options(cx)
    }

    fn options(cx: &mut App) -> WindowOptions {
        let window_bounds = cx.primary_display().map(|display| {
            let mut size = display.bounds().size;
            size.width *= 0.8;
            size.height *= 0.8;
            let bounds = Bounds::centered(None, size, cx);
            WindowBounds::Windowed(bounds)
        });
        WindowOptions {
            window_bounds,
            titlebar: Some(TitlebarOptions {
                title: Some(SharedString::from(env!("CARGO_BIN_NAME"))),
                appears_transparent: true,
                traffic_light_position: Some(point(px(9.0), px(9.0))),
            }),
            kind: WindowKind::Normal,
            ..Default::default()
        }
    }
}

impl Render for Workspace {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .v_flex()
            .child(
                TitleBar::new()
                    .child(div().flex().items_center().child(self.menu_bar.clone()))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .px_2()
                            .gap_2()
                            .child(
                                Button::new("github")
                                    .small()
                                    .ghost()
                                    .icon(Icon::Github)
                                    .on_click(|_, _, cx| {
                                        cx.open_url("https://github.com/basjoofan/deck")
                                    }),
                            )
                            .child(
                                Button::new("notifications")
                                    .small()
                                    .ghost()
                                    .icon(Icon::Info),
                            ),
                    ),
            )
            .child(
                div().size_full().child(
                    h_resizable("resizable")
                        .child(
                            resizable_panel()
                                .size(px(300.))
                                .child(div().size_full().child("Left Panel")),
                        )
                        .child(
                            div()
                                .size_full()
                                .h_flex()
                                .child(div().w_1_2().h_full().child(self.center.clone()))
                                .child(div().w_1_2().h_full().child(self.right.clone()))
                                .into_any_element(),
                        ),
                ),
            )
    }
}

struct Center {
    url: Entity<InputState>,
    method: Entity<SelectState<Vec<SharedString>>>,
    right: Entity<Right>,
}

impl Center {
    fn new(right: Entity<Right>, window: &mut Window, cx: &mut App) -> Entity<Self> {
        let url = cx.new(|cx| InputState::new(window, cx).placeholder("https://example.com"));
        let method = cx.new(|cx| {
            SelectState::new(
                vec![
                    "GET".into(),
                    "POST".into(),
                    "PUT".into(),
                    "PATCH".into(),
                    "DELETE".into(),
                    "HEAD".into(),
                    "OPTIONS".into(),
                ],
                Some(IndexPath::default()),
                window,
                cx,
            )
        });
        cx.new(|_| Self { url, method, right })
    }
}

actions!(method, [Copy, Paste, Cut, SearchAll, ToggleCheck]);

impl Render for Center {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let right = self.right.clone();
        let url = self.url.clone();
        let method = self.method.clone();
        div()
            .size_full()
            .p_2()
            .v_flex()
            .child(
                div()
                    .h_flex()
                    .border_1()
                    .border_color(cx.theme().input)
                    .rounded_lg()
                    .text_color(cx.theme().secondary_foreground)
                    .w_full()
                    .gap_1()
                    .child(
                        div().w(px(105.)).child(
                            Select::new(&self.method)
                                .appearance(false)
                                .border_0()
                                .py_2()
                                .pl_3(),
                        ),
                    )
                    .child(Divider::vertical())
                    .child(
                        div()
                            .flex_1()
                            .child(Input::new(&self.url).appearance(false).pr_3().py_2()),
                    )
                    .child(
                        div()
                            .p_2()
                            .child(Button::new("send").ghost().icon(Icon::Send).on_click(
                                move |_, _, cx| {
                                    println!("Send clicked");
                                    let right = right.clone();
                                    let url = url.clone().read(cx).value();
                                    let method = method
                                        .clone()
                                        .read(cx)
                                        .selected_value()
                                        .cloned()
                                        .unwrap_or("GET".into());
                                    cx.spawn(async move |cx| {
                                        send(cx, right, url, method).await;
                                    })
                                    .detach();
                                },
                            )),
                    ),
            )
            .child("Center Panel")
    }
}

struct Right {
    record: Option<Record>,
}

impl Right {
    fn new(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self { record: None })
    }
}

impl Render for Right {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p_2().child(
            div()
                .size_full()
                .p_2()
                .border(px(1.5))
                .border_color(cx.theme().border)
                .rounded_lg()
                .map(|this| match &self.record {
                    None => this.child("Click Send to get a response"),
                    Some(record) => this.child(format!("{record}")),
                }),
        )
    }
}

async fn send(cx: &mut AsyncApp, right: Entity<Right>, url: SharedString, method: SharedString) {
    let task = Runtime::spawn(cx, async { eval(url, method).await });
    match task {
        Ok(task) => match task.await {
            Ok(Ok(record)) => {
                let _ = right.update(cx, |right, cx| {
                    right.record = record;
                    cx.notify();
                });
            }
            Ok(Err(message)) => {
                println!("eval error: {}", message);
            }
            Err(message) => println!("join error: {}", message),
        },
        Err(message) => println!("join error: {}", message),
    }
}

async fn eval(url: SharedString, method: SharedString) -> Result<Option<Record>, String> {
    let text = format!(
        r#"
rq request`
    {method} {url}
`[status == 200];
request->;
"#
    );
    let source = lib::Parser::new(&text).parse().unwrap();
    let mut context = lib::Context::new();
    let exprs = &source.exprs;
    let value = source.eval_block(&exprs, &mut context).await;
    match value {
        Ok(value) => {
            println!("value: {value}");
            Ok(context.records().pop())
        }
        Err(message) => Err(message),
    }
}
