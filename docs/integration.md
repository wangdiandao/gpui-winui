# Downstream integration

English | [中文](integration.zh.md)

This document specifies how downstream Rust applications integrate with the `gpui-winui` facade, configure WinUI 3 themes and localization, load Fluent icons, select minimal Cargo feature slices, and test UI flows.

<a id="应用接入与初始化"></a>

## Application setup and initialization

Downstream applications depend on `gpui-winui` alongside the exact matching GPUI package pair (`gpui-pre = "=0.3.15"` and `gpui-pre-platform = "=0.3.15"`; plus `gpui-base = "=0.12.0"` when using Base primitives directly) so Cargo resolves a single `App`, `Window`, and `Entity` type identity. See [Design sources](design-sources.md#gpui-and-base).

```rust
use gpui::{AppContext, Context, IntoElement, QuitMode, Render, Window, WindowOptions};
use gpui_winui::{Button, ButtonStyle, WinUiRoot, WinUiTheme};

struct Demo;

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Button::new("save", "Save")
            .style(ButtonStyle::Accent)
            .on_click(|_, _| println!("Save requested"))
    }
}

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            gpui_winui::init(WinUiTheme::default(), cx);
            WinUiRoot::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Demo))
                .expect("open WinUI window");
        });
}
```

- `gpui_winui::init(theme, cx)` installs the application `WinUiTheme`, projects it into `gpui_base::Theme::global`, initializes `gpui-base`, reads OS reduced-motion and accessibility preferences, and registers component key bindings for enabled features.
- `WinUiRoot::open_window` wraps the root view in `gpui_base::Root` so `Flyout`, `MenuFlyout`, `ContentDialog`, `TeachingTip`, `ToolTip`, and focus traps share one window overlay host.
- Retain entity-backed state (`TextBoxState`, `MultiLineTextBoxState`, `SliderState`, `CalendarState`, `TimeFieldState`, `TreeState`) in view or model state across renders.

<a id="主题作用域与系统同步"></a>

## Theme scopes and OS synchronization

- **Application & window themes:** `set_winui_theme(theme, cx)` updates the application theme and projects into `gpui_base::Theme::global` without overwriting window-local overrides. `set_window_winui_theme(theme, window, cx)` overrides a single window.
- **Subtree scopes:** `ThemeScope::new(child).theme(theme).density(Density::Compact).direction(Direction::Rtl).strings(strings)` overrides any combination of theme, density, layout direction, and default strings for a subtree. Deferred overlays (`Flyout`, `MenuFlyout`, `ContentDialog`, `TeachingTip`, `ToolTip`) inherit the triggering `ThemeScope` without mutating global Base state. Standalone `gpui-base` controls can call `foundation::current_base_theme(window, cx)` to match the active local scope.
- **OS appearance, High Contrast, accent, and reduced motion:** `observe_system_theme(window, cx, ...)` subscribes to OS light/dark appearance changes, Windows High Contrast mode, reduced-motion settings, and (with `system-accent`) Windows system accent color changes, rebuilding and projecting the active theme only when resolved inputs change.
- **Built-in strings (`WinUiStrings`):** Default control labels and accessibility copy (clear button, password reveal, navigation pane toggle, back button, InfoBar dismiss, dialog close, caption buttons) read from `WinUiStrings` via `set_winui_strings(strings, cx)` or `ThemeScope::strings(...)`. Explicit per-component setters always take precedence.

<a id="fluent-图标集成"></a>

## Fluent iconography

- **Built-in control icons:** `Icon::new(IconName::...)` renders embedded MIT-licensed Fluent UI System Icons SVGs with zero font or asset setup. Icons inherit slot size and foreground color, support `.filled(true)` for the Filled variant, `.mirror_in_rtl(true)` for directional glyphs, and remain decorative unless `.label(id, name)` is set.
- **Full icon catalog (`gpui-winui-icons`):** Applications needing the broader Fluent UI System Icons catalog can depend on the companion `gpui-winui-icons` crate and pass resolved SVG bytes into `Icon::svg_data(...)`, caching reused glyphs in view state.
- **Windows system glyph font (`FontIcon`):** Applications targeting Windows 11 may use `FontIcon::new('\u{E713}')` to reference system-installed `Segoe Fluent Icons` glyphs by codepoint without bundling Microsoft fonts.

<a id="按需特性裁剪"></a>

## Minimal feature slices

The `gpui-winui` facade enables `full` (all core WinUI 3 groups: `display`, `actions`, `selection`, `inputs`, `surfaces`, `feedback`, `overlays`, `navigation`) by default. Applications can set `default-features = false` and enable only required core groups or optional families (`collections`, `menus-toolbars`, `settings`, `date-time`, `color-picker`, `rich-text`, `window-chrome`, `system-accent`, `serde`). Each optional family activates only the core groups it uses, and standalone features such as `window-chrome` or theme-only integration avoid compiling unused component families.

<a id="平台支持"></a>

## Platform support

| Target | Design status and behavior |
| --- | --- |
| Windows 11 x64 (MSVC, DirectX) | Primary target: native Mica/Mica Alt backdrop integration, Windows system accent & High Contrast sync, Microsoft Pinyin/CJK IME, UI Automation & Narrator, Win32 pointer-capture guard, and native Snap Layouts on `TitleBar`. |
| macOS ARM64 | Consistent WinUI 3 GPUI rendering with official solid material fallbacks, macOS light/dark & reduced-motion sync, VoiceOver bridge via GPUI, and macOS traffic-light insets in `TitleBar`. |
| Linux x64 (X11 / Wayland) | Consistent WinUI 3 GPUI rendering with solid material fallbacks, system appearance & reduced-motion sync, and compositor-aware CSD/SSD control routing in `TitleBar`. |

<a id="ui-测试"></a>

## Headless UI testing

Enabling the `test-support` feature under `[dev-dependencies]` exposes `gpui_winui::test` built strictly on public GPUI and `gpui-base` APIs (`TestWindowExt`, `TestQueryExt`, `TestEventExt`, `TestInput`, `TestAppContextExt::wait_for`, `ElementSnapshot`, and `TestSupportExt`) with zero overhead in production builds. Tests open windows with `WinUiRoot::open_window`, drive pointer/keyboard/IME interactions, assert both accessibility snapshots and application state, and verify Light, Dark, High Contrast, `Compact` density, RTL, and reduced motion. See [Testing conventions](development.md#testing-conventions).
