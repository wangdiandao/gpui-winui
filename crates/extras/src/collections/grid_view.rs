//! WinUI 3 `GridView` responsive wrapping tile grid with selection modes and Fluent check badge.

use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, Axis, ElementId, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_components::display::{Icon, TextBlock};
use gpui_winui_foundation::{
    A11yDisabledExt as _, ColorRole, Density, TypeRole, current_winui_theme, move_roving_focus,
    resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::{
    collections::list_view::{ListSelectionMode, compute_next_selection},
    support::{
        apply_a11y, focus_visual_overlay, is_activation_key, is_keyboard_focused,
        is_primary_shortcut_modifier, row_for_direction,
    },
};

type SelectionChangeHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
type ItemClickHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// One tile item displayed inside a [`GridView`].
pub struct GridViewItem {
    /// Stable unique identifier reported in selection callbacks.
    pub id: SharedString,
    /// Primary title displayed on the tile.
    pub title: SharedString,
    /// Optional secondary subtitle displayed beneath `title`.
    pub subtitle: Option<SharedString>,
    /// Optional leading Fluent icon rendered in the tile header.
    pub icon: Option<IconName>,
    /// Optional custom body element rendered inside the tile.
    pub content: Option<AnyElement>,
    /// Disables selection and activation for this tile.
    pub disabled: bool,
    /// Optional accessible name override (defaults to `title`).
    pub accessibility_label: Option<SharedString>,
    /// Optional Windows UIA `AutomationId`.
    pub accessibility_id: Option<SharedString>,
}

impl GridViewItem {
    /// Creates a new enabled [`GridViewItem`] with a stable `id` and `title`.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            icon: None,
            content: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
        }
    }

    /// Sets secondary caption text below the title.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets a Fluent icon for the tile.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Supplies custom content rendered inside the tile body.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Disables this tile.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible label exposed to assistive technology.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for this tile.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
}

#[derive(Default)]
struct GridViewInternalState {
    focus_handles: Vec<FocusHandle>,
    anchor_index: Option<usize>,
}

/// WinUI 3 `GridView` rendering a responsive wrapping grid of selectable Fluent tiles.
#[derive(IntoElement)]
pub struct GridView {
    id: ElementId,
    items: Vec<GridViewItem>,
    selection_mode: ListSelectionMode,
    selected_ids: Vec<SharedString>,
    tile_width: Option<Pixels>,
    tile_min_height: Option<Pixels>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_selection_change: Option<SelectionChangeHandler>,
    on_item_click: Option<ItemClickHandler>,
}

impl GridView {
    /// Creates a new [`GridView`] with [`ListSelectionMode::Single`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            selection_mode: ListSelectionMode::Single,
            selected_ids: Vec::new(),
            tile_width: None,
            tile_min_height: None,
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            on_selection_change: None,
            on_item_click: None,
        }
    }

    /// Appends a [`GridViewItem`].
    pub fn item(mut self, item: GridViewItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`GridViewItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = GridViewItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Sets the selection mode (`None`, `Single`, `Multiple`, `Extended`).
    pub fn selection_mode(mut self, mode: ListSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// Sets a single controlled selected tile identifier.
    pub fn selected_id(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.selected_ids = id.map(Into::into).into_iter().collect();
        self
    }

    /// Sets the controlled list of selected tile identifiers.
    pub fn selected_ids(mut self, ids: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.selected_ids = ids.into_iter().map(Into::into).collect();
        self
    }

    /// Overrides the fixed tile width (defaults to `168 epx` Standard / `140 epx` Compact).
    pub fn tile_width(mut self, width: impl Into<Pixels>) -> Self {
        self.tile_width = Some(width.into());
        self
    }

    /// Overrides the minimum tile height (defaults to `92 epx` Standard / `74 epx` Compact).
    pub fn tile_min_height(mut self, height: impl Into<Pixels>) -> Self {
        self.tile_min_height = Some(height.into());
        self
    }

    /// Disables all tiles in the grid.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible label for the grid container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` for the grid container.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a controlled callback invoked with the next selected tile IDs.
    pub fn on_selection_change(
        mut self,
        callback: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(callback));
        self
    }

    /// Registers a callback invoked when an enabled tile is activated.
    pub fn on_item_click(
        mut self,
        callback: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_item_click = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for GridView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = (*current_winui_theme(window, cx)).clone();
        let direction = theme.layout.direction;
        let is_compact = theme.layout.density == Density::Compact;
        let tile_width = self
            .tile_width
            .unwrap_or_else(|| px(if is_compact { 140.0 } else { 168.0 }));
        let tile_min_height = self
            .tile_min_height
            .unwrap_or_else(|| px(if is_compact { 74.0 } else { 92.0 }));
        let gap = px(theme.layout.metrics().item_spacing);

        let state_entity = window.use_keyed_state(
            ElementId::Name(format!("{}-grid-state", self.id).into()),
            cx,
            |_, _| GridViewInternalState::default(),
        );
        let item_count = self.items.len();
        state_entity.update(cx, |s, cx| {
            while s.focus_handles.len() < item_count {
                s.focus_handles.push(cx.focus_handle());
            }
            s.focus_handles.truncate(item_count);
        });
        let (focus_handles, anchor_index) = {
            let s = state_entity.read(cx);
            (s.focus_handles.clone(), s.anchor_index)
        };

        let all_ids: Vec<SharedString> = self.items.iter().map(|i| i.id.clone()).collect();
        let enabled_flags: Vec<bool> = self
            .items
            .iter()
            .map(|i| !self.disabled && !i.disabled)
            .collect();

        let accent = resolve_color_role(ColorRole::AccentFillDefault, &theme);
        let on_accent = resolve_color_role(ColorRole::TextOnAccentFillPrimary, &theme);
        let card_bg = resolve_color_role(ColorRole::CardBackgroundFillDefault, &theme);
        let card_hover = resolve_color_role(ColorRole::ControlFillSecondary, &theme);
        let card_active = resolve_color_role(ColorRole::ControlFillTertiary, &theme);
        let card_disabled = resolve_color_role(ColorRole::ControlFillDisabled, &theme);
        let card_border = resolve_color_role(ColorRole::CardStrokeDefault, &theme);

        let mut tiles = Vec::with_capacity(item_count);
        for (ix, item) in self.items.into_iter().enumerate() {
            let disabled = self.disabled || item.disabled;
            let selected = self.selection_mode != ListSelectionMode::None
                && self.selected_ids.iter().any(|id| id == &item.id);
            let focus_handle = focus_handles[ix].clone();
            let focus_visible = !disabled && is_keyboard_focused(&focus_handle, window);

            let fg_role = if disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillPrimary
            };
            let sub_role = if disabled {
                ColorRole::TextFillDisabled
            } else {
                ColorRole::TextFillSecondary
            };

            let tile_id = ElementId::Name(format!("{}-tile-{}", self.id, item.id).into());
            let a11y_label = item
                .accessibility_label
                .unwrap_or_else(|| item.title.clone());

            // Omit `aria_selected` so `accesskit_consumer::is_invocable()` exposes Windows UIA
            // `InvokePattern` on `Role::ListItem`, ensuring headless `Invoke()` / `click` activates tiles.
            let mut tile = apply_a11y(
                div().id(tile_id).test_support(),
                Role::ListItem,
                Some(a11y_label),
                item.subtitle.clone(),
                item.accessibility_id,
            )
            .aria_position_in_set(ix + 1)
            .aria_size_of_set(item_count)
            .relative()
            .w(tile_width)
            .min_h(tile_min_height)
            .p(px(if is_compact { 10.0 } else { 12.0 }))
            .rounded(px(4.0))
            .bg(if disabled { card_disabled } else { card_bg })
            .border(if selected { px(2.0) } else { px(1.0) })
            .border_color(if selected { accent } else { card_border })
            .flex()
            .flex_col()
            .justify_between()
            .gap(px(6.0));

            if !disabled {
                let all_ids = all_ids.clone();
                let current_selected = self.selected_ids.clone();
                let selection_mode = self.selection_mode;
                let state_entity = state_entity.clone();
                let on_selection_change = self.on_selection_change.clone();
                let on_item_click = self.on_item_click.clone();
                let item_id = item.id.clone();

                let activate = Rc::new(
                    move |ctrl: bool, shift: bool, window: &mut Window, cx: &mut App| {
                        if let Some(cb) = on_item_click.as_ref() {
                            cb(&item_id, window, cx);
                        }
                        if let Some((next, next_anchor)) = compute_next_selection(
                            selection_mode,
                            &all_ids,
                            &current_selected,
                            anchor_index,
                            ix,
                            ctrl,
                            shift,
                        ) {
                            state_entity.update(cx, |s, _| {
                                s.anchor_index = next_anchor;
                            });
                            if let Some(cb) = on_selection_change.as_ref() {
                                cb(&next, window, cx);
                            }
                        }
                        window.refresh();
                    },
                );

                let activate_click = activate.clone();
                let activate_a11y = activate.clone();
                let focus_handles = focus_handles.clone();
                let enabled_flags = enabled_flags.clone();

                tile = tile
                    .track_focus(&focus_handle)
                    .cursor_pointer()
                    .hover(move |s| s.bg(card_hover))
                    .active(move |s| s.bg(card_active))
                    .on_click(move |event, window, cx| {
                        let mods = event.modifiers();
                        activate_click(
                            is_primary_shortcut_modifier(mods, cx),
                            mods.shift,
                            window,
                            cx,
                        );
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        activate_a11y(false, false, window, cx);
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let key = event.keystroke.key.as_str();
                        if is_activation_key(key) {
                            let mods = event.keystroke.modifiers;
                            activate(
                                is_primary_shortcut_modifier(mods, cx),
                                mods.shift,
                                window,
                                cx,
                            );
                            cx.stop_propagation();
                            return;
                        }
                        let pairs: Vec<(&FocusHandle, bool)> = focus_handles
                            .iter()
                            .zip(enabled_flags.iter().copied())
                            .collect();
                        if move_roving_focus(&pairs, key, Axis::Horizontal, direction, window, cx)
                            .is_some()
                        {
                            cx.stop_propagation();
                        }
                    });
            }

            let mut header = row_for_direction(div().items_center().justify_between(), direction);
            if let Some(icon) = item.icon {
                header = header.child(Icon::new(icon).size(px(20.0)).filled(selected).color_spec(
                    if selected && !disabled {
                        ColorRole::AccentTextFillPrimary
                    } else {
                        fg_role
                    },
                ));
            } else {
                header = header.child(div());
            }

            if selected {
                header = header.child(
                    div()
                        .size(px(20.0))
                        .rounded(px(4.0))
                        .bg(accent)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            Icon::new(IconName::Checkmark)
                                .size(px(12.0))
                                .color(on_accent),
                        ),
                );
            }
            tile = tile.child(header);

            if let Some(content) = item.content {
                tile = tile.child(content);
            }

            let mut footer = div().flex().flex_col().gap(px(2.0)).child(
                TextBlock::new(item.title)
                    .type_role(TypeRole::BodyStrong)
                    .color(fg_role)
                    .truncate(true),
            );
            if let Some(subtitle) = item.subtitle {
                footer = footer.child(
                    TextBlock::new(subtitle)
                        .type_role(TypeRole::Caption)
                        .color(sub_role)
                        .truncate(true),
                );
            }
            tile = tile.child(footer);

            if let Some(overlay) = focus_visual_overlay(focus_visible, px(4.0), &theme) {
                tile = tile.child(overlay);
            }

            tiles.push(tile.a11y_disabled(disabled));
        }

        let container = apply_a11y(
            div().id(self.id).test_support(),
            Role::Grid,
            self.accessibility_label,
            None,
            self.accessibility_id,
        )
        .w_full()
        .flex_wrap()
        .gap(gap);

        row_for_direction(container, direction)
            .children(tiles)
            .a11y_disabled(self.disabled)
    }
}
