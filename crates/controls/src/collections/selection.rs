//! Selection modes and the selection changes of `ListViewBase` and `ItemsView`.
//!
//! Port of `ListViewBase::OnSelectItemPrimary`/`OnSelectItemSecondary` in
//! `dxaml/xcp/dxaml/lib/ListViewBase_Partial_Interaction.cpp` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`): a primary gesture is a click, Space, or
//! Enter; a secondary gesture is Ctrl+Click or Ctrl+Space. Keyboard navigation
//! follows `Selector`: in `Single` mode selection follows focus
//! (`SingleSelectionFollowsFocus`), in `Extended` mode arrows select the focused
//! item and Shift extends from the anchor.

/// `ListViewSelectionMode` / `ItemsViewSelectionMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SelectionMode {
    /// Items cannot be selected.
    None,
    /// One item can be selected.
    #[default]
    Single,
    /// Items are toggled independently; check boxes are shown.
    Multiple,
    /// Ctrl and Shift modify the selection.
    Extended,
}

impl SelectionMode {
    /// Whether this mode shows multi-select check boxes.
    pub fn shows_check_boxes(self) -> bool {
        self == Self::Multiple
    }

    /// Whether a `ListViewItem` shows its selection indicator in this mode.
    pub fn shows_selection_indicator(self) -> bool {
        matches!(self, Self::Single | Self::Extended)
    }
}

/// The selection and its anchor (the item a Shift range starts from).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SelectionState {
    /// Selected indices, ascending.
    pub selected: Vec<usize>,
    /// The anchor of range selections.
    pub anchor: Option<usize>,
}

/// The kind of interaction that selects an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    /// Click, tap, Space, or Enter.
    Primary,
    /// Ctrl+Click or Ctrl+Space.
    Secondary,
}

impl SelectionState {
    /// A state with `selected` (sorted and deduplicated) and no anchor.
    pub fn new(selected: impl IntoIterator<Item = usize>) -> Self {
        let mut selected: Vec<usize> = selected.into_iter().collect();
        selected.sort_unstable();
        selected.dedup();
        Self {
            selected,
            anchor: None,
        }
    }

    /// Whether `index` is selected.
    pub fn is_selected(&self, index: usize) -> bool {
        self.selected.binary_search(&index).is_ok()
    }

    /// `MakeSingleSelection`.
    fn single(&mut self, index: usize) {
        self.selected = vec![index];
        self.anchor = Some(index);
    }

    /// `MakeToggleSelection`.
    fn toggle(&mut self, index: usize) {
        match self.selected.binary_search(&index) {
            Ok(position) => {
                self.selected.remove(position);
            }
            Err(position) => self.selected.insert(position, index),
        }
        self.anchor = Some(index);
    }

    /// `MakeRangeSelection`: from the anchor to `index`, optionally clearing the rest.
    fn range(&mut self, index: usize, clear: bool) {
        let anchor = *self.anchor.get_or_insert(index);
        let (start, end) = (anchor.min(index), anchor.max(index));
        if clear {
            self.selected.clear();
        }
        self.selected.extend(start..=end);
        self.selected.sort_unstable();
        self.selected.dedup();
    }

    /// Applies a pointer or keyboard activation of `index`. Returns whether the
    /// selection changed.
    pub fn activate(
        &mut self,
        mode: SelectionMode,
        index: usize,
        gesture: Gesture,
        shift: bool,
    ) -> bool {
        let before = self.selected.clone();
        match (mode, gesture) {
            (SelectionMode::None, _) => return false,
            (SelectionMode::Single, Gesture::Primary) => self.single(index),
            (SelectionMode::Single, Gesture::Secondary) => {
                // Toggle, keeping at most one item selected.
                if self.is_selected(index) {
                    self.selected.clear();
                } else {
                    self.selected = vec![index];
                }
                self.anchor = Some(index);
            }
            (SelectionMode::Multiple, _) | (SelectionMode::Extended, Gesture::Secondary) => {
                if shift {
                    self.range(index, false);
                } else {
                    self.toggle(index);
                }
            }
            (SelectionMode::Extended, Gesture::Primary) => {
                if shift {
                    self.range(index, true);
                } else {
                    self.single(index);
                }
            }
        }
        self.selected != before
    }

    /// Applies keyboard focus moving to `index` with the given modifiers.
    /// Returns whether the selection changed.
    pub fn navigate(&mut self, mode: SelectionMode, index: usize, ctrl: bool, shift: bool) -> bool {
        let before = self.selected.clone();
        match mode {
            SelectionMode::None => {}
            SelectionMode::Single => {
                if !ctrl {
                    self.single(index);
                }
            }
            SelectionMode::Multiple => {
                if shift {
                    self.range(index, false);
                }
            }
            SelectionMode::Extended => {
                if shift {
                    self.range(index, !ctrl);
                } else if !ctrl {
                    self.single(index);
                }
            }
        }
        self.selected != before
    }

    /// Ctrl+A: selects every item in `Multiple` and `Extended` modes.
    pub fn select_all(&mut self, mode: SelectionMode, count: usize) -> bool {
        if !matches!(mode, SelectionMode::Multiple | SelectionMode::Extended) {
            return false;
        }
        let all: Vec<usize> = (0..count).collect();
        let changed = self.selected != all;
        self.selected = all;
        changed
    }

    /// Keeps only the indices (and range anchor) below `count`, and at most one selected
    /// index in `Single` mode.
    pub fn coerce(&mut self, mode: SelectionMode, count: usize) {
        self.selected.retain(|&index| index < count);
        // A range must not start at an item that no longer exists.
        self.anchor = self.anchor.filter(|&anchor| anchor < count);
        match mode {
            SelectionMode::None => self.selected.clear(),
            SelectionMode::Single => self.selected.truncate(1),
            _ => {}
        }
    }
}

/// `SelectionChanged`: the new selection and what changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SelectionChangedEvent {
    /// The selected indices after the change, ascending.
    pub selected: Vec<usize>,
    /// Indices that became selected (`AddedItems`).
    pub added: Vec<usize>,
    /// Indices that became unselected (`RemovedItems`).
    pub removed: Vec<usize>,
}

impl SelectionChangedEvent {
    /// The event for a change from `before` to `after`.
    pub fn diff(before: &[usize], after: &[usize]) -> Self {
        Self {
            selected: after.to_vec(),
            added: after
                .iter()
                .copied()
                .filter(|index| before.binary_search(index).is_err())
                .collect(),
            removed: before
                .iter()
                .copied()
                .filter(|index| after.binary_search(index).is_err())
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_selects_and_ctrl_toggles() {
        let mut state = SelectionState::default();
        assert!(state.activate(SelectionMode::Single, 2, Gesture::Primary, false));
        assert_eq!(state.selected, vec![2]);
        assert!(!state.activate(SelectionMode::Single, 2, Gesture::Primary, false));
        assert!(state.activate(SelectionMode::Single, 2, Gesture::Secondary, false));
        assert!(state.selected.is_empty());
    }

    #[test]
    fn multiple_toggles_and_shift_adds_a_range() {
        let mut state = SelectionState::default();
        state.activate(SelectionMode::Multiple, 1, Gesture::Primary, false);
        state.activate(SelectionMode::Multiple, 4, Gesture::Primary, true);
        assert_eq!(state.selected, vec![1, 2, 3, 4]);
        state.activate(SelectionMode::Multiple, 2, Gesture::Primary, false);
        assert_eq!(state.selected, vec![1, 3, 4]);
    }

    #[test]
    fn extended_click_replaces_and_shift_click_ranges() {
        let mut state = SelectionState::new([0, 5]);
        state.activate(SelectionMode::Extended, 3, Gesture::Primary, false);
        assert_eq!(state.selected, vec![3]);
        state.activate(SelectionMode::Extended, 1, Gesture::Primary, true);
        assert_eq!(state.selected, vec![1, 2, 3]);
        state.activate(SelectionMode::Extended, 6, Gesture::Secondary, false);
        assert_eq!(state.selected, vec![1, 2, 3, 6]);
    }

    #[test]
    fn navigation_follows_focus_in_single_mode_only() {
        let mut state = SelectionState::default();
        assert!(state.navigate(SelectionMode::Single, 1, false, false));
        assert!(!state.navigate(SelectionMode::Multiple, 2, false, false));
        assert!(!state.navigate(SelectionMode::Single, 3, true, false));
        assert_eq!(state.selected, vec![1]);
        state.navigate(SelectionMode::Extended, 3, false, true);
        assert_eq!(state.selected, vec![1, 2, 3]);
    }

    #[test]
    fn a_range_does_not_start_at_a_removed_item() {
        let mut state = SelectionState::default();
        state.activate(SelectionMode::Extended, 9, Gesture::Primary, false);
        state.coerce(SelectionMode::Extended, 5);
        state.activate(SelectionMode::Extended, 2, Gesture::Primary, true);
        assert_eq!(state.selected, vec![2]);
    }

    #[test]
    fn diff_reports_added_and_removed() {
        let event = SelectionChangedEvent::diff(&[1, 2], &[2, 3]);
        assert_eq!(event.added, vec![3]);
        assert_eq!(event.removed, vec![1]);
    }
}
