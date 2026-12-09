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
#[derive(Clone, Copy, Debug)]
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
