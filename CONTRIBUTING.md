# Contributing to KeyPulse Studio

Thank you for your interest in contributing to **KeyPulse Studio**!

## Development Prerequisites

- **Rust 1.80+** (`rustup` stable toolchain)
- **Windows:** Standard MSVC toolchain (`x86_64-pc-windows-msvc`)
- **macOS:** Xcode Command Line Tools (`xcode-select --install`)
- **Linux:** `libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev libgtk-3-dev`

## Workspace Overview

- `crates/overlay-core` — Platform-independent state machine, config, themes, hotkeys, and presets.
- `crates/overlay-render` — Renderer-agnostic `DrawCommand` scene builder, mouse templates, pills, keyboards, and pointer scenes.
- `crates/overlay-platform-win` — Windows Raw Input, Direct2D/DComp renderer, OBS window, multi-monitor Zoom & Drawing Pen.
- `crates/overlay-egui-overlay` — Shared cross-platform transparent overlay renderer for macOS & Linux.
- `crates/overlay-platform-mac` — macOS `CGEventTap` global input adapter.
- `crates/overlay-platform-linux` — Linux `/dev/input/event*` (`evdev`) global input adapter (X11 & Wayland).
- `crates/overlay-studio` — On-demand native `egui` Settings Studio UI.
- `crates/overlay-app` — Single portable binary entrypoint.

## Running Tests & Builds

```bash
# Run all unit tests across all crates
cargo test --workspace

# Verify release build with zero warnings
cargo build --release --package overlay-app
```

## Guidelines

1. **Zero Bloat & Performance First:** Respect `docs/PERF_BUDGET.md` — keep idle CPU/GPU near 0% and avoid polling loops when idle.
2. **Keep `overlay-core` & `overlay-render` OS-Agnostic:** Do not import platform-specific crates into core or scene-building crates.
3. **Zero Warnings:** Ensure `cargo test --workspace` and `cargo build --release` compile with zero warnings before opening a pull request.
4. **Add Unit Tests:** Cover new input mappings, config fields, or layout calculations with unit tests so regressions are caught cross-platform.
