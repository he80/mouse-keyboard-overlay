# Performance Budgets & QA Targets (`PERF_BUDGET.md`)

All builds are measured on a standard Windows 10/11 64-bit workstation running OBS Studio alongside a heavy primary app (Blender/CAD/IDE).

## 1. Hard Resource Budgets

| State | CPU Usage | Private RAM | GPU 3D Usage | Latency |
| :--- | :--- | :--- | :--- | :--- |
| **Idle (Overlay on, no input, Studio closed)** | `< 0.2%` | `< 25 MB` | `0.0%` | Wake `< 2 ms` |
| **Active (Typing + Mouse + Click Ripples @ 60–120 Hz)** | `< 1.5%` | `< 45 MB` | `< 2.0%` | `< 1 frame` |
| **OBS Studio Capture Window active (dual surface)** | `< 2.0%` | `< 60 MB` | `< 3.0%` | `< 1 frame` |
| **Settings Studio open (`egui`)** | `< 3.0%` | `< 85 MB` (reclaimed on close) | `< 4.0%` | Instant |
| **Cold Startup to Tray** | — | — | — | `< 300 ms` |

## 2. Reliability & OS Hygiene Checklist
- [ ] Zero focus stealing when clicking, typing, or switching Pointer Profiles.
- [ ] Click-through verified over fullscreen borderless games, Blender, VS Code, and Windows Taskbar.
- [ ] Raw Input continues working when an elevated (Administrator) window has focus.
- [ ] Multi-monitor mixed DPI (e.g., 100% + 150% + 200%) renders sharp strokes and accurate cursor coordinates.
- [ ] OBS Window Capture (WGC + Allow Transparency) produces clean premultiplied alpha with zero dark halos or chroma artifacts.
- [ ] Zoom Live Mode and Freeze-Frame Mode both appear cleanly in OBS Display Capture without capture feedback loops.
