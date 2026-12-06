//! WinUI 3 custom `TitleBar` control (`48 epx` Standard / `32 epx` Compact).

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, Decorations, ElementId, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, Transformation, Window, WindowControlArea, div, px, size, svg, transparent_black,
};
use gpui_base::{A11yDisabledExt as _, LogicalStyledExt as _, TestSupportExt as _};
use gpui_winui_foundation::{
    Backdrop, ColorRole, Direction, ThemeMode, TypeRole, current_winui_strings,
    current_winui_theme, resolve_color_role, text_style,
};
use gpui_winui_icons::{IconName, SegoeGlyph};

use crate::support::{
    PointerState, animated_bg_fg, attach_pointer_tracking, focus_visual_overlay,
    render_chrome_glyph,
};

use super::{CaptionButtonAction, CaptionButtons, platform};

fn row_for_direction<T: Styled>(el: T, direction: Direction) -> T {
    let el = el.flex();
    match direction {
        Direction::Ltr => el.flex_row(),
        Direction::Rtl => el.flex_row_reverse(),
    }
}

/// Standard WinUI 3 tall title bar height (`48 epx`, recommended when hosting search/tabs).
pub const TITLE_BAR_STANDARD_HEIGHT: f32 = 48.0;
/// Compact WinUI 3 title bar height (`32 epx`).
pub const TITLE_BAR_COMPACT_HEIGHT: f32 = 32.0;
/// Default macOS traffic-light leading inset (`78 epx`).
pub const MACOS_TRAFFIC_LIGHT_INSET: f32 = 78.0;

/// Preset height mode for a WinUI 3 [`TitleBar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TitleBarHeight {
    /// Tall `48 epx` WinUI 3 title bar (hosts search box, tabs, or back button comfortably).
    #[default]
    Standard,
    /// Compact `32 epx` WinUI 3 title bar for simple or dense windows.
    Compact,
}

impl TitleBarHeight {
    /// Returns the logical height in effective pixels (`48.0` or `32.0`).
    pub const fn pixels(self) -> Pixels {
        match self {
            Self::Standard => px(TITLE_BAR_STANDARD_HEIGHT),
            Self::Compact => px(TITLE_BAR_COMPACT_HEIGHT),
        }
    }
}

type BackCallback = Rc<dyn Fn(&(), &mut Window, &mut App)>;
type PaneToggleCallback = Rc<dyn Fn(&(), &mut Window, &mut App)>;
type CaptionActionCallback = Rc<dyn Fn(&CaptionButtonAction, &mut Window, &mut App)>;

/// WinUI 3 custom window title bar (Windows App SDK 1.6+) integrating with Mica/MicaAlt
/// backdrops, drag regions, optional Back and NavigationView Pane Toggle buttons, `left_header`
/// and `right_header` custom content slots, app icon, title (`Caption`), subtitle, central custom
/// content slot, seamless `TabView` chrome integration mode, platform caption buttons, macOS
/// traffic-light insets, and Linux CSD/SSD routing.
///
/// Compiles cleanly with zero dependency on `gpui-winui-components`.
#[derive(IntoElement)]
pub struct TitleBar {
    id: ElementId,
    height: TitleBarHeight,
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    icon: Option<IconName>,
    custom_icon: Option<AnyElement>,
    left_header: Option<AnyElement>,
    content: Option<AnyElement>,
    content_max_width: Option<Pixels>,
    right_header: Option<AnyElement>,
    center_content: bool,
    tab_view_integration: bool,
    show_back_button: bool,
    back_disabled: bool,
    on_back: Option<BackCallback>,
    back_accessibility_label: Option<SharedString>,
    back_accessibility_id: Option<SharedString>,
    is_pane_toggle_button_visible: bool,
    is_pane_open: bool,
    pane_toggle_disabled: bool,
    on_pane_toggle_requested: Option<PaneToggleCallback>,
    pane_toggle_accessibility_label: Option<SharedString>,
    pane_toggle_accessibility_id: Option<SharedString>,
    show_caption_buttons: Option<bool>,
    preview_caption_buttons: bool,
    maximized_override: Option<bool>,
    on_caption_action: Option<CaptionActionCallback>,
    caption_label_prefix: Option<SharedString>,
    caption_id_prefix: Option<SharedString>,
    traffic_light_inset: Option<Pixels>,
    enable_drag_region: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
}

impl TitleBar {
    /// Creates a new WinUI 3 [`TitleBar`] with default `Standard` (`48 epx`) height.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            height: TitleBarHeight::Standard,
            title: None,
            subtitle: None,
            icon: None,
            custom_icon: None,
            left_header: None,
            content: None,
            content_max_width: None,
            right_header: None,
            center_content: false,
            tab_view_integration: false,
            show_back_button: false,
            back_disabled: false,
            on_back: None,
            back_accessibility_label: None,
            back_accessibility_id: None,
            is_pane_toggle_button_visible: false,
            is_pane_open: false,
            pane_toggle_disabled: false,
            on_pane_toggle_requested: None,
            pane_toggle_accessibility_label: None,
            pane_toggle_accessibility_id: None,
            show_caption_buttons: None,
            preview_caption_buttons: false,
            maximized_override: None,
            on_caption_action: None,
            caption_label_prefix: None,
            caption_id_prefix: None,
            traffic_light_inset: None,
            enable_drag_region: true,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Selects [`TitleBarHeight::Standard`] (`48 epx`) or [`TitleBarHeight::Compact`] (`32 epx`).
    pub fn height(mut self, height: TitleBarHeight) -> Self {
        self.height = height;
        self
    }

    /// Shorthand for `.height(TitleBarHeight::Compact)` (`32 epx`).
    pub fn compact(mut self) -> Self {
        self.height = TitleBarHeight::Compact;
        self
    }

    /// Sets the window title text rendered in WinUI `Caption` typography (`12/16`).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets an optional secondary subtitle beside the title in `TextFillSecondary`.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets a built-in Fluent [`IconName`] as the `16 × 16 epx` application icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self.custom_icon = None;
        self
    }

    /// Sets a custom element as the application icon slot.
    pub fn icon_element(mut self, icon: impl IntoElement) -> Self {
        self.custom_icon = Some(icon.into_any_element());
        self.icon = None;
        self
    }

    /// Hosts custom interactive content in the WinUI 3 `TitleBar.LeftHeader` slot (immediately
    /// after the optional Back and Pane Toggle buttons, before the title/identity cluster).
    pub fn left_header(mut self, content: impl IntoElement) -> Self {
        self.left_header = Some(content.into_any_element());
        self
    }

    /// Hosts custom interactive content (e.g. a search box or tab strip) inside the title bar.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Hosts custom interactive content in the WinUI 3 `TitleBar.RightHeader` slot (immediately
    /// before the trailing platform caption buttons, e.g. a `PersonPicture` or quick actions).
    pub fn right_header(mut self, content: impl IntoElement) -> Self {
        self.right_header = Some(content.into_any_element());
        self
    }

    /// Centers the custom content slot horizontally within the title bar (default: inline start).
    pub fn center_content(mut self, centered: bool) -> Self {
        self.center_content = centered;
        self
    }

    /// Constrains the maximum width of the custom content slot (e.g. `px(580.0)` for WinUI 3
    /// Gallery's centered search box).
    pub fn content_max_width(mut self, max_width: impl Into<Pixels>) -> Self {
        self.content_max_width = Some(max_width.into());
        self
    }

    /// Enables seamless WinUI 3 `TabView`-in-`TitleBar` chrome integration mode.
    ///
    /// When enabled:
    /// - Empty identity padding is omitted when no icon, title, or subtitle is set so tabs sit
    ///   flush against the leading edge (or `left_header` / Back / Pane Toggle buttons).
    /// - The content region aligns bottom-flush with the title bar bottom edge so active tab
    ///   chrome seamlessly connects to the tab body below.
    /// - A dedicated trailing drag grab strip (`>= 48 epx`) is preserved between the tab strip and
    ///   `right_header` / caption buttons so the window remains draggable even when tabs are wide.
    pub fn tab_view_integration(mut self, enabled: bool) -> Self {
        self.tab_view_integration = enabled;
        self
    }

    /// Convenience builder hosting a tab strip (e.g. `TabView` header) inside the title bar with
    /// [`Self::tab_view_integration`] enabled.
    pub fn tab_strip(mut self, strip: impl IntoElement) -> Self {
        self.tab_view_integration = true;
        self.content = Some(strip.into_any_element());
        self
    }

    /// Shows or hides the leading navigation Back button.
    pub fn show_back_button(mut self, show: bool) -> Self {
        self.show_back_button = show;
        self
    }

    /// Sets whether the leading Back button is disabled.
    pub fn back_disabled(mut self, disabled: bool) -> Self {
        self.back_disabled = disabled;
        self
    }

    /// Callback invoked when the leading Back button is clicked or activated via keyboard.
    pub fn on_back(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_back = Some(Rc::new(handler));
        self
    }

    /// Sets a custom Windows UIA accessible name for the leading Back button.
    pub fn back_accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.back_accessibility_label = Some(label.into());
        self
    }

    /// Sets a custom Windows UIA `AutomationId` for the leading Back button.
    pub fn back_accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.back_accessibility_id = Some(id.into());
        self
    }

    /// Shows or hides the WinUI 3 `TitleBar.IsPaneToggleButtonVisible` hamburger button
    /// (designed to pair with `NavigationView` when hosting its pane toggle in the title bar).
    pub fn is_pane_toggle_button_visible(mut self, visible: bool) -> Self {
        self.is_pane_toggle_button_visible = visible;
        self
    }

    /// Reflects the associated `NavigationView` pane open state for `aria_expanded` and the
    /// default localized accessible label (`WinUiStrings::close_navigation` vs `open_navigation`).
    pub fn is_pane_open(mut self, open: bool) -> Self {
        self.is_pane_open = open;
        self
    }

    /// Sets whether the pane toggle button is disabled.
    pub fn pane_toggle_disabled(mut self, disabled: bool) -> Self {
        self.pane_toggle_disabled = disabled;
        self
    }

    /// Callback invoked when the user activates the pane toggle button (WinUI 3
    /// `TitleBar.PaneToggleRequested`).
    pub fn on_pane_toggle_requested(
        mut self,
        handler: impl Fn(&(), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_pane_toggle_requested = Some(Rc::new(handler));
        self
    }

    /// Sets a custom Windows UIA accessible name for the pane toggle button.
    pub fn pane_toggle_accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.pane_toggle_accessibility_label = Some(label.into());
        self
    }

    /// Sets a custom Windows UIA `AutomationId` for the pane toggle button.
    pub fn pane_toggle_accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.pane_toggle_accessibility_id = Some(id.into());
        self
    }

    /// Explicitly shows or hides the trailing [`CaptionButtons`] cluster.
    ///
    /// When unset, automatically follows the platform (`true` on Windows, `false` on macOS,
    /// and `Decorations::Client` on Linux CSD vs `Decorations::Server` on Linux SSD).
    pub fn show_caption_buttons(mut self, show: bool) -> Self {
        self.show_caption_buttons = Some(show);
        self
    }

    /// Enables safe non-destructive caption button preview mode (for Gallery demos).
    pub fn preview_caption_buttons(mut self, preview: bool) -> Self {
        self.preview_caption_buttons = preview;
        self
    }

    /// Overrides the maximized icon state displayed in [`CaptionButtons`].
    pub fn maximized(mut self, maximized: bool) -> Self {
        self.maximized_override = Some(maximized);
        self
    }

    /// Intercepts caption button clicks with a custom [`CaptionButtonAction`] handler.
    pub fn on_caption_action(
        mut self,
        handler: impl Fn(&CaptionButtonAction, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_caption_action = Some(Rc::new(handler));
        self
    }

    /// Sets the accessible name prefix for embedded [`CaptionButtons`].
    pub fn caption_accessibility_label(mut self, prefix: impl Into<SharedString>) -> Self {
        self.caption_label_prefix = Some(prefix.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` prefix for embedded [`CaptionButtons`].
    pub fn caption_accessibility_id(mut self, prefix: impl Into<SharedString>) -> Self {
        self.caption_id_prefix = Some(prefix.into());
        self
    }

    /// Overrides the leading macOS traffic-light spacer width (defaults to `78 epx` on macOS when
    /// not fullscreen, and `0 epx` on Windows/Linux).
    pub fn traffic_light_inset(mut self, inset: impl Into<Pixels>) -> Self {
        self.traffic_light_inset = Some(inset.into());
        self
    }

    /// Enables or disables native `WindowControlArea::Drag` window dragging (disable for embedded previews).
    pub fn drag_region(mut self, enabled: bool) -> Self {
        self.enable_drag_region = enabled;
        self
    }

    /// Marks the title bar controls disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible label on the title bar landmark container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` on the title bar container.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

fn resolve_child_a11y_ids(
    base_id: Option<&SharedString>,
    back_override: Option<&SharedString>,
    pane_toggle_override: Option<&SharedString>,
    caption_prefix_override: Option<&SharedString>,
) -> (
    Option<SharedString>,
    Option<SharedString>,
    Option<SharedString>,
) {
    let derive = |suffix: &str| base_id.map(|base| SharedString::from(format!("{base}.{suffix}")));
    (
        back_override.cloned().or_else(|| derive("back")),
        pane_toggle_override
            .cloned()
            .or_else(|| derive("pane-toggle")),
        caption_prefix_override
            .cloned()
            .or_else(|| base_id.cloned()),
    )
}

fn should_show_caption_buttons(window: &Window) -> bool {
    if cfg!(target_os = "macos") {
        return false;
    }
    if cfg!(target_os = "windows") {
        return true;
    }
    matches!(window.window_decorations(), Decorations::Client { .. })
}

fn default_traffic_light_inset(window: &Window) -> Pixels {
    if cfg!(target_os = "macos") && !window.is_fullscreen() {
        px(MACOS_TRAFFIC_LIGHT_INSET)
    } else {
        px(0.0)
    }
}

impl RenderOnce for TitleBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let strings = current_winui_strings(window, cx);
        let height = self.height.pixels();
        let is_active = window.is_window_active();
        let direction = theme.layout.direction;
        let is_rtl = direction == Direction::Rtl;
        let is_hc = theme.mode() == ThemeMode::HighContrast;

        let backdrop = Backdrop::resolve_window(&theme, window);
        let bg = if backdrop.uses_native_dwm {
            transparent_black()
        } else {
            backdrop.fill
        };

        let title_fg = if !is_active {
            resolve_color_role(ColorRole::TextFillTertiary, &theme)
        } else {
            resolve_color_role(ColorRole::TextFillPrimary, &theme)
        };
        let subtitle_fg = if !is_active {
            resolve_color_role(ColorRole::TextFillTertiary, &theme)
        } else {
            resolve_color_role(ColorRole::TextFillSecondary, &theme)
        };

        let resolved_title = self.title.or_else(|| {
            if self.tab_view_integration {
                None
            } else {
                platform::read_native_window_title(window)
            }
        });

        let traffic_inset = self
            .traffic_light_inset
            .unwrap_or_else(|| default_traffic_light_inset(window));

        let show_captions = self
            .show_caption_buttons
            .unwrap_or_else(|| should_show_caption_buttons(window));

        let back_focus = window
            .use_keyed_state((self.id.clone(), "titlebar-back-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let pane_toggle_focus = window
            .use_keyed_state(
                (self.id.clone(), "titlebar-pane-toggle-focus"),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();

        // WinUI 3 TitleBar_themeresources.xaml: TitleBarBackButtonWidth /
        // TitleBarPaneToggleButtonWidth = 40, VerticalAlignment = Stretch, Margin = 2.
        let btn_w = px(40.0);
        let btn_h = (height - px(4.0)).max(px(24.0));

        let mut root = row_for_direction(
            div()
                .id(self.id.clone())
                .test_support()
                .w_full()
                .h(height)
                .items_center()
                .bg(bg)
                .text_color(title_fg)
                .flex_shrink_0(),
            direction,
        );

        if is_hc && !self.tab_view_integration {
            root = root
                .border_b_1()
                .border_color(resolve_color_role(ColorRole::ControlStrokeDefault, &theme));
        }

        if let Some(label) = self.accessibility_label {
            root = root.role(Role::Group).aria_label(label);
        }
        // Child automation ids derive from the title bar's own `AutomationId` so several title
        // bars on one surface (Gallery previews, multi-window shells) never expose duplicate
        // UIA twins for Back / Pane Toggle / caption buttons. Explicit overrides still win.
        let (back_a11y_id, pane_toggle_a11y_id, caption_a11y_prefix) = resolve_child_a11y_ids(
            self.accessibility_id.as_ref(),
            self.back_accessibility_id.as_ref(),
            self.pane_toggle_accessibility_id.as_ref(),
            self.caption_id_prefix.as_ref(),
        );
        if let Some(a11y_id) = self.accessibility_id {
            root = root.accessibility_id(a11y_id);
        }

        // macOS traffic-light spacer when applicable.
        if traffic_inset > px(0.0) {
            root = root.child(div().w(traffic_inset).h_full().flex_shrink_0());
        }

        // Leading back button.
        if self.show_back_button {
            let back_disabled = self.disabled || self.back_disabled;
            let back_id: ElementId = (self.id.clone(), "back").into();
            let focus_visible =
                !back_disabled && back_focus.is_focused(window) && window.last_input_was_keyboard();
            let pointer_state = PointerState::use_state(&back_id, window, cx);
            let (hovered, pressed) = PointerState::snapshot(&pointer_state, back_disabled, cx);
            let rest_fg = if back_disabled {
                resolve_color_role(ColorRole::TextFillDisabled, &theme)
            } else if !is_active {
                resolve_color_role(ColorRole::TextFillTertiary, &theme)
            } else {
                resolve_color_role(ColorRole::TextFillPrimary, &theme)
            };
            let hover_fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);
            let pressed_fg = resolve_color_role(ColorRole::TextFillSecondary, &theme);
            let disabled_fg = resolve_color_role(ColorRole::TextFillDisabled, &theme);
            let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
            let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);
            let disabled_bg = resolve_color_role(ColorRole::ControlFillDisabled, &theme);
            let (back_bg, back_fg) = animated_bg_fg(
                &back_id,
                (transparent_black(), rest_fg),
                (hover_bg, hover_fg),
                (active_bg, pressed_fg),
                (disabled_bg, disabled_fg),
                hovered,
                pressed,
                back_disabled,
                &theme,
                window,
                cx,
            );

            let back_label = self
                .back_accessibility_label
                .unwrap_or_else(|| SharedString::from(strings.back.as_ref().to_owned()));

            let back_icon = render_chrome_glyph(
                SegoeGlyph::BACK,
                IconName::Back,
                px(16.0),
                back_fg,
                direction,
                cx,
            );

            let mut back_btn = div()
                .id(back_id)
                .test_support()
                .relative()
                .role(Role::Button)
                .aria_label(back_label)
                .ms(px(4.0), cx)
                .w(btn_w)
                .h(btn_h)
                .rounded(px(4.0))
                .flex()
                .items_center()
                .justify_center()
                .bg(back_bg)
                .text_color(back_fg)
                .flex_shrink_0();

            if let Some(id) = back_a11y_id {
                back_btn = back_btn.accessibility_id(id);
            }

            if !back_disabled {
                let on_back_click = self.on_back.clone();
                let on_back_a11y = self.on_back.clone();
                let on_back_key = self.on_back;
                back_btn = attach_pointer_tracking(back_btn, pointer_state, false)
                    .track_focus(&back_focus)
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        if let Some(ref cb) = on_back_click {
                            cb(&(), window, cx);
                        }
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        if let Some(ref cb) = on_back_a11y {
                            cb(&(), window, cx);
                        }
                    })
                    .on_key_down(move |event, window, cx| {
                        if !event.keystroke.modifiers.modified()
                            && matches!(event.keystroke.key.as_str(), "enter" | "space")
                        {
                            cx.stop_propagation();
                            if let Some(ref cb) = on_back_key {
                                cb(&(), window, cx);
                            }
                        }
                    });
            }

            back_btn = back_btn.child(back_icon);

            if let Some(overlay) = focus_visual_overlay(focus_visible, px(4.0), &theme) {
                back_btn = back_btn.child(overlay);
            }

            root = root.child(back_btn.a11y_disabled(back_disabled));
        }

        // Leading NavigationView pane toggle button (WinUI 3 TitleBar.IsPaneToggleButtonVisible).
        if self.is_pane_toggle_button_visible {
            let pane_disabled = self.disabled || self.pane_toggle_disabled;
            let pane_id: ElementId = (self.id.clone(), "pane-toggle").into();
            let focus_visible = !pane_disabled
                && pane_toggle_focus.is_focused(window)
                && window.last_input_was_keyboard();
            let pointer_state = PointerState::use_state(&pane_id, window, cx);
            let (hovered, pressed) = PointerState::snapshot(&pointer_state, pane_disabled, cx);
            let rest_fg = if pane_disabled {
                resolve_color_role(ColorRole::TextFillDisabled, &theme)
            } else if !is_active {
                resolve_color_role(ColorRole::TextFillTertiary, &theme)
            } else {
                resolve_color_role(ColorRole::TextFillPrimary, &theme)
            };
            let hover_fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);
            let pressed_fg = resolve_color_role(ColorRole::TextFillSecondary, &theme);
            let disabled_fg = resolve_color_role(ColorRole::TextFillDisabled, &theme);
            let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
            let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);
            let disabled_bg = resolve_color_role(ColorRole::ControlFillDisabled, &theme);
            let (pane_bg, pane_fg) = animated_bg_fg(
                &pane_id,
                (transparent_black(), rest_fg),
                (hover_bg, hover_fg),
                (active_bg, pressed_fg),
                (disabled_bg, disabled_fg),
                hovered,
                pressed,
                pane_disabled,
                &theme,
                window,
                cx,
            );

            let pane_label = self.pane_toggle_accessibility_label.unwrap_or_else(|| {
                let s = if self.is_pane_open {
                    strings.close_navigation.as_ref()
                } else {
                    strings.open_navigation.as_ref()
                };
                SharedString::from(s.to_owned())
            });

            let pane_icon = render_chrome_glyph(
                SegoeGlyph::GLOBAL_NAV,
                IconName::Navigation,
                px(16.0),
                pane_fg,
                direction,
                cx,
            );

            let mut pane_btn = div()
                .id(pane_id)
                .test_support()
                .relative()
                .role(Role::Button)
                .aria_label(pane_label)
                .aria_expanded(self.is_pane_open)
                .ms(px(if self.show_back_button { 2.0 } else { 4.0 }), cx)
                .w(btn_w)
                .h(btn_h)
                .rounded(px(4.0))
                .flex()
                .items_center()
                .justify_center()
                .bg(pane_bg)
                .text_color(pane_fg)
                .flex_shrink_0();

            if let Some(id) = pane_toggle_a11y_id {
                pane_btn = pane_btn.accessibility_id(id);
            }

            if !pane_disabled {
                let is_pane_open = self.is_pane_open;
                let on_toggle_click = self.on_pane_toggle_requested.clone();
                let on_toggle_a11y = self.on_pane_toggle_requested.clone();
                let on_toggle_expand = self.on_pane_toggle_requested.clone();
                let on_toggle_collapse = self.on_pane_toggle_requested.clone();
                let on_toggle_key = self.on_pane_toggle_requested;
                pane_btn = attach_pointer_tracking(pane_btn, pointer_state, false)
                    .track_focus(&pane_toggle_focus)
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        if let Some(ref cb) = on_toggle_click {
                            cb(&(), window, cx);
                        }
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        if let Some(ref cb) = on_toggle_a11y {
                            cb(&(), window, cx);
                        }
                    })
                    .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                        if !is_pane_open && let Some(ref cb) = on_toggle_expand {
                            cb(&(), window, cx);
                        }
                    })
                    .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| {
                        if is_pane_open && let Some(ref cb) = on_toggle_collapse {
                            cb(&(), window, cx);
                        }
                    })
                    .on_key_down(move |event, window, cx| {
                        if !event.keystroke.modifiers.modified()
                            && matches!(event.keystroke.key.as_str(), "enter" | "space")
                        {
                            cx.stop_propagation();
                            if let Some(ref cb) = on_toggle_key {
                                cb(&(), window, cx);
                            }
                        }
                    });
            }

            pane_btn = pane_btn.child(pane_icon);

            if let Some(overlay) = focus_visual_overlay(focus_visible, px(4.0), &theme) {
                pane_btn = pane_btn.child(overlay);
            }

            root = root.child(pane_btn.a11y_disabled(pane_disabled));
        }

        // Optional WinUI 3 LeftHeader custom content slot (interactive, non-drag).
        let has_leading_controls = self.show_back_button || self.is_pane_toggle_button_visible;
        if let Some(left_header) = self.left_header {
            let left_slot = row_for_direction(
                div()
                    .id((self.id.clone(), "left-header"))
                    .test_support()
                    .h_full()
                    .items_center()
                    .gap(px(4.0))
                    .ps(px(if has_leading_controls { 4.0 } else { 8.0 }), cx)
                    .pe(px(4.0), cx)
                    .flex_shrink_0(),
                direction,
            )
            .child(left_header);
            root = root.child(left_slot);
        }

        // Leading icon + title + subtitle cluster (participates in drag region when enabled).
        let has_identity = self.custom_icon.is_some()
            || self.icon.is_some()
            || resolved_title.is_some()
            || self.subtitle.is_some();
        if has_identity || !self.tab_view_integration {
            let mut identity_cluster = row_for_direction(
                div()
                    .id((self.id.clone(), "identity"))
                    .test_support()
                    .items_center()
                    .gap(px(8.0))
                    .ps(px(if has_leading_controls { 8.0 } else { 16.0 }), cx)
                    .pe(px(12.0), cx)
                    .h_full()
                    // Title/subtitle truncate before the interactive slots lose space.
                    .flex_shrink(1.0)
                    .min_w_0()
                    .overflow_hidden(),
                direction,
            );

            if self.enable_drag_region {
                identity_cluster = identity_cluster.window_control_area(WindowControlArea::Drag);
            }

            if let Some(custom) = self.custom_icon {
                identity_cluster = identity_cluster.child(custom);
            } else if let Some(icon_name) = self.icon {
                let mut graphic = svg()
                    .data(icon_name.svg_bytes(false))
                    .size(px(16.0))
                    .flex_shrink_0()
                    .text_color(title_fg);
                if is_rtl && icon_name.default_mirror_in_rtl() {
                    graphic = graphic.with_transformation(Transformation::scale(size(-1.0, 1.0)));
                }
                identity_cluster = identity_cluster.child(graphic);
            }

            if let Some(title) = resolved_title {
                identity_cluster = identity_cluster.child(
                    text_style(div().truncate(), TypeRole::Caption, window, cx)
                        .text_color(title_fg)
                        .child(title),
                );
            }

            if let Some(subtitle) = self.subtitle {
                identity_cluster = identity_cluster.child(
                    text_style(div().truncate(), TypeRole::Caption, window, cx)
                        .text_color(subtitle_fg)
                        .child(subtitle),
                );
            }

            root = root.child(identity_cluster);
        }

        // Middle drag spacer + optional custom content slot (or seamless TabView strip).
        if self.tab_view_integration {
            let top_pad = if self.height == TitleBarHeight::Compact {
                px(2.0)
            } else {
                px(6.0)
            };
            let mut tab_region = row_for_direction(
                div()
                    .id((self.id.clone(), "drag-region"))
                    .test_support()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .items_end(),
                direction,
            );

            if let Some(content) = self.content {
                tab_region = tab_region.child(
                    div()
                        .id((self.id.clone(), "tab-strip-host"))
                        .test_support()
                        .h_full()
                        .pt(top_pad)
                        .flex()
                        .items_end()
                        .min_w_0()
                        .child(content),
                );
            }

            let mut drag_strip = div()
                .id((self.id.clone(), "tab-drag-strip"))
                .test_support()
                .flex_1()
                .min_w(px(48.0))
                .h_full();
            if self.enable_drag_region {
                drag_strip = drag_strip
                    .window_control_area(WindowControlArea::Drag)
                    .on_mouse_down(MouseButton::Left, |event, window, _cx| {
                        if event.click_count >= 2 {
                            platform::toggle_maximize_or_restore(window);
                        } else if cfg!(target_os = "linux") {
                            window.start_window_move();
                        }
                    })
                    .on_mouse_down(MouseButton::Right, |event, window, _cx| {
                        window.show_window_menu(event.position);
                    });
            }
            tab_region = tab_region.child(drag_strip);
            root = root.child(tab_region);
        } else {
            let mut middle = row_for_direction(
                div()
                    .id((self.id.clone(), "drag-region"))
                    .test_support()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .h_full()
                    .items_center()
                    .px(px(8.0)),
                direction,
            );

            if self.center_content {
                middle = middle.justify_center();
            }

            if self.enable_drag_region {
                middle = middle
                    .window_control_area(WindowControlArea::Drag)
                    .on_mouse_down(MouseButton::Left, |event, window, _cx| {
                        if event.click_count >= 2 {
                            platform::toggle_maximize_or_restore(window);
                        } else if cfg!(target_os = "linux") {
                            window.start_window_move();
                        }
                    })
                    .on_mouse_down(MouseButton::Right, |event, window, _cx| {
                        window.show_window_menu(event.position);
                    });
            }

            if let Some(content) = self.content {
                // The content host may shrink below the content's preferred width (e.g. a fixed
                // 360px or MaxWidth=580 search box) and clips it, so the content never paints
                // underneath the RightHeader or caption buttons in narrow windows.
                let mut content_host = div()
                    .id((self.id.clone(), "content"))
                    .test_support()
                    .flex()
                    .items_center()
                    .flex_shrink(1.0)
                    .min_w_0()
                    .max_w_full()
                    .h_full()
                    .overflow_hidden();
                if self.center_content {
                    content_host = content_host.w_full().justify_center();
                }
                if let Some(max_w) = self.content_max_width {
                    content_host = content_host.max_w(max_w);
                }
                middle = middle.child(content_host.child(content));
            }

            root = root.child(middle);
        }

        // Optional WinUI 3 RightHeader custom content slot (interactive, non-drag, before captions).
        if let Some(right_header) = self.right_header {
            let right_slot = row_for_direction(
                div()
                    .id((self.id.clone(), "right-header"))
                    .test_support()
                    .h_full()
                    .items_center()
                    .gap(px(4.0))
                    .px(px(8.0))
                    .flex_shrink_0(),
                direction,
            )
            .child(right_header);
            root = root.child(right_slot);
        }

        // Trailing caption buttons (Windows / Linux CSD / explicit override).
        if show_captions {
            let controls = window.window_controls();
            let mut captions = CaptionButtons::new((self.id.clone(), "caption-buttons"))
                .height(height)
                .show_minimize(self.preview_caption_buttons || controls.minimize)
                .show_maximize(self.preview_caption_buttons || controls.maximize)
                .show_close(true)
                .disabled(self.disabled)
                .preview_mode(self.preview_caption_buttons);

            if let Some(max) = self.maximized_override {
                captions = captions.maximized(max);
            }
            if let Some(handler) = self.on_caption_action {
                captions =
                    captions.on_action(move |action, window, cx| handler(action, window, cx));
            }
            if let Some(prefix) = self.caption_label_prefix {
                captions = captions.accessibility_label(prefix);
            }
            if let Some(prefix) = caption_a11y_prefix {
                captions = captions.accessibility_id(prefix);
            }

            root = root.child(captions);
        }

        root.a11y_disabled(self.disabled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn child_a11y_ids_derive_from_base_and_honor_overrides() {
        let base = SharedString::from("gallery.tb.std");
        let (back, pane, cap) = resolve_child_a11y_ids(Some(&base), None, None, None);
        assert_eq!(back.as_deref(), Some("gallery.tb.std.back"));
        assert_eq!(pane.as_deref(), Some("gallery.tb.std.pane-toggle"));
        assert_eq!(cap.as_deref(), Some("gallery.tb.std"));

        let custom_back = SharedString::from("custom.back");
        let custom_cap = SharedString::from("custom.cap");
        let (back2, pane2, cap2) =
            resolve_child_a11y_ids(Some(&base), Some(&custom_back), None, Some(&custom_cap));
        assert_eq!(back2.as_deref(), Some("custom.back"));
        assert_eq!(pane2.as_deref(), Some("gallery.tb.std.pane-toggle"));
        assert_eq!(cap2.as_deref(), Some("custom.cap"));

        let (b3, p3, c3) = resolve_child_a11y_ids(None, None, None, None);
        assert_eq!((b3, p3, c3), (None, None, None));
    }
}
