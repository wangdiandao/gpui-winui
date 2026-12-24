//! `cargo xtask xaml-import`: generates `crates/theme/src/generated/` from the
//! microsoft-ui-xaml XAML vendored under `third_party/microsoft-ui-xaml`.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
    io::Write as _,
    path::Path,
    process::{Command, Stdio},
};

use roxmltree::{Document, Node};
use sha2::{Digest, Sha256};

use crate::{Result, gallery::require_entries};

const VENDOR_ROOT: &str = "third_party/microsoft-ui-xaml";
const OUTPUT_DIR: &str = "crates/theme/src/generated";
const REVISION: &str = "microsoft/microsoft-ui-xaml winui3/release/2.5.4-experimental (7b12709347527238494ca28cb9fed326d513e779)";
const XAML_NS: &str = "http://schemas.microsoft.com/winfx/2006/xaml";
/// Keys WinUI resolves from the operating system; see `SystemInputs` in the theme crate.
const SYSTEM_KEYS: [&str; 15] = [
    "SystemAccentColor",
    "SystemAccentColorDark1",
    "SystemAccentColorDark2",
    "SystemAccentColorDark3",
    "SystemAccentColorLight1",
    "SystemAccentColorLight2",
    "SystemAccentColorLight3",
    "SystemColorButtonFaceColor",
    "SystemColorButtonTextColor",
    "SystemColorGrayTextColor",
    "SystemColorHighlightColor",
    "SystemColorHighlightTextColor",
    "SystemColorHotlightColor",
    "SystemColorWindowColor",
    "SystemColorWindowTextColor",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Layer {
    /// The framework's `generic.xaml`.
    Generic,
    /// `DefaultStyle` pages, merged into the controls library's `generic.xaml`.
    DefaultStyles,
    /// `ThemeResources` pages, merged into `themeresources.xaml` (`XamlControlsResources`).
    ThemeResources,
    /// `CompactPage` items, merged after the theme resources into `compact_themeresources.xaml`.
    Compact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Dict {
    Shared,
    Default,
    Light,
    HighContrast,
}

#[derive(Clone, Debug, PartialEq)]
enum ColorSrc {
    Literal(u32),
    Ref(String),
}

#[derive(Clone, Debug, PartialEq)]
struct Gradient {
    start: (f32, f32),
    end: (f32, f32),
    absolute: bool,
    stops: Vec<(f32, ColorSrc)>,
    transform: Option<[f32; 4]>,
    opacity: f32,
}

#[derive(Clone, Debug, PartialEq)]
enum Value {
    Color(ColorSrc),
    Alias(String),
    Solid {
        color: ColorSrc,
        opacity: f32,
    },
    Gradient(Gradient),
    Acrylic {
        tint: ColorSrc,
        tint_opacity: f32,
        luminosity: Option<f32>,
        fallback: ColorSrc,
    },
    Thickness([f32; 4]),
    CornerRadius([f32; 4]),
    Double(f64),
    Int(i64),
    Bool(bool),
    Str(String),
    FontWeight(u16),
    FontFamily(String),
    SystemBackdrop(String),
}

#[derive(Clone, Debug, PartialEq)]
enum Setter {
    Resource(String),
    Literal(String),
}

#[derive(Clone, Debug, PartialEq)]
struct StyleDef {
    target: String,
    based_on: Option<String>,
    setters: Vec<(String, Setter)>,
}

#[derive(Default)]
struct Import {
    /// `(key, layer, dict)` → value and defining file.
    resources: BTreeMap<(String, Layer, Dict), (Value, String)>,
    /// `(style name, layer)` → style and defining file.
    styles: BTreeMap<(String, Layer), (StyleDef, String)>,
    skipped: BTreeMap<String, usize>,
    /// Definitions replaced by a later, different definition of the same key.
    replaced: usize,
    errors: Vec<String>,
    inputs: Vec<(String, String)>,
}

pub(crate) fn run(check: bool) -> Result {
    let import = import()?;
    if !import.errors.is_empty() {
        return Err(format!(
            "xaml-import found {} problems:\n  {}",
            import.errors.len(),
            import.errors.join("\n  ")
        )
        .into());
    }
    let files = emit(&import)?;
    let mut stale = Vec::new();
    for (name, contents) in &files {
        let path = Path::new(OUTPUT_DIR).join(name);
        let current = fs::read_to_string(&path)
            .unwrap_or_default()
            .replace("\r\n", "\n");
        if current != *contents {
            if check {
                stale.push(path.display().to_string());
            } else {
                fs::create_dir_all(OUTPUT_DIR)?;
                fs::write(&path, contents)?;
            }
        }
    }
    if check {
        if !stale.is_empty() {
            return Err(format!(
                "generated theme is out of date ({}); run cargo xtask xaml-import",
                stale.join(", ")
            )
            .into());
        }
        println!(
            "Checked generated theme against {} XAML files",
            import.inputs.len()
        );
    } else {
        let resources = import
            .resources
            .keys()
            .map(|(key, ..)| key)
            .collect::<BTreeSet<_>>()
            .len();
        println!(
            "Imported {resources} resource keys and {} styles from {} XAML files",
            import
                .styles
                .keys()
                .map(|(name, _)| name)
                .collect::<BTreeSet<_>>()
                .len(),
            import.inputs.len()
        );
        println!("  {} definitions replaced by later pages", import.replaced);
        for (kind, count) in &import.skipped {
            println!("  skipped {count} <{kind}>");
        }
    }
    Ok(())
}

/// One XAML page, in merge order.
#[derive(Clone, Debug, PartialEq)]
struct Page {
    /// Path relative to the vendor root, with `/` separators.
    path: String,
    layer: Layer,
    /// Lines containing any of these patterns are removed before parsing.
    release_filter: Option<&'static [&'static str]>,
}

/// `controls/tools/UpdateThemeResources.ps1`: release builds use copies of these
/// files with the lines for pre-release APIs removed.
const RELEASE_FILTERS: [(&str, &[&str]); 3] = [
    (
        "AutoSuggestBox_themeresources.xaml",
        &["InputValidation", "ErrorTemplate", "ValidationContext"],
    ),
    ("ComboBox_themeresources.xaml", &["ErrorTemplate"]),
    ("TextBox_themeresources.xaml", &["ErrorTemplate"]),
];

const PROJECT_IMPORTS: &str = "controls/ProjectImports.targets";
/// The imports of the separate `Microsoft.UI.Xaml.Controls.Tabular` library
/// (`TabularControlsResources`), which hosts `TableView`.
const TABULAR_IMPORTS: &str = "controls/Tabular.ProjectImports.targets";
const CONTROLS_PROJECT: &str = "controls/dev/dll/Microsoft.UI.Xaml.Controls.vcxproj";
const GENERIC: &str = "dxaml/xcp/dxaml/themes/generic.xaml";
const MSBUILD_NS: &str = "http://schemas.microsoft.com/developer/msbuild/2003";

fn read_text(root: &Path, relative: &str) -> Result<String> {
    let text =
        fs::read_to_string(root.join(relative)).map_err(|error| format!("{relative}: {error}"))?;
    Ok(text.trim_start_matches('\u{feff}').to_owned())
}

/// The `.vcxitems` projects imported by `targets` (a `*ProjectImports.targets`
/// file under `controls/`), in import order.
fn imported_projects(root: &Path, targets: &str) -> Result<Vec<String>> {
    let text = read_text(root, targets)?;
    let document = Document::parse(&text).map_err(|error| format!("{targets}: {error}"))?;
    document
        .descendants()
        .filter(|node| node.has_tag_name((MSBUILD_NS, "Import")))
        .map(|import| {
            let project = import
                .attribute("Project")
                .ok_or("Import without Project")?;
            let relative = project
                .strip_prefix("$(MSBuildThisFileDirectory)")
                .ok_or_else(|| format!("unexpected import {project}"))?;
            Ok(format!("controls/{}", relative.replace('\\', "/")))
        })
        .collect()
}

/// The `DefaultStyle` and `ThemeResources` pages that `project` lists, with their
/// priorities, in document order. `project` is a `.vcxitems` project or a
/// `*ProjectImports.targets` file.
fn project_pages(root: &Path, project: &str) -> Result<Vec<(u8, Page)>> {
    let dir = project
        .rsplit_once('/')
        .map_or("", |(dir, _)| dir)
        .to_owned();
    let text = read_text(root, project)?;
    let document = Document::parse(&text).map_err(|error| format!("{project}: {error}"))?;
    let mut pages = Vec::new();
    for page in document
        .descendants()
        .filter(|node| node.has_tag_name((MSBUILD_NS, "Page")))
    {
        let metadata = |name: &str| {
            page.children()
                .find(|child| child.has_tag_name((MSBUILD_NS, name)))
                .and_then(|child| child.text())
                .map(str::trim)
        };
        let layer = match metadata("Type") {
            Some("ThemeResources") => Layer::ThemeResources,
            Some("DefaultStyle") => Layer::DefaultStyles,
            _ => continue,
        };
        if metadata("UseVisualStyle") == Some("V2dot5") {
            continue;
        }
        let release_copy = match page.attribute("Condition").map(|c| c.replace(' ', "")) {
            None => false,
            Some(condition) if condition == "$(MUXFinalRelease)!='true'" => continue,
            Some(condition) if condition == "$(MUXFinalRelease)=='true'" => true,
            Some(condition) => {
                return Err(format!("{project}: unsupported condition {condition}").into());
            }
        };
        let include = page
            .attribute("Include")
            .ok_or("Page without Include")?
            .replace('\\', "/");
        let file = include
            .strip_prefix("$(MSBuildThisFileDirectory)")
            .or_else(|| include.strip_prefix("$(MUXProjectRoot)BuildOutput/Temp/ThemeResources/"))
            .unwrap_or(&include)
            .to_owned();
        let release_filter = if release_copy {
            let (_, filter) = RELEASE_FILTERS
                .iter()
                .find(|(name, _)| *name == file)
                .ok_or_else(|| format!("{project}: no release filter for {file}"))?;
            Some(*filter)
        } else {
            None
        };
        let priority = match metadata("Priority") {
            Some(priority) => priority
                .parse::<u8>()
                .map_err(|_| format!("{project}: bad priority {priority}"))?,
            None => u8::MAX,
        };
        pages.push((
            priority,
            Page {
                path: format!("{dir}/{file}"),
                layer,
                release_filter,
            },
        ));
    }
    Ok(pages)
}

/// The pages of one library (`ProjectImports.targets` or `Tabular.ProjectImports.targets`):
/// the pages of its imported projects in import order, then the pages the targets file
/// lists itself, ordered by `Priority` (1–8, then undefined) with a stable sort.
fn library_pages(root: &Path, targets: &str) -> Result<Vec<Page>> {
    let mut ordered = Vec::new();
    for vcxitems in imported_projects(root, targets)? {
        ordered.extend(project_pages(root, &vcxitems)?);
    }
    ordered.extend(project_pages(root, targets)?);
    // A stable sort keeps import order within each priority.
    ordered.sort_by_key(|(priority, _)| *priority);
    Ok(ordered.into_iter().map(|(_, page)| page).collect())
}

/// Resolves the pages WinUI's build merges, in merge order.
///
/// Mirrors `CategorizeSharedPages` in `controls/dev/dll/Microsoft.UI.Xaml.Common.targets`:
/// every feature is enabled (as in product builds); pages are ordered by `Priority`
/// (1–8, then undefined) and then by import order; `DefaultStyle` and
/// `ThemeResources` pages are merged separately; pages for the `V2dot5` visual
/// style are not part of the default (latest) build; release builds use the
/// filtered copies made by `UpdateThemeResources.ps1`.
///
/// The Tabular library (`TabularControlsResources`) is merged by applications after
/// `XamlControlsResources`, so its default styles follow the controls library's
/// default styles and its theme resources follow the controls library's theme
/// resources.
fn pages(root: &Path) -> Result<Vec<Page>> {
    let controls = library_pages(root, PROJECT_IMPORTS)?;
    let tabular = library_pages(root, TABULAR_IMPORTS)?;

    let mut pages = vec![Page {
        path: GENERIC.to_owned(),
        layer: Layer::Generic,
        release_filter: None,
    }];
    for layer in [Layer::DefaultStyles, Layer::ThemeResources] {
        for library in [&controls, &tabular] {
            pages.extend(library.iter().filter(|page| page.layer == layer).cloned());
        }
    }
    let text = read_text(root, CONTROLS_PROJECT)?;
    let project = Document::parse(&text).map_err(|error| format!("{CONTROLS_PROJECT}: {error}"))?;
    for page in project
        .descendants()
        .filter(|node| node.has_tag_name((MSBUILD_NS, "CompactPage")))
    {
        let include = page
            .attribute("Include")
            .ok_or("CompactPage without Include")?
            .replace('\\', "/");
        let file = include
            .strip_prefix("$(MSBuildThisFileDirectory)")
            .unwrap_or(&include);
        pages.push(Page {
            path: format!("controls/dev/dll/{file}"),
            layer: Layer::Compact,
            release_filter: None,
        });
    }
    Ok(pages)
}

/// `cargo xtask vendor-xaml <microsoft-ui-xaml checkout>`: replaces
/// `third_party/microsoft-ui-xaml` with the project files and the pages they merge.
pub(crate) fn vendor(upstream: &Path) -> Result {
    let target = Path::new(VENDOR_ROOT);
    let mut files = vec![
        "LICENSE".to_owned(),
        PROJECT_IMPORTS.to_owned(),
        TABULAR_IMPORTS.to_owned(),
        CONTROLS_PROJECT.to_owned(),
    ];
    files.extend(imported_projects(upstream, PROJECT_IMPORTS)?);
    files.extend(imported_projects(upstream, TABULAR_IMPORTS)?);
    files.extend(pages(upstream)?.into_iter().map(|page| page.path));
    files.sort();
    files.dedup();
    require_entries(upstream, files.iter().map(String::as_str))?;
    let readme = fs::read(target.join("README.md"))?;
    if target.exists() {
        fs::remove_dir_all(target)?;
    }
    for file in &files {
        let destination = target.join(file);
        fs::create_dir_all(destination.parent().ok_or("bad vendored path")?)?;
        fs::copy(upstream.join(file), &destination).map_err(|error| format!("{file}: {error}"))?;
    }
    fs::write(target.join("README.md"), readme)?;
    println!("Vendored {} files into {VENDOR_ROOT}", files.len());
    Ok(())
}

fn import() -> Result<Import> {
    let mut import = Import::default();
    let root = Path::new(VENDOR_ROOT);
    for page in pages(root)? {
        let bytes =
            fs::read(root.join(&page.path)).map_err(|error| format!("{}: {error}", page.path))?;
        import
            .inputs
            .push((page.path.clone(), hex(&Sha256::digest(&bytes))));
        let mut text = String::from_utf8(bytes)?
            .trim_start_matches('\u{feff}')
            .to_owned();
        if let Some(filter) = page.release_filter {
            text = text
                .split_inclusive('\n')
                .filter(|line| !filter.iter().any(|pattern| line.contains(pattern)))
                .collect();
        }
        let relative = page.path.as_str();
        let layer = page.layer;
        let document = Document::parse(&text).map_err(|error| format!("{relative}: {error}"))?;
        let root = document.root_element();
        if root.tag_name().name() != "ResourceDictionary" {
            continue;
        }
        for child in root.children().filter(Node::is_element) {
            match child.tag_name().name() {
                "ResourceDictionary.ThemeDictionaries" => {
                    for theme in child.children().filter(Node::is_element) {
                        let dict = match theme.attribute((XAML_NS, "Key")) {
                            Some("Default" | "Dark") => Dict::Default,
                            Some("Light") => Dict::Light,
                            Some("HighContrast") => Dict::HighContrast,
                            other => {
                                import.errors.push(format!(
                                    "{relative}: unknown theme dictionary {other:?}"
                                ));
                                continue;
                            }
                        };
                        for item in theme.children().filter(Node::is_element) {
                            import.item(item, layer, dict, relative);
                        }
                    }
                }
                "ResourceDictionary.MergedDictionaries" => {
                    *import
                        .skipped
                        .entry("MergedDictionaries".into())
                        .or_default() += 1;
                }
                _ => import.item(child, layer, Dict::Shared, relative),
            }
        }
    }
    import.validate_references();
    Ok(import)
}

impl Import {
    fn item(&mut self, node: Node, layer: Layer, dict: Dict, file: &str) {
        let kind = node.tag_name().name();
        if kind == "Style" {
            self.style(node, layer, file);
            return;
        }
        let Some(key) = resource_key(node) else {
            *self
                .skipped
                .entry(format!("{kind} without x:Key"))
                .or_default() += 1;
            return;
        };
        let value = match parse_value(node) {
            Ok(Some(value)) => value,
            Ok(None) => {
                *self.skipped.entry(kind.to_owned()).or_default() += 1;
                return;
            }
            Err(error) => {
                self.errors.push(format!("{file}: {key}: {error}"));
                return;
            }
        };
        self.insert_resource(key, layer, dict, value, file);
    }

    /// Inserts with the semantics of `MergedDictionary.AddNode` in
    /// `controls/tools/CustomTasks/MergedDictionary.cs`: a later definition of a key
    /// replaces an earlier one, and a theme-dictionary definition removes the key
    /// from the enclosing shared dictionary.
    fn insert_resource(&mut self, key: &str, layer: Layer, dict: Dict, value: Value, file: &str) {
        if dict != Dict::Shared {
            self.resources
                .remove(&(key.to_owned(), layer, Dict::Shared));
        }
        let previous = self.resources.insert(
            (key.to_owned(), layer, dict),
            (value.clone(), file.to_owned()),
        );
        if previous.is_some_and(|(previous, _)| previous != value) {
            self.replaced += 1;
        }
    }

    fn style(&mut self, node: Node, layer: Layer, file: &str) {
        let Some(target) = node.attribute("TargetType") else {
            self.errors
                .push(format!("{file}: Style without TargetType"));
            return;
        };
        let target = strip_prefix(target).to_owned();
        let name = match resource_key(node) {
            Some(key) => key.to_owned(),
            None => format!("implicit:{target}"),
        };
        let based_on = match node.attribute("BasedOn").map(markup) {
            Some(Some(Markup::Resource(base))) => Some(base),
            Some(_) => {
                self.errors
                    .push(format!("{file}: {name}: unsupported BasedOn"));
                return;
            }
            None => None,
        };
        let mut setters = Vec::new();
        for setter in node.children().filter(|child| child.has_tag_name("Setter")) {
            let (Some(property), Some(value)) =
                (setter.attribute("Property"), setter.attribute("Value"))
            else {
                *self
                    .skipped
                    .entry("Setter with element value".into())
                    .or_default() += 1;
                continue;
            };
            let value = match markup(value) {
                Some(Markup::Resource(key)) => Setter::Resource(key),
                Some(Markup::Null) => Setter::Literal("{x:Null}".into()),
                Some(Markup::Other) => {
                    *self
                        .skipped
                        .entry("Setter with binding".into())
                        .or_default() += 1;
                    continue;
                }
                None => Setter::Literal(value.to_owned()),
            };
            setters.push((property.to_owned(), value));
        }
        let def = StyleDef {
            target,
            based_on,
            setters,
        };
        let previous = self
            .styles
            .insert((name, layer), (def.clone(), file.to_owned()));
        if previous.is_some_and(|(previous, _)| previous != def) {
            self.replaced += 1;
        }
    }

    fn defined(&self) -> BTreeSet<&str> {
        self.resources
            .keys()
            .map(|(key, ..)| key.as_str())
            .collect()
    }

    fn validate_references(&mut self) {
        let defined = self.defined();
        let style_names = self
            .styles
            .keys()
            .map(|(name, _)| name.as_str())
            .collect::<BTreeSet<_>>();
        let mut errors = Vec::new();
        let known = |key: &str| defined.contains(key) || SYSTEM_KEYS.contains(&key);
        for ((key, ..), (value, file)) in &self.resources {
            for reference in references(value) {
                if !known(reference) {
                    errors.push(format!(
                        "{file}: {key} references unknown resource {reference}"
                    ));
                }
            }
        }
        let mut unresolved_setters = Vec::new();
        for ((name, layer), (style, file)) in &self.styles {
            if let Some(base) = &style.based_on
                && !style_names.contains(base.as_str())
            {
                errors.push(format!(
                    "{file}: style {name} is based on unknown style {base}"
                ));
            }
            for (index, (_, setter)) in style.setters.iter().enumerate() {
                if let Setter::Resource(key) = setter
                    && !known(key)
                {
                    unresolved_setters.push((name.clone(), *layer, index));
                }
            }
        }
        // Setters may reference resources of kinds that are not imported (styles,
        // templates); those setters are dropped and counted.
        for (name, layer, index) in unresolved_setters.into_iter().rev() {
            if let Some((style, _)) = self.styles.get_mut(&(name, layer)) {
                style.setters.remove(index);
                *self
                    .skipped
                    .entry("Setter referencing a non-imported resource".into())
                    .or_default() += 1;
            }
        }
        self.errors.extend(errors);
    }
}

fn color_ref(src: &ColorSrc) -> Option<&str> {
    match src {
        ColorSrc::Ref(key) => Some(key.as_str()),
        ColorSrc::Literal(_) => None,
    }
}

fn references(value: &Value) -> Vec<&str> {
    let color = color_ref;
    match value {
        Value::Color(src) | Value::Solid { color: src, .. } => color(src).into_iter().collect(),
        Value::Alias(key) => vec![key.as_str()],
        Value::Gradient(gradient) => gradient
            .stops
            .iter()
            .filter_map(|(_, src)| color(src))
            .collect(),
        Value::Acrylic { tint, fallback, .. } => [color(tint), color(fallback)]
            .into_iter()
            .flatten()
            .collect(),
        _ => Vec::new(),
    }
}

enum Markup {
    Resource(String),
    Null,
    Other,
}

/// Parses a markup extension. Returns `None` for plain literals.
fn markup(text: &str) -> Option<Markup> {
    let inner = text.trim().strip_prefix('{')?.strip_suffix('}')?.trim();
    let (name, argument) = inner.split_once(char::is_whitespace).unwrap_or((inner, ""));
    Some(match name {
        "ThemeResource" | "StaticResource" => {
            let argument = argument.trim();
            Markup::Resource(
                argument
                    .strip_prefix("ResourceKey=")
                    .unwrap_or(argument)
                    .to_owned(),
            )
        }
        "x:Null" => Markup::Null,
        _ => Markup::Other,
    })
}

/// A resource's key: `x:Key`, or `x:Name`, which XAML also accepts as a key.
fn resource_key<'a>(node: Node<'a, '_>) -> Option<&'a str> {
    node.attribute((XAML_NS, "Key"))
        .or_else(|| node.attribute((XAML_NS, "Name")))
}

fn strip_prefix(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, local)| local)
}

fn text_of(node: Node) -> String {
    node.text().unwrap_or_default().trim().to_owned()
}

fn parse_color_src(text: &str) -> std::result::Result<ColorSrc, String> {
    match markup(text) {
        Some(Markup::Resource(key)) => Ok(ColorSrc::Ref(key)),
        Some(_) => Err(format!("unsupported color {text}")),
        None => parse_color_literal(text).map(ColorSrc::Literal),
    }
}

fn parse_color_literal(text: &str) -> std::result::Result<u32, String> {
    let text = text.trim();
    if let Some(hex) = text.strip_prefix('#') {
        let value = u32::from_str_radix(hex, 16).map_err(|_| format!("bad color {text}"))?;
        return match hex.len() {
            6 => Ok(0xFF00_0000 | value),
            8 => Ok(value),
            _ => Err(format!("bad color {text}")),
        };
    }
    match text {
        "Transparent" => Ok(0x00FF_FFFF),
        "White" => Ok(0xFFFF_FFFF),
        "Black" => Ok(0xFF00_0000),
        "LightGray" => Ok(0xFFD3_D3D3),
        _ => Err(format!("unknown named color {text}")),
    }
}

fn parse_f32(text: &str) -> std::result::Result<f32, String> {
    text.trim()
        .parse()
        .map_err(|_| format!("bad number {text}"))
}

fn parse_numbers(text: &str, kind: &str) -> std::result::Result<[f32; 4], String> {
    let values = text
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .map(parse_f32)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    match (kind, values.as_slice()) {
        (_, [a]) => Ok([*a; 4]),
        ("Thickness", [h, v]) => Ok([*h, *v, *h, *v]),
        (_, [a, b, c, d]) => Ok([*a, *b, *c, *d]),
        _ => Err(format!("bad {kind} {text}")),
    }
}

fn parse_point(text: &str) -> std::result::Result<(f32, f32), String> {
    let (x, y) = text
        .split_once(',')
        .ok_or_else(|| format!("bad point {text}"))?;
    Ok((parse_f32(x)?, parse_f32(y)?))
}

fn parse_font_weight(text: &str) -> std::result::Result<u16, String> {
    Ok(match text {
        "Thin" => 100,
        "ExtraLight" | "UltraLight" => 200,
        "Light" => 300,
        "SemiLight" => 350,
        "Normal" | "Regular" => 400,
        "Medium" => 500,
        "SemiBold" | "DemiBold" => 600,
        "Bold" => 700,
        "ExtraBold" | "UltraBold" => 800,
        "Black" | "Heavy" => 900,
        "ExtraBlack" | "UltraBlack" => 950,
        other => other
            .parse()
            .map_err(|_| format!("bad font weight {other}"))?,
    })
}

fn parse_value(node: Node) -> std::result::Result<Option<Value>, String> {
    let is_xaml = node.tag_name().namespace() == Some(XAML_NS);
    let text = text_of(node);
    Ok(Some(match (is_xaml, node.tag_name().name()) {
        (false, "Color") => Value::Color(ColorSrc::Literal(parse_color_literal(&text)?)),
        (false, "StaticResource") => Value::Alias(
            node.attribute("ResourceKey")
                .ok_or("StaticResource without ResourceKey")?
                .to_owned(),
        ),
        (false, "SolidColorBrush") => {
            let color = match node.attribute("Color") {
                Some(color) => parse_color_src(color)?,
                None if !text.is_empty() => parse_color_src(&text)?,
                None => ColorSrc::Literal(0x00FF_FFFF),
            };
            let opacity = node
                .attribute("Opacity")
                .map(parse_f32)
                .transpose()?
                .unwrap_or(1.0);
            Value::Solid { color, opacity }
        }
        (false, "LinearGradientBrush") => Value::Gradient(parse_gradient(node)?),
        (false, "AcrylicBrush") => Value::Acrylic {
            tint: parse_color_src(
                node.attribute("TintColor")
                    .ok_or("AcrylicBrush without TintColor")?,
            )?,
            tint_opacity: node
                .attribute("TintOpacity")
                .map(parse_f32)
                .transpose()?
                .unwrap_or(1.0),
            luminosity: node
                .attribute("TintLuminosityOpacity")
                .map(parse_f32)
                .transpose()?,
            fallback: parse_color_src(node.attribute("FallbackColor").unwrap_or("Transparent"))?,
        },
        (false, "Thickness") => Value::Thickness(parse_numbers(&text, "Thickness")?),
        (false, "CornerRadius") => Value::CornerRadius(parse_numbers(&text, "CornerRadius")?),
        (false, "FontWeight") => Value::FontWeight(parse_font_weight(&text)?),
        (false, "FontFamily") => Value::FontFamily(text),
        (true, "Double") => Value::Double(text.parse().map_err(|_| format!("bad double {text}"))?),
        (true, "Int32") => Value::Int(text.parse().map_err(|_| format!("bad int {text}"))?),
        (true, "Boolean") => Value::Bool(match text.as_str() {
            "True" | "true" => true,
            "False" | "false" => false,
            _ => return Err(format!("bad boolean {text}")),
        }),
        (true, "String") => Value::Str(text),
        (false, kind @ ("DesktopAcrylicBackdrop" | "MicaBackdrop")) => {
            Value::SystemBackdrop(kind.to_owned())
        }
        _ => return Ok(None),
    }))
}

fn parse_gradient(node: Node) -> std::result::Result<Gradient, String> {
    let mut stops = Vec::new();
    let mut transform = None;
    for child in node.descendants().filter(Node::is_element) {
        match child.tag_name().name() {
            "GradientStop" => stops.push((
                child
                    .attribute("Offset")
                    .map(parse_f32)
                    .transpose()?
                    .unwrap_or(0.0),
                parse_color_src(
                    child
                        .attribute("Color")
                        .ok_or("GradientStop without Color")?,
                )?,
            )),
            "ScaleTransform" => {
                let number = |name: &str, default: f32| {
                    child
                        .attribute(name)
                        .map(parse_f32)
                        .transpose()
                        .map(|v| v.unwrap_or(default))
                };
                transform = Some([
                    number("ScaleX", 1.0)?,
                    number("ScaleY", 1.0)?,
                    number("CenterX", 0.0)?,
                    number("CenterY", 0.0)?,
                ]);
            }
            "LinearGradientBrush"
            | "LinearGradientBrush.GradientStops"
            | "LinearGradientBrush.RelativeTransform"
            | "GradientStopCollection" => {}
            other => return Err(format!("unsupported gradient element {other}")),
        }
    }
    Ok(Gradient {
        start: node
            .attribute("StartPoint")
            .map(parse_point)
            .transpose()?
            .unwrap_or((0.0, 0.0)),
        end: node
            .attribute("EndPoint")
            .map(parse_point)
            .transpose()?
            .unwrap_or((1.0, 1.0)),
        absolute: node.attribute("MappingMode") == Some("Absolute"),
        stops,
        transform,
        opacity: node
            .attribute("Opacity")
            .map(parse_f32)
            .transpose()?
            .unwrap_or(1.0),
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut out, byte| {
        let _ = write!(out, "{byte:02x}");
        out
    })
}

/// Converts a XAML key such as `TextFillColorPrimary` to `TEXT_FILL_COLOR_PRIMARY`.
pub(crate) fn constant_name(key: &str) -> String {
    let chars = key.chars().collect::<Vec<_>>();
    let mut out = String::new();
    for (index, &c) in chars.iter().enumerate() {
        if !c.is_ascii_alphanumeric() {
            if !out.ends_with('_') {
                out.push('_');
            }
            continue;
        }
        if index > 0 && c.is_ascii_uppercase() {
            let previous = chars[index - 1];
            let next_lower = chars.get(index + 1).is_some_and(char::is_ascii_lowercase);
            if (previous.is_ascii_lowercase()
                || previous.is_ascii_digit()
                || (previous.is_ascii_uppercase() && next_lower))
                && !out.ends_with('_')
            {
                out.push('_');
            }
        }
        out.push(c.to_ascii_uppercase());
    }
    let out = out.trim_matches('_').to_owned();
    if out.starts_with(|c: char| c.is_ascii_digit()) {
        format!("_{out}")
    } else {
        out
    }
}

fn emit(import: &Import) -> Result<Vec<(&'static str, String)>> {
    let mut keys = import.defined();
    keys.extend(SYSTEM_KEYS);
    let keys = keys.into_iter().collect::<Vec<_>>();
    if keys.len() > usize::from(u16::MAX) {
        return Err("too many resource keys for u16 ids".into());
    }
    let key_id = |key: &str| keys.binary_search(&key).expect("validated reference");
    let style_names = import
        .styles
        .keys()
        .map(|(name, _)| name.as_str())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();

    let header = "// @generated by `cargo xtask xaml-import`. Do not edit.\n";

    let mut tables = String::from(header);
    tables.push_str("//! Resource and style tables.\n\n");
    tables.push_str("use crate::raw::{ColorSrc, Dict, Entry, Layer, Raw, RawGradient, RawSetter, RawStyle};\n\n");
    writeln!(
        tables,
        "#[rustfmt::skip]
pub(crate) static KEY_NAMES: [&str; {}] = [",
        keys.len()
    )?;
    for key in &keys {
        writeln!(tables, "    {key:?},")?;
    }
    tables.push_str("];\n\n");
    writeln!(
        tables,
        "#[rustfmt::skip]
pub(crate) static ENTRIES: [&[Entry]; {}] = [",
        keys.len()
    )?;
    for key in &keys {
        let mut entries = import
            .resources
            .range(
                (key.to_string(), Layer::Generic, Dict::Shared)
                    ..=(key.to_string(), Layer::Compact, Dict::HighContrast),
            )
            .map(|((_, layer, dict), (value, _))| (*layer, *dict, value))
            .collect::<Vec<_>>();
        // Highest precedence first: later layers override earlier ones, and a
        // dictionary's own items are found before its theme dictionaries.
        entries.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        if entries.is_empty() {
            tables.push_str("    &[],\n");
            continue;
        }
        tables.push_str("    &[\n");
        for (layer, dict, value) in entries {
            writeln!(
                tables,
                "        Entry {{ layer: Layer::{layer:?}, dict: Dict::{dict:?}, value: {} }},",
                raw_value(value, &key_id)
            )?;
        }
        tables.push_str("    ],\n");
    }
    tables.push_str("];\n\n");
    writeln!(
        tables,
        "#[rustfmt::skip]
pub(crate) static STYLE_NAMES: [&str; {}] = [",
        style_names.len()
    )?;
    for name in &style_names {
        writeln!(tables, "    {name:?},")?;
    }
    tables.push_str("];\n\n");
    writeln!(
        tables,
        "#[rustfmt::skip]
pub(crate) static STYLE_DEFS: [&[RawStyle]; {}] = [",
        style_names.len()
    )?;
    for name in &style_names {
        tables.push_str("    &[\n");
        for layer in [
            Layer::Compact,
            Layer::ThemeResources,
            Layer::DefaultStyles,
            Layer::Generic,
        ] {
            let Some((style, _)) = import.styles.get(&(name.to_string(), layer)) else {
                continue;
            };
            write!(
                tables,
                "        RawStyle {{ layer: Layer::{layer:?}, target: {:?}, based_on: {:?}, setters: &[",
                style.target, style.based_on
            )?;
            for (property, setter) in &style.setters {
                let setter = match setter {
                    Setter::Resource(key) => format!("RawSetter::Resource({})", key_id(key)),
                    Setter::Literal(text) => format!("RawSetter::Literal({text:?})"),
                };
                write!(tables, "({property:?}, {setter}), ")?;
            }
            tables.push_str("] },\n");
        }
        tables.push_str("    ],\n");
    }
    tables.push_str("];\n");

    let mut keys_rs = String::from(header);
    keys_rs.push_str(
        "//! Resource keys, one constant per XAML `x:Key`.\n\nuse crate::ResourceKey;\n\n",
    );
    let mut seen = BTreeMap::new();
    for (id, key) in keys.iter().enumerate() {
        let name = constant_name(key);
        if let Some(previous) = seen.insert(name.clone(), *key) {
            return Err(format!("resource keys {previous} and {key} both map to {name}").into());
        }
        writeln!(
            keys_rs,
            "/// `{key}`\npub const {name}: ResourceKey = ResourceKey({id});"
        )?;
    }

    let mut styles_rs = String::from(header);
    styles_rs.push_str("//! Keyed styles, one constant per XAML `Style x:Key`.\n//!\n//! Implicit styles are looked up with [`StyleKey::implicit`].\n\nuse crate::StyleKey;\n\n");
    let mut seen = BTreeMap::new();
    for (id, name) in style_names.iter().enumerate() {
        if name.starts_with("implicit:") {
            continue;
        }
        let constant = constant_name(name);
        if let Some(previous) = seen.insert(constant.clone(), *name) {
            return Err(format!("styles {previous} and {name} both map to {constant}").into());
        }
        writeln!(
            styles_rs,
            "/// `{name}`\npub const {constant}: StyleKey = StyleKey({id});"
        )?;
    }

    let mut provenance = String::from(header);
    provenance.push_str("//! Upstream revision and input files of the generated theme.\n\n");
    writeln!(
        provenance,
        "/// The pinned upstream revision.\npub const REVISION: &str = {REVISION:?};\n"
    )?;
    provenance.push_str("/// Vendored input files (relative to `third_party/microsoft-ui-xaml`) and their SHA-256.\npub const INPUTS: &[(&str, &str)] = &[\n");
    for (path, hash) in &import.inputs {
        writeln!(provenance, "    ({path:?}, {hash:?}),")?;
    }
    provenance.push_str("];\n");

    let module = format!(
        "{header}//! Code generated from the vendored microsoft-ui-xaml XAML.\n\npub mod keys;\npub mod provenance;\npub mod styles;\nmod tables;\n\npub(crate) use tables::{{ENTRIES, KEY_NAMES, STYLE_DEFS, STYLE_NAMES}};\n"
    );

    Ok(vec![
        ("mod.rs", rustfmt(&module)?),
        ("keys.rs", rustfmt(&keys_rs)?),
        ("styles.rs", rustfmt(&styles_rs)?),
        ("provenance.rs", rustfmt(&provenance)?),
        ("tables.rs", rustfmt(&tables)?),
    ])
}

fn color_src(src: &ColorSrc, key_id: &impl Fn(&str) -> usize) -> String {
    match src {
        ColorSrc::Literal(argb) => format!("ColorSrc::Literal(0x{argb:08X})"),
        ColorSrc::Ref(key) => format!("ColorSrc::Ref({})", key_id(key)),
    }
}

fn raw_value(value: &Value, key_id: &impl Fn(&str) -> usize) -> String {
    match value {
        Value::Color(src) => format!("Raw::Color({})", color_src(src, key_id)),
        Value::Alias(key) => format!("Raw::Alias({})", key_id(key)),
        Value::Solid { color, opacity } => {
            format!(
                "Raw::Solid {{ color: {}, opacity: {opacity:?} }}",
                color_src(color, key_id)
            )
        }
        Value::Gradient(gradient) => {
            let stops = gradient
                .stops
                .iter()
                .map(|(offset, src)| format!("({offset:?}, {})", color_src(src, key_id)))
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "Raw::Gradient(&RawGradient {{ start: {:?}, end: {:?}, absolute: {}, stops: &[{stops}], transform: {:?}, opacity: {:?} }})",
                gradient.start,
                gradient.end,
                gradient.absolute,
                gradient.transform,
                gradient.opacity
            )
        }
        Value::Acrylic {
            tint,
            tint_opacity,
            luminosity,
            fallback,
        } => format!(
            "Raw::Acrylic {{ tint: {}, tint_opacity: {tint_opacity:?}, luminosity: {luminosity:?}, fallback: {} }}",
            color_src(tint, key_id),
            color_src(fallback, key_id)
        ),
        Value::Thickness(values) => format!("Raw::Thickness({values:?})"),
        Value::CornerRadius(values) => format!("Raw::CornerRadius({values:?})"),
        Value::Double(value) => format!("Raw::Double({value:?})"),
        Value::Int(value) => format!("Raw::Int({value})"),
        Value::Bool(value) => format!("Raw::Bool({value})"),
        Value::Str(value) => format!("Raw::Str({value:?})"),
        Value::FontWeight(value) => format!("Raw::FontWeight({value})"),
        Value::FontFamily(value) => format!("Raw::FontFamily({value:?})"),
        Value::SystemBackdrop(kind) => format!("Raw::SystemBackdrop({kind:?})"),
    }
}

pub(crate) fn rustfmt(source: &str) -> Result<String> {
    let mut child = Command::new("rustfmt")
        .args(["--edition", "2024", "--emit", "stdout", "--quiet"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or("rustfmt stdin")?
        .write_all(source.as_bytes())?;
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err(format!(
            "rustfmt failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(String::from_utf8(output.stdout)?.replace("\r\n", "\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_names_follow_rust_conventions() {
        assert_eq!(
            constant_name("TextFillColorPrimary"),
            "TEXT_FILL_COLOR_PRIMARY"
        );
        assert_eq!(
            constant_name("SystemAccentColorLight2"),
            "SYSTEM_ACCENT_COLOR_LIGHT2"
        );
        assert_eq!(
            constant_name("AppBarButtonRevealBackgroundPointerOver"),
            "APP_BAR_BUTTON_REVEAL_BACKGROUND_POINTER_OVER"
        );
        assert_eq!(constant_name("HCButtonFace"), "HC_BUTTON_FACE");
        assert_eq!(constant_name("Slider.Thumb"), "SLIDER_THUMB");
    }

    #[test]
    fn parses_markup_and_literals() {
        assert!(
            matches!(markup("{ThemeResource ButtonBackground}"), Some(Markup::Resource(key)) if key == "ButtonBackground")
        );
        assert!(
            matches!(markup("{StaticResource ResourceKey=Foo}"), Some(Markup::Resource(key)) if key == "Foo")
        );
        assert!(matches!(markup("{x:Null}"), Some(Markup::Null)));
        assert!(markup("Left").is_none());
        assert_eq!(parse_color_literal("#33000000"), Ok(0x3300_0000));
        assert_eq!(
            parse_numbers("12,0", "Thickness"),
            Ok([12.0, 0.0, 12.0, 0.0])
        );
        assert!(parse_numbers("1,2", "CornerRadius").is_err());
    }
}
