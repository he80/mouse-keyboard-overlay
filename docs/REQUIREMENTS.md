# Product Requirements (`REQUIREMENTS.md`)

> Living specification for **KeyPulse Studio** (working title) — a lightweight, studio-grade Mouse & Keyboard Input Overlay for tutorial creators, streamers, CAD/3D educators, and screen recorders.

## 1. Locked Product Decisions (Kickoff v1)

| Area | Decision |
| :--- | :--- |
| **Target Platform** | **Windows 10/11 (x64)** portable `.exe` (Win32 + Direct2D/DirectComposition + Magnification API), **macOS (Apple Silicon & Intel)** `.app` bundle (`CGEventTapCreate` + transparent `egui` overlay), and **Linux (X11 & Wayland)** portable bundle (`/dev/input/event*` `evdev` + transparent `egui` overlay). |
| **Tech Stack** | 100% Native Rust — Win32 Raw Input, `RegisterHotKey`, Direct2D 1.1 + DirectWrite + DirectComposition (DXGI premultiplied alpha), Windows Magnification API + WGC, lazy on-demand `egui` Settings Studio. |
| **Keyboard Visualization** | Both **Keystroke/Shortcut Pill Stream** and **Visual Mini-Keyboard** supported as toggleable widgets. **Phase 1 ships Keystroke/Shortcut Pill Stream first.** |
| **Default Mouse Visual** | **Minimal Blender-style vector mouse** (clean capsule outline, LMB/RMB dome split, centered scroll pill, minimal scroll impulses, unobtrusive X1/X2 side pills) as default, plus full custom image/sprite-pack support (starting with the bundled `classic-mouse` PNG pack) and additional styles in later phases. |
| **Screen Zoom Modes** | Unified zoom engine supporting **Smooth Cursor-Centered Toggle Zoom** AND **Drag-to-Select Region Zoom**, with a user toggle between **Live Interactive Zoom** and **Static Freeze-Frame Zoom**. |
| **Distribution** | Portable standalone `.exe` (single-folder / self-contained portable config). |

---

## 2. Core Functional Requirements

### FR-1: Real-Time Input Visualization
- Capture mouse buttons (LMB, RMB, MMB, Side X1/X2), scroll wheel (vertical & horizontal), cursor position, and keyboard presses/combos globally—including when elevated (Admin) applications are focused.
- Coalesce modifier + key combinations (e.g., `Ctrl + Shift + S`, `Shift + LMB`, `Alt + Scroll Up`) cleanly.
- Deduplicate consecutive identical presses with a repeat multiplier badge (`×2`, `×3`, …).
- Display configurable dwell time and smooth entrance/exit animations.
- Support both **Keystroke/Mouse Action Pill Stream** (Horizontal or Vertical) and **Optional NohBoard-Style Visual Keyboard Layouts**:
  - **Gaming WASD** (focused FPS/MOBA/Blender left-hand cluster)
  - **60% Compact QWERTY**
  - **Full QWERTY (TKL)** (with Function row `F1–F12` + Navigation/Arrow cluster)
  - **Full 100% QWERTY + Numpad** (ideal for Blender camera shortcuts & productivity)

### FR-2: OBS & Screen Recording Integration
- **Direct Always-on-Top Overlay Mode:** Borderless, click-through (`WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW`), never steals focus from active apps or games.
- **Dedicated OBS Capture Window Mode:** Independently selectable top-level window (visible to OBS Studio Window Capture) with true premultiplied alpha (`DXGI_ALPHA_MODE_PREMULTIPLIED` via DirectComposition) for OBS WGC "Allow Transparency" with zero chroma-key artifacts.

### FR-3: Customizable Mouse Pointers & Hotkey Switching
- Multi-layer pointer customization: Halo/Spotlight ring, per-button Click Ripples, High-Contrast/Enlarged or Custom SVG/PNG Pointer, and optional Motion Trails.
- Unlimited user-saved Pointer Profiles.
- Instant live switching via **Direct Hotkeys** per profile (e.g., `Ctrl+Alt+1..4`) and/or a **Cycle Hotkey** (`Ctrl+Alt+P`) with an optional subtle HUD toast (excluded from OBS Capture Window by default).

### FR-4: Screen Zoom & Region Magnification
- **Quick Toggle Smooth Zoom** (`Alt+Z`): 1-keystroke smooth zoom centered on cursor with dead-zone damped panning and scroll-wheel zoom adjustment.
- **Drag-to-Select Region Zoom** (`Alt+Shift+Z`): Draw a selection rectangle with the mouse to smoothly ease into that exact screen region.
- **Live vs. Freeze-Frame Toggle:** Users can choose Live Interactive Zoom (`MagSetFullscreenTransform`—clicks and typing continue working accurately inside the zoomed region) or Static Freeze-Frame Zoom (single DXGI snapshot for talking over a frozen frame).
- Full visibility in OBS Display Capture without infinite capture feedback loops.

### FR-5: Total Visual & Spatial Customization
- Customize sizes, colors, opacity, corner radius, borders, fonts, animations, and custom mouse graphics (Procedural Vector, Layered PNG/SVG packs, and State-Combination PNG sprite packs).
- **Direct On-Screen Drag-and-Drop Edit Mode** (`Ctrl+Alt+E`): Click-through temporarily disabled so users can drag, resize, align with magnetic snap guides, and save/load resolution-independent **Layout Presets**.
- On-demand native **Settings Studio (`egui`)** that uses 0 RAM/GPU when closed.

### FR-6: Performance & Ergonomics
- Enforce strict performance budgets documented in `PERF_BUDGET.md`.
- Event-driven rendering: 0% GPU / < 0.2% CPU when idle.
- Multi-monitor & Per-Monitor DPI v2 aware.
- System tray control for quick toggles, presets, Edit Mode, OBS Window, and Settings Studio.
