# Development

English | [中文](development.zh.md)

This document defines the workspace layout, coding conventions, bilingual documentation rules, multi-layer testing architecture, and upstream collaboration conventions for GPUI WinUI.

<a id="贡献流程与分支命名"></a>

## Contribution workflow and branch naming

- Follow the [contribution guide](../CONTRIBUTING.md) for design compliance, PR review, and upstream boundaries.
- Branch from the latest `main` using `<type>/<short-topic>` in lowercase English with hyphens (for example `docs/winui-theme-tokens`, `feat/navigation-view`, or `fix/flyout-focus-restore`), and link the tracking issue in the PR description.
- Use `feat/`, `fix/`, `docs/`, `test/`, `refactor/`, `ci/`, or `chore/` according to the change's purpose.
- During parallel work across multiple sessions or agents, isolate every task in its own branch and worktree outside the repository and `target/` directory, keeping the main checkout clean.

<a id="workspace-与组件组织"></a>

## Workspace and component organization

- Production library crates live under `crates/` (`theme`, `foundation`, `components`, `extras`, `icons`, and the `winui` facade), organized by WinUI 3 domain and Cargo feature group. See [Architecture and dependencies](architecture.md) and [Components](component.md).
- The interactive Gallery showcase lives under `apps/gallery/`, exercising only the public `gpui-winui` facade through standalone stories modeled after WinUI 3 Gallery.
- Single-source token data lives under `tokens/winui.json`, and GPUI-independent engineering checks and offline token generation live under `xtask/`.

<a id="编码规范"></a>

## Coding conventions

- Locate current specifications through the [documentation index](index.md), and follow the [design specification rules](../CONTRIBUTING.md#design-specification) whenever defining or modifying WinUI 3 presentation.
- **Documentation first:** Update relevant design and API documentation before or alongside implementation in the same PR.
- **Bilingual documentation parity:** Maintain paired English (`foo.md`) and Chinese (`foo.zh.md`) pages together. Link the counterpart immediately below the `#` title, use the current page's language for links to other paired pages, and place cross-language `<a id="..."></a>` anchors above headings so links remain consistent across languages.
- **Layer hygiene:** Keep `gpui-winui-theme` pure Rust with zero GPUI dependencies, centralize GPUI/`gpui-base` and platform adapters inside `gpui-winui-foundation`, and keep applications or `gpui-base` as owners of domain and input state.
- **Module structure:** Organize modules by responsibility (public API, state transitions, geometry/layout math, Fluent style & elevation resolution, presentation, and tests). Preserve narrow internal visibility (`pub(super)` / `pub(crate)`), keep sibling dependencies acyclic, place substantial test suites in dedicated `#[cfg(test)]` submodules, and leave generated token tables intact.
- **Idiomatic Rust & WinUI naming:** Match official WinUI 3 control names (`NavigationView`, `ContentDialog`, `InfoBar`, `ToggleSwitch`, `AutoSuggestBox`, `NumberBox`, `SettingsCard`) while using idiomatic Rust builder methods and enums. Document state ownership, defaults, keyboard traversal, callbacks, High Contrast behavior, and cross-platform differences on every public API.

<a id="测试规范"></a>

## Testing conventions

Choose the lowest effective verification layer for the behavior being tested:

| Layer | Mechanism & location | Scope |
| --- | --- | --- |
| Pure logic unit tests | Plain `#[test]` in `crates/theme` and pure helpers | Token tables, Light/Dark/High Contrast resolution, 7-step accent ramp math, WCAG contrast invariants, breakpoint/density geometry, and pure state transitions without a GPUI `App` or `Window`. |
| Facade UI integration tests | Single-binary `#[gpui::test]` in `crates/winui/tests/integration/` | Public `gpui-winui` facade contracts, `gpui_winui::test` harness semantics, controlled callbacks, `ThemeScope` & `WinUiStrings` isolation, and end-to-end flows using only public exports. |
| Gallery headless UI tests | `#[gpui::test]` in `apps/gallery/src/` | WinUI 3 component presentation, directional elevation border and focus-ring geometry, Fluent motion / reduced-motion settlement, and Gallery story workflows. |
| Offscreen pixel rendering tests | Opt-in `apps/gallery/tests/rendering.rs` (`harness = false`) | Real GPU rasterization checks (DirectX on Windows with WARP fallback, Metal on macOS, WGPU/lavapipe on Linux) for bundled Fluent UI System Icons SVGs, directional elevation borders, double-stroke focus visuals, Light/Dark/High Contrast surfaces, text legibility, and RTL mirroring. |
| Native desktop & GUI verification | `agent-desktop` and native `cargo gallery` runs | Real platform boundaries outside headless GPUI: Windows 11 Mica/Mica Alt backdrop and Snap Layouts, OS IME candidate windows (such as Microsoft Pinyin), system clipboard, UI Automation / Narrator, and live visual parity against WinUI 3 Gallery. |

Test authoring principles:

- **High-signal scenarios:** Group related variant/state assertions into cohesive scenario tests instead of fragmented trivial setter tests, and use plain `#[test]` whenever GPUI is unnecessary.
- **Aggregate integration binaries:** Organize facade integration tests as submodules of a single `tests/integration/main.rs` binary per crate to avoid redundant GPUI linking.
- **Honest native observation:** Place `.test_support()` before `.track_focus(&handle)` so `focused()` observes the real focus handle. Never add test-only state props; attempt real interactions and verify both accessibility snapshots and application state.
- **Mandatory coverage matrix:** Cover pointer and keyboard paths, roving focus and focus restoration, disabled and validation states, pointer-capture/`Escape` cancellation, `Standard` and `Compact` density, Light/Dark/High Contrast modes, RTL, and reduced motion.

<a id="上游贡献"></a>

## Upstream contributions

- Confirm defects in `gpui-base` or GPUI with a minimal reproduction on the pinned version, check upstream issues/PRs, and follow upstream contribution and licensing rules.
- Keep upstream patches focused on the single shared defect, and track any temporary adapter and its removal condition in a local tracking issue.
- Verify exact versions, commits, and package identities before updating pinned GPUI/`gpui-base` entries in [Design sources](design-sources.md#gpui-and-base).

<a id="开发环境与本地检查"></a>

## Development environment and local checks

- Target **Windows 11 x64 (MSVC + Windows SDK)** as the primary environment, with **macOS ARM64 (Xcode CLT)** and **Ubuntu 24.04 x64** for cross-platform validation.
- Reuse the main checkout's `target/debug` cache across worktrees via `CARGO_TARGET_DIR` to keep incremental builds fast, and remove temporary scripts, logs, screenshots, and isolated build directories when a task finishes.
- Before committing, check diff cleanliness (`git diff --check`), bilingual Markdown links and headings, and—once Rust crates and `xtask` are present—run `cargo xtask check`, `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`, `cargo doc --locked --workspace --no-deps --all-features` (`RUSTDOCFLAGS=-D warnings`), and the relevant test suites.
