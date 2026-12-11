# System Architecture (`ARCHITECTURE.md`)

## 1. High-Level Modular Workspace (8 Crates)

All platform-independent domain logic is strictly decoupled from OS APIs so **Windows**, **macOS**, and **Linux** share the exact same input state machine, themes, mouse templates, NohBoard keyboards, presets, and Settings Studio.

```mermaid
flowchart LR
    subgraph Win ["Windows (overlay-platform-win)"]
        W_RI["Raw Input Thread (WM_INPUT)"]
        W_D2D["Direct2D / DirectWrite / DComp"]
        W_OBS["OBS Alpha Capture Window"]
        W_ZM["Multi-Monitor Zoom & Draw Pen"]
        W_TRAY["System Tray & Win32 Loop"]
    end

    subgraph Unix ["macOS & Linux"]
        M_TAP["macOS CGEventTap (overlay-platform-mac)"]
        L_EV["Linux /dev/input evdev (overlay-platform-linux)"]
        EG_OV["Shared Transparent Overlay (overlay-egui-overlay)"]
    end

    subgraph Core ["OS-Agnostic Core (overlay-core)"]
        STATE["Input State Machine, Combo Coalescer & CPS/KPM"]
        CFG["Atomic Config, Themes, Hotkeys, Auto-Profiles"]
        SKIN["Mouse Skin Pack Loader & Presets"]
    end

    subgraph Scene ["Renderer IR (overlay-render)"]
        IR["DrawCommand / Scene Builder"]
        MOUSE["6 Vector Mouse Templates + Sprites"]
        PILLS["Horizontal/Vertical Pills & 4 NohBoard Keyboards"]
        PTR["Pointer Halo, Ripples, Trails & Spotlight"]
    end

    subgraph Studio ["On-Demand UI (overlay-studio)"]
        EGUI["Lazy egui Settings Studio (--studio subprocess)"]
    end

    W_RI --> STATE
    M_TAP --> STATE
    L_EV --> STATE
    STATE --> IR
    CFG --> IR
    SKIN --> IR
    IR --> MOUSE & PILLS & PTR
    MOUSE & PILLS & PTR --> W_D2D
    MOUSE & PILLS & PTR --> EG_OV
    W_D2D --> W_OBS
    W_TRAY --> EGUI
    EG_OV --> EGUI
    EGUI --> CFG
```

---

## 2. Crate Responsibilities

| Crate | Purpose |
| :--- | :--- |
| `crates/overlay-core` | Zero-OS-dependency core: `InputEvent`, `OverlayState`, combo coalescer, repeat counters, CPS/KPM rolling metrics, atomic `AppConfig` persistence, themes, hotkeys, `AppProfileRule`, presets, and custom PNG skin manifests. |
| `crates/overlay-render` | Renderer-agnostic `DrawCommand` IR and scene builders: 6 procedural vector mouse templates, custom PNG sprite slot mapping, horizontal/vertical keystroke pill layout, 4 NohBoard keyboard layouts (`L/R/T/B` placement), on-screen micro-controls, and pointer effects. |
| `crates/overlay-platform-win` | Native Win32 backend: zero-alloc Raw Input thread (`ToUnicodeEx` international keyboard layouts), Direct2D 1.1 / DirectWrite / DirectComposition premultiplied-alpha renderer, dedicated OBS Capture Window, virtual-desktop pointer/spotlight overlay, multi-monitor Live & Freeze-Frame Zoom + Freehand Drawing Pen, foreground app watcher, and System Tray. |
| `crates/overlay-egui-overlay` | Shared transparent, borderless, always-on-top `egui`/`eframe` `DrawList` renderer powering macOS & Linux with config hot-reload, drag/equal-scale/sideways-stretch, right-click menu, global hotkeys, and per-app auto-profile hooks. |
| `crates/overlay-platform-mac` | Native macOS backend using direct `ApplicationServices.framework` FFI (`CGEventTapCreate` passive listener) + `osascript` frontmost app detection. |
| `crates/overlay-platform-linux` | Native Linux backend using pure-Rust `/dev/input/event*` (`evdev`) passive binary reader (works on both X11 & Wayland) + `xdotool`/`hyprctl` active window probe. |
| `crates/overlay-studio` | On-demand Pro Dark Settings Studio (`eframe`/`egui`) launched as a `--studio` subprocess so it consumes **0 MB RAM / 0% GPU** when closed. Includes live theme preview, Click-to-Record hotkeys, Custom Mouse PNG Skin Importer, and OS-native file pickers & login startup helpers. |
| `crates/overlay-app` | Single portable executable entrypoint (`keypulse-overlay`) dispatching `--studio` mode or the native OS overlay runtime with safe portable/user-dir config resolution. |

---

## 3. Key Architectural Invariants

1. **Zero-Lag Input Capture:**
   - Windows uses a dedicated message-only Raw Input thread (`RIDEV_INPUTSINK`) with stack-allocated buffers and coalesced `AtomicBool` wakes—never installs `WH_KEYBOARD_LL`.
   - macOS uses passive `kCGEventTapOptionListenOnly`.
   - Linux uses blocking kernel-driven `/dev/input/event*` reader threads (0% idle CPU).
2. **Compact Hardware-Accelerated Surfaces (Windows):**
   - Renders into a tight corner DirectComposition swapchain (not a 4K full-screen surface) with tight `PushLayer` `contentBounds` and non-blocking `Present(0, 0)`.
   - Unlocked hit-testing uses `SetWindowRgn(panel ± 6px)` so empty space around the card is 100% click-through across apps, while locked mode switches cleanly to `WS_EX_LAYERED | WS_EX_TRANSPARENT`.
3. **Bulletproof Atomic Persistence:**
   - `AppConfig::save` writes to a PID-scoped `.tmp` file with retry + fallback to prevent Windows sharing violations (`os error 5`) during simultaneous Settings Studio live syncs.
