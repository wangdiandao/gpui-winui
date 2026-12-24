//! `TeachingTip`.
//!
//! Port of `DefaultTeachingTipStyle` and `AlternateCloseButtonStyle` in
//! `controls/dev/TeachingTip/TeachingTip.xaml` and
//! `TeachingTip_themeresources.xaml` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`), with the placement logic of
//! `TeachingTip.cpp` (`DetermineEffectivePlacementTargeted`,
//! `GetPlacementFallbackOrder`, `PositionTargetedPopup`,
//! `PositionUntargetedPopup`, `UpdateButtonsState`).
//!
//! The tip is the `TailOcclusionGrid`: the `ContentRootGrid` inset by the tail's
//! short side on every edge, with the `TailPolygon` in the band facing the
//! target. The expand animation scales the tip from the tail; GPUI cannot scale
//! an element tree, so the tip fades in over the same duration and curve.

use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, Bounds, ElementId, InteractiveElement, IntoElement, ParentElement,
    PathBuilder, Pixels, Point, RenderOnce, Role, SharedString, Size, Styled, Window, canvas, div,
    point, px,
};
use gpui_base::motion::Easing;
use gpui_winui_core::{
    paint::{BackgroundSizing, Chrome, hsla},
    shadow::{elevation_depth, paint_theme_shadow},
    text::TextSpec,
    theme,
};
use gpui_winui_icons::{Glyph, glyphs};
use gpui_winui_theme::{Brush, Theme, Thickness, keys, styles};

use crate::{
    basic_input::Button,
    common::{
        motion::progress,
        overlay::{FlyoutHandle, FlyoutHost, FlyoutShowMode, OverlayMotion},
        pointer::{keyboard_focused, pointer_state, retained_focus, track_pointer},
        presenter::Presenter,
        style::StyleExt,
    },
};

/// `TeachingTipTailShortSideLength` (`<GridLength>8</GridLength>`; grid lengths are not imported).
const TAIL_SHORT_SIDE: f32 = 8.0;
/// `TeachingTipTailMargin` (`<GridLength>10</GridLength>`).
const TAIL_MARGIN: f32 = 10.0;
/// The `TailPolygon` points (`0,0 10,10 20,0`): 20 long and 10 deep, of which
/// `s_tailOcclusionAmount` (2) overlaps the content.
const TAIL_LONG_SIDE: f32 = 20.0;
const TAIL_DEPTH: f32 = 10.0;
/// `MinimumTipEdgeToTailCenter`: the first two grid columns and half the tail.
const TIP_EDGE_TO_TAIL_CENTER: f32 = TAIL_SHORT_SIDE + TAIL_MARGIN + TAIL_LONG_SIDE / 2.0;
/// `s_untargetedTipWindowEdgeMargin`.
const UNTARGETED_WINDOW_EDGE_MARGIN: f32 = 24.0;
/// `m_expandAnimationDuration` with `s_expandAnimationEasingCurveControlPoint1/2`.
const EXPAND_DURATION: Duration = Duration::from_millis(300);
const EXPAND_SPLINE: (f32, f32, f32, f32) = (0.1, 0.9, 0.2, 1.0);
/// The `IconPresenter` holds a `SymbolIcon`, whose default `FontSize` is 20.
const ICON_SIZE: f32 = 20.0;
/// `TitleTextBlock` `FontWeight="SemiBold"`.
const TITLE_WEIGHT: f32 = 600.0;
/// `AlternateCloseButtonStyle` `Content="&#xE711;"`.
const CLOSE_GLYPH: Glyph = glyphs::CANCEL;

/// `TeachingTipPlacementMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TeachingTipPlacementMode {
    /// The first placement that fits, preferring the top.
    #[default]
    Auto,
    /// Above the target, tail centered.
    Top,
    /// Below the target, tail centered.
    Bottom,
    /// Left of the target, tail centered.
    Left,
    /// Right of the target, tail centered.
    Right,
    /// Above, extending to the right of the target.
    TopRight,
    /// Above, extending to the left.
    TopLeft,
    /// Below, extending to the right.
    BottomRight,
    /// Below, extending to the left.
    BottomLeft,
    /// Left, extending upward.
    LeftTop,
    /// Left, extending downward.
    LeftBottom,
    /// Right, extending upward.
    RightTop,
    /// Right, extending downward.
    RightBottom,
    /// Pointing at the target's center from above.
    Center,
}

/// `TeachingTipHeroContentPlacementMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TeachingTipHeroContentPlacementMode {
    /// Opposite the tail.
    #[default]
    Auto,
    /// Above the content.
    Top,
    /// Below the content.
    Bottom,
}

/// `TeachingTipCloseReason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeachingTipCloseReason {
    /// The close button (or the alternate close button) was clicked.
    CloseButton,
    /// A press outside or Escape dismissed a light-dismiss tip.
    LightDismiss,
}

use TeachingTipPlacementMode as Mode;

impl TeachingTipPlacementMode {
    fn is_top(self) -> bool {
        matches!(
            self,
            Mode::Top | Mode::TopLeft | Mode::TopRight | Mode::Center
        )
    }
    fn is_bottom(self) -> bool {
        matches!(self, Mode::Bottom | Mode::BottomLeft | Mode::BottomRight)
    }
    fn is_left(self) -> bool {
        matches!(self, Mode::Left | Mode::LeftTop | Mode::LeftBottom)
    }
    fn is_right(self) -> bool {
        matches!(self, Mode::Right | Mode::RightTop | Mode::RightBottom)
    }
}

/// `GetPlacementFallbackOrder`.
fn fallback_order(preferred: Mode) -> [Mode; 13] {
    let mut list = [
        Mode::Top,
        Mode::Bottom,
        Mode::Left,
        Mode::Right,
        Mode::TopLeft,
        Mode::TopRight,
        Mode::BottomLeft,
        Mode::BottomRight,
        Mode::LeftTop,
        Mode::LeftBottom,
        Mode::RightTop,
        Mode::RightBottom,
        Mode::Center,
    ];
    if preferred.is_bottom() {
        list.swap(0, 1);
        list.swap(4, 6);
        list.swap(5, 7);
    } else if preferred.is_left() || preferred.is_right() {
        list.swap(0, 2);
        list.swap(1, 3);
        list.swap(4, 8);
        list.swap(5, 9);
        list.swap(6, 10);
        list.swap(7, 11);
        if preferred.is_right() {
            list.swap(0, 1);
            list.swap(4, 6);
            list.swap(5, 7);
        }
    }
    if let Some(pivot) = list.iter().position(|mode| *mode == preferred) {
        list[..=pivot].rotate_right(1);
    }
    list
}

/// `DetermineEffectivePlacementTargeted`, for a tip of `tip` size.
fn effective_placement(
    preferred: Mode,
    tip: Size<Pixels>,
    target: Bounds<Pixels>,
    viewport: Size<Pixels>,
) -> Mode {
    let (w, h) = (f32::from(tip.width), f32::from(tip.height));
    let top = f32::from(target.top());
    let left = f32::from(target.left());
    let bottom = f32::from(viewport.height - target.bottom());
    let right = f32::from(viewport.width - target.right());
    let (half_w, half_h) = (
        f32::from(target.size.width) / 2.0,
        f32::from(target.size.height) / 2.0,
    );
    let centered_x = w / 2.0 <= left + half_w && w / 2.0 <= right + half_w;
    let centered_y = h / 2.0 <= top + half_h && h / 2.0 <= bottom + half_h;
    let fits = |mode: Mode| match mode {
        Mode::Top => h <= top && centered_x,
        Mode::Bottom => h <= bottom && centered_x,
        Mode::Left => w <= left && centered_y,
        Mode::Right => w <= right && centered_y,
        Mode::TopRight => h <= top && w - TIP_EDGE_TO_TAIL_CENTER <= right + half_w,
        Mode::TopLeft => h <= top && w - TIP_EDGE_TO_TAIL_CENTER <= left + half_w,
        Mode::BottomRight => h <= bottom && w - TIP_EDGE_TO_TAIL_CENTER <= right + half_w,
        Mode::BottomLeft => h <= bottom && w - TIP_EDGE_TO_TAIL_CENTER <= left + half_w,
        Mode::LeftTop => w <= left && h - TIP_EDGE_TO_TAIL_CENTER <= top + half_h,
        Mode::LeftBottom => w <= left && h - TIP_EDGE_TO_TAIL_CENTER <= bottom + half_h,
        Mode::RightTop => w <= right && h - TIP_EDGE_TO_TAIL_CENTER <= top + half_h,
        Mode::RightBottom => w <= right && h - TIP_EDGE_TO_TAIL_CENTER <= bottom + half_h,
        Mode::Center => h <= top + half_h && centered_x,
        Mode::Auto => false,
    };
    fallback_order(preferred)
        .into_iter()
        .find(|mode| fits(*mode))
        .unwrap_or(Mode::Top)
}

/// `PositionTargetedPopup`: the tip's top-left corner in window coordinates.
fn targeted_origin(
    mode: Mode,
    tip: Size<Pixels>,
    target: Bounds<Pixels>,
    margin: Thickness,
) -> Point<Pixels> {
    let (w, h) = (f32::from(tip.width), f32::from(tip.height));
    let (x, y) = (f32::from(target.left()), f32::from(target.top()));
    let (tw, th) = (f32::from(target.size.width), f32::from(target.size.height));
    let center_x = x + tw / 2.0;
    let center_y = y + th / 2.0;
    let above = y - h - margin.top;
    let below = y + th + margin.bottom;
    let before = x - w - margin.left;
    let after = x + tw + margin.right;
    let (px_, py_) = match mode {
        Mode::Top | Mode::Auto => (center_x - w / 2.0, above),
        Mode::Bottom => (center_x - w / 2.0, below),
        Mode::Left => (before, center_y - h / 2.0),
        Mode::Right => (after, center_y - h / 2.0),
        Mode::TopRight => (center_x - TIP_EDGE_TO_TAIL_CENTER, above),
        Mode::TopLeft => (center_x - w + TIP_EDGE_TO_TAIL_CENTER, above),
        Mode::BottomRight => (center_x - TIP_EDGE_TO_TAIL_CENTER, below),
        Mode::BottomLeft => (center_x - w + TIP_EDGE_TO_TAIL_CENTER, below),
        Mode::LeftTop => (before, center_y - h + TIP_EDGE_TO_TAIL_CENTER),
        Mode::LeftBottom => (before, center_y - TIP_EDGE_TO_TAIL_CENTER),
        Mode::RightTop => (after, center_y - h + TIP_EDGE_TO_TAIL_CENTER),
        Mode::RightBottom => (after, center_y - TIP_EDGE_TO_TAIL_CENTER),
        Mode::Center => (center_x - w / 2.0, center_y - h - margin.top),
    };
    point(px(px_), px(py_))
}

/// `PositionUntargetedPopup`.
fn untargeted_origin(
    mode: Mode,
    tip: Size<Pixels>,
    viewport: Size<Pixels>,
    margin: Thickness,
) -> Point<Pixels> {
    let (w, h) = (f32::from(tip.width), f32::from(tip.height));
    let (vw, vh) = (f32::from(viewport.width), f32::from(viewport.height));
    let far = |extent: f32, size: f32, offset: f32| {
        extent - (size + UNTARGETED_WINDOW_EDGE_MARGIN + offset)
    };
    let near = |offset: f32| UNTARGETED_WINDOW_EDGE_MARGIN + offset;
    let center =
        |extent: f32, size: f32, near: f32, far: f32| extent / 2.0 - size / 2.0 + near - far;
    let (x, y) = match mode {
        Mode::Auto | Mode::Bottom => (
            center(vw, w, margin.left, margin.right),
            far(vh, h, margin.bottom),
        ),
        Mode::Top => (center(vw, w, margin.left, margin.right), near(margin.top)),
        Mode::Left => (near(margin.left), center(vh, h, margin.top, margin.bottom)),
        Mode::Right => (
            far(vw, w, margin.right),
            center(vh, h, margin.top, margin.bottom),
        ),
        Mode::TopRight | Mode::RightTop => (far(vw, w, margin.right), near(margin.top)),
        Mode::TopLeft | Mode::LeftTop => (near(margin.left), near(margin.top)),
        Mode::BottomRight | Mode::RightBottom => {
            (far(vw, w, margin.right), far(vh, h, margin.bottom))
        }
        Mode::BottomLeft | Mode::LeftBottom => (near(margin.left), far(vh, h, margin.bottom)),
        Mode::Center => (
            center(vw, w, margin.left, margin.right),
            center(vh, h, margin.top, margin.bottom),
        ),
    };
    point(px(x), px(y))
}

/// The `TailPolygon` for `mode` in a tip of `size`: base start, apex, base end.
fn tail(mode: Mode, size: Size<Pixels>) -> Option<[Point<f32>; 3]> {
    let (w, h) = (f32::from(size.width), f32::from(size.height));
    let half = TAIL_LONG_SIDE / 2.0;
    let x = match mode {
        Mode::Top | Mode::Bottom | Mode::Center => w / 2.0,
        Mode::TopRight | Mode::BottomRight => TIP_EDGE_TO_TAIL_CENTER,
        Mode::TopLeft | Mode::BottomLeft => w - TIP_EDGE_TO_TAIL_CENTER,
        _ => 0.0,
    };
    let y = match mode {
        Mode::Left | Mode::Right => h / 2.0,
        Mode::LeftTop | Mode::RightTop => h - TIP_EDGE_TO_TAIL_CENTER,
        Mode::LeftBottom | Mode::RightBottom => TIP_EDGE_TO_TAIL_CENTER,
        _ => 0.0,
    };
    let p = |x: f32, y: f32| Point { x, y };
    Some(if mode.is_top() {
        [
            p(x - half, h - TAIL_DEPTH),
            p(x, h),
            p(x + half, h - TAIL_DEPTH),
        ]
    } else if mode.is_bottom() {
        [p(x - half, TAIL_DEPTH), p(x, 0.0), p(x + half, TAIL_DEPTH)]
    } else if mode.is_left() {
        [
            p(w - TAIL_DEPTH, y - half),
            p(w, y),
            p(w - TAIL_DEPTH, y + half),
        ]
    } else if mode.is_right() {
        [p(TAIL_DEPTH, y - half), p(0.0, y), p(TAIL_DEPTH, y + half)]
    } else {
        return None;
    })
}

fn paint_tail(
    bounds: Bounds<Pixels>,
    points: [Point<f32>; 3],
    fill: &Brush,
    stroke: &Brush,
    window: &mut Window,
) {
    let at = |p: Point<f32>| bounds.origin + point(px(p.x), px(p.y));
    let mut path = PathBuilder::fill();
    path.add_polygon(&points.map(at), true);
    if let Ok(path) = path.build() {
        window.paint_path(path, gpui_winui_core::paint::background(fill));
    }
    // The base lies inside the content and is covered by the fill; only the two
    // outer sides show the `StrokeThickness="1"` border.
    let mut outline = PathBuilder::stroke(px(1.0));
    outline.move_to(at(points[0]));
    outline.line_to(at(points[1]));
    outline.line_to(at(points[2]));
    if let Ok(path) = outline.build() {
        window.paint_path(path, hsla(stroke.representative_color()));
    }
}

type CloseHandler = Rc<dyn Fn(TeachingTipCloseReason, &mut Window, &mut App)>;
type ActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;

struct TipState {
    size: Rc<Cell<Option<Size<Pixels>>>>,
    was_open: bool,
    opened_at: Instant,
}

/// A WinUI `TeachingTip`. The app controls `open` and closes the tip from
/// [`TeachingTip::on_closed`].
///
/// # Examples
///
/// ```
/// use gpui_winui_controls::{basic_input::Button, dialogs_flyouts::TeachingTip};
///
/// fn tip(open: bool) -> TeachingTip {
///     TeachingTip::new("autosave-tip")
///         .open(open)
///         .title("Your changes are saved")
///         .subtitle("There is no need to press Save.")
///         .target(Button::new("save").content("Save"))
///         // Set the `open` state to false here.
///         .on_closed(|_reason, _window, _cx| {})
/// }
/// ```
#[derive(IntoElement)]
pub struct TeachingTip {
    id: ElementId,
    open: bool,
    target: Option<AnyElement>,
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    icon: Option<Glyph>,
    hero: Option<AnyElement>,
    hero_placement: TeachingTipHeroContentPlacementMode,
    content: Option<AnyElement>,
    action: Option<SharedString>,
    close: Option<SharedString>,
    light_dismiss: bool,
    preferred: Mode,
    margin: Thickness,
    on_closed: Option<CloseHandler>,
    on_action: Option<ActionHandler>,
}

impl TeachingTip {
    /// A closed, untargeted tip keyed by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            target: None,
            title: None,
            subtitle: None,
            icon: None,
            hero: None,
            hero_placement: TeachingTipHeroContentPlacementMode::Auto,
            content: None,
            action: None,
            close: None,
            light_dismiss: false,
            preferred: Mode::Auto,
            margin: Thickness::default(),
            on_closed: None,
            on_action: None,
        }
    }

    /// `IsOpen`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// `Target`: the element the tail points at, rendered in place.
    pub fn target(mut self, target: impl IntoElement) -> Self {
        self.target = Some(target.into_any_element());
        self
    }

    /// `Title`.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// `Subtitle`.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// `IconSource` (a `SymbolIconSource` or `FontIconSource` glyph).
    pub fn icon(mut self, glyph: Glyph) -> Self {
        self.icon = Some(glyph);
        self
    }

    /// `HeroContent`.
    pub fn hero_content(mut self, hero: impl IntoElement) -> Self {
        self.hero = Some(hero.into_any_element());
        self
    }

    /// `HeroContentPlacement`.
    pub fn hero_content_placement(
        mut self,
        placement: TeachingTipHeroContentPlacementMode,
    ) -> Self {
        self.hero_placement = placement;
        self
    }

    /// `Content`.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// `ActionButtonContent`.
    pub fn action_button_content(mut self, text: impl Into<SharedString>) -> Self {
        self.action = Some(text.into());
        self
    }

    /// `CloseButtonContent`.
    pub fn close_button_content(mut self, text: impl Into<SharedString>) -> Self {
        self.close = Some(text.into());
        self
    }

    /// `IsLightDismissEnabled`.
    pub fn light_dismiss(mut self, enabled: bool) -> Self {
        self.light_dismiss = enabled;
        self
    }

    /// `PreferredPlacement`.
    pub fn preferred_placement(mut self, placement: TeachingTipPlacementMode) -> Self {
        self.preferred = placement;
        self
    }

    /// `PlacementMargin`.
    pub fn placement_margin(mut self, margin: Thickness) -> Self {
        self.margin = margin;
        self
    }

    /// `Closed`, with its reason.
    pub fn on_closed(
        mut self,
        handler: impl Fn(TeachingTipCloseReason, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_closed = Some(Rc::new(handler));
        self
    }

    /// `ActionButtonClick`.
    pub fn on_action_button_click(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_action = Some(Rc::new(handler));
        self
    }
}

/// `AlternateCloseButtonStyle`: a 40 px glyph button in the top-right corner.
fn alternate_close_button(
    id: ElementId,
    theme: &Theme,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let style = theme.control_style("Button", Some(styles::ALTERNATE_CLOSE_BUTTON_STYLE));
    let pointer = pointer_state((id.clone(), "pointer"), window, cx);
    let focus = retained_focus((id.clone(), "focus"), window, cx);
    let state = pointer.read(cx).common_state(false);
    let pick = |keys: [gpui_winui_theme::ResourceKey; 4]| {
        keys[match state {
            gpui_winui_core::visual_state::CommonState::Normal => 0,
            gpui_winui_core::visual_state::CommonState::PointerOver => 1,
            gpui_winui_core::visual_state::CommonState::Pressed => 2,
            gpui_winui_core::visual_state::CommonState::Disabled => 3,
        }]
    };
    use keys::*;
    let background = pick([
        TEACHING_TIP_ALTERNATE_CLOSE_BUTTON_BACKGROUND,
        TEACHING_TIP_ALTERNATE_CLOSE_BUTTON_BACKGROUND_POINTER_OVER,
        TEACHING_TIP_ALTERNATE_CLOSE_BUTTON_BACKGROUND_PRESSED,
        TEACHING_TIP_ALTERNATE_CLOSE_BUTTON_BACKGROUND_DISABLED,
    ]);
    let border = pick([
        TEACHING_TIP_ALTERNATE_CLOSE_BUTTON_BORDER_BRUSH,
        TEACHING_TIP_ALTERNATE_CLOSE_BUTTON_BORDER_BRUSH_POINTER_OVER,
        TEACHING_TIP_ALTERNATE_CLOSE_BUTTON_BORDER_BRUSH_PRESSED,
        TEACHING_TIP_ALTERNATE_CLOSE_BUTTON_BORDER_BRUSH_DISABLED,
    ]);
    let foreground = pick([
        TEACHING_TIP_ALTERNATE_CLOSE_BUTTON_FOREGROUND,
        TEACHING_TIP_ALTERNATE_CLOSE_BUTTON_FOREGROUND_POINTER_OVER,
        TEACHING_TIP_ALTERNATE_CLOSE_BUTTON_FOREGROUND_PRESSED,
        TEACHING_TIP_ALTERNATE_CLOSE_BUTTON_FOREGROUND_DISABLED,
    ]);
    let size = style
        .number("Width")
        .unwrap_or_else(|| theme.double(TEACHING_TIP_ALTERNATE_CLOSE_BUTTON_SIZE))
        as f32;
    let padding = style.thickness("Padding").unwrap_or_default();
    let glyph_size = style
        .number("FontSize")
        .unwrap_or_else(|| theme.double(TEACHING_TIP_ALTERNATE_CLOSE_BUTTON_GLYPH_SIZE))
        as f32;
    let presenter = Presenter {
        chrome: Chrome {
            background: theme.brush(background),
            background_sizing: style.background_sizing(),
            border_brush: theme.brush(border),
            border_thickness: style.thickness("BorderThickness").unwrap_or_default(),
            corner_radius: style.corner_radius("CornerRadius").unwrap_or_default(),
        },
        padding: Thickness::default(),
        foreground: theme.color(foreground),
        text: TextSpec::symbol(theme, glyph_size),
        focus_visual: keyboard_focused(&focus, window)
            .then(|| style.thickness("FocusVisualMargin").unwrap_or_default()),
    };
    let button = gpui_base::Button::new(id)
        .track_focus(&focus)
        .accessibility_label("Close")
        .on_click(move |_, window, cx| on_click(window, cx));
    let button = track_pointer(button, &pointer);
    // The template's outer `Border` carries the padding; the presenter fills the rest.
    div()
        .absolute()
        .top_0()
        .right_0()
        .size(px(size))
        .p(px(padding.left))
        .child(
            presenter
                .apply(button, theme, window)
                .size_full()
                .child(CLOSE_GLYPH.char().to_string()),
        )
}

impl RenderOnce for TeachingTip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let handle = FlyoutHandle::keyed((self.id.clone(), "popup"), window, cx);
        let state = window.use_keyed_state((self.id.clone(), "tip"), cx, |_, _| TipState {
            size: Rc::default(),
            was_open: false,
            opened_at: Instant::now(),
        });
        if self.open != state.read(cx).was_open {
            let reduce = cx.reduce_motion();
            state.update(cx, |state, _| {
                state.was_open = self.open;
                state.opened_at = if reduce {
                    Instant::now() - EXPAND_DURATION
                } else {
                    Instant::now()
                };
            });
        }
        let size_cell = state.read(cx).size.clone();
        let measured = size_cell.get();
        let viewport = window.viewport_size();
        let target_bounds = handle.target_bounds(cx);
        let targeted = self.target.is_some();

        // Placement and position, from the size measured last frame.
        let mode = match (targeted, measured, target_bounds) {
            (true, Some(size), Some(target)) => {
                effective_placement(self.preferred, size, target, viewport)
            }
            _ => Mode::Auto,
        };
        let origin = match (measured, target_bounds) {
            (Some(size), Some(target)) if targeted => {
                targeted_origin(mode, size, target, self.margin)
            }
            (Some(size), _) => untargeted_origin(self.preferred, size, viewport, self.margin),
            _ => point(px(0.0), px(0.0)),
        };
        let offset = target_bounds.map_or(origin, |target| origin - target.origin);
        let tail_points = if targeted {
            measured.and_then(|size| tail(mode, size))
        } else {
            None
        };

        let opacity = if measured.is_none() {
            // A closed tip is not measured; drawing on would never end.
            if self.open {
                window.request_animation_frame();
            }
            0.0
        } else {
            let t = progress(
                state.read(cx).opened_at,
                Duration::ZERO,
                EXPAND_DURATION,
                Instant::now(),
            );
            if t < 1.0 {
                window.request_animation_frame();
            }
            Easing::cubic_bezier(
                EXPAND_SPLINE.0,
                EXPAND_SPLINE.1,
                EXPAND_SPLINE.2,
                EXPAND_SPLINE.3,
            )
            .map_or(t, |easing| easing.sample(t))
        };

        // Template values.
        let style = theme.control_style("TeachingTip", Some(styles::DEFAULT_TEACHING_TIP_STYLE));
        let background = if self.light_dismiss {
            // `LightDismiss` state.
            theme.brush(keys::TEACHING_TIP_TRANSIENT_BACKGROUND)
        } else {
            style
                .brush("Background")
                .unwrap_or_else(|| theme.brush(keys::TEACHING_TIP_BACKGROUND_BRUSH))
        };
        let border_brush = style
            .brush("BorderBrush")
            .unwrap_or_else(|| theme.brush(keys::TEACHING_TIP_BORDER_BRUSH));
        let border = style.thickness("BorderThickness").unwrap_or_default();
        let radius = style.corner_radius("CornerRadius").unwrap_or_default();
        let foreground = style.brush("Foreground").map_or_else(
            || theme.color(keys::TEACHING_TIP_FOREGROUND_BRUSH),
            |b| b.representative_color(),
        );
        let content_margin = theme.thickness(keys::TEACHING_TIP_CONTENT_MARGIN);
        let body = TextSpec::control(&theme);
        let title_spec = body.clone().with_weight(TITLE_WEIGHT);

        // `UpdateButtonsState`.
        let has_action = self.action.is_some();
        let has_close = self.close.is_some();
        let header_close = !has_close && !self.light_dismiss;

        let on_closed = self.on_closed.clone();
        let close = move |reason: TeachingTipCloseReason, window: &mut Window, cx: &mut App| {
            if let Some(on_closed) = &on_closed {
                on_closed(reason, window, cx);
            }
        };

        // Header: icon and titles.
        let mut titles = div().flex_1().min_w_0().flex().flex_col();
        if header_close {
            let margin = theme
                .thickness(keys::TEACHING_TIP_TITLE_STACK_PANEL_MARGIN_WITH_HEADER_CLOSE_BUTTON);
            titles = titles.mr(px(margin.right));
        }
        if let Some(title) = self.title.clone() {
            titles = titles.child(
                div()
                    .whitespace_normal()
                    .font(title_spec.font())
                    .text_color(hsla(theme.color(keys::TEACHING_TIP_TITLE_FOREGROUND_BRUSH)))
                    .child(title),
            );
        }
        if let Some(subtitle) = self.subtitle.clone() {
            titles = titles.child(
                div()
                    .whitespace_normal()
                    .text_color(hsla(
                        theme.color(keys::TEACHING_TIP_SUBTITLE_FOREGROUND_BRUSH),
                    ))
                    .child(subtitle),
            );
        }
        let mut header = div().flex().flex_row();
        if let Some(icon) = self.icon {
            let margin = theme.thickness(keys::TEACHING_TIP_ICON_PRESENTER_MARGIN_WITH_ICON);
            let symbol = TextSpec::symbol(&theme, ICON_SIZE);
            header = header.child(
                div()
                    .flex_none()
                    .mr(px(margin.right))
                    .font(symbol.font())
                    .text_size(symbol.size)
                    .line_height(symbol.line_height(window))
                    .child(icon.char().to_string()),
            );
        }
        header = header.child(titles);

        let mut non_hero = div()
            .relative()
            .flex()
            .flex_col()
            .pl(px(content_margin.left))
            .pt(px(content_margin.top))
            .pr(px(content_margin.right))
            .pb(px(content_margin.bottom))
            .child(header);
        if let Some(content) = self.content {
            let margin = theme.thickness(keys::TEACHING_TIP_MAIN_CONTENT_PRESENT_MARGIN);
            non_hero = non_hero.child(div().mt(px(margin.top)).whitespace_normal().child(content));
        }
        if has_action || has_close {
            let mut buttons = div().flex().flex_row();
            let both = has_action && has_close;
            if let Some(action) = self.action.clone() {
                let margin = if both {
                    theme.thickness(keys::TEACHING_TIP_LEFT_BUTTON_MARGIN)
                } else {
                    theme.thickness(keys::TEACHING_TIP_BUTTON_PANEL_MARGIN)
                };
                let on_action = self.on_action.clone();
                buttons = buttons.child(
                    div()
                        .flex_1()
                        .flex()
                        .mt(px(margin.top))
                        .mr(px(margin.right))
                        .child(
                            Button::new("ActionButton")
                                .content(action)
                                .stretch(true)
                                .on_click(move |_, window, cx| {
                                    if let Some(on_action) = &on_action {
                                        on_action(window, cx);
                                    }
                                }),
                        ),
                );
            }
            if let Some(close_text) = self.close.clone() {
                let margin = if both {
                    theme.thickness(keys::TEACHING_TIP_RIGHT_BUTTON_MARGIN)
                } else {
                    theme.thickness(keys::TEACHING_TIP_BUTTON_PANEL_MARGIN)
                };
                let close = close.clone();
                buttons = buttons.child(
                    div()
                        .flex_1()
                        .flex()
                        .mt(px(margin.top))
                        .ml(px(margin.left))
                        .child(
                            Button::new("CloseButton")
                                .content(close_text)
                                .stretch(true)
                                .on_click(move |_, window, cx| {
                                    close(TeachingTipCloseReason::CloseButton, window, cx)
                                }),
                        ),
                );
            }
            non_hero = non_hero.child(buttons);
        }
        if header_close {
            let close = close.clone();
            non_hero = non_hero.child(alternate_close_button(
                "AlternateCloseButton".into(),
                &theme,
                move |window, cx| close(TeachingTipCloseReason::CloseButton, window, cx),
                window,
                cx,
            ));
        }

        // `HeroContentPlacement`: Auto puts the hero away from a tail at the top.
        let hero_bottom = match self.hero_placement {
            TeachingTipHeroContentPlacementMode::Top => false,
            TeachingTipHeroContentPlacementMode::Bottom => true,
            TeachingTipHeroContentPlacementMode::Auto => mode.is_bottom() && targeted,
        };
        let hero = self.hero.map(|hero| {
            let (inner_top, inner_bottom) = (
                (radius.top_left - border.top).max(0.0),
                (radius.bottom_left - border.bottom).max(0.0),
            );
            let wrapper = div().overflow_hidden().child(hero);
            if hero_bottom {
                wrapper.rounded_b(px(inner_bottom))
            } else {
                wrapper.rounded_t(px(inner_top))
            }
        });

        let mut content_root = div()
            .relative()
            .flex()
            .flex_col()
            .pl(px(border.left))
            .pt(px(border.top))
            .pr(px(border.right))
            .pb(px(border.bottom));
        let mut hero = hero;
        if !hero_bottom && let Some(hero) = hero.take() {
            content_root = content_root.child(hero);
        }
        content_root = content_root.child(non_hero);
        if let Some(hero) = hero {
            content_root = content_root.child(hero);
        }

        let min_w = theme.double(keys::TEACHING_TIP_MIN_WIDTH) as f32;
        let max_w = theme.double(keys::TEACHING_TIP_MAX_WIDTH) as f32;
        let min_h = theme.double(keys::TEACHING_TIP_MIN_HEIGHT) as f32;
        let max_h = theme.double(keys::TEACHING_TIP_MAX_HEIGHT) as f32;
        let variant = theme.variant();
        let chrome = Chrome {
            background: background.clone(),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: border_brush.clone(),
            border_thickness: border,
            corner_radius: radius,
        };
        let paint = canvas(
            move |bounds: Bounds<Pixels>, window, cx| {
                if size_cell.replace(Some(bounds.size)) != Some(bounds.size) {
                    // The tip is placed by its measured size.
                    window.defer(cx, |window, _| window.refresh());
                }
                bounds
            },
            move |bounds, _, window, _| {
                let band = px(TAIL_SHORT_SIDE);
                let content = Bounds {
                    origin: bounds.origin + point(band, band),
                    size: gpui::size(
                        bounds.size.width - band * 2.0,
                        bounds.size.height - band * 2.0,
                    ),
                };
                paint_theme_shadow(content, radius, elevation_depth(0), variant, window);
                chrome.paint(content, window);
                if let Some(points) = tail_points {
                    paint_tail(bounds, points, &background, &border_brush, window);
                }
            },
        )
        .absolute()
        .inset_0()
        .size_full();

        // The `TailOcclusionGrid`: the content inset by the tail band on every side.
        let tip_id = self.id.clone();
        let tip = div()
            .id((tip_id, "TailOcclusionGrid"))
            .relative()
            .min_w(px(min_w))
            .max_w(px(max_w))
            .min_h(px(min_h))
            .max_h(px(max_h))
            .p(px(TAIL_SHORT_SIDE))
            .opacity(opacity)
            .font(body.font())
            .text_size(body.size)
            .line_height(body.line_height(window))
            .text_color(hsla(foreground))
            .child(paint)
            .child(content_root);

        let host_close = close.clone();
        let target = self.target;
        let mut host = FlyoutHost::new(self.id);
        if let Some(title) = self.title {
            host = host.accessibility_label(title);
        }
        host.handle(handle)
            .open(self.open)
            .light_dismiss(self.light_dismiss)
            .show_mode(if self.light_dismiss {
                FlyoutShowMode::Standard
            } else {
                FlyoutShowMode::Transient
            })
            .motion(OverlayMotion::None)
            .role(Role::Dialog)
            .offset(offset)
            .on_open_change(move |open, window, cx| {
                if !open {
                    host_close(TeachingTipCloseReason::LightDismiss, window, cx);
                }
            })
            .target(move |_, _, _| match target {
                Some(target) => target,
                None => div().into_any_element(),
            })
            .content(move |_, _, _| tip)
    }
}

#[cfg(test)]
mod tests {
    use gpui::size;

    use super::*;

    #[test]
    fn fallback_order_puts_the_preference_first() {
        assert_eq!(fallback_order(Mode::Auto)[0], Mode::Top);
        let bottom = fallback_order(Mode::Bottom);
        assert_eq!(&bottom[..2], &[Mode::Bottom, Mode::Top]);
        let right = fallback_order(Mode::RightTop);
        assert_eq!(right[0], Mode::RightTop);
        assert_eq!(right[1], Mode::Right);
    }

    #[test]
    fn targeted_tip_flips_when_there_is_no_room_above() {
        let tip = size(px(320.0), px(100.0));
        let viewport = size(px(1000.0), px(800.0));
        let near_top = Bounds::new(point(px(400.0), px(20.0)), size(px(100.0), px(32.0)));
        assert_eq!(
            effective_placement(Mode::Auto, tip, near_top, viewport),
            Mode::Bottom
        );
        let middle = Bounds::new(point(px(400.0), px(400.0)), size(px(100.0), px(32.0)));
        assert_eq!(
            effective_placement(Mode::Auto, tip, middle, viewport),
            Mode::Top
        );
        let origin = targeted_origin(Mode::Top, tip, middle, Thickness::default());
        assert_eq!(origin, point(px(290.0), px(300.0)));
    }

    #[test]
    fn untargeted_tip_sits_above_the_bottom_edge() {
        let tip = size(px(320.0), px(100.0));
        let viewport = size(px(1000.0), px(800.0));
        let origin = untargeted_origin(Mode::Auto, tip, viewport, Thickness::uniform(20.0));
        assert_eq!(origin, point(px(340.0), px(656.0)));
    }

    #[test]
    fn tail_points_at_the_target() {
        let tip = size(px(320.0), px(100.0));
        let [_, apex, _] = tail(Mode::Top, tip).unwrap();
        assert_eq!((apex.x, apex.y), (160.0, 100.0));
        let [_, apex, _] = tail(Mode::BottomRight, tip).unwrap();
        assert_eq!((apex.x, apex.y), (TIP_EDGE_TO_TAIL_CENTER, 0.0));
        assert!(tail(Mode::Auto, tip).is_none());
    }
}
