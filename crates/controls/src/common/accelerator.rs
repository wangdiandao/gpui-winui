//! `KeyboardAccelerator` and its invocation.
//!
//! XAML gives an element's `KeyboardAccelerators` window-wide reach: a key
//! combination that the focused element does not handle invokes the first
//! enabled element in the tree that declares it (`KeyboardAccelerator` in
//! `dxaml/xcp/core/input/KeyboardAccelerator.cpp`, microsoft-ui-xaml
//! `winui3/release/2.5.4-experimental`). GPUI dispatches keys only along the
//! focus path, so elements register their accelerators here while they are
//! rendered ([`register`]), and an app-wide keystroke observer, which runs only
//! for keystrokes that no key handler or action consumed, invokes them.

use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

use gpui::{App, ElementId, Global, Modifiers, SharedString, Subscription, Window, WindowId};

/// A `KeyboardAccelerator`: a key with modifiers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyboardAccelerator {
    /// `Key`, as XAML names it (`S`, `Delete`, `F4`).
    pub key: SharedString,
    /// `Modifiers`.
    pub modifiers: Modifiers,
}

impl KeyboardAccelerator {
    /// An accelerator for `key` with `modifiers`.
    pub fn new(key: impl Into<SharedString>, modifiers: Modifiers) -> Self {
        Self {
            key: key.into(),
            modifiers,
        }
    }

    /// An accelerator for `key` with Ctrl.
    pub fn control(key: impl Into<SharedString>) -> Self {
        Self::new(
            key,
            Modifiers {
                control: true,
                ..Modifiers::default()
            },
        )
    }

    /// The text XAML generates for `KeyboardAcceleratorTextOverride`, such as `Ctrl+S`.
    pub fn text(&self) -> SharedString {
        let mut text = String::new();
        if self.modifiers.control {
            text.push_str("Ctrl+");
        }
        if self.modifiers.alt {
            text.push_str("Alt+");
        }
        if self.modifiers.shift {
            text.push_str("Shift+");
        }
        if self.modifiers.platform {
            text.push_str("Win+");
        }
        text.push_str(&self.key);
        text.into()
    }

    /// The GPUI key name of `Key` (`VirtualKey` names lowercased, with `Number0` to
    /// `Number9` and the numeric keypad mapped to their characters).
    pub fn gpui_key(&self) -> String {
        match self.key.as_ref() {
            "Add" => "+".into(),
            "Subtract" => "-".into(),
            "Multiply" => "*".into(),
            "Divide" => "/".into(),
            "Decimal" => ".".into(),
            "Back" => "backspace".into(),
            key => ["NumberPad", "Number"]
                .iter()
                .filter_map(|prefix| key.strip_prefix(prefix))
                .find(|digit| matches!(digit.as_bytes(), [b'0'..=b'9']))
                .map_or_else(|| key.to_lowercase(), Into::into),
        }
    }

    /// Whether `keystroke` is this accelerator.
    pub fn matches(&self, keystroke: &gpui::Keystroke) -> bool {
        let m = keystroke.modifiers;
        let want = self.modifiers;
        keystroke.key == self.gpui_key()
            && m.control == want.control
            && m.alt == want.alt
            && m.shift == want.shift
            && m.platform == want.platform
    }
}

type Invoke = Rc<dyn Fn(&mut Window, &mut App)>;

/// One registered accelerator.
struct Entry {
    window: WindowId,
    accelerators: Vec<KeyboardAccelerator>,
    enabled: bool,
    invoke: Option<Invoke>,
}

type Slot = Rc<RefCell<Entry>>;

#[derive(Default)]
struct Registry {
    entries: Vec<Weak<RefCell<Entry>>>,
    _observer: Option<Subscription>,
}

impl Global for Registry {}

fn ensure_observer(cx: &mut App) {
    if cx.has_global::<Registry>() && cx.global::<Registry>()._observer.is_some() {
        return;
    }
    let observer = cx.observe_keystrokes(|event, window, cx| {
        // Keystrokes that resolved to an action were consumed by their handler.
        if event.action.is_some() {
            return;
        }
        let window_id = window.window_handle().window_id();
        let invoke = cx.try_global::<Registry>().and_then(|registry| {
            registry.entries.iter().find_map(|entry| {
                let entry = entry.upgrade()?;
                let entry = entry.borrow();
                (entry.window == window_id
                    && entry.enabled
                    && entry
                        .accelerators
                        .iter()
                        .any(|accelerator| accelerator.matches(&event.keystroke)))
                .then(|| entry.invoke.clone())
                .flatten()
            })
        });
        if let Some(invoke) = invoke {
            invoke(window, cx);
        }
    });
    let registry = cx.default_global::<Registry>();
    registry._observer = Some(observer);
}

/// Registers `accelerators` for the element `id` for as long as the element is
/// rendered: call it every frame the element renders. `invoke` runs when an
/// unhandled keystroke matches one of them and `enabled` is true.
pub fn register(
    id: impl Into<ElementId>,
    accelerators: &[KeyboardAccelerator],
    enabled: bool,
    invoke: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    if accelerators.is_empty() {
        return;
    }
    ensure_observer(cx);
    let window_id = window.window_handle().window_id();
    let slot = window.use_keyed_state(id, cx, move |_, cx| {
        let slot: Slot = Rc::new(RefCell::new(Entry {
            window: window_id,
            accelerators: Vec::new(),
            enabled: false,
            invoke: None,
        }));
        let registry = cx.default_global::<Registry>();
        registry.entries.retain(|entry| entry.strong_count() > 0);
        registry.entries.push(Rc::downgrade(&slot));
        slot
    });
    let slot = slot.read(cx).clone();
    let mut entry = slot.borrow_mut();
    entry.accelerators = accelerators.to_vec();
    entry.enabled = enabled;
    entry.invoke = Some(Rc::new(invoke));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_key_names_map_to_gpui_keys() {
        for (name, key) in [
            ("Number1", "1"),
            ("NumberPad0", "0"),
            ("NumberKeyLock", "numberkeylock"),
            ("Add", "+"),
            ("F5", "f5"),
        ] {
            let accelerator = KeyboardAccelerator::new(name, Modifiers::default());
            assert_eq!(accelerator.gpui_key(), key);
        }
    }

    #[test]
    fn text_matches_xaml() {
        assert_eq!(KeyboardAccelerator::control("S").text().as_ref(), "Ctrl+S");
        assert_eq!(
            KeyboardAccelerator::new("Delete", Modifiers::default())
                .text()
                .as_ref(),
            "Delete"
        );
    }

    #[test]
    fn keys_map_to_gpui_names() {
        let key = |key: &str, modifiers| gpui::Keystroke {
            key: key.into(),
            modifiers,
            key_char: None,
        };
        let ctrl = Modifiers {
            control: true,
            ..Modifiers::default()
        };
        assert!(KeyboardAccelerator::control("S").matches(&key("s", ctrl)));
        assert!(!KeyboardAccelerator::control("S").matches(&key("s", Modifiers::default())));
        assert!(
            KeyboardAccelerator::new("F4", Modifiers::default())
                .matches(&key("f4", Modifiers::default()))
        );
        assert!(KeyboardAccelerator::control("Subtract").matches(&key("-", ctrl)));
    }
}
