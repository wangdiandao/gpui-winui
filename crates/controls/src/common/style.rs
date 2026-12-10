//! Reading template values from resolved styles.

use gpui_winui_core::{paint::BackgroundSizing, visual_state::CommonState};
use gpui_winui_theme::{Brush, Color, CornerRadius, ResourceKey, Style, Theme, Thickness};

/// Typed accessors over a resolved [`Style`].
pub trait StyleExt {
    /// A `Thickness` setter.
    fn thickness(&self, property: &str) -> Option<Thickness>;
    /// A `CornerRadius` setter.
    fn corner_radius(&self, property: &str) -> Option<CornerRadius>;
    /// A numeric setter.
    fn number(&self, property: &str) -> Option<f64>;
    /// A brush setter.
    fn brush(&self, property: &str) -> Option<Brush>;
    /// The `BackgroundSizing` setter.
    fn background_sizing(&self) -> BackgroundSizing;
}

impl StyleExt for Style {
    fn thickness(&self, property: &str) -> Option<Thickness> {
        self.get(property).and_then(|value| value.thickness())
    }

    fn corner_radius(&self, property: &str) -> Option<CornerRadius> {
        self.get(property).and_then(|value| value.corner_radius())
    }

    fn number(&self, property: &str) -> Option<f64> {
        self.get(property).and_then(|value| value.double())
    }

    fn brush(&self, property: &str) -> Option<Brush> {
        self.get(property).and_then(|value| value.brush())
    }

    fn background_sizing(&self) -> BackgroundSizing {
        match self
            .get("BackgroundSizing")
            .and_then(|value| value.literal())
        {
            Some("OuterBorderEdge") => BackgroundSizing::OuterBorderEdge,
            _ => BackgroundSizing::InnerBorderEdge,
        }
    }
}

/// The resources a template's `CommonStates` storyboards set for one property.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StateKeys {
    /// `Normal` (the style setter's value).
    pub normal: ResourceKey,
    /// `PointerOver`.
    pub pointer_over: ResourceKey,
    /// `Pressed`.
    pub pressed: ResourceKey,
    /// `Disabled`.
    pub disabled: ResourceKey,
}

impl StateKeys {
    /// The keys `<prefix>`, `<prefix>PointerOver`, `<prefix>Pressed`, and
    /// `<prefix>Disabled`, the naming every WinUI template uses for state resources.
    ///
    /// # Panics
    ///
    /// When one of the keys does not exist.
    pub fn named(prefix: &str) -> Self {
        let key = |suffix: &str| {
            let name = format!("{prefix}{suffix}");
            ResourceKey::from_name(&name).unwrap_or_else(|| panic!("no resource {name}"))
        };
        Self {
            normal: key(""),
            pointer_over: key("PointerOver"),
            pressed: key("Pressed"),
            disabled: key("Disabled"),
        }
    }

    /// The key for `state`.
    pub fn get(&self, state: CommonState) -> ResourceKey {
        match state {
            CommonState::Normal => self.normal,
            CommonState::PointerOver => self.pointer_over,
            CommonState::Pressed => self.pressed,
            CommonState::Disabled => self.disabled,
        }
    }

    /// The brush for `state`.
    pub fn brush(&self, theme: &Theme, state: CommonState) -> Brush {
        theme.brush(self.get(state))
    }

    /// The representative color for `state`.
    pub fn color(&self, theme: &Theme, state: CommonState) -> Color {
        theme.color(self.get(state))
    }
}

/// Looks up a resource key by name.
///
/// # Panics
///
/// When the key does not exist.
pub fn key(name: &str) -> ResourceKey {
    ResourceKey::from_name(name).unwrap_or_else(|| panic!("no resource {name}"))
}

/// The `x:String` resource `key`, such as a glyph.
pub fn string(theme: &Theme, key: ResourceKey) -> &'static str {
    match theme.resolve(key) {
        gpui_winui_theme::ResourceValue::String(text) => text,
        _ => "",
    }
}

/// `brush` drawn with an element `Opacity` of `opacity`.
pub fn faded(brush: Brush, opacity: f32) -> Brush {
    match brush {
        Brush::Solid(color) => Brush::Solid(color.with_opacity(opacity)),
        Brush::LinearGradient(mut gradient) => {
            gradient.opacity *= opacity.clamp(0.0, 1.0);
            Brush::LinearGradient(gradient)
        }
        Brush::Acrylic(mut acrylic) => {
            acrylic.fallback = acrylic.fallback.with_opacity(opacity);
            Brush::Acrylic(acrylic)
        }
    }
}
