# Contributing to GPUI WinUI

English | [中文](CONTRIBUTING.zh.md)

## Issues and pull requests

- Search existing issues and PRs before opening a new one, and link related issues when they cover the same problem. Bug reports should include a minimal reproduction, environment details, and expected vs. observed behavior. Design proposals should explain the WinUI 3 source rule, API contract, and verification plan.
- Branch from the latest `main` using `<type>/<short-topic>` in lowercase English with hyphens (for example `docs/winui-color-tokens` or `feat/navigation-view`). Keep each PR focused on a single topic and link its issue. See [Branch naming conventions](docs/development.md#contribution-workflow-and-branch-naming).

## Design specification

- Control anatomy, theme tokens, materials, typography, elevation, motion, and interactions must follow the [pinned WinUI 3 design sources](docs/design-sources.md#winui-3-specification). Cite the matching Microsoft Learn guideline or `microsoft-ui-xaml` theme resource key in design and UI PRs. When a GPUI or cross-platform desktop adaptation is needed, document the upstream WinUI 3 requirement alongside the proposed adaptation and rationale.
- Propose updates to pinned WinUI 3 specification baselines or upstream GPUI/`gpui-base` versions through a dedicated issue detailing the target baseline, affected tokens and controls, and verification scope. Maintainers review and approve baseline changes before implementation PRs land.

## PR review and merge

- Follow the [coding conventions](docs/development.md#coding-conventions) and [testing conventions](docs/development.md#testing-conventions). Contributors are responsible for reviewing and verifying all submitted work, including AI-assisted changes.
- Update design and reference documentation before or alongside code changes in the same PR, keeping English (`*.md`) and Chinese (`*.zh.md`) pages synchronized.
- List added, changed, or removed public APIs by crate with their signatures and state-ownership notes.
- Record reproducible verification commands, environment, and observed results in the PR description. For visual or interactive changes, name the Gallery scenario, variants, light/dark/high-contrast states, and keyboard/accessibility paths exercised.
- A maintainer reviews scope, WinUI 3 design compliance, API consistency, and verification before merging.

## Issues and contributions upstream

File issues and contribute fixes to the upstream project that owns behavior outside GPUI WinUI's scope. WinUI 3 tokens, materials, Fluent visual states, drawing, and control composition belong here. Reusable headless control behavior, focus traps, text editing, and accessibility primitives belong in GPUI Kit's `gpui-base`. Windowing, GPU rendering, native platform backdrops, and OS input/accessibility bridges belong in Zed's GPUI. See [Architecture and dependencies](docs/architecture.md).

1. Reduce the problem to a minimal reproduction on the pinned upstream version, check the upstream default branch, and search existing issues and PRs.
2. Follow that repository's contribution, testing, licensing, and review rules. Keep patches to the smallest scope needed to fix and verify the defect. [GPUI Kit contribution guide](https://github.com/longbridge/gpui-kit/blob/main/CONTRIBUTING.md) · [Zed contribution guide](https://github.com/zed-industries/zed/blob/main/CONTRIBUTING.md)
3. When an upstream defect affects GPUI WinUI, link the upstream issue or PR from a local tracking issue and document any temporary adapter and its removal condition. See [Upstream contributions](docs/development.md#upstream-contributions).
