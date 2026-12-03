use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, App, Div, ElementId, Hsla, InteractiveElement, IntoElement,
    RenderOnce, Role, ScrollHandle, SharedString, Stateful, StatefulInteractiveElement, Styled,
    Window, div,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_theme::Direction;

use crate::{current_winui_strings, current_winui_theme, scrim_color};

type ScrimClick = Rc<dyn Fn(&mut Window, &mut App)>;

/// Modal Smoke backdrop filling its positioned parent behind `ContentDialog` or overlay panes.
#[derive(IntoElement)]
pub struct Scrim {
    id: ElementId,
    color: Option<Hsla>,
    opacity: Option<f32>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_click: Option<ScrimClick>,
}

impl Scrim {
    /// Creates a modal scrim tinted with `SmokeFillDefault` from the active [`crate::WinUiTheme`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            color: None,
            opacity: None,
            accessibility_label: None,
            accessibility_id: None,
            on_click: None,
        }
    }

    /// Overrides the scrim base color.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Overrides the scrim opacity in `0.0..=1.0`.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = Some(opacity);
        self
    }

    /// Sets the UIA accessible label for a clickable scrim (defaults to `WinUiStrings::dismiss`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this scrim.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Handles pointer and accessibility click dismissal while occluding background pointer input.
    pub fn on_click(mut self, on_click: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(on_click));
        self
    }
}

impl RenderOnce for Scrim {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let fill = self.color.map_or_else(
            || scrim_color(&current_winui_theme(window, cx), self.opacity),
            |c| match self.opacity {
                Some(op) if op.is_finite() => c.opacity(op.clamp(0.0, 1.0)),
                Some(_) => c.opacity(0.0),
                None => c,
            },
        );
        let backdrop = div()
            .id(self.id)
            .test_support()
            .absolute()
            .inset_0()
            .bg(fill);
        match self.on_click {
            Some(on_click) => {
                let on_a11y_click = on_click.clone();
                let label = self.accessibility_label.unwrap_or_else(|| {
                    SharedString::from(
                        current_winui_strings(window, cx)
                            .dismiss
                            .as_ref()
                            .to_owned(),
                    )
                });
                let mut backdrop = backdrop
                    .occlude()
                    .role(Role::Button)
                    .aria_label(label)
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        on_a11y_click(window, cx);
                    })
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        on_click(window, cx);
                    });
                if let Some(a11y_id) = self.accessibility_id {
                    backdrop = backdrop.accessibility_id(a11y_id);
                }
                backdrop
            }
            None => backdrop,
        }
    }
}

/// Mirrors the horizontal component of a GPUI overlay [`Anchor`] when `direction == Direction::Rtl`.
pub fn logical_anchor(anchor: Anchor, direction: Direction) -> Anchor {
    if direction == Direction::Ltr {
        return anchor;
    }
    match anchor {
        Anchor::TopLeft => Anchor::TopRight,
        Anchor::TopRight => Anchor::TopLeft,
        Anchor::BottomLeft => Anchor::BottomRight,
        Anchor::BottomRight => Anchor::BottomLeft,
        Anchor::LeftCenter => Anchor::RightCenter,
        Anchor::RightCenter => Anchor::LeftCenter,
        Anchor::TopCenter | Anchor::BottomCenter => anchor,
    }
}

/// Creates a vertical scroll container that prevents wheel events from leaking to behind layers.
pub fn isolated_scroll(id: impl Into<ElementId>, handle: &ScrollHandle) -> Stateful<Div> {
    div()
        .id(id)
        .min_h_0()
        .overflow_y_scroll()
        .occlude()
        .track_scroll(handle)
}
