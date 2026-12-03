use std::{ops::Range, rc::Rc};

use gpui::{
    AccessibleAction, Anchor, App, Context, ElementId, Entity, FocusHandle, Focusable as _,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, ParentElement, Pixels, Render,
    RenderOnce, Role, SharedString, Size, StatefulInteractiveElement, Styled, Window, canvas, div,
    px, size,
};
use gpui_base::{
    LogicalStyledExt as _, Popup, RoleOverride, TestSupportExt as _, VirtualListScrollHandle,
    input::{InputAccessibility, InputBase, InputState},
    v_virtual_list,
};
use gpui_winui_foundation::{
    ColorRole, MaterialSurface, ThemeScope, TypeRole, current_winui_strings, current_winui_theme,
    logical_anchor, resolve_color_role, text_style,
};
use gpui_winui_icons::IconName;

use crate::{
    display::{Icon, TextBlock},
    inputs::chrome::{
        derived_child_a11y_id, derived_child_label, inline_icon_button, input_surface_fills,
        text_control_border, text_control_border_overlay, wrap_field_chrome,
    },
};

/// Reason why the text inside an [`AutoSuggestBox`] changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AutoSuggestReason {
    /// The user typed, edited, or cleared text directly.
    UserInput,
    /// Text was updated programmatically.
    ProgrammaticChange,
    /// The user selected a suggestion from the dropdown list.
    SuggestionChosen,
}

/// A single suggestion entry displayed in an [`AutoSuggestBox`] dropdown list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AutoSuggestItem {
    /// Stable identifier used for GPUI element IDs and Windows UIA `AutomationId` suffixes.
    pub id: SharedString,
    /// Primary visible label shown in the suggestion row and inserted on selection.
    pub label: SharedString,
    /// Optional secondary detail caption shown below or beside the label.
    pub detail: Option<SharedString>,
    /// Optional leading Fluent icon.
    pub icon: Option<IconName>,
}

impl AutoSuggestItem {
    /// Creates a suggestion item with explicit stable `id` and `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            detail: None,
            icon: None,
        }
    }

    /// Sets optional secondary caption text for this suggestion.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Sets an optional leading icon for this suggestion.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

impl From<&'static str> for AutoSuggestItem {
    fn from(value: &'static str) -> Self {
        Self::new(value, value)
    }
}

impl From<String> for AutoSuggestItem {
    fn from(value: String) -> Self {
        let shared = SharedString::from(value);
        Self::new(shared.clone(), shared)
    }
}

impl From<SharedString> for AutoSuggestItem {
    fn from(value: SharedString) -> Self {
        Self::new(value.clone(), value)
    }
}

type TextChangedHandler = Rc<dyn Fn(SharedString, AutoSuggestReason, &mut Window, &mut App)>;
type SuggestionChosenHandler = Rc<dyn Fn(&AutoSuggestItem, &mut Window, &mut App)>;
type QuerySubmittedHandler =
    Rc<dyn Fn(SharedString, Option<&AutoSuggestItem>, &mut Window, &mut App)>;

type ChooseIndexHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

struct SuggestPopupState {
    open: bool,
    was_focused: bool,
    highlighted: Option<usize>,
    last_value: SharedString,
    trigger_width: Pixels,
    scroll_handle: VirtualListScrollHandle,
    items: Rc<Vec<AutoSuggestItem>>,
    row_height: Pixels,
    parent_a11y_id: Option<SharedString>,
    on_choose: Option<ChooseIndexHandler>,
}

impl Default for SuggestPopupState {
    fn default() -> Self {
        Self {
            open: false,
            was_focused: false,
            highlighted: None,
            last_value: SharedString::default(),
            trigger_width: px(240.0),
            scroll_handle: VirtualListScrollHandle::new(),
            items: Rc::new(Vec::new()),
            row_height: px(36.0),
            parent_a11y_id: None,
            on_choose: None,
        }
    }
}

impl Render for SuggestPopupState {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let strings = current_winui_strings(window, cx);
        let items = self.items.clone();
        let row_height = self.row_height;
        let width = self.trigger_width.max(px(180.0));

        if items.is_empty() {
            return div()
                .w(width)
                .px(px(12.0))
                .py(px(10.0))
                .child(TextBlock::caption(strings.no_results.as_ref().to_owned()))
                .into_any_element();
        }

        let visible_rows = items.len().min(6) as f32;
        let list_height = px((f32::from(row_height) * visible_rows + 8.0).max(40.0));
        let item_sizes: Rc<Vec<Size<Pixels>>> = Rc::new(
            items
                .iter()
                .map(|_| size(width - px(8.0), row_height))
                .collect(),
        );
        let view = cx.entity().clone();
        let scroll_handle = self.scroll_handle.clone();

        div()
            .w(width)
            .h(list_height)
            .p(px(4.0))
            .child(
                v_virtual_list(
                    view,
                    "winui-autosuggest-vlist",
                    item_sizes,
                    move |this: &mut SuggestPopupState,
                          range: Range<usize>,
                          window: &mut Window,
                          cx: &mut Context<SuggestPopupState>| {
                        let theme = current_winui_theme(window, cx);
                        let hover_bg = resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
                        let active_bg = resolve_color_role(ColorRole::SubtleFillTertiary, &theme);
                        let selected_bg =
                            resolve_color_role(ColorRole::SubtleFillSecondary, &theme);
                        let accent_pill = resolve_color_role(ColorRole::AccentFillDefault, &theme);
                        let fg = resolve_color_role(ColorRole::TextFillPrimary, &theme);
                        let highlighted = this.highlighted;
                        let on_choose = this.on_choose.clone();
                        let parent_a11y_id = this.parent_a11y_id.clone();

                        range
                            .filter_map(|ix| {
                                let item = this.items.get(ix)?.clone();
                                let is_highlighted = highlighted == Some(ix);
                                let row_id =
                                    SharedString::from(format!("suggest-item-{}", item.id));
                                let row_a11y_id = parent_a11y_id
                                    .as_ref()
                                    .map(|p| SharedString::from(format!("{p}.item.{}", item.id)));
                                let on_choose_click = on_choose.clone();
                                let on_choose_a11y = on_choose.clone();

                                let mut row = div()
                                    .id(row_id)
                                    .test_support()
                                    .role(Role::ListBoxOption)
                                    .aria_label(item.label.clone())
                                    .aria_selected(is_highlighted)
                                    .w_full()
                                    .h(this.row_height)
                                    .px(px(8.0))
                                    .rounded(px(4.0))
                                    .cursor_pointer()
                                    .text_color(fg)
                                    .bg(if is_highlighted {
                                        selected_bg
                                    } else {
                                        gpui::transparent_black()
                                    })
                                    .hover(move |s| s.bg(hover_bg))
                                    .active(move |s| s.bg(active_bg))
                                    .flex_row_dir(cx)
                                    .items_center()
                                    .gap(px(8.0))
                                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                                        window.prevent_default();
                                        cx.stop_propagation();
                                    })
                                    .on_click(move |_, window, cx| {
                                        cx.stop_propagation();
                                        if let Some(ref cb) = on_choose_click {
                                            cb(ix, window, cx);
                                        }
                                    })
                                    .on_a11y_action(
                                        AccessibleAction::Click,
                                        move |_, window, cx| {
                                            if let Some(ref cb) = on_choose_a11y {
                                                cb(ix, window, cx);
                                            }
                                            window.refresh();
                                        },
                                    );

                                if let Some(a11y_id) = row_a11y_id {
                                    row = row.accessibility_id(a11y_id);
                                }

                                row = row.child(
                                    div()
                                        .w(px(3.0))
                                        .h(px(16.0))
                                        .rounded(px(2.0))
                                        .flex_shrink_0()
                                        .bg(if is_highlighted {
                                            accent_pill
                                        } else {
                                            gpui::transparent_black()
                                        }),
                                );

                                if let Some(icon) = item.icon {
                                    row = row.child(Icon::new(icon).size(px(14.0)));
                                }

                                let mut text_col = div().flex_1().min_w_0().flex().flex_col();
                                text_col =
                                    text_col.child(TextBlock::body(item.label).truncate(true));
                                if let Some(detail) = item.detail {
                                    text_col =
                                        text_col.child(TextBlock::caption(detail).truncate(true));
                                }
                                Some(row.child(text_col).into_any_element())
                            })
                            .collect::<Vec<_>>()
                    },
                )
                .track_scroll(&scroll_handle),
            )
            .into_any_element()
    }
}

/// WinUI 3 search and auto-complete text input with a virtualized suggestion `Popup`.
///
/// Supports query icon submission, inline clear button, keyboard arrow navigation, IME composition
/// veto via `InputState::is_composing()`, and `on_text_changed`, `on_suggestion_chosen`, and
/// `on_query_submitted` callbacks.
#[derive(IntoElement)]
pub struct AutoSuggestBox {
    id: ElementId,
    state: Entity<InputState>,
    suggestions: Vec<AutoSuggestItem>,
    header: Option<SharedString>,
    placeholder: Option<SharedString>,
    description: Option<SharedString>,
    error: Option<SharedString>,
    query_icon: Option<IconName>,
    show_no_results: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    on_text_changed: Option<TextChangedHandler>,
    on_suggestion_chosen: Option<SuggestionChosenHandler>,
    on_query_submitted: Option<QuerySubmittedHandler>,
}

impl AutoSuggestBox {
    /// Creates an [`AutoSuggestBox`] bound to a caller-owned `TextBoxState` (`InputState`).
    pub fn new(id: impl Into<ElementId>, state: &Entity<InputState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            suggestions: Vec::new(),
            header: None,
            placeholder: None,
            description: None,
            error: None,
            query_icon: Some(IconName::Search),
            show_no_results: false,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            focus_handle: None,
            on_text_changed: None,
            on_suggestion_chosen: None,
            on_query_submitted: None,
        }
    }

    /// Supplies the filtered suggestion items to display in the virtualized popup.
    pub fn suggestions<I>(mut self, items: impl IntoIterator<Item = I>) -> Self
    where
        I: Into<AutoSuggestItem>,
    {
        self.suggestions = items.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the WinUI 3 header label displayed above the box.
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets the placeholder text displayed when empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Sets helper description text displayed below the box.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets validation error text below the box.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Sets or hides the trailing query submit icon button (defaults to `Some(IconName::Search)`).
    pub fn query_icon(mut self, icon: Option<IconName>) -> Self {
        self.query_icon = icon;
        self
    }

    /// Shows the localized `"No results found"` row when open with zero matching suggestions.
    pub fn show_no_results(mut self, show: bool) -> Self {
        self.show_no_results = show;
        self
    }

    /// Disables editing and suggestion selection.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible name exposed to Windows UIA / AccessKit.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed via AccessKit `author_id`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Associates an external caller-owned [`FocusHandle`] with this control.
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    /// Callback invoked when the text changes due to user edits or choosing a suggestion.
    pub fn on_text_changed(
        mut self,
        handler: impl Fn(SharedString, AutoSuggestReason, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_text_changed = Some(Rc::new(handler));
        self
    }

    /// Callback invoked when the user chooses a suggestion from the dropdown list.
    pub fn on_suggestion_chosen(
        mut self,
        handler: impl Fn(&AutoSuggestItem, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_suggestion_chosen = Some(Rc::new(handler));
        self
    }

    /// Callback invoked when the user presses Enter, clicks a suggestion, or clicks the query icon.
    pub fn on_query_submitted(
        mut self,
        handler: impl Fn(SharedString, Option<&AutoSuggestItem>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_query_submitted = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for AutoSuggestBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let strings = current_winui_strings(window, cx);
        let metrics = theme.layout.metrics();
        let disabled = self.disabled;
        let effective_label = self
            .accessibility_label
            .clone()
            .or_else(|| self.header.clone())
            .or_else(|| Some(SharedString::from(strings.search.as_ref().to_owned())));

        let current_value = self.state.read(cx).value();
        let is_focused = self.state.read(cx).focus_handle(cx).is_focused(window) && !disabled;

        let placeholder_sync = self.placeholder.clone();
        let state_placeholder = self.state.read(cx).presentation().placeholder().clone();
        let a11y_placeholder = placeholder_sync
            .clone()
            .or_else(|| (!state_placeholder.is_empty()).then_some(state_placeholder.clone()));
        let a11y_label = effective_label.clone();
        let a11y_id = self.accessibility_id.clone();

        self.state.update(cx, |s, cx| {
            s.set_disabled(disabled, cx);
            if let Some(ref ph) = placeholder_sync
                && s.presentation().placeholder() != ph
            {
                s.set_placeholder(ph.clone(), window, cx);
            }
            s.set_accessibility(
                InputAccessibility::new(Some(Role::ComboBox))
                    .with_label(a11y_label)
                    .with_placeholder(a11y_placeholder)
                    .with_accessibility_id(a11y_id)
                    .with_value_exposed(true),
            );
        });

        let popup_state =
            window.use_keyed_state((self.id.clone(), "winui-autosuggest-popup"), cx, |_, _| {
                SuggestPopupState::default()
            });

        let suggestions_rc = Rc::new(self.suggestions);
        let row_height = px(metrics.list_item_height.clamp(30.0, 44.0));

        // Build shared selection handler for click or Enter confirmation.
        let choose_index: ChooseIndexHandler = {
            let items = suggestions_rc.clone();
            let input_state = self.state.clone();
            let popup_entity = popup_state.clone();
            let on_text_changed = self.on_text_changed.clone();
            let on_chosen = self.on_suggestion_chosen.clone();
            let on_submitted = self.on_query_submitted.clone();
            Rc::new(move |ix, window, cx| {
                let Some(item) = items.get(ix) else {
                    return;
                };
                let label = item.label.clone();
                input_state.update(cx, |s, cx| {
                    s.set_value(label.clone(), window, cx);
                    s.focus(window, cx);
                });
                popup_entity.update(cx, |st, cx| {
                    st.open = false;
                    st.highlighted = None;
                    st.last_value = label.clone();
                    cx.notify();
                });
                if let Some(ref cb) = on_text_changed {
                    cb(
                        label.clone(),
                        AutoSuggestReason::SuggestionChosen,
                        window,
                        cx,
                    );
                }
                if let Some(ref cb) = on_chosen {
                    cb(item, window, cx);
                }
                if let Some(ref cb) = on_submitted {
                    cb(label, Some(item), window, cx);
                }
            })
        };

        let text_did_change = popup_state.update(cx, |st, _| {
            st.items = suggestions_rc.clone();
            st.row_height = row_height;
            st.parent_a11y_id = self.accessibility_id.clone();
            st.on_choose = Some(choose_index.clone());
            if let Some(ix) = st.highlighted
                && ix >= st.items.len()
            {
                st.highlighted = st.items.len().checked_sub(1);
            }
            let changed = st.last_value != current_value;
            if changed {
                st.last_value = current_value.clone();
                if !disabled && (is_focused || !current_value.is_empty()) {
                    st.open = true;
                }
            }
            if st.was_focused && !is_focused && !changed {
                st.open = false;
                st.highlighted = None;
            }
            st.was_focused = is_focused;
            changed
        });

        if text_did_change && let Some(ref cb) = self.on_text_changed {
            cb(
                current_value.clone(),
                AutoSuggestReason::UserInput,
                window,
                cx,
            );
        }

        let (rest_fill, hover_fill) = input_surface_fills(&theme, is_focused, disabled);
        let text_color = resolve_color_role(
            if disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            },
            &theme,
        );
        let border = text_control_border(&theme, is_focused, disabled, self.error.is_some());
        let radius = px(4.0);
        let min_height = px(metrics.control_height);

        let show_clear = is_focused && !current_value.is_empty() && !disabled;
        let clear_button = show_clear.then(|| {
            let clear_label = derived_child_label(effective_label.as_ref(), strings.clear.as_ref());
            let clear_a11y_id = derived_child_a11y_id(self.accessibility_id.as_ref(), "clear");
            let input_state = self.state.clone();
            let popup_entity = popup_state.clone();
            let on_text_changed = self.on_text_changed.clone();
            inline_icon_button(
                (self.id.clone(), "clear"),
                IconName::Dismiss,
                px(12.0),
                clear_label,
                clear_a11y_id,
                None,
                disabled,
                &theme,
                None,
                window,
                move |window, cx| {
                    input_state.update(cx, |s, cx| {
                        s.clean(window, cx);
                        s.focus(window, cx);
                    });
                    popup_entity.update(cx, |st, cx| {
                        st.last_value = SharedString::default();
                        st.highlighted = None;
                        cx.notify();
                    });
                    if let Some(ref cb) = on_text_changed {
                        cb(
                            SharedString::default(),
                            AutoSuggestReason::UserInput,
                            window,
                            cx,
                        );
                    }
                },
            )
            .into_any_element()
        });

        let query_button = self.query_icon.map(|icon| {
            let query_label =
                derived_child_label(effective_label.as_ref(), strings.search.as_ref());
            let query_a11y_id = derived_child_a11y_id(self.accessibility_id.as_ref(), "submit");
            let input_state = self.state.clone();
            let popup_entity = popup_state.clone();
            let on_submitted = self.on_query_submitted.clone();
            inline_icon_button(
                (self.id.clone(), "query"),
                icon,
                px(14.0),
                query_label,
                query_a11y_id,
                None,
                disabled,
                &theme,
                None,
                window,
                move |window, cx| {
                    let query = input_state.read(cx).value();
                    popup_entity.update(cx, |st, cx| {
                        st.open = false;
                        cx.notify();
                    });
                    if let Some(ref cb) = on_submitted {
                        cb(query, None, window, cx);
                    }
                },
            )
            .into_any_element()
        });

        let mut frame = InputBase::new(self.id.clone())
            .role(RoleOverride::Presentational)
            .semantic_owner(self.state.entity_id())
            .focused(is_focused)
            .disabled(disabled)
            .relative()
            .w_full()
            .min_w_0()
            .min_h(min_height)
            .px(px(metrics.padding_horizontal.max(8.0)))
            .py(px(metrics.padding_vertical.min(4.0)))
            .rounded(radius)
            .bg(rest_fill)
            .text_color(text_color)
            .flex_row_dir(cx)
            .items_center()
            .gap(px(6.0));

        if let Some(handle) = self.focus_handle
            && self.state.read(cx).focus_handle(cx) != handle
        {
            frame = frame.track_focus(&handle);
        }

        if !disabled {
            let state_focus = self.state.clone();
            let popup_click = popup_state.clone();
            let state_key = self.state.clone();
            let popup_key = popup_state.clone();
            let items_key = suggestions_rc.clone();
            let choose_key = choose_index.clone();
            let on_submitted = self.on_query_submitted.clone();

            frame = frame
                .hover(move |s| s.bg(hover_fill))
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if !window.default_prevented() {
                        state_focus.update(cx, |s, cx| s.focus(window, cx));
                        popup_click.update(cx, |st, cx| {
                            if !st.items.is_empty() {
                                st.open = true;
                                cx.notify();
                            }
                        });
                    }
                })
                .capture_key_down(move |event: &KeyDownEvent, window, cx| {
                    // IME composition veto: never hijack Enter/Arrows/Escape during active IME composition.
                    if state_key.read(cx).is_composing() {
                        return;
                    }
                    match event.keystroke.key.as_str() {
                        "down" => {
                            if !items_key.is_empty() {
                                popup_key.update(cx, |st, cx| {
                                    st.open = true;
                                    let len = items_key.len();
                                    let next = match st.highlighted {
                                        Some(ix) => (ix + 1) % len,
                                        None => 0,
                                    };
                                    st.highlighted = Some(next);
                                    st.scroll_handle
                                        .scroll_to_item(next, gpui::ScrollStrategy::Nearest);
                                    cx.notify();
                                });
                                cx.stop_propagation();
                            }
                        }
                        "up" => {
                            if !items_key.is_empty() {
                                popup_key.update(cx, |st, cx| {
                                    st.open = true;
                                    let len = items_key.len();
                                    let next = match st.highlighted {
                                        Some(0) | None => len - 1,
                                        Some(ix) => ix - 1,
                                    };
                                    st.highlighted = Some(next);
                                    st.scroll_handle
                                        .scroll_to_item(next, gpui::ScrollStrategy::Nearest);
                                    cx.notify();
                                });
                                cx.stop_propagation();
                            }
                        }
                        "enter" => {
                            let selected_ix = {
                                let st = popup_key.read(cx);
                                if st.open { st.highlighted } else { None }
                            };
                            if let Some(ix) = selected_ix {
                                choose_key(ix, window, cx);
                            } else {
                                let query = state_key.read(cx).value();
                                popup_key.update(cx, |st, cx| {
                                    st.open = false;
                                    cx.notify();
                                });
                                if let Some(ref cb) = on_submitted {
                                    cb(query, None, window, cx);
                                }
                            }
                            cx.stop_propagation();
                        }
                        "escape" => {
                            let was_open = popup_key.read(cx).open;
                            if was_open {
                                popup_key.update(cx, |st, cx| {
                                    st.open = false;
                                    st.highlighted = None;
                                    cx.notify();
                                });
                                cx.stop_propagation();
                            }
                        }
                        _ => {}
                    }
                });
        }

        let editor_wrap = text_style(div().flex_1().min_w_0(), TypeRole::Body, window, cx)
            .text_color(text_color)
            .child(self.state);

        frame = frame.child(editor_wrap);
        if let Some(clear) = clear_button {
            frame = frame.child(clear);
        }
        if let Some(query_btn) = query_button {
            frame = frame.child(query_btn);
        }
        frame = frame.child(text_control_border_overlay(border, radius));

        // Measure trigger width so the suggestion popup matches the AutoSuggestBox width.
        let popup_measure = popup_state.clone();
        frame = frame.child(
            canvas(
                move |bounds, _, cx| {
                    let current_w = popup_measure.read(cx).trigger_width;
                    if (f32::from(bounds.size.width) - f32::from(current_w)).abs() > 0.5 {
                        popup_measure.update(cx, |st, _| {
                            st.trigger_width = bounds.size.width;
                        });
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        );

        let should_show_popup = popup_state.read(cx).open
            && !disabled
            && (!suggestions_rc.is_empty() || self.show_no_results);

        let anchor = logical_anchor(Anchor::TopLeft, theme.layout.direction);
        let mut popup = Popup::new((self.id, "popup"), frame)
            .w_full()
            .anchor(anchor)
            .offset(px(4.0));

        if should_show_popup {
            let popup_dismiss = popup_state.clone();
            let popup_surface = ThemeScope::inherit(
                MaterialSurface::flyout(
                    div()
                        .overflow_hidden()
                        .on_mouse_down_out(move |_, window, cx| {
                            popup_dismiss.update(cx, |st, cx| {
                                st.open = false;
                                st.highlighted = None;
                                cx.notify();
                            });
                            window.refresh();
                        })
                        .child(popup_state.clone()),
                    &theme,
                    window,
                ),
                window,
                cx,
            );
            popup = popup.content(popup_surface);
        }

        wrap_field_chrome(
            self.header,
            self.description,
            self.error,
            disabled,
            popup.into_any_element(),
        )
    }
}
