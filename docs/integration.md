# Integration

English | [中文](integration.zh.md)

<a id="依赖"></a>

## Dependencies

Applications depend on `gpui-winui` and on the exact GPUI packages listed in [Design sources](design-sources.md#gpui-and-base), so that Cargo resolves a single GPUI.

The default `full` feature enables every control group. Applications that need fewer controls disable default features and enable the [feature groups](component.md#feature-groups) they use.

<a id="主题"></a>

## Theme

`gpui_winui::theme` re-exports `gpui-winui-theme`. A `Theme` resolves resources for one variant; see [Theme](theme/theme.md).

<a id="应用初始化"></a>

## Application setup

Call `gpui_winui::init` once, then open windows with `WinUiRoot::open_window`:

```rust
use gpui::{AppContext, WindowOptions};
use gpui_winui::{SystemBackdrop, WinUiRoot};

# struct MyView;
# impl gpui::Render for MyView {
#     fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement { gpui::div() }
# }
fn open(cx: &mut gpui::App) {
    gpui_winui::init(cx);
    WinUiRoot::open_window(WindowOptions::default(), SystemBackdrop::Mica, cx, |_, cx| cx.new(|_| MyView))
        .detach();
}
```

- `init` initializes `gpui-base` and installs the theme. The theme follows the system light or dark setting, the accent colors, and Windows contrast themes; `set_requested_theme` and `set_density` override the variant and density.
- `open_window` wraps the view in `gpui-base`'s root, which hosts popups and dialogs. The window uses the requested system backdrop when the platform supports it (Mica needs Windows 11 22H2 or later) and the `SolidBackgroundFillColorBase` brush otherwise.
- The root sets the default text style: Segoe UI Variable at the Body size in `TextFillColorPrimaryBrush`.
