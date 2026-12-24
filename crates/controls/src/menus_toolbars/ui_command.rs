//! `XamlUICommand` and `StandardUICommand`.
//!
//! A command object that supplies `Label`, `IconSource`,
//! `KeyboardAccelerators`, and `Description` to the controls it is assigned to,
//! and raises `ExecuteRequested` when one of them invokes it
//! (`Microsoft.UI.Xaml.Input.XamlUICommand`/`StandardUICommand`, microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`, `dxaml/xcp/dxaml/lib/XamlUICommand_Partial.cpp`
//! and `StandardUICommand_Partial.cpp`). `StandardUICommandKind` fills in the
//! platform's label, symbol, accelerator, and description for common commands.

use std::{any::Any, rc::Rc};

use gpui::{App, Modifiers, SharedString, Window};
use gpui_winui_icons::{Glyph, glyphs};

use crate::{common::accelerator::KeyboardAccelerator, dialogs_flyouts::MenuFlyoutItem};

type ExecuteHandler = Rc<dyn Fn(Option<&dyn Any>, &mut Window, &mut App)>;

/// A WinUI `XamlUICommand`: an action with the label, icon, description, and
/// accelerators that the buttons bound to it show.
#[derive(Clone, Default)]
pub struct XamlUICommand {
    label: SharedString,
    description: SharedString,
    icon: Option<Glyph>,
    accelerators: Vec<KeyboardAccelerator>,
    can_execute: bool,
    execute: Option<ExecuteHandler>,
}

impl XamlUICommand {
    /// An empty command that can execute.
    pub fn new() -> Self {
        Self {
            can_execute: true,
            ..Self::default()
        }
    }

    /// `Label`.
    pub fn label(&self) -> &SharedString {
        &self.label
    }

    /// `Description`.
    pub fn description(&self) -> &SharedString {
        &self.description
    }

    /// `IconSource` (a `SymbolIconSource`/`FontIconSource` glyph).
    pub fn icon(&self) -> Option<Glyph> {
        self.icon
    }

    /// `KeyboardAccelerators`.
    pub fn keyboard_accelerators(&self) -> &[KeyboardAccelerator] {
        &self.accelerators
    }

    /// `CanExecute`.
    pub fn can_execute(&self) -> bool {
        self.can_execute
    }

    /// Sets `Label`.
    pub fn with_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Sets `Description`.
    pub fn with_description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = description.into();
        self
    }

    /// Sets `IconSource`.
    pub fn with_icon(mut self, icon: Glyph) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Adds a keyboard accelerator.
    pub fn with_keyboard_accelerator(mut self, accelerator: KeyboardAccelerator) -> Self {
        self.accelerators.push(accelerator);
        self
    }

    /// Sets what `CanExecuteRequested` answers.
    pub fn with_can_execute(mut self, can_execute: bool) -> Self {
        self.can_execute = can_execute;
        self
    }

    /// Handles `ExecuteRequested`; the handler receives the invoking control's
    /// `CommandParameter`.
    pub fn on_execute_requested(
        mut self,
        handler: impl Fn(Option<&dyn Any>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.execute = Some(Rc::new(handler));
        self
    }

    /// `Execute(parameter)`: raises `ExecuteRequested` when the command can execute.
    pub fn execute(&self, parameter: Option<&dyn Any>, window: &mut Window, cx: &mut App) {
        if !self.can_execute {
            return;
        }
        if let Some(execute) = &self.execute {
            execute(parameter, window, cx);
        }
    }

    /// A `MenuFlyoutItem` whose `Command` is this command.
    pub fn menu_flyout_item(&self) -> MenuFlyoutItem {
        self.menu_flyout_item_with_parameter(None)
    }

    /// A `MenuFlyoutItem` whose `Command` is this command, with a `CommandParameter`.
    pub fn menu_flyout_item_with_parameter(
        &self,
        parameter: Option<Rc<dyn Any>>,
    ) -> MenuFlyoutItem {
        let mut item = MenuFlyoutItem::new(self.label.clone()).disabled(!self.can_execute);
        if let Some(icon) = self.icon {
            item = item.icon(icon);
        }
        for accelerator in &self.accelerators {
            item = item.keyboard_accelerator(accelerator.clone());
        }
        let command = self.clone();
        item.on_click(move |window, cx| command.execute(parameter.as_deref(), window, cx))
    }
}

/// `StandardUICommandKind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandardUICommandKind {
    /// `Cut`.
    Cut,
    /// `Copy`.
    Copy,
    /// `Paste`.
    Paste,
    /// `SelectAll`.
    SelectAll,
    /// `Delete`.
    Delete,
    /// `Share`.
    Share,
    /// `Save`.
    Save,
    /// `Open`.
    Open,
    /// `Close`.
    Close,
    /// `Pause`.
    Pause,
    /// `Play`.
    Play,
    /// `Stop`.
    Stop,
    /// `Forward`.
    Forward,
    /// `Backward`.
    Backward,
    /// `Undo`.
    Undo,
    /// `Redo`.
    Redo,
}

impl StandardUICommandKind {
    /// The platform's label, symbol, accelerator, and description for the
    /// command (`StandardUICommand::PopulateWithProperties`).
    fn properties(
        self,
    ) -> (
        &'static str,
        Glyph,
        Option<KeyboardAccelerator>,
        &'static str,
    ) {
        let ctrl = KeyboardAccelerator::control;
        let alt = |key: &str| {
            KeyboardAccelerator::new(
                key.to_owned(),
                Modifiers {
                    alt: true,
                    ..Modifiers::default()
                },
            )
        };
        let key = |key: &str| KeyboardAccelerator::new(key.to_owned(), Modifiers::default());
        match self {
            Self::Cut => (
                "Cut",
                glyphs::CUT,
                Some(ctrl("X")),
                "Remove the selected content and put it on the clipboard",
            ),
            Self::Copy => (
                "Copy",
                glyphs::COPY,
                Some(ctrl("C")),
                "Copy the selected content to the clipboard",
            ),
            Self::Paste => (
                "Paste",
                glyphs::PASTE,
                Some(ctrl("V")),
                "Insert the contents of the clipboard at the current location",
            ),
            Self::SelectAll => (
                "Select All",
                glyphs::SELECT_ALL,
                Some(ctrl("A")),
                "Select all content",
            ),
            Self::Delete => (
                "Delete",
                glyphs::DELETE,
                Some(key("Delete")),
                "Delete the selected content",
            ),
            Self::Share => ("Share", glyphs::SHARE, None, "Share the selected content"),
            Self::Save => ("Save", glyphs::SAVE, Some(ctrl("S")), "Save your changes"),
            Self::Open => ("Open", glyphs::OPEN_FILE, Some(ctrl("O")), "Open"),
            Self::Close => ("Close", glyphs::CANCEL, Some(ctrl("W")), "Close"),
            Self::Pause => ("Pause", glyphs::PAUSE, None, "Pause"),
            Self::Play => ("Play", glyphs::PLAY, None, "Play"),
            Self::Stop => ("Stop", glyphs::STOP, None, "Stop"),
            Self::Forward => ("Forward", glyphs::FORWARD, None, "Go to the next item"),
            Self::Backward => (
                "Backward",
                glyphs::BACK,
                Some(alt("Left")),
                "Go to the previous item",
            ),
            Self::Undo => (
                "Undo",
                glyphs::UNDO,
                Some(ctrl("Z")),
                "Reverse the most recent action",
            ),
            Self::Redo => (
                "Redo",
                glyphs::REDO,
                Some(ctrl("Y")),
                "Repeat the most recently undone action",
            ),
        }
    }
}

/// A WinUI `StandardUICommand`: an [`XamlUICommand`] populated from a
/// [`StandardUICommandKind`].
pub struct StandardUICommand;

impl StandardUICommand {
    /// `new StandardUICommand(kind)`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new(kind: StandardUICommandKind) -> XamlUICommand {
        let (label, icon, accelerator, description) = kind.properties();
        let mut command = XamlUICommand::new()
            .with_label(label)
            .with_icon(icon)
            .with_description(description);
        if let Some(accelerator) = accelerator {
            command = command.with_keyboard_accelerator(accelerator);
        }
        command
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_delete_command() {
        let delete = StandardUICommand::new(StandardUICommandKind::Delete);
        assert_eq!(delete.label().as_ref(), "Delete");
        assert_eq!(delete.icon(), Some(glyphs::DELETE));
        assert_eq!(delete.keyboard_accelerators()[0].text().as_ref(), "Delete");
        assert_eq!(delete.description().as_ref(), "Delete the selected content");
    }
}
