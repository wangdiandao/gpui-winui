//! `AutoSuggestBox`.
//!
//! Port of `DefaultAutoSuggestBoxStyle` and `AutoSuggestBoxTextBoxStyle` in
//! `controls/dev/AutoSuggestBox/AutoSuggestBox_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`). The `TextBox` part uses
//! the text control template (see [`super::field`]) with a `DeleteButton`
//! (`Width="32"`, `AutoSuggestBoxDeleteButtonMargin`) and a `QueryButton`
//! (`Width="32"`, `Height="28"`, `Margin="2,0,0,0"`, `AutoSuggestBoxInnerButtonMargin`)
//! followed by an `AutoSuggestBoxRightButtonMargin` column. `SuggestionsPopup`
//! hosts a `ListView` (`AutoSuggestListMaxHeight`) in a border
//! (`AutoSuggestListMargin`, `AutoSuggestListBorderThemeThickness`,
//! `OverlayCornerRadius`). While it is open,
//! `AutoSuggestBoxHelper.KeepInteriorCornersSquare` squares the adjacent corners. A list
//! that does not fit below the box and has more room above it opens above, with the
//! suggestions reversed (`SuggestionListPosition::Above`, `ReversedVector`).
//!
//! Keyboard: Down/Up move the selection through the suggestions (past either end
//! returns to the typed text), Enter submits the query, Escape closes the list.

use std::{cell::Cell, rc::Rc};

use gpui::{
    App, Bounds, ElementId, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Pixels, RenderOnce, ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Window,
    canvas, deferred, div, prelude::FluentBuilder, px, relative,
};
use gpui_base::TestSupportExt;
use gpui_base::input::{Escape, InputAccessibility, InputMode, InputState, MoveDown, MoveUp};
use gpui_winui_core::{
    paint::{BackgroundSizing, Chrome, hsla},
    theme,
    visual_state::CommonState,
};
use gpui_winui_icons::Glyph;
use gpui_winui_theme::{Brush, CornerRadius, Theme, Thickness, keys, styles};

use super::field::{
    EditorHandlers, EditorHost, Field, FieldFont, FieldState, FieldStyle, HelperButton,
    content_width, editor_focus, sync_flags,
};
use super::text_box::DELETE_GLYPH;
use crate::common::{
    accelerator::{self, KeyboardAccelerator},
    pointer::{pointer_state, track_pointer},
};

/// `DeleteButton` and `QueryButton` `Width="32"`.
const HELPER_WIDTH: f32 = 32.0;
/// `QueryButton` `Height="28"`.
const QUERY_HEIGHT: f32 = 28.0;
/// `QueryButton` `Margin="2,0,0,0"`.
const QUERY_MARGIN_LEFT: f32 = 2.0;
/// `ListViewItem` `Padding="16,0,12,0"` (`DefaultListViewItemStyle`).
const ITEM_PADDING: Thickness = Thickness::new(16.0, 0.0, 12.0, 0.0);
/// The rounded `ListViewItemPresenter` draws its backplate inset by `4,2,4,2` and
/// its selection indicator `3` wide and `16` tall at the backplate's left edge
/// (`ListViewItemPresenter` chrome constants, not template resources).
const BACKPLATE_INSET: Thickness = Thickness::new(4.0, 2.0, 4.0, 2.0);
const INDICATOR_WIDTH: f32 = 3.0;
const INDICATOR_HEIGHT: f32 = 16.0;

/// `AutoSuggestionBoxTextChangeReason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextChangeReason {
    /// The user edited the text.
    UserInput,
    /// The text was set by the application.
    ProgrammaticChange,
    /// A suggestion was chosen and its text replaced the query.
    SuggestionChosen,
}

/// `AutoSuggestBoxQuerySubmittedEventArgs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuerySubmitted {
    /// `QueryText`.
    pub query_text: SharedString,
    /// `ChosenSuggestion`: the index of the chosen suggestion, if any.
    pub chosen_suggestion: Option<usize>,
}

type TextChanged = Rc<dyn Fn(&SharedString, TextChangeReason, &mut Window, &mut App)>;
type SuggestionChosen = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type QueryHandler = Rc<dyn Fn(&QuerySubmitted, &mut Window, &mut App)>;

#[derive(Default)]
struct Model {
    /// The text the user typed before navigating the suggestions.
    user_text: SharedString,
    selected: Option<usize>,
    open: bool,
    /// The box in the window, from its last frame.
    bounds: Rc<Cell<Bounds<Pixels>>>,
    /// Whether the list is above the box, in reverse order.
    above: bool,
    scroll: ScrollHandle,
    suggestions: Vec<SharedString>,
    update_text_on_select: bool,
    on_text_changed: Option<TextChanged>,
    on_suggestion_chosen: Option<SuggestionChosen>,
    on_query_submitted: Option<QueryHandler>,
}

impl Model {
    /// Scrolls the list to the suggestion `index`.
    fn scroll_to(&self, index: usize) {
        self.scroll.scroll_to_item(if self.above {
            self.suggestions.len().saturating_sub(index + 1)
        } else {
            index
        });
    }
}

#[derive(Clone)]
struct Controller {
    model: Entity<Model>,
    editor: Entity<InputState>,
}

impl Controller {
    fn text_changed(
        &self,
        text: &SharedString,
        reason: TextChangeReason,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(handler) = self.model.read(cx).on_text_changed.clone() {
            handler(text, reason, window, cx);
        }
    }

    fn set_text(
        &self,
        text: SharedString,
        reason: TextChangeReason,
        window: &mut Window,
        cx: &mut App,
    ) {
        let value = text.clone();
        self.editor
            .update(cx, |state, cx| state.set_value(value, window, cx));
        self.text_changed(&text, reason, window, cx);
    }

    fn user_edit(&self, text: &SharedString, window: &mut Window, cx: &mut App) {
        self.model.update(cx, |model, cx| {
            model.user_text = text.clone();
            model.selected = None;
            model.open = true;
            model.scroll_to(0);
            cx.notify();
        });
        self.text_changed(text, TextChangeReason::UserInput, window, cx);
    }

    fn close(&self, cx: &mut App) {
        self.model.update(cx, |model, cx| {
            model.open = false;
            model.selected = None;
            cx.notify();
        });
    }

    /// Moves the keyboard selection by `delta`; past either end returns to the text box.
    fn navigate(&self, delta: isize, window: &mut Window, cx: &mut App) -> bool {
        let model = self.model.read(cx);
        let count = model.suggestions.len();
        if count == 0 {
            return false;
        }
        if !model.open {
            self.model.update(cx, |model, cx| {
                model.open = true;
                cx.notify();
            });
            return true;
        }
        // The keys follow the list as it is shown.
        let next = match (model.selected, (delta > 0) != model.above) {
            (None, true) => Some(0),
            (None, false) => Some(count - 1),
            (Some(i), true) => (i + 1 < count).then_some(i + 1),
            (Some(i), false) => i.checked_sub(1),
        };
        let update_text = model.update_text_on_select;
        let user_text = model.user_text.clone();
        let chosen = next.map(|i| model.suggestions[i].clone());
        let handler = model.on_suggestion_chosen.clone();
        self.model.update(cx, |model, cx| {
            model.selected = next;
            model.scroll_to(next.unwrap_or(0));
            cx.notify();
        });
        match (next, chosen) {
            (Some(i), Some(text)) => {
                if let Some(handler) = handler {
                    handler(i, window, cx);
                }
                if update_text {
                    self.set_text(text, TextChangeReason::SuggestionChosen, window, cx);
                }
            }
            _ => {
                if update_text {
                    self.set_text(user_text, TextChangeReason::ProgrammaticChange, window, cx);
                }
            }
        }
        true
    }

    fn submit(&self, chosen: Option<usize>, window: &mut Window, cx: &mut App) {
        let query_text = self.editor.read(cx).value();
        let handler = self.model.read(cx).on_query_submitted.clone();
        self.close(cx);
        if let Some(handler) = handler {
            handler(
                &QuerySubmitted {
                    query_text,
                    chosen_suggestion: chosen,
                },
                window,
                cx,
            );
        }
    }

    /// A suggestion was clicked: `SuggestionChosen`, then `QuerySubmitted`.
    fn choose(&self, index: usize, window: &mut Window, cx: &mut App) {
        let model = self.model.read(cx);
        let Some(text) = model.suggestions.get(index).cloned() else {
            return;
        };
        let update_text = model.update_text_on_select;
        if let Some(handler) = model.on_suggestion_chosen.clone() {
            handler(index, window, cx);
        }
        if update_text {
            self.set_text(text.clone(), TextChangeReason::SuggestionChosen, window, cx);
            self.model.update(cx, |model, _| model.user_text = text);
        }
        self.submit(Some(index), window, cx);
    }
}

/// A WinUI `AutoSuggestBox`: a text box that shows suggestions while the user types.
///
/// ```
/// use gpui_winui_controls::text::AutoSuggestBox;
///
/// let search = AutoSuggestBox::new("search")
///     .placeholder("Search")
///     .suggestions(["Button", "CheckBox"])
///     .on_query_submitted(|query, _, _| println!("{query:?}"));
/// ```
#[derive(IntoElement)]
pub struct AutoSuggestBox {
    id: ElementId,
    text: Option<SharedString>,
    header: Option<SharedString>,
    placeholder: Option<SharedString>,
    description: Option<SharedString>,
    query_icon: Option<Glyph>,
    suggestions: Vec<SharedString>,
    disabled: bool,
    update_text_on_select: bool,
    width: Option<f32>,
    max_width: Option<f32>,
    accessibility_label: Option<SharedString>,
    keyboard_accelerators: Vec<KeyboardAccelerator>,
    on_text_changed: Option<TextChanged>,
    on_suggestion_chosen: Option<SuggestionChosen>,
    on_query_submitted: Option<QueryHandler>,
}

impl AutoSuggestBox {
    /// Creates an auto-suggest box. Its state is retained under `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            text: None,
            header: None,
            placeholder: None,
            description: None,
            query_icon: None,
            suggestions: Vec::new(),
            disabled: false,
            update_text_on_select: true,
            width: None,
            max_width: None,
            accessibility_label: None,
            keyboard_accelerators: Vec::new(),
            on_text_changed: None,
            on_suggestion_chosen: None,
            on_query_submitted: None,
        }
    }

    /// Sets `Text`. When it differs from the shown text the box adopts it
    /// (`TextChangeReason::ProgrammaticChange`).
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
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

    /// Sets `QueryIcon` (for example `glyphs::FIND` for `QueryIcon="Find"`).
    pub fn query_icon(mut self, glyph: Glyph) -> Self {
        self.query_icon = Some(glyph);
        self
    }

    /// Sets `ItemsSource`: the suggestions, displayed by their text.
    pub fn suggestions(
        mut self,
        suggestions: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.suggestions = suggestions.into_iter().map(Into::into).collect();
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets `UpdateTextOnSelect` (default `true`).
    pub fn update_text_on_select(mut self, update: bool) -> Self {
        self.update_text_on_select = update;
        self
    }

    /// Sets `Width`.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Sets `MaxWidth`; the box stretches up to it.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width);
        self
    }

    /// Sets the accessible name (`AutomationProperties.Name`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Adds a `KeyboardAccelerator` that moves focus to the box.
    pub fn keyboard_accelerator(mut self, accelerator: KeyboardAccelerator) -> Self {
        self.keyboard_accelerators.push(accelerator);
        self
    }

    /// Handles `TextChanged` with the new text and the reason.
    pub fn on_text_changed(
        mut self,
        handler: impl Fn(&SharedString, TextChangeReason, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_text_changed = Some(Rc::new(handler));
        self
    }

    /// Handles `SuggestionChosen` with the index of the suggestion.
    pub fn on_suggestion_chosen(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_suggestion_chosen = Some(Rc::new(handler));
        self
    }

    /// Handles `QuerySubmitted`.
    pub fn on_query_submitted(
        mut self,
        handler: impl Fn(&QuerySubmitted, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_query_submitted = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for AutoSuggestBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let host =
            EditorHost::<InputMode>::get((self.id.clone(), "editor"), window, cx, InputState::new);
        let editor = host.read(cx).state.clone();
        let model = window.use_keyed_state((self.id.clone(), "model"), cx, |_, _| Model::default());
        let controller = Controller {
            model: model.clone(),
            editor: editor.clone(),
        };
        let suggestions_changed = model.read(cx).suggestions != self.suggestions;
        model.update(cx, |model, _| {
            model.suggestions = self.suggestions.clone();
            if suggestions_changed {
                model.selected = None;
                model.scroll_to(0);
            }
            model.update_text_on_select = self.update_text_on_select;
            model.on_text_changed = self.on_text_changed.clone();
            model.on_suggestion_chosen = self.on_suggestion_chosen.clone();
            model.on_query_submitted = self.on_query_submitted.clone();
        });
        if let Some(text) = &self.text {
            let current = editor.read(cx);
            if current.value() != *text && !current.is_composing() {
                let text = text.clone();
                editor.update(cx, |state, cx| state.set_value(text.clone(), window, cx));
                model.update(cx, |model, _| model.user_text = text);
            }
        }
        sync_flags(&editor, self.disabled, false, cx);

        let changed = controller.clone();
        let enter = controller.clone();
        let focus_change = controller.clone();
        host.read(cx).set_handlers(EditorHandlers {
            changed: Some(Rc::new(move |text, window, cx| {
                changed.user_edit(text, window, cx)
            })),
            enter: Some(Rc::new(move |window, cx| {
                let chosen = enter.model.read(cx).selected;
                enter.submit(chosen, window, cx);
            })),
            focus: Some(Rc::new(move |focused, _, cx| {
                if !focused {
                    focus_change.close(cx);
                }
            })),
        });

        let value = editor.read(cx).value();
        let focus = editor_focus(&editor, cx);
        let accelerator_focus = focus.clone();
        accelerator::register(
            (self.id.clone(), "accelerators"),
            &self.keyboard_accelerators,
            !self.disabled,
            move |window, cx| accelerator_focus.focus(window, cx),
            window,
            cx,
        );
        let focused = focus.is_focused(window);
        let open = focused && model.read(cx).open && !self.suggestions.is_empty() && !self.disabled;
        let style = FieldStyle::new(
            &theme.control_style("TextBox", Some(styles::AUTO_SUGGEST_BOX_TEXT_BOX_STYLE)),
            &theme,
        );
        let asb_style = theme.control_style(
            "AutoSuggestBox",
            Some(styles::DEFAULT_AUTO_SUGGEST_BOX_STYLE),
        );
        let corner = super::field::FieldStyle::new(&asb_style, &theme).corner_radius;
        let font = FieldFont::new(&theme, None, None, false);
        let measured = if self.width.is_none() && self.max_width.is_none() {
            content_width(&font, &value, self.placeholder.as_ref(), window)
        } else {
            px(0.0)
        };
        let pointer = pointer_state((self.id.clone(), "pointer"), window, cx);
        let field_state = FieldState::new(self.disabled, focused, pointer.read(cx).hovered);
        let control_radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS);

        let mut trailing = Vec::new();
        if focused && !self.disabled && !value.is_empty() {
            let clear = controller.clone();
            let mut button = HelperButton::new(
                (self.id.clone(), "DeleteButton"),
                DELETE_GLYPH.char(),
                theme.double(keys::AUTO_SUGGEST_BOX_ICON_FONT_SIZE) as f32,
            );
            button.margin = theme.thickness(keys::AUTO_SUGGEST_BOX_DELETE_BUTTON_MARGIN);
            button.width = Some(HELPER_WIDTH);
            button.border_thickness = style.border_thickness;
            button.corner_radius = control_radius;
            button.on_click = Some(Rc::new(move |window, cx| {
                clear
                    .editor
                    .update(cx, |state, cx| state.set_value("", window, cx));
                clear.user_edit(&SharedString::default(), window, cx);
            }));
            trailing.push(button.into_any_element());
        }
        if let Some(icon) = self.query_icon {
            let submit = controller.clone();
            let inner = theme.thickness(keys::AUTO_SUGGEST_BOX_INNER_BUTTON_MARGIN);
            let mut button = HelperButton::new(
                (self.id.clone(), "QueryButton"),
                icon.char(),
                theme.double(keys::AUTO_SUGGEST_BOX_ICON_FONT_SIZE) as f32,
            );
            // The QueryButton inherits the TextBox foreground; `Focused` sets
            // TextControlButtonForeground.
            button.colors.foreground.normal = if field_state == FieldState::Focused {
                keys::TEXT_CONTROL_BUTTON_FOREGROUND
            } else {
                field_state.foreground()
            };
            button.margin = Thickness::new(
                QUERY_MARGIN_LEFT + inner.left,
                inner.top,
                inner.right,
                inner.bottom,
            );
            button.width = Some(QUERY_MARGIN_LEFT + HELPER_WIDTH);
            button.height = Some(QUERY_HEIGHT);
            button.border_thickness = style.border_thickness;
            button.corner_radius = corner;
            button.disabled = self.disabled;
            button.on_click = Some(Rc::new(move |window, cx| {
                let chosen = submit.model.read(cx).selected;
                submit.submit(chosen, window, cx);
            }));
            trailing.push(div().flex().items_center().child(button).into_any_element());
        }
        // The fourth column: AutoSuggestBoxRightButtonMargin.
        trailing.push(
            div()
                .flex_none()
                .w(px(
                    theme.double(keys::AUTO_SUGGEST_BOX_RIGHT_BUTTON_MARGIN) as f32
                ))
                .into_any_element(),
        );

        let measured_bounds = model.read(cx).bounds.clone();
        let mut overlays = vec![
            canvas(
                move |bounds, _, _| measured_bounds.set(bounds),
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0()
            .size_full()
            .into_any_element(),
        ];
        let mut box_radius = None;
        if open {
            let room = self.place(&model, &theme, window, cx);
            box_radius = Some(if model.read(cx).above {
                CornerRadius::new(0.0, 0.0, corner.bottom_right, corner.bottom_left)
            } else {
                CornerRadius::new(corner.top_left, corner.top_right, 0.0, 0.0)
            });
            overlays.push(self.popup(&controller, &theme, room, window, cx));
        }

        let mut field = Field {
            id: self.id.clone(),
            style,
            font,
            header: self.header.clone(),
            header_margin: keys::AUTO_SUGGEST_BOX_TOP_HEADER_MARGIN,
            description: self.description.clone(),
            placeholder: self.placeholder.clone(),
            show_placeholder: value.is_empty(),
            disabled: self.disabled,
            focused,
            pointer,
            foreground: None,
            selection_highlight: None,
            width: self.width,
            min_width: None,
            height: None,
            content_width: measured,
            corner_radius: box_radius.or(Some(corner)),
            reserve_right: 0.0,
            trailing,
            overlays,
        };
        field.style.corner_radius = corner;
        let editor_style = field.editor_style(&theme, cx);
        let label = self
            .accessibility_label
            .clone()
            .or_else(|| self.header.clone());
        let placeholder = self.placeholder.clone();
        editor.update(cx, |state, _| {
            state.set_editor_style(editor_style);
            state.set_accessibility(
                InputAccessibility::new(Some(gpui::Role::ComboBox))
                    .with_label(label)
                    .with_placeholder(placeholder),
            );
        });
        let entity_id = editor.entity_id();
        let max_width = self.max_width;
        let stretch = self.width.is_none() && max_width.is_some();
        let keys_controller = controller.clone();
        let root = field.render(
            editor.into_any_element(),
            entity_id,
            focus,
            &theme,
            window,
            cx,
            move |frame| {
                let down = keys_controller.clone();
                let up = keys_controller.clone();
                let escape = keys_controller;
                frame
                    .capture_action(move |_: &MoveDown, window, cx| {
                        if down.navigate(1, window, cx) {
                            cx.stop_propagation();
                        }
                    })
                    .capture_action(move |_: &MoveUp, window, cx| {
                        if up.navigate(-1, window, cx) {
                            cx.stop_propagation();
                        }
                    })
                    .capture_action(move |_: &Escape, window, cx| {
                        let model = escape.model.read(cx);
                        if !model.open {
                            return;
                        }
                        let restore = (model.selected.is_some() && model.update_text_on_select)
                            .then(|| model.user_text.clone());
                        cx.stop_propagation();
                        escape.close(cx);
                        if let Some(text) = restore {
                            escape.set_text(text, TextChangeReason::ProgrammaticChange, window, cx);
                        }
                    })
            },
        );
        let root = match max_width {
            Some(max) => root.max_w(px(max)),
            None => root,
        };
        if stretch { root.w_full() } else { root }
    }
}

impl AutoSuggestBox {
    /// `MaximizeSuggestionAreaWithoutInputPane`: decides on which side of the box the list
    /// opens and returns the height there.
    fn place(&self, model: &Entity<Model>, theme: &Theme, window: &Window, cx: &mut App) -> f32 {
        let (bounds, was_above) = {
            let model = model.read(cx);
            (model.bounds.get(), model.above)
        };
        let border = theme.thickness(keys::AUTO_SUGGEST_LIST_BORDER_THEME_THICKNESS);
        let margin = theme.thickness(keys::AUTO_SUGGEST_LIST_MARGIN);
        let chrome = border.top + margin.top + border.bottom + margin.bottom;
        let list = (theme.double(keys::LIST_VIEW_ITEM_MIN_HEIGHT) as f32
            * self.suggestions.len() as f32)
            .min(theme.double(keys::AUTO_SUGGEST_LIST_MAX_HEIGHT) as f32);
        let room_above = f32::from(bounds.top()) - chrome;
        let room_below = f32::from(window.viewport_size().height - bounds.bottom()) - chrome;
        let above = room_below < list && room_above > room_below;
        if above != was_above {
            model.update(cx, |model, _| {
                model.above = above;
                model.scroll_to(model.selected.unwrap_or(0));
            });
        }
        if above { room_above } else { room_below }.max(0.0)
    }

    /// `SuggestionsPopup`, placed below or above the box and as wide as it.
    fn popup(
        &self,
        controller: &Controller,
        theme: &Theme,
        room: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::AnyElement {
        let model = controller.model.read(cx);
        let selected = model.selected;
        let above = model.above;
        let scroll = model.scroll.clone();
        let box_bounds = model.bounds.clone();
        let dismiss = controller.clone();
        let border = theme.thickness(keys::AUTO_SUGGEST_LIST_BORDER_THEME_THICKNESS);
        let margin = theme.thickness(keys::AUTO_SUGGEST_LIST_MARGIN);
        let list_padding = theme.thickness(keys::AUTO_SUGGEST_LIST_PADDING);
        let radius = theme.corner_radius(keys::OVERLAY_CORNER_RADIUS);
        let chrome = Chrome {
            background: theme.brush(keys::AUTO_SUGGEST_BOX_SUGGESTIONS_LIST_BACKGROUND),
            background_sizing: BackgroundSizing::InnerBorderEdge,
            border_brush: theme.brush(keys::AUTO_SUGGEST_BOX_SUGGESTIONS_LIST_BORDER_BRUSH),
            border_thickness: border,
            // KeepInteriorCornersSquare: the corners next to the box are square.
            corner_radius: if above {
                CornerRadius::new(radius.top_left, radius.top_right, 0.0, 0.0)
            } else {
                CornerRadius::new(0.0, 0.0, radius.bottom_right, radius.bottom_left)
            },
        };
        let item_height = theme.double(keys::LIST_VIEW_ITEM_MIN_HEIGHT) as f32;
        let item_radius = theme.corner_radius(keys::LIST_VIEW_ITEM_CORNER_RADIUS);
        let indicator_radius =
            theme.corner_radius(keys::LIST_VIEW_ITEM_SELECTION_INDICATOR_CORNER_RADIUS);
        let mut list = div()
            .id((self.id.clone(), "SuggestionsList"))
            .role(gpui::Role::ListBox)
            .flex()
            .flex_col()
            .max_h(px((theme.double(keys::AUTO_SUGGEST_LIST_MAX_HEIGHT)
                as f32)
                .min(room)))
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .ml(px(list_padding.left))
            .mr(px(list_padding.right));
        let mut suggestions: Vec<_> = self.suggestions.iter().enumerate().collect();
        if above {
            suggestions.reverse();
        }
        for (index, text) in suggestions {
            let item_id: ElementId = (
                self.id.clone(),
                SharedString::from(format!("suggestion-{index}")),
            )
                .into();
            let pointer = pointer_state((item_id.clone(), "pointer"), window, cx);
            let state = pointer.read(cx).common_state(false);
            let is_selected = selected == Some(index);
            let background = match (is_selected, state) {
                (false, CommonState::PointerOver) => keys::LIST_VIEW_ITEM_BACKGROUND_POINTER_OVER,
                (false, CommonState::Pressed) => keys::LIST_VIEW_ITEM_BACKGROUND_PRESSED,
                (false, _) => keys::LIST_VIEW_ITEM_BACKGROUND,
                (true, CommonState::PointerOver) => {
                    keys::LIST_VIEW_ITEM_BACKGROUND_SELECTED_POINTER_OVER
                }
                (true, CommonState::Pressed) => keys::LIST_VIEW_ITEM_BACKGROUND_SELECTED_PRESSED,
                (true, _) => keys::LIST_VIEW_ITEM_BACKGROUND_SELECTED,
            };
            let foreground = match (is_selected, state) {
                (false, CommonState::PointerOver) => keys::LIST_VIEW_ITEM_FOREGROUND_POINTER_OVER,
                (false, CommonState::Pressed) => keys::LIST_VIEW_ITEM_FOREGROUND_PRESSED,
                (false, _) => keys::LIST_VIEW_ITEM_FOREGROUND,
                (true, CommonState::PointerOver) => {
                    keys::LIST_VIEW_ITEM_FOREGROUND_SELECTED_POINTER_OVER
                }
                (true, CommonState::Pressed) => keys::LIST_VIEW_ITEM_FOREGROUND_SELECTED_PRESSED,
                (true, _) => keys::LIST_VIEW_ITEM_FOREGROUND_SELECTED,
            };
            let indicator = match state {
                CommonState::PointerOver => {
                    keys::LIST_VIEW_ITEM_SELECTION_INDICATOR_POINTER_OVER_BRUSH
                }
                CommonState::Pressed => keys::LIST_VIEW_ITEM_SELECTION_INDICATOR_PRESSED_BRUSH,
                _ => keys::LIST_VIEW_ITEM_SELECTION_INDICATOR_BRUSH,
            };
            let backplate = Chrome {
                background: theme.brush(background),
                background_sizing: BackgroundSizing::InnerBorderEdge,
                border_brush: Brush::Solid(gpui_winui_theme::Color::TRANSPARENT),
                border_thickness: Thickness::default(),
                corner_radius: item_radius,
            };
            let indicator_chrome = is_selected.then(|| Chrome {
                background: theme.brush(indicator),
                background_sizing: BackgroundSizing::InnerBorderEdge,
                border_brush: Brush::Solid(gpui_winui_theme::Color::TRANSPARENT),
                border_thickness: Thickness::default(),
                corner_radius: indicator_radius,
            });
            let choose = controller.clone();
            let item = div()
                .id(item_id)
                .role(gpui::Role::ListBoxOption)
                .aria_label(text.clone())
                .aria_selected(is_selected)
                .aria_position_in_set(index + 1)
                .aria_size_of_set(self.suggestions.len())
                .relative()
                .flex_none()
                .flex()
                .items_center()
                .min_h(px(item_height))
                .test_support()
                .pl(px(ITEM_PADDING.left))
                .pr(px(ITEM_PADDING.right))
                .text_color(hsla(theme.color(foreground)))
                .child(
                    canvas(
                        |b, _, _| b,
                        move |bounds, _, window, _| {
                            let inset = gpui::Bounds {
                                origin: gpui::point(
                                    bounds.origin.x + px(BACKPLATE_INSET.left),
                                    bounds.origin.y + px(BACKPLATE_INSET.top),
                                ),
                                size: gpui::size(
                                    bounds.size.width
                                        - px(BACKPLATE_INSET.left + BACKPLATE_INSET.right),
                                    bounds.size.height
                                        - px(BACKPLATE_INSET.top + BACKPLATE_INSET.bottom),
                                ),
                            };
                            backplate.paint(inset, window);
                            if let Some(indicator) = &indicator_chrome {
                                let pill = gpui::Bounds {
                                    origin: gpui::point(
                                        inset.origin.x,
                                        inset.origin.y
                                            + (inset.size.height - px(INDICATOR_HEIGHT)) / 2.0,
                                    ),
                                    size: gpui::size(px(INDICATOR_WIDTH), px(INDICATOR_HEIGHT)),
                                };
                                indicator.paint(pill, window);
                            }
                        },
                    )
                    .absolute()
                    .inset_0()
                    .size_full(),
                )
                .child(
                    div()
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(text.clone()),
                );
            let item = track_pointer(item, &pointer)
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .on_click(move |_, window, cx| choose.choose(index, window, cx));
            list = list.child(item);
        }
        let container = div()
            .id((self.id.clone(), "SuggestionsContainer"))
            .occlude()
            .relative()
            .w_full()
            .pl(px(border.left + margin.left))
            .pt(px(border.top + margin.top))
            .pr(px(border.right + margin.right))
            .pb(px(border.bottom + margin.bottom))
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_mouse_down_out(move |event, _, cx| {
                // Pressing elsewhere takes the focus from a XAML text box, which closes the
                // list; GPUI keeps the focus.
                if !box_bounds.get().contains(&event.position) {
                    dismiss.close(cx);
                }
            })
            .child(
                canvas(
                    |b, _, _| b,
                    move |bounds, _, window, _| chrome.paint(bounds, window),
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(list);
        div()
            .absolute()
            .left_0()
            .right_0()
            .map(|popup| {
                if above {
                    popup.bottom(relative(1.0))
                } else {
                    popup.top(relative(1.0))
                }
            })
            .child(deferred(container).with_priority(gpui_base::POPUP_PRIORITY))
            .into_any_element()
    }
}
