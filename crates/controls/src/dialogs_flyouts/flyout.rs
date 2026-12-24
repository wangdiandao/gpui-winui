//! `Flyout`.
//!
//! Port of `Flyout` (`FlyoutBase` + `FlyoutPresenter`): the presenter is
//! `DefaultFlyoutPresenterStyle` in
//! `controls/dev/CommonStyles/FlyoutPresenter_themeresources.xaml`, and the
//! behavior is `dxaml/xcp/dxaml/lib/FlyoutBase_partial.cpp`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`); both live in
//! [`crate::common::overlay`].

use gpui::{App, ElementId, IntoElement, RenderOnce, Window};
use gpui_winui_theme::StyleKey;

use crate::common::overlay::{
    FlyoutHandle, FlyoutHost, FlyoutPlacementMode, FlyoutShowMode, HostPresenter, OverlayMotion,
    PresenterChrome,
};

/// A WinUI `Flyout` attached to a placement target.
///
/// The target is built with the flyout's [`FlyoutHandle`]; a `Button` whose
/// `Click` calls [`FlyoutHandle::show`] is the equivalent of `Button.Flyout`.
///
/// # Examples
///
/// ```
/// use gpui_winui_controls::{basic_input::Button, dialogs_flyouts::Flyout};
///
/// fn details() -> Flyout {
///     Flyout::new("details")
///         .target(|flyout, _window, _cx| {
///             let flyout = flyout.clone();
///             Button::new("show")
///                 .content("Details")
///                 .on_click(move |_, window, cx| flyout.show(window, cx))
///         })
///         .content(|_flyout, _window, _cx| "More about this item")
/// }
/// ```
#[derive(IntoElement)]
pub struct Flyout {
    host: FlyoutHost,
    presenter_style: Option<StyleKey>,
}

impl Flyout {
    /// A flyout keyed by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            host: FlyoutHost::new(id)
                .motion(OverlayMotion::Popup)
                .focus_content(),
            presenter_style: None,
        }
    }

    /// The placement target.
    pub fn target<E: IntoElement>(
        mut self,
        target: impl FnOnce(&FlyoutHandle, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.host = self.host.target(target);
        self
    }

    /// The flyout's `Content`, built while it is shown.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(&FlyoutHandle, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.host = self.host.content(content);
        self
    }

    /// `Placement`.
    pub fn placement(mut self, placement: FlyoutPlacementMode) -> Self {
        self.host = self.host.placement(placement);
        self
    }

    /// `ShowMode`.
    pub fn show_mode(mut self, show_mode: FlyoutShowMode) -> Self {
        self.host = self.host.show_mode(show_mode);
        self
    }

    /// `FlyoutPresenterStyle`.
    pub fn presenter_style(mut self, style: StyleKey) -> Self {
        self.presenter_style = Some(style);
        self
    }

    /// Controls the open state.
    pub fn open(mut self, open: bool) -> Self {
        self.host = self.host.open(open);
        self
    }

    /// `Opened`/`Closed`.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.host = self.host.on_open_change(handler);
        self
    }
}

impl RenderOnce for Flyout {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = gpui_winui_core::theme(cx);
        let chrome = PresenterChrome::flyout(theme, self.presenter_style);
        self.host
            .presenter(HostPresenter::Surface(Box::new(chrome)))
    }
}
