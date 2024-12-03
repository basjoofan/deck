use super::{ActiveTheme, Clickable, Icon, Selectable, StyledExt};
use gpui::{
    App, ClickEvent, Div, ElementId, Hsla, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, svg,
};

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    base: Div,
    icon: Option<Icon>,
    label: Option<SharedString>,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    variant: Variant,
    selected: bool,
}

impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            base: div(),
            icon: None,
            label: None,
            on_click: None,
            variant: Variant::default(),
            selected: false,
        }
    }

    pub fn icon(mut self, icon: impl Into<Option<Icon>>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn primary(self) -> Self {
        self.variant(Variant::Primary)
    }

    pub fn ghost(self) -> Self {
        self.variant(Variant::Ghost)
    }
}

impl Clickable for Button {
    fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl Selectable for Button {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.base
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .id(self.id)
            .when(self.label.is_none(), |this| this.size_8())
            .when(self.label.is_some(), |this| this.h_8().px_4())
            .rounded_lg()
            .bg(self.variant.background(cx))
            .when(!self.selected, |this| {
                this.hover(|this| this.bg(self.variant.hover(cx)))
                    .active(|this| this.bg(self.variant.active(cx)))
            })
            .when(self.selected, |this| this.bg(self.variant.active(cx)))
            .child(
                div()
                    .h_flex()
                    .gap_2()
                    .when_some(self.icon, |this, icon| {
                        this.child(
                            svg()
                                .size_4()
                                .path(icon.path())
                                .text_color(self.variant.foreground(cx)),
                        )
                    })
                    .when_some(self.label, |this, label| {
                        this.child(div().child(label).text_color(self.variant.foreground(cx)))
                    }),
            )
            .when_some(self.on_click, |this, on_click| {
                this.on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .on_click(move |event, window, cx| {
                        cx.stop_propagation();
                        (on_click)(event, window, cx)
                    })
            })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Variant {
    Primary,
    #[default]
    Secondary,
    Ghost,
}

impl Variant {
    fn background(&self, cx: &mut App) -> Hsla {
        match self {
            Variant::Primary => cx.theme().primary_background,
            Variant::Secondary => cx.theme().secondary_background,
            Variant::Ghost => cx.theme().transparent,
        }
    }

    fn foreground(&self, cx: &mut App) -> Hsla {
        match self {
            Variant::Primary => cx.theme().primary_foreground,
            Variant::Secondary | Variant::Ghost => cx.theme().secondary_foreground,
        }
    }

    fn hover(&self, cx: &mut App) -> Hsla {
        match self {
            Variant::Primary => cx.theme().primary_hover,
            Variant::Secondary | Variant::Ghost => cx.theme().secondary_hover,
        }
    }

    fn active(&self, cx: &mut App) -> Hsla {
        match self {
            Variant::Primary => cx.theme().primary_active,
            Variant::Secondary | Variant::Ghost => cx.theme().secondary_active,
        }
    }
}
