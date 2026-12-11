# Design System & Customization Spec (`DESIGN_SYSTEM.md`)

## 1. Visual Direction: Minimal Studio (Blender-Inspired Default)

Our default aesthetic pairs **Blender Screencast Keys minimalism** with modern studio typography and crisp micro-animations:
- **Zero visual noise at rest:** Clean dark frosted capsule (`rgba(16, 18, 22, 0.78)`), razor-sharp `1.8 DIP` stroke (`rgba(255, 255, 255, 0.88)`), subtle soft elevation shadow so elements read clearly over both light and dark screens.
- **Minimal Blender Mouse Geometry:**
  - Vertical capsule (`aspect 1 : 1.50`, default `52 × 78 DIP`).
  - Clean horizontal seam at `44%` height separating the LMB/RMB upper dome from the palm rest.
  - Centered vertical rounded pill scroll wheel (`~18% × 24%`).
  - **Active states:**
    - `LMB` / `RMB`: Upper-left or upper-right dome smoothly fills with theme accent color.
    - `MMB`: Scroll wheel pill fills solidly with accent color.
    - `Scroll Up / Down`: Subtle directional chevron pulses above/below the scroll wheel and decays smoothly over `260 ms`.
    - `Side X1 / X2`: Minimal slim side-capsule indicators appear cleanly along the left outer rim only when pressed (keeping the idle silhouette ultra-clean).

## 2. Keystroke / Shortcut Pill Stream
- Displays clean rounded pills beside the mouse widget (or independently positioned).
- Modifier + key combos merge into a single readable pill: `Ctrl + Shift + S`, `Alt + LMB`, `Shift + Scroll Up`.
- Consecutive identical presses increment a crisp multiplier badge (`×2`, `×3`, …) with a subtle scale pop.
- Spring entrance (`~160 ms`), configurable dwell (`2.2 s` default), smooth ease-out fade (`~300 ms`).

## 3. Built-In Themes (Expandable)
1. **Blender Minimal (Default):** Translucent charcoal fill, crisp white outlines, signature Blender-inspired sky-blue/warm-amber accent.
2. **Obsidian Glass:** Deep slate translucent cards, cool cyan accent, subtle inner rim light.
3. **Minimal Light:** Frosted white capsule, charcoal outlines, cobalt active fill (ideal for dark IDEs/3D viewports).
4. **High-Contrast Tutorial:** Solid high-contrast black/yellow/white styling for maximum video-compression clarity at 720p/1080p.

## 4. Custom Mouse Skin Pack Spec (`skin.json`)
Supports three rendering modes interchangeably:
1. **`vector_blender`** — Procedural Blender-minimal vector renderer (fully themeable).
2. **`layered`** — Base image + per-button PNG/SVG overlay layers (`base`, `lmb`, `rmb`, `mmb`, `x1`, `x2`, `scroll_up`, `scroll_down`).
3. **`state_sprites`** — Combinatorial state-sprite PNGs (e.g., `assets/skins/classic-mouse/skin.json` mapping the 9 bundled workspace sprites).
