# Changelog

See [versioning and releases](docs/release.md) for the release process.

## Unreleased

## 0.1.0 - 2026-12-24

First public release: WinUI 3 controls for GPUI applications, ported from microsoft-ui-xaml.

### Highlights

- **Controls.** More than 80 controls across basic input, text, date and time, collections, navigation, menus and toolbars, dialogs and flyouts, layout, media, scrolling, status, styles, and windowing. Each group is a Cargo feature.
- **Theme.** WinUI's resource dictionaries for the light, dark, and contrast themes, with the default and compact densities. Colors, brushes, corner radii, the type ramp, and motion are read by their WinUI resource names.
- **System integration.** The theme follows the light or dark setting, the accent color, and Windows contrast themes. `set_accent_colors` replaces the accent colors. Windows can use Mica and Acrylic.
- **Icons.** The Fluent symbol set as typed constants, plus WinUI's animated icons.
- **Accessibility.** Controls expose roles, names, values, and states to assistive technology, and work from the keyboard.
- **Gallery.** A port of WinUI 3 Gallery that shows every control with its source code.

### Known limitations

- Developed and checked by hand on Windows. macOS and Linux are built and tested in CI only.
- `FlipView` builds all of its items, and `TableView` columns cannot be sorted from the keyboard.
- Hyperlinks inside `TextBlock` and `RichTextBlock`, and the actions of a `SwipeControl`, cannot be reached from the keyboard.
- The Gallery reads its images from the source checkout, so run it with `cargo run -p gpui-winui-gallery`.

**Full Changelog** [`v0.1.0`](https://github.com/wangdiandao/gpui-winui/commits/v0.1.0)
