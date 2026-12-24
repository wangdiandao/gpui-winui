//! `RadioButtons`.
//!
//! Port of `DefaultRadioButtonsStyle` in `controls/dev/RadioButtons/RadioButtons.xaml`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`): a header
//! `ContentPresenter` above an `ItemsRepeater` with a
//! `ColumnMajorUniformToLargestGridLayout` (`MaxColumns`, `RadioButtonsColumnSpacing`,
//! `RadioButtonsRowSpacing`). The group is one tab stop; arrow keys move focus and
//! selection, as `RadioButtons::OnKeyDown` does.

use gpui::{
    App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Window, div, px,
};
use gpui_base::StyledExt as _;
use gpui_winui_core::{paint::hsla, text::TextSpec, theme};
use gpui_winui_theme::keys;

use super::{RadioButton, accessible_name};
use crate::common::presenter::Content;

type ChangeHandler = std::rc::Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// A WinUI `RadioButtons` group: a header and a single-selection list of options.
///
/// The group is controlled: pass the current [`selected_index`](Self::selected_index) and
/// store the index that [`on_change`](Self::on_change) receives.
///
/// ```
/// # use gpui::{App, IntoElement, Window};
/// use gpui_winui_controls::basic_input::RadioButtons;
///
/// # fn view(theme: Option<usize>, set: impl Fn(usize, &mut Window, &mut App) + 'static) -> impl IntoElement {
/// RadioButtons::new("theme")
///     .header("Theme")
///     .items(["Light", "Dark", "System"])
///     .selected_index(theme)
///     .on_change(set)
/// # }
/// ```
#[derive(IntoElement)]
pub struct RadioButtons {
    id: ElementId,
    header: Option<Content>,
    items: Vec<SharedString>,
    selected_index: Option<usize>,
    max_columns: usize,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    style: StyleRefinement,
}

impl RadioButtons {
    /// Creates a group.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            header: None,
            items: Vec::new(),
            selected_index: None,
            max_columns: 1,
            disabled: false,
            accessibility_label: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets `Header`.
    pub fn header(mut self, header: impl Into<Content>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Adds an item (`<x:String>` or a `RadioButton` with text content).
    pub fn item(mut self, item: impl Into<SharedString>) -> Self {
        self.items.push(item.into());
        self
    }

    /// Adds items.
    pub fn items<I: Into<SharedString>>(mut self, items: impl IntoIterator<Item = I>) -> Self {
        self.items.extend(items.into_iter().map(Into::into));
        self
    }

    /// Sets `SelectedIndex` (`None` is `-1`).
    pub fn selected_index(mut self, index: Option<usize>) -> Self {
        self.selected_index = index;
        self
    }

    /// Sets `MaxColumns`.
    pub fn max_columns(mut self, columns: usize) -> Self {
        self.max_columns = columns.max(1);
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible name of the group (`AutomationProperties.Name`), instead of a
    /// text header.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Handles `SelectionChanged`: receives the requested `SelectedIndex`.
    pub fn on_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(std::rc::Rc::new(handler));
        self
    }
}

impl Styled for RadioButtons {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for RadioButtons {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx).clone();
        let count = self.items.len();
        let columns = self.max_columns.min(count.max(1));
        // ColumnMajorUniformToLargestGridLayout: items fill a column before the next.
        let rows = count.div_ceil(columns).max(1);
        let column_spacing = theme.double(keys::RADIO_BUTTONS_COLUMN_SPACING) as f32;
        let row_spacing = theme.double(keys::RADIO_BUTTONS_ROW_SPACING) as f32;
        let header_margin = theme.thickness(keys::RADIO_BUTTONS_TOP_HEADER_MARGIN);
        let header_color = theme.color(if self.disabled {
            keys::RADIO_BUTTONS_HEADER_FOREGROUND_DISABLED
        } else {
            keys::RADIO_BUTTONS_HEADER_FOREGROUND
        });
        let text = TextSpec::control(&theme);

        let mut grid = gpui_base::RadioGroup::new(self.id.clone())
            .grid()
            .grid_cols_min_content(columns as u16)
            .grid_rows(rows as u16)
            .gap_x(px(column_spacing))
            .gap_y(px(row_spacing))
            .flex_none();
        if let Some(label) = accessible_name(self.accessibility_label, self.header.as_ref()) {
            grid = grid.aria_label(label);
        }
        for (index, item) in self.items.into_iter().enumerate() {
            let on_change = self.on_change.clone();
            let mut radio = RadioButton::new(ElementId::NamedInteger(
                format!("{}-item", self.id).into(),
                index as u64,
            ))
            .content(item.clone())
            .accessibility_label(item)
            .checked(self.selected_index == Some(index))
            .disabled(self.disabled)
            .position_in_set(index + 1, count);
            if let Some(on_change) = on_change {
                radio = radio.on_change(move |_, window, cx| on_change(index, window, cx));
            }
            grid = grid.child(
                div()
                    .col_start((index / rows) as i16 + 1)
                    .row_start((index % rows) as i16 + 1)
                    .child(radio),
            );
        }

        div()
            .flex()
            .flex_col()
            .items_start()
            .font(text.font())
            .text_size(text.size)
            .line_height(text.line_height(window))
            .children(self.header.map(|header| {
                div()
                    .mt(px(header_margin.top))
                    .mb(px(header_margin.bottom))
                    .ml(px(header_margin.left))
                    .mr(px(header_margin.right))
                    .text_color(hsla(header_color))
                    .child(header.into_any())
            }))
            .child(grid)
            .refine_style(&self.style)
    }
}
