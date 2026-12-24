//! Resource and style resolution for one theme variant.

use std::{collections::HashMap, sync::Arc};

use crate::{
    Acrylic, Brush, Color, CornerRadius, FontWeight, GradientMapping, GradientStop, LinearGradient,
    Point, ResourceValue, ScaleTransform, SystemInputs, Thickness,
    generated::{ENTRIES, KEY_NAMES, STYLE_DEFS, STYLE_NAMES},
    raw::{ColorSrc, Dict, Layer, Raw, RawSetter},
};

/// A theme variant, matching the XAML `ThemeDictionaries` keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThemeVariant {
    /// The `Light` dictionary.
    Light,
    /// The `Default` dictionary, which is the dark theme.
    Dark,
    /// The `HighContrast` dictionary, filled from the system contrast colors.
    HighContrast,
}

impl ThemeVariant {
    fn dict(self) -> Dict {
        match self {
            Self::Light => Dict::Light,
            Self::Dark => Dict::Default,
            Self::HighContrast => Dict::HighContrast,
        }
    }
}

/// Control density.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Density {
    /// The default WinUI sizes.
    #[default]
    Standard,
    /// The `Compact.xaml` overrides.
    Compact,
}

/// A WinUI resource key. Generated constants live in [`crate::keys`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ResourceKey(pub(crate) u16);

impl ResourceKey {
    /// The XAML `x:Key` of this resource.
    pub fn name(self) -> &'static str {
        KEY_NAMES[usize::from(self.0)]
    }

    /// Every resource key, in name order.
    pub fn all() -> impl Iterator<Item = Self> {
        (0..KEY_NAMES.len()).map(|index| Self(index as u16))
    }

    /// Looks up a key by its XAML `x:Key`.
    pub fn from_name(name: &str) -> Option<Self> {
        KEY_NAMES
            .binary_search(&name)
            .ok()
            .map(|index| Self(index as u16))
    }
}

/// A keyed WinUI style. Generated constants live in [`crate::styles`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StyleKey(pub(crate) u16);

impl StyleKey {
    /// The XAML `x:Key` of this style, or `implicit:<TargetType>` for an implicit style.
    pub fn name(self) -> &'static str {
        STYLE_NAMES[usize::from(self.0)]
    }

    /// Every style key, in name order.
    pub fn all() -> impl Iterator<Item = Self> {
        (0..STYLE_NAMES.len()).map(|index| Self(index as u16))
    }

    /// Looks up a style by its XAML `x:Key`.
    pub fn from_name(name: &str) -> Option<Self> {
        STYLE_NAMES
            .binary_search(&name)
            .ok()
            .map(|index| Self(index as u16))
    }

    /// Looks up the implicit style for a XAML target type, such as `Button`.
    pub fn implicit(target_type: &str) -> Option<Self> {
        Self::from_name(&format!("implicit:{target_type}"))
    }
}

/// A resolved style setter value.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum SetterValue {
    /// A `{ThemeResource}` or `{StaticResource}` reference, resolved.
    Resource(ResourceKey, ResourceValue),
    /// A literal attribute value, such as `Left` or `-3`.
    Literal(&'static str),
}

impl SetterValue {
    /// The value as a thickness, from a resource or a literal.
    pub fn thickness(&self) -> Option<Thickness> {
        match self {
            Self::Resource(_, ResourceValue::Thickness(value)) => Some(*value),
            Self::Resource(_, ResourceValue::Double(value)) => {
                Some(Thickness::uniform(*value as f32))
            }
            Self::Literal(text) => Thickness::parse(text),
            Self::Resource(..) => None,
        }
    }

    /// The value as a corner radius, from a resource or a literal.
    pub fn corner_radius(&self) -> Option<CornerRadius> {
        match self {
            Self::Resource(_, ResourceValue::CornerRadius(value)) => Some(*value),
            Self::Literal(text) => CornerRadius::parse(text),
            Self::Resource(..) => None,
        }
    }

    /// The value as a number, from a resource or a literal.
    pub fn double(&self) -> Option<f64> {
        match self {
            Self::Resource(_, ResourceValue::Double(value)) => Some(*value),
            Self::Resource(_, ResourceValue::Int(value)) => Some(*value as f64),
            Self::Literal(text) => text.trim().parse().ok(),
            Self::Resource(..) => None,
        }
    }

    /// The value as a font weight, from a resource or a literal.
    pub fn font_weight(&self) -> Option<FontWeight> {
        match self {
            Self::Resource(_, ResourceValue::FontWeight(value)) => Some(*value),
            Self::Literal(text) => FontWeight::parse(text),
            Self::Resource(..) => None,
        }
    }

    /// The value as a brush. Literal colors become solid brushes.
    pub fn brush(&self) -> Option<Brush> {
        match self {
            Self::Resource(_, ResourceValue::Brush(brush)) => Some(brush.clone()),
            Self::Resource(_, ResourceValue::Color(color)) => Some(Brush::Solid(*color)),
            Self::Literal(text) => crate::value::parse_color(text).map(Brush::Solid),
            Self::Resource(..) => None,
        }
    }

    /// The literal text, if this setter is a literal.
    pub fn literal(&self) -> Option<&'static str> {
        match self {
            Self::Literal(text) => Some(text),
            Self::Resource(..) => None,
        }
    }
}

/// A style with its `BasedOn` chain flattened. Later setters override earlier ones.
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    /// The style's XAML `TargetType`.
    pub target_type: &'static str,
    setters: Vec<(&'static str, SetterValue)>,
}

impl Style {
    /// Returns the value of the setter for `property`, if the style or a base style sets it.
    pub fn get(&self, property: &str) -> Option<&SetterValue> {
        self.setters
            .iter()
            .find_map(|(name, value)| (*name == property).then_some(value))
    }

    /// All setters, in effective order.
    pub fn setters(&self) -> impl Iterator<Item = (&'static str, &SetterValue)> {
        self.setters.iter().map(|(name, value)| (*name, value))
    }
}

/// Resolved resources and styles for one variant, density, and set of system inputs.
///
/// Cloning is cheap; resolution happens once in [`Theme::with_options`].
///
/// [`resolve`](Self::resolve) returns any kind of value. The typed accessors
/// ([`color`](Self::color), [`brush`](Self::brush), [`thickness`](Self::thickness),
/// [`corner_radius`](Self::corner_radius), [`double`](Self::double), and
/// [`font_weight`](Self::font_weight)) are for keys whose type is known: for a key of
/// another type, or one without a value in this variant, they panic in builds with
/// debug assertions and otherwise return a transparent, zero, or normal value.
#[derive(Clone, Debug)]
pub struct Theme {
    variant: ThemeVariant,
    density: Density,
    inputs: SystemInputs,
    values: Arc<[ResourceValue]>,
    styles: Arc<[Option<Style>]>,
}

impl PartialEq for Theme {
    fn eq(&self, other: &Self) -> bool {
        self.variant == other.variant
            && self.density == other.density
            && self.inputs == other.inputs
    }
}

impl Theme {
    /// Resolves the theme for `variant` with Standard density and default system inputs.
    pub fn new(variant: ThemeVariant) -> Self {
        Self::with_options(variant, Density::Standard, SystemInputs::default())
    }

    /// Resolves the theme for `variant`, `density`, and `inputs`.
    pub fn with_options(variant: ThemeVariant, density: Density, inputs: SystemInputs) -> Self {
        let resolver = Resolver {
            variant,
            density,
            inputs: &inputs,
        };
        let values: Arc<[ResourceValue]> = (0..KEY_NAMES.len())
            .map(|index| resolver.resolve(index as u16, 0))
            .collect();
        let styles = (0..STYLE_NAMES.len())
            .map(|index| resolver.style(index, &values, 0))
            .collect();
        Self {
            variant,
            density,
            inputs,
            values,
            styles,
        }
    }

    /// The theme variant.
    pub fn variant(&self) -> ThemeVariant {
        self.variant
    }

    /// The density.
    pub fn density(&self) -> Density {
        self.density
    }

    /// The system inputs used for resolution.
    pub fn inputs(&self) -> &SystemInputs {
        &self.inputs
    }

    /// The resolved value of `key`.
    pub fn resolve(&self, key: ResourceKey) -> &ResourceValue {
        &self.values[usize::from(key.0)]
    }

    /// The resolved value of `key` as a color. Brushes yield their representative color.
    pub fn color(&self, key: ResourceKey) -> Color {
        match self.resolve(key) {
            ResourceValue::Color(color) => *color,
            ResourceValue::Brush(brush) => brush.representative_color(),
            other => mismatch(key, "a color", other, Color::TRANSPARENT),
        }
    }

    /// The resolved value of `key` as a brush. Colors become solid brushes.
    pub fn brush(&self, key: ResourceKey) -> Brush {
        match self.resolve(key) {
            ResourceValue::Brush(brush) => brush.clone(),
            ResourceValue::Color(color) => Brush::Solid(*color),
            other => mismatch(key, "a brush", other, Brush::Solid(Color::TRANSPARENT)),
        }
    }

    /// The resolved value of `key` as a thickness. Numbers become uniform thicknesses.
    pub fn thickness(&self, key: ResourceKey) -> Thickness {
        match self.resolve(key) {
            ResourceValue::Thickness(value) => *value,
            ResourceValue::Double(value) => Thickness::uniform(*value as f32),
            other => mismatch(key, "a thickness", other, Thickness::default()),
        }
    }

    /// The resolved value of `key` as a corner radius.
    pub fn corner_radius(&self, key: ResourceKey) -> CornerRadius {
        match self.resolve(key) {
            ResourceValue::CornerRadius(value) => *value,
            other => mismatch(key, "a corner radius", other, CornerRadius::default()),
        }
    }

    /// The resolved value of `key` as a number.
    pub fn double(&self, key: ResourceKey) -> f64 {
        match self.resolve(key) {
            ResourceValue::Double(value) => *value,
            ResourceValue::Int(value) => *value as f64,
            other => mismatch(key, "a number", other, 0.0),
        }
    }

    /// The resolved value of `key` as a font weight.
    pub fn font_weight(&self, key: ResourceKey) -> FontWeight {
        match self.resolve(key) {
            ResourceValue::FontWeight(value) => *value,
            other => mismatch(key, "a font weight", other, FontWeight::NORMAL),
        }
    }

    /// The resolved style for `key`, if it is defined for this density.
    pub fn style(&self, key: StyleKey) -> Option<&Style> {
        self.styles[usize::from(key.0)].as_ref()
    }

    /// The effective style of a control of `target_type`, as XAML applies it: the
    /// default style (the implicit style for the type) with an optional explicit
    /// style's setters on top. An explicit `Style` does not replace the default
    /// style; properties it does not set keep their default-style values.
    pub fn control_style(&self, target_type: &str, explicit: Option<StyleKey>) -> Style {
        let default = StyleKey::implicit(target_type).and_then(|key| self.style(key));
        let mut style = default.cloned().unwrap_or(Style {
            target_type: "",
            setters: Vec::new(),
        });
        if let Some(explicit) = explicit.and_then(|key| self.style(key)) {
            style.target_type = explicit.target_type;
            for (property, value) in explicit.setters() {
                match style.setters.iter_mut().find(|(name, _)| *name == property) {
                    Some(slot) => slot.1 = value.clone(),
                    None => style.setters.push((property, value.clone())),
                }
            }
        }
        style
    }
}

fn mismatch<T>(key: ResourceKey, expected: &str, found: &ResourceValue, fallback: T) -> T {
    debug_assert!(
        false,
        "resource {} is not {expected}: {found:?}",
        key.name()
    );
    fallback
}

const MAX_DEPTH: usize = 32;

struct Resolver<'a> {
    variant: ThemeVariant,
    density: Density,
    inputs: &'a SystemInputs,
}

impl Resolver<'_> {
    fn layer_active(&self, layer: Layer) -> bool {
        layer != Layer::Compact || self.density == Density::Compact
    }

    fn raw(&self, key: u16) -> Option<&'static Raw> {
        let wanted = self.variant.dict();
        ENTRIES[usize::from(key)]
            .iter()
            .find(|entry| {
                self.layer_active(entry.layer)
                    && (entry.dict == Dict::Shared || entry.dict == wanted)
            })
            .map(|entry| &entry.value)
    }

    fn resolve(&self, key: u16, depth: usize) -> ResourceValue {
        if depth > MAX_DEPTH {
            return ResourceValue::Missing;
        }
        let Some(raw) = self.raw(key) else {
            return self
                .inputs
                .color(KEY_NAMES[usize::from(key)])
                .map_or(ResourceValue::Missing, ResourceValue::Color);
        };
        let depth = depth + 1;
        match *raw {
            Raw::Color(src) => self
                .color(src, depth)
                .map_or(ResourceValue::Missing, ResourceValue::Color),
            Raw::Alias(target) => self.resolve(target, depth),
            Raw::Solid { color, opacity } => self
                .color(color, depth)
                .map_or(ResourceValue::Missing, |color| {
                    ResourceValue::Brush(Brush::Solid(color.with_opacity(opacity)))
                }),
            Raw::Gradient(gradient) => {
                let stops = gradient
                    .stops
                    .iter()
                    .map(|(offset, color)| {
                        self.color(*color, depth).map(|color| GradientStop {
                            offset: *offset,
                            color,
                        })
                    })
                    .collect::<Option<Vec<_>>>();
                stops.map_or(ResourceValue::Missing, |stops| {
                    ResourceValue::Brush(Brush::LinearGradient(LinearGradient {
                        start: Point {
                            x: gradient.start.0,
                            y: gradient.start.1,
                        },
                        end: Point {
                            x: gradient.end.0,
                            y: gradient.end.1,
                        },
                        mapping: if gradient.absolute {
                            GradientMapping::Absolute
                        } else {
                            GradientMapping::RelativeToBoundingBox
                        },
                        stops,
                        relative_transform: gradient.transform.map(|[sx, sy, cx, cy]| {
                            ScaleTransform {
                                scale_x: sx,
                                scale_y: sy,
                                center_x: cx,
                                center_y: cy,
                            }
                        }),
                        opacity: gradient.opacity,
                    }))
                })
            }
            Raw::Acrylic {
                tint,
                tint_opacity,
                luminosity,
                fallback,
            } => match (self.color(tint, depth), self.color(fallback, depth)) {
                (Some(tint), Some(fallback)) => ResourceValue::Brush(Brush::Acrylic(Acrylic {
                    tint,
                    tint_opacity,
                    tint_luminosity_opacity: luminosity,
                    fallback,
                })),
                _ => ResourceValue::Missing,
            },
            Raw::Thickness([l, t, r, b]) => ResourceValue::Thickness(Thickness::new(l, t, r, b)),
            Raw::CornerRadius([tl, tr, br, bl]) => {
                ResourceValue::CornerRadius(CornerRadius::new(tl, tr, br, bl))
            }
            Raw::Double(value) => ResourceValue::Double(value),
            Raw::Int(value) => ResourceValue::Int(value),
            Raw::Bool(value) => ResourceValue::Bool(value),
            Raw::Str(value) => ResourceValue::String(value),
            Raw::FontWeight(value) => ResourceValue::FontWeight(FontWeight(value)),
            Raw::FontFamily(value) => ResourceValue::FontFamily(value),
            Raw::SystemBackdrop(kind) => ResourceValue::SystemBackdrop(kind),
        }
    }

    fn color(&self, src: ColorSrc, depth: usize) -> Option<Color> {
        match src {
            ColorSrc::Literal(argb) => Some(Color::from_argb(argb)),
            ColorSrc::Ref(key) => match self.resolve(key, depth) {
                ResourceValue::Color(color) => Some(color),
                ResourceValue::Brush(brush) => Some(brush.representative_color()),
                _ => None,
            },
        }
    }

    fn style(&self, index: usize, values: &[ResourceValue], depth: usize) -> Option<Style> {
        if depth > MAX_DEPTH {
            return None;
        }
        let active = || {
            STYLE_DEFS[index]
                .iter()
                .filter(|def| self.layer_active(def.layer))
        };
        // An empty style changes nothing, so it must not hide the default style of a
        // lower layer (`Deprecated_themeresources.xaml` has one for `ProgressBar`).
        let def = active()
            .find(|def| def.based_on.is_some() || !def.setters.is_empty())
            .or_else(|| active().next())?;
        let mut setters = match def.based_on {
            Some(base) => {
                let base = STYLE_NAMES.binary_search(&base).ok()?;
                self.style(base, values, depth + 1)?.setters
            }
            None => Vec::new(),
        };
        let mut overrides: HashMap<&str, usize> = setters
            .iter()
            .enumerate()
            .map(|(i, (name, _))| (*name, i))
            .collect();
        for (property, setter) in def.setters {
            let value = match *setter {
                RawSetter::Resource(key) => {
                    SetterValue::Resource(ResourceKey(key), values[usize::from(key)].clone())
                }
                RawSetter::Literal(text) => SetterValue::Literal(text),
            };
            match overrides.get(property) {
                Some(&slot) => setters[slot].1 = value,
                None => {
                    overrides.insert(property, setters.len());
                    setters.push((property, value));
                }
            }
        }
        Some(Style {
            target_type: def.target,
            setters,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A key that has a definition for a variant must resolve to a value: this
    /// catches broken references and unsupported resource kinds.
    #[test]
    fn defined_keys_resolve() {
        for variant in [
            ThemeVariant::Light,
            ThemeVariant::Dark,
            ThemeVariant::HighContrast,
        ] {
            for density in [Density::Standard, Density::Compact] {
                let theme = Theme::with_options(variant, density, SystemInputs::default());
                let resolver = Resolver {
                    variant,
                    density,
                    inputs: theme.inputs(),
                };
                for key in ResourceKey::all() {
                    let defined =
                        resolver.raw(key.0).is_some() || theme.inputs().color(key.name()).is_some();
                    if defined {
                        assert_ne!(
                            theme.resolve(key),
                            &ResourceValue::Missing,
                            "{variant:?}/{density:?}: {} does not resolve",
                            key.name()
                        );
                    }
                }
            }
        }
    }
}
