<p align="center">
  <img src="docs/images/hero-banner.jpg" alt="KeyPulse Studio — Native Rust Mouse & Keyboard Overlay" width="100%" />
</p>

<h1 align="center">KeyPulse Studio</h1>

<p align="center">
  <strong>Ultra-lightweight, studio-grade Mouse & Keyboard Input Overlay for Windows, macOS & Linux.</strong><br/>
  Built 100% in native Rust — zero Electron, zero bloat, ~0% idle GPU/CPU, native OBS transparency, multi-monitor screen zoom & freehand drawing pen.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-100%25%20Native-orange?logo=rust" alt="Rust" />
  <img src="https://img.shields.io/badge/Windows-Direct2D%20%2B%20DComp-0078D6?logo=windows" alt="Windows" />
  <img src="https://img.shields.io/badge/macOS-CGEventTap-000000?logo=apple" alt="macOS" />
  <img src="https://img.shields.io/badge/Linux-X11%20%26%20Wayland-FCC624?logo=linux&logoColor=black" alt="Linux" />
  <img src="https://img.shields.io/badge/License-MIT-blue" alt="MIT License" />
</p>

---

## ✨ Why KeyPulse Studio?

Whether you record **Blender / CAD tutorials**, **live coding streams**, **presentations**, or **gaming showcases**, KeyPulse Studio shows every mouse click, scroll wheel impulse, keyboard shortcut, and screen callout cleanly—without slowing down your PC or cluttering your recording.

<p align="center">
  <img src="docs/images/features-showcase.jpg" alt="KeyPulse Studio Feature Highlights" width="100%" />
</p>

### Key Features

- **⚡ Zero-Bloat Native Performance:** Written 100% in Rust with Direct2D 1.1 + DirectComposition (Windows), CoreGraphics `CGEventTap` (macOS), and pure-Rust `/dev/input/event*` `evdev` (Linux X11 & Wayland). Event-driven rendering sleeps at **~0% GPU / <0.2% CPU** when idle, and the Settings Studio runs in an on-demand subprocess that frees **100% of its RAM & GPU** when closed.
- **🖱️ 6 Procedural Mouse Templates + Custom PNG Skin Importer:**
  - **Blender Minimal** (default), **Gaming Mouse**, **CAD Pro (Ergo)**, **Compact Modern**, **Blender Soft**, **Minimal Wire**, plus **Classic PNG Sprites** and a zero-JSON **Custom PNG Skin Importer**.
  - Visualizes **LMB, RMB, MMB, Side X1/X2, Scroll Up/Down** both on the mouse widget and as crisp text pills (`LMB`, `RMB`, `MMB`, `X1`, `X2`, `Scroll ↑/↓`).
- **⌨️ Smart Keystroke Pills + Optional NohBoard-Style Visual Keyboards:**
  - Horizontal (Left → Right) or Vertical (Bottom → Top) keystroke stream with combo coalescing (`Ctrl + Shift + S`, `Shift + LMB`), repeat badges (`×3`), full stay/fade timing control (`0.3s–15.0s`), **Shortcuts-Only Privacy Mode** (hides passwords & plain typing), and an optional **CPS / KPM** speed badge.
  - Optional on-screen keyboards: **Gaming WASD**, **60% Compact**, **Full TKL QWERTY**, and **Full 100% QWERTY + Numpad** — placeable on the **Left, Right, Top, or Bottom** of your mouse card.
- **🎯 Direct On-Screen Controls (Default On, Hide Anytime):**
  - Grab anywhere on the card (`⋮⋮`) to move it, drag the corner (`◢`) for equal X/Y scale, drag the right edge (`│`) to stretch width sideways only, or click `⌨` Shortcuts / `⌕` Zoom / `⏸` Pause / `🔓` Lock / `—` Hide Controls.
- **🔍 Multi-Monitor Screen Zoom + Freehand Chalkboard Pen:**
  - **Live Interactive Zoom** (`Ctrl+Alt+Z` / `Ctrl+Alt+X` — keep clicking & typing live while zoomed!)
  - **Freeze-Frame Zoom + Drawing Pen** (`Ctrl+Alt+F` / `Ctrl+Alt+D` — freeze the active monitor and draw **Freehand Pen strokes, Highlight Boxes & Pointer Arrows** in Red/Yellow/Blue/Green with Undo & Clear!)
  - **Full-Screen Chalkboard / Annotate Mode** (`Ctrl+Alt+A` — draw directly on screen at `1.0×` without zooming!)
- **💫 Hotkey-Switchable Pointer Profiles & Spotlight Flash:**
  - Instant `Ctrl+Alt+1..4` switching between Off, Halo + Per-Button Click Ripples, CAD Crosshair, Presentation Spotlight, and **Custom PNG Cursors**, plus a standalone **Spotlight Flash** (`Ctrl+Alt+K`).
- **🎥 Dedicated Transparent OBS Capture Window:**
  - Native premultiplied-alpha window (`Ctrl+Alt+O`) for OBS Studio **Window Capture → Allow Transparency** — zero chroma-key halos, and all on-screen edit icons/toasts are automatically excluded.
- **🤖 Per-App Auto-Profile Switching & Live Rebindable Hotkeys:**
  - Automatically load your saved presets whenever you switch to Blender, VS Code, Photoshop, or games. Rebind any global shortcut live with **Click-to-Record**.

---

## 🖼️ On-Screen Controls & Settings Studio

<p align="center">
  <img src="docs/images/controls-anatomy.jpg" alt="On-Screen Overlay Controls Anatomy" width="92%" />
</p>

<p align="center">
  <img src="docs/images/settings-studio-preview.jpg" alt="KeyPulse Studio Preferences UI" width="92%" />
</p>

---

## 🚀 Quick Start

### Windows (10 / 11 — 64-bit)
1. Download and extract **`KeyPulseStudio-win64.zip`** from the [Releases](../../releases) page (or build from source below).
2. Double-click **`keypulse-overlay.exe`** — no installer required!
3. Drag the overlay card anywhere on screen, or click the **`⌨`** icon on the card (or right-click the card / blue mouse tray icon) to customize everything.

### macOS (Apple Silicon & Intel)
1. Download **`KeyPulseStudio-macos-arm64.tar.gz`** (or `x86_64`) and drag **`KeyPulse Studio.app`** to Applications.
2. On first launch, grant permission in **System Settings → Privacy & Security → Input Monitoring & Accessibility**.
3. Right-click the overlay card or click **`⌨`** to open Settings Studio (`Cmd+Alt` works interchangeably with `Ctrl+Alt`).

### Linux (X11 & Wayland)
1. Download and extract **`KeyPulseStudio-linux-x86_64.tar.gz`**.
2. Grant passive `/dev/input/event*` read access once (works identically on **Wayland** and **X11**):
   ```bash
   sudo usermod -aG input $USER
   # Log out and log back in once
   ```
3. Run `./keypulse-overlay` (or use the included `keypulse-studio.desktop` launcher).

---

## 🎥 OBS Studio Setup (30 Seconds)

1. Press **`Ctrl + Alt + O`** (or System Tray → **OBS Transparent Capture Window**).
2. In OBS Studio, click **+ → Window Capture** → choose **`KeyPulse Studio - OBS Capture`**.
3. Set **Capture Method** to **`Windows 10 (1903 and up)`** and check **Allow Transparency**.
4. Done! Crystal-clear alpha transparency with zero green-screen artifacts and zero UI control buttons in your recording.

---

## ⌨️ Default Global Shortcuts

*(Every single shortcut can be rebound live with **Click-to-Record** in Settings Studio → Shortcuts!)*

| Action | Default Shortcut |
| :--- | :--- |
| **Live Interactive Zoom (Cursor)** | `Ctrl + Alt + Z` |
| **Freeze-Frame Zoom + Draw Pen (Cursor)** | `Ctrl + Alt + F` |
| **Region Select — Live Zoom** | `Ctrl + Alt + X` |
| **Region Select — Freeze + Draw Pen** | `Ctrl + Alt + D` |
| **Full-Screen Chalkboard / Annotate (`1.0×`)** | `Ctrl + Alt + A` |
| **Presentation Spotlight Flash** | `Ctrl + Alt + K` |
| **Zoom Deeper / Wider** | `Ctrl + Alt + =` / `Ctrl + Alt + -` |
| **Open Settings Studio** | `Ctrl + Alt + S` |
| **Pause Input Capture (Privacy)** | `Ctrl + Alt + B` |
| **Lock / Unlock Click-Through** | `Ctrl + Alt + L` |
| **Toggle OBS Capture Window** | `Ctrl + Alt + O` |
| **Pointer Profiles 1–4 / Cycle** | `Ctrl + Alt + 1..4` / `Ctrl + Alt + P` |
| **Show / Hide Entire Overlay** | `Ctrl + Alt + H` |
| **Cycle Theme / Mouse Template** | `Ctrl + Alt + T` / `Ctrl + Alt + M` |
| **Quit KeyPulse Studio** | `Ctrl + Alt + Q` |

---

## 📖 Documentation

- 📘 **[Complete User Manual](docs/USER_MANUAL.md)** — Step-by-step guide to every feature, custom PNG skins, OBS setup, drawing pen keys, auto-profiles, and troubleshooting.
- 🏗️ **[System Architecture](docs/ARCHITECTURE.md)** — Modular 8-crate Rust workspace & cross-platform abstraction boundary.
- 🎨 **[Design System](docs/DESIGN_SYSTEM.md)** — Visual tokens, typography, and animation curves.
- ⚡ **[Performance Budget](docs/PERF_BUDGET.md)** — Strict CPU/GPU/RAM targets.
- 📋 **[Changelog](CHANGELOG.md)** & **[Contributing Guide](CONTRIBUTING.md)**.

---

## 🛠️ Building From Source

Requires **Rust 1.80+** (`rustup` stable toolchain).

```bash
# Run all unit tests across all 8 crates
cargo test --workspace

# Build optimized release binary
cargo build --release --package overlay-app
```

### Packaging Portable Releases

```powershell
# Windows (.zip portable bundle)
powershell -ExecutionPolicy Bypass -File scripts\package-windows.ps1
```

```bash
# macOS (.app bundle + .tar.gz)
bash scripts/package-macos.sh

# Linux (portable .tar.gz + .desktop launcher)
bash scripts/package-linux.sh
```

Pushing a version tag (`git tag v1.0.0 && git push --tags`) also triggers [`.github/workflows/release.yml`](.github/workflows/release.yml) to automatically build Windows, macOS (`arm64` & `x86_64`), and Linux releases on GitHub Actions.

---

## 📄 License

Distributed under the **MIT License**. See [`LICENSE`](LICENSE) for details.
