//! `TitleBar`.
//!
//! Port of `DefaultTitleBarStyle` in `controls/dev/TitleBar/TitleBar.xaml` with
//! `TitleBar_themeresources.xaml` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`). The template is one row of columns: left
//! padding, back button, pane toggle button, left header, header padding, icon,
//! title, subtitle, content, right header, a minimum drag region, and right
//! padding. `TitleBar.cpp` switches to `ExpandedHeight` when any of the content
//! slots is set, to the `*Deactivated` states while the window is inactive, and to
//! `NegativeInsetSpacing` when exactly one of the back and pane toggle buttons shows.
//!
//! WinUI hands the title bar's empty area to the window as a drag region and lets
//! the system draw the caption buttons. On GPUI, [`TitleBar::window_title_bar`]
//! marks the empty area with `WindowControlArea::Drag` (with `start_window_move`
//! off Windows) and draws the minimize, maximize/restore, and close buttons with
//! `WindowControlArea` hit testing, for windows opened with
//! `TitlebarOptions { appears_transparent: true, .. }`.
//!
//! `TitleBar::FindInteractableElements` walks the content for interactive controls.
//! GPUI elements cannot be walked, so the content slot is interactive as a whole
//! unless [`TitleBar::content_is_drag_region`] is set; [`TitleBar::interactive`]
//! then excludes single elements from the drag region.

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, Bounds, Decorations, Element, ElementId, GlobalElementId,
    HitboxBehavior, InspectorElementId, InteractiveElement, IntoElement, LayoutId, MouseButton,
    ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled,
    Window, WindowControlArea, canvas, div, prelude::FluentBuilder as _, px,
};
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::{BackgroundSizing, Chrome, hsla},
    text::{TextSpec, TypeRamp},
    theme,
    visual_state::CommonState,
};
use gpui_winui_icons::{Glyph, glyphs};
use gpui_winui_theme::{Brush, Color, ResourceKey, Theme, ThemeVariant, Thickness, keys, styles};

use gpui_base::TestSupportExt as _;

use crate::common::{
    animated_visual::{icon, state_name},
    animated_visuals,
    pointer::{keyboard_focused, pointer_state, retained_focus, track_pointer},
    style::StyleExt,
};

/// `TitleBarBackButtonStyle` / `TitleBarPaneToggleButtonStyle` `FontSize="16"`.
const BUTTON_GLYPH_SIZE: f32 = 16.0;
/// `Margin="2"` of `TitleBarBackButtonStyle` and `TitleBarPaneToggleButtonStyle`.
const BUTTON_MARGIN: f32 = 2.0;
/// Width of a Windows 11 caption button. The system draws these buttons; the
/// value is the DWM caption button width, not a XAML resource.
pub(super) const CAPTION_BUTTON_WIDTH: f32 = 46.0;
/// Size of the Segoe Fluent Icons caption glyphs drawn by the system.
const CAPTION_GLYPH_SIZE: f32 = 10.0;
/// Width that the macOS traffic lights take at the left of a transparent title bar.
const TRAFFIC_LIGHTS_WIDTH: f32 = 72.0;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// `HorizontalAlignment` of the content (`TitleBarContentHorizontalAlignment`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TitleBarContentAlignment {
    /// `Center` (the resource's value).
    #[default]
    Center,
    /// `Stretch`.
    Stretch,
    /// `Left`.
    Left,
}

/// A WinUI `TitleBar`: a window's title, navigation buttons, and custom content.
///
/// # Examples
///
/// ```
/// use gpui_winui_controls::windowing::TitleBar;
///
/// fn title_bar() -> TitleBar {
///     TitleBar::new("title-bar")
///         .title("Contoso")
///         .back_button_visible(true)
///         .on_back_requested(|_window, _cx| println!("back"))
///         // Draws the caption buttons and moves the window.
///         .window_title_bar(true)
/// }
/// ```
#[derive(IntoElement)]
pub struct TitleBar {
    id: ElementId,
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    icon: Option<AnyElement>,
    back_button_visible: bool,
    back_button_enabled: bool,
    pane_toggle_button_visible: bool,
    left_header: Option<AnyElement>,
    content: Option<AnyElement>,
    content_alignment: TitleBarContentAlignment,
    content_is_drag_region: bool,
    right_header: Option<AnyElement>,
    window_title_bar: bool,
    height: Option<f32>,
    on_back_requested: Option<Handler>,
    on_pane_toggle_requested: Option<Handler>,
    caption: Option<SystemCaption>,
}

/// How `AppWindowTitleBar` draws the system title bar with this control.
#[derive(Clone)]
pub(super) struct SystemCaption {
    /// `PreferredTheme`.
    pub(super) theme: Theme,
    /// The bar's height.
    pub(super) height: f32,
    /// `BackgroundColor` and `InactiveBackgroundColor`.
    pub(super) background: (Option<Color>, Option<Color>),
    /// `ForegroundColor` and `InactiveForegroundColor`.
    pub(super) foreground: (Option<Color>, Option<Color>),
    /// The caption button colors.
    pub(super) buttons: CaptionButtonColors,
}

impl TitleBar {
    /// Creates a title bar.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            subtitle: None,
            icon: None,
            back_button_visible: false,
            back_button_enabled: true,
            pane_toggle_button_visible: false,
            left_header: None,
            content: None,
            content_alignment: TitleBarContentAlignment::Center,
            content_is_drag_region: false,
            right_header: None,
            window_title_bar: false,
            height: None,
            on_back_requested: None,
            on_pane_toggle_requested: None,
            caption: None,
        }
    }

    /// Draws the system title bar of `AppWindowTitleBar`.
    pub(super) fn system_caption(mut self, caption: SystemCaption) -> Self {
        self.caption = Some(caption);
        self.window_title_bar = true;
        self
    }

    /// Sets `Title`.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        let title = title.into();
        self.title = (!title.is_empty()).then_some(title);
        self
    }

    /// Sets `Subtitle`.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        let subtitle = subtitle.into();
        self.subtitle = (!subtitle.is_empty()).then_some(subtitle);
        self
    }

    /// Sets `IconSource`: any element, sized to at most `TitleBarIconMaxWidth` x
    /// `TitleBarIconMaxHeight`.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Sets `IsBackButtonVisible` (default `false`).
    pub fn back_button_visible(mut self, visible: bool) -> Self {
        self.back_button_visible = visible;
        self
    }

    /// Sets `IsBackButtonEnabled` (default `true`).
    pub fn back_button_enabled(mut self, enabled: bool) -> Self {
        self.back_button_enabled = enabled;
        self
    }

    /// Sets `IsPaneToggleButtonVisible` (default `false`).
    pub fn pane_toggle_button_visible(mut self, visible: bool) -> Self {
        self.pane_toggle_button_visible = visible;
        self
    }

    /// Sets `LeftHeader`.
    pub fn left_header(mut self, element: impl IntoElement) -> Self {
        self.left_header = Some(element.into_any_element());
        self
    }

    /// Sets `Content`, such as an `AutoSuggestBox`.
    pub fn content(mut self, element: impl IntoElement) -> Self {
        self.content = Some(element.into_any_element());
        self
    }

    /// Overrides `TitleBarContentHorizontalAlignment`.
    pub fn content_alignment(mut self, alignment: TitleBarContentAlignment) -> Self {
        self.content_alignment = alignment;
        self
    }

    /// Sets `TitleBar.IsDragRegion` on the content (default `false`). When `true`,
    /// the content drags the window except where an element is marked with
    /// [`TitleBar::interactive`].
    pub fn content_is_drag_region(mut self, is_drag_region: bool) -> Self {
        self.content_is_drag_region = is_drag_region;
        self
    }

    /// Marks `element` with `TitleBar.IsDragRegion="False"`: its bounds receive
    /// pointer input instead of dragging the window.
    pub fn interactive(element: impl IntoElement) -> impl IntoElement {
        InteractiveRegion(element.into_any_element())
    }

    /// Sets `RightHeader`.
    pub fn right_header(mut self, element: impl IntoElement) -> Self {
        self.right_header = Some(element.into_any_element());
        self
    }

    /// Makes this the window's title bar (`Window.SetTitleBar`): the empty area
    /// drags the window and the caption buttons are drawn at the right.
    pub fn window_title_bar(mut self, window_title_bar: bool) -> Self {
        self.window_title_bar = window_title_bar;
        self
    }

    /// Sets `Height`, also of the caption buttons. By default it depends on the content.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Handles `BackRequested`.
    pub fn on_back_requested(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_back_requested = Some(Rc::new(handler));
        self
    }

    /// Handles `PaneToggleRequested`.
    pub fn on_pane_toggle_requested(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_pane_toggle_requested = Some(Rc::new(handler));
        self
    }
}

/// The `CommonStates` keys of the back or pane toggle button style.
fn button_keys(back: bool, state: CommonState) -> (ResourceKey, ResourceKey) {
    match (back, state) {
        (true, CommonState::Normal) => (
            keys::TITLE_BAR_BACK_BUTTON_BACKGROUND,
            keys::TITLE_BAR_BACK_BUTTON_FOREGROUND,
        ),
        (true, CommonState::PointerOver) => (
            keys::TITLE_BAR_BACK_BUTTON_BACKGROUND_POINTER_OVER,
            keys::TITLE_BAR_BACK_BUTTON_FOREGROUND_POINTER_OVER,
        ),
        (true, CommonState::Pressed) => (
            keys::TITLE_BAR_BACK_BUTTON_BACKGROUND_PRESSED,
            keys::TITLE_BAR_BACK_BUTTON_FOREGROUND_PRESSED,
        ),
        (true, CommonState::Disabled) => (
            keys::TITLE_BAR_BACK_BUTTON_BACKGROUND_DISABLED,
            keys::TITLE_BAR_BACK_BUTTON_FOREGROUND_DISABLED,
        ),
        (false, CommonState::Normal) => (
            keys::TITLE_BAR_PANE_TOGGLE_BUTTON_BACKGROUND,
            keys::TITLE_BAR_PANE_TOGGLE_BUTTON_FOREGROUND,
        ),
        (false, CommonState::PointerOver) => (
            keys::TITLE_BAR_PANE_TOGGLE_BUTTON_BACKGROUND_POINTER_OVER,
            keys::TITLE_BAR_PANE_TOGGLE_BUTTON_FOREGROUND_POINTER_OVER,
        ),
        (false, CommonState::Pressed) => (
            keys::TITLE_BAR_PANE_TOGGLE_BUTTON_BACKGROUND_PRESSED,
            keys::TITLE_BAR_PANE_TOGGLE_BUTTON_FOREGROUND_PRESSED,
        ),
        (false, CommonState::Disabled) => (
            keys::TITLE_BAR_PANE_TOGGLE_BUTTON_BACKGROUND_DISABLED,
            keys::TITLE_BAR_PANE_TOGGLE_BUTTON_FOREGROUND_DISABLED,
        ),
    }
}

fn glyph_box(glyph: Glyph, spec: &TextSpec, size: f32) -> gpui::Div {
    div()
        .flex_none()
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .font(spec.font())
        .text_size(spec.size)
        .line_height(px(size))
        .child(glyph.char().to_string())
}

/// `PART_BackButton` or `PART_PaneToggleButton`.
#[allow(clippy::too_many_arguments)]
fn bar_button(
    id: ElementId,
    back: bool,
    disabled: bool,
    deactivated: bool,
    width: f32,
    label: &'static str,
    on_click: Option<Handler>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let theme = theme(cx).clone();
    let pointer = pointer_state((id.clone(), "pointer"), window, cx);
    let state = pointer.read(cx).common_state(disabled);
    let focus = retained_focus((id.clone(), "focus"), window, cx);
    let focused = keyboard_focused(&focus, window);
    let (background, foreground) = button_keys(back, state);
    let foreground = if deactivated && state != CommonState::Disabled {
        keys::TITLE_BAR_DEACTIVATED_FOREGROUND_BRUSH
    } else {
        foreground
    };
    let background = theme.brush(background);
    let radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS);
    let glyph = icon(
        (id.clone(), "icon"),
        if back {
            &animated_visuals::BACK
        } else {
            &animated_visuals::GLOBAL_NAVIGATION_BUTTON
        },
        state_name(state),
        BUTTON_GLYPH_SIZE,
        window,
        cx,
    );
    let focus_theme = theme.clone();
    let chrome = canvas(
        |bounds, _, _| bounds,
        move |_, bounds: Bounds<Pixels>, window, _| {
            Chrome {
                background: background.clone(),
                background_sizing: BackgroundSizing::InnerBorderEdge,
                border_brush: Brush::Solid(Color::TRANSPARENT),
                border_thickness: Thickness::default(),
                corner_radius: radius,
            }
            .paint(bounds, window);
            if focused {
                paint_focus_visual(
                    bounds,
                    radius,
                    Thickness::uniform(-3.0),
                    &focus_theme,
                    window,
                );
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full();
    let mut button = gpui_base::Button::new(id)
        .track_focus(&focus)
        .disabled(disabled)
        .accessibility_label(label);
    if let Some(on_click) = on_click {
        button = button.on_click(move |_, window, cx| on_click(window, cx));
    }
    track_pointer(button, &pointer)
        .relative()
        .flex_none()
        .w(px(width))
        .m(px(BUTTON_MARGIN))
        .occlude()
        .text_color(hsla(theme.color(foreground)))
        .child(chrome)
        .child(glyph)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Caption {
    Minimize,
    Maximize,
    Restore,
    Close,
}

/// Caption button colors set by the application (`AppWindowTitleBar.Button*Color`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct CaptionButtonColors {
    pub(super) background: Option<Color>,
    pub(super) foreground: Option<Color>,
    pub(super) hover_background: Option<Color>,
    pub(super) hover_foreground: Option<Color>,
    pub(super) pressed_background: Option<Color>,
    pub(super) pressed_foreground: Option<Color>,
    pub(super) inactive_background: Option<Color>,
    pub(super) inactive_foreground: Option<Color>,
}

/// Whether the title bar draws the caption buttons: macOS keeps its traffic lights over
/// a transparent title bar, and a window with server-side decorations has its own buttons.
fn draws_caption_buttons(window: &Window) -> bool {
    if cfg!(windows) {
        true
    } else if cfg!(target_os = "macos") {
        false
    } else {
        matches!(window.window_decorations(), Decorations::Client { .. })
    }
}

/// A caption button drawn the way Windows 11 draws them, in `theme` with the
/// application's `colors`.
pub(super) fn caption_button(
    id: ElementId,
    caption: Caption,
    deactivated: bool,
    theme: &Theme,
    colors: &CaptionButtonColors,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let pointer = pointer_state((id.clone(), "pointer"), window, cx);
    let pointer_state = *pointer.read(cx);
    let state = pointer_state.common_state(false);
    let (mut background, mut foreground) = caption_colors(theme, caption, state, deactivated);
    // The close button keeps the system red while hovered or pressed.
    let system_close = caption == Caption::Close
        && matches!(state, CommonState::PointerOver | CommonState::Pressed);
    if !system_close {
        let (bg, fg) = match state {
            CommonState::PointerOver => (colors.hover_background, colors.hover_foreground),
            CommonState::Pressed => (colors.pressed_background, colors.pressed_foreground),
            _ if deactivated => (colors.inactive_background, colors.inactive_foreground),
            _ => (colors.background, colors.foreground),
        };
        background = bg.unwrap_or(background);
        foreground = fg.unwrap_or(foreground);
    }
    let symbol = TextSpec::symbol(theme, CAPTION_GLYPH_SIZE);
    let (glyph, area, label) = match caption {
        Caption::Minimize => (glyphs::CHROME_MINIMIZE, WindowControlArea::Min, "Minimize"),
        Caption::Maximize => (glyphs::CHROME_MAXIMIZE, WindowControlArea::Max, "Maximize"),
        Caption::Restore => (glyphs::CHROME_RESTORE, WindowControlArea::Max, "Restore"),
        Caption::Close => (glyphs::CHROME_CLOSE, WindowControlArea::Close, "Close"),
    };
    let element = div()
        .id(id)
        .test_support()
        .role(Role::Button)
        .aria_label(label)
        .flex_none()
        .h_full()
        .w(px(CAPTION_BUTTON_WIDTH))
        .flex()
        .items_center()
        .justify_center()
        .bg(hsla(background))
        .text_color(hsla(foreground))
        .window_control_area(area)
        .child(glyph_box(glyph, &symbol, CAPTION_GLYPH_SIZE));
    let element = track_pointer(element, &pointer);
    if cfg!(windows) {
        // The system handles clicks on `HTMINBUTTON`/`HTMAXBUTTON`/`HTCLOSE`; only
        // assistive technology invokes the element itself.
        match caption {
            Caption::Minimize => element.on_a11y_action(AccessibleAction::Click, |_, window, _| {
                window.minimize_window()
            }),
            Caption::Maximize | Caption::Restore => {
                element.on_a11y_action(AccessibleAction::Click, |_, window, _| window.zoom_window())
            }
            Caption::Close => element,
        }
    } else {
        element.on_click(move |_, window, _| match caption {
            Caption::Minimize => window.minimize_window(),
            Caption::Maximize | Caption::Restore => window.zoom_window(),
            Caption::Close => window.remove_window(),
        })
    }
}

/// Caption button colors: the subtle fills for minimize and maximize, and the
/// system's close button red (the light theme's `SystemFillColorCritical`) with
/// `TextOnAccentFillColorPrimary` for close.
fn caption_colors(
    theme: &Theme,
    caption: Caption,
    state: CommonState,
    deactivated: bool,
) -> (Color, Color) {
    let foreground = if deactivated {
        theme.color(keys::TITLE_BAR_DEACTIVATED_FOREGROUND_BRUSH)
    } else {
        theme.color(keys::TITLE_BAR_FOREGROUND_BRUSH)
    };
    let transparent = theme.color(keys::SUBTLE_FILL_COLOR_TRANSPARENT_BRUSH);
    match (caption, state) {
        (Caption::Close, CommonState::PointerOver | CommonState::Pressed) => {
            let light = Theme::new(ThemeVariant::Light);
            (
                light.color(keys::SYSTEM_FILL_COLOR_CRITICAL),
                light.color(keys::TEXT_ON_ACCENT_FILL_COLOR_PRIMARY),
            )
        }
        (_, CommonState::PointerOver) => (
            theme.color(keys::SUBTLE_FILL_COLOR_SECONDARY_BRUSH),
            theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH),
        ),
        (_, CommonState::Pressed) => (
            theme.color(keys::SUBTLE_FILL_COLOR_TERTIARY_BRUSH),
            theme.color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH),
        ),
        _ => (transparent, foreground),
    }
}

/// An element whose bounds are excluded from the drag region. It shares the
/// layout node of its child, so it does not affect layout.
struct InteractiveRegion(AnyElement);

impl Element for InteractiveRegion {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.0.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        // Inserted before the child, so the child's own hitboxes stay on top.
        window.insert_hitbox(bounds, HitboxBehavior::BlockMouse);
        self.0.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0.paint(window, cx);
    }
}

impl RenderOnce for TitleBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = match &self.caption {
            Some(caption) => caption.theme.clone(),
            None => theme(cx).clone(),
        };
        let style = theme.control_style("TitleBar", Some(styles::DEFAULT_TITLE_BAR_STYLE));
        let double = |key| theme.double(key) as f32;
        let deactivated = !window.is_window_active();
        let deactivated_opacity = double(keys::TITLE_BAR_DEACTIVATED_OPACITY);
        let slot_opacity = if deactivated {
            deactivated_opacity
        } else {
            1.0
        };

        // `UpdateHeight`.
        let expanded =
            self.content.is_some() || self.left_header.is_some() || self.right_header.is_some();
        let height = match &self.caption {
            Some(caption) => caption.height,
            None => self.height.unwrap_or_else(|| {
                double(if expanded {
                    keys::TITLE_BAR_EXPANDED_HEIGHT
                } else {
                    keys::TITLE_BAR_COMPACT_HEIGHT
                })
            }),
        };
        // `UpdateLeftHeaderSpacing`.
        let header_padding = double(
            if self.back_button_visible == self.pane_toggle_button_visible {
                keys::TITLE_BAR_LEFT_HEADER_PADDING_WIDTH
            } else {
                keys::TITLE_BAR_HEADER_NEGATIVE_INSET_PADDING_WIDTH
            },
        );
        let foreground = if deactivated {
            theme.color(keys::TITLE_BAR_DEACTIVATED_FOREGROUND_BRUSH)
        } else {
            style
                .brush("Foreground")
                .map(|brush| brush.representative_color())
                .unwrap_or_else(|| theme.color(keys::TITLE_BAR_FOREGROUND_BRUSH))
        };
        // `AppWindowTitleBar.ForegroundColor` / `InactiveForegroundColor`.
        let foreground = self
            .caption
            .as_ref()
            .and_then(|caption| {
                if deactivated {
                    caption.foreground.1
                } else {
                    caption.foreground.0
                }
            })
            .unwrap_or(foreground);
        let caption_background = self.caption.as_ref().and_then(|caption| {
            if deactivated {
                caption.background.1
            } else {
                caption.background.0
            }
        });
        let button_colors = self
            .caption
            .as_ref()
            .map(|caption| caption.buttons)
            .unwrap_or_default();
        let subtitle_foreground = theme.color(if deactivated {
            keys::TITLE_BAR_SUBTITLE_DEACTIVATED_FOREGROUND_BRUSH
        } else {
            keys::TITLE_BAR_SUBTITLE_FOREGROUND_BRUSH
        });
        let caption = TextSpec::ramp(&theme, TypeRamp::Caption);
        let caption_line = caption.line_height(window);
        let icon_margin = theme.thickness(keys::TITLE_BAR_ICON_MARGIN);
        let title_margin = theme.thickness(keys::TITLE_BAR_TITLE_MARGIN);
        let subtitle_margin = theme.thickness(keys::TITLE_BAR_SUBTITLE_MARGIN);

        let mut bar = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::TitleBar)
            .w_full()
            .h(px(height))
            .flex()
            .flex_row()
            .items_stretch()
            .when_some(style.brush("Background"), |bar, brush| {
                bar.bg(hsla(brush.representative_color()))
            })
            .when_some(caption_background, |bar, color| bar.bg(hsla(color)));

        let mut drag = div()
            .id((self.id.clone(), "drag"))
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_row()
            .items_stretch()
            .pl(px(double(keys::TITLE_BAR_LEFT_PADDING_WIDTH)));
        if self.window_title_bar {
            drag = drag.window_control_area(WindowControlArea::Drag);
            if !cfg!(windows) {
                drag = drag.on_mouse_down(MouseButton::Left, |event, window, _| {
                    if event.click_count == 2 {
                        // The system action of a double click on a title bar.
                        if cfg!(target_os = "macos") {
                            window.titlebar_double_click();
                        } else if window.is_resizable() {
                            window.zoom_window();
                        }
                    } else {
                        window.start_window_move();
                    }
                });
            }
        }
        if self.window_title_bar && cfg!(target_os = "macos") && !window.is_fullscreen() {
            drag = drag.child(div().flex_none().w(px(TRAFFIC_LIGHTS_WIDTH)));
        }
        if self.back_button_visible {
            drag = drag.child(bar_button(
                (self.id.clone(), "back").into(),
                true,
                !self.back_button_enabled,
                deactivated,
                double(keys::TITLE_BAR_BACK_BUTTON_WIDTH),
                "Back",
                self.on_back_requested.clone(),
                window,
                cx,
            ));
        }
        if self.pane_toggle_button_visible {
            drag = drag.child(bar_button(
                (self.id.clone(), "pane-toggle").into(),
                false,
                false,
                deactivated,
                double(keys::TITLE_BAR_PANE_TOGGLE_BUTTON_WIDTH),
                "Navigation",
                self.on_pane_toggle_requested.clone(),
                window,
                cx,
            ));
        }
        if let Some(left) = self.left_header {
            drag = drag.child(
                div()
                    .id((self.id.clone(), "left-header"))
                    .flex_none()
                    .flex()
                    .items_center()
                    .occlude()
                    .opacity(slot_opacity)
                    .child(left),
            );
        }
        drag = drag.child(div().flex_none().w(px(header_padding)));
        if let Some(icon) = self.icon {
            drag = drag.child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .ml(px(icon_margin.left))
                    .mr(px(icon_margin.right))
                    .opacity(slot_opacity)
                    .child(
                        div()
                            .max_w(px(double(keys::TITLE_BAR_ICON_MAX_WIDTH)))
                            .max_h(px(double(keys::TITLE_BAR_ICON_MAX_HEIGHT)))
                            .size(px(double(keys::TITLE_BAR_ICON_MAX_WIDTH)))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon),
                    ),
            );
        }
        let text = |value: SharedString, color: Color, margin: Thickness, min_width: f32| {
            div()
                .min_w(px(min_width))
                .flex()
                .items_center()
                .ml(px(margin.left))
                .mr(px(margin.right))
                .child(
                    div()
                        .truncate()
                        .font(caption.font())
                        .text_size(caption.size)
                        .line_height(caption_line)
                        .text_color(hsla(color))
                        .child(value),
                )
        };
        if let Some(title) = self.title.clone() {
            drag = drag.child(text(
                title,
                foreground,
                title_margin,
                double(keys::TITLE_BAR_TITLE_MIN_WIDTH),
            ));
        }
        if let Some(subtitle) = self.subtitle.clone() {
            drag = drag.child(text(
                subtitle,
                subtitle_foreground,
                subtitle_margin,
                double(keys::TITLE_BAR_SUBTITLE_MIN_WIDTH),
            ));
        }
        // `PART_ContentPresenterGrid` (column `*`).
        let mut content_cell = div().flex_1().min_w_0().flex().items_center();
        content_cell = match self.content_alignment {
            TitleBarContentAlignment::Center => content_cell.justify_center(),
            TitleBarContentAlignment::Left => content_cell.justify_start(),
            TitleBarContentAlignment::Stretch => content_cell,
        };
        if let Some(content) = self.content {
            let presenter = div()
                .id((self.id.clone(), "content"))
                .when(!self.content_is_drag_region, |presenter| {
                    presenter.occlude()
                })
                .opacity(slot_opacity)
                .flex()
                .items_center()
                .when(
                    self.content_alignment == TitleBarContentAlignment::Stretch,
                    |presenter| presenter.flex_1().min_w_0(),
                )
                .child(content);
            content_cell = content_cell.child(presenter);
        }
        drag = drag.child(content_cell);
        if let Some(right) = self.right_header {
            drag = drag.child(
                div()
                    .id((self.id.clone(), "right-header"))
                    .flex_none()
                    .flex()
                    .items_center()
                    .occlude()
                    .opacity(slot_opacity)
                    .child(right),
            );
        }
        drag = drag
            .child(
                div()
                    .flex_none()
                    .w(px(double(keys::TITLE_BAR_MIN_DRAG_REGION_WIDTH))),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(double(keys::TITLE_BAR_RIGHT_PADDING_WIDTH))),
            );
        bar = bar.child(drag);

        if self.window_title_bar && draws_caption_buttons(window) {
            let controls = window.window_controls();
            let mut buttons = div().flex_none().h_full().flex().flex_row();
            if window.is_minimizable() && controls.minimize {
                buttons = buttons.child(caption_button(
                    (self.id.clone(), "minimize").into(),
                    Caption::Minimize,
                    deactivated,
                    &theme,
                    &button_colors,
                    window,
                    cx,
                ));
            }
            if window.is_resizable() && controls.maximize {
                let caption = if window.is_maximized() {
                    Caption::Restore
                } else {
                    Caption::Maximize
                };
                buttons = buttons.child(caption_button(
                    (self.id.clone(), "maximize").into(),
                    caption,
                    deactivated,
                    &theme,
                    &button_colors,
                    window,
                    cx,
                ));
            }
            buttons = buttons.child(caption_button(
                (self.id.clone(), "close").into(),
                Caption::Close,
                deactivated,
                &theme,
                &button_colors,
                window,
                cx,
            ));
            bar = bar.child(buttons);
        }
        bar
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_button_uses_the_system_red_in_every_theme() {
        let light = Theme::new(ThemeVariant::Light);
        let dark = Theme::new(ThemeVariant::Dark);
        let hover = |theme: &Theme| {
            caption_colors(theme, Caption::Close, CommonState::PointerOver, false).0
        };
        assert_eq!(hover(&light), hover(&dark));
        assert_eq!(hover(&light), Color::from_argb(0xFFC4_2B1C));
    }

    #[test]
    fn deactivated_caption_foreground() {
        let theme = Theme::new(ThemeVariant::Light);
        let (_, fg) = caption_colors(&theme, Caption::Minimize, CommonState::Normal, true);
        assert_eq!(
            fg,
            theme.color(keys::TITLE_BAR_DEACTIVATED_FOREGROUND_BRUSH)
        );
    }
}
