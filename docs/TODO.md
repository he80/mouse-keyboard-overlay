# Active Task Board (`TODO.md`)

## Phase 0 — Foundation & Living Docs
- [x] Inspect workspace & verify Rust 1.99 (`x86_64-pc-windows-msvc`) toolchain
- [x] Organize existing 9 mouse sprites into `assets/skins/classic-mouse/` with `skin.json`
- [x] Create living docs (`REQUIREMENTS.md`, `ARCHITECTURE.md`, `DESIGN_SYSTEM.md`, `PERF_BUDGET.md`, `TODO.md`)
- [x] Scaffold modular Cargo workspace (`overlay-core`, `overlay-render`, `overlay-platform-win`, `overlay-studio`, `overlay-app`)

## Phase 1 — MVP Core Overlay (Vertical Slice)
- [x] `overlay-core`: Input events, mouse state + scroll impulse decay, keystroke/shortcut combo coalescer, repeat counter, spring animations, JSON config + themes
- [x] `overlay-render`: Renderer-agnostic `DrawCommand` IR, **Blender Minimal procedural vector mouse** (LMB/RMB/MMB halo + self-contained scroll wheel), Classic sprite-pack fallback, unified active border/background card, and **Horizontal / Vertical Keystroke & Mouse Action Pill Stream (`LMB`, `RMB`, `MMB`, `X1`, `X2`, `Scroll ↑/↓`)**
- [x] `overlay-platform-win`: Dedicated zero-alloc Raw Input thread (`WM_INPUT`), compact micro-window Direct2D/DComp renderer, true OS click-through (`WS_EX_LAYERED | WS_EX_TRANSPARENT`), Move & Scroll-to-Resize Mode (`Ctrl+Alt+E`), custom blue tray icon, `Ctrl+Alt+Q` quit hotkey

## Phase 2 — OBS Capture & Hotkey-Switchable Pointer Profiles
- [x] Dedicated selectable OBS Window Capture surface (`KeyPulse Studio - OBS Capture`) with verified premultiplied alpha (`Ctrl+Alt+O`)
- [x] Pointer Profile engine: halo ring, presentation spotlight mask, per-button click ripples (LMB/RMB/MMB), custom/high-contrast pointers (Ring / CAD Crosshair / Dot), smooth motion trails
- [x] Global hotkeys (`Ctrl+Alt+1..4` direct profiles & `Ctrl+Alt+P` cycle + transient toast excluded from OBS)

## Phase 3 — Native Settings Studio (`egui`), Full Customization & Mini-Keyboard
- [x] On-demand native `egui` Settings Studio (`--studio` subprocess: 0 MB RAM / 0% GPU when closed, live instant updates via `WM_APP_RELOAD_CONFIG`)
- [x] Full sliders for stay time (`0.3s–15.0s`), fade time, scale, corner radius, border thickness, padding, fonts, custom RGBA colors, and custom skin pack picker
- [x] Additional mouse visual styles (`Blender Minimal`, `Blender Soft`, `Minimal Wire`, `Classic Sprites`, custom skins)
- [x] Toggleable **Visual Mini-Keyboard** widget with live key glow
- [x] Named Layout & Style Presets (`presets/*.json`) save/load/delete

## Phase 4 — Screen Zoom & Region Magnification
- [x] Unified zoom camera controller (`ZoomController`) with dead-zone cursor damping and smooth easing
- [x] Quick Smooth Cursor-Centered Zoom (`Alt+Z`) + depth adjustment (`Alt+=` / `Alt+-`)
- [x] Drag-to-Select Region Zoom (`Alt+Shift+Z`) with crosshair & live pixel dimensions overlay
- [x] Live Interactive (`MagSetFullscreenTransform`) vs. Static Freeze-Frame (Desktop Snapshot + D2D smooth crop) toggle (`Alt+Shift+F`)

## Phase 5 — v1.0 Polish, Hardening & macOS Port Prep
- [x] Multi-monitor virtual desktop coverage (`SM_XVIRTUALSCREEN..SM_CYVIRTUALSCREEN`), off-screen startup clamping & international keyboard layout support (`ToUnicodeEx` + foreground HKL)
- [x] Bulletproof atomic config persistence (temp-file + retry + `%APPDATA%` fallback) + explicit **Save & Apply** & **Reset to Defaults** Studio buttons
- [x] Expanded mouse template gallery (**Blender Minimal**, **Gaming Mouse**, **CAD Pro (Ergo)**, **Compact Modern**, **Blender Soft**, **Minimal Wire**, **Classic Sprites**, custom PNG skins) + Equal X/Y Corner Scale & Sideways-Only Width Stretch
- [x] Portable `.zip` release packaging (`scripts/package-windows.ps1` → `dist/KeyPulseStudio-win64.zip`) & macOS crate scaffold (`crates/overlay-platform-mac`)

## Phase 6 — NohBoard-Style Keyboard Presets & Pro Settings Studio Redesign
- [x] Optional NohBoard-style keyboard layouts selectable in Settings (`Gaming WASD`, `60% Compact`, `Full TKL QWERTY`, `Full 100% QWERTY + Numpad`) with **L / R / T / B** placement control
- [x] Professional Settings Studio UI redesign (left navigation sidebar, elevated section cards, theme color swatch cards, visual mouse & keyboard template cards, live style preview)
- [x] Shortcuts-Only privacy mode + quick Pause button (`Ctrl+Alt+B`), smooth Dynamic-Island panel glide, Click-to-Record hotkeys (Shortcuts overview on top, Live Rebinding underneath), Start with Windows, Custom Mouse PNG Skin Importer, Custom PNG Pointer image, Preset Export/Import
- [x] Multi-monitor screen zoom (`MonitorFromPoint`) + Freeze-Frame Drawing Pen (Freehand Pen, Highlight Boxes, Pointer Arrows, R/Y/B/G colors, Undo & Clear)
- [x] Verify all unit tests, zero-warning release build, and updated `KeyPulseStudio-win64.zip`

## Phase 7 — Creator Power Tools & Cross-Platform macOS / Linux Versions
- [x] Full-Screen Freehand Chalkboard / Annotate Mode (`1.0×`, no zoom, `Ctrl+Alt+A`) reusing the Direct2D Freehand Pen, Highlight Box, Pointer Arrow, R/Y/B/G colors, Undo & Clear
- [x] Presentation Spotlight Flash standalone hotkey (`Ctrl+Alt+K`) usable even when the active Pointer Profile is Off
- [x] Optional live **CPS / KPM** Speed Counter micro-badge (`show_metrics`, off by default)
- [x] **Per-App Auto-Profile Switching** (`AppProfileRule`: foreground app watcher auto-loads saved presets for Blender, VS Code, games, etc.)
- [x] Dedicated shortcuts for BOTH Zoom Engine Modes (Live Quick `Ctrl+Alt+Z`, Freeze Quick `Ctrl+Alt+F`, Live Region `Ctrl+Alt+X`, Freeze Region `Ctrl+Alt+D`)
- [x] **macOS & Linux Versions:**
  - `overlay-egui-overlay`: Shared borderless transparent always-on-top `egui`/`eframe` `DrawList` renderer with live config hot-reload, drag/scale/stretch, right-click menu & global shortcuts
  - `overlay-platform-mac`: Native CoreGraphics `CGEventTapCreate` global input capture (`ApplicationServices.framework` FFI) + macOS frontmost-app detector + LaunchAgent login startup + `scripts/package-macos.sh` (`.app` bundle + `.tar.gz`)
  - `overlay-platform-linux`: Native Linux `/dev/input/event*` (`evdev`) passive reader (works on BOTH X11 & Wayland) + active window probe (`xdotool`/`hyprctl`) + XDG autostart + `scripts/package-linux.sh` (`.tar.gz` + `.desktop`)
  - Cross-OS GitHub Actions release pipeline (`.github/workflows/release.yml` for Windows x64, macOS arm64/x64, Linux x64)
