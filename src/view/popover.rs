use super::{ActiveTheme, Selectable, StyledExt};
use gpui::{
    AnyElement, App, Corner, ElementId, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, Styled, Window, anchored, deferred, div, prelude::FluentBuilder, px,
};

#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    children: Vec<AnyElement>,
    trigger: Option<Box<dyn FnOnce(bool, &Window, &App) -> AnyElement + 'static>>,
    mouse_button: MouseButton,
    anchor: Corner,
}

impl Popover {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
            trigger: None,
            mouse_button: MouseButton::Left,
            anchor: Corner::TopLeft,
        }
    }

    pub fn trigger<T>(mut self, trigger: T) -> Self
    where
        T: Selectable + IntoElement + 'static,
    {
        self.trigger = Some(Box::new(|is_open, _, _| {
            let selected = trigger.is_selected();
            trigger.selected(selected || is_open).into_any_element()
        }));
        self
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let parent_view_id = window.current_view();
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| false);
        let open = *state.read(cx);
        div()
            .id(self.id)
            .when_some(self.trigger, |this, trigger| {
                this.child(trigger(open, window, cx))
            })
            .on_mouse_down(self.mouse_button, {
                let state = state.clone();
                move |_, _, cx| {
                    state.update(cx, |open, _| {
                        *open = !*open;
                    });
                    cx.notify(parent_view_id);
                }
            })
            .when(open, |this| {
                this.child(
                    deferred(
                        anchored()
                            .snap_to_window_with_margin(px(8.))
                            .anchor(self.anchor)
                            .child(
                                div()
                                    .v_flex()
                                    .occlude()
                                    .tab_group()
                                    .bg(cx.theme().background)
                                    .text_color(cx.theme().foreground)
                                    .border_1()
                                    .border_color(cx.theme().border)
                                    .shadow_lg()
                                    .rounded(cx.theme().radius)
                                    .p_3()
                                    .children(self.children)
                                    .map(|this| match self.anchor {
                                        Corner::TopLeft | Corner::TopRight => this.top_1(),
                                        Corner::BottomLeft | Corner::BottomRight => this.bottom_1(),
                                    })
                                    .on_mouse_down_out({
                                        let state = state.clone();
                                        move |_, _, cx| {
                                            cx.stop_propagation();
                                            state.update(cx, |open, _| {
                                                (*open).then(|| *open = !*open);
                                            });
                                            cx.notify(parent_view_id);
                                        }
                                    }),
                            ),
                    )
                    .with_priority(1),
                )
            })
    }
}

impl ParentElement for Popover {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}
