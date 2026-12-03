//! WinUI 3 commanding primitives (`XamlUICommand`, `StandardUICommand`, and
//! `StandardUICommandKind`) bindable to [`super::AppBarButton`] and [`super::CommandBar`].

use std::{fmt, rc::Rc};

use gpui::{App, SharedString, Window};
use gpui_winui_foundation::WinUiStrings;
use gpui_winui_icons::IconName;

type CanExecutePredicate = Rc<dyn Fn(&App) -> bool>;
type ExecuteHandler = Rc<dyn Fn(&(), &mut Window, &mut App)>;

/// Reusable WinUI 3 UI command encapsulating label, description, icon, keyboard accelerator hint,
/// executability gating (`can_execute`), and execution callback (`on_execute`).
///
/// Bind a [`XamlUICommand`] to [`super::AppBarButton::from_command`],
/// [`super::AppBarButton::command`], [`super::CommandBarButtonItem::from_command`], or
/// [`super::CommandBarItem::command`] to share command metadata and execution logic across menus
/// and toolbars.
#[derive(Clone)]
pub struct XamlUICommand {
    label: SharedString,
    description: Option<SharedString>,
    icon: Option<IconName>,
    keyboard_accelerator: Option<SharedString>,
    can_execute: bool,
    can_execute_fn: Option<CanExecutePredicate>,
    on_execute: Option<ExecuteHandler>,
}

impl fmt::Debug for XamlUICommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("XamlUICommand")
            .field("label", &self.label)
            .field("description", &self.description)
            .field("icon", &self.icon)
            .field("keyboard_accelerator", &self.keyboard_accelerator)
            .field("can_execute", &self.can_execute)
            .field("has_can_execute_fn", &self.can_execute_fn.is_some())
            .field("has_on_execute", &self.on_execute.is_some())
            .finish()
    }
}

impl XamlUICommand {
    /// Creates a new enabled [`XamlUICommand`] with the given display label.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            description: None,
            icon: None,
            keyboard_accelerator: None,
            can_execute: true,
            can_execute_fn: None,
            on_execute: None,
        }
    }

    /// Replaces the display label of this command.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Sets an accessible / tooltip description for this command.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the Fluent icon associated with this command.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the keyboard accelerator hint (e.g., `"Ctrl+S"`, `"F5"`).
    pub fn keyboard_accelerator(mut self, accelerator: impl Into<SharedString>) -> Self {
        self.keyboard_accelerator = Some(accelerator.into());
        self
    }

    /// Sets whether this command can currently execute (default `true`).
    pub fn can_execute(mut self, can_execute: bool) -> Self {
        self.can_execute = can_execute;
        self
    }

    /// Attaches a dynamic predicate evaluated against [`App`] to determine whether the command can
    /// execute. Both [`Self::can_execute`] and this predicate must evaluate to `true`.
    pub fn can_execute_fn(mut self, predicate: impl Fn(&App) -> bool + 'static) -> Self {
        self.can_execute_fn = Some(Rc::new(predicate));
        self
    }

    /// Registers the execution callback invoked when a bound control triggers this command.
    pub fn on_execute(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_execute = Some(Rc::new(handler));
        self
    }

    /// Returns the display label of this command.
    #[must_use]
    pub fn label_text(&self) -> &SharedString {
        &self.label
    }

    /// Returns the optional description of this command.
    #[must_use]
    pub fn description_text(&self) -> Option<&SharedString> {
        self.description.as_ref()
    }

    /// Returns the optional Fluent icon of this command.
    #[must_use]
    pub const fn icon_name(&self) -> Option<IconName> {
        self.icon
    }

    /// Returns the optional keyboard accelerator hint of this command.
    #[must_use]
    pub fn accelerator(&self) -> Option<&SharedString> {
        self.keyboard_accelerator.as_ref()
    }

    /// Evaluates whether this command is currently allowed to execute.
    #[must_use]
    pub fn is_executable(&self, cx: &App) -> bool {
        self.can_execute && self.can_execute_fn.as_ref().is_none_or(|f| f(cx))
    }

    /// Executes the command if [`Self::is_executable`] returns `true`.
    ///
    /// Returns `true` when the command was eligible and invoked, or `false` when blocked by
    /// `can_execute`.
    pub fn execute(&self, window: &mut Window, cx: &mut App) -> bool {
        if !self.is_executable(cx) {
            return false;
        }
        if let Some(handler) = self.on_execute.as_ref() {
            handler(&(), window, cx);
        }
        true
    }
}

/// Built-in WinUI 3 standard command kinds for [`StandardUICommand`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StandardUICommandKind {
    /// Cut selection to clipboard (`Ctrl+X`).
    Cut,
    /// Copy selection to clipboard (`Ctrl+C`).
    Copy,
    /// Paste from clipboard (`Ctrl+V`).
    Paste,
    /// Select all items or text (`Ctrl+A`).
    SelectAll,
    /// Delete the selected item(s) (`Del`).
    Delete,
    /// Share the current content.
    Share,
    /// Save the current document (`Ctrl+S`).
    Save,
    /// Open a document or resource (`Ctrl+O`).
    Open,
    /// Close the active view or document (`Ctrl+W`).
    Close,
    /// Pause media or an active operation.
    Pause,
    /// Start or resume media playback.
    Play,
    /// Stop media playback or an active operation.
    Stop,
    /// Navigate forward (`Alt+Right`).
    Forward,
    /// Navigate backward (`Alt+Left`).
    Backward,
    /// Undo the previous action (`Ctrl+Z`).
    Undo,
    /// Redo the previously undone action (`Ctrl+Y`).
    Redo,
    /// Find content (`Ctrl+F`).
    Find,
    /// Print the current document (`Ctrl+P`).
    Print,
    /// Refresh the current view (`F5`).
    Refresh,
}

impl StandardUICommandKind {
    /// Complete list of all 19 WinUI 3 [`StandardUICommandKind`] variants.
    pub const ALL: &'static [Self] = &[
        Self::Cut,
        Self::Copy,
        Self::Paste,
        Self::SelectAll,
        Self::Delete,
        Self::Share,
        Self::Save,
        Self::Open,
        Self::Close,
        Self::Pause,
        Self::Play,
        Self::Stop,
        Self::Forward,
        Self::Backward,
        Self::Undo,
        Self::Redo,
        Self::Find,
        Self::Print,
        Self::Refresh,
    ];

    /// Resolves the localized default label for this command kind from [`WinUiStrings`].
    #[must_use]
    pub fn default_label(self, strings: &WinUiStrings) -> SharedString {
        let s: &str = match self {
            Self::Cut => &strings.cut,
            Self::Copy => &strings.copy,
            Self::Paste => &strings.paste,
            Self::SelectAll => &strings.select_all,
            Self::Delete => &strings.delete,
            Self::Share => &strings.share,
            Self::Save => &strings.save,
            Self::Open => &strings.open,
            Self::Close => &strings.close,
            Self::Pause => &strings.pause,
            Self::Play => &strings.play,
            Self::Stop => &strings.stop,
            Self::Forward => &strings.forward,
            Self::Backward => &strings.backward,
            Self::Undo => &strings.undo,
            Self::Redo => &strings.redo,
            Self::Find => &strings.find,
            Self::Print => &strings.print,
            Self::Refresh => &strings.refresh,
        };
        SharedString::from(s.to_owned())
    }

    /// Returns the default Fluent [`IconName`] for this command kind.
    #[must_use]
    pub const fn default_icon(self) -> IconName {
        match self {
            Self::Cut => IconName::Cut,
            Self::Copy => IconName::Copy,
            Self::Paste => IconName::Paste,
            Self::SelectAll => IconName::SelectAll,
            Self::Delete => IconName::Delete,
            Self::Share => IconName::Share,
            Self::Save => IconName::Save,
            Self::Open => IconName::FolderOpen,
            Self::Close => IconName::Dismiss,
            Self::Pause => IconName::Pause,
            Self::Play => IconName::Play,
            Self::Stop => IconName::Stop,
            Self::Forward => IconName::Forward,
            Self::Backward => IconName::Back,
            Self::Undo => IconName::Undo,
            Self::Redo => IconName::Redo,
            Self::Find => IconName::Search,
            Self::Print => IconName::Print,
            Self::Refresh => IconName::Refresh,
        }
    }

    /// Returns the default WinUI 3 keyboard accelerator hint for this command kind, if defined.
    #[must_use]
    pub const fn default_keyboard_accelerator(self) -> Option<&'static str> {
        match self {
            Self::Cut => Some("Ctrl+X"),
            Self::Copy => Some("Ctrl+C"),
            Self::Paste => Some("Ctrl+V"),
            Self::SelectAll => Some("Ctrl+A"),
            Self::Delete => Some("Del"),
            Self::Share | Self::Pause | Self::Play | Self::Stop => None,
            Self::Save => Some("Ctrl+S"),
            Self::Open => Some("Ctrl+O"),
            Self::Close => Some("Ctrl+W"),
            Self::Forward => Some("Alt+Right"),
            Self::Backward => Some("Alt+Left"),
            Self::Undo => Some("Ctrl+Z"),
            Self::Redo => Some("Ctrl+Y"),
            Self::Find => Some("Ctrl+F"),
            Self::Print => Some("Ctrl+P"),
            Self::Refresh => Some("F5"),
        }
    }
}

/// WinUI 3 `StandardUICommand` providing localized labels (from [`WinUiStrings`]), standard Fluent
/// icons, and keyboard accelerator hints for common platform commands.
///
/// Any property can be overridden per instance while falling back to the [`StandardUICommandKind`]
/// defaults at render time so `ThemeScope::strings` overrides apply automatically.
#[derive(Clone)]
pub struct StandardUICommand {
    kind: StandardUICommandKind,
    label_override: Option<SharedString>,
    description: Option<SharedString>,
    icon_override: Option<IconName>,
    accelerator_override: Option<Option<SharedString>>,
    can_execute: bool,
    can_execute_fn: Option<CanExecutePredicate>,
    on_execute: Option<ExecuteHandler>,
}

impl fmt::Debug for StandardUICommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StandardUICommand")
            .field("kind", &self.kind)
            .field("label_override", &self.label_override)
            .field("description", &self.description)
            .field("icon_override", &self.icon_override)
            .field("accelerator_override", &self.accelerator_override)
            .field("can_execute", &self.can_execute)
            .field("has_can_execute_fn", &self.can_execute_fn.is_some())
            .field("has_on_execute", &self.on_execute.is_some())
            .finish()
    }
}

impl StandardUICommand {
    /// Creates a new [`StandardUICommand`] for the given [`StandardUICommandKind`].
    #[must_use]
    pub fn new(kind: StandardUICommandKind) -> Self {
        Self {
            kind,
            label_override: None,
            description: None,
            icon_override: None,
            accelerator_override: None,
            can_execute: true,
            can_execute_fn: None,
            on_execute: None,
        }
    }

    /// Returns the [`StandardUICommandKind`] backing this command.
    #[must_use]
    pub const fn kind(&self) -> StandardUICommandKind {
        self.kind
    }

    /// Overrides the localized default label.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label_override = Some(label.into());
        self
    }

    /// Sets an accessible / tooltip description for this command.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Overrides the default Fluent [`IconName`].
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon_override = Some(icon);
        self
    }

    /// Overrides the default keyboard accelerator hint (pass `None` to clear).
    pub fn keyboard_accelerator(mut self, accelerator: Option<SharedString>) -> Self {
        self.accelerator_override = Some(accelerator);
        self
    }

    /// Sets whether this command can currently execute (default `true`).
    pub fn can_execute(mut self, can_execute: bool) -> Self {
        self.can_execute = can_execute;
        self
    }

    /// Attaches a dynamic predicate evaluated against [`App`] to determine whether the command can
    /// execute.
    pub fn can_execute_fn(mut self, predicate: impl Fn(&App) -> bool + 'static) -> Self {
        self.can_execute_fn = Some(Rc::new(predicate));
        self
    }

    /// Registers the execution callback invoked when a bound control triggers this command.
    pub fn on_execute(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_execute = Some(Rc::new(handler));
        self
    }

    /// Resolves this standard command into a concrete [`XamlUICommand`] using `strings` for
    /// localized labels.
    #[must_use]
    pub fn resolve(&self, strings: &WinUiStrings) -> XamlUICommand {
        let label = self
            .label_override
            .clone()
            .unwrap_or_else(|| self.kind.default_label(strings));
        let icon = self
            .icon_override
            .unwrap_or_else(|| self.kind.default_icon());
        let accelerator = match &self.accelerator_override {
            Some(explicit) => explicit.clone(),
            None => self
                .kind
                .default_keyboard_accelerator()
                .map(SharedString::new_static),
        };
        XamlUICommand {
            label,
            description: self.description.clone(),
            icon: Some(icon),
            keyboard_accelerator: accelerator,
            can_execute: self.can_execute,
            can_execute_fn: self.can_execute_fn.clone(),
            on_execute: self.on_execute.clone(),
        }
    }
}

/// Internal command binding stored by [`super::AppBarButton`] and [`super::CommandBarButtonItem`].
#[derive(Clone, Debug)]
pub(crate) enum CommandBinding {
    Xaml(XamlUICommand),
    Standard(StandardUICommand),
}

impl CommandBinding {
    pub(crate) fn resolve(&self, strings: &WinUiStrings) -> XamlUICommand {
        match self {
            Self::Xaml(cmd) => cmd.clone(),
            Self::Standard(std_cmd) => std_cmd.resolve(strings),
        }
    }
}
