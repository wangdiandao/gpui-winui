//! Accessibility and Windows UI Automation helpers for WinUI 3 controls.
//!
//! GPUI exposes elements to Windows UI Automation via `accesskit_windows` when they carry
//! both a GPUI `.id(...)` and `.role(Role::...)`. Calling `.accessibility_id(...)` writes
//! AccessKit `author_id`, which maps directly to Windows UIA `AutomationId`, ensuring
//! unambiguous targeting by assistive technology and `agent-desktop`.

use gpui::{Role, SharedString, StatefulInteractiveElement};

pub use gpui_base::A11yDisabledExt;

/// Applies a required AccessKit [`Role`] and optional `Name` (`aria_label`) to a stateful element.
pub fn apply_role_and_label<E: StatefulInteractiveElement>(
    element: E,
    role: Role,
    label: Option<SharedString>,
) -> E {
    let element = element.role(role);
    if let Some(label) = label {
        element.aria_label(label)
    } else {
        element
    }
}

/// Applies complete WinUI control accessibility metadata (`Role`, optional `aria_label`,
/// optional `aria_description`, and optional Windows UIA `AutomationId` via `accessibility_id`).
pub fn apply_control_a11y<E: StatefulInteractiveElement>(
    element: E,
    role: Role,
    label: Option<SharedString>,
    description: Option<SharedString>,
    accessibility_id: Option<SharedString>,
) -> E {
    let mut element = apply_role_and_label(element, role, label);
    if let Some(description) = description {
        element = element.aria_description(description);
    }
    if let Some(id) = accessibility_id {
        element = element.accessibility_id(id);
    }
    element
}
