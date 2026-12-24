//! `NumberBox`.
//!
//! Port of `controls/dev/NumberBox/NumberBox.xaml` and the behavior of
//! `NumberBox.cpp`/`NumberBoxParser.cpp` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`). The `InputBox` uses `NumberBoxTextBoxStyle`
//! (the text control template, see [`super::field`]). `SpinButtonPlacementMode`
//! `Inline` shows `UpSpinButton`/`DownSpinButton` (`NumberBoxSpinButtonStyle`) and
//! reserves the `SpinButtonsColumn` (`Width="72"`); `Compact` shows the
//! `PopupIndicator` and opens `UpDownPopup` while focused.
//!
//! The value is validated when focus leaves, on Enter, and before stepping; Up/Down
//! step by `SmallChange`, PageUp/PageDown by `LargeChange`, and so does the mouse
//! wheel while focused. Escape restores the text of the current value.

use std::{rc::Rc, time::Duration};

use gpui::{
    App, Bounds, ElementId, Entity, InteractiveElement, IntoElement, ParentElement, Pixels,
    RenderOnce, ScrollEvent, SharedString, Styled, Task, Window, anchored, canvas, deferred, div,
    point, px,
};
use gpui_base::input::{
    Escape, InputAccessibility, InputMode, InputState, MoveDown, MovePageDown, MovePageUp, MoveUp,
};
use gpui_winui_core::{
    paint::{BackgroundSizing, Chrome, hsla},
    text::TextSpec,
    theme,
};
use gpui_winui_icons::Glyph;
use gpui_winui_theme::{Thickness, keys, styles};

use super::field::{
    EditorHandlers, EditorHost, Field, FieldFont, FieldStyle, HelperButton, HelperColors,
    PressHandler, content_width, editor_focus, sync_flags,
};
use crate::common::pointer::pointer_state;

/// `UpSpinButton`/`PopupUpSpinButton` `Content="&#xE70E;"`.
const UP_GLYPH: Glyph = Glyph::new('\u{E70E}');
/// `DownSpinButton`/`PopupDownSpinButton` `Content="&#xE70D;"`.
const DOWN_GLYPH: Glyph = Glyph::new('\u{E70D}');
/// `PopupIndicator` `Text="&#xEC8F;"`.
const POPUP_INDICATOR_GLYPH: Glyph = Glyph::new('\u{EC8F}');
/// `SpinButtonsColumn` `Width="72"` in `NumberBoxTextBoxStyle`'s `SpinButtonsVisible`.
const SPIN_BUTTONS_COLUMN: f32 = 72.0;
/// `NumberBoxSpinButtonStyle`: `MinWidth="32"`, `FontSize="12"`.
const SPIN_BUTTON_MIN_WIDTH: f32 = 32.0;
const SPIN_BUTTON_FONT_SIZE: f32 = 12.0;
/// `UpSpinButton` `Margin="4"`, `DownSpinButton` `Margin="0,4,4,4"`.
const UP_SPIN_MARGIN: Thickness = Thickness::uniform(4.0);
const DOWN_SPIN_MARGIN: Thickness = Thickness::new(0.0, 4.0, 4.0, 4.0);
/// `NumberBoxPopupSpinButtonStyle`: `Width="36"`, `Height="36"`, `FontSize="16"`;
/// `PopupUpSpinButton` `Margin="0,0,0,4"`; `PopupContentRoot` `Padding="6"`.
const POPUP_SPIN_SIZE: f32 = 36.0;
const POPUP_SPIN_FONT_SIZE: f32 = 16.0;
const POPUP_SPIN_GAP: f32 = 4.0;
const POPUP_PADDING: f32 = 6.0;
/// `PopupIndicator` `FontSize="12"`.
const POPUP_INDICATOR_FONT_SIZE: f32 = 12.0;
/// `RepeatButton.Delay` and `RepeatButton.Interval` defaults.
const REPEAT_DELAY: Duration = Duration::from_millis(250);
const REPEAT_INTERVAL: Duration = Duration::from_millis(33);
/// `m_displayRounder.SignificantDigits(10)` in `NumberBox::OnApplyTemplate`.
const DISPLAY_SIGNIFICANT_DIGITS: usize = 10;

/// `NumberBoxSpinButtonPlacementMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SpinButtonPlacement {
    /// `Hidden`.
    #[default]
    Hidden,
    /// `Compact`: a popup with spin buttons while focused.
    Compact,
    /// `Inline`: spin buttons inside the box.
    Inline,
}

/// `NumberBoxValidationMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ValidationMode {
    /// `InvalidInputOverwritten`: invalid text is replaced by the current value and
    /// values are coerced into `Minimum..=Maximum`.
    #[default]
    InvalidInputOverwritten,
    /// `Disabled`: no coercion.
    Disabled,
}

/// A `DecimalFormatter` with an optional `IncrementNumberRounder`
/// (`RoundingAlgorithm.RoundHalfUp`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecimalFormatter {
    /// `IntegerDigits`: the minimum number of integer digits.
    pub integer_digits: usize,
    /// `FractionDigits`: the minimum number of fraction digits.
    pub fraction_digits: usize,
    /// `IncrementNumberRounder.Increment`.
    pub increment: Option<f64>,
}

impl Default for DecimalFormatter {
    /// `NumberBox::GetRegionalSettingsAwareDecimalFormatter`: `IntegerDigits(1)`,
    /// `FractionDigits(0)`.
    fn default() -> Self {
        Self {
            integer_digits: 1,
            fraction_digits: 0,
            increment: None,
        }
    }
}

impl DecimalFormatter {
    /// Formats `value` (already rounded for display).
    pub fn format(&self, value: f64) -> String {
        let value = match self.increment {
            Some(increment) if increment > 0.0 => round_half_up(value / increment) * increment,
            _ => value,
        };
        let value = round_significant(value, DISPLAY_SIGNIFICANT_DIGITS);
        let mut text = format!("{}", value.abs());
        let (int, frac) = match text.split_once('.') {
            Some((int, frac)) => (int.to_owned(), frac.to_owned()),
            None => (text.clone(), String::new()),
        };
        let int = format!("{int:0>width$}", width = self.integer_digits.max(1));
        let mut frac = frac;
        while frac.len() < self.fraction_digits {
            frac.push('0');
        }
        text = if frac.is_empty() {
            int
        } else {
            format!("{int}.{frac}")
        };
        if value < 0.0 {
            format!("-{text}")
        } else {
            text
        }
    }

    /// `INumberParser.ParseDouble`.
    pub fn parse(&self, text: &str) -> Option<f64> {
        let text = text.trim();
        if text.is_empty() || text.chars().any(|c| c.is_alphabetic()) {
            return None;
        }
        text.replace(',', "")
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
    }
}

fn round_half_up(value: f64) -> f64 {
    (value + 0.5).floor()
}

fn round_significant(value: f64, digits: usize) -> f64 {
    if value == 0.0 || !value.is_finite() {
        return value;
    }
    format!("{:.*e}", digits - 1, value)
        .parse()
        .unwrap_or(value)
}

/// `NumberBoxParser::Compute`: evaluates `+ - * / ^` and parentheses. Returns `None`
/// for a malformed expression and NaN for division by zero.
fn evaluate_expression(expression: &str, parser: &DecimalFormatter) -> Option<f64> {
    #[derive(Clone, Copy, PartialEq)]
    enum Token {
        Number(f64),
        Operator(char),
        Paren(char),
    }
    // GetTokens.
    let chars: Vec<char> = expression.chars().collect();
    let mut tokens = Vec::new();
    let mut expect_number = true;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c != ' ' {
            if expect_number {
                if c == '(' {
                    tokens.push(Token::Paren(c));
                } else {
                    // GetNextNumber: `^-?([^-+/*\(\)\^\s]+)`.
                    let mut end = i;
                    if chars[end] == '-' {
                        end += 1;
                    }
                    let start_digits = end;
                    while end < chars.len()
                        && !"-+/*()^".contains(chars[end])
                        && !chars[end].is_whitespace()
                    {
                        end += 1;
                    }
                    if end == start_digits {
                        return None;
                    }
                    let text: String = chars[i..end].iter().collect();
                    tokens.push(Token::Number(parser.parse(&text)?));
                    i = end - 1;
                    expect_number = false;
                }
            } else if "+-*/^".contains(c) {
                tokens.push(Token::Operator(c));
                expect_number = true;
            } else if c == ')' {
                tokens.push(Token::Paren(c));
            } else {
                return None;
            }
        }
        i += 1;
    }
    if tokens.is_empty() {
        return None;
    }
    // ConvertInfixToPostfix.
    let precedence = |c: char| match c {
        '*' | '/' => 1,
        '^' => 2,
        _ => 0,
    };
    let mut postfix = Vec::new();
    let mut stack: Vec<Token> = Vec::new();
    for token in tokens {
        match token {
            Token::Number(_) => postfix.push(token),
            Token::Operator(op) => {
                while let Some(&top) = stack.last() {
                    match top {
                        Token::Operator(t) if precedence(t) >= precedence(op) => {
                            postfix.push(top);
                            stack.pop();
                        }
                        _ => break,
                    }
                }
                stack.push(token);
            }
            Token::Paren('(') => stack.push(token),
            Token::Paren(_) => loop {
                match stack.pop() {
                    None => return None,
                    Some(Token::Paren('(')) => break,
                    Some(top) => postfix.push(top),
                }
            },
        }
    }
    while let Some(top) = stack.pop() {
        if matches!(top, Token::Paren(_)) {
            return None;
        }
        postfix.push(top);
    }
    // ComputePostfixExpression.
    let mut values: Vec<f64> = Vec::new();
    for token in postfix {
        match token {
            Token::Number(n) => values.push(n),
            Token::Operator(op) => {
                let op1 = values.pop()?;
                let op2 = values.pop()?;
                values.push(match op {
                    '-' => op2 - op1,
                    '+' => op1 + op2,
                    '*' => op1 * op2,
                    '/' if op1 == 0.0 => return Some(f64::NAN),
                    '/' => op2 / op1,
                    '^' => op2.powf(op1),
                    _ => return None,
                });
            }
            Token::Paren(_) => {}
        }
    }
    (values.len() == 1).then(|| values[0])
}

/// The `NumberBox` properties that drive its behavior.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Options {
    minimum: f64,
    maximum: f64,
    small_change: f64,
    large_change: f64,
    wrap: bool,
    accepts_expression: bool,
    validation: ValidationMode,
    formatter: DecimalFormatter,
}

impl Options {
    /// `CoerceValue`.
    fn coerce(&self, value: f64) -> f64 {
        if self.validation != ValidationMode::InvalidInputOverwritten {
            value
        } else if value > self.maximum {
            self.maximum
        } else if value < self.minimum {
            self.minimum
        } else {
            value
        }
    }
}

type ValueHandler = Rc<dyn Fn(f64, &mut Window, &mut App)>;

/// Retained `Value` and the last value supplied by the application.
struct Model {
    value: f64,
    external: Option<f64>,
    popup_open: bool,
    repeat: Option<Task<()>>,
    on_changed: Option<ValueHandler>,
    options: Options,
}

fn same(a: f64, b: f64) -> bool {
    a == b || (a.is_nan() && b.is_nan())
}

/// Shared behavior, run from event handlers.
#[derive(Clone)]
struct Controller {
    model: Entity<Model>,
    editor: Entity<InputState>,
}

impl Controller {
    fn options(&self, cx: &App) -> Options {
        self.model.read(cx).options
    }

    /// `UpdateTextToValue`.
    fn update_text(&self, window: &mut Window, cx: &mut App) {
        let model = self.model.read(cx);
        let text = if model.value.is_nan() {
            String::new()
        } else {
            model.options.formatter.format(model.value)
        };
        self.editor
            .update(cx, |state, cx| state.set_value(text, window, cx));
    }

    /// `Value` setter with `CoerceValue` and `ValueChanged`.
    fn set_value(&self, value: f64, window: &mut Window, cx: &mut App) {
        let value = self.options(cx).coerce(value);
        let (old, handler) = self.model.update(cx, |model, cx| {
            let old = model.value;
            model.value = value;
            cx.notify();
            (old, model.on_changed.clone())
        });
        if !same(old, value)
            && let Some(handler) = handler
        {
            handler(value, window, cx);
        }
        self.update_text(window, cx);
    }

    /// `ValidateInput`.
    fn validate(&self, window: &mut Window, cx: &mut App) {
        let options = self.options(cx);
        let text = self.editor.read(cx).value();
        let text = text.trim();
        if text.is_empty() {
            self.set_value(f64::NAN, window, cx);
            return;
        }
        let parsed = if options.accepts_expression {
            evaluate_expression(text, &options.formatter)
        } else {
            options.formatter.parse(text)
        };
        match parsed {
            None => {
                if options.validation == ValidationMode::InvalidInputOverwritten {
                    self.update_text(window, cx);
                }
            }
            Some(value) if same(value, self.model.read(cx).value) => self.update_text(window, cx),
            Some(value) => self.set_value(value, window, cx),
        }
    }

    /// `StepValue`.
    fn step(&self, change: f64, window: &mut Window, cx: &mut App) {
        self.validate(window, cx);
        let options = self.options(cx);
        let mut value = self.model.read(cx).value;
        if value.is_nan() {
            return;
        }
        value += change;
        if options.wrap {
            if value > options.maximum {
                value = options.minimum;
            } else if value < options.minimum {
                value = options.maximum;
            }
        }
        self.set_value(value, window, cx);
        // MoveCaretToTextEnd.
        self.editor.update(cx, |state, cx| {
            let end = state.value().len();
            state.set_selected_range(end..end, cx);
        });
    }

    /// `UpdateSpinButtonEnabled`: (up, down).
    fn spin_enabled(&self, cx: &App) -> (bool, bool) {
        let model = self.model.read(cx);
        let options = model.options;
        if model.value.is_nan() {
            return (false, false);
        }
        if options.wrap || options.validation != ValidationMode::InvalidInputOverwritten {
            return (true, true);
        }
        (model.value < options.maximum, model.value > options.minimum)
    }

    /// Steps, and tells whether the spin button for `change` is still enabled.
    fn repeat_step(&self, change: f64, window: &mut Window, cx: &mut App) -> bool {
        self.step(change, window, cx);
        let (up, down) = self.spin_enabled(cx);
        if change > 0.0 { up } else { down }
    }

    /// A `RepeatButton` press: step now, then repeatedly while held and enabled.
    fn start_repeat(&self, change: f64, window: &mut Window, cx: &mut App) {
        if !self.repeat_step(change, window, cx) {
            self.stop_repeat(cx);
            return;
        }
        let this = self.clone();
        let task = window.spawn(cx, async move |cx| {
            let mut wait = REPEAT_DELAY;
            loop {
                cx.background_executor().timer(wait).await;
                wait = REPEAT_INTERVAL;
                if !cx
                    .update(|window, cx| this.repeat_step(change, window, cx))
                    .unwrap_or(false)
                {
                    break;
                }
            }
        });
        self.model.update(cx, |model, _| model.repeat = Some(task));
    }

    fn stop_repeat(&self, cx: &mut App) {
        self.model.update(cx, |model, _| model.repeat = None);
    }

    /// The name of a spin button (`NumberBoxUpSpinButtonName` and
    /// `NumberBoxDownSpinButtonName`) and its step for assistive technology.
    fn accessible_spin_button(&self, change: f64, up: bool) -> (SharedString, PressHandler) {
        let controller = self.clone();
        (
            if up { "Increase" } else { "Decrease" }.into(),
            Rc::new(move |window, cx| controller.step(change, window, cx)),
        )
    }
}

/// A WinUI `NumberBox`: a text box for a number, with optional spin buttons.
///
/// ```
/// # use gpui::{App, IntoElement, Window};
/// use gpui_winui_controls::text::{NumberBox, SpinButtonPlacement};
///
/// # fn view(copies: f64, set: impl Fn(f64, &mut Window, &mut App) + 'static) -> impl IntoElement {
/// NumberBox::new("copies")
///     .header("Copies")
///     .minimum(1.0)
///     .maximum(99.0)
///     .spin_button_placement(SpinButtonPlacement::Inline)
///     .value(copies)
///     .on_value_changed(set)
/// # }
/// ```
#[derive(IntoElement)]
pub struct NumberBox {
    id: ElementId,
    value: Option<f64>,
    header: Option<SharedString>,
    placeholder: Option<SharedString>,
    description: Option<SharedString>,
    disabled: bool,
    placement: SpinButtonPlacement,
    options: Options,
    width: Option<f32>,
    accessibility_label: Option<SharedString>,
    on_value_changed: Option<ValueHandler>,
}

impl NumberBox {
    /// Creates a number box. Its state is retained under `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            header: None,
            placeholder: None,
            description: None,
            disabled: false,
            placement: SpinButtonPlacement::Hidden,
            // NumberBox.idl defaults.
            options: Options {
                minimum: -f64::MAX,
                maximum: f64::MAX,
                small_change: 1.0,
                large_change: 10.0,
                wrap: false,
                accepts_expression: false,
                validation: ValidationMode::InvalidInputOverwritten,
                formatter: DecimalFormatter::default(),
            },
            width: None,
            accessibility_label: None,
            on_value_changed: None,
        }
    }

    /// Sets `Value` (NaN for no value). The box adopts a value when it differs
    /// from the one supplied on the previous render. A value outside the range becomes
    /// the nearest limit, which [`on_value_changed`](Self::on_value_changed) receives.
    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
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

    /// Sets `SpinButtonPlacementMode`.
    pub fn spin_button_placement(mut self, placement: SpinButtonPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets `Minimum`.
    pub fn minimum(mut self, minimum: f64) -> Self {
        self.options.minimum = minimum;
        self.options.maximum = self.options.maximum.max(minimum);
        self
    }

    /// Sets `Maximum`.
    pub fn maximum(mut self, maximum: f64) -> Self {
        self.options.maximum = maximum.max(self.options.minimum);
        self
    }

    /// Sets `SmallChange`.
    pub fn small_change(mut self, change: f64) -> Self {
        self.options.small_change = change;
        self
    }

    /// Sets `LargeChange`.
    pub fn large_change(mut self, change: f64) -> Self {
        self.options.large_change = change;
        self
    }

    /// Sets `IsWrapEnabled`.
    pub fn wrap_enabled(mut self, wrap: bool) -> Self {
        self.options.wrap = wrap;
        self
    }

    /// Sets `AcceptsExpression`.
    pub fn accepts_expression(mut self, accepts: bool) -> Self {
        self.options.accepts_expression = accepts;
        self
    }

    /// Sets `ValidationMode`.
    pub fn validation_mode(mut self, mode: ValidationMode) -> Self {
        self.options.validation = mode;
        self
    }

    /// Sets `NumberFormatter`.
    pub fn number_formatter(mut self, formatter: DecimalFormatter) -> Self {
        self.options.formatter = formatter;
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

    /// Handles `ValueChanged` with the new value.
    pub fn on_value_changed(
        mut self,
        handler: impl Fn(f64, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_changed = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for NumberBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let host =
            EditorHost::<InputMode>::get((self.id.clone(), "editor"), window, cx, InputState::new);
        let editor = host.read(cx).state.clone();
        let model = window.use_keyed_state((self.id.clone(), "model"), cx, |_, _| Model {
            value: f64::NAN,
            external: None,
            popup_open: false,
            repeat: None,
            on_changed: None,
            options: self.options,
        });
        let controller = Controller {
            model: model.clone(),
            editor: editor.clone(),
        };
        let previous = model.read(cx).options;
        let options_changed = previous != self.options;
        model.update(cx, |model, _| {
            model.options = self.options;
            model.on_changed = self.on_value_changed.clone();
        });
        let adopted = self.value.filter(|value| {
            let external = model.read(cx).external;
            external.is_none_or(|external| !same(external, *value))
        });
        if adopted.is_some() || options_changed {
            // OnValuePropertyChanged, OnMinimumPropertyChanged, and
            // OnMaximumPropertyChanged coerce the value.
            let (requested, coerced) = model.update(cx, |model, _| {
                if adopted.is_some() {
                    model.external = adopted;
                }
                let requested = adopted.unwrap_or(model.value);
                model.value = self.options.coerce(requested);
                (requested, model.value)
            });
            if adopted.is_some()
                || !same(requested, coerced)
                || previous.formatter != self.options.formatter
            {
                controller.update_text(window, cx);
            }
            if let Some(handler) = self
                .on_value_changed
                .clone()
                .filter(|_| !same(requested, coerced))
            {
                window.defer(cx, move |window, cx| handler(coerced, window, cx));
            }
        }
        if self.disabled {
            controller.stop_repeat(cx);
        }
        sync_flags(&editor, self.disabled, false, cx);

        let focus_controller = controller.clone();
        let enter_controller = controller.clone();
        let placement = self.placement;
        host.read(cx).set_handlers(EditorHandlers {
            changed: None,
            enter: Some(Rc::new(move |window, cx| {
                enter_controller.validate(window, cx)
            })),
            focus: Some(Rc::new(move |focused, window, cx| {
                let controller = &focus_controller;
                if focused {
                    // OnNumberBoxGotFocus: select the text; Compact opens the popup.
                    controller
                        .editor
                        .update(cx, |state, cx| state.select_all(window, cx));
                    if placement == SpinButtonPlacement::Compact {
                        controller.model.update(cx, |m, cx| {
                            m.popup_open = true;
                            cx.notify();
                        });
                    }
                } else {
                    // OnNumberBoxLostFocus.
                    controller.validate(window, cx);
                    controller.model.update(cx, |m, cx| {
                        m.popup_open = false;
                        m.repeat = None;
                        cx.notify();
                    });
                }
            })),
        });

        let value = editor.read(cx).value();
        let focus = editor_focus(&editor, cx);
        let focused = focus.is_focused(window);
        let style = FieldStyle::new(
            &theme.control_style("TextBox", Some(styles::NUMBER_BOX_TEXT_BOX_STYLE)),
            &theme,
        );
        let font = FieldFont::new(&theme, None, None, false);
        let measured = if self.width.is_none() {
            content_width(&font, &value, self.placeholder.as_ref(), window)
        } else {
            px(0.0)
        };
        let (up_enabled, down_enabled) = controller.spin_enabled(cx);
        let small = self.options.small_change;
        let spin_button =
            |id: &'static str, glyph: Glyph, margin: Thickness, change: f64, enabled: bool| {
                let up = glyph == UP_GLYPH;
                let mut button =
                    HelperButton::new((self.id.clone(), id), glyph.char(), SPIN_BUTTON_FONT_SIZE);
                button.colors = HelperColors::spin_button();
                button.margin = margin;
                button.min_width = Some(SPIN_BUTTON_MIN_WIDTH);
                button.border_thickness =
                    theme.thickness(keys::NUMBER_BOX_SPIN_BUTTON_BORDER_THICKNESS);
                button.corner_radius = style.corner_radius;
                button.disabled = self.disabled || !enabled;
                button.hide_when_disabled = false;
                let press = controller.clone();
                let release = controller.clone();
                button.on_press = Some(Rc::new(move |window, cx| {
                    press.start_repeat(change, window, cx)
                }));
                button.on_release = Some(Rc::new(move |_, cx| release.stop_repeat(cx)));
                button.accessible = Some(controller.accessible_spin_button(change, up));
                button
            };

        let mut overlays = Vec::new();
        let mut reserve_right = 0.0;
        let mut min_width = None;
        match self.placement {
            SpinButtonPlacement::Hidden => {}
            SpinButtonPlacement::Inline => {
                // SpinButtonsVisible: InputBox.MinWidth = NumberBoxMinWidth.
                min_width = Some(theme.double(keys::NUMBER_BOX_MIN_WIDTH) as f32);
                reserve_right = SPIN_BUTTONS_COLUMN;
                overlays.push(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_0()
                        .flex()
                        .flex_row()
                        .child(spin_button(
                            "UpSpinButton",
                            UP_GLYPH,
                            UP_SPIN_MARGIN,
                            small,
                            up_enabled,
                        ))
                        .child(spin_button(
                            "DownSpinButton",
                            DOWN_GLYPH,
                            DOWN_SPIN_MARGIN,
                            -small,
                            down_enabled,
                        ))
                        .into_any_element(),
                );
            }
            SpinButtonPlacement::Compact => {
                // SpinButtonsPopup: PopupIndicator in the TextBox's third column.
                let margin = theme.thickness(keys::NUMBER_BOX_POPUP_INDICATOR_MARGIN);
                let symbol = TextSpec::symbol(&theme, POPUP_INDICATOR_FONT_SIZE);
                let indicator_width =
                    f32::from(font_measure_glyph(&symbol, POPUP_INDICATOR_GLYPH, window));
                reserve_right = indicator_width + margin.left + margin.right;
                overlays.push(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right(px(margin.right))
                        .flex()
                        .items_center()
                        .font(symbol.font())
                        .text_size(symbol.size)
                        .line_height(px(POPUP_INDICATOR_FONT_SIZE))
                        .text_color(hsla(
                            theme.color(keys::NUMBER_BOX_POPUP_INDICATOR_FOREGROUND),
                        ))
                        .child(POPUP_INDICATOR_GLYPH.char().to_string())
                        .into_any_element(),
                );
                if model.read(cx).popup_open && focused {
                    overlays.push(self.popup(&controller, up_enabled, down_enabled, &theme));
                }
            }
        }

        // Mouse wheel steps while focused (OnNumberBoxScroll).
        let wheel = controller.clone();
        let wheel_focus = focus.clone();
        let keys_controller = controller.clone();
        let large = self.options.large_change;

        let field = Field {
            id: self.id.clone(),
            style,
            font,
            header: self.header.clone(),
            header_margin: keys::TEXT_BOX_TOP_HEADER_MARGIN,
            description: self.description.clone(),
            placeholder: self.placeholder.clone(),
            show_placeholder: value.is_empty(),
            disabled: self.disabled,
            focused,
            pointer: pointer_state((self.id.clone(), "pointer"), window, cx),
            foreground: None,
            selection_highlight: None,
            width: self.width,
            min_width,
            height: None,
            content_width: measured,
            corner_radius: None,
            reserve_right,
            trailing: Vec::new(),
            overlays,
        };
        let editor_style = field.editor_style(&theme, cx);
        let label = self
            .accessibility_label
            .clone()
            .or_else(|| self.header.clone());
        let placeholder = self.placeholder.clone();
        editor.update(cx, |state, _| {
            state.set_editor_style(editor_style);
            state.set_accessibility(
                InputAccessibility::new(Some(gpui::Role::SpinButton))
                    .with_label(label)
                    .with_placeholder(placeholder),
            );
        });
        let entity_id = editor.entity_id();
        field.render(
            editor.into_any_element(),
            entity_id,
            focus,
            &theme,
            window,
            cx,
            move |frame| {
                let up = keys_controller.clone();
                let down = keys_controller.clone();
                let page_up = keys_controller.clone();
                let page_down = keys_controller.clone();
                let escape = keys_controller;
                frame
                    .capture_action(move |_: &MoveUp, window, cx| {
                        cx.stop_propagation();
                        up.step(small, window, cx);
                    })
                    .capture_action(move |_: &MoveDown, window, cx| {
                        cx.stop_propagation();
                        down.step(-small, window, cx);
                    })
                    .capture_action(move |_: &MovePageUp, window, cx| {
                        cx.stop_propagation();
                        page_up.step(large, window, cx);
                    })
                    .capture_action(move |_: &MovePageDown, window, cx| {
                        cx.stop_propagation();
                        page_down.step(-large, window, cx);
                    })
                    .capture_action(move |_: &Escape, window, cx| {
                        // OnNumberBoxKeyUp: Escape restores the value's text.
                        cx.stop_propagation();
                        escape.update_text(window, cx);
                    })
                    .on_scroll(move |event: &ScrollEvent, window, cx| {
                        if !wheel_focus.is_focused(window) {
                            return;
                        }
                        let delta = event.delta.pixel_delta(px(1.0)).y;
                        if delta > px(0.0) {
                            wheel.step(small, window, cx);
                        } else if delta < px(0.0) {
                            wheel.step(-small, window, cx);
                        }
                        cx.stop_propagation();
                    })
            },
        )
    }
}

fn font_measure_glyph(symbol: &TextSpec, glyph: Glyph, window: &Window) -> Pixels {
    super::field::FieldFont {
        spec: symbol.clone(),
        italic: false,
    }
    .measure(&glyph.char().to_string(), window)
}

impl NumberBox {
    /// `UpDownPopup`: `PopupContentRoot` with `PopupUpSpinButton` and
    /// `PopupDownSpinButton`, offset by `NumberBoxPopupHorizonalOffset` and
    /// `NumberBoxPopupVerticalOffset` from the right edge of the `InputBox`.
    fn popup(
        &self,
        controller: &Controller,
        up_enabled: bool,
        down_enabled: bool,
        theme: &gpui_winui_theme::Theme,
    ) -> gpui::AnyElement {
        let border = theme.thickness(keys::NUMBER_BOX_POPUP_BORDER_THICKNESS);
        let radius = theme.corner_radius(keys::OVERLAY_CORNER_RADIUS);
        let chrome = Chrome {
            background: theme.brush(keys::NUMBER_BOX_POPUP_BACKGROUND),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: theme.brush(keys::NUMBER_BOX_POPUP_BORDER_BRUSH),
            border_thickness: border,
            corner_radius: radius,
        };
        let small = self.options.small_change;
        let control_radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS);
        let button =
            |id: &'static str, glyph: Glyph, change: f64, enabled: bool, margin: Thickness| {
                let up = glyph == UP_GLYPH;
                let mut button =
                    HelperButton::new((self.id.clone(), id), glyph.char(), POPUP_SPIN_FONT_SIZE);
                button.colors = HelperColors::spin_button();
                button.colors.background.normal = keys::NUMBER_BOX_POPUP_SPIN_BUTTON_BACKGROUND;
                button.width = Some(POPUP_SPIN_SIZE);
                button.height = Some(POPUP_SPIN_SIZE + margin.bottom);
                button.margin = margin;
                button.border_thickness =
                    theme.thickness(keys::NUMBER_BOX_POPUP_SPIN_BUTTON_BORDER_THICKNESS);
                button.corner_radius = control_radius;
                button.disabled = self.disabled || !enabled;
                button.hide_when_disabled = false;
                let press = controller.clone();
                let release = controller.clone();
                button.on_press = Some(Rc::new(move |window, cx| {
                    press.start_repeat(change, window, cx)
                }));
                button.on_release = Some(Rc::new(move |_, cx| release.stop_repeat(cx)));
                button.accessible = Some(controller.accessible_spin_button(change, up));
                button
            };
        let offset_x = theme.double(keys::NUMBER_BOX_POPUP_HORIZONAL_OFFSET) as f32;
        let offset_y = theme.double(keys::NUMBER_BOX_POPUP_VERTICAL_OFFSET) as f32;
        let content = div()
            .id((self.id.clone(), "UpDownPopup"))
            .occlude()
            .relative()
            .flex()
            .flex_col()
            .pl(px(POPUP_PADDING + border.left))
            .pt(px(POPUP_PADDING + border.top))
            .pr(px(POPUP_PADDING + border.right))
            .pb(px(POPUP_PADDING + border.bottom))
            .child(
                canvas(
                    |b, _, _| b,
                    move |bounds: Bounds<Pixels>, _, window, _| chrome.paint(bounds, window),
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(button(
                "PopupUpSpinButton",
                UP_GLYPH,
                small,
                up_enabled,
                Thickness::new(0.0, 0.0, 0.0, POPUP_SPIN_GAP),
            ))
            .child(button(
                "PopupDownSpinButton",
                DOWN_GLYPH,
                -small,
                down_enabled,
                Thickness::default(),
            ));
        div()
            .absolute()
            .top_0()
            .right_0()
            .child(
                deferred(
                    anchored()
                        .offset(point(px(offset_x), px(offset_y)))
                        .snap_to_window()
                        .child(content),
                )
                .with_priority(gpui_base::POPUP_PRIORITY),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_expressions_like_the_upstream_parser() {
        let parser = DecimalFormatter::default();
        assert_eq!(evaluate_expression("1 + 2^2", &parser), Some(5.0));
        assert_eq!(evaluate_expression("(1 + 2) * 3", &parser), Some(9.0));
        assert_eq!(evaluate_expression("10 - -2", &parser), Some(12.0));
        assert_eq!(evaluate_expression("2 * (3", &parser), None);
        assert_eq!(evaluate_expression("abc", &parser), None);
        assert!(evaluate_expression("1/0", &parser).unwrap().is_nan());
        assert_eq!(evaluate_expression("8 / 2 / 2", &parser), Some(2.0));
    }

    #[test]
    fn formats_like_decimal_formatter() {
        let default = DecimalFormatter::default();
        assert_eq!(default.format(10.0), "10");
        assert_eq!(default.format(1.5), "1.5");
        assert_eq!(default.format(0.1 + 0.2), "0.3");
        let dollars = DecimalFormatter {
            integer_digits: 1,
            fraction_digits: 2,
            increment: Some(0.25),
        };
        assert_eq!(dollars.format(1.1), "1.00");
        assert_eq!(dollars.format(1.13), "1.25");
        assert_eq!(dollars.format(0.4), "0.50");
    }
}
