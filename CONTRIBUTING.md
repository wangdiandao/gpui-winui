# Contributing to GPUI WinUI

English | [中文](CONTRIBUTING.zh.md)

<a id="issue-与-pr"></a>

## Issues and pull requests

- Search existing issues and pull requests first. A bug report includes a minimal reproduction, the environment, and expected versus observed behavior, compared with WinUI 3 Gallery where possible.
- Follow the [workflow](docs/development.md#workflow): one issue, one branch, one pull request.
- A pull request describes what changed, links its issue, lists the commands that were run, and for visual changes reports the [Gallery parity](docs/development.md#gallery-parity) result for each page touched.

<a id="设计规则"></a>

## Design rules

- Changes follow the [design sources](docs/design-sources.md) and the [porting contract](docs/component.md#porting-contract). Cite the upstream XAML file, style key, or source file that a change reproduces.
- Design values are never added by hand. A value missing from the generated theme is either imported from the vendored XAML or read from the system as WinUI does.

<a id="上游协作"></a>

## Upstream collaboration

Rendering, windowing, and platform integration belong to [GPUI](https://github.com/zed-industries/zed) (via `gpui-pre`); headless control behavior belongs to [GPUI Kit](https://github.com/longbridge/gpui-kit) (`gpui-base`). When a defect is upstream, reduce it to a minimal reproduction on the pinned version, follow that project's contribution rules, keep the change minimal, and track any local workaround in an issue here with its removal condition.
