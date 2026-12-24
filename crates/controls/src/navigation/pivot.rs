//! `Pivot`, `PivotItem`, and `PivotHeaderItem`.
//!
//! Port of `DefaultPivotStyle`, `DefaultPivotHeaderItemStyle`, and
//! `DefaultPivotItemStyle` in `controls/dev/CommonStyles/Pivot_themeresources.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`), which replace the in-box
//! styles of `dxaml/xcp/dxaml/themes/generic.xaml`. The template stacks the
//! `TitleContentControl` above a header row (`HeaderClipper` with a
//! `PivotHeaderPanel`) and the `PivotItemPresenter`. Each `PivotHeaderItem` follows
//! the `SelectionStates` group: the foreground and background change with selection
//! and pointer state, and `SelectedPipe` is visible only while selected.
//!
//! Headers are laid out in item order (`HeaderStatic`): GPUI desktop windows have
//! no touch panning, so the header carousel never rotates. Behavior follows
//! `dxaml/phone/lib/Pivot_Partial.cpp`: the header row is one tab stop
//! (`FocusFollower` is the template focus target), Left/Right select the previous
//! or next item and wrap around, and clicking a header selects its item.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ElementId, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Pixels, Refineable as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};
use gpui_base::TestSupportExt as _;
use gpui_winui_core::{
    focus::paint_focus_visual,
    paint::{hsla, paint_background},
    text::TextSpec,
    theme,
    visual_state::CommonState,
};
use gpui_winui_theme::{CornerRadius, ResourceKey, ResourceValue, Theme, Thickness, keys};

use crate::common::{
    pointer::{keyboard_focused, pointer_state, retained_focus, track_pointer},
    style::StyleExt,
};

/// `SelectedPipe`: `Height="3"`, `Margin="0,0,0,2"`.
const PIPE_HEIGHT: f32 = 3.0;
const PIPE_BOTTOM_MARGIN: f32 = 2.0;

type SelectionHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// An item of a [`Pivot`] (`PivotItem`): a header and its content.
pub struct PivotItem {
    header: SharedString,
    content: Option<AnyElement>,
    disabled: bool,
}

impl PivotItem {
    /// An item with a header (`Header`).
    pub fn new(header: impl Into<SharedString>) -> Self {
        Self {
            header: header.into(),
            content: None,
            disabled: false,
        }
    }

    /// Sets the content shown while the item is selected.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Disables the item's header (`IsEnabled`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A WinUI `Pivot`: sections of a page, switched by their headers.
///
/// The selection is controlled: pass [`Pivot::selected_index`] and update it from
/// [`Pivot::on_selection_changed`].
#[derive(IntoElement)]
pub struct Pivot {
    id: ElementId,
    title: Option<SharedString>,
    items: Vec<PivotItem>,
    selected: usize,
    on_selection_changed: Option<SelectionHandler>,
    style: StyleRefinement,
}

impl Styled for Pivot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Pivot {
    /// Creates an empty pivot.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            items: Vec::new(),
            selected: 0,
            on_selection_changed: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the title (`Title`).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Appends an item.
    pub fn item(mut self, item: PivotItem) -> Self {
        self.items.push(item);
        self
    }

    /// Sets `SelectedIndex`.
    pub fn selected_index(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }

    /// Handles `SelectionChanged`; receives the newly selected index.
    pub fn on_selection_changed(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_changed = Some(Rc::new(handler));
        self
    }
}

fn font_family(theme: &Theme, key: ResourceKey) -> &'static str {
    match theme.resolve(key) {
        ResourceValue::FontFamily(family) => family,
        _ => "XamlAutoFontFamily",
    }
}

/// The `SelectionStates` foreground and background keys of a header.
fn header_keys(selected: bool, state: CommonState) -> (ResourceKey, ResourceKey) {
    match (state, selected) {
        (CommonState::Disabled, _) => (
            keys::PIVOT_HEADER_ITEM_FOREGROUND_DISABLED,
            keys::PIVOT_HEADER_ITEM_BACKGROUND_DISABLED,
        ),
        (CommonState::Normal, false) => (
            keys::PIVOT_HEADER_ITEM_FOREGROUND_UNSELECTED,
            keys::PIVOT_HEADER_ITEM_BACKGROUND_UNSELECTED,
        ),
        (CommonState::PointerOver, false) => (
            keys::PIVOT_HEADER_ITEM_FOREGROUND_UNSELECTED_POINTER_OVER,
            keys::PIVOT_HEADER_ITEM_BACKGROUND_UNSELECTED_POINTER_OVER,
        ),
        (CommonState::Pressed, false) => (
            keys::PIVOT_HEADER_ITEM_FOREGROUND_UNSELECTED_PRESSED,
            keys::PIVOT_HEADER_ITEM_BACKGROUND_UNSELECTED_PRESSED,
        ),
        (CommonState::Normal, true) => (
            keys::PIVOT_HEADER_ITEM_FOREGROUND_SELECTED,
            keys::PIVOT_HEADER_ITEM_BACKGROUND_SELECTED,
        ),
        (CommonState::PointerOver, true) => (
            keys::PIVOT_HEADER_ITEM_FOREGROUND_SELECTED_POINTER_OVER,
            keys::PIVOT_HEADER_ITEM_BACKGROUND_SELECTED_POINTER_OVER,
        ),
        (CommonState::Pressed, true) => (
            keys::PIVOT_HEADER_ITEM_FOREGROUND_SELECTED_PRESSED,
            keys::PIVOT_HEADER_ITEM_BACKGROUND_SELECTED_PRESSED,
        ),
    }
}

impl RenderOnce for Pivot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let header_style = theme.control_style("PivotHeaderItem", None);
        let item_style = theme.control_style("PivotItem", None);
        let header_height = header_style.number("Height").unwrap_or_default() as f32;
        let header_padding = header_style.thickness("Padding").unwrap_or_default();
        let pipe_radius = header_style
            .corner_radius("CornerRadius")
            .unwrap_or_default();
        let header_text = TextSpec::new(
            font_family(&theme, keys::PIVOT_HEADER_ITEM_FONT_FAMILY),
            theme.double(keys::PIVOT_HEADER_ITEM_FONT_SIZE) as f32,
            f32::from(
                theme
                    .font_weight(keys::PIVOT_HEADER_ITEM_THEME_FONT_WEIGHT)
                    .0,
            ),
        );
        let item_margin = item_style.thickness("Margin").unwrap_or_default();

        let count = self.items.len();
        let selected = self.selected.min(count.saturating_sub(1));
        let enabled: Vec<bool> = self.items.iter().map(|item| !item.disabled).collect();
        let focus = retained_focus((self.id.clone(), "header-focus"), window, cx);
        let focused = keyboard_focused(&focus, window);

        // TitleContentControl: Visibility="Collapsed" until `Title` is set.
        let title = self.title.map(|title| {
            let margin = theme.thickness(keys::PIVOT_PORTRAIT_THEME_PADDING);
            let spec = TextSpec::new(
                font_family(&theme, keys::PIVOT_TITLE_FONT_FAMILY),
                theme.double(keys::PIVOT_TITLE_FONT_SIZE) as f32,
                f32::from(theme.font_weight(keys::PIVOT_TITLE_THEME_FONT_WEIGHT).0),
            );
            div()
                .ml(px(margin.left))
                .mt(px(margin.top))
                .mr(px(margin.right))
                .mb(px(margin.bottom))
                .font(spec.font())
                .text_size(spec.size)
                .line_height(spec.line_height(window))
                .text_color(hsla(theme.color(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH)))
                .child(title)
        });

        let mut headers = div().flex().flex_row().flex_none();
        let mut content = None;
        for (index, item) in self.items.into_iter().enumerate() {
            let is_selected = index == selected;
            if is_selected {
                content = item.content;
            }
            let header_id = ElementId::from((self.id.clone(), format!("header-{index}")));
            let pointer = pointer_state((header_id.clone(), "pointer"), window, cx);
            let state = pointer.read(cx).common_state(item.disabled);
            let (foreground, background) = header_keys(is_selected, state);
            let background = theme.brush(background);
            let show_pipe = is_selected && !item.disabled;
            let pipe_fill = theme.color(keys::PIVOT_HEADER_ITEM_SELECTED_PIPE_FILL);
            let mut header = div()
                .id(header_id)
                .test_support()
                .role(Role::Tab)
                .aria_label(item.header.clone())
                .aria_selected(is_selected)
                .aria_position_in_set(index + 1)
                .aria_size_of_set(count)
                .relative()
                .flex_none()
                .h(px(header_height))
                .pl(px(header_padding.left))
                .pr(px(header_padding.right))
                .pt(px(header_padding.top))
                .pb(px(header_padding.bottom))
                .flex()
                .items_center()
                .font(header_text.font())
                .text_size(header_text.size)
                .line_height(header_text.line_height(window))
                .text_color(hsla(theme.color(foreground)))
                .child(
                    canvas(
                        |bounds, _, _| bounds,
                        move |bounds: Bounds<Pixels>, _, window, _| {
                            paint_background(
                                bounds,
                                &background,
                                Default::default(),
                                Thickness::default(),
                                CornerRadius::default(),
                                window,
                            );
                        },
                    )
                    .absolute()
                    .inset_0()
                    .size_full(),
                )
                .child(item.header)
                .when(show_pipe, |header| {
                    header.child(
                        div()
                            .absolute()
                            .left(px(header_padding.left))
                            .right(px(header_padding.right))
                            .bottom(px(header_padding.bottom + PIPE_BOTTOM_MARGIN))
                            .h(px(PIPE_HEIGHT))
                            .rounded(px(pipe_radius.top_left))
                            .bg(hsla(pipe_fill)),
                    )
                });
            if !item.disabled {
                let on_change = self.on_selection_changed.clone();
                let focus = focus.clone();
                header = header.on_click(move |_, window, cx| {
                    focus.focus(window, cx);
                    if index != selected
                        && let Some(on_change) = &on_change
                    {
                        on_change(index, window, cx);
                    }
                });
            }
            headers = headers.child(track_pointer(header, &pointer));
        }

        // HeaderClipper / FocusFollower: the focus target spanning the header row.
        let focus_theme = theme.clone();
        let on_change = self.on_selection_changed.clone();
        let header_row = div()
            .id((self.id.clone(), "header"))
            .test_support()
            .role(Role::TabList)
            .track_focus(&focus.clone().tab_stop(count > 0))
            .relative()
            .flex()
            .flex_row()
            .overflow_hidden()
            .child(headers)
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds: Bounds<Pixels>, _, window, _| {
                        if focused {
                            paint_focus_visual(
                                bounds,
                                CornerRadius::default(),
                                Thickness::default(),
                                &focus_theme,
                                window,
                            );
                        }
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let step: isize = match event.keystroke.key.as_str() {
                    "left" => -1,
                    "right" => 1,
                    _ => return,
                };
                if count == 0 {
                    return;
                }
                // Pivot navigation wraps around, skipping disabled items.
                let mut next = selected as isize;
                for _ in 0..count {
                    next = (next + step).rem_euclid(count as isize);
                    if enabled[next as usize] {
                        break;
                    }
                }
                let next = next as usize;
                cx.stop_propagation();
                if next != selected
                    && let Some(on_change) = &on_change
                {
                    on_change(next, window, cx);
                }
            });

        let mut root = div().id(self.id.clone());
        root.style().refine(&self.style);
        root.flex()
            .flex_col()
            .bg(hsla(theme.color(keys::PIVOT_BACKGROUND)))
            .children(title)
            .child(header_row)
            .child(
                // PivotItemPresenter: the selected PivotItem with its Margin.
                div()
                    .id((self.id, "item"))
                    .role(Role::TabPanel)
                    .flex_1()
                    .min_h_0()
                    .ml(px(item_margin.left))
                    .mr(px(item_margin.right))
                    .mt(px(item_margin.top))
                    .mb(px(item_margin.bottom))
                    .bg(hsla(theme.color(keys::PIVOT_ITEM_BACKGROUND)))
                    .children(content),
            )
    }
}
