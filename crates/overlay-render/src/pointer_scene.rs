use crate::draw::{DrawCommand, DrawList, Rect};
use overlay_core::config::{CustomCursorStyle, PointerProfile};
use overlay_core::input::MouseButton;
use overlay_core::state::{ease_out_cubic, OverlayState};

/// Builds the GPU draw commands for the active Pointer Profile (spotlight mask, motion trail,
/// halo ring, per-button click ripples, and custom high-contrast cursor overlay).
/// `origin_x_dip` / `origin_y_dip` are the window's top-left coordinates in screen DIPs.
pub fn build_pointer_scene(
    state: &OverlayState,
    profile: &PointerProfile,
    origin_x_dip: f32,
    origin_y_dip: f32,
    viewport_w_dip: f32,
    viewport_h_dip: f32,
    dpi_scale: f32,
) -> DrawList {
    let mut list = DrawList::default();
    if !profile.enabled {
        return list;
    }

    let inv_scale = 1.0 / dpi_scale.max(1.0);
    let cx = state.mouse.cursor_x as f32 * inv_scale - origin_x_dip;
    let cy = state.mouse.cursor_y as f32 * inv_scale - origin_y_dip;

    // 1. Optional presentation spotlight mask (dims screen outside the cursor circle)
    if profile.spotlight_enabled {
        list.push(DrawCommand::FillSpotlightMask {
            bounds: Rect::new(0.0, 0.0, viewport_w_dip, viewport_h_dip),
            cx,
            cy,
            hole_radius: profile.spotlight_radius.max(30.0),
            dim_color: overlay_core::config::Rgba::new(
                0.0,
                0.0,
                0.0,
                profile.spotlight_dim_alpha.clamp(0.1, 0.85),
            ),
        });
    }

    // 2. Smooth fading motion trail
    if profile.trail_enabled && state.trail.len() >= 2 {
        let len = state.trail.len();
        for i in 1..len {
            let p0 = state.trail[i - 1];
            let p1 = state.trail[i];
            let life = (1.0 - p1.age / 0.24).clamp(0.0, 1.0);
            let frac = i as f32 / len as f32;
            let alpha = life * frac;
            if alpha <= 0.02 {
                continue;
            }
            list.push(DrawCommand::DrawLine {
                x1: p0.x * inv_scale - origin_x_dip,
                y1: p0.y * inv_scale - origin_y_dip,
                x2: p1.x * inv_scale - origin_x_dip,
                y2: p1.y * inv_scale - origin_y_dip,
                color: profile.trail_color.mul_alpha(alpha),
                stroke_width: (1.5 + frac * 5.0).max(1.2),
            });
        }
    }

    // 3. Per-button click ripples
    if profile.ripples_enabled {
        for r in &state.ripples {
            let t = (r.age / r.duration).clamp(0.0, 1.0);
            let eased = ease_out_cubic(t);
            let radius = 6.0 + eased * profile.ripple_max_radius;
            let alpha = (1.0 - t) * (1.0 - t);
            let col = match r.button {
                MouseButton::Left => profile.ripple_lmb_color,
                MouseButton::Right => profile.ripple_rmb_color,
                MouseButton::Middle => profile.ripple_mmb_color,
                MouseButton::Side1 | MouseButton::Side2 => profile.ripple_lmb_color,
            };
            let rx = r.x * inv_scale - origin_x_dip;
            let ry = r.y * inv_scale - origin_y_dip;
            list.push(DrawCommand::FillCircle {
                cx: rx,
                cy: ry,
                radius,
                color: col.mul_alpha(alpha * 0.22),
            });
            list.push(DrawCommand::StrokeCircle {
                cx: rx,
                cy: ry,
                radius,
                color: col.mul_alpha(alpha),
                stroke_width: (2.6 * (1.0 - t * 0.5)).max(1.2),
            });
        }
    }

    // 4. Cursor halo / focus ring
    if profile.halo_enabled {
        if profile.halo_fill.a > 0.005 {
            list.push(DrawCommand::FillCircle {
                cx,
                cy,
                radius: profile.halo_radius,
                color: profile.halo_fill,
            });
        }
        list.push(DrawCommand::StrokeCircle {
            cx,
            cy,
            radius: profile.halo_radius,
            color: profile.halo_color,
            stroke_width: profile.halo_thickness.max(1.0),
        });
    }

    // 5. Custom / high-contrast cursor overlay
    match profile.cursor_style {
        CustomCursorStyle::None => {}
        CustomCursorStyle::HighContrastRing => {
            list.push(DrawCommand::StrokeCircle {
                cx,
                cy,
                radius: profile.cursor_size * 0.5,
                color: overlay_core::config::Rgba::new(0.0, 0.0, 0.0, 0.85),
                stroke_width: 4.5,
            });
            list.push(DrawCommand::StrokeCircle {
                cx,
                cy,
                radius: profile.cursor_size * 0.5,
                color: profile.cursor_color,
                stroke_width: 2.2,
            });
        }
        CustomCursorStyle::Crosshair => {
            let arm = profile.cursor_size * 0.65;
            let gap = 4.0;
            let w = 2.0;
            list.push(DrawCommand::DrawLine {
                x1: cx - arm,
                y1: cy,
                x2: cx - gap,
                y2: cy,
                color: profile.cursor_color,
                stroke_width: w,
            });
            list.push(DrawCommand::DrawLine {
                x1: cx + gap,
                y1: cy,
                x2: cx + arm,
                y2: cy,
                color: profile.cursor_color,
                stroke_width: w,
            });
            list.push(DrawCommand::DrawLine {
                x1: cx,
                y1: cy - arm,
                x2: cx,
                y2: cy - gap,
                color: profile.cursor_color,
                stroke_width: w,
            });
            list.push(DrawCommand::DrawLine {
                x1: cx,
                y1: cy + gap,
                x2: cx,
                y2: cy + arm,
                color: profile.cursor_color,
                stroke_width: w,
            });
            list.push(DrawCommand::FillCircle {
                cx,
                cy,
                radius: 2.2,
                color: profile.cursor_color,
            });
        }
        CustomCursorStyle::DotPointer => {
            list.push(DrawCommand::FillCircle {
                cx,
                cy,
                radius: profile.cursor_size * 0.32 + 1.5,
                color: overlay_core::config::Rgba::new(0.0, 0.0, 0.0, 0.78),
            });
            list.push(DrawCommand::FillCircle {
                cx,
                cy,
                radius: profile.cursor_size * 0.32,
                color: profile.cursor_color,
            });
        }
        CustomCursorStyle::CustomImage => {
            if let Some(ref path) = profile.cursor_image_path {
                if !path.trim().is_empty() {
                    let sz = profile.cursor_size.clamp(12.0, 96.0);
                    list.push(DrawCommand::DrawImageFile {
                        rect: Rect::new(cx - sz * 0.5, cy - sz * 0.5, sz, sz),
                        path: path.clone(),
                        opacity: 1.0,
                    });
                }
            }
        }
    }

    list
}
