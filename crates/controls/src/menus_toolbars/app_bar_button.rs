//! `AppBarButton`.
//!
//! Port of `DefaultAppBarButtonStyle` in
//! `controls/dev/CommonStyles/AppBarButton_themeresources.xaml` (microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`); the template is drawn by
//! [`super::app_bar`]. Behavior follows `AppBarButton_Partial.cpp`: `Click`,
//! the `Flyout` the button opens, the `KeyboardAccelerators` that invoke it,
//! and the `Command` (`XamlUICommand`) that supplies its label, icon,
//! accelerators, and action.

use std::{any::Any, rc::Rc};

use gpui::{App, ElementId, FocusHandle, IntoElement, RenderOnce, SharedString, Window};

use super::{
    app_bar::{AppBarIcon, ItemSpec, Presentation, render_item},
    ui_command::XamlUICommand,
};
use crate::{
    common::{
        accelerator::{self, KeyboardAccelerator},
        overlay::FlyoutHandle,
    },
    dialogs_flyouts::ButtonFlyout,
    status_info::{ToolTip, ToolTipService},
};

pub(crate) type Action = Rc<dyn Fn(&mut Window, &mut App)>;

/// A WinUI `AppBarButton`: a button with an icon and a label for a [`CommandBar`](super::CommandBar).
#[derive(IntoElement)]
pub struct AppBarButton {
    pub(crate) id: ElementId,
    pub(crate) label: SharedString,
    pub(crate) icon: Option<AppBarIcon>,
    pub(crate) accelerators: Vec<KeyboardAccelerator>,
    accelerator_text: Option<SharedString>,
    pub(crate) disabled: bool,
    on_click: Option<Action>,
    flyout: Option<ButtonFlyout>,
    accessibility_label: Option<SharedString>,
    tool_tip: Option<SharedString>,
    command: Option<XamlUICommand>,
    command_parameter: Option<Rc<dyn Any>>,
    compact: bool,
    label_collapsed: bool,
    tab_stop: bool,
    focus: Option<FocusHandle>,
    pub(crate) presentation: Option<Presentation>,
    pub(crate) on_invoked: Option<Action>,
    /// The flyout that shows this button, which stays open while the button's is.
    pub(crate) owner: Option<FlyoutHandle>,
    pub(crate) register_accelerators: bool,
}

impl AppBarButton {
    /// A button keyed by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: SharedString::default(),
            icon: None,
            accelerators: Vec::new(),
            accelerator_text: None,
            disabled: false,
            on_click: None,
            flyout: None,
            accessibility_label: None,
            tool_tip: None,
            command: None,
            command_parameter: None,
            compact: false,
            label_collapsed: false,
            tab_stop: true,
            focus: None,
            presentation: None,
            on_invoked: None,
            owner: None,
            register_accelerators: true,
        }
    }

    /// `ToolTipService.ToolTip` with a text.
    pub fn tool_tip(mut self, text: impl Into<SharedString>) -> Self {
        self.tool_tip = Some(text.into());
        self
    }

    /// `Label`.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// `Icon`: a glyph (`SymbolIcon`/`FontIcon`) or any [`AppBarIcon`].
    pub fn icon(mut self, icon: impl Into<AppBarIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Adds a `KeyboardAccelerator`, which invokes the button while it is rendered.
    pub fn keyboard_accelerator(mut self, accelerator: KeyboardAccelerator) -> Self {
        self.accelerators.push(accelerator);
        self
    }

    /// `KeyboardAcceleratorTextOverride`, shown in a `CommandBar`'s overflow menu.
    pub fn keyboard_accelerator_text(mut self, text: impl Into<SharedString>) -> Self {
        self.accelerator_text = Some(text.into());
        self
    }

    /// Sets `IsEnabled` to the opposite of `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// `Click`.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// `Flyout`: a `Flyout` or `MenuFlyout` the button opens.
    pub fn flyout(mut self, flyout: impl Into<ButtonFlyout>) -> Self {
        self.flyout = Some(flyout.into());
        self
    }

    /// `Command`: supplies the label, icon, keyboard accelerators, and action
    /// the button does not set itself.
    pub fn command(mut self, command: &XamlUICommand) -> Self {
        self.command = Some(command.clone());
        self
    }

    /// `CommandParameter`, passed to the command's `ExecuteRequested`.
    pub fn command_parameter(mut self, parameter: Rc<dyn Any>) -> Self {
        self.command_parameter = Some(parameter);
        self
    }

    /// `IsCompact`: hides the label.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// `LabelPosition="Collapsed"`.
    pub fn label_collapsed(mut self, collapsed: bool) -> Self {
        self.label_collapsed = collapsed;
        self
    }

    /// `IsTabStop`.
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// Sets the accessible name (`AutomationProperties.Name`); the label by default.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Uses `focus` as the button's focus handle.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Fills unset properties from the command.
    pub(crate) fn apply_command(&mut self) {
        let Some(command) = self.command.clone() else {
            return;
        };
        if self.label.is_empty() {
            self.label = command.label().clone();
        }
        if self.icon.is_none()
            && let Some(icon) = command.icon()
        {
            self.icon = Some(AppBarIcon::Symbol(icon));
        }
        if self.accelerators.is_empty() {
            self.accelerators = command.keyboard_accelerators().to_vec();
        }
        // CommandingHelpers::BindToDescriptionPropertiesIfUnset: the description is the
        // tooltip unless one is set.
        if self.tool_tip.is_none() && !command.description().is_empty() {
            self.tool_tip = Some(command.description().clone());
        }
        if !command.can_execute() {
            self.disabled = true;
        }
        if self.on_click.is_none() {
            let parameter = self.command_parameter.clone();
            self.on_click = Some(Rc::new(move |window, cx| {
                command.execute(parameter.as_deref(), window, cx)
            }));
        }
    }

    /// Whether the button has an icon (for the overflow menu's icon column).
    pub(crate) fn has_icon(&self) -> bool {
        self.icon.is_some() || self.command.as_ref().is_some_and(|c| c.icon().is_some())
    }

    /// Whether the button opens a flyout.
    pub(crate) fn has_flyout(&self) -> bool {
        self.flyout.is_some()
    }

    /// The action that `Click` and the accelerators run.
    pub(crate) fn action(&self) -> Action {
        let on_click = self.on_click.clone();
        // `AppBarButton::OnClick`: a button that opens a flyout keeps its bar open.
        let invoked = self.on_invoked.clone().filter(|_| !self.has_flyout());
        Rc::new(move |window, cx| {
            if let Some(on_click) = &on_click {
                on_click(window, cx);
            }
            if let Some(invoked) = &invoked {
                invoked(window, cx);
            }
        })
    }

    pub(crate) fn accelerator_text(&self) -> Option<SharedString> {
        self.accelerator_text
            .clone()
            .or_else(|| self.accelerators.first().map(KeyboardAccelerator::text))
    }
}

impl RenderOnce for AppBarButton {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.apply_command();
        let presentation = self.presentation.unwrap_or(if self.compact {
            Presentation::Compact
        } else if self.label_collapsed {
            Presentation::LabelCollapsed
        } else {
            Presentation::FullSize
        });
        let action = self.action();
        if self.register_accelerators {
            let invoke = action.clone();
            accelerator::register(
                (self.id.clone(), "accelerators"),
                &self.accelerators,
                !self.disabled,
                move |window, cx| invoke(window, cx),
                window,
                cx,
            );
        }
        let in_command_bar = self.presentation.is_some();
        let spec = ItemSpec {
            id: self.id.clone(),
            accelerator_text: presentation
                .is_overflow()
                .then(|| self.accelerator_text())
                .flatten(),
            label: self.label,
            icon: self.icon,
            disabled: self.disabled,
            checked: None,
            indeterminate: false,
            flyout: None,
            // `AppBarButtonHasFlyoutChevronVisibility` is `Collapsed` inside a `CommandBar`.
            flyout_chevron: self.flyout.is_some() && !in_command_bar,
            focus: self.focus,
            tab_stop: self.tab_stop,
            accessibility_label: self.accessibility_label,
            on_click: None,
            presentation,
        };
        let tool_tip_id = ElementId::from((self.id.clone(), "ToolTip"));
        let owner = self.owner;
        let element = match self.flyout {
            Some(flyout) => flyout
                .attach(move |handle, window, cx| {
                    if let Some(owner) = &owner {
                        owner.own_flyout(handle, cx);
                    }
                    let handle = handle.clone();
                    let mut spec = spec;
                    spec.flyout = Some(handle.clone());
                    spec.on_click = Some(Rc::new(move |_, window, cx| {
                        handle.show(window, cx);
                        action(window, cx);
                    }));
                    render_item(spec, window, cx)
                })
                .into_any_element(),
            None => {
                let mut spec = spec;
                spec.on_click = Some(Rc::new(move |_, window, cx| action(window, cx)));
                render_item(spec, window, cx).into_any_element()
            }
        };
        match self.tool_tip {
            Some(text) => {
                ToolTipService::new(tool_tip_id, ToolTip::new(text), element).into_any_element()
            }
            None => element,
        }
    }
}
