# KeyPulse Studio — User Manual

Welcome to **KeyPulse Studio**! This manual covers every feature, shortcut, customization option, and workflow across **Windows**, **macOS**, and **Linux**.

<p align="center">
  <img src="images/controls-anatomy.jpg" alt="On-Screen Overlay Controls Anatomy" width="90%" />
</p>

---

## Table of Contents

1. [Installation & First Launch](#1-installation--first-launch)
2. [Direct On-Screen Controls (Move, Resize, Hide)](#2-direct-on-screen-controls-move-resize-hide)
3. [Mouse Templates & Custom PNG Skin Importer](#3-mouse-templates--custom-png-skin-importer)
4. [Optional Visual Keyboards (NohBoard Style)](#4-optional-visual-keyboards-nohboard-style)
5. [Keystroke Pills, Timing, Privacy & CPS/KPM](#5-keystroke-pills-timing-privacy--cpskpm)
6. [Pointer Profiles, Custom PNG Pointers & Spotlight Flash](#6-pointer-profiles-custom-png-pointers--spotlight-flash)
7. [Multi-Monitor Screen Zoom & Freehand Drawing Pen](#7-multi-monitor-screen-zoom--freehand-drawing-pen)
8. [OBS Studio Transparent Capture Setup](#8-obs-studio-transparent-capture-setup)
9. [Presets, Export/Import & Per-App Auto-Profile Switching](#9-presets-exportimport--per-app-auto-profile-switching)
10. [Complete Keyboard Shortcuts & Live Rebinding](#10-complete-keyboard-shortcuts--live-rebinding)
11. [Troubleshooting & FAQ](#11-troubleshooting--faq)

---

## 1. Installation & First Launch

### Windows (10 / 11 64-bit)
- Extract `KeyPulseStudio-win64.zip` to any folder and double-click **`keypulse-overlay.exe`**.
- Settings are stored portably in `config.json` right next to the `.exe` (with an automatic fallback to `%APPDATA%\KeyPulseStudio\config.json` if launched from a read-only folder like `Program Files`).
- Look for the blue mouse icon in your Windows System Tray to access quick toggles anytime.

### macOS (Apple Silicon & Intel)
- Extract `KeyPulseStudio-macos-*.tar.gz` and copy **`KeyPulse Studio.app`** into `/Applications`.
- On first run, macOS requires passive input monitoring permission:
  - Open **System Settings → Privacy & Security → Input Monitoring** and enable **KeyPulse Studio**.
  - Also enable it under **Accessibility** if you use per-app auto-profile switching.
- Restart KeyPulse Studio once after granting permissions.

### Linux (X11 & Wayland)
- Extract `KeyPulseStudio-linux-x86_64.tar.gz`.
- KeyPulse Studio reads global input passively from `/dev/input/event*` so it works identically on **Wayland** and **X11** without grabbing focus. Grant your user read access once:
  ```bash
  sudo usermod -aG input $USER
  ```
  Log out and back in, then launch `./keypulse-overlay`.

---

## 2. Direct On-Screen Controls (Move, Resize, Hide)

By default, KeyPulse Studio starts **unlocked with controls visible** so you can position and size it effortlessly:

| Control | How to Use |
| :--- | :--- |
| **Move Overlay** | Grab the top-left `⋮⋮` drag handle—or anywhere on the card—and drag it to any monitor or corner. |
| **Equal Scale (X & Y)** | Drag the **bottom-right corner (`◢`)** diagonally to scale both mouse & pills proportionally, or hold **`Ctrl` + Scroll Wheel** over the card. |
| **Stretch Sideways Only** | Drag the **right vertical edge (`│`)** left or right to make the card wider for long horizontal keystroke streams without changing height. |
| **`⌨` Shortcuts** | Opens Settings Studio directly to the **Shortcuts** tab. |
| **`⌕` Zoom** | Starts Drag-to-Select Region Zoom. |
| **`⏸` Pause** | Instantly pauses input capture (great before typing passwords). |
| **`🔓` Lock Click-Through** | Makes the overlay 100% click-through so mouse clicks pass right through to apps/games underneath (`Ctrl+Alt+L` to unlock). |
| **`—` Hide Controls Bar** | Hides all buttons, drag dots, and resize grips for a spotless look while keeping mouse & keystrokes visible. |

### How to Bring Controls Back After Hiding
- **Right-click** the overlay card (or the System Tray icon) → check **`Show On-Screen Controls (Move / Resize / Shortcuts)`**, **or**
- Open Settings Studio (`Ctrl+Alt+S`) → **Layout & Timing** → check **`Show On-Screen Controls`**.
- To hide or show the **entire overlay**, press **`Ctrl + Alt + H`**.

---

## 3. Mouse Templates & Custom PNG Skin Importer

<p align="center">
  <img src="images/settings-studio-preview.jpg" alt="KeyPulse Studio Settings UI" width="90%" />
</p>

Open **Settings Studio → Mouse & Keyboard** (`Ctrl+Alt+S`) to pick from **7 built-in styles**:
1. **Blender Minimal** *(default)* — Clean vector capsule modeled after Blender Screencast Keys.
2. **Gaming Mouse** — Sculpted split triggers, flank accent strips, and prominent thumb buttons.
3. **CAD Pro (Ergo)** — MX Master-inspired ergonomic thumb wing and precision scroll wheel.
4. **Compact Modern** — Minimalist low-profile squircle touch mouse.
5. **Blender Soft** — Extra-rounded organic pill contour.
6. **Minimal Wire** — Transparent hairline wireframe ideal for dense 3D/CAD viewports.
7. **Classic Sprites** — Bundled custom PNG sprite pack (`assets/skins/classic-mouse/`).

### Importing Your Own Custom PNG Mouse Skin
No JSON editing needed! In **Mouse & Keyboard → Create / Import Custom Mouse PNG Skin**:
1. Enter a **Skin Name** (e.g. `My White Mouse`).
2. Click **Browse PNG...** for Idle, LMB, RMB, MMB, Scroll Up, and/or Scroll Down.
3. Click **✨ Create & Activate Custom Mouse Skin**. KeyPulse copies your PNGs into `assets/skins/<your-name>/`, generates `skin.json`, and activates it immediately!

---

## 4. Optional Visual Keyboards (NohBoard Style)

In **Settings Studio → Mouse & Keyboard → Visual Keyboard Layout**, enable the on-screen keyboard and choose from 4 layouts:
- **Gaming WASD** — Compact left-hand FPS/MOBA/Blender cluster (`Esc`, `1–5`, `Tab`, `Q–R`, `WASD`, `Shift`, `Ctrl`, `Alt`, `Space`).
- **60% Compact** — Clean full alphanumeric QWERTY block.
- **Full TKL** — Full QWERTY with Function row (`F1–F12`) and Navigation/Arrow cluster.
- **Full 100% + Numpad** — Complete desktop keyboard including Numpad (ideal for Blender camera views).

Choose **Keyboard Position**: **`Left`**, **`Right`**, **`Top`**, or **`Bottom`** relative to your mouse & keystrokes, and adjust **Keyboard Size Scale** independently.

---

## 5. Keystroke Pills, Timing, Privacy & CPS/KPM

In **Settings Studio → Layout & Timing**:
- **Stay Time (`0.3s – 15.0s`)** & **Fade-Out Time (`0.05s – 2.0s`)**: Full control over how long every shortcut or click remains readable.
- **Keystroke Flow**: Choose **Horizontal (Left → Right)** *(default)* or **Vertical (Bottom → Top)**.
- **Write Mouse Actions as Text**: Displays crisp pills like `LMB`, `RMB`, `MMB`, `X1`, `X2`, `Scroll ↑`, `Scroll ↓` alongside modifier combos (`Shift + RMB`).
- **Shortcuts-Only Privacy Mode**: Automatically hides plain letter/number typing (protecting passwords and private messages) while still showing all modifier shortcuts (`Ctrl+...`, `Alt+...`, `Win+...`), mouse actions, and special keys (`Enter`, `Esc`, `Tab`, `F1–F12`, Arrows).
- **Quick Privacy Pause (`Ctrl+Alt+B` or `⏸` button)**: Completely suspends capture and shows an amber `PAUSED` badge.
- **Live CPS / KPM Speed Badge**: Opt-in checkbox (`Show Live CPS / KPM Speed Badge`) adds a compact rolling Clicks-Per-Second & Keys-Per-Minute micro-counter at the top-left of the card.

---

## 6. Pointer Profiles, Custom PNG Pointers & Spotlight Flash

Open **Settings Studio → Pointer Profiles** to customize 4 instant-switch profiles (`Ctrl + Alt + 1..4` or cycle with `Ctrl + Alt + P`):
1. **Off** — Standard system cursor with zero overlay overhead.
2. **Tutorial Halo + Ripples** — Crisp cursor halo ring + per-button colored click ripples (LMB / RMB / MMB).
3. **CAD Precision Crosshair** — Precision crosshair + smooth motion trail.
4. **Presentation Spotlight** — Dimmed screen with a bright circular spotlight following your cursor.

### Custom PNG Cursor Image
Select **Custom PNG** under *Custom Pointer*, pick any transparent `.png` (e.g. a branded arrow, finger, or lightsaber), and adjust **Pointer Size (`12–96 px`)**.

### Standalone Spotlight Flash (`Ctrl + Alt + K`)
Need to draw your audience's eyes to one button for 5 seconds? Press **`Ctrl + Alt + K`** anytime to toggle the dimmed presentation spotlight—even when your active Pointer Profile is **Off**!

---

## 7. Multi-Monitor Screen Zoom & Freehand Drawing Pen

*(Full hardware-accelerated zoom & annotation engine on Windows; automatically targets whichever monitor your cursor is currently on!)*

### Two Dedicated Zoom Modes
- **Live Interactive Zoom** — Powered by the Windows Magnification API. You can **keep clicking, dragging, sculpting, and typing live** inside the zoomed view!
  - `Ctrl + Alt + Z` — Quick cursor-centered Live Zoom (smoothly pans with dead-zone damping).
  - `Ctrl + Alt + X` — Drag-to-Select Region Live Zoom.
  - `Ctrl + Alt + =` / `Ctrl + Alt + -` — Zoom deeper or wider while zoomed.
- **Freeze-Frame Zoom + Drawing Pen** — Freezes the active monitor cleanly so you can explain and draw over it:
  - `Ctrl + Alt + F` — Quick cursor-centered Freeze-Frame Zoom.
  - `Ctrl + Alt + D` — Drag-to-Select Region Freeze-Frame Zoom.
- **Full-Screen Chalkboard / Annotate Mode (`1.0×`, No Zoom)**:
  - `Ctrl + Alt + A` — Freezes the active monitor at `1.0×` immediately so you can draw directly on screen without zooming in!

### Drawing Pen Controls (Inside Freeze-Frame Zoom or Full-Screen Chalkboard)

| Input | Tool / Action |
| :--- | :--- |
| **Left-Drag** *(or press `1`)* | **Freehand Pen** — smooth vector strokes |
| **`Shift` + Left-Drag** *(or press `2`)* | **Highlight Box** — crisp glowing rectangle callout |
| **`Ctrl` + Left-Drag** *(or press `3`)* | **Pointer Arrow** — crisp directional arrow with arrowhead |
| **`R` / `Y` / `B` / `G`** | Switch ink color (**Red / Yellow / Blue / Green**) |
| **`Z`** | **Undo** last stroke/shape |
| **`C`** | **Clear** all drawings |
| **`Esc`** or **Right-Click** | **Exit** Freeze-Frame / Chalkboard mode |

---

## 8. OBS Studio Transparent Capture Setup

KeyPulse Studio includes a dedicated top-level **OBS Capture Window** that uses native DirectComposition premultiplied alpha (`DXGI_ALPHA_MODE_PREMULTIPLIED`) and automatically excludes all on-screen edit buttons and HUD toasts.

1. Enable **OBS Transparent Capture Window** via **`Ctrl + Alt + O`**, the System Tray menu, or **Settings Studio → Layout & Timing**.
2. In **OBS Studio**:
   - Add a **Window Capture** source.
   - Window: **`KeyPulse Studio - OBS Capture`**.
   - Capture Method: **`Windows 10 (1903 and up)`**.
   - Enable **Allow Transparency** (and optionally uncheck *Capture Cursor*).
3. Resize the OBS window dimensions in **Settings Studio → Layout & Timing** (`Width × Height`) if you use a wide horizontal layout or full 100% keyboard.

---

## 9. Presets, Export/Import & Per-App Auto-Profile Switching

Open **Settings Studio → Presets**:
- **Save Preset**: Snapshot your entire setup (mouse template, keyboard layout, theme, colors, timing, pointer profiles, hotkeys) under a name like `Blender Tutorial`, `Gaming WASD`, or `Clean Coding`.
- **Export / Import Preset File (`.json`)**: Share setups with teammates or back them up across PCs.
- **Per-App Auto-Profile Switching**:
  1. Save at least one preset above.
  2. Under **Per-App Auto-Profile Switching**, enter a process or window name pattern (e.g. `blender`, `code`, `photoshop`, `valorant`), select the target preset, and click **`+ Add Rule`**.
  3. Whenever you switch to that app, KeyPulse Studio automatically loads its matching preset! (Uses 0% extra CPU when no rules are enabled.)

---

## 10. Complete Keyboard Shortcuts & Live Rebinding

Open **Settings Studio → Shortcuts** (or click **`⌨`** directly on the overlay card):
- The **top card** displays all active shortcuts at a glance.
- The **bottom card** lets you rebind **every single global shortcut** live: click **`⏺ Record`**, press your preferred key combo (or `Esc` to cancel), and it updates immediately—no restart required!

| Feature | Default Shortcut |
| :--- | :--- |
| Live Interactive Zoom (Cursor) | `Ctrl + Alt + Z` |
| Freeze-Frame Zoom + Draw Pen (Cursor) | `Ctrl + Alt + F` |
| Region Select — Live Zoom | `Ctrl + Alt + X` |
| Region Select — Freeze + Draw Pen | `Ctrl + Alt + D` |
| Full-Screen Chalkboard / Annotate (`1.0×`) | `Ctrl + Alt + A` |
| Presentation Spotlight Flash | `Ctrl + Alt + K` |
| Toggle Default Zoom Mode (for `⌕` icon) | `Ctrl + Alt + V` |
| Zoom Deeper / Wider | `Ctrl + Alt + =` / `Ctrl + Alt + -` |
| Pause Input Capture (Privacy) | `Ctrl + Alt + B` |
| Lock / Unlock Click-Through | `Ctrl + Alt + L` |
| Open Settings Studio | `Ctrl + Alt + S` |
| Toggle OBS Capture Window | `Ctrl + Alt + O` |
| Pointer Profiles 1–4 | `Ctrl + Alt + 1` .. `4` |
| Cycle Pointer Profile | `Ctrl + Alt + P` |
| Show / Hide Overlay | `Ctrl + Alt + H` |
| Cycle Theme | `Ctrl + Alt + T` |
| Cycle Mouse Template | `Ctrl + Alt + M` |
| Quit KeyPulse Studio | `Ctrl + Alt + Q` |

---

## 11. Troubleshooting & FAQ

- **A global shortcut doesn't trigger (conflict with NVIDIA GeForce / AMD / another app):**
  - Open **Settings Studio → Shortcuts**, click **`⏺ Record`** next to the shortcut, and assign any unused combo. KeyPulse automatically warns via a toast if Windows reports a shortcut conflict.
- **I locked click-through (`🔒`) and can't drag the overlay anymore:**
  - Press **`Ctrl + Alt + L`** (or right-click the System Tray icon → uncheck **Lock Click-Through**) to unlock dragging & resizing again.
- **I clicked `—` and hid the controls bar—how do I get it back?**
  - Right-click anywhere on the overlay card (or the System Tray icon) → check **`Show On-Screen Controls (Move / Resize / Shortcuts)`**.
- **Linux: Overlay appears, but keys/clicks don't light up:**
  - Make sure your user is in the `input` group (`sudo usermod -aG input $USER`) and that you logged out and back in once so `/dev/input/event*` is readable.
- **macOS: Overlay appears, but keys/clicks don't light up:**
  - Enable **KeyPulse Studio** under **System Settings → Privacy & Security → Input Monitoring** and restart the app.
- **How do I reset everything back to factory defaults?**
  - Open Settings Studio (`Ctrl+Alt+S`) and click **`↺ Reset Defaults`** in the bottom bar (or delete `config.json`).
