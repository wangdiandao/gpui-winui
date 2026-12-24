//! `Popup`.
//!
//! Port of `Popup` (`dxaml/xcp/core/core/elements/Popup.cpp`, microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`): a chromeless layer that shows its
//! `Child` at `HorizontalOffset`/`VerticalOffset` from the popup's own position
//! in layout, optionally light-dismissed. The app draws the child's chrome.

use gpui::{AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, Window, point, px};

use crate::common::overlay::{FlyoutHost, FlyoutShowMode, OverlayMotion};

type ClosedHandler = Box<dyn Fn(&mut Window, &mut App)>;

/// A WinUI `Popup`: content above the rest of the window, without a presenter's chrome.
#[derive(IntoElement)]
pub struct Popup {
    id: ElementId,
    open: bool,
    light_dismiss: bool,
    horizontal_offset: f32,
    vertical_offset: f32,
    children: Vec<AnyElement>,
    on_closed: Option<ClosedHandler>,
}

impl Popup {
    /// A closed popup keyed by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            light_dismiss: false,
            horizontal_offset: 0.0,
            vertical_offset: 0.0,
            children: Vec::new(),
            on_closed: None,
        }
    }

    /// `IsOpen`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// `IsLightDismissEnabled`.
    pub fn light_dismiss(mut self, enabled: bool) -> Self {
        self.light_dismiss = enabled;
        self
    }

    /// `HorizontalOffset`.
    pub fn horizontal_offset(mut self, offset: f32) -> Self {
        self.horizontal_offset = offset;
        self
    }

    /// `VerticalOffset`.
    pub fn vertical_offset(mut self, offset: f32) -> Self {
        self.vertical_offset = offset;
        self
    }

    /// `Closed`: raised when light dismiss closes the popup.
    pub fn on_closed(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_closed = Some(Box::new(handler));
        self
    }
}

impl ParentElement for Popup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Popup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let children = self.children;
        let mut host = FlyoutHost::new(self.id)
            .motion(OverlayMotion::None)
            .show_mode(FlyoutShowMode::Transient)
            .light_dismiss(self.light_dismiss)
            .role(gpui::Role::Group)
            .offset(point(px(self.horizontal_offset), px(self.vertical_offset)))
            .open(self.open)
            .content(move |_, _, _| gpui::div().children(children));
        if let Some(on_closed) = self.on_closed {
            host = host.on_open_change(move |open, window, cx| {
                if !open {
                    on_closed(window, cx);
                }
            });
        }
        host
    }
}
