# Integration

English | [中文](integration.zh.md)

This page goes from an empty Cargo project to a window with a WinUI button.

<a id="前提条件"></a>

## Prerequisites

Rust 1.100 or later, and the platform's build tools:

- **Windows:** the MSVC toolchain, which needs the Visual Studio Build Tools with the "Desktop development with C++" workload and a Windows SDK. Windows 11 is the reference platform.
- **macOS:** the Xcode command line tools (`xcode-select --install`). The `runtime_shaders` feature below compiles the Metal shaders when the application starts, so the full Xcode is not needed.
- **Linux:** a Vulkan driver, and the development packages of the libraries GPUI links to. On Ubuntu 24.04:

```sh
sudo apt-get install clang pkg-config libfontconfig-dev libwayland-dev libxkbcommon-x11-dev libx11-xcb-dev libssl-dev libzstd-dev libasound2-dev libvulkan1 mesa-vulkan-drivers
```

<a id="依赖"></a>

## Dependencies

Create a project with `cargo new my-app` and set its `Cargo.toml`:

```toml
[package]
name = "my-app"
version = "0.1.0"
edition = "2024"

[dependencies]
gpui = { package = "gpui-pre", version = "=0.3.16" }
gpui_platform = { package = "gpui-pre-platform", version = "=0.3.16", features = ["font-kit", "x11", "wayland", "runtime_shaders"] }
gpui-winui = "0.1.0"

[profile.dev]
opt-level = 1
```

- `gpui-pre` and `gpui-pre-platform` are the crates.io packages of GPUI. The `package` key imports them under the names `gpui` and `gpui_platform`. Keep the exact versions listed in [Design sources](design-sources.md#gpui-and-base): with any other version Cargo reports a conflict or builds a second GPUI whose types do not match.
- The features of `gpui-pre-platform` are safe on every platform. `font-kit` renders text on macOS, `runtime_shaders` applies to macOS, and `x11` and `wayland` select the Linux window systems.
- `opt-level = 1` keeps debug builds responsive: unoptimized GPUI takes about twice as long to draw a frame.

The default `full` feature enables every control group. An application that needs fewer controls disables the default features and enables the [feature groups](component.md#feature-groups) it uses:

```toml
gpui-winui = { version = "0.1.0", default-features = false, features = ["basic-input", "text"] }
```

<a id="应用初始化"></a>

## Application setup

Replace `src/main.rs` and start the application with `cargo run`:

```rust
use gpui::{
    App, AppContext, Bounds, Context, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, px, size,
};
use gpui_winui::{Button, ButtonStyle, SystemBackdrop, WinUiRoot};

struct Counter {
    count: usize,
}

impl Render for Counter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(12.0))
            .child(format!("Clicked {} times", self.count))
            .child(
                Button::new("click-me")
                    .style(ButtonStyle::Accent)
                    .content("Click me")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        gpui_winui::init(cx);
        let bounds = Bounds::centered(None, size(px(480.0), px(320.0)), cx);
        WinUiRoot::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            SystemBackdrop::Mica,
            cx,
            |_, cx| cx.new(|_| Counter { count: 0 }),
        )
        .detach();
        cx.activate(true);
    });
}
```

- `gpui_winui::init` initializes `gpui-base` and installs the theme. Call it once, before opening a window. The theme follows the system light or dark setting and, on Windows, the accent colors and contrast themes; `set_requested_theme`, `set_density`, and `set_accent_colors` override the variant, density, and accent colors.
- `WinUiRoot::open_window` wraps the view in `gpui-base`'s root, which hosts popups and dialogs. Open every window with it. The window uses the requested system backdrop when the platform supports it (Mica needs Windows 11 22H2 or later) and the `SolidBackgroundFillColorBaseBrush` brush otherwise.
- The root sets the default text style: Segoe UI Variable at the Body size in `TextFillColorPrimaryBrush`.
- Controls are controlled: they report a change through a callback, and the view stores the new value, calls `cx.notify()`, and passes the value back when it renders.
- Closing the last window quits the application on Windows and Linux. On macOS it keeps running, as other macOS applications do; call `cx.set_quit_mode(QuitMode::LastWindowClosed)` to quit there too.

A Windows release build opens a console window unless `src/main.rs` starts with `#![windows_subsystem = "windows"]`.

The [Gallery](../apps/gallery/) shows every control with the Rust source of its samples. Run it from a checkout of this repository with `cargo gallery`.

<a id="字体与图标"></a>

## Fonts and icons

GPUI WinUI refers to the Windows system fonts by name and does not include them, because their license does not allow it.

- **Text** uses Segoe UI Variable, then Segoe UI. Where neither is installed, as on macOS and Linux, GPUI uses a system font.
- **Icons** are glyphs of Segoe Fluent Icons, which Windows 11 includes, or Segoe MDL2 Assets, which Windows 10 includes. macOS and Linux have neither, so glyph icons are blank or show a placeholder there. Animated icons, `PathIcon`, and image icons are drawn without a font and show on every platform.

<a id="主题"></a>

## Theme

`gpui_winui::active_theme(cx)` returns the `Theme` in use, and `gpui_winui::theme` re-exports `gpui-winui-theme`, which has the resource keys and value types; see [Theme](theme/theme.md).
