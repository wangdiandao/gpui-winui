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

Window setup (`gpui_winui::init` and the window root) arrives with the core rendering milestone. This page will document it together with that change.
