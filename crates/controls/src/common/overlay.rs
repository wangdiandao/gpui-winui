//! Shared overlay chrome and the flyout host.
//!
//! Every flyout-like surface in WinUI is a `Popup` that holds a presenter:
//! `FlyoutPresenter` (`controls/dev/CommonStyles/FlyoutPresenter_themeresources.xaml`)
//! or `MenuFlyoutPresenter` (`controls/dev/CommonStyles/MenuFlyout_themeresources.xaml`),
//! raised to `Translation.Z` by `ApplyElevationEffect` so that it casts a
//! `ThemeShadow`. [`PresenterChrome`] reads a presenter's style, and
//! [`OverlaySurface`] draws it with its shadow.
//!
//! [`FlyoutHost`] is the behavior of `FlyoutBase`
//! (`dxaml/xcp/dxaml/lib/FlyoutBase_partial.cpp`, microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`): placement around a target with
//! `FlyoutMargin`, light dismiss that consumes the dismissing press, Escape,
//! focus capture and restoration, `ShowMode`, and the open/close theme
//! transitions. Controls such as `Flyout`, `MenuFlyout`, `DropDownButton`, and
//! `SplitButton` build on it.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    Anchor, AnyElement, App, Bounds, DispatchPhase, ElementId, Entity, FocusHandle,
    InteractiveElement, IntoElement, MouseMoveEvent, ParentElement, Pixels, Point, RenderOnce,
    Role, StatefulInteractiveElement, Styled, Subscription, Window, canvas, deferred, div, point,
    px, size,
};
use gpui_base::{
    Align, DeferredPopover, FocusTrapElement, GlobalState, POPUP_PRIORITY, Placement, Positioner,
    TestSupportExt as _, motion::Easing,
};
use gpui_winui_core::{paint::Chrome, shadow::paint_theme_shadow};
use gpui_winui_theme::{CornerRadius, StyleKey, Theme, ThemeVariant, Thickness, keys, styles};

use crate::common::style::StyleExt;

/// `FlyoutBase::FlyoutMargin`: the gap between a flyout and its placement target.
pub const FLYOUT_MARGIN: f32 = 4.0;
/// `FlyoutBase::g_entranceThemeOffset`: how far a `PopupThemeTransition` slides in from.
const ENTRANCE_THEME_OFFSET: f32 = 50.0;
/// The PVL `showPopup` animation that `PopupThemeTransition` plays: a 367 ms
/// translation on cubic-bezier(0.1, 0.9, 0.2, 1).
const SHOW_POPUP_DURATION: Duration = Duration::from_millis(367);
const SHOW_POPUP_SPLINE: (f32, f32, f32, f32) = (0.1, 0.9, 0.2, 1.0);
/// `MenuPopupThemeTransition::s_OpenDuration`, on cubic-bezier(0, 0, 0, 1).
const MENU_OPEN_DURATION: Duration = Duration::from_millis(250);
const MENU_OPEN_SPLINE: (f32, f32, f32, f32) = (0.0, 0.0, 0.0, 1.0);
/// `MenuPopupThemeTransition::s_OpacityChangeDuration`; the PVL popup fades over the same time.
const OPACITY_CHANGE_DURATION: Duration = Duration::from_millis(83);

/// The square of the 80 px that the pointer may move away from a flyout shown with
/// `FlyoutShowMode::TransientWithDismissOnPointerMoveAway`.
const MOVE_AWAY_DISTANCE_SQUARED: f32 = 6400.0;

/// The squared distance from `point` to `bounds`; 0 inside them.
fn distance_squared(point: Point<Pixels>, bounds: Bounds<Pixels>) -> f32 {
    let outside = |value: Pixels, low: Pixels, high: Pixels| {
        f32::from(low - value).max(f32::from(value - high)).max(0.0)
    };
    let x = outside(point.x, bounds.left(), bounds.right());
    let y = outside(point.y, bounds.top(), bounds.bottom());
    x * x + y * y
}

/// `FlyoutPlacementMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FlyoutPlacementMode {
    /// Above the target, centered (the `FlyoutBase` default).
    #[default]
    Top,
    /// Below the target, centered.
    Bottom,
    /// Left of the target, centered.
    Left,
    /// Right of the target, centered.
    Right,
    /// Centered in the window, as large as the presenter's maximum size allows.
    Full,
    /// Above the target, left edges aligned.
    TopEdgeAlignedLeft,
    /// Above the target, right edges aligned.
    TopEdgeAlignedRight,
    /// Below the target, left edges aligned.
    BottomEdgeAlignedLeft,
    /// Below the target, right edges aligned.
    BottomEdgeAlignedRight,
    /// Left of the target, top edges aligned.
    LeftEdgeAlignedTop,
    /// Left of the target, bottom edges aligned.
    LeftEdgeAlignedBottom,
    /// Right of the target, top edges aligned.
    RightEdgeAlignedTop,
    /// Right of the target, bottom edges aligned.
    RightEdgeAlignedBottom,
    /// Whichever side has room, preferring the top.
    Auto,
}

impl FlyoutPlacementMode {
    /// The side (`MajorPlacementMode`) and alignment along it; `None` for `Full`.
    pub fn side(self) -> Option<(Placement, Align)> {
        use FlyoutPlacementMode::*;
        Some(match self {
            Top | Auto => (Placement::Top, Align::Center),
            Bottom => (Placement::Bottom, Align::Center),
            Left => (Placement::Left, Align::Center),
            Right => (Placement::Right, Align::Center),
            Full => return None,
            TopEdgeAlignedLeft => (Placement::Top, Align::Start),
            TopEdgeAlignedRight => (Placement::Top, Align::End),
            BottomEdgeAlignedLeft => (Placement::Bottom, Align::Start),
            BottomEdgeAlignedRight => (Placement::Bottom, Align::End),
            LeftEdgeAlignedTop => (Placement::Left, Align::Start),
            LeftEdgeAlignedBottom => (Placement::Left, Align::End),
            RightEdgeAlignedTop => (Placement::Right, Align::Start),
            RightEdgeAlignedBottom => (Placement::Right, Align::End),
        })
    }
}

/// `FlyoutShowMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FlyoutShowMode {
    /// `Standard` for flyouts opened by the app.
    #[default]
    Auto,
    /// Takes focus and light-dismisses.
    Standard,
    /// Does not take focus.
    Transient,
    /// Does not take focus, and closes when the pointer moves over 80 px away from it.
    TransientWithDismissOnPointerMoveAway,
}

impl FlyoutShowMode {
    fn takes_focus(self) -> bool {
        matches!(self, Self::Auto | Self::Standard)
    }
}

/// A presenter's chrome and size limits, read from its style.
#[derive(Clone, Debug, PartialEq)]
pub struct PresenterChrome {
    /// Background (an acrylic brush, drawn with its fallback color), border, and corner radius.
    pub chrome: Chrome,
    /// Content padding (`Padding`, which the template applies as the content margin).
    pub padding: Thickness,
    /// `MinWidth`.
    pub min_width: Option<f32>,
    /// `MaxWidth`.
    pub max_width: Option<f32>,
    /// `MinHeight`.
    pub min_height: Option<f32>,
    /// `MaxHeight`.
    pub max_height: Option<f32>,
}

impl PresenterChrome {
    /// Reads `target_type`'s default style with an optional explicit style.
    pub fn from_style(theme: &Theme, target_type: &str, explicit: Option<StyleKey>) -> Self {
        let style = theme.control_style(target_type, explicit);
        let number = |property: &str| style.number(property).map(|value| value as f32);
        Self {
            chrome: Chrome {
                background: style
                    .brush("Background")
                    .unwrap_or(gpui_winui_theme::Brush::Solid(Default::default())),
                background_sizing: gpui_winui_core::paint::BackgroundSizing::InnerBorderEdge,
                border_brush: style
                    .brush("BorderBrush")
                    .unwrap_or(gpui_winui_theme::Brush::Solid(Default::default())),
                border_thickness: style.thickness("BorderThickness").unwrap_or_default(),
                corner_radius: style.corner_radius("CornerRadius").unwrap_or_default(),
            },
            padding: style.thickness("Padding").unwrap_or_default(),
            min_width: number("MinWidth"),
            max_width: number("MaxWidth"),
            min_height: number("MinHeight"),
            max_height: number("MaxHeight"),
        }
    }

    /// `FlyoutPresenter` (`DefaultFlyoutPresenterStyle`), or an explicit
    /// `FlyoutPresenterStyle` on top of it.
    pub fn flyout(theme: &Theme, explicit: Option<StyleKey>) -> Self {
        Self::from_style(theme, "FlyoutPresenter", explicit)
    }

    /// `MenuFlyoutPresenter` (`DefaultMenuFlyoutPresenterStyle`).
    pub fn menu_flyout(theme: &Theme) -> Self {
        let mut presenter = Self::from_style(
            theme,
            "MenuFlyoutPresenter",
            Some(styles::DEFAULT_MENU_FLYOUT_PRESENTER_STYLE),
        );
        if theme.variant() != ThemeVariant::HighContrast {
            // `MenuFlyoutSystemBackdrop` (`AcrylicBackgroundFillColorDefaultBackdrop`) draws
            // behind the transparent `MenuFlyoutPresenterBackground`.
            presenter.chrome.background =
                theme.brush(keys::ACRYLIC_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH);
        }
        presenter
    }
}

/// A presenter `Border` raised to `translation_z`: its `ThemeShadow`, its chrome,
/// its size limits, and its content inside the border and padding. Content
/// taller than `MaxHeight` scrolls, as in the template's `ScrollViewer`.
#[derive(IntoElement)]
pub struct OverlaySurface {
    id: ElementId,
    chrome: PresenterChrome,
    translation_z: f32,
    variant: ThemeVariant,
    width: Option<Pixels>,
    height: Option<Pixels>,
    children: Vec<AnyElement>,
}

impl OverlaySurface {
    /// A surface with `chrome` at `translation_z` (see `gpui_winui_core::shadow`).
    pub fn new(
        id: impl Into<ElementId>,
        chrome: PresenterChrome,
        translation_z: f32,
        theme: &Theme,
    ) -> Self {
        Self {
            id: id.into(),
            chrome,
            translation_z,
            variant: theme.variant(),
            width: None,
            height: None,
            children: Vec::new(),
        }
    }

    /// Fixes the outer width.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    /// Fixes the outer height.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = Some(height);
        self
    }
}

impl ParentElement for OverlaySurface {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for OverlaySurface {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let PresenterChrome {
            chrome,
            padding,
            min_width,
            max_width,
            min_height,
            max_height,
        } = self.chrome;
        let border = chrome.border_thickness;
        let radius = chrome.corner_radius;
        let (translation_z, variant) = (self.translation_z, self.variant);
        let mut surface = div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_col()
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, _| {
                        paint_theme_shadow(bounds, radius, translation_z, variant, window);
                        chrome.paint(bounds, window);
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .pl(px(border.left))
            .pt(px(border.top))
            .pr(px(border.right))
            .pb(px(border.bottom));
        if let Some(value) = min_width {
            surface = surface.min_w(px(value));
        }
        if let Some(value) = max_width {
            surface = surface.max_w(px(value));
        }
        if let Some(value) = min_height {
            surface = surface.min_h(px(value));
        }
        if let Some(value) = max_height {
            surface = surface.max_h(px(value));
        }
        if let Some(width) = self.width {
            surface = surface.w(width);
        }
        if let Some(height) = self.height {
            surface = surface.h(height);
        }
        surface.child(
            div()
                .id((self.id, "scroll"))
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .overflow_y_scroll()
                .pl(px(padding.left))
                .pt(px(padding.top))
                .pr(px(padding.right))
                .pb(px(padding.bottom))
                .children(self.children),
        )
    }
}

/// The transition an overlay plays when it opens and closes.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum OverlayMotion {
    /// No transition (a bare `Popup`).
    #[default]
    None,
    /// `PopupThemeTransition`, as `Flyout` uses: a slide from the target side
    /// and a fade.
    Popup,
    /// `MenuPopupThemeTransition`: a clipped slide of `closed_ratio` of the
    /// menu's height and a fade (0.5 for a menu, 0.67 for a submenu).
    Menu {
        /// `ClosedRatio`.
        closed_ratio: f32,
    },
    /// An opacity storyboard defined by a template, such as `ComboBox`'s
    /// `OverlayOpeningAnimation`/`OverlayClosingAnimation`: 0 to 1 over `open`
    /// and 1 to 0 over `close`, both on the key spline `spline`.
    Fade {
        /// Opening duration.
        open: Duration,
        /// Closing duration.
        close: Duration,
        /// Key spline control points (x1, y1, x2, y2).
        spline: (f32, f32, f32, f32),
    },
}

impl OverlayMotion {
    fn close_duration(self) -> Duration {
        match self {
            Self::Fade { close, .. } => close,
            _ => OPACITY_CHANGE_DURATION,
        }
    }
}

type OpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
/// A key handler on the popup that returns whether it handled the key.
pub type KeyHandler = Rc<dyn Fn(&gpui::KeyDownEvent, &mut Window, &mut App) -> bool>;

/// The bounds of a flyout's presenter in the last frame.
type SurfaceBounds = Rc<Cell<Option<Bounds<Pixels>>>>;

/// The retained state of one flyout.
struct FlyoutState {
    open: bool,
    position: Option<Point<Pixels>>,
    opened_by_keyboard: bool,
    opened_at: Instant,
    closing_at: Option<Instant>,
    previous_focus: Option<FocusHandle>,
    focus: FocusHandle,
    take_focus: bool,
    light_dismiss: bool,
    /// Whether focus has yet to move into the content after opening.
    focus_content: bool,
    target: Rc<Cell<Option<Bounds<Pixels>>>>,
    surface: Rc<Cell<Option<Bounds<Pixels>>>>,
    resolved: Rc<Cell<Option<Placement>>>,
    owned: Rc<RefCell<Vec<Bounds<Pixels>>>>,
    nested: Rc<RefCell<Vec<SurfaceBounds>>>,
    on_open_change: Option<OpenChange>,
    _deferred: Option<DeferredPopover>,
    /// Closes the flyout with Escape while focus is elsewhere (`Transient`).
    _escape: Option<Subscription>,
}

impl FlyoutState {
    fn new(cx: &mut App) -> Self {
        Self {
            open: false,
            position: None,
            opened_by_keyboard: false,
            opened_at: Instant::now(),
            closing_at: None,
            previous_focus: None,
            focus: cx.focus_handle().tab_stop(false),
            take_focus: true,
            light_dismiss: true,
            focus_content: false,
            target: Rc::default(),
            surface: Rc::default(),
            resolved: Rc::default(),
            owned: Rc::default(),
            nested: Rc::default(),
            on_open_change: None,
            _deferred: None,
            _escape: None,
        }
    }
}

/// A handle to a flyout's state: `ShowAt`, `Hide`, `IsOpen`.
#[derive(Clone)]
pub struct FlyoutHandle(Entity<FlyoutState>);

impl FlyoutHandle {
    /// The retained flyout state for the element `id`.
    pub fn keyed(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        Self(window.use_keyed_state(id, cx, |_, cx| FlyoutState::new(cx)))
    }

    /// Whether the flyout is open.
    pub fn is_open(&self, cx: &App) -> bool {
        self.0.read(cx).open
    }

    /// When the flyout started to close, if it did with a transition.
    pub(crate) fn closing_at(&self, cx: &App) -> Option<Instant> {
        self.0.read(cx).closing_at
    }

    /// Whether the flyout was opened from the keyboard.
    pub fn opened_by_keyboard(&self, cx: &App) -> bool {
        self.0.read(cx).opened_by_keyboard
    }

    /// The focus handle of the presenter.
    pub fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.0.read(cx).focus.clone()
    }

    /// The placement target's bounds in the last frame.
    pub fn target_bounds(&self, cx: &App) -> Option<Bounds<Pixels>> {
        self.0.read(cx).target.get()
    }

    /// The side the flyout was placed on in the last frame.
    pub fn resolved_placement(&self, cx: &App) -> Option<Placement> {
        self.0.read(cx).resolved.get()
    }

    /// `ShowAt(target)`.
    pub fn show(&self, window: &mut Window, cx: &mut App) {
        self.show_impl(None, true, window, cx);
    }

    /// `ShowAt(target, { Position })`: opens with the presenter's top-left
    /// corner at `position`, in window coordinates, as a context menu does.
    pub fn show_at(&self, position: Point<Pixels>, window: &mut Window, cx: &mut App) {
        self.show_impl(Some(position), true, window, cx);
    }

    /// `Hide()`.
    pub fn hide(&self, window: &mut Window, cx: &mut App) {
        self.hide_impl(true, window, cx);
    }

    /// The shared list behind [`FlyoutHandle::own_bounds`], for registering bounds
    /// during prepaint.
    pub fn owned_bounds(&self, cx: &App) -> Rc<RefCell<Vec<Bounds<Pixels>>>> {
        self.0.read(cx).owned.clone()
    }

    /// Registers bounds that belong to this flyout outside its presenter, such
    /// as an open submenu, so that a press there does not light-dismiss it.
    /// Registrations last one frame.
    pub fn own_bounds(&self, bounds: Bounds<Pixels>, cx: &App) {
        self.0.read(cx).owned.borrow_mut().push(bounds);
    }

    /// [`FlyoutHandle::own_bounds`] for the presenter of `flyout` while it is open:
    /// a flyout opened from inside this one.
    pub(crate) fn own_flyout(&self, flyout: &FlyoutHandle, cx: &App) {
        if flyout.is_open(cx) {
            let surface = flyout.0.read(cx).surface.clone();
            self.0.read(cx).nested.borrow_mut().push(surface);
        }
    }

    /// Hides a light-dismiss flyout with an Escape that nothing else handled, wherever
    /// focus is. The popup handles the key itself while it has focus.
    fn observe_escape(&self, window: &Window, cx: &mut App) -> Subscription {
        let state = self.0.downgrade();
        let owner = window.window_handle();
        cx.observe_keystrokes(move |event, window, cx| {
            if event.action.is_none()
                && event.keystroke.key == "escape"
                && !event.keystroke.modifiers.modified()
                && window.window_handle() == owner
                && let Some(state) = state.upgrade()
                && state.read(cx).light_dismiss
            {
                FlyoutHandle(state).hide(window, cx);
            }
        })
    }

    fn show_impl(
        &self,
        position: Option<Point<Pixels>>,
        announce: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let keyboard = window.last_input_was_keyboard();
        let previous = window.focused(cx);
        let reduce_motion = cx.reduce_motion();
        let escape = self.observe_escape(window, cx);
        let opened = self.0.update(cx, |state, cx| {
            state.position = position;
            cx.notify();
            if state.open {
                return None;
            }
            state.open = true;
            state.opened_by_keyboard = keyboard;
            state.opened_at = if reduce_motion {
                Instant::now() - Duration::from_secs(1)
            } else {
                Instant::now()
            };
            state.closing_at = None;
            state.previous_focus = previous;
            state.focus_content = state.take_focus;
            state._deferred = Some(GlobalState::register_deferred_popover(cx));
            state._escape = Some(escape);
            Some((
                state.take_focus.then(|| state.focus.clone()),
                announce.then(|| state.on_open_change.clone()).flatten(),
            ))
        });
        if let Some((focus, callback)) = opened {
            if let Some(focus) = focus {
                focus.focus(window, cx);
            }
            if let Some(callback) = callback {
                callback(true, window, cx);
            }
        }
        window.refresh();
    }

    fn hide_impl(&self, announce: bool, window: &mut Window, cx: &mut App) {
        let reduce_motion = cx.reduce_motion();
        let focus_inside = self.0.read(cx).focus.contains_focused(window, cx);
        let result = self.0.update(cx, |state, cx| {
            if !state.open {
                return None;
            }
            state.open = false;
            state.closing_at = (!reduce_motion).then(Instant::now);
            state._deferred = None;
            state._escape = None;
            cx.notify();
            Some((
                state.previous_focus.take(),
                announce.then(|| state.on_open_change.clone()).flatten(),
            ))
        });
        let Some((previous, callback)) = result else {
            return;
        };
        if focus_inside {
            match previous {
                Some(previous) => previous.focus(window, cx),
                None => window.blur(cx),
            }
        }
        if let Some(callback) = callback {
            callback(false, window, cx);
        }
        window.refresh();
    }
}

type ContentBuilder = Box<dyn FnOnce(&FlyoutHandle, &mut Window, &mut App) -> AnyElement>;
type TargetBuilder = Box<dyn FnOnce(&FlyoutHandle, &mut Window, &mut App) -> AnyElement>;

/// The presenter a [`FlyoutHost`] draws around its content.
#[derive(Clone, Debug, PartialEq)]
pub enum HostPresenter {
    /// The content draws its own presenter.
    None,
    /// An [`OverlaySurface`] with this chrome.
    Surface(Box<PresenterChrome>),
}

/// `FlyoutBase` attached to a placement target.
#[derive(IntoElement)]
pub struct FlyoutHost {
    id: ElementId,
    target: Option<TargetBuilder>,
    content: Option<ContentBuilder>,
    presenter: HostPresenter,
    placement: FlyoutPlacementMode,
    show_mode: FlyoutShowMode,
    motion: OverlayMotion,
    translation_z: f32,
    light_dismiss: bool,
    open: Option<bool>,
    offset: Option<Point<Pixels>>,
    on_open_change: Option<OpenChange>,
    role: Role,
    accessibility_label: Option<gpui::SharedString>,
    priority: usize,
    on_key_down: Option<KeyHandler>,
    handle: Option<FlyoutHandle>,
    placement_margin: f32,
    focus_content: bool,
}

impl FlyoutHost {
    /// A flyout keyed by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            target: None,
            content: None,
            presenter: HostPresenter::None,
            placement: FlyoutPlacementMode::Top,
            show_mode: FlyoutShowMode::Auto,
            motion: OverlayMotion::Popup,
            translation_z: gpui_winui_core::shadow::elevation_depth(0),
            light_dismiss: true,
            open: None,
            offset: None,
            on_open_change: None,
            role: Role::Dialog,
            accessibility_label: None,
            priority: POPUP_PRIORITY,
            on_key_down: None,
            handle: None,
            placement_margin: FLYOUT_MARGIN,
            focus_content: false,
        }
    }

    /// Focuses the first tab stop of the content when the flyout opens, as a
    /// `FlyoutPresenter` does, rather than the popup itself.
    pub fn focus_content(mut self) -> Self {
        self.focus_content = true;
        self
    }

    /// The gap between the target and a popup placed beside it
    /// ([`FLYOUT_MARGIN`] by default), for popups such as a `CommandBar`'s
    /// overflow menu that sit flush against their owner.
    pub fn placement_margin(mut self, margin: f32) -> Self {
        self.placement_margin = margin;
        self
    }

    /// The placement target, built with the flyout's handle so that it can open it.
    pub fn target<E: IntoElement>(
        mut self,
        target: impl FnOnce(&FlyoutHandle, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.target = Some(Box::new(move |handle, window, cx| {
            target(handle, window, cx).into_any_element()
        }));
        self
    }

    /// The popup content, built only while the flyout is shown.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(&FlyoutHandle, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |handle, window, cx| {
            content(handle, window, cx).into_any_element()
        }));
        self
    }

    /// Draws the content inside a presenter.
    pub fn presenter(mut self, presenter: HostPresenter) -> Self {
        self.presenter = presenter;
        self
    }

    /// `Placement`.
    pub fn placement(mut self, placement: FlyoutPlacementMode) -> Self {
        self.placement = placement;
        self
    }

    /// `ShowMode`.
    pub fn show_mode(mut self, show_mode: FlyoutShowMode) -> Self {
        self.show_mode = show_mode;
        self
    }

    /// The open/close transition.
    pub fn motion(mut self, motion: OverlayMotion) -> Self {
        self.motion = motion;
        self
    }

    /// The presenter's `Translation.Z`, which sets its shadow.
    pub fn translation_z(mut self, translation_z: f32) -> Self {
        self.translation_z = translation_z;
        self
    }

    /// `IsLightDismissEnabled` (on by default).
    pub fn light_dismiss(mut self, enabled: bool) -> Self {
        self.light_dismiss = enabled;
        self
    }

    /// Controls the open state. Without it the flyout opens through its handle.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Places the popup at `offset` from the target's top-left corner instead of
    /// beside it (`Popup.HorizontalOffset`/`VerticalOffset`).
    pub fn offset(mut self, offset: Point<Pixels>) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Called with the new state when the flyout opens (`Opened`) or closes
    /// (`Closed`) through its handle, light dismiss, or Escape.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// The accessibility role of the popup content (a dialog by default).
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    /// The accessible name of the popup.
    pub fn accessibility_label(mut self, label: impl Into<gpui::SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Uses `handle` (from [`FlyoutHandle::keyed`]) instead of the host's own
    /// keyed state, for controls that need the handle before rendering the host.
    pub fn handle(mut self, handle: FlyoutHandle) -> Self {
        self.handle = Some(handle);
        self
    }

    /// Handles keys pressed while focus is in the popup, before Escape closes it.
    pub fn on_key_down(
        mut self,
        handler: impl Fn(&gpui::KeyDownEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_key_down = Some(Rc::new(handler));
        self
    }

    /// The deferred draw priority (`POPUP_PRIORITY` by default; nested popups go higher).
    pub fn priority(mut self, priority: usize) -> Self {
        self.priority = priority;
        self
    }
}

fn ease(spline: (f32, f32, f32, f32), t: f32) -> f32 {
    Easing::cubic_bezier(spline.0, spline.1, spline.2, spline.3)
        .map_or(t, |easing| easing.sample(t))
}

/// `MenuPopupThemeTransition` as a menu of height `length` opens: its opacity, how
/// far it still is from its place, and whether the transition is still playing.
pub(crate) fn menu_opening(
    opened_at: Instant,
    length: f32,
    closed_ratio: f32,
    now: Instant,
) -> (f32, f32, bool) {
    let progress =
        |duration| crate::common::motion::progress(opened_at, Duration::ZERO, duration, now);
    let t = progress(MENU_OPEN_DURATION);
    let remaining = length * closed_ratio * (1.0 - ease(MENU_OPEN_SPLINE, t));
    (progress(OPACITY_CHANGE_DURATION), remaining, t < 1.0)
}

/// The opacity of a menu that started to close at `start`, until it is gone.
pub(crate) fn menu_closing(start: Instant, now: Instant) -> Option<f32> {
    let t = crate::common::motion::progress(start, Duration::ZERO, OPACITY_CHANGE_DURATION, now);
    (t < 1.0).then_some(1.0 - t)
}

impl RenderOnce for FlyoutHost {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = match self.handle.take() {
            Some(handle) => handle,
            None => FlyoutHandle::keyed(self.id.clone(), window, cx),
        };
        let take_focus = self.show_mode.takes_focus();
        let light_dismiss = self.light_dismiss;
        handle.0.update(cx, |state, _| {
            state.on_open_change = self.on_open_change.clone();
            state.take_focus = take_focus;
            state.light_dismiss = light_dismiss;
            state.owned.borrow_mut().clear();
            state.nested.borrow_mut().clear();
        });
        if let Some(open) = self.open
            && open != handle.is_open(cx)
        {
            let sync = handle.clone();
            window.defer(cx, move |window, cx| {
                if open {
                    sync.show_impl(None, false, window, cx);
                } else {
                    sync.hide_impl(false, window, cx);
                }
            });
        }

        let target_cell = handle.0.read(cx).target.clone();
        let target = self
            .target
            .map(|target| target(&handle, window, cx))
            .unwrap_or_else(|| div().into_any_element());
        let measure = {
            let target_cell = target_cell.clone();
            let open = handle.is_open(cx);
            canvas(
                move |bounds, window, cx| {
                    if target_cell.get() != Some(bounds) {
                        target_cell.set(Some(bounds));
                        if open {
                            // GPUI ignores a refresh requested while it draws.
                            window.defer(cx, |window, _| window.refresh());
                        }
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0()
            .size_full()
        };
        let mut root = div()
            .id(self.id.clone())
            .relative()
            .flex_none()
            .flex()
            .child(target)
            .child(measure);

        let now = Instant::now();
        let state = handle.0.read(cx);
        let (open, closing_at, opened_at, position) = (
            state.open,
            state.closing_at,
            state.opened_at,
            state.position,
        );
        let close_duration = self.motion.close_duration();
        let closing =
            closing_at.filter(|start| now.saturating_duration_since(*start) < close_duration);
        if !open && closing.is_none() {
            return root;
        }
        let Some(content) = self.content else {
            return root;
        };
        let Some(target_bounds) = target_cell.get() else {
            window.request_animation_frame();
            return root;
        };

        let theme = gpui_winui_core::theme(cx).clone();
        let mut opacity = 1.0;
        let mut translate = point(px(0.0), px(0.0));
        let mut clip = false;
        let mut animating = false;
        if let Some(start) = closing {
            let t = crate::common::motion::progress(start, Duration::ZERO, close_duration, now);
            opacity = match self.motion {
                OverlayMotion::Fade { spline, .. } => 1.0 - ease(spline, t),
                _ => 1.0 - t,
            };
            animating = true;
        } else {
            let fade = crate::common::motion::progress(
                opened_at,
                Duration::ZERO,
                OPACITY_CHANGE_DURATION,
                now,
            );
            match self.motion {
                OverlayMotion::None => {}
                OverlayMotion::Fade {
                    open: duration,
                    spline,
                    ..
                } => {
                    let t =
                        crate::common::motion::progress(opened_at, Duration::ZERO, duration, now);
                    opacity = ease(spline, t);
                    animating = t < 1.0;
                }
                OverlayMotion::Popup => {
                    opacity = fade;
                    let t = crate::common::motion::progress(
                        opened_at,
                        Duration::ZERO,
                        SHOW_POPUP_DURATION,
                        now,
                    );
                    let remaining = ENTRANCE_THEME_OFFSET * (1.0 - ease(SHOW_POPUP_SPLINE, t));
                    let side = handle
                        .resolved_placement(cx)
                        .or_else(|| self.placement.side().map(|(side, _)| side));
                    translate = match (position, side) {
                        (Some(_), _) | (None, None) => translate,
                        (None, Some(Placement::Top)) => point(px(0.0), px(remaining)),
                        (None, Some(Placement::Bottom)) => point(px(0.0), px(-remaining)),
                        (None, Some(Placement::Left)) => point(px(remaining), px(0.0)),
                        (None, Some(Placement::Right)) => point(px(-remaining), px(0.0)),
                    };
                    animating = t < 1.0;
                }
                OverlayMotion::Menu { closed_ratio } => {
                    let length = handle
                        .0
                        .read(cx)
                        .surface
                        .get()
                        .map_or(0.0, |bounds| f32::from(bounds.size.height));
                    let remaining;
                    (opacity, remaining, animating) =
                        menu_opening(opened_at, length, closed_ratio, now);
                    // Opening above the target slides up from below; otherwise down from above.
                    let up = handle.resolved_placement(cx) == Some(Placement::Top);
                    translate = point(px(0.0), px(if up { remaining } else { -remaining }));
                    clip = animating;
                }
            }
            animating |= fade < 1.0
                && matches!(
                    self.motion,
                    OverlayMotion::Popup | OverlayMotion::Menu { .. }
                );
        }
        if animating {
            window.request_animation_frame();
        }

        let interactive = closing.is_none();
        if self.focus_content && interactive && handle.0.read(cx).focus_content {
            handle.0.update(cx, |state, _| state.focus_content = false);
            let focus = handle.focus_handle(cx);
            // Once this frame, which has the content's tab stops, is drawn.
            window.defer(cx, move |window, cx| {
                if focus.is_focused(window) {
                    window.focus_next(cx);
                    if !focus.contains_focused(window, cx) {
                        focus.focus(window, cx);
                    }
                }
            });
        }
        let body = content(&handle, window, cx);
        let body = match &self.presenter {
            HostPresenter::None => body,
            HostPresenter::Surface(chrome) => {
                let mut surface = OverlaySurface::new(
                    (self.id.clone(), "presenter"),
                    (**chrome).clone(),
                    self.translation_z,
                    &theme,
                );
                if self.placement == FlyoutPlacementMode::Full && position.is_none() {
                    let viewport = window.viewport_size();
                    let width = chrome
                        .max_width
                        .map_or(viewport.width, |max| viewport.width.min(px(max)));
                    let height = chrome
                        .max_height
                        .map_or(viewport.height, |max| viewport.height.min(px(max)));
                    surface = surface.width(width).height(height);
                }
                surface.child(body).into_any_element()
            }
        };

        let state = handle.0.read(cx);
        let focus = state.focus.clone();
        let owned = state.owned.clone();
        let nested = state.nested.clone();
        let surface_cell = state.surface.clone();
        let resolved_cell = state.resolved.clone();
        let dismiss = handle.clone();
        let escape = handle.clone();
        let light_dismiss = self.light_dismiss;
        let key_handler = self.on_key_down.clone();
        let mut panel = div()
            .id((self.id.clone(), "popup"))
            .test_support()
            .role(self.role)
            .relative()
            .flex()
            .flex_col()
            .opacity(opacity)
            .top(translate.y)
            .left(translate.x)
            .track_focus(&focus)
            .on_key_down(move |event, window, cx| {
                if let Some(handler) = &key_handler
                    && handler(event, window, cx)
                {
                    cx.stop_propagation();
                    return;
                }
                // `CPopupRoot::OnKeyDown`: Escape closes light-dismiss popups only.
                if light_dismiss
                    && event.keystroke.key == "escape"
                    && !event.keystroke.modifiers.modified()
                {
                    escape.hide(window, cx);
                    cx.stop_propagation();
                }
            })
            .child(body);
        if let Some(label) = self.accessibility_label.clone() {
            panel = panel.aria_label(label);
        }
        if interactive && self.show_mode == FlyoutShowMode::TransientWithDismissOnPointerMoveAway {
            let hide = handle.clone();
            let (surface, owned) = (surface_cell.clone(), owned.clone());
            panel = panel.child(
                canvas(
                    |_, _, _| {},
                    move |_, _, window, _| {
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                            let away = |bounds: &Bounds<Pixels>| {
                                distance_squared(event.position, *bounds)
                                    > MOVE_AWAY_DISTANCE_SQUARED
                            };
                            if phase == DispatchPhase::Capture
                                && surface.get().is_some_and(|bounds| away(&bounds))
                                && owned.borrow().iter().all(away)
                            {
                                hide.hide(window, cx);
                            }
                        });
                    },
                )
                .absolute()
                .size_0(),
            );
        }
        if interactive && light_dismiss {
            panel = panel.on_mouse_down_out(move |event, window, cx| {
                if owned
                    .borrow()
                    .iter()
                    .copied()
                    .chain(nested.borrow().iter().filter_map(|surface| surface.get()))
                    .any(|bounds| bounds.contains(&event.position))
                {
                    return;
                }
                dismiss.hide(window, cx);
                // The light-dismiss layer consumes the press, as in XAML.
                cx.stop_propagation();
            });
        }
        let panel = panel.focus_trap((self.id.clone(), "trap"), &focus);
        let panel = if clip {
            div().overflow_hidden().child(panel).into_any_element()
        } else {
            panel.into_any_element()
        };

        let on_position = move |resolved: gpui_base::ResolvedPosition| {
            surface_cell.set(Some(resolved.bounds));
            if resolved.placement.is_some() {
                resolved_cell.set(resolved.placement);
            }
        };
        let positioner = if let Some(position) = position {
            Positioner::corner(Anchor::TopLeft, position)
        } else if let Some(offset) = self.offset {
            Positioner::corner(Anchor::TopLeft, target_bounds.origin + offset)
        } else if let Some((side, align)) = self.placement.side() {
            Positioner::side(target_bounds)
                .placement(side)
                .align(align)
                .offset(px(self.placement_margin))
        } else {
            // `Full`: the presenter is centered in the window.
            let viewport = window.viewport_size();
            let bounds = handle
                .0
                .read(cx)
                .surface
                .get()
                .map_or(size(px(0.0), px(0.0)), |b| b.size);
            Positioner::corner(
                Anchor::TopLeft,
                point(
                    (viewport.width - bounds.width) / 2.0,
                    (viewport.height - bounds.height) / 2.0,
                ),
            )
        };
        let positioner = positioner.margin(px(0.0)).on_position(on_position);
        let positioner = if interactive {
            positioner.occlude()
        } else {
            positioner
        };
        root = root.child(deferred(positioner.child(panel)).with_priority(self.priority));
        root
    }
}

/// Corner radius of a presenter with its border inset, for content that clips to it.
pub fn inner_radius(chrome: &PresenterChrome) -> CornerRadius {
    let (_, radius) = gpui_winui_core::paint::inset(
        Bounds::default(),
        chrome.chrome.border_thickness,
        chrome.chrome.corner_radius,
    );
    radius
}

#[cfg(test)]
mod tests {
    use gpui_winui_theme::Brush;

    use super::*;

    #[test]
    fn flyout_presenter_reads_its_style() {
        let theme = Theme::new(ThemeVariant::Light);
        let chrome = PresenterChrome::flyout(&theme, None);
        assert_eq!(
            chrome.padding,
            theme.thickness(keys::FLYOUT_CONTENT_PADDING)
        );
        assert_eq!(
            chrome.chrome.corner_radius,
            theme.corner_radius(keys::OVERLAY_CORNER_RADIUS)
        );
        assert!(matches!(chrome.chrome.background, Brush::Acrylic(_)));
        assert_eq!(
            chrome.max_width,
            Some(theme.double(keys::FLYOUT_THEME_MAX_WIDTH) as f32)
        );
    }

    #[test]
    fn menu_presenter_reads_its_style() {
        let theme = Theme::new(ThemeVariant::Dark);
        let chrome = PresenterChrome::menu_flyout(&theme);
        assert_eq!(
            chrome.padding,
            theme.thickness(keys::MENU_FLYOUT_PRESENTER_THEME_PADDING)
        );
        assert_eq!(
            chrome.min_height,
            Some(theme.double(keys::MENU_FLYOUT_THEME_MIN_HEIGHT) as f32)
        );
        let Brush::Acrylic(background) = &chrome.chrome.background else {
            panic!("the menu has no backdrop: {:?}", chrome.chrome.background);
        };
        assert_eq!(
            background.fallback.a, 0xFF,
            "the page shows through the menu"
        );
    }

    #[test]
    fn edge_alignments_map_to_sides() {
        assert_eq!(
            FlyoutPlacementMode::BottomEdgeAlignedLeft.side(),
            Some((Placement::Bottom, Align::Start))
        );
        assert_eq!(
            FlyoutPlacementMode::RightEdgeAlignedBottom.side(),
            Some((Placement::Right, Align::End))
        );
        assert_eq!(FlyoutPlacementMode::Full.side(), None);
    }
}
