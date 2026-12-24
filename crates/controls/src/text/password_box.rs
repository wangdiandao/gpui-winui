//! `PasswordBox`.
//!
//! Port of `DefaultPasswordBoxStyle` in
//! `controls/dev/CommonStyles/PasswordBox_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). It shares the text
//! control template (see [`super::field`]); its helper button is the
//! `RevealButton` (`&#xF78D;`, `PasswordBoxIconFontSize`, `TextBoxInnerButtonMargin`,
//! `Width="30"`), shown in `ButtonVisible` while focused and not empty when
//! `PasswordRevealMode` is `Peek`. Holding the button reveals the password.
//!
//! The password is masked by `gpui-base`, which draws every character as `•`;
//! `PasswordChar` cannot be changed.

use std::rc::Rc;

use gpui::{App, ElementId, IntoElement, RenderOnce, SharedString, Window};
use gpui_base::input::{InputAccessibility, InputMode, InputState};
use gpui_winui_core::theme;
use gpui_winui_icons::Glyph;
use gpui_winui_theme::{keys, styles};

use super::field::{
    EditorHandlers, EditorHost, Field, FieldFont, FieldStyle, HelperButton, TextHandler,
    content_width, editor_focus, sync_flags, sync_text,
};
use crate::common::pointer::pointer_state;

/// The `RevealButton` glyph in the template (`Text="&#xF78D;"`).
const REVEAL_GLYPH: Glyph = Glyph::new('\u{F78D}');
/// `RevealButton` `Width="30"` in `DefaultPasswordBoxStyle`.
const REVEAL_BUTTON_WIDTH: f32 = 30.0;

/// `PasswordRevealMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PasswordRevealMode {
    /// `Peek`: a reveal button shows the password while held.
    #[default]
    Peek,
    /// `Hidden`: the password is always masked.
    Hidden,
    /// `Visible`: the password is shown.
    Visible,
}

/// A WinUI `PasswordBox`: a text box that hides its content. Accessibility tools never
/// receive the password.
///
/// ```
/// use gpui_winui_controls::text::PasswordBox;
///
/// let password = PasswordBox::new("password")
///     .header("Password")
///     .on_password_changed(|password, _, _| println!("{} characters", password.len()));
/// ```
#[derive(IntoElement)]
pub struct PasswordBox {
    id: ElementId,
    password: Option<SharedString>,
    header: Option<SharedString>,
    placeholder: Option<SharedString>,
    description: Option<SharedString>,
    disabled: bool,
    reveal_mode: PasswordRevealMode,
    width: Option<f32>,
    accessibility_label: Option<SharedString>,
    on_password_changed: Option<TextHandler>,
}

impl PasswordBox {
    /// Creates a password box. Its editing state is retained under `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            password: None,
            header: None,
            placeholder: None,
            description: None,
            disabled: false,
            reveal_mode: PasswordRevealMode::Peek,
            width: None,
            accessibility_label: None,
            on_password_changed: None,
        }
    }

    /// Sets `Password`. When set, the box shows this password on every render.
    pub fn password(mut self, password: impl Into<SharedString>) -> Self {
        self.password = Some(password.into());
        self
    }

    /// Sets `Header`.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets `PlaceholderText`.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Sets `Description`.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets `PasswordRevealMode`.
    pub fn reveal_mode(mut self, mode: PasswordRevealMode) -> Self {
        self.reveal_mode = mode;
        self
    }

    /// Sets `Width`.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Sets the accessible name (`AutomationProperties.Name`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Handles `PasswordChanged` for user edits, with the new password.
    pub fn on_password_changed(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_password_changed = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for PasswordBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let host =
            EditorHost::<InputMode>::get((self.id.clone(), "editor"), window, cx, |w, cx| {
                InputState::new(w, cx).masked(true)
            });
        let state = host.read(cx).state.clone();
        host.read(cx).set_handlers(EditorHandlers {
            changed: self.on_password_changed.clone(),
            ..EditorHandlers::default()
        });
        if let Some(password) = &self.password {
            sync_text(&state, password, window, cx);
        }
        sync_flags(&state, self.disabled, false, cx);
        let peeking = window.use_keyed_state((self.id.clone(), "peek"), cx, |_, _| false);
        let value = state.read(cx).value();
        let focus = editor_focus(&state, cx);
        let focused = focus.is_focused(window);
        let show_button = self.reveal_mode == PasswordRevealMode::Peek
            && focused
            && !self.disabled
            && !value.is_empty();
        if !show_button && *peeking.read(cx) {
            peeking.update(cx, |p, _| *p = false);
        }
        let masked = match self.reveal_mode {
            PasswordRevealMode::Visible => false,
            PasswordRevealMode::Hidden => true,
            PasswordRevealMode::Peek => !*peeking.read(cx),
        };
        if state.read(cx).presentation().is_masked() != masked {
            state.update(cx, |state, cx| state.set_masked(masked, window, cx));
        }

        let style = FieldStyle::new(
            &theme.control_style("PasswordBox", Some(styles::DEFAULT_PASSWORD_BOX_STYLE)),
            &theme,
        );
        let font = FieldFont::new(&theme, None, None, false);
        let shown: String = if masked {
            "\u{2022}".repeat(value.chars().count())
        } else {
            value.to_string()
        };
        let measured = if self.width.is_none() {
            content_width(&font, &shown, self.placeholder.as_ref(), window)
        } else {
            gpui::px(0.0)
        };
        let mut trailing = Vec::new();
        if show_button {
            let mut button = HelperButton::new(
                (self.id.clone(), "RevealButton"),
                REVEAL_GLYPH.char(),
                theme.double(keys::PASSWORD_BOX_ICON_FONT_SIZE) as f32,
            );
            button.margin = theme.thickness(keys::TEXT_BOX_INNER_BUTTON_MARGIN);
            button.width = Some(REVEAL_BUTTON_WIDTH);
            button.border_thickness = style.border_thickness;
            button.corner_radius = style.corner_radius;
            // RevealButton is a ToggleButton held down to peek: `CheckedPressed`
            // uses the `Pressed` colors.
            button.force_pressed = *peeking.read(cx);
            let press = peeking.clone();
            let release = peeking.clone();
            button.on_press = Some(Rc::new(move |_, cx| {
                press.update(cx, |p, cx| {
                    *p = true;
                    cx.notify();
                })
            }));
            button.on_release = Some(Rc::new(move |_, cx| {
                release.update(cx, |p, cx| {
                    *p = false;
                    cx.notify();
                })
            }));
            trailing.push(button.into_any_element());
        }

        let field = Field {
            id: self.id.clone(),
            style,
            font,
            header: self.header.clone(),
            header_margin: keys::PASSWORD_BOX_TOP_HEADER_MARGIN,
            description: self.description.clone(),
            placeholder: self.placeholder.clone(),
            show_placeholder: value.is_empty(),
            disabled: self.disabled,
            focused,
            pointer: pointer_state((self.id.clone(), "pointer"), window, cx),
            foreground: None,
            selection_highlight: None,
            width: self.width,
            min_width: None,
            height: None,
            content_width: measured,
            corner_radius: None,
            reserve_right: 0.0,
            trailing,
            overlays: Vec::new(),
        };
        let editor_style = field.editor_style(&theme, cx);
        let label = self
            .accessibility_label
            .clone()
            .or_else(|| self.header.clone());
        let placeholder = self.placeholder.clone();
        state.update(cx, |state, _| {
            state.set_editor_style(editor_style);
            state.set_accessibility(
                // `PasswordBoxAutomationPeer`: always a password, whose value is never
                // exposed, also while it is revealed on screen.
                InputAccessibility::new(Some(gpui::Role::PasswordInput))
                    .with_value_exposed(false)
                    .with_label(label)
                    .with_placeholder(placeholder),
            );
        });
        let entity_id = state.entity_id();
        field.render(
            state.into_any_element(),
            entity_id,
            focus,
            &theme,
            window,
            cx,
            |frame| frame,
        )
    }
}
