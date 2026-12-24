//! `ComboBox`.
//!
//! Port of `DefaultComboBoxStyle`, `DefaultComboBoxItemStyle`, and
//! `ComboBoxTextBoxStyle` in `controls/dev/ComboBox/ComboBox_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). Behavior follows
//! `dxaml/xcp/dxaml/lib/ComboBox_Partial.cpp`: the drop-down opens with the
//! selected item laid over the box (`GetNonPannablePopupLayout`) or, when
//! editable, below it (`GetEditableComboBoxPopupLayout`); arrow keys change the
//! selection while closed and move the focused item while open, which Enter,
//! Space, Tab, or a click commits (`SelectionChangedTrigger="Committed"`) and
//! Escape cancels.

use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, AppContext, Bounds, ClickEvent, ElementId, Entity, Focusable,
    InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Pixels, RenderOnce, Role,
    ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Subscription, Window, canvas,
    div, point, prelude::FluentBuilder, px,
};
use gpui_base::input::{Input, InputAccessibility, InputEditorStyle, InputEvent, InputState};
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::{BackgroundSizing, Chrome, hsla},
    shadow::elevation_depth,
    text::TextSpec,
    theme,
    visual_state::CommonState,
};
use gpui_winui_theme::{Color, CornerRadius, ResourceKey, Theme, Thickness, keys, styles};

use crate::common::{
    animated_visual::{icon, state_name},
    animated_visuals::CHEVRON_DOWN_SMALL,
    motion::key_spline_points,
    overlay::{
        FlyoutHandle, FlyoutHost, FlyoutShowMode, HostPresenter, OverlayMotion, PresenterChrome,
    },
    pointer::{flyout_actions, keyboard_focused, pointer_state, retained_focus, track_pointer},
    style::{StateKeys, StyleExt},
};

/// `ColumnDefinition Width="38"`: the drop-down glyph column.
const GLYPH_COLUMN_WIDTH: f32 = 38.0;
/// `DropDownGlyph` `Width="12" Height="12" Margin="0,0,14,0"`, and its
/// `FontIconSource FontSize="12"`.
const GLYPH_SIZE: f32 = 12.0;
const GLYPH_MARGIN_RIGHT: f32 = 14.0;
/// `HighlightBackground` `Margin="-4"`.
const HIGHLIGHT_MARGIN: f32 = -4.0;
/// `Pill` `Margin="1,0,0,0"`.
const PILL_MARGIN_LEFT: f32 = 1.0;
/// `HeaderContentPresenter` `LineHeight="20"`.
const HEADER_LINE_HEIGHT: f32 = 20.0;
/// `ComboBoxItem` `LayoutRoot` `Margin="5,2,5,2"`.
const ITEM_MARGIN: Thickness = Thickness {
    left: 5.0,
    top: 2.0,
    right: 5.0,
    bottom: 2.0,
};
/// `DropDownOverlay` `Width="30" Margin="4,4,4,4"` (editable mode).
const OVERLAY_WIDTH: f32 = 30.0;
const OVERLAY_MARGIN: f32 = 4.0;

type SelectionHandler = Rc<dyn Fn(Option<usize>, &mut Window, &mut App)>;
type SubmitHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App) -> bool>;
/// Commits the editable text; `true` when the text box lost focus.
type SubmitAction = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type KeyHook = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App) -> bool>;

/// A WinUI `ComboBox`: picks one of a list of strings from a drop-down.
///
/// ```
/// # use gpui::{App, IntoElement, Window};
/// use gpui_winui_controls::basic_input::ComboBox;
///
/// # fn view(font: Option<usize>, set: impl Fn(Option<usize>, &mut Window, &mut App) + 'static) -> impl IntoElement {
/// ComboBox::new("font")
///     .header("Font")
///     .placeholder("Pick a font")
///     .items(["Arial", "Segoe UI", "Times New Roman"])
///     .selected_index(font)
///     .on_selection_changed(set)
/// # }
/// ```
#[derive(IntoElement)]
pub struct ComboBox {
    id: ElementId,
    items: Vec<SharedString>,
    selected: Option<Option<usize>>,
    text: Option<SharedString>,
    header: Option<SharedString>,
    placeholder: Option<SharedString>,
    width: Option<f32>,
    min_width: Option<f32>,
    stretch: bool,
    disabled: bool,
    editable: bool,
    accessibility_label: Option<SharedString>,
    on_selection_changed: Option<SelectionHandler>,
    on_text_submitted: Option<SubmitHandler>,
}

impl ComboBox {
    /// An empty combo box.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            selected: None,
            text: None,
            header: None,
            placeholder: None,
            width: None,
            min_width: None,
            stretch: false,
            disabled: false,
            editable: false,
            accessibility_label: None,
            on_selection_changed: None,
            on_text_submitted: None,
        }
    }

    /// The items, shown as text.
    pub fn items<S: Into<SharedString>>(mut self, items: impl IntoIterator<Item = S>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }

    /// Controls `SelectedIndex`. Without it the combo box keeps its own selection.
    pub fn selected_index(mut self, index: Option<usize>) -> Self {
        self.selected = Some(index);
        self
    }

    /// `Text` (editable): the custom value shown while no item is selected. Without it
    /// the combo box keeps the last submitted text that matched no item.
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// `Header`.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// `PlaceholderText`.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    /// `HorizontalAlignment="Stretch"`: the combo box fills its container's width
    /// instead of sizing to its content.
    pub fn stretch(mut self, stretch: bool) -> Self {
        self.stretch = stretch;
        self
    }

    /// `Width`.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// `MinWidth`.
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = Some(width);
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// `IsEditable`.
    pub fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    /// `AutomationProperties.Name`.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// `SelectionChanged`, with the new `SelectedIndex`.
    pub fn on_selection_changed(
        mut self,
        handler: impl Fn(Option<usize>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_changed = Some(Rc::new(handler));
        self
    }

    /// `TextSubmitted` (editable): return `true` (`Handled`) to stop the combo
    /// box from selecting the item whose text matches.
    pub fn on_text_submitted(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_text_submitted = Some(Rc::new(handler));
        self
    }
}

#[derive(Default)]
struct ComboState {
    selected: Option<usize>,
    highlighted: Option<usize>,
    keyboard: bool,
    was_open: bool,
    scroll: ScrollHandle,
    search: Search,
}

/// `HasSearchStringTimedOut`: a pause that starts a new type-ahead search.
const SEARCH_TIMEOUT: Duration = Duration::from_secs(1);

/// Type-ahead search (`ProcessSearch`) of a combo box that is not editable.
#[derive(Default)]
struct Search {
    text: String,
    last: Option<Instant>,
    /// The Space being held belongs to the search, so releasing it is not a click.
    space: bool,
}

impl Search {
    /// `IsInSearchingMode`.
    fn active(&self, now: Instant) -> bool {
        self.last
            .is_some_and(|last| now.saturating_duration_since(last) <= SEARCH_TIMEOUT)
    }

    /// Adds `typed` and finds the item it leads to. A new search starts after the
    /// selected item, so repeating a letter walks through the items starting with it.
    fn find(
        &mut self,
        typed: &str,
        items: &[SharedString],
        selected: Option<usize>,
        now: Instant,
    ) -> Option<usize> {
        let new = !self.active(now);
        if new {
            self.text.clear();
        }
        self.last = Some(now);
        self.text.push_str(&typed.to_lowercase());
        let start = match selected {
            Some(index) if new => index + 1,
            Some(index) => index,
            None => 0,
        };
        let count = items.len();
        (0..count)
            .map(|offset| (start + offset) % count)
            .find(|index| {
                items[*index]
                    .trim_start_matches(' ')
                    .to_lowercase()
                    .starts_with(&self.text)
            })
    }
}

/// The character a key press types, for type-ahead.
fn typed_text(event: &KeyDownEvent) -> Option<&str> {
    let modifiers = event.keystroke.modifiers;
    // AltGr types characters as Ctrl+Alt.
    if modifiers.platform || modifiers.control != modifiers.alt {
        return None;
    }
    let text = event.keystroke.key_char.as_deref()?;
    (!text.is_empty() && !text.contains(char::is_control)).then_some(text)
}

/// The editable text part and the hooks it calls back into.
struct EditState {
    input: Entity<InputState>,
    shown: Option<Option<usize>>,
    /// The text of the current selection or custom value. While the input differs, there
    /// is a pending edit that Enter, closing, or losing focus commits and Escape reverts
    /// (`CommitRevertEditableSearch`).
    committed: SharedString,
    /// The last submitted text that matched no item (`m_customValueRef`).
    custom: SharedString,
    submit: Rc<RefCell<Option<SubmitAction>>>,
    keys: Rc<RefCell<Option<KeyHook>>>,
    /// Set after a commit or revert: show the text of the selection or custom value again.
    resync: Rc<std::cell::Cell<bool>>,
    _subscriptions: [Subscription; 2],
}

impl EditState {
    fn new(window: &mut Window, cx: &mut gpui::Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx));
        let submit: Rc<RefCell<Option<SubmitAction>>> = Rc::default();
        let keys: Rc<RefCell<Option<KeyHook>>> = Rc::default();
        let on_enter = submit.clone();
        let on_event = cx.subscribe_in(&input, window, move |_, _, event, window, cx| {
            let blurred = matches!(event, InputEvent::Blur);
            if blurred || matches!(event, InputEvent::PressEnter { .. }) {
                let handler = on_enter.borrow().clone();
                if let Some(handler) = handler {
                    // The handler reads this state, which is being updated.
                    window.defer(cx, move |window, cx| handler(blurred, window, cx));
                }
            }
        });
        // The text input binds the arrow keys itself, so the combo box's
        // navigation keys are taken before key bindings run.
        let hook = keys.clone();
        let focus = input.read(cx).focus_handle(cx);
        let intercept = cx.intercept_keystrokes(move |event, window, cx| {
            if !focus.is_focused(window) {
                return;
            }
            let Some(handler) = hook.borrow().clone() else {
                return;
            };
            let down = KeyDownEvent {
                keystroke: event.keystroke.clone(),
                is_held: false,
                prefer_character_input: false,
            };
            if handler(&down, window, cx) {
                cx.stop_propagation();
            }
        });
        Self {
            input,
            shown: None,
            committed: SharedString::default(),
            custom: SharedString::default(),
            submit,
            keys,
            resync: Rc::default(),
            _subscriptions: [on_event, intercept],
        }
    }

    /// Whether the text was edited since the last commit.
    fn pending(&self, cx: &App) -> bool {
        self.input.read(cx).value() != self.committed
    }

    /// Discards the pending edit on the next render.
    fn revert(&mut self, cx: &App) {
        self.committed = self.input.read(cx).value();
        self.resync.set(true);
    }
}

struct ItemKeys {
    background: [ResourceKey; 4],
    border: [ResourceKey; 4],
    foreground: [ResourceKey; 4],
}

/// `ComboBoxItem` `CommonStates`, unselected (`Normal`, `PointerOver`,
/// `Pressed`, `Disabled`) and selected (`Selected`, `SelectedPointerOver`,
/// `SelectedPressed`, `SelectedDisabled`).
fn item_keys(selected: bool) -> ItemKeys {
    use keys::*;
    if selected {
        ItemKeys {
            background: [
                COMBO_BOX_ITEM_BACKGROUND_SELECTED,
                COMBO_BOX_ITEM_BACKGROUND_SELECTED_POINTER_OVER,
                COMBO_BOX_ITEM_BACKGROUND_SELECTED_PRESSED,
                COMBO_BOX_ITEM_BACKGROUND_SELECTED_DISABLED,
            ],
            border: [
                COMBO_BOX_ITEM_BORDER_BRUSH_SELECTED,
                COMBO_BOX_ITEM_BORDER_BRUSH_SELECTED_POINTER_OVER,
                COMBO_BOX_ITEM_BORDER_BRUSH_SELECTED_PRESSED,
                COMBO_BOX_ITEM_BORDER_BRUSH_SELECTED_DISABLED,
            ],
            foreground: [
                COMBO_BOX_ITEM_FOREGROUND_SELECTED,
                COMBO_BOX_ITEM_FOREGROUND_SELECTED_POINTER_OVER,
                COMBO_BOX_ITEM_FOREGROUND_SELECTED_PRESSED,
                COMBO_BOX_ITEM_FOREGROUND_SELECTED_DISABLED,
            ],
        }
    } else {
        ItemKeys {
            background: [
                COMBO_BOX_ITEM_BACKGROUND,
                COMBO_BOX_ITEM_BACKGROUND_POINTER_OVER,
                COMBO_BOX_ITEM_BACKGROUND_PRESSED,
                COMBO_BOX_ITEM_BACKGROUND_DISABLED,
            ],
            border: [
                COMBO_BOX_ITEM_BORDER_BRUSH,
                COMBO_BOX_ITEM_BORDER_BRUSH_POINTER_OVER,
                COMBO_BOX_ITEM_BORDER_BRUSH_PRESSED,
                COMBO_BOX_ITEM_BORDER_BRUSH_DISABLED,
            ],
            foreground: [
                COMBO_BOX_ITEM_FOREGROUND,
                COMBO_BOX_ITEM_FOREGROUND_POINTER_OVER,
                COMBO_BOX_ITEM_FOREGROUND_PRESSED,
                COMBO_BOX_ITEM_FOREGROUND_DISABLED,
            ],
        }
    }
}

fn state_index(state: CommonState) -> usize {
    match state {
        CommonState::Normal => 0,
        CommonState::PointerOver => 1,
        CommonState::Pressed => 2,
        CommonState::Disabled => 3,
    }
}

/// The face's `CommonStates` brushes.
const BACKGROUND: StateKeys = StateKeys {
    normal: keys::COMBO_BOX_BACKGROUND,
    pointer_over: keys::COMBO_BOX_BACKGROUND_POINTER_OVER,
    pressed: keys::COMBO_BOX_BACKGROUND_PRESSED,
    disabled: keys::COMBO_BOX_BACKGROUND_DISABLED,
};
const BORDER: StateKeys = StateKeys {
    normal: keys::COMBO_BOX_BORDER_BRUSH,
    pointer_over: keys::COMBO_BOX_BORDER_BRUSH_POINTER_OVER,
    pressed: keys::COMBO_BOX_BORDER_BRUSH_PRESSED,
    disabled: keys::COMBO_BOX_BORDER_BRUSH_DISABLED,
};
const FOREGROUND: StateKeys = StateKeys {
    normal: keys::COMBO_BOX_FOREGROUND,
    pointer_over: keys::COMBO_BOX_FOREGROUND_POINTER_OVER,
    pressed: keys::COMBO_BOX_FOREGROUND_PRESSED,
    disabled: keys::COMBO_BOX_FOREGROUND_DISABLED,
};
const PLACEHOLDER: StateKeys = StateKeys {
    normal: keys::COMBO_BOX_PLACE_HOLDER_FOREGROUND,
    pointer_over: keys::COMBO_BOX_PLACE_HOLDER_FOREGROUND_POINTER_OVER,
    pressed: keys::COMBO_BOX_PLACE_HOLDER_FOREGROUND_PRESSED,
    disabled: keys::COMBO_BOX_PLACE_HOLDER_FOREGROUND_DISABLED,
};

/// Geometry of the open drop-down, from `ArrangePopup`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct DropDownLayout {
    /// Top of the popup border, in window coordinates.
    top: f32,
    /// Outer height of the popup.
    height: f32,
    /// The first item shown (the scroll position, in items).
    first_visible: usize,
}

/// Inputs to [`drop_down_layout`].
#[derive(Clone, Copy, Debug)]
struct DropDownMetrics {
    /// Number of items.
    item_count: usize,
    /// Height of one item, including its template margin.
    item_height: f32,
    /// `ComboBoxDropdownContentMargin` top and bottom.
    content_margin: (f32, f32),
    /// `ComboBoxDropdownBorderThickness` top and bottom.
    border: (f32, f32),
    /// `MaxDropDownHeight`.
    max_height: f32,
    /// `ComboBoxPopupMaxNumberOfItems`.
    max_items: usize,
    /// `ComboBoxPopupMaxNumberOfItemsThatCanBeShownOnOneSide`.
    max_items_on_one_side: usize,
    /// The combo box's top and height in window coordinates.
    box_top: f32,
    /// The combo box's height.
    box_height: f32,
    /// Window height.
    window_height: f32,
}

/// `GetNonPannablePopupLayout` (the selected item, or the middle item, over the
/// box) and `GetEditableComboBoxPopupLayout` (below the box, or above it when
/// there is no room below) for items of equal height.
fn drop_down_layout(
    metrics: DropDownMetrics,
    selected: Option<usize>,
    editable: bool,
) -> DropDownLayout {
    let DropDownMetrics {
        item_count: n,
        item_height: h,
        content_margin: (margin_top, margin_bottom),
        border: (border_top, border_bottom),
        max_height,
        max_items,
        max_items_on_one_side,
        box_top,
        box_height,
        window_height,
    } = metrics;
    let chrome = margin_top + margin_bottom + border_top + border_bottom;
    if n == 0 || h <= 0.0 {
        return DropDownLayout {
            top: box_top,
            height: box_height,
            first_visible: 0,
        };
    }
    let room = (max_height.min(window_height) - chrome).max(h);
    let visible = n.min(max_items).min((room / h).floor().max(1.0) as usize);
    let height = visible as f32 * h + chrome;
    if editable {
        let mut top = box_top + box_height;
        let mut height = height;
        if top + height > window_height {
            if box_top - height >= 0.0 {
                top = box_top - height;
            } else {
                // A XAML popup may leave the window; this one cannot, so it takes the
                // side with more room and scrolls.
                let below = window_height - top;
                let fit = ((below.max(box_top) - chrome) / h).floor().max(1.0);
                height = fit.min(visible as f32) * h + chrome;
                if box_top > below {
                    top = box_top - height;
                }
            }
        }
        return DropDownLayout {
            top,
            height,
            first_visible: 0,
        };
    }
    let center = match selected {
        Some(index) if index < n => index,
        _ => n / 2,
    };
    let above = center.min(max_items_on_one_side).min(visible - 1);
    let below = (n - 1 - center).min(visible - 1 - above);
    let above = center.min(visible - 1 - below);
    let center_y = box_top.min(window_height - box_height) + box_height / 2.0;
    let top = center_y - h / 2.0 - margin_top - border_top - above as f32 * h;
    let top = top.min(window_height - height).max(0.0);
    DropDownLayout {
        top,
        height,
        first_visible: center - above,
    }
}

fn step(index: Option<usize>, count: usize, delta: isize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let next = match index {
        Some(i) => (i as isize + delta).clamp(0, count as isize - 1) as usize,
        None if delta > 0 => 0,
        None => count - 1,
    };
    Some(next)
}

#[derive(Clone)]
struct Selector {
    state: Entity<ComboState>,
    controlled: Option<Option<usize>>,
    on_change: Option<SelectionHandler>,
}

impl Selector {
    fn current(&self, cx: &App) -> Option<usize> {
        self.controlled.unwrap_or(self.state.read(cx).selected)
    }

    fn select(&self, index: Option<usize>, window: &mut Window, cx: &mut App) {
        let changed = self.current(cx) != index;
        self.state.update(cx, |state, cx| {
            state.selected = index;
            cx.notify();
        });
        if changed && let Some(on_change) = &self.on_change {
            on_change(index, window, cx);
        }
    }
}

fn color(theme: &Theme, key: ResourceKey) -> Color {
    theme.color(key)
}

impl RenderOnce for ComboBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let style = theme.control_style("ComboBox", Some(styles::DEFAULT_COMBO_BOX_STYLE));
        let item_style =
            theme.control_style("ComboBoxItem", Some(styles::DEFAULT_COMBO_BOX_ITEM_STYLE));
        let state =
            window.use_keyed_state((self.id.clone(), "state"), cx, |_, _| ComboState::default());
        let handle = FlyoutHandle::keyed((self.id.clone(), "drop-down"), window, cx);
        let pointer = pointer_state((self.id.clone(), "pointer"), window, cx);
        let focus = retained_focus((self.id.clone(), "focus"), window, cx);
        let edit = self.editable.then(|| {
            window.use_keyed_state((self.id.clone(), "edit"), cx, |window, cx| {
                EditState::new(window, cx)
            })
        });
        let selector = Selector {
            state: state.clone(),
            controlled: self.selected,
            on_change: self.on_selection_changed.clone(),
        };
        let selected = selector.current(cx);
        let items = Rc::new(self.items);
        let count = items.len();
        let open = handle.is_open(cx);
        if self.disabled && open {
            // `OnIsEnabledChanged` closes the drop-down.
            let handle = handle.clone();
            window.defer(cx, move |window, cx| handle.hide(window, cx));
        }

        // Opening focuses the selected item and scrolls the list to the layout's first item.
        let was_open = state.read(cx).was_open;
        if open != was_open {
            let keyboard = handle.opened_by_keyboard(cx);
            state.update(cx, |state, _| {
                state.was_open = open;
                if open {
                    state.highlighted = selected;
                    state.keyboard = keyboard;
                }
            });
        }

        // Keep the editable text in step with the selection.
        if let Some(edit) = &edit {
            if edit.read(cx).resync.take() {
                edit.update(cx, |edit, _| edit.shown = None);
            }
            let shown = edit.read(cx).shown;
            let text_changed = selected.is_none()
                && self
                    .text
                    .as_ref()
                    .is_some_and(|text| *text != edit.read(cx).committed);
            if shown != Some(selected) || text_changed {
                let (text, input) = edit.update(cx, |edit, _| {
                    let item = selected.and_then(|index| items.get(index).cloned());
                    if item.is_some() {
                        edit.custom = SharedString::default();
                    }
                    let text = item
                        .or_else(|| self.text.clone())
                        .unwrap_or_else(|| edit.custom.clone());
                    edit.shown = Some(selected);
                    edit.committed = text.clone();
                    (text, edit.input.clone())
                });
                if input.read(cx).value() != text {
                    input.update(cx, |input, cx| input.set_value(text, window, cx));
                }
            }
        }

        let disabled = self.disabled;
        let focused_by_keyboard = keyboard_focused(&focus, window);
        let text_focused = edit.as_ref().is_some_and(|edit| {
            edit.read(cx)
                .input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        });
        let common = pointer.read(cx).common_state(disabled);
        let pressed = common == CommonState::Pressed;
        let text_spec = TextSpec::control(&theme);
        let line_height = text_spec.line_height(window);

        // Face brushes: CommonStates, then FocusStates on top.
        let background = BACKGROUND.brush(&theme, common);
        let border_brush = BORDER.brush(&theme, common);
        let mut foreground = FOREGROUND.color(&theme, common);
        let mut placeholder_color = PLACEHOLDER.color(&theme, common);
        let mut glyph_color = if disabled {
            color(&theme, keys::COMBO_BOX_DROP_DOWN_GLYPH_FOREGROUND_DISABLED)
        } else {
            color(&theme, keys::COMBO_BOX_DROP_DOWN_GLYPH_FOREGROUND)
        };
        let show_focus = focused_by_keyboard && !disabled && !self.editable;
        if show_focus {
            let (fg, ph, glyph) = if pressed {
                (
                    keys::COMBO_BOX_FOREGROUND_FOCUSED_PRESSED,
                    keys::COMBO_BOX_PLACE_HOLDER_FOREGROUND_FOCUSED_PRESSED,
                    keys::COMBO_BOX_DROP_DOWN_GLYPH_FOREGROUND_FOCUSED_PRESSED,
                )
            } else {
                (
                    keys::COMBO_BOX_FOREGROUND_FOCUSED,
                    keys::COMBO_BOX_PLACE_HOLDER_FOREGROUND_FOCUSED,
                    keys::COMBO_BOX_DROP_DOWN_GLYPH_FOREGROUND_FOCUSED,
                )
            };
            foreground = color(&theme, fg);
            placeholder_color = color(&theme, ph);
            glyph_color = color(&theme, glyph);
        }
        if text_focused {
            glyph_color = color(&theme, keys::COMBO_BOX_EDITABLE_DROP_DOWN_GLYPH_FOREGROUND);
        }

        let border = style.thickness("BorderThickness").unwrap_or_default();
        let radius = style.corner_radius("CornerRadius").unwrap_or_default();
        let padding = style.thickness("Padding").unwrap_or_default();
        let min_height = theme.double(keys::COMBO_BOX_MIN_HEIGHT) as f32;
        let min_width = theme.double(keys::COMBO_BOX_THEME_MIN_WIDTH) as f32;
        let face_chrome = Chrome {
            background,
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush,
            border_thickness: border,
            corner_radius: radius,
        };
        let highlight = show_focus.then(|| Chrome {
            background: theme.brush(keys::COMBO_BOX_BACKGROUND_FOCUSED),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: theme.brush(keys::COMBO_BOX_BACKGROUND_BORDER_BRUSH_FOCUSED),
            border_thickness: theme.thickness(keys::COMBO_BOX_BACKGROUND_BORDER_THICKNESS_FOCUSED),
            corner_radius: theme.corner_radius(keys::COMBO_BOX_HIGLIGHT_BORDER_CORNER_RADIUS),
        });
        let pill = show_focus.then(|| {
            (
                theme.color(keys::COMBO_BOX_ITEM_PILL_FILL_BRUSH),
                theme.double(keys::COMBO_BOX_ITEM_PILL_WIDTH) as f32,
                theme.double(keys::COMBO_BOX_ITEM_PILL_HEIGHT) as f32,
                theme.corner_radius(keys::COMBO_BOX_ITEM_PILL_CORNER_RADIUS),
            )
        });
        // Editable text box focused: `ComboBoxTextBoxStyle`'s `Focused` state.
        let text_box_focused = text_focused.then(|| Chrome {
            background: theme.brush(keys::TEXT_CONTROL_BACKGROUND_FOCUSED),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: theme.brush(keys::TEXT_CONTROL_BORDER_BRUSH_FOCUSED),
            border_thickness: theme.thickness(keys::TEXT_CONTROL_BORDER_THEME_THICKNESS_FOCUSED),
            corner_radius: radius,
        });
        let face_paint = canvas(
            |bounds, _, _| bounds,
            move |bounds: Bounds<Pixels>, _, window, _| {
                if let Some(highlight) = &highlight {
                    let outer = Bounds {
                        origin: point(
                            bounds.origin.x + px(HIGHLIGHT_MARGIN),
                            bounds.origin.y + px(HIGHLIGHT_MARGIN),
                        ),
                        size: gpui::size(
                            bounds.size.width - px(2.0 * HIGHLIGHT_MARGIN),
                            bounds.size.height - px(2.0 * HIGHLIGHT_MARGIN),
                        ),
                    };
                    highlight.paint(outer, window);
                }
                face_chrome.paint(bounds, window);
                if let Some(chrome) = &text_box_focused {
                    chrome.paint(bounds, window);
                }
                if let Some((fill, width, height, radius)) = pill {
                    let pill = Bounds {
                        origin: point(
                            bounds.origin.x + px(PILL_MARGIN_LEFT),
                            bounds.center().y - px(height / 2.0),
                        ),
                        size: gpui::size(px(width), px(height)),
                    };
                    window.paint_quad(
                        gpui::fill(pill, hsla(fill))
                            .corner_radii(gpui_winui_core::paint::corners(radius)),
                    );
                }
            },
        )
        .absolute()
        .inset_0()
        .size_full();

        // Type-ahead (`ProcessSearch`): selects the next item starting with the typed
        // text. Space only belongs to a search that is under way.
        let search: KeyHook = {
            let selector = selector.clone();
            let state = state.clone();
            let items = items.clone();
            let editable = self.editable;
            Rc::new(
                move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                    if editable {
                        return false;
                    }
                    let Some(text) = typed_text(event) else {
                        return false;
                    };
                    let now = cx.background_executor().now();
                    if text == " " && !state.read(cx).search.active(now) {
                        return false;
                    }
                    let selected = selector.current(cx);
                    let found = state.update(cx, |state, cx| {
                        state.search.space = text == " ";
                        let found = state.search.find(text, &items, selected, now);
                        if let Some(index) = found {
                            state.highlighted = found;
                            state.keyboard = true;
                            state.scroll.scroll_to_item(index);
                            cx.notify();
                        }
                        found
                    });
                    if found.is_some() {
                        selector.select(found, window, cx);
                    }
                    true
                },
            )
        };

        // Keyboard handling while the drop-down is closed (`OnKeyDown`).
        let closed_keys: KeyHook = {
            let search = search.clone();
            let handle = handle.clone();
            let selector = selector.clone();
            let editable = self.editable;
            let edit = edit.clone();
            Rc::new(
                move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                    let key = event.keystroke.key.as_str();
                    let alt = event.keystroke.modifiers.alt;
                    let plain = !event.keystroke.modifiers.modified();
                    match key {
                        "down" | "up" if alt || editable => handle.show(window, cx),
                        "f4" if plain => handle.show(window, cx),
                        "escape" if edit.as_ref().is_some_and(|edit| edit.read(cx).pending(cx)) => {
                            if let Some(edit) = &edit {
                                edit.update(cx, |edit, cx| edit.revert(cx));
                            }
                            window.refresh();
                        }
                        "down" | "up" | "home" | "end" if plain => {
                            let current = selector.current(cx);
                            let next = match key {
                                "down" => step(current, count, 1),
                                "up" => step(current, count, -1),
                                "home" => step(None, count, 1),
                                _ => step(None, count, -1),
                            };
                            if next.is_some() {
                                selector.select(next, window, cx);
                            }
                        }
                        _ => return search(event, window, cx),
                    }
                    true
                },
            )
        };

        // Keyboard handling while open (`OnKeyDown` with the popup focused).
        let open_keys: KeyHook = {
            let search = search.clone();
            let handle = handle.clone();
            let selector = selector.clone();
            let state = state.clone();
            let edit = edit.clone();
            let items = items.clone();
            Rc::new(
                move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                    let key = event.keystroke.key.as_str();
                    let modifiers = event.keystroke.modifiers;
                    // The items may have changed since the highlight moved.
                    let highlighted = state.read(cx).highlighted.filter(|index| *index < count);
                    if key == "space" && search(event, window, cx) {
                        return true;
                    }
                    let move_to = |index: Option<usize>, window: &mut Window, cx: &mut App| {
                        state.update(cx, |state, cx| {
                            state.highlighted = index;
                            state.keyboard = true;
                            if let Some(index) = index {
                                state.scroll.scroll_to_item(index);
                            }
                            cx.notify();
                        });
                        // Editable: arrowing shows the focused item's text.
                        if let (Some(edit), Some(index)) = (&edit, index) {
                            let input = edit.read(cx).input.clone();
                            let text = items.get(index).cloned().unwrap_or_default();
                            input.update(cx, |input, cx| input.set_value(text, window, cx));
                        }
                    };
                    match key {
                        "up" | "down" if modifiers.alt => handle.hide(window, cx),
                        "f4" if !modifiers.modified() => handle.hide(window, cx),
                        "down" => move_to(step(highlighted, count, 1), window, cx),
                        "up" => move_to(step(highlighted, count, -1), window, cx),
                        "home" => move_to(step(None, count, 1), window, cx),
                        "end" => move_to(step(None, count, -1), window, cx),
                        "pageup" | "pagedown" => {
                            let page = if key == "pageup" { -7 } else { 7 };
                            move_to(step(highlighted, count, page), window, cx)
                        }
                        "enter" | "tab" | "space" if edit.is_none() => {
                            if highlighted.is_some() {
                                selector.select(highlighted, window, cx);
                            }
                            handle.hide(window, cx);
                        }
                        "left" | "right" if edit.is_none() => {}
                        "escape" if edit.is_some() => {
                            if let Some(edit) = &edit {
                                edit.update(cx, |edit, cx| edit.revert(cx));
                            }
                            handle.hide(window, cx);
                        }
                        _ => return search(event, window, cx),
                    }
                    true
                },
            )
        };

        // Editable: TextSubmitted, then select the matching item.
        let mut commit: Option<SubmitAction> = None;
        if let Some(edit) = &edit {
            let on_submit = self.on_text_submitted.clone();
            let selector = selector.clone();
            let items = items.clone();
            let submit_handle = handle.clone();
            let submit_edit = edit.clone();
            let submit: SubmitAction = Rc::new(move |blurred, window, cx| {
                // Pressing an item of the open list takes focus too: closing commits.
                if blurred && submit_handle.is_open(cx) {
                    return;
                }
                if submit_edit.read(cx).pending(cx) {
                    let text = submit_edit.update(cx, |edit, cx| {
                        edit.revert(cx);
                        edit.committed.clone()
                    });
                    // Blank text restores the selection.
                    if !text.trim().is_empty() {
                        submit_edit.update(cx, |edit, _| edit.custom = text.clone());
                        let handled = on_submit
                            .as_ref()
                            .is_some_and(|on_submit| on_submit(text.clone(), window, cx));
                        if !handled {
                            let index = items.iter().position(|item| *item == text);
                            selector.select(index, window, cx);
                        }
                    }
                }
                submit_handle.hide(window, cx);
                window.refresh();
            });
            commit = Some(submit.clone());
            let closed = closed_keys.clone();
            let open = open_keys.clone();
            let hook_handle = handle.clone();
            let hook: KeyHook = Rc::new(move |event, window, cx| {
                if hook_handle.is_open(cx) {
                    open(event, window, cx)
                } else {
                    closed(event, window, cx)
                }
            });
            edit.update(cx, |edit, _| {
                *edit.submit.borrow_mut() = Some(submit);
                *edit.keys.borrow_mut() = Some(hook);
            });
            let editor_style = InputEditorStyle {
                foreground: hsla(theme.color(if text_focused {
                    keys::TEXT_CONTROL_FOREGROUND_FOCUSED
                } else {
                    keys::TEXT_CONTROL_FOREGROUND
                })),
                muted_foreground: hsla(theme.color(keys::COMBO_BOX_PLACE_HOLDER_FOREGROUND)),
                selection: hsla(theme.color(keys::TEXT_CONTROL_SELECTION_HIGHLIGHT_COLOR)),
                caret: hsla(theme.color(if text_focused {
                    keys::TEXT_CONTROL_FOREGROUND_FOCUSED
                } else {
                    keys::TEXT_CONTROL_FOREGROUND
                })),
                ..InputEditorStyle::default()
            };
            let placeholder = self.placeholder.clone();
            let accessibility = InputAccessibility::new(Some(Role::TextInput))
                .with_label(
                    self.accessibility_label
                        .clone()
                        .or_else(|| self.header.clone()),
                )
                .with_placeholder(placeholder.clone());
            edit.read(cx).input.clone().update(cx, |input, cx| {
                input.set_editor_style(editor_style);
                input.set_accessibility(accessibility);
                if let Some(placeholder) = placeholder {
                    input.set_placeholder(placeholder, window, cx);
                }
                input.set_disabled(disabled, cx);
            });
        }

        // The face.
        let content: AnyElement = match &edit {
            Some(edit) => {
                let text_padding = theme.thickness(keys::COMBO_BOX_EDITABLE_TEXT_PADDING);
                div()
                    .flex_1()
                    .min_w_0()
                    .pl(px(text_padding.left))
                    .pt(px(text_padding.top))
                    .pb(px(text_padding.bottom))
                    .text_color(hsla(foreground))
                    .child(Input::new(&edit.read(cx).input))
                    .into_any_element()
            }
            None => {
                let (text, text_color) = match selected.and_then(|index| items.get(index)) {
                    Some(text) => (text.clone(), foreground),
                    None => (
                        self.placeholder.clone().unwrap_or_default(),
                        placeholder_color,
                    ),
                };
                div()
                    .flex_1()
                    .min_w_0()
                    .pl(px(padding.left))
                    .pt(px(padding.top))
                    .pb(px(padding.bottom))
                    // The `ContentPresenter` (and `PlaceholderTextBlock`) set no
                    // `TextTrimming`: text wider than the box is clipped.
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_color(hsla(text_color))
                    .child(text)
                    .into_any_element()
            }
        };
        let glyph = div()
            .flex_none()
            .w(px(GLYPH_COLUMN_WIDTH))
            .pr(px(GLYPH_MARGIN_RIGHT))
            .flex()
            .items_center()
            .justify_end()
            .text_color(hsla(glyph_color))
            .child(icon(
                (self.id.clone(), "chevron"),
                &CHEVRON_DOWN_SMALL,
                state_name(common),
                GLYPH_SIZE,
                window,
                cx,
            ));

        let width = self.width;
        let min_w = self.min_width.unwrap_or(min_width).max(min_width);
        let label = self
            .accessibility_label
            .clone()
            .or_else(|| self.header.clone());
        let face_handle = handle.clone();
        let face_focus = focus.clone();
        let face_keys = closed_keys.clone();
        let id = self.id.clone();
        let editable = self.editable;
        // `ComboBoxAutomationPeer::Value`: the selection box item.
        let face_value = match &edit {
            Some(edit) => Some(edit.read(cx).input.read(cx).value()),
            None => selected.and_then(|index| items.get(index).cloned()),
        };
        let face_state = state.clone();
        let text_focus = edit
            .as_ref()
            .map(|edit| edit.read(cx).input.read(cx).focus_handle(cx));
        let overlay_pointer = pointer_state((self.id.clone(), "overlay-pointer"), window, cx);
        let overlay_state = overlay_pointer.read(cx).common_state(disabled);
        let face_theme = theme.clone();
        let face_text = text_spec.clone();
        let target = move |_: &FlyoutHandle, _: &mut Window, _: &mut App| {
            let mut face = gpui_base::Button::new(id.clone())
                .role(Role::ComboBox)
                .disabled(disabled)
                .aria_expanded(open);
            if let Some(label) = label {
                face = face.accessibility_label(label);
            }
            if let Some(value) = face_value {
                face = face.aria_value(value);
            }
            if !disabled {
                face = flyout_actions(face, face_handle.clone());
            }
            if editable {
                // The text box takes focus; the face only opens the drop-down
                // from its glyph overlay.
                face = face.focusable(false);
            } else {
                let handle = face_handle.clone();
                face = face
                    .track_focus(&face_focus)
                    .on_click(move |event, window, cx| {
                        // A Space typed into a type-ahead search does not open the list.
                        let typed = face_state
                            .update(cx, |state, _| std::mem::take(&mut state.search.space));
                        if !(typed && matches!(event, ClickEvent::Keyboard(_))) {
                            handle.show(window, cx);
                        }
                    });
            }
            let face = track_pointer(face, &pointer)
                .on_key_down(move |event, window, cx| {
                    if face_keys(event, window, cx) {
                        cx.stop_propagation();
                    }
                })
                .relative()
                .flex()
                .items_stretch()
                .justify_start()
                .min_h(px(min_height))
                .min_w(px(min_w))
                .pl(px(border.left))
                .pt(px(border.top))
                .pr(px(border.right))
                .pb(px(border.bottom))
                .font(face_text.font())
                .text_size(face_text.size)
                .line_height(line_height)
                .child(face_paint)
                .child(content);
            let face = match width {
                Some(width) => face.w(px(width)),
                // The face fills the control (as wide as its header, or its container
                // when stretched).
                None => face.flex_1(),
            };
            if editable {
                let handle = face_handle.clone();
                let background = match overlay_state {
                    CommonState::PointerOver => {
                        Some(keys::COMBO_BOX_DROP_DOWN_BACKGROUND_POINTER_OVER)
                    }
                    CommonState::Pressed => {
                        Some(keys::COMBO_BOX_DROP_DOWN_BACKGROUND_POINTER_PRESSED)
                    }
                    _ => None,
                };
                let overlay_radius = CornerRadius::uniform(
                    face_theme
                        .corner_radius(keys::COMBO_BOX_DROP_DOWN_BUTTON_BACKGROUND_CORNER_RADIUS)
                        .top_left,
                );
                let overlay = div()
                    .id("drop-down-overlay")
                    .absolute()
                    .top(px(OVERLAY_MARGIN))
                    .bottom(px(OVERLAY_MARGIN))
                    .right(px(OVERLAY_MARGIN))
                    .w(px(OVERLAY_WIDTH))
                    .rounded(px(overlay_radius.top_left))
                    .when_some(background, |overlay, key| {
                        overlay.bg(hsla(face_theme.color(key)))
                    })
                    .when(!disabled, |overlay| {
                        overlay.on_click(move |_, window, cx| {
                            // The text box takes focus, so the keyboard moves through the list.
                            if let Some(focus) = &text_focus {
                                focus.focus(window, cx);
                            }
                            handle.show(window, cx)
                        })
                    });
                face.child(track_pointer(overlay, &overlay_pointer))
                    .child(glyph)
            } else {
                face.child(glyph)
            }
        };

        // The drop-down.
        let viewport = window.viewport_size();
        let box_bounds = handle.target_bounds(cx);
        let content_margin = theme.thickness(keys::COMBO_BOX_DROPDOWN_CONTENT_MARGIN);
        let item_padding = item_style.thickness("Padding").unwrap_or_default();
        let item_height = f32::from(line_height)
            + item_padding.top
            + item_padding.bottom
            + ITEM_MARGIN.top
            + ITEM_MARGIN.bottom;
        let mut chrome = PresenterChrome {
            chrome: Chrome {
                background: theme.brush(keys::COMBO_BOX_DROP_DOWN_BACKGROUND),
                background_sizing: BackgroundSizing::InnerBorderEdge,
                border_brush: theme.brush(keys::COMBO_BOX_DROP_DOWN_BORDER_BRUSH),
                border_thickness: theme.thickness(keys::COMBO_BOX_DROPDOWN_BORDER_THICKNESS),
                corner_radius: theme.corner_radius(keys::OVERLAY_CORNER_RADIUS),
            },
            padding: theme.thickness(keys::COMBO_BOX_DROPDOWN_BORDER_PADDING),
            min_width: None,
            max_width: None,
            min_height: None,
            max_height: None,
        };
        let layout = box_bounds.map(|bounds| {
            drop_down_layout(
                DropDownMetrics {
                    item_count: count,
                    item_height,
                    content_margin: (content_margin.top, content_margin.bottom),
                    border: (
                        chrome.chrome.border_thickness.top,
                        chrome.chrome.border_thickness.bottom,
                    ),
                    max_height: style.number("MaxDropDownHeight").unwrap_or(f64::INFINITY) as f32,
                    max_items: theme.double(keys::COMBO_BOX_POPUP_MAX_NUMBER_OF_ITEMS) as usize,
                    max_items_on_one_side: theme.double(
                        keys::COMBO_BOX_POPUP_MAX_NUMBER_OF_ITEMS_THAT_CAN_BE_SHOWN_ON_ONE_SIDE,
                    ) as usize,
                    box_top: f32::from(bounds.top()),
                    box_height: f32::from(bounds.size.height),
                    window_height: f32::from(viewport.height),
                },
                selected,
                self.editable,
            )
        });
        let (offset, list_height) = match (box_bounds, layout) {
            (Some(bounds), Some(layout)) => {
                // Left-aligned with the box, shifted left when it would overflow the window.
                let x = f32::from(bounds.left())
                    .min(f32::from(viewport.width - bounds.size.width))
                    .max(0.0);
                (
                    point(px(x) - bounds.left(), px(layout.top) - bounds.top()),
                    layout.height
                        - chrome.chrome.border_thickness.top
                        - chrome.chrome.border_thickness.bottom,
                )
            }
            _ => (point(px(0.0), px(0.0)), 0.0),
        };
        if open
            && !was_open
            && let Some(layout) = layout
        {
            state
                .read(cx)
                .scroll
                .scroll_to_top_of_item(layout.first_visible);
        }
        let popup_width = box_bounds.map(|bounds| bounds.size.width);
        chrome.min_width = popup_width.map(f32::from);
        chrome.max_width = popup_width.map(|width| f32::from(width.max(viewport.width)));

        let list_state = state.clone();
        let list_selector = selector.clone();
        let list_items = items.clone();
        let list_theme = theme.clone();
        let list_id = self.id.clone();
        let list = move |handle: &FlyoutHandle, window: &mut Window, cx: &mut App| {
            let highlighted = list_state.read(cx).highlighted;
            let keyboard = list_state.read(cx).keyboard;
            let scroll = list_state.read(cx).scroll.clone();
            let rows: Vec<AnyElement> = list_items
                .iter()
                .enumerate()
                .map(|(index, text)| {
                    render_item(
                        &list_id,
                        index,
                        text.clone(),
                        selected == Some(index),
                        keyboard && highlighted == Some(index),
                        &list_theme,
                        &item_style,
                        line_height,
                        {
                            let selector = list_selector.clone();
                            let handle = handle.clone();
                            let edit = edit.clone();
                            move |window: &mut Window, cx: &mut App| {
                                if let Some(edit) = &edit {
                                    edit.update(cx, |edit, cx| edit.revert(cx));
                                }
                                selector.select(Some(index), window, cx);
                                handle.hide(window, cx);
                            }
                        },
                        {
                            let state = list_state.clone();
                            move |cx: &mut App| {
                                state.update(cx, |state, cx| {
                                    state.highlighted = Some(index);
                                    state.keyboard = false;
                                    cx.notify();
                                })
                            }
                        },
                        window,
                        cx,
                    )
                })
                .collect();
            div()
                .id((list_id.clone(), "list"))
                .role(Role::ListBox)
                .h(px(list_height))
                .flex()
                .flex_col()
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .pt(px(content_margin.top))
                .pb(px(content_margin.bottom))
                .text_color(hsla(list_theme.color(keys::COMBO_BOX_DROP_DOWN_FOREGROUND)))
                .children(rows)
        };

        let open_duration = gpui_winui_core::visual_state::duration(
            &theme,
            keys::CONTROL_NORMAL_ANIMATION_DURATION,
        );
        let close_duration =
            gpui_winui_core::visual_state::duration(&theme, keys::CONTROL_FAST_ANIMATION_DURATION);
        let spline = key_spline_points(&theme, keys::CONTROL_FAST_OUT_SLOW_IN_KEY_SPLINE);
        let host_keys = open_keys.clone();
        let host = FlyoutHost::new((self.id.clone(), "drop-down"))
            .handle(handle.clone())
            .presenter(HostPresenter::Surface(Box::new(chrome)))
            .translation_z(elevation_depth(0))
            .motion(OverlayMotion::Fade {
                open: open_duration,
                close: close_duration,
                spline,
            })
            .show_mode(if self.editable {
                // The text box keeps focus while the list is open.
                FlyoutShowMode::Transient
            } else {
                FlyoutShowMode::Standard
            })
            .role(Role::ListBox)
            .offset(offset)
            .on_key_down(move |event, window, cx| host_keys(event, window, cx))
            .on_open_change(move |open, window, cx| {
                // Light dismiss commits the editable text (`OnClose`).
                if !open && let Some(commit) = &commit {
                    commit(false, window, cx);
                }
            })
            .target(target)
            .content(list);

        let header = self.header.map(|header| {
            let margin = theme.thickness(keys::COMBO_BOX_TOP_HEADER_MARGIN);
            div()
                .mb(px(margin.bottom))
                .mt(px(margin.top))
                .line_height(px(HEADER_LINE_HEIGHT))
                .text_color(hsla(theme.color(if disabled {
                    keys::COMBO_BOX_HEADER_FOREGROUND_DISABLED
                } else {
                    keys::COMBO_BOX_HEADER_FOREGROUND
                })))
                .child(header)
        });
        // The template Grid spans the header and the face across one column, so the
        // face is as wide as the wider of the two.
        let control = div()
            .flex()
            .flex_col()
            .items_stretch()
            .font(text_spec.font())
            .text_size(text_spec.size)
            .children(header)
            .child(host);
        if self.stretch {
            control.w_full()
        } else {
            // HorizontalAlignment="Left": the control keeps its own width.
            div().flex().flex_col().items_start().child(control)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_item(
    combo: &ElementId,
    index: usize,
    text: SharedString,
    selected: bool,
    keyboard_focused: bool,
    theme: &Theme,
    style: &gpui_winui_theme::Style,
    line_height: Pixels,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
    on_hover: impl Fn(&mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let id = ElementId::from(SharedString::from(format!("combo-item-{index}")));
    let pointer = pointer_state(
        (
            combo.clone(),
            SharedString::from(format!("combo-item-{index}-pointer")),
        ),
        window,
        cx,
    );
    let common = pointer.read(cx).common_state(false);
    let keys = item_keys(selected);
    let i = state_index(common);
    let padding = style.thickness("Padding").unwrap_or_default();
    let radius = style.corner_radius("CornerRadius").unwrap_or_default();
    let border = style.thickness("BorderThickness").unwrap_or_default();
    let focus_margin = style
        .thickness("FocusVisualMargin")
        .unwrap_or(Thickness::uniform(-3.0));
    let chrome = Chrome {
        background: theme.brush(keys.background[i]),
        background_sizing: BackgroundSizing::InnerBorderEdge,
        border_brush: theme.brush(keys.border[i]),
        border_thickness: border,
        corner_radius: radius,
    };
    let foreground = theme.color(keys.foreground[i]);
    let pill = selected.then(|| {
        let pressed = common == CommonState::Pressed;
        // `SelectedPressed` scales the pill to `ComboBoxItemPillMinScale` over
        // `ComboBoxItemScaleAnimationDuration`; the other states reset it at once.
        let scale = gpui_winui_core::visual_state::transition_value(
            (
                combo.clone(),
                SharedString::from(format!("combo-item-{index}-pill")),
            ),
            if pressed {
                theme.double(keys::COMBO_BOX_ITEM_PILL_MIN_SCALE) as f32
            } else {
                1.0
            },
            if pressed {
                gpui_winui_core::visual_state::duration(
                    theme,
                    keys::COMBO_BOX_ITEM_SCALE_ANIMATION_DURATION,
                )
            } else {
                std::time::Duration::ZERO
            },
            gpui_winui_core::visual_state::KeySpline {
                p1: (0.0, 0.0),
                p2: (0.0, 1.0),
            },
            window,
            cx,
        );
        (
            theme.color(keys::COMBO_BOX_ITEM_PILL_FILL_BRUSH),
            theme.double(keys::COMBO_BOX_ITEM_PILL_WIDTH) as f32,
            theme.double(keys::COMBO_BOX_ITEM_PILL_HEIGHT) as f32 * scale,
            theme.corner_radius(keys::COMBO_BOX_ITEM_PILL_CORNER_RADIUS),
        )
    });
    let focus_theme = keyboard_focused.then(|| theme.clone());
    let paint = canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            chrome.paint(bounds, window);
            if let Some((fill, width, height, radius)) = pill {
                let pill = Bounds {
                    origin: point(bounds.origin.x, bounds.center().y - px(height / 2.0)),
                    size: gpui::size(px(width), px(height)),
                };
                window.paint_quad(
                    gpui::fill(pill, hsla(fill))
                        .corner_radii(gpui_winui_core::paint::corners(radius)),
                );
            }
            if let Some(theme) = &focus_theme {
                paint_focus_visual(bounds, radius, focus_margin, theme, window);
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full();
    let button = gpui_base::Button::new(id)
        .focusable(false)
        .role(Role::ListBoxOption)
        .accessibility_label(text.clone())
        .aria_selected(selected)
        .on_click(move |_, window, cx| on_click(window, cx));
    let button = track_pointer(button, &pointer);
    div()
        .flex()
        .flex_col()
        .on_mouse_move(move |_, _, cx| on_hover(cx))
        .child(
            button
                .relative()
                .flex()
                .items_center()
                .justify_start()
                .ml(px(ITEM_MARGIN.left))
                .mr(px(ITEM_MARGIN.right))
                .mt(px(ITEM_MARGIN.top))
                .mb(px(ITEM_MARGIN.bottom))
                .pl(px(padding.left + border.left))
                .pr(px(padding.right + border.right))
                .pt(px(padding.top + border.top))
                .pb(px(padding.bottom + border.bottom))
                .line_height(line_height)
                .text_color(hsla(foreground))
                .child(paint)
                .child(div().overflow_hidden().whitespace_nowrap().child(text)),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn metrics(count: usize) -> DropDownMetrics {
        DropDownMetrics {
            item_count: count,
            item_height: 36.0,
            content_margin: (4.0, 4.0),
            border: (1.0, 1.0),
            max_height: 504.0,
            max_items: 15,
            max_items_on_one_side: 7,
            box_top: 300.0,
            box_height: 32.0,
            window_height: 800.0,
        }
    }

    #[test]
    fn typing_walks_through_the_items() {
        let items: Vec<SharedString> = ["Blue", "Green", " Gray", "grape"].map(Into::into).into();
        let mut search = Search::default();
        let start = Instant::now();
        let at = |seconds: f32| start + Duration::from_secs_f32(seconds);
        assert_eq!(search.find("g", &items, Some(0), at(0.0)), Some(1));
        // The same search goes on from the selected item, ignoring case and leading spaces.
        assert_eq!(search.find("r", &items, Some(1), at(0.5)), Some(1));
        assert_eq!(search.find("A", &items, Some(1), at(1.0)), Some(2));
        // After a pause it starts over behind the selected item, and wraps.
        assert_eq!(search.find("g", &items, Some(2), at(3.0)), Some(3));
        assert_eq!(search.find("g", &items, Some(3), at(5.0)), Some(1));
        assert_eq!(search.find("x", &items, Some(1), at(7.0)), None);
        assert_eq!(search.find("x", &[], None, at(9.0)), None);
    }

    #[test]
    fn selected_item_is_laid_over_the_box() {
        let layout = drop_down_layout(metrics(4), Some(2), false);
        // Item 2's center is the box's center.
        let item_top = layout.top + 1.0 + 4.0 + 2.0 * 36.0;
        assert_eq!(item_top + 18.0, 316.0);
        assert_eq!(layout.first_visible, 0);
        assert_eq!(layout.height, 4.0 * 36.0 + 10.0);
    }

    #[test]
    fn no_selection_centers_the_middle_item() {
        let layout = drop_down_layout(metrics(4), None, false);
        let item_top = layout.top + 5.0 + 2.0 * 36.0;
        assert_eq!(item_top + 18.0, 316.0);
    }

    #[test]
    fn long_lists_scroll_and_cap_at_max_height() {
        let layout = drop_down_layout(metrics(14), Some(12), false);
        assert!(layout.height <= 504.0);
        assert_eq!(layout.height, 13.0 * 36.0 + 10.0);
        assert_eq!(layout.first_visible, 12 - 11);
    }

    #[test]
    fn editable_opens_below() {
        let layout = drop_down_layout(metrics(3), Some(1), true);
        assert_eq!(layout.top, 332.0);
    }

    #[test]
    fn an_editable_drop_down_stays_in_a_short_window() {
        let metrics = DropDownMetrics {
            item_count: 14,
            item_height: 40.0,
            content_margin: (4.0, 4.0),
            border: (1.0, 1.0),
            max_height: 504.0,
            max_items: 15,
            max_items_on_one_side: 7,
            box_top: 300.0,
            box_height: 32.0,
            window_height: 500.0,
        };
        let above = drop_down_layout(metrics, None, true);
        assert_eq!((above.top, above.height), (10.0, 290.0));
        let below = drop_down_layout(
            DropDownMetrics {
                box_top: 100.0,
                ..metrics
            },
            None,
            true,
        );
        assert_eq!((below.top, below.height), (132.0, 330.0));
    }
}
