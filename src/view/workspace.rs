use super::{Icon, Runtime, actions};
use gpui::{
    App, AppContext, AsyncApp, Bounds, Context, Entity, IntoElement, ParentElement, Render,
    SharedString, Styled, TitlebarOptions, Window, WindowBounds, WindowKind, WindowOptions,
    actions, div, point, prelude::FluentBuilder, px, rems,
};
use gpui_component::{
    ActiveTheme, IndexPath, Root, Sizable, StyledExt, Theme, ThemeMode, TitleBar, blue_500,
    button::{Button, ButtonVariants},
    divider::Divider,
    green_500,
    input::{Input, InputState},
    label::Label,
    menu::AppMenuBar,
    red_500,
    resizable::{h_resizable, resizable_panel},
    select::{Select, SelectState},
    spinner::Spinner,
    tab::{Tab, TabBar},
};
use lib::{Record, Serializer};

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
    index: (usize, usize),
    params: Entity<Vec<(Entity<InputState>, Entity<InputState>)>>,
    headers: Entity<Vec<(Entity<InputState>, Entity<InputState>)>>,
    body: Entity<InputState>,
    right: Entity<Right>,
}

impl Center {
    fn new(right: Entity<Right>, window: &mut Window, cx: &mut App) -> Entity<Self> {
        let url = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("https://example.com")
                .default_value("https://httpbin.org/get")
        });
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
        let headers = cx.new(|_| Vec::new());
        let params = cx.new(|_| Vec::new());
        let body = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .placeholder("Enter json here...")
                .searchable(true)
                .default_value(
                    r#"{
    "name": "Gauss",
    "age": 6,
    "address": {
        "street": "19 Hear Sea Street",
        "city": "DaLian"
    },
    "phones": [
        "+86 13098767890",
        "+86 15876567890"
    ]
}"#,
                )
        });
        cx.new(|_| Self {
            url,
            method,
            index: (0, 0),
            params,
            headers,
            body,
            right,
        })
    }
}

actions!(method, [Copy, Paste, Cut, SearchAll, ToggleCheck]);

impl Render for Center {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
                    .child(div().p_2().child(
                        Button::new("send").ghost().icon(Icon::Send).on_click({
                            let right = self.right.clone();
                            let mut url = self.url.read(cx).value().trim().to_string();
                            let method = self
                                .method
                                .read(cx)
                                .selected_value()
                                .cloned()
                                .unwrap_or("GET".into())
                                .to_string();
                            let mut serializer = Serializer::new();
                            for (name, value) in self.params.read(cx).iter() {
                                let name = name.read(cx).value();
                                let value = value.read(cx).value();
                                if !name.trim().is_empty() {
                                    serializer.append(name.trim(), &value);
                                }
                            }
                            let encoded = serializer.finish();
                            if let Ok(encoded) = String::from_utf8(encoded)
                                && !encoded.is_empty()
                            {
                                url.push('?');
                                url.push_str(&encoded);
                            }
                            let mut headers = self
                                .headers
                                .clone()
                                .read(cx)
                                .iter()
                                .map(|(name, value)| {
                                    (name.read(cx).value(), value.read(cx).value())
                                })
                                .filter(|(name, _)| !name.trim().is_empty())
                                .map(|(name, value)| {
                                    format!("    {}: {}\n", name.trim(), value.trim())
                                })
                                .collect::<String>();
                            let body = match self.index.1 {
                                3 => {
                                    headers.push_str("Content-Type: application/json\n");
                                    self.body.read(cx).value().to_string()
                                }
                                _ => String::new(),
                            };
                            move |_, _, cx| {
                                let right = right.clone();
                                let url = url.clone();
                                let method = method.clone();
                                let headers = headers.clone();
                                let body = body.clone();
                                cx.spawn(async move |cx| {
                                    send(cx, right, url, method, headers, body).await;
                                })
                                .detach();
                            }
                        }),
                    )),
            )
            .child(
                TabBar::new("request")
                    .w_full()
                    .underline()
                    .selected_index(self.index.0)
                    .on_click(cx.listener(|this, index: &usize, _, cx| {
                        this.index.0 = *index;
                        cx.notify();
                    }))
                    .child(Tab::new().label("Params"))
                    .child(Tab::new().label("Headers"))
                    .child(Tab::new().label("Body"))
                    .child(Tab::new().label("Asserts")),
            )
            .map(|this| match self.index.0 {
                0 => {
                    let last = self.params.read(cx).last();
                    if last.is_none_or(|(name, value)| {
                        !(name.read(cx).value().is_empty() && value.read(cx).value().is_empty())
                    }) {
                        let name =
                            cx.new(|cx| InputState::new(window, cx).placeholder("param name"));
                        let value =
                            cx.new(|cx| InputState::new(window, cx).placeholder("param value"));
                        self.params
                            .update(cx, |params, _| params.push((name, value)));
                    }
                    this.child(div().v_flex().pt_2().gap_2().children(
                        self.params.read(cx).iter().map(|(name, value)| {
                            div()
                                .h_flex()
                                .gap_2()
                                .child(Input::new(name).pr_3().py_2())
                                .child(Input::new(value).pr_3().py_2())
                        }),
                    ))
                }
                1 => {
                    let last = self.headers.read(cx).last();
                    if last.is_none_or(|(name, value)| {
                        !(name.read(cx).value().is_empty() && value.read(cx).value().is_empty())
                    }) {
                        let name =
                            cx.new(|cx| InputState::new(window, cx).placeholder("header name"));
                        let value =
                            cx.new(|cx| InputState::new(window, cx).placeholder("header value"));
                        self.headers
                            .update(cx, |headers, _| headers.push((name, value)));
                    }
                    this.child(div().v_flex().pt_2().gap_2().children(
                        self.headers.read(cx).iter().map(|(name, value)| {
                            div()
                                .h_flex()
                                .gap_2()
                                .child(Input::new(name).pr_3().py_2())
                                .child(Input::new(value).pr_3().py_2())
                        }),
                    ))
                }
                2 => this.child(
                    TabBar::new("body")
                        .w_full()
                        .outline()
                        .pt_2()
                        .selected_index(self.index.1)
                        .on_click(cx.listener(|this, index: &usize, _, cx| {
                            this.index.1 = *index;
                            cx.notify();
                        }))
                        .child(Tab::new().label("none"))
                        .child(Tab::new().label("form-data"))
                        .child(Tab::new().label("form-urlencoded"))
                        .child(Tab::new().label("json")),
                ),
                3 => this.child("Asserts Panel"),
                _ => this.child("unknown tab"),
            })
            .map(|this| match self.index.1 {
                0 => this.child("none"),
                1 => this.child("form-data"),
                2 => this.child("form-urlencoded"),
                3 => this.child(div().size_full().child(Input::new(&self.body).size_full())),
                _ => this.child("unknown body type"),
            })
    }
}

struct Right {
    record: Option<Record>,
    index: usize,
    sending: bool,
}

impl Right {
    fn new(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self {
            record: None,
            index: 0,
            sending: false,
        })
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
                .map(|this| match (&self.record, self.sending) {
                    (None, false) => this.child("Click Send to get a response"),
                    (_, true) => this.child(
                        div()
                            .h_flex()
                            .child(Spinner::new().icon(Icon::Load))
                            .child(" Connecting..."),
                    ),
                    (Some(record), false) => {
                        let response = &record.response;
                        this.child(
                            div()
                                .v_flex()
                                .child(
                                    div()
                                        .h_flex()
                                        .child(
                                            Label::new(format!(
                                                "{} {}",
                                                response.status, response.reason
                                            ))
                                            .map(
                                                |this| match response.status {
                                                    200..=299 => this.text_color(green_500()),
                                                    400..=599 => this.text_color(red_500()),
                                                    _ => this.text_color(blue_500()),
                                                },
                                            ),
                                        )
                                        .child(
                                            Label::new(format!(" • {:?}", record.time.total))
                                                .text_color(cx.theme().secondary_foreground),
                                        ),
                                )
                                .child(
                                    TabBar::new("record")
                                        .w_full()
                                        .underline()
                                        .selected_index(self.index)
                                        .on_click(cx.listener(|this, index: &usize, _, cx| {
                                            this.index = *index;
                                            cx.notify();
                                        }))
                                        .child(Tab::new().label("Body"))
                                        .child(Tab::new().label("Headers"))
                                        .child(Tab::new().label("Asserts")),
                                )
                                .map(|this| match self.index {
                                    0 => this.child(
                                        div().size_full().child(
                                            Label::new(response.body.to_string())
                                                .line_height(rems(1.8)),
                                        ),
                                    ),
                                    1 => this.children(response.headers.iter().map(|header| {
                                        div().h_flex().child(
                                            Label::new(format!(
                                                "{}: {}",
                                                &header.name, &header.value
                                            ))
                                            .text_color(cx.theme().secondary_foreground),
                                        )
                                    })),
                                    2 => this.children(record.asserts.iter().map(|assert| {
                                        div()
                                            .h_flex()
                                            .child(
                                                Label::new(format!("{}  =>  ", assert.expr))
                                                    .text_color(cx.theme().secondary_foreground),
                                            )
                                            .child(Label::new(assert.left.to_string()).map(
                                                |this| match assert.result {
                                                    true => this.text_color(green_500()),
                                                    false => this.text_color(red_500()),
                                                },
                                            ))
                                            .child(
                                                Label::new(format!(
                                                    " {} {}",
                                                    assert.compare, assert.right
                                                ))
                                                .text_color(cx.theme().secondary_foreground),
                                            )
                                    })),
                                    _ => this.child("unknown tab"),
                                }),
                        )
                    }
                }),
        )
    }
}

async fn send(
    cx: &mut AsyncApp,
    right: Entity<Right>,
    url: String,
    method: String,
    headers: String,
    body: String,
) {
    let _ = right.update(cx, |right, cx| {
        right.sending = true;
        cx.notify();
    });
    let task = Runtime::spawn(cx, async { eval(url, method, headers, body).await });
    match task {
        Ok(task) => match task.await {
            Ok(Ok(record)) => {
                let _ = right.update(cx, |right, cx| {
                    right.record = record;
                    right.sending = false;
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

async fn eval(
    url: String,
    method: String,
    headers: String,
    body: String,
) -> Result<Option<Record>, String> {
    let text = format!(
        r#"
rq request`
    {method} {url}
{headers}
{body}
`[status == 200];
request->;
"#
    );
    println!("{}", text);
    let source = lib::Parser::new(&text).parse().unwrap();
    let mut context = lib::Context::new();
    let exprs = &source.exprs;
    let value = source.eval_block(exprs, &mut context).await;
    match value {
        Ok(_) => Ok(context.records().pop()),
        Err(message) => Err(message),
    }
}
