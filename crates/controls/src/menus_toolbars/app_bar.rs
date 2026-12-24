//! The template shared by `AppBarButton` and `AppBarToggleButton`.
//!
//! Port of `DefaultAppBarButtonStyle` (`controls/dev/CommonStyles/AppBarButton_themeresources.xaml`),
//! `DefaultAppBarToggleButtonStyle` (`AppBarToggleButton_themeresources.xaml`), and
//! `CommandBarFlyoutAppBarButtonStyle`/`CommandBarFlyoutAppBarToggleButtonStyle`
//! (`controls/dev/CommandBarFlyout/CommandBarFlyout_themeresources.xaml`), microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`. Both templates are a `Root` grid holding an
//! `AppBarButtonInnerBorder` (the chrome, inset by a margin that the
//! `ApplicationViewStates` change) and a `ContentRoot` grid with the icon
//! `Viewbox`, the `TextLabel` under or beside it, the `OverflowTextLabel` used in
//! a `CommandBar`'s overflow menu, the `KeyboardAcceleratorTextLabel`, and the
//! flyout chevron.

use std::{rc::Rc, time::Duration};

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Toggled, Window, canvas, div, px,
};
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::{BackgroundSizing, Chrome, hsla, inset},
    text::{TextSpec, TypeRamp},
    theme,
    visual_state::{CommonState, transition_color},
};
use gpui_winui_icons::Glyph;
use gpui_winui_theme::{Brush, Color, ResourceKey, Theme, Thickness, keys, styles};

use crate::common::{
    overlay::FlyoutHandle,
    pointer::{flyout_actions, keyboard_focused, pointer_state, retained_focus, track_pointer},
    style::StyleExt,
};

/// The `AppBarButtonInnerBorder`'s `BrushTransition`.
const BACKGROUND_TRANSITION: Duration = Duration::from_millis(83);
/// `Width` setter of the default styles.
const ITEM_WIDTH: f32 = 68.0;
/// `ContentViewbox` content size in `CommandBarFlyoutAppBarButtonStyle` (`Height="16"`)
/// and the `OverflowWith*MenuIcons` states (`Width="16" Height="16"`).
const MENU_ICON_SIZE: f32 = 16.0;
/// `CommandBarFlyoutAppBarButtonStyle`: `ContentRoot` `MinWidth="40"`, and the
/// `PrimaryItemsControl` `Height="40"` of the flyout's command bar.
const FLYOUT_ITEM_SIZE: f32 = 40.0;
/// `OverflowTextLabel` margins: `12,0,12,0`, `38,0,12,0` with toggle buttons,
/// `76,0,12,0` with toggle buttons and menu icons; `OverflowCheckGlyph` margin
/// `12,4,12,4`, `Width="14"`, `FontSize="16"`.
const OVERFLOW_TEXT_MARGIN: [f32; 3] = [12.0, 38.0, 76.0];
const OVERFLOW_CHECK_SIZE: f32 = 14.0;
const OVERFLOW_CHECK_FONT_SIZE: f32 = 16.0;
/// The same margins in the `CommandBarFlyout` styles (`12`, `39`, `67`), and its
/// `OverflowTextLabel` `Padding="0,6,0,7"` and `OverflowCheckGlyph` (`Margin="15,4,14,4"`, `FontSize="12"`).
const FLYOUT_OVERFLOW_TEXT_MARGIN: [f32; 3] = [12.0, 39.0, 67.0];
const FLYOUT_OVERFLOW_TEXT_PADDING: (f32, f32) = (6.0, 7.0);
const FLYOUT_OVERFLOW_CHECK_MARGIN: f32 = 15.0;
const FLYOUT_OVERFLOW_CHECK_FONT_SIZE: f32 = 12.0;
/// `KeyboardAcceleratorTextLabel` `Margin="24,0,12,0"`.
const ACCELERATOR_MARGIN: (f32, f32) = (24.0, 12.0);
/// `TextLabel` `FontSize="12"` in `DefaultAppBarToggleButtonStyle`.
const TOGGLE_LABEL_FONT_SIZE: f32 = 12.0;
/// `OverflowCheckGlyph` `Text="&#xE73E;"`.
const CHECK_GLYPH: Glyph = gpui_winui_icons::glyphs::CHECK_MARK;

/// The icon of an app bar button (`AppBarButton.Icon`).
pub enum AppBarIcon {
    /// A `SymbolIcon`/`FontIcon` glyph in the symbol font.
    Symbol(Glyph),
    /// A `FontIcon` with its own `FontFamily`.
    Font {
        /// `Glyph`.
        glyph: SharedString,
        /// `FontFamily`.
        family: SharedString,
    },
    /// Any element, such as a `BitmapIcon` image, scaled by the caller into the
    /// 16 px icon box.
    Element(AnyElement),
}

impl From<Glyph> for AppBarIcon {
    fn from(glyph: Glyph) -> Self {
        Self::Symbol(glyph)
    }
}

impl From<AnyElement> for AppBarIcon {
    fn from(element: AnyElement) -> Self {
        Self::Element(element)
    }
}

/// `CommandBar.DefaultLabelPosition`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CommandBarDefaultLabelPosition {
    /// Labels under the icons.
    #[default]
    Bottom,
    /// Labels to the right of the icons.
    Right,
    /// No labels.
    Collapsed,
}

/// Which visual state of the `ApplicationViewStates` group (and which style) an
/// item is drawn in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Presentation {
    /// `FullSize`: the label under the icon.
    #[default]
    FullSize,
    /// `Compact`: the label hidden (a closed compact `CommandBar`).
    Compact,
    /// `LabelOnRight`.
    LabelOnRight,
    /// `LabelCollapsed`.
    LabelCollapsed,
    /// `Overflow` and its `OverflowWith*` variants.
    Overflow {
        /// Some item of the menu is a toggle button.
        toggles: bool,
        /// Some item of the menu has an icon.
        icons: bool,
    },
    /// A primary command of a `CommandBarFlyout`.
    FlyoutPrimary,
    /// A secondary command of a `CommandBarFlyout`.
    FlyoutOverflow {
        /// Some item of the menu is a toggle button.
        toggles: bool,
        /// Some item of the menu has an icon.
        icons: bool,
    },
}

impl Presentation {
    fn in_flyout(self) -> bool {
        matches!(self, Self::FlyoutPrimary | Self::FlyoutOverflow { .. })
    }

    pub(crate) fn is_overflow(self) -> bool {
        matches!(self, Self::Overflow { .. } | Self::FlyoutOverflow { .. })
    }
}

pub(crate) type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Everything an item needs to render.
pub(crate) struct ItemSpec {
    pub id: ElementId,
    pub label: SharedString,
    pub icon: Option<AppBarIcon>,
    pub accelerator_text: Option<SharedString>,
    pub disabled: bool,
    /// `Some(IsChecked)` for a toggle button.
    pub checked: Option<bool>,
    /// `IsChecked` is null.
    pub indeterminate: bool,
    /// The flyout that a click opens.
    pub flyout: Option<FlyoutHandle>,
    /// The `FlyoutStates` `HasFlyout` chevron is shown.
    pub flyout_chevron: bool,
    pub focus: Option<FocusHandle>,
    pub tab_stop: bool,
    pub accessibility_label: Option<SharedString>,
    pub on_click: Option<ClickHandler>,
    pub presentation: Presentation,
}

fn index(state: CommonState) -> usize {
    match state {
        CommonState::Normal => 0,
        CommonState::PointerOver => 1,
        CommonState::Pressed => 2,
        CommonState::Disabled => 3,
    }
}

/// Resolved colors of one frame.
struct Colors {
    background: ResourceKey,
    sizing: BackgroundSizing,
    border: ResourceKey,
    content: ResourceKey,
    overflow_label: ResourceKey,
    check: ResourceKey,
    accelerator: ResourceKey,
    chevron: ResourceKey,
}

fn button_colors(flyout: bool, state: CommonState) -> Colors {
    use keys::*;
    let i = index(state);
    if flyout {
        let content = [
            COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_FOREGROUND,
            COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_FOREGROUND_POINTER_OVER,
            COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_FOREGROUND_PRESSED,
            COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_FOREGROUND_DISABLED,
        ][i];
        return Colors {
            background: [
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_BACKGROUND,
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_BACKGROUND_POINTER_OVER,
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_BACKGROUND_PRESSED,
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_BACKGROUND_DISABLED,
            ][i],
            sizing: BackgroundSizing::InnerBorderEdge,
            border: COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_BORDER_BRUSH,
            content,
            overflow_label: content,
            check: content,
            accelerator: [
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_KEYBOARD_TEXT_LABEL_FOREGROUND,
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_KEYBOARD_TEXT_LABEL_FOREGROUND_POINTER_OVER,
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_KEYBOARD_TEXT_LABEL_FOREGROUND_PRESSED,
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_FOREGROUND_DISABLED,
            ][i],
            chevron: [
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_SUB_ITEM_CHEVRON_FOREGROUND,
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_SUB_ITEM_CHEVRON_POINTER_OVER_FOREGROUND,
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_SUB_ITEM_CHEVRON_PRESSED_FOREGROUND,
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_SUB_ITEM_CHEVRON_DISABLED_FOREGROUND,
            ][i],
        };
    }
    let content = [
        APP_BAR_BUTTON_FOREGROUND,
        APP_BAR_BUTTON_FOREGROUND_POINTER_OVER,
        APP_BAR_BUTTON_FOREGROUND_PRESSED,
        APP_BAR_BUTTON_FOREGROUND_DISABLED,
    ][i];
    Colors {
        background: [
            APP_BAR_BUTTON_BACKGROUND,
            APP_BAR_BUTTON_BACKGROUND_POINTER_OVER,
            APP_BAR_BUTTON_BACKGROUND_PRESSED,
            APP_BAR_BUTTON_BACKGROUND_DISABLED,
        ][i],
        sizing: BackgroundSizing::InnerBorderEdge,
        border: [
            APP_BAR_BUTTON_BORDER_BRUSH,
            APP_BAR_BUTTON_BORDER_BRUSH_POINTER_OVER,
            APP_BAR_BUTTON_BORDER_BRUSH_PRESSED,
            APP_BAR_BUTTON_BORDER_BRUSH_DISABLED,
        ][i],
        content,
        overflow_label: content,
        check: content,
        accelerator: [
            APP_BAR_BUTTON_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND,
            APP_BAR_BUTTON_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND_POINTER_OVER,
            APP_BAR_BUTTON_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND_PRESSED,
            APP_BAR_BUTTON_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND_DISABLED,
        ][i],
        chevron: [
            APP_BAR_BUTTON_SUB_ITEM_CHEVRON_FOREGROUND,
            APP_BAR_BUTTON_SUB_ITEM_CHEVRON_FOREGROUND_POINTER_OVER,
            APP_BAR_BUTTON_SUB_ITEM_CHEVRON_FOREGROUND_PRESSED,
            APP_BAR_BUTTON_SUB_ITEM_CHEVRON_FOREGROUND_DISABLED,
        ][i],
    }
}

fn toggle_colors(flyout: bool, overflow: bool, checked: bool, state: CommonState) -> Colors {
    use keys::*;
    let i = index(state);
    if flyout {
        // `CommandBarFlyoutAppBarToggleButtonStyle` keeps the button colors and
        // fills the checked state with the accent.
        let mut colors = button_colors(true, state);
        if checked && !overflow {
            let content = [
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_FOREGROUND_CHECKED,
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_FOREGROUND_CHECKED_POINTER_OVER,
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_FOREGROUND_CHECKED_PRESSED,
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_FOREGROUND_CHECKED_DISABLED,
            ][i];
            colors.background = [
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_BACKGROUND_CHECKED,
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_BACKGROUND_CHECKED_POINTER_OVER,
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_BACKGROUND_CHECKED_PRESSED,
                COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_BACKGROUND_CHECKED_DISABLED,
            ][i];
            colors.content = content;
            colors.overflow_label = content;
        }
        return colors;
    }
    let unchecked_content = [
        APP_BAR_TOGGLE_BUTTON_FOREGROUND,
        APP_BAR_TOGGLE_BUTTON_FOREGROUND_POINTER_OVER,
        APP_BAR_TOGGLE_BUTTON_FOREGROUND_PRESSED,
        APP_BAR_TOGGLE_BUTTON_FOREGROUND_DISABLED,
    ][i];
    let unchecked_border = [
        APP_BAR_TOGGLE_BUTTON_BORDER_BRUSH,
        APP_BAR_TOGGLE_BUTTON_BORDER_BRUSH_POINTER_OVER,
        APP_BAR_TOGGLE_BUTTON_BORDER_BRUSH_PRESSED,
        APP_BAR_TOGGLE_BUTTON_BORDER_BRUSH_DISABLED,
    ][i];
    let unchecked_accelerator = [
        APP_BAR_TOGGLE_BUTTON_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND,
        APP_BAR_TOGGLE_BUTTON_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND_POINTER_OVER,
        APP_BAR_TOGGLE_BUTTON_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND_PRESSED,
        APP_BAR_TOGGLE_BUTTON_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND_DISABLED,
    ][i];
    let overflow_label = [
        APP_BAR_TOGGLE_BUTTON_FOREGROUND,
        APP_BAR_TOGGLE_BUTTON_OVERFLOW_LABEL_FOREGROUND_POINTER_OVER,
        APP_BAR_TOGGLE_BUTTON_OVERFLOW_LABEL_FOREGROUND_PRESSED,
        APP_BAR_TOGGLE_BUTTON_OVERFLOW_LABEL_FOREGROUND_DISABLED,
    ][i];
    if overflow && state != CommonState::Disabled {
        // `OverflowNormal`/`OverflowPointerOver`/`OverflowPressed` and their
        // `OverflowChecked*` counterparts.
        let (background, border, content, label, check) = match (checked, state) {
            (false, CommonState::Normal) => (
                APP_BAR_TOGGLE_BUTTON_BACKGROUND,
                APP_BAR_TOGGLE_BUTTON_BORDER_BRUSH,
                APP_BAR_TOGGLE_BUTTON_FOREGROUND,
                APP_BAR_TOGGLE_BUTTON_FOREGROUND,
                APP_BAR_TOGGLE_BUTTON_CHECK_GLYPH_FOREGROUND,
            ),
            (false, CommonState::PointerOver) => (
                APP_BAR_TOGGLE_BUTTON_BACKGROUND_HIGH_LIGHT_OVERLAY_POINTER_OVER,
                APP_BAR_TOGGLE_BUTTON_BORDER_BRUSH_POINTER_OVER,
                APP_BAR_TOGGLE_BUTTON_FOREGROUND_POINTER_OVER,
                APP_BAR_TOGGLE_BUTTON_OVERFLOW_LABEL_FOREGROUND_POINTER_OVER,
                APP_BAR_TOGGLE_BUTTON_CHECK_GLYPH_FOREGROUND_POINTER_OVER,
            ),
            (false, _) => (
                APP_BAR_TOGGLE_BUTTON_BACKGROUND_HIGH_LIGHT_OVERLAY_PRESSED,
                APP_BAR_TOGGLE_BUTTON_BORDER_BRUSH_PRESSED,
                APP_BAR_TOGGLE_BUTTON_FOREGROUND_PRESSED,
                APP_BAR_TOGGLE_BUTTON_OVERFLOW_LABEL_FOREGROUND_PRESSED,
                APP_BAR_TOGGLE_BUTTON_CHECK_GLYPH_FOREGROUND_PRESSED,
            ),
            (true, CommonState::Normal) => (
                APP_BAR_TOGGLE_BUTTON_BACKGROUND,
                APP_BAR_TOGGLE_BUTTON_BORDER_BRUSH_CHECKED,
                APP_BAR_TOGGLE_BUTTON_FOREGROUND,
                APP_BAR_TOGGLE_BUTTON_FOREGROUND,
                APP_BAR_TOGGLE_BUTTON_FOREGROUND,
            ),
            (true, CommonState::PointerOver) => (
                APP_BAR_TOGGLE_BUTTON_BACKGROUND_HIGH_LIGHT_OVERLAY_CHECKED_POINTER_OVER,
                APP_BAR_TOGGLE_BUTTON_BORDER_BRUSH,
                APP_BAR_TOGGLE_BUTTON_OVERFLOW_LABEL_FOREGROUND_CHECKED_POINTER_OVER,
                APP_BAR_TOGGLE_BUTTON_OVERFLOW_LABEL_FOREGROUND_CHECKED_POINTER_OVER,
                APP_BAR_TOGGLE_BUTTON_OVERFLOW_LABEL_FOREGROUND_CHECKED_POINTER_OVER,
            ),
            (true, _) => (
                APP_BAR_TOGGLE_BUTTON_BACKGROUND_HIGH_LIGHT_OVERLAY_CHECKED_PRESSED,
                APP_BAR_TOGGLE_BUTTON_BORDER_BRUSH_CHECKED_PRESSED,
                APP_BAR_TOGGLE_BUTTON_OVERFLOW_LABEL_FOREGROUND_CHECKED_PRESSED,
                APP_BAR_TOGGLE_BUTTON_OVERFLOW_LABEL_FOREGROUND_CHECKED_PRESSED,
                APP_BAR_TOGGLE_BUTTON_OVERFLOW_LABEL_FOREGROUND_CHECKED_PRESSED,
            ),
        };
        return Colors {
            background,
            sizing: BackgroundSizing::InnerBorderEdge,
            border,
            content,
            overflow_label: label,
            check,
            accelerator: unchecked_accelerator,
            chevron: content,
        };
    }
    if !checked {
        return Colors {
            background: [
                APP_BAR_TOGGLE_BUTTON_BACKGROUND,
                APP_BAR_TOGGLE_BUTTON_BACKGROUND_POINTER_OVER,
                APP_BAR_TOGGLE_BUTTON_BACKGROUND_PRESSED,
                APP_BAR_TOGGLE_BUTTON_BACKGROUND_DISABLED,
            ][i],
            sizing: BackgroundSizing::InnerBorderEdge,
            border: unchecked_border,
            content: unchecked_content,
            overflow_label,
            check: [
                APP_BAR_TOGGLE_BUTTON_CHECK_GLYPH_FOREGROUND,
                APP_BAR_TOGGLE_BUTTON_CHECK_GLYPH_FOREGROUND_POINTER_OVER,
                APP_BAR_TOGGLE_BUTTON_CHECK_GLYPH_FOREGROUND_PRESSED,
                APP_BAR_TOGGLE_BUTTON_CHECK_GLYPH_FOREGROUND_DISABLED,
            ][i],
            accelerator: unchecked_accelerator,
            chevron: unchecked_content,
        };
    }
    // `Checked*` states draw the background to the outer border edge.
    let content = [
        APP_BAR_TOGGLE_BUTTON_FOREGROUND_CHECKED,
        APP_BAR_TOGGLE_BUTTON_FOREGROUND_CHECKED_POINTER_OVER,
        APP_BAR_TOGGLE_BUTTON_FOREGROUND_CHECKED_PRESSED,
        APP_BAR_TOGGLE_BUTTON_FOREGROUND_CHECKED_DISABLED,
    ][i];
    Colors {
        background: [
            APP_BAR_TOGGLE_BUTTON_BACKGROUND_CHECKED,
            APP_BAR_TOGGLE_BUTTON_BACKGROUND_CHECKED_POINTER_OVER,
            APP_BAR_TOGGLE_BUTTON_BACKGROUND_CHECKED_PRESSED,
            APP_BAR_TOGGLE_BUTTON_BACKGROUND_CHECKED_DISABLED,
        ][i],
        sizing: BackgroundSizing::OuterBorderEdge,
        border: [
            APP_BAR_TOGGLE_BUTTON_BORDER_BRUSH_CHECKED,
            APP_BAR_TOGGLE_BUTTON_BORDER_BRUSH_CHECKED_POINTER_OVER,
            APP_BAR_TOGGLE_BUTTON_BORDER_BRUSH_CHECKED_PRESSED,
            APP_BAR_TOGGLE_BUTTON_BORDER_BRUSH_CHECKED_DISABLED,
        ][i],
        content,
        overflow_label: [
            APP_BAR_TOGGLE_BUTTON_FOREGROUND,
            APP_BAR_TOGGLE_BUTTON_OVERFLOW_LABEL_FOREGROUND_CHECKED_POINTER_OVER,
            APP_BAR_TOGGLE_BUTTON_OVERFLOW_LABEL_FOREGROUND_CHECKED_PRESSED,
            APP_BAR_TOGGLE_BUTTON_OVERFLOW_LABEL_FOREGROUND_CHECKED_DISABLED,
        ][i],
        check: [
            APP_BAR_TOGGLE_BUTTON_CHECK_GLYPH_FOREGROUND_CHECKED,
            APP_BAR_TOGGLE_BUTTON_CHECK_GLYPH_FOREGROUND_CHECKED_POINTER_OVER,
            APP_BAR_TOGGLE_BUTTON_CHECK_GLYPH_FOREGROUND_CHECKED_PRESSED,
            APP_BAR_TOGGLE_BUTTON_CHECK_GLYPH_FOREGROUND_CHECKED_DISABLED,
        ][i],
        accelerator: [
            APP_BAR_TOGGLE_BUTTON_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND_CHECKED,
            APP_BAR_TOGGLE_BUTTON_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND_CHECKED_POINTER_OVER,
            APP_BAR_TOGGLE_BUTTON_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND_CHECKED_PRESSED,
            APP_BAR_TOGGLE_BUTTON_KEYBOARD_ACCELERATOR_TEXT_FOREGROUND_CHECKED_DISABLED,
        ][i],
        chevron: content,
    }
}

/// The style an item resolves its setters from.
fn style(theme: &Theme, toggle: bool, flyout: bool) -> gpui_winui_theme::Style {
    match (toggle, flyout) {
        (false, false) => {
            theme.control_style("AppBarButton", Some(styles::DEFAULT_APP_BAR_BUTTON_STYLE))
        }
        (true, false) => theme.control_style(
            "AppBarToggleButton",
            Some(styles::DEFAULT_APP_BAR_TOGGLE_BUTTON_STYLE),
        ),
        (false, true) => theme.control_style(
            "AppBarButton",
            Some(styles::COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_STYLE),
        ),
        (true, true) => theme.control_style(
            "AppBarToggleButton",
            Some(styles::COMMAND_BAR_FLYOUT_APP_BAR_TOGGLE_BUTTON_STYLE),
        ),
    }
}

/// The `AppBarButtonInnerBorder` margin of a presentation.
pub(crate) fn inner_margin(theme: &Theme, presentation: Presentation) -> Thickness {
    match presentation {
        Presentation::Compact => theme.thickness(keys::APP_BAR_BUTTON_INNER_BORDER_COMPACT_MARGIN),
        Presentation::Overflow { .. } => {
            theme.thickness(keys::APP_BAR_BUTTON_INNER_BORDER_OVERFLOW_MARGIN)
        }
        Presentation::FlyoutPrimary | Presentation::FlyoutOverflow { .. } => {
            theme.thickness(keys::COMMAND_BAR_FLYOUT_APP_BAR_BUTTON_INNER_BORDER_MARGIN)
        }
        _ => theme.thickness(keys::APP_BAR_BUTTON_INNER_BORDER_MARGIN),
    }
}

fn text_div(spec: &TextSpec, color: Color, window: &Window) -> gpui::Div {
    div()
        .font(spec.font())
        .text_size(spec.size)
        .line_height(spec.line_height(window))
        .text_color(hsla(color))
}

fn icon_element(icon: AppBarIcon, theme: &Theme, size: f32, color: Color) -> AnyElement {
    let glyph = |text: SharedString, spec: TextSpec| {
        div()
            .flex()
            .items_center()
            .justify_center()
            .h(px(size))
            .font(spec.font())
            .text_size(spec.size)
            .line_height(px(size))
            .text_color(hsla(color))
            .child(text)
            .into_any_element()
    };
    match icon {
        AppBarIcon::Symbol(g) => glyph(g.char().to_string().into(), TextSpec::symbol(theme, size)),
        AppBarIcon::Font {
            glyph: text,
            family,
        } => glyph(text, TextSpec::new(&family, size, 400.0)),
        AppBarIcon::Element(element) => div()
            .flex()
            .items_center()
            .justify_center()
            .h(px(size))
            .child(element)
            .into_any_element(),
    }
}

/// Renders an `AppBarButton` or `AppBarToggleButton`.
pub(crate) fn render_item(spec: ItemSpec, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = theme(cx).clone();
    let presentation = spec.presentation;
    let flyout = presentation.in_flyout();
    let overflow = presentation.is_overflow();
    let toggle = spec.checked.is_some();
    let checked = spec.checked.unwrap_or(false);
    let style = style(&theme, toggle, flyout);

    let pointer = pointer_state((spec.id.clone(), "pointer"), window, cx);
    let focus = match spec.focus.clone() {
        Some(focus) => focus,
        None => retained_focus((spec.id.clone(), "focus"), window, cx),
    };
    let state = pointer.read(cx).common_state(spec.disabled);
    let colors = if toggle {
        toggle_colors(flyout, overflow, checked, state)
    } else {
        button_colors(flyout, state)
    };
    let background = match theme.brush(colors.background) {
        Brush::Solid(target) => Brush::Solid(transition_color(
            (spec.id.clone(), "background"),
            target,
            BACKGROUND_TRANSITION,
            window,
            cx,
        )),
        brush => brush,
    };
    let chrome = Chrome {
        background,
        background_sizing: colors.sizing,
        border_brush: theme.brush(colors.border),
        border_thickness: style.thickness("BorderThickness").unwrap_or_default(),
        corner_radius: style.corner_radius("CornerRadius").unwrap_or_default(),
    };
    let margin = inner_margin(&theme, presentation);
    let focus_margin = style
        .thickness("FocusVisualMargin")
        .unwrap_or(Thickness::uniform(-3.0));
    let show_focus = keyboard_focused(&focus, window);
    let radius = chrome.corner_radius;
    let focus_theme = theme.clone();
    let paint = canvas(
        |bounds, _, _| bounds,
        move |bounds, _, window, _| {
            let (inner, _) = inset(bounds, margin, Default::default());
            chrome.paint(inner, window);
            if show_focus {
                paint_focus_visual(inner, radius, focus_margin, &focus_theme, window);
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full();

    let content_color = theme.color(colors.content);
    let control_text = TextSpec::control(&theme);
    let label_size = if toggle {
        TOGGLE_LABEL_FONT_SIZE
    } else {
        theme.double(keys::APP_BAR_BUTTON_LABEL_FONT_SIZE) as f32
    };
    let label_text = control_text.clone().with_size(label_size);
    let icon_height = theme.double(keys::APP_BAR_BUTTON_CONTENT_HEIGHT) as f32;
    let label = spec.label.clone();

    let mut button = gpui_base::Button::new(spec.id.clone())
        .track_focus(&focus)
        .tab_stop(spec.tab_stop)
        .disabled(spec.disabled)
        .accessibility_label(
            spec.accessibility_label
                .clone()
                .unwrap_or_else(|| spec.label.clone()),
        );
    if overflow || flyout {
        button = button.role(gpui::Role::MenuItem);
    }
    if let Some(checked) = spec.checked {
        button = button.aria_toggled(if spec.indeterminate {
            Toggled::Mixed
        } else if checked {
            Toggled::True
        } else {
            Toggled::False
        });
    }
    if let Some(handle) = spec.flyout.clone() {
        button = button.aria_expanded(handle.is_open(cx));
        if !spec.disabled {
            button = flyout_actions(button, handle);
        }
    }
    if let Some(on_click) = spec.on_click.clone() {
        button = button.on_click(move |event, window, cx| on_click(event, window, cx));
    }
    let button = track_pointer(button, &pointer)
        .relative()
        .child(paint)
        .text_color(hsla(content_color));

    match presentation {
        Presentation::FullSize | Presentation::Compact | Presentation::LabelCollapsed => {
            let viewbox = theme.thickness(keys::APP_BAR_BUTTON_CONTENT_VIEWBOX_COLLAPSED_MARGIN);
            let min_height = if presentation == Presentation::LabelCollapsed {
                theme.double(keys::APP_BAR_THEME_COMPACT_HEIGHT)
            } else {
                theme.double(keys::APP_BAR_THEME_MIN_HEIGHT)
            } as f32;
            let label_margin = theme.thickness(if toggle {
                keys::APP_BAR_TOGGLE_BUTTON_TEXT_LABEL_MARGIN
            } else {
                keys::APP_BAR_BUTTON_TEXT_LABEL_MARGIN
            });
            let width = style.number("Width").map_or(ITEM_WIDTH, |w| w as f32);
            let mut column = div().flex().flex_col().items_center().w_full().child(
                div()
                    .mt(px(viewbox.top))
                    .mb(px(viewbox.bottom))
                    .h(px(icon_height))
                    .flex()
                    .justify_center()
                    .children(
                        spec.icon
                            .map(|icon| icon_element(icon, &theme, icon_height, content_color)),
                    ),
            );
            if presentation == Presentation::FullSize {
                // `TextWrapping="Wrap"` breaks only between words: a single word
                // wider than the button overflows it, centered.
                let text = text_div(&label_text, content_color, window)
                    .pl(px(label_margin.left))
                    .pr(px(label_margin.right))
                    .pb(px(label_margin.bottom))
                    .text_center();
                let text = if label.contains(char::is_whitespace) {
                    text.w_full().whitespace_normal()
                } else {
                    text.flex_none().whitespace_nowrap()
                };
                column = column.child(text.child(label));
            }
            let mut element = button
                .flex()
                .flex_col()
                .justify_start()
                .items_start()
                .flex_none()
                .w(px(width))
                .min_h(px(min_height))
                .child(column);
            if spec.flyout_chevron {
                let chevron = theme.thickness(keys::APP_BAR_BUTTON_SUB_ITEM_CHEVRON_MARGIN);
                let size = theme.double(keys::APP_BAR_BUTTON_SUB_ITEM_CHEVRON_FONT_SIZE) as f32;
                let glyph = flyout_glyph(&theme, keys::APP_BAR_BUTTON_FLYOUT_GLYPH);
                let spec = TextSpec::symbol(&theme, size);
                element = element.child(
                    text_div(&spec, theme.color(colors.chevron), window)
                        .absolute()
                        .top(px(chevron.top))
                        .right(px(chevron.right))
                        .child(glyph),
                );
            }
            element.into_any_element()
        }
        Presentation::LabelOnRight => {
            let viewbox = theme.thickness(keys::APP_BAR_BUTTON_CONTENT_VIEWBOX_MARGIN);
            let label_margin = theme.thickness(if toggle {
                keys::APP_BAR_TOGGLE_BUTTON_TEXT_LABEL_ON_RIGHT_MARGIN
            } else {
                keys::APP_BAR_BUTTON_TEXT_LABEL_ON_RIGHT_MARGIN
            });
            let min_height = theme.double(keys::APP_BAR_THEME_COMPACT_HEIGHT) as f32;
            button
                .flex()
                .flex_row()
                .items_start()
                .justify_start()
                .flex_none()
                .min_h(px(min_height))
                .child(
                    div()
                        .ml(px(viewbox.left))
                        .mt(px(viewbox.top))
                        .mr(px(viewbox.right))
                        .mb(px(viewbox.bottom))
                        .h(px(icon_height))
                        .min_w(px(icon_height))
                        .flex()
                        .justify_center()
                        .children(
                            spec.icon
                                .map(|icon| icon_element(icon, &theme, icon_height, content_color)),
                        ),
                )
                .child(
                    text_div(&label_text, content_color, window)
                        .ml(px(label_margin.left))
                        .mt(px(label_margin.top))
                        .mr(px(label_margin.right))
                        .mb(px(label_margin.bottom))
                        .whitespace_nowrap()
                        .child(label),
                )
                .into_any_element()
        }
        Presentation::FlyoutPrimary => button
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .min_w(px(FLYOUT_ITEM_SIZE))
            .h(px(FLYOUT_ITEM_SIZE))
            .children(
                spec.icon
                    .map(|icon| icon_element(icon, &theme, MENU_ICON_SIZE, content_color)),
            )
            .into_any_element(),
        Presentation::Overflow { toggles, icons }
        | Presentation::FlyoutOverflow { toggles, icons } => {
            let toggles = toggles || toggle;
            let margins = if flyout {
                FLYOUT_OVERFLOW_TEXT_MARGIN
            } else {
                OVERFLOW_TEXT_MARGIN
            };
            let show_icon = icons && spec.icon.is_some();
            let (icon_left, text_left) = match (toggles, icons) {
                (false, false) => (margins[0], margins[0]),
                (true, false) => (margins[0], margins[1]),
                (false, true) => (margins[0], margins[1]),
                (true, true) => (margins[1], margins[2]),
            };
            let (text, padding) = if flyout {
                (
                    TextSpec::ramp(&theme, TypeRamp::Body),
                    FLYOUT_OVERFLOW_TEXT_PADDING,
                )
            } else {
                let padding = theme.thickness(if toggle {
                    keys::APP_BAR_TOGGLE_BUTTON_OVERFLOW_TEXT_LABEL_PADDING
                } else {
                    keys::APP_BAR_BUTTON_OVERFLOW_TEXT_LABEL_PADDING
                });
                (control_text.clone(), (padding.top, padding.bottom))
            };
            let label_color = theme.color(colors.overflow_label);
            let mut row = button
                .flex()
                .flex_row()
                .items_center()
                .justify_start()
                .w_full()
                .min_w_0();
            if toggle {
                let (left, size) = if flyout {
                    (
                        FLYOUT_OVERFLOW_CHECK_MARGIN,
                        FLYOUT_OVERFLOW_CHECK_FONT_SIZE,
                    )
                } else {
                    (
                        theme
                            .thickness(keys::APP_BAR_TOGGLE_BUTTON_OVERFLOW_CHECK_MARGIN)
                            .left,
                        OVERFLOW_CHECK_FONT_SIZE,
                    )
                };
                let spec = TextSpec::symbol(&theme, size);
                row = row.child(
                    text_div(&spec, theme.color(colors.check), window)
                        .absolute()
                        .left(px(left))
                        .top_0()
                        .bottom_0()
                        .w(px(OVERFLOW_CHECK_SIZE))
                        .flex()
                        .items_center()
                        .opacity(if checked { 1.0 } else { 0.0 })
                        .child(CHECK_GLYPH.char().to_string()),
                );
            }
            if show_icon && let Some(icon) = spec.icon {
                row = row.child(
                    div()
                        .absolute()
                        .left(px(icon_left))
                        .top_0()
                        .bottom_0()
                        .w(px(MENU_ICON_SIZE))
                        .flex()
                        .items_center()
                        .child(icon_element(icon, &theme, MENU_ICON_SIZE, content_color)),
                );
            }
            row = row.child(
                text_div(&text, label_color, window)
                    .flex_1()
                    .min_w_0()
                    .ml(px(text_left))
                    .mr(px(OVERFLOW_TEXT_MARGIN[0]))
                    .pt(px(padding.0))
                    .pb(px(padding.1))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(label),
            );
            if let Some(accelerator) = spec.accelerator_text.clone() {
                let caption = TextSpec::ramp(&theme, TypeRamp::Caption);
                row = row.child(
                    text_div(&caption, theme.color(colors.accelerator), window)
                        .flex_none()
                        .ml(px(ACCELERATOR_MARGIN.0))
                        .mr(px(ACCELERATOR_MARGIN.1))
                        .child(accelerator),
                );
            }
            row.into_any_element()
        }
    }
}

/// Reads a glyph resource (`AppBarButtonFlyoutGlyph`), an `x:String`.
fn flyout_glyph(theme: &Theme, key: ResourceKey) -> SharedString {
    match theme.resolve(key) {
        gpui_winui_theme::ResourceValue::String(text) => SharedString::from(*text),
        _ => SharedString::default(),
    }
}
