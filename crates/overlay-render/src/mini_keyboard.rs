use crate::draw::{DrawCommand, DrawList, Rect, TextAlign};
use overlay_core::config::{AppConfig, KeyboardLayout, ThemeTokens};
use overlay_core::state::OverlayState;

struct KeyCapDef {
    label: &'static str,
    vks: &'static [u16],
    units: f32,
    spacer: bool,
}

const fn k(label: &'static str, vks: &'static [u16], units: f32) -> KeyCapDef {
    KeyCapDef {
        label,
        vks,
        units,
        spacer: false,
    }
}

const fn sp(units: f32) -> KeyCapDef {
    KeyCapDef {
        label: "",
        vks: &[],
        units,
        spacer: true,
    }
}

// ---------------------------------------------------------------------------
// 1. Gaming WASD Layout (NohBoard-inspired compact FPS / MOBA / Blender cluster)
// ---------------------------------------------------------------------------
const GAMING_ROWS: &[&[KeyCapDef]] = &[
    &[
        k("Esc", &[0x1B], 1.1),
        k("1", &[0x31], 1.0),
        k("2", &[0x32], 1.0),
        k("3", &[0x33], 1.0),
        k("4", &[0x34], 1.0),
        k("5", &[0x35], 1.0),
    ],
    &[
        k("Tab", &[0x09], 1.35),
        k("Q", &[0x51], 1.0),
        k("W", &[0x57], 1.0),
        k("E", &[0x45], 1.0),
        k("R", &[0x52], 1.0),
        k("T", &[0x54], 1.0),
    ],
    &[
        k("Caps", &[0x14], 1.55),
        k("A", &[0x41], 1.0),
        k("S", &[0x53], 1.0),
        k("D", &[0x44], 1.0),
        k("F", &[0x46], 1.0),
        k("G", &[0x47], 1.0),
    ],
    &[
        k("Shift", &[0x10, 0xA0, 0xA1], 1.85),
        k("Z", &[0x5A], 1.0),
        k("X", &[0x58], 1.0),
        k("C", &[0x43], 1.0),
        k("V", &[0x56], 1.0),
    ],
    &[
        k("Ctrl", &[0x11, 0xA2, 0xA3], 1.45),
        k("Alt", &[0x12, 0xA4, 0xA5], 1.25),
        k("Space", &[0x20], 3.85),
    ],
];

// ---------------------------------------------------------------------------
// 2. 60% Compact QWERTY Layout
// ---------------------------------------------------------------------------
const COMPACT_ROWS: &[&[KeyCapDef]] = &[
    &[
        k("Esc", &[0x1B], 1.15),
        k("1", &[0x31], 1.0),
        k("2", &[0x32], 1.0),
        k("3", &[0x33], 1.0),
        k("4", &[0x34], 1.0),
        k("5", &[0x35], 1.0),
        k("6", &[0x36], 1.0),
        k("7", &[0x37], 1.0),
        k("8", &[0x38], 1.0),
        k("9", &[0x39], 1.0),
        k("0", &[0x30], 1.0),
        k("⌫", &[0x08], 1.6),
    ],
    &[
        k("Tab", &[0x09], 1.45),
        k("Q", &[0x51], 1.0),
        k("W", &[0x57], 1.0),
        k("E", &[0x45], 1.0),
        k("R", &[0x52], 1.0),
        k("T", &[0x54], 1.0),
        k("Y", &[0x59], 1.0),
        k("U", &[0x55], 1.0),
        k("I", &[0x49], 1.0),
        k("O", &[0x4F], 1.0),
        k("P", &[0x50], 1.0),
        k("Del", &[0x2E], 1.3),
    ],
    &[
        k("Caps", &[0x14], 1.65),
        k("A", &[0x41], 1.0),
        k("S", &[0x53], 1.0),
        k("D", &[0x44], 1.0),
        k("F", &[0x46], 1.0),
        k("G", &[0x47], 1.0),
        k("H", &[0x48], 1.0),
        k("J", &[0x4A], 1.0),
        k("K", &[0x4B], 1.0),
        k("L", &[0x4C], 1.0),
        k("Enter", &[0x0D], 2.1),
    ],
    &[
        k("Shift", &[0x10, 0xA0, 0xA1], 2.15),
        k("Z", &[0x5A], 1.0),
        k("X", &[0x58], 1.0),
        k("C", &[0x43], 1.0),
        k("V", &[0x56], 1.0),
        k("B", &[0x42], 1.0),
        k("N", &[0x4E], 1.0),
        k("M", &[0x4D], 1.0),
        k("↑", &[0x26], 1.0),
        k("Shift", &[0xA1, 0x10], 1.6),
    ],
    &[
        k("Ctrl", &[0x11, 0xA2, 0xA3], 1.45),
        k("Win", &[0x5B, 0x5C], 1.25),
        k("Alt", &[0x12, 0xA4, 0xA5], 1.25),
        k("Space", &[0x20], 4.8),
        k("←", &[0x25], 1.0),
        k("↓", &[0x28], 1.0),
        k("→", &[0x27], 1.0),
    ],
];

// ---------------------------------------------------------------------------
// 3. Full QWERTY (TKL — Function Row + Alpha + Nav/Arrows, NohBoard style)
// ---------------------------------------------------------------------------
const FULL_TKL_ROWS: &[&[KeyCapDef]] = &[
    &[
        k("Esc", &[0x1B], 1.0),
        sp(0.8),
        k("F1", &[0x70], 1.0),
        k("F2", &[0x71], 1.0),
        k("F3", &[0x72], 1.0),
        k("F4", &[0x73], 1.0),
        sp(0.5),
        k("F5", &[0x74], 1.0),
        k("F6", &[0x75], 1.0),
        k("F7", &[0x76], 1.0),
        k("F8", &[0x77], 1.0),
        sp(0.5),
        k("F9", &[0x78], 1.0),
        k("F10", &[0x79], 1.0),
        k("F11", &[0x7A], 1.0),
        k("F12", &[0x7B], 1.0),
        sp(0.45),
        k("Prt", &[0x2C], 1.0),
        k("Scr", &[0x91], 1.0),
        k("Pau", &[0x13], 1.0),
    ],
    &[
        k("`", &[0xC0], 1.0),
        k("1", &[0x31], 1.0),
        k("2", &[0x32], 1.0),
        k("3", &[0x33], 1.0),
        k("4", &[0x34], 1.0),
        k("5", &[0x35], 1.0),
        k("6", &[0x36], 1.0),
        k("7", &[0x37], 1.0),
        k("8", &[0x38], 1.0),
        k("9", &[0x39], 1.0),
        k("0", &[0x30], 1.0),
        k("-", &[0xBD], 1.0),
        k("=", &[0xBB], 1.0),
        k("⌫", &[0x08], 1.8),
        sp(0.45),
        k("Ins", &[0x2D], 1.0),
        k("Hom", &[0x24], 1.0),
        k("PgU", &[0x21], 1.0),
    ],
    &[
        k("Tab", &[0x09], 1.4),
        k("Q", &[0x51], 1.0),
        k("W", &[0x57], 1.0),
        k("E", &[0x45], 1.0),
        k("R", &[0x52], 1.0),
        k("T", &[0x54], 1.0),
        k("Y", &[0x59], 1.0),
        k("U", &[0x55], 1.0),
        k("I", &[0x49], 1.0),
        k("O", &[0x4F], 1.0),
        k("P", &[0x50], 1.0),
        k("[", &[0xDB], 1.0),
        k("]", &[0xDD], 1.0),
        k("\\", &[0xDC], 1.4),
        sp(0.45),
        k("Del", &[0x2E], 1.0),
        k("End", &[0x23], 1.0),
        k("PgD", &[0x22], 1.0),
    ],
    &[
        k("Caps", &[0x14], 1.7),
        k("A", &[0x41], 1.0),
        k("S", &[0x53], 1.0),
        k("D", &[0x44], 1.0),
        k("F", &[0x46], 1.0),
        k("G", &[0x47], 1.0),
        k("H", &[0x48], 1.0),
        k("J", &[0x4A], 1.0),
        k("K", &[0x4B], 1.0),
        k("L", &[0x4C], 1.0),
        k(";", &[0xBA], 1.0),
        k("'", &[0xDE], 1.0),
        k("Enter", &[0x0D], 2.1),
    ],
    &[
        k("Shift", &[0x10, 0xA0, 0xA1], 2.2),
        k("Z", &[0x5A], 1.0),
        k("X", &[0x58], 1.0),
        k("C", &[0x43], 1.0),
        k("V", &[0x56], 1.0),
        k("B", &[0x42], 1.0),
        k("N", &[0x4E], 1.0),
        k("M", &[0x4D], 1.0),
        k(",", &[0xBC], 1.0),
        k(".", &[0xBE], 1.0),
        k("/", &[0xBF], 1.0),
        k("Shift", &[0xA1, 0x10], 2.6),
        sp(1.55),
        k("↑", &[0x26], 1.0),
    ],
    &[
        k("Ctrl", &[0x11, 0xA2, 0xA3], 1.35),
        k("Win", &[0x5B, 0x5C], 1.2),
        k("Alt", &[0x12, 0xA4, 0xA5], 1.2),
        k("Space", &[0x20], 6.05),
        k("Alt", &[0xA5, 0x12], 1.2),
        k("Win", &[0x5C], 1.2),
        k("Ctrl", &[0xA3, 0x11], 1.35),
        sp(0.45),
        k("←", &[0x25], 1.0),
        k("↓", &[0x28], 1.0),
        k("→", &[0x27], 1.0),
    ],
];

// ---------------------------------------------------------------------------
// 4. Full 100% QWERTY + Numpad (NohBoard Full + Blender Numpad cameras!)
// ---------------------------------------------------------------------------
const FULL_NUMPAD_ROWS: &[&[KeyCapDef]] = &[
    &[
        k("Esc", &[0x1B], 1.0),
        sp(0.8),
        k("F1", &[0x70], 1.0),
        k("F2", &[0x71], 1.0),
        k("F3", &[0x72], 1.0),
        k("F4", &[0x73], 1.0),
        sp(0.5),
        k("F5", &[0x74], 1.0),
        k("F6", &[0x75], 1.0),
        k("F7", &[0x76], 1.0),
        k("F8", &[0x77], 1.0),
        sp(0.5),
        k("F9", &[0x78], 1.0),
        k("F10", &[0x79], 1.0),
        k("F11", &[0x7A], 1.0),
        k("F12", &[0x7B], 1.0),
        sp(0.45),
        k("Prt", &[0x2C], 1.0),
        k("Scr", &[0x91], 1.0),
        k("Pau", &[0x13], 1.0),
    ],
    &[
        k("`", &[0xC0], 1.0),
        k("1", &[0x31], 1.0),
        k("2", &[0x32], 1.0),
        k("3", &[0x33], 1.0),
        k("4", &[0x34], 1.0),
        k("5", &[0x35], 1.0),
        k("6", &[0x36], 1.0),
        k("7", &[0x37], 1.0),
        k("8", &[0x38], 1.0),
        k("9", &[0x39], 1.0),
        k("0", &[0x30], 1.0),
        k("-", &[0xBD], 1.0),
        k("=", &[0xBB], 1.0),
        k("⌫", &[0x08], 1.8),
        sp(0.45),
        k("Ins", &[0x2D], 1.0),
        k("Hom", &[0x24], 1.0),
        k("PgU", &[0x21], 1.0),
        sp(0.45),
        k("Num", &[0x90], 1.0),
        k("/", &[0x6F], 1.0),
        k("*", &[0x6A], 1.0),
        k("-", &[0x6D], 1.0),
    ],
    &[
        k("Tab", &[0x09], 1.4),
        k("Q", &[0x51], 1.0),
        k("W", &[0x57], 1.0),
        k("E", &[0x45], 1.0),
        k("R", &[0x52], 1.0),
        k("T", &[0x54], 1.0),
        k("Y", &[0x59], 1.0),
        k("U", &[0x55], 1.0),
        k("I", &[0x49], 1.0),
        k("O", &[0x4F], 1.0),
        k("P", &[0x50], 1.0),
        k("[", &[0xDB], 1.0),
        k("]", &[0xDD], 1.0),
        k("\\", &[0xDC], 1.4),
        sp(0.45),
        k("Del", &[0x2E], 1.0),
        k("End", &[0x23], 1.0),
        k("PgD", &[0x22], 1.0),
        sp(0.45),
        k("7", &[0x67], 1.0),
        k("8", &[0x68], 1.0),
        k("9", &[0x69], 1.0),
        k("+", &[0x6B], 1.0),
    ],
    &[
        k("Caps", &[0x14], 1.7),
        k("A", &[0x41], 1.0),
        k("S", &[0x53], 1.0),
        k("D", &[0x44], 1.0),
        k("F", &[0x46], 1.0),
        k("G", &[0x47], 1.0),
        k("H", &[0x48], 1.0),
        k("J", &[0x4A], 1.0),
        k("K", &[0x4B], 1.0),
        k("L", &[0x4C], 1.0),
        k(";", &[0xBA], 1.0),
        k("'", &[0xDE], 1.0),
        k("Enter", &[0x0D], 2.1),
        sp(3.9),
        k("4", &[0x64], 1.0),
        k("5", &[0x65], 1.0),
        k("6", &[0x66], 1.0),
        k("+", &[0x6B], 1.0),
    ],
    &[
        k("Shift", &[0x10, 0xA0, 0xA1], 2.2),
        k("Z", &[0x5A], 1.0),
        k("X", &[0x58], 1.0),
        k("C", &[0x43], 1.0),
        k("V", &[0x56], 1.0),
        k("B", &[0x42], 1.0),
        k("N", &[0x4E], 1.0),
        k("M", &[0x4D], 1.0),
        k(",", &[0xBC], 1.0),
        k(".", &[0xBE], 1.0),
        k("/", &[0xBF], 1.0),
        k("Shift", &[0xA1, 0x10], 2.6),
        sp(1.55),
        k("↑", &[0x26], 1.0),
        sp(1.55),
        k("1", &[0x61], 1.0),
        k("2", &[0x62], 1.0),
        k("3", &[0x63], 1.0),
        k("Ent", &[0x0D], 1.0),
    ],
    &[
        k("Ctrl", &[0x11, 0xA2, 0xA3], 1.35),
        k("Win", &[0x5B, 0x5C], 1.2),
        k("Alt", &[0x12, 0xA4, 0xA5], 1.2),
        k("Space", &[0x20], 6.05),
        k("Alt", &[0xA5, 0x12], 1.2),
        k("Win", &[0x5C], 1.2),
        k("Ctrl", &[0xA3, 0x11], 1.35),
        sp(0.45),
        k("←", &[0x25], 1.0),
        k("↓", &[0x28], 1.0),
        k("→", &[0x27], 1.0),
        sp(0.45),
        k("0", &[0x60], 2.1),
        k(".", &[0x6E], 1.0),
        k("Ent", &[0x0D], 1.0),
    ],
];

fn rows_for(layout: KeyboardLayout) -> &'static [&'static [KeyCapDef]] {
    match layout {
        KeyboardLayout::GamingWasd => GAMING_ROWS,
        KeyboardLayout::Compact60 => COMPACT_ROWS,
        KeyboardLayout::FullTkl => FULL_TKL_ROWS,
        KeyboardLayout::FullNumpad => FULL_NUMPAD_ROWS,
    }
}

fn unit_metrics(layout: KeyboardLayout, scale: f32) -> (f32, f32) {
    let s = scale.clamp(0.45, 2.2);
    match layout {
        KeyboardLayout::GamingWasd => (28.0 * s, 4.0 * s),
        KeyboardLayout::Compact60 => (23.0 * s, 3.5 * s),
        KeyboardLayout::FullTkl => (21.0 * s, 3.0 * s),
        KeyboardLayout::FullNumpad => (20.0 * s, 2.8 * s),
    }
}

pub fn mini_keyboard_size(layout: KeyboardLayout, scale: f32) -> (f32, f32) {
    let rows = rows_for(layout);
    let (unit, gap) = unit_metrics(layout, scale);
    let mut max_w = 0.0f32;

    for row in rows {
        let mut cx = 0.0f32;
        for (i, key) in row.iter().enumerate() {
            let kw = if key.spacer {
                key.units * unit
            } else {
                key.units * unit + (key.units - 1.0).max(0.0) * gap * 0.25
            };
            cx += kw;
            if i + 1 < row.len() {
                cx += gap;
            }
        }
        max_w = max_w.max(cx);
    }

    let h = rows.len() as f32 * unit + (rows.len().saturating_sub(1)) as f32 * gap;
    (max_w, h)
}

pub fn draw_mini_keyboard(
    list: &mut DrawList,
    state: &OverlayState,
    config: &AppConfig,
    theme: &ThemeTokens,
    x: f32,
    y: f32,
    scale: f32,
) {
    let layout = config.mini_keyboard.layout;
    let rows = rows_for(layout);
    let (unit, gap) = unit_metrics(layout, scale);
    let radius = (theme.key_radius * 0.72 * scale.clamp(0.45, 2.2)).max(2.5);
    let font_size = (unit * 0.43).clamp(7.5, 16.0);

    for (row_idx, row) in rows.iter().enumerate() {
        let mut cx = x;
        let cy = y + row_idx as f32 * (unit + gap);
        for key in *row {
            let kw = if key.spacer {
                key.units * unit
            } else {
                key.units * unit + (key.units - 1.0).max(0.0) * gap * 0.25
            };

            if key.spacer {
                cx += kw + gap;
                continue;
            }

            let krect = Rect::new(cx, cy, kw, unit);

            let mut glow = 0.0f32;
            for &vk in key.vks {
                if let Some(&g) = state.key_glows.get(&vk) {
                    glow = glow.max(g);
                }
            }

            list.push(DrawCommand::FillRoundedRect {
                rect: krect,
                radius,
                color: theme.pill_key_bg,
            });

            if glow > 0.005 {
                list.push(DrawCommand::FillRoundedRect {
                    rect: krect,
                    radius,
                    color: theme.mouse_active.mul_alpha(glow * 0.92),
                });
            }

            list.push(DrawCommand::StrokeRoundedRect {
                rect: krect,
                radius,
                color: if glow > 0.2 {
                    theme.mouse_stroke.mul_alpha(0.95)
                } else {
                    theme.pill_key_border
                },
                stroke_width: (0.9 * scale.clamp(0.5, 2.0)).max(0.75),
            });

            let text_col = if glow > 0.45 {
                theme.pill_repeat_text
            } else {
                theme.pill_text.mul_alpha(0.90)
            };

            list.push(DrawCommand::DrawText {
                rect: krect,
                text: key.label.to_string(),
                font_family: config.key_pills.font_family.clone(),
                font_size,
                bold: true,
                color: text_col,
                align: TextAlign::Center,
            });

            cx += kw + gap;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_nohboard_keyboard_layouts_compute_valid_sizes() {
        let (gw, gh) = mini_keyboard_size(KeyboardLayout::GamingWasd, 1.0);
        let (cw, _) = mini_keyboard_size(KeyboardLayout::Compact60, 1.0);
        let (tw, th) = mini_keyboard_size(KeyboardLayout::FullTkl, 1.0);
        let (nw, nh) = mini_keyboard_size(KeyboardLayout::FullNumpad, 1.0);

        assert!(gw > 100.0 && gh > 100.0);
        assert!(cw > gw);
        assert!(tw > cw);
        assert!(nw > tw);
        assert!(th > 100.0 && nh > 100.0);
    }
}
