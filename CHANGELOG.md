# Changelog

All notable changes to **KeyPulse Studio** are documented in this file.

## [1.0.0] — 2026-11-29

### Added
- **Core Input Overlay Engine (`overlay-core`, `overlay-render`)**
  - Blender Minimal default procedural vector mouse + 5 additional templates (**Gaming Mouse**, **CAD Pro**, **Compact Modern**, **Blender Soft**, **Minimal Wire**) + **Classic PNG Sprites** + **Custom Mouse PNG Skin Importer**.
  - Horizontal (Left → Right) and Vertical (Bottom → Top) keystroke & mouse action pill stream (`LMB`, `RMB`, `MMB`, `X1`, `X2`, `Scroll ↑/↓`), combo coalescing, repeat badges (`×2`, `×3`), and full stay/fade duration sliders (`0.3s–15.0s`).
  - Optional **NohBoard-style Visual Keyboard Layouts** (**Gaming WASD**, **60% Compact**, **Full TKL**, **Full 100% + Numpad**) with **Left / Right / Top / Bottom** placement.
  - **Shortcuts-Only Privacy Mode** (suppresses passwords & plain typing), quick Pause toggle (`Ctrl+Alt+B`), smooth Dynamic-Island panel glide, and opt-in live **CPS / KPM** micro-counter badge.
- **Direct On-Screen Ergonomics**
  - Visible-by-default drag/move handle (`⋮⋮`), corner equal-scale grip (`◢`), right-edge sideways-only width stretch (`│`), and micro-controls (`⌨` Shortcuts, `⌕` Zoom, `⏸` Pause, `🔓` Lock, `—` Hide Controls)—all toggleable/hideable anytime and automatically hidden in OBS Capture.
- **Multi-Monitor Screen Zoom & Freehand Drawing Pen (Windows)**
  - **Live Interactive Zoom** (`Ctrl+Alt+Z` / `Ctrl+Alt+X`) via Windows Magnification API.
  - **Freeze-Frame Zoom + Drawing Pen** (`Ctrl+Alt+F` / `Ctrl+Alt+D`) with Freehand Pen (`1`), Highlight Boxes (`2` / `Shift+Drag`), Pointer Arrows (`3` / `Ctrl+Drag`), R/Y/B/G colors, Undo (`Z`), and Clear (`C`).
  - **Full-Screen Chalkboard / Annotate Mode (`1.0×`, no zoom)** (`Ctrl+Alt+A`).
- **Pointer Profiles & Spotlight**
  - 4 hotkey-switchable profiles (`Ctrl+Alt+1..4` / `Ctrl+Alt+P`) with Halo Rings, per-button Click Ripples, CAD Crosshair, Motion Trails, Presentation Spotlight, Custom PNG Pointer support, and standalone **Spotlight Flash** (`Ctrl+Alt+K`).
- **OBS Transparent Capture Window & Pro Settings Studio**
  - Dedicated premultiplied-alpha OBS Window Capture surface (`Ctrl+Alt+O`).
  - On-demand dark-mode Settings Studio (`--studio` subprocess: 0 MB RAM / 0% GPU when closed) with live theme preview, Click-to-Record live hotkey rebinding, Start at Login, Preset Export/Import, and **Per-App Auto-Profile Switching**.
- **Cross-Platform macOS & Linux Versions + CI/CD**
  - Native macOS backend (`CGEventTapCreate` FFI) + `scripts/package-macos.sh`.
  - Native Linux backend (`/dev/input/event*` `evdev` for X11 & Wayland) + `scripts/package-linux.sh`.
  - Shared transparent always-on-top renderer (`overlay-egui-overlay`) and automated cross-OS GitHub Actions release workflow (`.github/workflows/release.yml`).
