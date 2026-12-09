//! Windows 11 caption button cluster (`Minimize`, `Maximize`/`Restore`, `Close`).

use std::rc::Rc;

use gpui::{
    AccessibleAction, App, ElementId, FocusHandle, Hsla, InteractiveElement, IntoElement,
    ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled,
    Window, WindowControlArea, div, px, rgb, transparent_black,
};
use gpui_base::{A11yDisabledExt as _, LogicalStyledExt as _, TestSupportExt as _};
use gpui_winui_foundation::{
    ColorRole, ThemeMode, current_winui_strings, current_winui_theme, resolve_color_role,
};
use gpui_winui_icons::{IconName, SegoeGlyph};

use crate::support::{
    PointerState, animated_bg_fg, attach_pointer_tracking, focus_visual_overlay,
    render_chrome_glyph,
};

use super::platform;

/// Windows 11 standard caption button width (`46 epx`).
pub const CAPTION_BUTTON_WIDTH: f32 = 46.0;

/// Authentic Windows 11 Close button hover fill (`#C42B1C`).
const WIN11_CLOSE_HOVER_RGB: u32 = 0xC42B1C;
/// Authentic Windows 11 Close button pressed fill (`#B2281B`).
const WIN11_CLOSE_PRESS_RGB: u32 = 0xB2281B;

/// Action triggered by one of the three Windows 11 [`CaptionButtons`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CaptionButtonAction {
    /// Minimize the window.
    Minimize,
    /// Maximize the window.
    Maximize,
    /// Restore a maximized window to normal bounds.
    Restore,
    /// Close the window.
    Close,
}

type CaptionCallback = Rc<dyn Fn(&(), &mut Window, &mut App)>;
type CaptionActionCallback = Rc<dyn Fn(&CaptionButtonAction, &mut Window, &mut App)>;
type InvokeCallback = Rc<dyn Fn(&mut Window, &mut App)>;

/// Windows 11 title bar caption buttons (`Minimize`, `Maximize`/`Restore`, `Close`).
///
/// Renders crisp `IconName::Window*` SVGs inside `46 epx`-wide buttons with authentic
/// Windows 11 `#C42B1C` red Close hover + white glyph styling.
///
/// By default, buttons invoke GPUI's native window actions (`window.minimize_window()`,
/// `window.zoom_window()` / Win32 `SC_RESTORE`, and `window.remove_window()` / Win32 `WM_CLOSE`).
/// Supply `.preview_mode(true)` or custom callbacks (`.on_action(...)`, `.on_minimize(...)`,
/// `.on_maximize_restore(...)`, `.on_close(...)`) for non-destructive Gallery previews or custom
/// close-confirmation flows.
#[derive(IntoElement)]
pub struct CaptionButtons {
    id: ElementId,
    height: Pixels,
    show_minimize: bool,
    show_maximize: bool,
    show_close: bool,
    maximized_override: Option<bool>,
    inactive_override: Option<bool>,
    disabled: bool,
    preview_mode: bool,
    accessibility_id_prefix: Option<SharedString>,
    accessibility_label_prefix: Option<SharedString>,
    on_minimize: Option<CaptionCallback>,
    on_maximize_restore: Option<CaptionCallback>,
    on_close: Option<CaptionCallback>,
    on_action: Option<CaptionActionCallback>,
}

impl CaptionButtons {
    /// Creates a standard Windows 11 caption button cluster with default `32 epx` height.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            height: px(32.0),
            show_minimize: true,
            show_maximize: true,
            show_close: true,
            maximized_override: None,
            inactive_override: None,
            disabled: false,
            preview_mode: false,
            accessibility_id_prefix: None,
            accessibility_label_prefix: None,
            on_minimize: None,
            on_maximize_restore: None,
            on_close: None,
            on_action: None,
        }
    }

    /// Sets the caption button strip height (typically matches `TitleBar` height: `32` or `48 epx`).
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = height.into();
        self
    }

    /// Controls whether the Minimize button is shown.
    pub fn show_minimize(mut self, show: bool) -> Self {
        self.show_minimize = show;
        self
    }

    /// Controls whether the Maximize/Restore button is shown.
    pub fn show_maximize(mut self, show: bool) -> Self {
        self.show_maximize = show;
        self
    }

    /// Controls whether the Close button is shown.
    pub fn show_close(mut self, show: bool) -> Self {
        self.show_close = show;
        self
    }

    /// Overrides the maximized state used to toggle between [`IconName::WindowMaximize`] and
    /// [`IconName::WindowRestore`]. Defaults to `window.is_maximized()`.
    pub fn maximized(mut self, maximized: bool) -> Self {
        self.maximized_override = Some(maximized);
        self
    }

    /// Overrides whether glyphs render in the dimmed inactive-window style.
    pub fn inactive(mut self, inactive: bool) -> Self {
        self.inactive_override = Some(inactive);
        self
    }

    /// Disables all caption buttons and marks them disabled in Windows UIA.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Enables safe non-destructive preview mode (disables native `WindowControlArea` hit testing
    /// and skips closing/minimizing the real OS window when clicked).
    pub fn preview_mode(mut self, preview: bool) -> Self {
        self.preview_mode = preview;
        self
    }

    /// Sets a prefix for the Windows UIA `AutomationId` of the group and each button
    /// (`<prefix>.minimize`, `<prefix>.maximize`, `<prefix>.close`).
    pub fn accessibility_id(mut self, prefix: impl Into<SharedString>) -> Self {
        self.accessibility_id_prefix = Some(prefix.into());
        self
    }

    /// Sets an accessible name prefix (e.g. `"Standard TitleBar"`) so preview clusters in a page
    /// never collide with each other or with real window chrome in Windows UIA.
    pub fn accessibility_label(mut self, prefix: impl Into<SharedString>) -> Self {
        self.accessibility_label_prefix = Some(prefix.into());
        self
    }

    /// Custom handler for the Minimize button (replaces default `window.minimize_window()`).
    pub fn on_minimize(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_minimize = Some(Rc::new(handler));
        self
    }

    /// Custom handler for the Maximize/Restore button (replaces default zoom/restore).
    pub fn on_maximize_restore(
        mut self,
        handler: impl Fn(&(), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_maximize_restore = Some(Rc::new(handler));
        self
    }

    /// Custom handler for the Close button (replaces default close).
    pub fn on_close(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Unified callback invoked for every caption button click with its [`CaptionButtonAction`].
    pub fn on_action(
        mut self,
        handler: impl Fn(&CaptionButtonAction, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_action = Some(Rc::new(handler));
        self
    }
}

fn caption_glyph_for(action: CaptionButtonAction) -> char {
    match action {
        CaptionButtonAction::Minimize => SegoeGlyph::CHROME_MINIMIZE,
        CaptionButtonAction::Maximize => SegoeGlyph::CHROME_MAXIMIZE,
        CaptionButtonAction::Restore => SegoeGlyph::CHROME_RESTORE,
        CaptionButtonAction::Close => SegoeGlyph::CHROME_CLOSE,
    }
}

#[allow(clippy::too_many_arguments)]
fn render_caption_button(
    button_id: ElementId,
    icon: IconName,
    label: SharedString,
    a11y_id: Option<SharedString>,
    height: Pixels,
    is_close: bool,
    disabled: bool,
    inactive: bool,
    control_area: Option<WindowControlArea>,
    focus_handle: FocusHandle,
    action: CaptionButtonAction,
    on_press: Option<CaptionCallback>,
    on_action: Option<CaptionActionCallback>,
    preview_mode: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let theme = current_winui_theme(window, cx);
    let direction = theme.layout.direction;
    let is_hc = theme.mode() == ThemeMode::HighContrast;
    let focus_visible =
        !disabled && focus_handle.is_focused(window) && window.last_input_was_keyboard();

    let pointer_state = PointerState::use_state(&button_id, window, cx);
    let (hovered, pressed) = PointerState::snapshot(&pointer_state, disabled, cx);

    let rest_fg = if disabled {
        resolve_color_role(ColorRole::TextFillDisabled, &theme)
    } else if inactive {
        resolve_color_role(ColorRole::TextFillTertiary, &theme)
    } else {
        resolve_color_role(ColorRole::TextFillPrimary, &theme)
    };

    let (hover_bg, active_bg, hover_fg, press_fg): (Hsla, Hsla, Hsla, Hsla) = if disabled {
        (transparent_black(), transparent_black(), rest_fg, rest_fg)
    } else if is_close {
        if is_hc {
            let hc_bg = resolve_color_role(ColorRole::AccentFillDefault, &theme);
            let hc_fg = resolve_color_role(ColorRole::TextOnAccentFillPrimary, &theme);
            (hc_bg, hc_bg, hc_fg, hc_fg)
        } else {
            (
                rgb(WIN11_CLOSE_HOVER_RGB).into(),
                rgb(WIN11_CLOSE_PRESS_RGB).into(),
                gpui::white(),
                gpui::white().opacity(0.7),
            )
        }
    } else if is_hc {
        let hc_bg = resolve_color_role(ColorRole::AccentFillDefault, &theme);
        let hc_fg = resolve_color_role(ColorRole::TextOnAccentFillPrimary, &theme);
        (hc_bg, hc_bg, hc_fg, hc_fg)
    } else {
        (
            resolve_color_role(ColorRole::SubtleFillSecondary, &theme),
            resolve_color_role(ColorRole::SubtleFillTertiary, &theme),
            resolve_color_role(ColorRole::TextFillPrimary, &theme),
            resolve_color_role(ColorRole::TextFillSecondary, &theme),
        )
    };

    let (bg, fg) = animated_bg_fg(
        &button_id,
        (transparent_black(), rest_fg),
        (hover_bg, hover_fg),
        (active_bg, press_fg),
        (transparent_black(), rest_fg),
        hovered,
        pressed,
        disabled,
        &theme,
        window,
        cx,
    );

    let invoke: InvokeCallback = Rc::new(move |window, cx| {
        if disabled {
            return;
        }
        if let Some(ref cb) = on_action {
            cb(&action, window, cx);
        }
        if let Some(ref cb) = on_press {
            cb(&(), window, cx);
            return;
        }
        if preview_mode || on_action.is_some() {
            return;
        }
        match action {
            CaptionButtonAction::Minimize => window.minimize_window(),
            CaptionButtonAction::Maximize | CaptionButtonAction::Restore => {
                platform::toggle_maximize_or_restore(window);
            }
            CaptionButtonAction::Close => platform::close_window(window),
        }
    });

    let invoke_click = invoke.clone();
    let invoke_a11y = invoke.clone();
    let invoke_key = invoke;

    let mut button = div()
        .id(button_id)
        .test_support()
        .relative()
        .role(Role::Button)
        .aria_label(label)
        .w(px(CAPTION_BUTTON_WIDTH))
        .h(height)
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(bg)
        .text_color(fg);

    if let Some(id) = a11y_id {
        button = button.accessibility_id(id);
    }

    if let Some(area) = control_area
        && !disabled
    {
        button = button.window_control_area(area);
    }

    if !disabled {
        button = attach_pointer_tracking(button, pointer_state, false)
            .track_focus(&focus_handle)
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                invoke_click(window, cx);
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                invoke_a11y(window, cx);
            })
            .on_key_down(move |event, window, cx| {
                if !event.keystroke.modifiers.modified()
                    && matches!(event.keystroke.key.as_str(), "enter" | "space")
                {
                    cx.stop_propagation();
                    invoke_key(window, cx);
                }
            });
    }

    button = button.child(render_chrome_glyph(
        caption_glyph_for(action),
        icon,
        px(10.0),
        fg,
        direction,
        cx,
    ));

    if let Some(overlay) = focus_visual_overlay(focus_visible, px(2.0), &theme) {
        button = button.child(overlay);
    }

    button.a11y_disabled(disabled)
}

impl RenderOnce for CaptionButtons {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let strings = current_winui_strings(window, cx);
        let maximized = self
            .maximized_override
            .unwrap_or_else(|| window.is_maximized());
        let inactive = self
            .inactive_override
            .unwrap_or_else(|| !window.is_window_active());
        let use_native_areas = !self.preview_mode
            && self.on_action.is_none()
            && self.on_minimize.is_none()
            && self.on_maximize_restore.is_none()
            && self.on_close.is_none();

        let make_label = |base: &str| -> SharedString {
            match &self.accessibility_label_prefix {
                Some(prefix) => SharedString::from(format!("{prefix} {base}")),
                None => SharedString::from(base.to_owned()),
            }
        };
        let make_a11y_id = |suffix: &str| -> Option<SharedString> {
            self.accessibility_id_prefix
                .as_ref()
                .map(|prefix| SharedString::from(format!("{prefix}.{suffix}")))
        };

        let min_focus = window
            .use_keyed_state((self.id.clone(), "caption-min-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let max_focus = window
            .use_keyed_state((self.id.clone(), "caption-max-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let close_focus = window
            .use_keyed_state((self.id.clone(), "caption-close-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();

        let mut container = div()
            .id(self.id.clone())
            .test_support()
            .flex_row_dir(cx)
            .items_stretch()
            .h(self.height)
            .flex_shrink_0();

        if self.show_minimize {
            container = container.child(render_caption_button(
                (self.id.clone(), "minimize").into(),
                IconName::WindowMinimize,
                make_label(strings.minimize.as_ref()),
                make_a11y_id("minimize"),
                self.height,
                false,
                self.disabled,
                inactive,
                use_native_areas.then_some(WindowControlArea::Min),
                min_focus,
                CaptionButtonAction::Minimize,
                self.on_minimize,
                self.on_action.clone(),
                self.preview_mode,
                window,
                cx,
            ));
        }

        if self.show_maximize {
            let (icon, label_base, action) = if maximized {
                (
                    IconName::WindowRestore,
                    strings.restore.as_ref(),
                    CaptionButtonAction::Restore,
                )
            } else {
                (
                    IconName::WindowMaximize,
                    strings.maximize.as_ref(),
                    CaptionButtonAction::Maximize,
                )
            };
            container = container.child(render_caption_button(
                (self.id.clone(), "maximize").into(),
                icon,
                make_label(label_base),
                make_a11y_id("maximize"),
                self.height,
                false,
                self.disabled,
                inactive,
                use_native_areas.then_some(WindowControlArea::Max),
                max_focus,
                action,
                self.on_maximize_restore,
                self.on_action.clone(),
                self.preview_mode,
                window,
                cx,
            ));
        }

        if self.show_close {
            container = container.child(render_caption_button(
                (self.id.clone(), "close").into(),
                IconName::WindowClose,
                make_label(strings.close.as_ref()),
                make_a11y_id("close"),
                self.height,
                true,
                self.disabled,
                inactive,
                use_native_areas.then_some(WindowControlArea::Close),
                close_focus,
                CaptionButtonAction::Close,
                self.on_close,
                self.on_action,
                self.preview_mode,
                window,
                cx,
            ));
        }

        container
    }
}
