use crate::draw::{DrawCommand, DrawList, Rect, TextAlign, TextMeasurer};
use crate::mini_keyboard::{draw_mini_keyboard, mini_keyboard_size};
use overlay_core::config::{
    AppConfig, KeyboardPlacement, MouseStyle, PillLayoutDirection, ThemeTokens,
};
use overlay_core::skin::LoadedSkin;
use overlay_core::state::{ease_out_cubic, OverlayState};

#[derive(Debug, Clone, Copy, Default)]
pub struct SceneLayout {
    pub panel_rect: Option<Rect>,
    pub target_panel_w: f32,
    pub target_panel_h: f32,
    pub shortcuts_btn: Option<Rect>,
    pub zoom_btn: Option<Rect>,
    pub pause_btn: Option<Rect>,
    pub lock_btn: Option<Rect>,
    pub hide_controls_btn: Option<Rect>,
    /// Bottom-right corner grip: equal proportional scale on both X & Y!
    pub resize_grip: Option<Rect>,
    /// Right-edge vertical grip: stretches ONLY the panel width sideways!
    pub right_edge_grip: Option<Rect>,
}

pub struct SceneOutput {
    pub draw_list: DrawList,
    pub layout: SceneLayout,
}

struct MeasuredPill {
    tokens: Vec<String>,
    token_widths: Vec<f32>,
    repeat_label: Option<String>,
    repeat_badge_w: f32,
    width: f32,
    opacity: f32,
    slide_offset: f32,
    is_preview: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn build_scene(
    state: &OverlayState,
    config: &AppConfig,
    viewport_w: f32,
    viewport_h: f32,
    hovered: bool,
    for_obs: bool,
    measurer: &dyn TextMeasurer,
) -> SceneOutput {
    let mut list = DrawList::default();
    let mut layout = SceneLayout::default();
    let theme = config.resolved_theme();

    let mouse_scale = config.mouse_widget.scale.clamp(0.5, 2.5);
    let pill_scale = config.key_pills.scale.clamp(0.5, 2.5);
    let ui_scale = mouse_scale;

    let outer_margin = 14.0 * ui_scale;
    let pad = if config.panel.enabled || hovered {
        config.panel.padding * ui_scale
    } else {
        4.0 * ui_scale
    };

    // 1. Mouse Widget geometry per template
    let show_mouse = config.mouse_widget.enabled
        && (config.mouse_widget.show_idle || state.mouse.any_active() || hovered);
    let (mouse_w, mouse_h) = if show_mouse {
        match &config.mouse_widget.style {
            MouseStyle::BlenderMinimal | MouseStyle::BlenderSoft | MouseStyle::MinimalWire => {
                (52.0 * mouse_scale, 78.0 * mouse_scale)
            }
            MouseStyle::GamingMouse => (56.0 * mouse_scale, 82.0 * mouse_scale),
            MouseStyle::CadProMouse => (62.0 * mouse_scale, 80.0 * mouse_scale),
            MouseStyle::CompactModern => (54.0 * mouse_scale, 74.0 * mouse_scale),
            MouseStyle::ClassicSprites | MouseStyle::CustomSkin { .. } => {
                (76.0 * mouse_scale, 76.0 * mouse_scale)
            }
        }
    } else {
        (0.0, 0.0)
    };

    // 2. Mini-Keyboard geometry (supports Gaming WASD, 60% Compact, Full TKL, Full + Numpad)
    let (kb_w, kb_h) = if config.mini_keyboard.enabled {
        mini_keyboard_size(
            config.mini_keyboard.layout,
            config.mini_keyboard.scale * ui_scale,
        )
    } else {
        (0.0, 0.0)
    };

    // 3. Measure Keystroke / Mouse-Action Pills
    let font_size = 15.0 * pill_scale;
    let pill_h = 36.0 * pill_scale;
    let pill_gap = 8.0 * pill_scale;
    let pill_pad_x = 10.0 * pill_scale;
    let key_pad_x = 8.5 * pill_scale;
    let key_h = 24.0 * pill_scale;
    let plus_w = 14.0 * pill_scale;

    let mut measured_pills: Vec<MeasuredPill> = Vec::new();
    if config.key_pills.enabled {
        for pill in &state.pills {
            if pill.opacity <= 0.01 {
                continue;
            }
            measured_pills.push(measure_pill(
                &pill.tokens,
                pill.repeat_count,
                pill.opacity,
                (1.0 - ease_out_cubic(pill.enter_t)) * 3.0 * pill_scale,
                false,
                config,
                pill_scale,
                font_size,
                pill_pad_x,
                key_pad_x,
                plus_w,
                measurer,
            ));
        }

        if config.key_pills.show_live_modifiers && state.modifiers.any() {
            measured_pills.push(measure_pill(
                &state.modifiers.active_labels(),
                1,
                0.76,
                0.0,
                true,
                config,
                pill_scale,
                font_size,
                pill_pad_x,
                key_pad_x,
                plus_w,
                measurer,
            ));
        }
    }

    let is_horizontal = matches!(
        config.key_pills.layout_direction,
        PillLayoutDirection::Horizontal
    );
    let max_pills_strip_w =
        (viewport_w - outer_margin * 2.0 - pad * 2.0 - mouse_w - 28.0 * ui_scale).max(120.0);

    if is_horizontal && !measured_pills.is_empty() {
        let mut kept_rev: Vec<MeasuredPill> = Vec::with_capacity(measured_pills.len());
        let mut acc_w = 0.0f32;
        for pill in measured_pills.into_iter().rev() {
            let needed = if kept_rev.is_empty() {
                pill.width
            } else {
                pill.width + pill_gap
            };
            if !kept_rev.is_empty() && acc_w + needed > max_pills_strip_w {
                break;
            }
            acc_w += needed;
            kept_rev.push(pill);
        }
        kept_rev.reverse();
        measured_pills = kept_rev;
    }

    let (pills_box_w, pills_box_h) = if measured_pills.is_empty() {
        (0.0, 0.0)
    } else if is_horizontal {
        let total_w: f32 = measured_pills.iter().map(|p| p.width).sum::<f32>()
            + (measured_pills.len() - 1) as f32 * pill_gap;
        (total_w, pill_h)
    } else {
        let max_w = measured_pills
            .iter()
            .map(|p| p.width)
            .fold(0.0f32, f32::max);
        let total_h =
            measured_pills.len() as f32 * pill_h + (measured_pills.len() - 1) as f32 * pill_gap;
        (max_w, total_h)
    };

    // 4. Unified active area bounding box supporting Left / Right / Top / Bottom keyboard placement!
    let show_controls = !for_obs && !config.locked_click_through && config.show_overlay_controls;
    let controls_bar_h = if show_controls { 20.0 } else { 0.0 };
    let controls_min_w = if show_controls { 154.0 } else { 0.0 };

    let gap_between = if show_mouse && !measured_pills.is_empty() {
        14.0 * ui_scale
    } else {
        0.0
    };

    let main_w = mouse_w + gap_between + pills_box_w;
    let main_h = mouse_h.max(pills_box_h);
    let has_main = show_mouse || !measured_pills.is_empty();
    let kb_gap = if config.mini_keyboard.enabled && has_main {
        14.0 * ui_scale
    } else {
        0.0
    };

    let extra_w = config.panel.extra_width_dip.clamp(0.0, 680.0);
    let (inner_w, inner_h) = if config.mini_keyboard.enabled {
        match config.mini_keyboard.placement {
            KeyboardPlacement::Top | KeyboardPlacement::Bottom => {
                (main_w.max(kb_w), main_h + kb_h + kb_gap)
            }
            KeyboardPlacement::Left | KeyboardPlacement::Right => {
                (main_w + kb_w + kb_gap, main_h.max(kb_h))
            }
        }
    } else {
        (main_w, main_h)
    };

    let content_w = inner_w.max(controls_min_w).max(mouse_w + extra_w);
    let content_h = inner_h
        + if show_controls {
            controls_bar_h + 4.0
        } else {
            0.0
        };

    if content_w <= 0.5 || content_h <= 0.5 {
        return SceneOutput {
            draw_list: list,
            layout,
        };
    }

    let max_panel_w = (viewport_w - outer_margin * 2.0).max(80.0);
    let max_panel_h = (viewport_h - outer_margin * 2.0).max(60.0);
    let target_panel_w = (content_w + pad * 2.0).min(max_panel_w);
    let target_panel_h = (content_h + pad * 2.0).min(max_panel_h);
    layout.target_panel_w = target_panel_w;
    layout.target_panel_h = target_panel_h;

    // Smooth Dynamic-Island glide on outer panel width/height!
    let panel_w = if !for_obs && state.smooth_panel_w > 1.0 {
        state.smooth_panel_w.clamp(target_panel_w.min(state.smooth_panel_w), max_panel_w)
    } else {
        target_panel_w
    };
    let panel_h = if !for_obs && state.smooth_panel_h > 1.0 {
        state.smooth_panel_h.clamp(target_panel_h.min(state.smooth_panel_h), max_panel_h)
    } else {
        target_panel_h
    };

    let panel_x = outer_margin;
    let panel_y = (viewport_h - outer_margin - panel_h).max(outer_margin);
    let panel_rect = Rect::new(panel_x, panel_y, panel_w, panel_h);
    let panel_radius = config.panel.corner_radius * ui_scale;

    layout.panel_rect = Some(panel_rect);

    // 5. Unified active area background & border
    if config.panel.enabled || hovered {
        list.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(
                panel_x - 2.0 * ui_scale,
                panel_y + 3.0 * ui_scale,
                panel_w + 4.0 * ui_scale,
                panel_h + 4.0 * ui_scale,
            ),
            radius: panel_radius + 2.0 * ui_scale,
            color: theme.shadow_color.mul_alpha(0.65),
        });

        list.push(DrawCommand::FillRoundedRect {
            rect: panel_rect,
            radius: panel_radius,
            color: theme.panel_bg,
        });

        let (border_col, border_w) = if state.paused && !for_obs {
            (
                overlay_core::config::Rgba::new(0.98, 0.72, 0.16, 0.90),
                (1.8 * ui_scale).max(1.3),
            )
        } else if hovered && show_controls {
            (theme.edit_accent.mul_alpha(0.85), (1.8 * ui_scale).max(1.3))
        } else {
            (
                theme.panel_border,
                (config.panel.border_width * ui_scale).max(0.0),
            )
        };
        if border_w > 0.1 {
            list.push(DrawCommand::StrokeRoundedRect {
                rect: panel_rect,
                radius: panel_radius,
                color: border_col,
                stroke_width: border_w,
            });
        }
    }

    // 6. On-overlay micro-controls ([⋮⋮] Move, [⌨] Shortcuts, [⌕] Zoom, [⏸] Pause, [🔓] Lock, [—] Hide bar) + grips
    if show_controls {
        let ctrl_alpha = if hovered || state.paused { 0.98 } else { 0.78 };
        let btn_h = 18.0;
        let btn_y = panel_y + (pad * 0.48).max(5.0);
        let btn_gap = 4.0;

        let hide_w = 20.0;
        let lock_w = 22.0;
        let pause_w = 22.0;
        let zoom_w = 22.0;
        let shortcuts_w = 26.0;

        let hide_x = panel_x + panel_w - pad * 0.65 - hide_w;
        let lock_x = hide_x - btn_gap - lock_w;
        let pause_x = lock_x - btn_gap - pause_w;
        let zoom_x = pause_x - btn_gap - zoom_w;
        let shortcuts_x = zoom_x - btn_gap - shortcuts_w;

        let shortcuts_rect = Rect::new(shortcuts_x, btn_y, shortcuts_w, btn_h);
        let zoom_rect = Rect::new(zoom_x, btn_y, zoom_w, btn_h);
        let pause_rect = Rect::new(pause_x, btn_y, pause_w, btn_h);
        let lock_rect = Rect::new(lock_x, btn_y, lock_w, btn_h);
        let hide_rect = Rect::new(hide_x, btn_y, hide_w, btn_h);

        layout.shortcuts_btn = Some(shortcuts_rect);
        layout.zoom_btn = Some(zoom_rect);
        layout.pause_btn = Some(pause_rect);
        layout.lock_btn = Some(lock_rect);
        layout.hide_controls_btn = Some(hide_rect);

        if state.paused {
            list.push(DrawCommand::DrawText {
                rect: Rect::new(panel_x + pad * 0.7, btn_y, 64.0, btn_h),
                text: "PAUSED".to_string(),
                font_family: config.key_pills.font_family.clone(),
                font_size: 10.5,
                bold: true,
                color: overlay_core::config::Rgba::new(0.98, 0.76, 0.22, 0.95),
                align: TextAlign::Left,
            });
        } else if config.show_metrics {
            let metric_text = format!(
                "CPS {} · KPM {}",
                state.current_cps(),
                state.current_kpm()
            );
            let mrect = Rect::new(panel_x + pad * 0.7, btn_y, 118.0, btn_h);
            list.push(DrawCommand::FillRoundedRect {
                rect: mrect,
                radius: 5.0,
                color: theme.pill_key_bg.mul_alpha(0.95),
            });
            list.push(DrawCommand::DrawText {
                rect: mrect,
                text: metric_text,
                font_family: config.key_pills.font_family.clone(),
                font_size: 10.2,
                bold: true,
                color: theme.mouse_active.mul_alpha(0.95),
                align: TextAlign::Center,
            });
        } else {
            // 6-dot Move/Drag handle visible by default so dragging the card is immediately obvious!
            let dot_col = theme.pill_text.mul_alpha(if hovered { 0.82 } else { 0.48 });
            let dx0 = panel_x + pad * 0.7;
            let dy0 = btn_y + 6.0;
            for col in 0..3 {
                for row in 0..2 {
                    list.push(DrawCommand::FillCircle {
                        cx: dx0 + col as f32 * 4.5,
                        cy: dy0 + row as f32 * 4.5,
                        radius: 1.2,
                        color: dot_col,
                    });
                }
            }
        }

        draw_micro_icon_btn(
            &mut list,
            shortcuts_rect,
            "⌨",
            &config.key_pills.font_family,
            theme,
            ctrl_alpha,
            hovered,
        );
        draw_micro_icon_btn(
            &mut list,
            zoom_rect,
            "⌕",
            &config.key_pills.font_family,
            theme,
            ctrl_alpha,
            false,
        );
        draw_micro_icon_btn(
            &mut list,
            pause_rect,
            if state.paused { "▶" } else { "⏸" },
            &config.key_pills.font_family,
            theme,
            ctrl_alpha,
            state.paused,
        );
        draw_micro_icon_btn(
            &mut list,
            lock_rect,
            "🔓",
            &config.key_pills.font_family,
            theme,
            ctrl_alpha,
            false,
        );
        draw_micro_icon_btn(
            &mut list,
            hide_rect,
            "—",
            &config.key_pills.font_family,
            theme,
            ctrl_alpha,
            false,
        );

        let edge_h = (panel_h - 46.0).max(20.0);
        let edge_rect = Rect::new(panel_x + panel_w - 8.0, panel_y + 24.0, 8.0, edge_h);
        layout.right_edge_grip = Some(edge_rect);
        let edge_col = if hovered {
            theme.edit_accent.mul_alpha(0.90)
        } else {
            theme.pill_text.mul_alpha(0.36)
        };
        let cy = edge_rect.y + edge_rect.h * 0.5;
        let ex = panel_x + panel_w - 3.0;
        list.push(DrawCommand::DrawLine {
            x1: ex,
            y1: cy - 11.0,
            x2: ex,
            y2: cy + 11.0,
            color: edge_col,
            stroke_width: 2.0,
        });

        let grip_size = 16.0;
        let grip_rect = Rect::new(
            panel_x + panel_w - grip_size - 2.0,
            panel_y + panel_h - grip_size - 2.0,
            grip_size,
            grip_size,
        );
        layout.resize_grip = Some(grip_rect);

        let grip_col = if hovered {
            theme.edit_accent.mul_alpha(0.95)
        } else {
            theme.pill_text.mul_alpha(0.52)
        };
        let gx = grip_rect.x + grip_rect.w;
        let gy = grip_rect.y + grip_rect.h;
        list.push(DrawCommand::DrawLine {
            x1: gx - 10.0,
            y1: gy - 2.0,
            x2: gx - 2.0,
            y2: gy - 10.0,
            color: grip_col,
            stroke_width: 1.5,
        });
        list.push(DrawCommand::DrawLine {
            x1: gx - 5.5,
            y1: gy - 2.0,
            x2: gx - 2.0,
            y2: gy - 5.5,
            color: grip_col,
            stroke_width: 1.5,
        });
    }

    // 7. Compute exact (x, y) placement for Keyboard vs. Main (Mouse + Pills) based on L / R / T / B!
    let inner_left = panel_x + pad;
    let inner_bottom_y = panel_y + panel_h - pad;

    let (main_origin_x, main_bottom_y, kb_origin) = if config.mini_keyboard.enabled {
        match config.mini_keyboard.placement {
            KeyboardPlacement::Top => {
                let kb_y = inner_bottom_y - main_h - kb_gap - kb_h;
                (inner_left, inner_bottom_y, Some((inner_left, kb_y)))
            }
            KeyboardPlacement::Bottom => {
                let kb_y = inner_bottom_y - kb_h;
                let mb_y = kb_y - kb_gap;
                (inner_left, mb_y, Some((inner_left, kb_y)))
            }
            KeyboardPlacement::Left => {
                let kb_y = inner_bottom_y - kb_h;
                (inner_left + kb_w + kb_gap, inner_bottom_y, Some((inner_left, kb_y)))
            }
            KeyboardPlacement::Right => {
                let kb_x = inner_left + main_w + kb_gap;
                let kb_y = inner_bottom_y - kb_h;
                (inner_left, inner_bottom_y, Some((kb_x, kb_y)))
            }
        }
    } else {
        (inner_left, inner_bottom_y, None)
    };

    if let Some((kx, ky)) = kb_origin {
        draw_mini_keyboard(
            &mut list,
            state,
            config,
            &theme,
            kx,
            ky,
            config.mini_keyboard.scale * ui_scale,
        );
    }

    // 8. Mouse Widget
    let mouse_x = main_origin_x;
    let mouse_y = main_bottom_y - mouse_h;

    if show_mouse {
        match &config.mouse_widget.style {
            MouseStyle::BlenderMinimal => draw_blender_mouse(
                &mut list, state, config, &theme, mouse_x, mouse_y, mouse_w, mouse_h, mouse_scale,
                0.45, false,
            ),
            MouseStyle::BlenderSoft => draw_blender_mouse(
                &mut list, state, config, &theme, mouse_x, mouse_y, mouse_w, mouse_h, mouse_scale,
                0.50, false,
            ),
            MouseStyle::MinimalWire => draw_blender_mouse(
                &mut list, state, config, &theme, mouse_x, mouse_y, mouse_w, mouse_h, mouse_scale,
                0.45, true,
            ),
            MouseStyle::GamingMouse => draw_gaming_mouse(
                &mut list, state, &theme, mouse_x, mouse_y, mouse_w, mouse_h, mouse_scale,
            ),
            MouseStyle::CadProMouse => draw_cad_pro_mouse(
                &mut list, state, &theme, mouse_x, mouse_y, mouse_w, mouse_h, mouse_scale,
            ),
            MouseStyle::CompactModern => draw_compact_modern_mouse(
                &mut list, state, &theme, mouse_x, mouse_y, mouse_w, mouse_h, mouse_scale,
            ),
            MouseStyle::ClassicSprites => {
                draw_sprite_mouse(&mut list, state, "classic-mouse", mouse_x, mouse_y, mouse_w);
            }
            MouseStyle::CustomSkin { skin_id } => {
                draw_sprite_mouse(&mut list, state, skin_id, mouse_x, mouse_y, mouse_w);
            }
        }
    }

    // 9. Keystroke / Mouse Action Pills
    let pills_x = mouse_x + mouse_w + gap_between;
    if is_horizontal {
        let row_y = if show_mouse {
            mouse_y + (mouse_h - pill_h) * 0.5
        } else {
            main_bottom_y - pill_h
        };
        let mut cur_x = pills_x;
        for entry in &measured_pills {
            draw_single_pill(
                &mut list,
                entry,
                cur_x + entry.slide_offset,
                row_y,
                pill_h,
                key_h,
                pill_pad_x,
                plus_w,
                font_size,
                pill_scale,
                config,
                &theme,
            );
            cur_x += entry.width + pill_gap;
        }
    } else {
        for (idx_from_newest, entry) in measured_pills.iter().rev().enumerate() {
            let stack_offset = idx_from_newest as f32 * (pill_h + pill_gap);
            let y = main_bottom_y - pill_h - stack_offset + entry.slide_offset;
            draw_single_pill(
                &mut list,
                entry,
                pills_x,
                y,
                pill_h,
                key_h,
                pill_pad_x,
                plus_w,
                font_size,
                pill_scale,
                config,
                &theme,
            );
        }
    }

    // 10. Transient status toast (hidden from OBS!)
    if !for_obs {
        if let Some(ref toast) = state.toast {
            let remain = (toast.duration - toast.age).max(0.0);
            let alpha = (remain / 0.35).min(1.0) * (toast.age / 0.12).min(1.0);
            if alpha > 0.02 {
                let (tw, _) =
                    measurer.measure_text(&toast.text, &config.key_pills.font_family, 12.5, true);
                let toast_w = (tw + 22.0).min(viewport_w - outer_margin * 2.0);
                let toast_h = 26.0;
                let tx = panel_x;
                let ty = (panel_y - toast_h - 8.0).max(4.0);
                let trect = Rect::new(tx, ty, toast_w, toast_h);
                list.push(DrawCommand::FillRoundedRect {
                    rect: trect,
                    radius: 8.0,
                    color: theme.panel_bg.mul_alpha(alpha * 0.96),
                });
                list.push(DrawCommand::StrokeRoundedRect {
                    rect: trect,
                    radius: 8.0,
                    color: theme.edit_accent.mul_alpha(alpha * 0.85),
                    stroke_width: 1.2,
                });
                list.push(DrawCommand::DrawText {
                    rect: trect,
                    text: toast.text.clone(),
                    font_family: config.key_pills.font_family.clone(),
                    font_size: 12.5,
                    bold: true,
                    color: theme.pill_text.mul_alpha(alpha),
                    align: TextAlign::Center,
                });
            }
        }
    }

    SceneOutput {
        draw_list: list,
        layout,
    }
}

fn draw_micro_icon_btn(
    list: &mut DrawList,
    rect: Rect,
    glyph: &str,
    font_family: &str,
    theme: ThemeTokens,
    alpha: f32,
    accent: bool,
) {
    let bg = if accent {
        theme.edit_accent.mul_alpha(alpha * 0.24)
    } else {
        theme.pill_key_bg.mul_alpha(alpha)
    };
    let border = if accent {
        theme.edit_accent.mul_alpha(alpha * 0.85)
    } else {
        theme.pill_key_border.mul_alpha(alpha * 0.8)
    };
    list.push(DrawCommand::FillRoundedRect {
        rect,
        radius: 5.0,
        color: bg,
    });
    list.push(DrawCommand::StrokeRoundedRect {
        rect,
        radius: 5.0,
        color: border,
        stroke_width: 0.9,
    });
    list.push(DrawCommand::DrawText {
        rect,
        text: glyph.to_string(),
        font_family: font_family.to_string(),
        font_size: 11.0,
        bold: true,
        color: theme.pill_text.mul_alpha(alpha),
        align: TextAlign::Center,
    });
}

#[allow(clippy::too_many_arguments)]
fn draw_single_pill(
    list: &mut DrawList,
    entry: &MeasuredPill,
    x: f32,
    y: f32,
    pill_h: f32,
    key_h: f32,
    pill_pad_x: f32,
    plus_w: f32,
    font_size: f32,
    pill_scale: f32,
    config: &AppConfig,
    theme: &ThemeTokens,
) {
    let w = entry.width;
    let h = pill_h;
    let pill_rect = Rect::new(x, y, w, h);
    let a = entry.opacity;

    let bg = if entry.is_preview {
        theme.pill_bg.mul_alpha(a * 0.78)
    } else {
        theme.pill_bg.mul_alpha(a)
    };
    list.push(DrawCommand::FillRoundedRect {
        rect: pill_rect,
        radius: theme.pill_radius * pill_scale,
        color: bg,
    });
    list.push(DrawCommand::StrokeRoundedRect {
        rect: pill_rect,
        radius: theme.pill_radius * pill_scale,
        color: theme.pill_border.mul_alpha(a),
        stroke_width: (1.1 * pill_scale).max(1.0),
    });

    let mut cursor_x = x + pill_pad_x;
    let badge_y = y + (h - key_h) * 0.5;

    for (i, tok) in entry.tokens.iter().enumerate() {
        let bw = entry.token_widths[i];
        let krect = Rect::new(cursor_x, badge_y, bw, key_h);

        list.push(DrawCommand::FillRoundedRect {
            rect: krect,
            radius: theme.key_radius * pill_scale,
            color: theme.pill_key_bg.mul_alpha(a),
        });
        list.push(DrawCommand::StrokeRoundedRect {
            rect: krect,
            radius: theme.key_radius * pill_scale,
            color: theme.pill_key_border.mul_alpha(a),
            stroke_width: (1.0 * pill_scale).max(0.8),
        });
        list.push(DrawCommand::DrawText {
            rect: krect,
            text: tok.clone(),
            font_family: config.key_pills.font_family.clone(),
            font_size,
            bold: true,
            color: theme.pill_text.mul_alpha(a),
            align: TextAlign::Center,
        });

        cursor_x += bw;
        if i + 1 < entry.tokens.len() {
            list.push(DrawCommand::DrawText {
                rect: Rect::new(cursor_x, badge_y, plus_w, key_h),
                text: "+".to_string(),
                font_family: config.key_pills.font_family.clone(),
                font_size: font_size * 0.88,
                bold: false,
                color: theme.pill_plus_text.mul_alpha(a),
                align: TextAlign::Center,
            });
            cursor_x += plus_w;
        }
    }

    if let Some(ref lbl) = entry.repeat_label {
        cursor_x += 8.0 * pill_scale;
        let rrect = Rect::new(
            cursor_x,
            badge_y + 1.0 * pill_scale,
            entry.repeat_badge_w,
            key_h - 2.0 * pill_scale,
        );
        list.push(DrawCommand::FillRoundedRect {
            rect: rrect,
            radius: (key_h - 2.0 * pill_scale) * 0.5,
            color: theme.pill_repeat_bg.mul_alpha(a),
        });
        list.push(DrawCommand::DrawText {
            rect: rrect,
            text: lbl.clone(),
            font_family: config.key_pills.font_family.clone(),
            font_size: font_size * 0.84,
            bold: true,
            color: theme.pill_repeat_text.mul_alpha(a),
            align: TextAlign::Center,
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn measure_pill(
    tokens: &[String],
    repeat_count: u32,
    opacity: f32,
    slide_offset: f32,
    is_preview: bool,
    config: &AppConfig,
    s: f32,
    font_size: f32,
    pad_x: f32,
    key_pad_x: f32,
    plus_w: f32,
    measurer: &dyn TextMeasurer,
) -> MeasuredPill {
    let mut token_widths = Vec::with_capacity(tokens.len());
    let mut width = pad_x * 2.0;

    for (i, tok) in tokens.iter().enumerate() {
        let (tw, _) = measurer.measure_text(tok, &config.key_pills.font_family, font_size, true);
        let bw = (tw + key_pad_x * 2.0).max(26.0 * s);
        token_widths.push(bw);
        width += bw;
        if i + 1 < tokens.len() {
            width += plus_w;
        }
    }

    let repeat_label = if repeat_count > 1 {
        Some(format!("×{}", repeat_count))
    } else {
        None
    };

    let repeat_badge_w = if let Some(ref lbl) = repeat_label {
        let (rw, _) =
            measurer.measure_text(lbl, &config.key_pills.font_family, font_size * 0.85, true);
        let bw = (rw + 12.0 * s).max(24.0 * s);
        width += 8.0 * s + bw;
        bw
    } else {
        0.0
    };

    MeasuredPill {
        tokens: tokens.to_vec(),
        token_widths,
        repeat_label,
        repeat_badge_w,
        width,
        opacity,
        slide_offset,
        is_preview,
    }
}

/// Shared scroll-wheel renderer for consistent, crystal-clear MMB + scroll feedback.
fn draw_scroll_wheel(
    list: &mut DrawList,
    state: &OverlayState,
    theme: &ThemeTokens,
    wheel_rect: Rect,
    s: f32,
    wire_only: bool,
    grooves: bool,
) {
    let wheel_radius = wheel_rect.w * 0.5;

    if state.mouse.middle.glow > 0.005 {
        let halo_pad = 3.0 * s;
        list.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(
                wheel_rect.x - halo_pad,
                wheel_rect.y - halo_pad,
                wheel_rect.w + halo_pad * 2.0,
                wheel_rect.h + halo_pad * 2.0,
            ),
            radius: wheel_radius + halo_pad,
            color: theme.mouse_active.mul_alpha(state.mouse.middle.glow * 0.38),
        });
    }

    list.push(DrawCommand::PushRoundedClip {
        rect: wheel_rect,
        radius: wheel_radius,
    });
    if !wire_only {
        list.push(DrawCommand::FillRect {
            rect: wheel_rect,
            color: theme.mouse_wheel_bg,
        });
    }

    if state.mouse.middle.glow > 0.005 {
        list.push(DrawCommand::FillRect {
            rect: wheel_rect,
            color: theme.mouse_active.mul_alpha(state.mouse.middle.glow),
        });
    } else {
        if state.mouse.scroll_up_impulse > 0.008 {
            list.push(DrawCommand::FillRect {
                rect: Rect::new(wheel_rect.x, wheel_rect.y, wheel_rect.w, wheel_rect.h * 0.52),
                color: theme
                    .mouse_scroll_accent
                    .mul_alpha(state.mouse.scroll_up_impulse),
            });
        }
        if state.mouse.scroll_down_impulse > 0.008 {
            list.push(DrawCommand::FillRect {
                rect: Rect::new(
                    wheel_rect.x,
                    wheel_rect.y + wheel_rect.h * 0.48,
                    wheel_rect.w,
                    wheel_rect.h * 0.52,
                ),
                color: theme
                    .mouse_scroll_accent
                    .mul_alpha(state.mouse.scroll_down_impulse),
            });
        }
    }

    if grooves {
        let notch_col = theme.mouse_stroke.mul_alpha(0.32);
        for i in 1..4 {
            let gy = wheel_rect.y + wheel_rect.h * (i as f32 / 4.0);
            list.push(DrawCommand::DrawLine {
                x1: wheel_rect.x + 2.0 * s,
                y1: gy,
                x2: wheel_rect.x + wheel_rect.w - 2.0 * s,
                y2: gy,
                color: notch_col,
                stroke_width: (0.9 * s).max(0.75),
            });
        }
    }

    list.push(DrawCommand::PopClip);

    let wheel_stroke_col = if state.mouse.middle.glow > 0.05 {
        theme.mouse_stroke
    } else {
        theme.mouse_stroke.mul_alpha(0.92)
    };
    list.push(DrawCommand::StrokeRoundedRect {
        rect: wheel_rect,
        radius: wheel_radius,
        color: wheel_stroke_col,
        stroke_width: (if state.mouse.middle.glow > 0.05 {
            2.0
        } else {
            1.5
        } * s)
            .max(1.0),
    });
}

#[allow(clippy::too_many_arguments)]
fn draw_blender_mouse(
    list: &mut DrawList,
    state: &OverlayState,
    config: &AppConfig,
    theme: &ThemeTokens,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    s: f32,
    radius_ratio: f32,
    wire_only: bool,
) {
    let radius = w * radius_ratio;
    let body = Rect::new(x, y, w, h);

    if config.mouse_widget.show_side_buttons {
        let side_w = 4.5 * s;
        let side_h = 13.0 * s;
        let side_x = x - side_w - 2.5 * s;

        if state.mouse.side2.glow > 0.005 {
            list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(side_x, y + h * 0.40, side_w, side_h),
                radius: side_w * 0.5,
                color: theme.mouse_active.mul_alpha(state.mouse.side2.glow),
            });
        }
        if state.mouse.side1.glow > 0.005 {
            list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(side_x, y + h * 0.59, side_w, side_h),
                radius: side_w * 0.5,
                color: theme.mouse_active.mul_alpha(state.mouse.side1.glow),
            });
        }
    }

    let split_y = y + h * 0.44;
    let mid_x = x + w * 0.5;

    list.push(DrawCommand::PushRoundedClip { rect: body, radius });
    if !wire_only {
        list.push(DrawCommand::FillRect {
            rect: body,
            color: theme.mouse_bg,
        });
    }
    if state.mouse.left.glow > 0.005 {
        list.push(DrawCommand::FillRect {
            rect: Rect::new(x, y, w * 0.5, split_y - y),
            color: theme.mouse_active.mul_alpha(state.mouse.left.glow),
        });
    }
    if state.mouse.right.glow > 0.005 {
        list.push(DrawCommand::FillRect {
            rect: Rect::new(mid_x, y, w * 0.5, split_y - y),
            color: theme.mouse_active.mul_alpha(state.mouse.right.glow),
        });
    }

    let seam_w = (theme.stroke_width * 0.72 * s).max(1.0);
    list.push(DrawCommand::DrawLine {
        x1: x,
        y1: split_y,
        x2: x + w,
        y2: split_y,
        color: theme.mouse_divider,
        stroke_width: seam_w,
    });
    list.push(DrawCommand::DrawLine {
        x1: mid_x,
        y1: y,
        x2: mid_x,
        y2: split_y,
        color: theme.mouse_divider,
        stroke_width: seam_w,
    });
    list.push(DrawCommand::PopClip);

    let wheel_w = w * 0.24;
    let wheel_h = h * 0.26;
    draw_scroll_wheel(
        list,
        state,
        theme,
        Rect::new(mid_x - wheel_w * 0.5, y + h * 0.13, wheel_w, wheel_h),
        s,
        wire_only,
        false,
    );

    list.push(DrawCommand::StrokeRoundedRect {
        rect: body,
        radius,
        color: theme.mouse_stroke,
        stroke_width: (if wire_only {
            theme.stroke_width * 0.85
        } else {
            theme.stroke_width
        }) * s,
    });
}

/// Sculpted Gaming Mouse template: bold split triggers, always-contoured side thumb buttons,
/// glowing flank RGB accent strips, grooved DPI scroll wheel, and subtle rear chevron emblem!
#[allow(clippy::too_many_arguments)]
fn draw_gaming_mouse(
    list: &mut DrawList,
    state: &OverlayState,
    theme: &ThemeTokens,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    s: f32,
) {
    let body_x = x + 4.0 * s;
    let body_w = w - 6.0 * s;
    let radius = body_w * 0.34;
    let body = Rect::new(body_x, y, body_w, h);
    let mid_x = body_x + body_w * 0.5;
    let split_y = y + h * 0.43;

    // Prominent sculpted thumb buttons on left flank (always visible subtly, blazing on press!)
    let btn_w = 5.5 * s;
    let btn_h = 14.5 * s;
    let bx = body_x - btn_w + 1.0 * s;
    for (by, glow) in [
        (y + h * 0.36, state.mouse.side2.glow),
        (y + h * 0.57, state.mouse.side1.glow),
    ] {
        let r = Rect::new(bx, by, btn_w, btn_h);
        list.push(DrawCommand::FillRoundedRect {
            rect: r,
            radius: 2.5 * s,
            color: if glow > 0.01 {
                theme.mouse_active.mul_alpha(glow)
            } else {
                theme.mouse_bg
            },
        });
        list.push(DrawCommand::StrokeRoundedRect {
            rect: r,
            radius: 2.5 * s,
            color: theme.mouse_stroke.mul_alpha(if glow > 0.01 { 1.0 } else { 0.65 }),
            stroke_width: (1.2 * s).max(0.9),
        });
    }

    // Main sculpted shell
    list.push(DrawCommand::PushRoundedClip { rect: body, radius });
    list.push(DrawCommand::FillRect {
        rect: body,
        color: theme.mouse_bg,
    });

    if state.mouse.left.glow > 0.005 {
        list.push(DrawCommand::FillRect {
            rect: Rect::new(body_x, y, body_w * 0.5, split_y - y),
            color: theme.mouse_active.mul_alpha(state.mouse.left.glow),
        });
    }
    if state.mouse.right.glow > 0.005 {
        list.push(DrawCommand::FillRect {
            rect: Rect::new(mid_x, y, body_w * 0.5, split_y - y),
            color: theme.mouse_active.mul_alpha(state.mouse.right.glow),
        });
    }

    // Angled V-seam for aggressive gaming paddle look
    let seam_w = (theme.stroke_width * 0.78 * s).max(1.1);
    list.push(DrawCommand::DrawLine {
        x1: body_x,
        y1: split_y - 3.5 * s,
        x2: mid_x,
        y2: split_y + 2.5 * s,
        color: theme.mouse_divider,
        stroke_width: seam_w,
    });
    list.push(DrawCommand::DrawLine {
        x1: mid_x,
        y1: split_y + 2.5 * s,
        x2: body_x + body_w,
        y2: split_y - 3.5 * s,
        color: theme.mouse_divider,
        stroke_width: seam_w,
    });
    list.push(DrawCommand::DrawLine {
        x1: mid_x,
        y1: y,
        x2: mid_x,
        y2: split_y + 2.5 * s,
        color: theme.mouse_divider,
        stroke_width: seam_w,
    });

    // Flank accent light strips (subtle RGB-style rim glow along lower sides)
    let strip_col = theme.mouse_active.mul_alpha(0.58);
    list.push(DrawCommand::DrawLine {
        x1: body_x + 3.2 * s,
        y1: y + h * 0.62,
        x2: body_x + 3.2 * s,
        y2: y + h * 0.85,
        color: strip_col,
        stroke_width: (2.0 * s).max(1.2),
    });
    list.push(DrawCommand::DrawLine {
        x1: body_x + body_w - 3.2 * s,
        y1: y + h * 0.62,
        x2: body_x + body_w - 3.2 * s,
        y2: y + h * 0.85,
        color: strip_col,
        stroke_width: (2.0 * s).max(1.2),
    });

    // Sleek glowing rear chevron emblem + tiny DPI indicator dot
    list.push(DrawCommand::FillCircle {
        cx: mid_x,
        cy: split_y + 8.5 * s,
        radius: 2.0 * s,
        color: theme.mouse_active.mul_alpha(0.85),
    });
    list.push(DrawCommand::DrawChevron {
        cx: mid_x,
        cy: y + h * 0.74,
        width: 13.0 * s,
        height: 6.0 * s,
        up: true,
        color: theme.mouse_active.mul_alpha(0.72),
        stroke_width: (1.8 * s).max(1.1),
    });
    list.push(DrawCommand::PopClip);

    // Grooved gaming scroll wheel
    let wheel_w = body_w * 0.25;
    let wheel_h = h * 0.25;
    draw_scroll_wheel(
        list,
        state,
        theme,
        Rect::new(mid_x - wheel_w * 0.5, y + h * 0.12, wheel_w, wheel_h),
        s,
        false,
        true,
    );

    list.push(DrawCommand::StrokeRoundedRect {
        rect: body,
        radius,
        color: theme.mouse_stroke,
        stroke_width: theme.stroke_width * s,
    });
}

/// Ergonomic CAD / Productivity Pro Mouse (MX Master inspired): wide sculpted body,
/// integrated left thumb-rest wing, side thumb-wheel bar, and precision scroll wheel!
#[allow(clippy::too_many_arguments)]
fn draw_cad_pro_mouse(
    list: &mut DrawList,
    state: &OverlayState,
    theme: &ThemeTokens,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    s: f32,
) {
    let wing_w = 8.0 * s;
    let body_x = x + wing_w * 0.65;
    let body_w = w - wing_w * 0.65;
    let radius = body_w * 0.44;
    let body = Rect::new(body_x, y, body_w, h);
    let mid_x = body_x + body_w * 0.5;
    let split_y = y + h * 0.45;

    // Ergonomic left thumb-rest wing
    let wing_rect = Rect::new(x, y + h * 0.34, wing_w + 6.0 * s, h * 0.44);
    list.push(DrawCommand::FillRoundedRect {
        rect: wing_rect,
        radius: 7.0 * s,
        color: theme.mouse_bg,
    });
    list.push(DrawCommand::StrokeRoundedRect {
        rect: wing_rect,
        radius: 7.0 * s,
        color: theme.mouse_stroke.mul_alpha(0.75),
        stroke_width: (1.4 * s).max(1.0),
    });

    // Side thumb-buttons / horizontal wheel bar on left edge
    let side_bar = Rect::new(x + 2.5 * s, y + h * 0.40, 4.0 * s, h * 0.14);
    list.push(DrawCommand::FillRoundedRect {
        rect: side_bar,
        radius: 2.0 * s,
        color: if state.mouse.side2.glow > 0.01 {
            theme.mouse_active.mul_alpha(state.mouse.side2.glow)
        } else {
            theme.mouse_divider
        },
    });
    let side_bar2 = Rect::new(x + 2.5 * s, y + h * 0.57, 4.0 * s, h * 0.14);
    list.push(DrawCommand::FillRoundedRect {
        rect: side_bar2,
        radius: 2.0 * s,
        color: if state.mouse.side1.glow > 0.01 {
            theme.mouse_active.mul_alpha(state.mouse.side1.glow)
        } else {
            theme.mouse_divider
        },
    });

    // Main ergonomic body
    list.push(DrawCommand::PushRoundedClip { rect: body, radius });
    list.push(DrawCommand::FillRect {
        rect: body,
        color: theme.mouse_bg,
    });
    if state.mouse.left.glow > 0.005 {
        list.push(DrawCommand::FillRect {
            rect: Rect::new(body_x, y, body_w * 0.5, split_y - y),
            color: theme.mouse_active.mul_alpha(state.mouse.left.glow),
        });
    }
    if state.mouse.right.glow > 0.005 {
        list.push(DrawCommand::FillRect {
            rect: Rect::new(mid_x, y, body_w * 0.5, split_y - y),
            color: theme.mouse_active.mul_alpha(state.mouse.right.glow),
        });
    }

    let seam_w = (theme.stroke_width * 0.72 * s).max(1.0);
    list.push(DrawCommand::DrawLine {
        x1: body_x,
        y1: split_y,
        x2: body_x + body_w,
        y2: split_y,
        color: theme.mouse_divider,
        stroke_width: seam_w,
    });
    list.push(DrawCommand::DrawLine {
        x1: mid_x,
        y1: y,
        x2: mid_x,
        y2: split_y,
        color: theme.mouse_divider,
        stroke_width: seam_w,
    });
    list.push(DrawCommand::PopClip);

    let wheel_w = body_w * 0.23;
    let wheel_h = h * 0.25;
    draw_scroll_wheel(
        list,
        state,
        theme,
        Rect::new(mid_x - wheel_w * 0.5, y + h * 0.13, wheel_w, wheel_h),
        s,
        false,
        true,
    );

    list.push(DrawCommand::StrokeRoundedRect {
        rect: body,
        radius,
        color: theme.mouse_stroke,
        stroke_width: theme.stroke_width * s,
    });
}

/// Ultra-clean Compact Modern (Apple / Magic-inspired) squircle mouse with hairline divider
/// and minimal touch scroll strip!
#[allow(clippy::too_many_arguments)]
fn draw_compact_modern_mouse(
    list: &mut DrawList,
    state: &OverlayState,
    theme: &ThemeTokens,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    s: f32,
) {
    let radius = w * 0.36;
    let body = Rect::new(x, y, w, h);
    let mid_x = x + w * 0.5;
    let split_y = y + h * 0.42;

    list.push(DrawCommand::PushRoundedClip { rect: body, radius });
    list.push(DrawCommand::FillRect {
        rect: body,
        color: theme.mouse_bg,
    });
    if state.mouse.left.glow > 0.005 {
        list.push(DrawCommand::FillRect {
            rect: Rect::new(x, y, w * 0.5, split_y - y),
            color: theme.mouse_active.mul_alpha(state.mouse.left.glow),
        });
    }
    if state.mouse.right.glow > 0.005 {
        list.push(DrawCommand::FillRect {
            rect: Rect::new(mid_x, y, w * 0.5, split_y - y),
            color: theme.mouse_active.mul_alpha(state.mouse.right.glow),
        });
    }
    // Hairline subtle divider
    list.push(DrawCommand::DrawLine {
        x1: mid_x,
        y1: y + 4.0 * s,
        x2: mid_x,
        y2: split_y - 2.0 * s,
        color: theme.mouse_divider.mul_alpha(0.6),
        stroke_width: (1.0 * s).max(0.8),
    });
    list.push(DrawCommand::PopClip);

    // Slim touch-scroll bar
    let wheel_w = w * 0.14;
    let wheel_h = h * 0.24;
    draw_scroll_wheel(
        list,
        state,
        theme,
        Rect::new(mid_x - wheel_w * 0.5, y + h * 0.14, wheel_w, wheel_h),
        s,
        false,
        false,
    );

    list.push(DrawCommand::StrokeRoundedRect {
        rect: body,
        radius,
        color: theme.mouse_stroke.mul_alpha(0.92),
        stroke_width: (theme.stroke_width * 0.9 * s).max(1.2),
    });
}

fn draw_sprite_mouse(
    list: &mut DrawList,
    state: &OverlayState,
    skin_id: &str,
    x: f32,
    y: f32,
    size: f32,
) {
    let key = LoadedSkin::resolve_state_sprite_key(
        state.mouse.left.glow > 0.05,
        state.mouse.middle.glow > 0.05,
        state.mouse.right.glow > 0.05,
        state.mouse.scroll_up_impulse > 0.05,
        state.mouse.scroll_down_impulse > 0.05,
    );

    list.push(DrawCommand::DrawSprite {
        rect: Rect::new(x, y, size, size),
        skin_id: skin_id.to_string(),
        sprite_key: key.to_string(),
        opacity: 1.0,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::ApproxTextMeasurer;
    use overlay_core::input::{InputEvent, KeyEventInfo, MouseButton};

    #[test]
    fn renders_all_mouse_templates_and_sideways_width_stretch() {
        let mut st = OverlayState::new();
        let base_cfg = AppConfig::default();
        st.handle_event(InputEvent::MouseDown(MouseButton::Left), &base_cfg);
        st.handle_event(
            InputEvent::KeyDown(KeyEventInfo {
                vk: 0x47,
                label: "G".into(),
                modifier: None,
            }),
            &base_cfg,
        );
        st.tick(0.05, &base_cfg);

        for style in [
            MouseStyle::BlenderMinimal,
            MouseStyle::BlenderSoft,
            MouseStyle::MinimalWire,
            MouseStyle::GamingMouse,
            MouseStyle::CadProMouse,
            MouseStyle::CompactModern,
        ] {
            let mut cfg = AppConfig::default();
            cfg.mouse_widget.style = style;
            let narrow = build_scene(&st, &cfg, 900.0, 210.0, false, false, &ApproxTextMeasurer);
            cfg.panel.extra_width_dip = 220.0;
            let wide = build_scene(&st, &cfg, 900.0, 210.0, false, false, &ApproxTextMeasurer);
            assert!(narrow.layout.panel_rect.is_some());
            assert!(wide.layout.panel_rect.unwrap().w > narrow.layout.panel_rect.unwrap().w);
            assert!(wide.layout.right_edge_grip.is_some());
            assert!(wide.layout.resize_grip.is_some());
            assert!(wide.layout.shortcuts_btn.is_some());
            assert!(wide.layout.hide_controls_btn.is_some());
        }

        // Hiding on-screen controls hides buttons & grips while keeping the card draggable
        let mut hidden_cfg = AppConfig::default();
        hidden_cfg.show_overlay_controls = false;
        let clean = build_scene(&st, &hidden_cfg, 900.0, 210.0, false, false, &ApproxTextMeasurer);
        assert!(clean.layout.panel_rect.is_some());
        assert!(clean.layout.shortcuts_btn.is_none());
        assert!(clean.layout.hide_controls_btn.is_none());
        assert!(clean.layout.resize_grip.is_none());
        assert!(clean.layout.right_edge_grip.is_none());
    }
}
