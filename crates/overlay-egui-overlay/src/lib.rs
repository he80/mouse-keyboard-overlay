//! Shared cross-platform transparent overlay renderer (`overlay-egui-overlay`)
//!
//! Renders `overlay-render`'s `DrawList` directly to an `egui::Painter` inside a
//! borderless, transparent, always-on-top `eframe` window — powering both the
//! macOS (`overlay-platform-mac`) and Linux (`overlay-platform-linux`) versions
//! with pixel-identical Blender/Gaming/CAD mice, NohBoard keyboards, pills,
//! CPS/KPM metrics, live config hot-reload, global shortcuts, and direct drag/resize.

use eframe::egui;
use overlay_core::config::{AppConfig, HotkeyBinding, MouseStyle, Rgba, ThemePreset};
use overlay_core::input::{InputEvent, KeyEventInfo, Modifiers};
use overlay_core::presets;
use overlay_core::state::OverlayState;
use overlay_render::draw::{DrawCommand, DrawList, Rect, TextAlign, TextMeasurer};
use overlay_render::scene::{build_scene, SceneLayout};
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant, SystemTime};

pub type ActiveAppProbe = Box<dyn Fn() -> Option<String> + Send>;

pub fn rgba_to_color32(c: Rgba) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(
        (c.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.b.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.a.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

fn to_egui_rect(r: Rect, origin: egui::Pos2) -> egui::Rect {
    egui::Rect::from_min_size(
        egui::pos2(origin.x + r.x, origin.y + r.y),
        egui::vec2(r.w.max(0.0), r.h.max(0.0)),
    )
}

struct EguiTextMeasurer<'a> {
    ctx: &'a egui::Context,
}

impl<'a> TextMeasurer for EguiTextMeasurer<'a> {
    fn measure_text(&self, text: &str, _font_family: &str, font_size: f32, bold: bool) -> (f32, f32) {
        let size = if bold { font_size * 1.03 } else { font_size };
        let font_id = egui::FontId::proportional(size);
        let galley = self.ctx.fonts(|f| {
            f.layout_no_wrap(text.to_string(), font_id, egui::Color32::WHITE)
        });
        (galley.size().x.max(font_size * 0.55), galley.size().y.max(font_size * 1.15))
    }
}

/// Renders an OS-agnostic `DrawList` onto an `egui::Painter`.
pub fn render_draw_list(painter: &egui::Painter, origin: egui::Pos2, draw_list: &DrawList) {
    let mut clip_stack: Vec<egui::Rect> = vec![painter.clip_rect()];

    for cmd in &draw_list.commands {
        let active_clip = *clip_stack.last().unwrap_or(&painter.clip_rect());
        let p = painter.with_clip_rect(active_clip);

        match cmd {
            DrawCommand::PushRoundedClip { rect, .. } => {
                let er = to_egui_rect(*rect, origin);
                clip_stack.push(active_clip.intersect(er));
            }
            DrawCommand::PopClip => {
                if clip_stack.len() > 1 {
                    clip_stack.pop();
                }
            }
            DrawCommand::FillRect { rect, color } => {
                p.rect_filled(to_egui_rect(*rect, origin), 0.0, rgba_to_color32(*color));
            }
            DrawCommand::FillRoundedRect {
                rect,
                radius,
                color,
            } => {
                p.rect_filled(
                    to_egui_rect(*rect, origin),
                    egui::Rounding::same(*radius),
                    rgba_to_color32(*color),
                );
            }
            DrawCommand::StrokeRoundedRect {
                rect,
                radius,
                color,
                stroke_width,
            } => {
                p.rect_stroke(
                    to_egui_rect(*rect, origin),
                    egui::Rounding::same(*radius),
                    egui::Stroke::new(*stroke_width, rgba_to_color32(*color)),
                );
            }
            DrawCommand::FillCircle {
                cx,
                cy,
                radius,
                color,
            } => {
                p.circle_filled(
                    egui::pos2(origin.x + *cx, origin.y + *cy),
                    *radius,
                    rgba_to_color32(*color),
                );
            }
            DrawCommand::StrokeCircle {
                cx,
                cy,
                radius,
                color,
                stroke_width,
            } => {
                p.circle_stroke(
                    egui::pos2(origin.x + *cx, origin.y + *cy),
                    *radius,
                    egui::Stroke::new(*stroke_width, rgba_to_color32(*color)),
                );
            }
            DrawCommand::FillSpotlightMask {
                bounds,
                cx,
                cy,
                hole_radius,
                dim_color,
            } => {
                let er = to_egui_rect(*bounds, origin);
                p.rect_filled(er, 0.0, rgba_to_color32(*dim_color));
                p.circle_stroke(
                    egui::pos2(origin.x + *cx, origin.y + *cy),
                    *hole_radius,
                    egui::Stroke::new(2.0_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 210)),
                );
            }
            DrawCommand::DrawLine {
                x1,
                y1,
                x2,
                y2,
                color,
                stroke_width,
            } => {
                p.line_segment(
                    [
                        egui::pos2(origin.x + *x1, origin.y + *y1),
                        egui::pos2(origin.x + *x2, origin.y + *y2),
                    ],
                    egui::Stroke::new(*stroke_width, rgba_to_color32(*color)),
                );
            }
            DrawCommand::DrawChevron {
                cx,
                cy,
                width,
                height,
                up,
                color,
                stroke_width,
            } => {
                let half_w = *width * 0.5;
                let half_h = *height * 0.5;
                let (tip_y, base_y) = if *up {
                    (*cy - half_h, *cy + half_h)
                } else {
                    (*cy + half_h, *cy - half_h)
                };
                let left = egui::pos2(origin.x + *cx - half_w, origin.y + base_y);
                let tip = egui::pos2(origin.x + *cx, origin.y + tip_y);
                let right = egui::pos2(origin.x + *cx + half_w, origin.y + base_y);
                let stroke = egui::Stroke::new(*stroke_width, rgba_to_color32(*color));
                p.line_segment([left, tip], stroke);
                p.line_segment([tip, right], stroke);
            }
            DrawCommand::DrawText {
                rect,
                text,
                font_size,
                bold,
                color,
                align,
                ..
            } => {
                let er = to_egui_rect(*rect, origin);
                let (pos, anchor) = match align {
                    TextAlign::Left => (egui::pos2(er.left(), er.center().y), egui::Align2::LEFT_CENTER),
                    TextAlign::Center => (er.center(), egui::Align2::CENTER_CENTER),
                    TextAlign::Right => (egui::pos2(er.right(), er.center().y), egui::Align2::RIGHT_CENTER),
                };
                let size = if *bold { *font_size * 1.03 } else { *font_size };
                p.text(
                    pos,
                    anchor,
                    text,
                    egui::FontId::proportional(size),
                    rgba_to_color32(*color),
                );
            }
            DrawCommand::DrawSprite { rect, opacity, .. }
            | DrawCommand::DrawImageFile { rect, opacity, .. } => {
                let er = to_egui_rect(*rect, origin);
                let alpha = (opacity.clamp(0.0, 1.0) * 180.0) as u8;
                p.rect_stroke(
                    er,
                    egui::Rounding::same(10.0),
                    egui::Stroke::new(1.5_f32, egui::Color32::from_rgba_unmultiplied(160, 195, 255, alpha)),
                );
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DragMode {
    None,
    EqualScale,
    SidewaysWidth,
}

pub fn run_cross_platform_overlay(
    config_path: PathBuf,
    assets_dir: PathBuf,
    rx: Receiver<InputEvent>,
    status_hint: Option<String>,
    active_app_probe: Option<ActiveAppProbe>,
) -> Result<(), String> {
    let config = AppConfig::load_or_default(&config_path);
    let init_w = (540.0 + config.panel.extra_width_dip).clamp(480.0, 1180.0);
    let init_h = if config.mini_keyboard.enabled { 400.0 } else { 220.0 };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("KeyPulse Studio")
            .with_inner_size([init_w, init_h])
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_mouse_passthrough(config.locked_click_through),
        ..Default::default()
    };

    let app = CrossPlatformOverlayApp::new(
        config,
        config_path,
        assets_dir,
        rx,
        status_hint,
        active_app_probe,
    );

    eframe::run_native(
        "KeyPulse Studio",
        options,
        Box::new(|_cc| Ok(Box::new(app))),
    )
    .map_err(|e| format!("Failed to launch overlay window: {e}"))
}

struct CrossPlatformOverlayApp {
    config: AppConfig,
    config_path: PathBuf,
    base_dir: PathBuf,
    assets_dir: PathBuf,
    state: OverlayState,
    rx: Receiver<InputEvent>,
    status_hint: Option<String>,
    active_app_probe: Option<ActiveAppProbe>,
    last_frame: Instant,
    last_config_check: Instant,
    last_config_mtime: Option<SystemTime>,
    last_app_check: Instant,
    last_auto_preset: Option<String>,
    last_layout: SceneLayout,
    drag_mode: DragMode,
    drag_start_pos: egui::Pos2,
    drag_start_scale: f32,
    drag_start_extra_w: f32,
    last_passthrough: bool,
    visible: bool,
}

impl CrossPlatformOverlayApp {
    fn new(
        config: AppConfig,
        config_path: PathBuf,
        assets_dir: PathBuf,
        rx: Receiver<InputEvent>,
        status_hint: Option<String>,
        active_app_probe: Option<ActiveAppProbe>,
    ) -> Self {
        let base_dir = config_path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        let last_config_mtime = std::fs::metadata(&config_path)
            .and_then(|m| m.modified())
            .ok();
        let locked = config.locked_click_through;
        Self {
            config,
            config_path,
            base_dir,
            assets_dir,
            state: OverlayState::new(),
            rx,
            status_hint,
            active_app_probe,
            last_frame: Instant::now(),
            last_config_check: Instant::now(),
            last_config_mtime,
            last_app_check: Instant::now(),
            last_auto_preset: None,
            last_layout: SceneLayout::default(),
            drag_mode: DragMode::None,
            drag_start_pos: egui::Pos2::ZERO,
            drag_start_scale: 1.0,
            drag_start_extra_w: 0.0,
            last_passthrough: locked,
            visible: true,
        }
    }

    fn spawn_studio(&self, initial_tab: Option<&str>) {
        if let Ok(exe) = std::env::current_exe() {
            let mut cmd = std::process::Command::new(exe);
            cmd.arg("--studio");
            if let Some(tab) = initial_tab {
                cmd.arg("--tab").arg(tab);
            }
            let _ = cmd.spawn();
        }
    }

    fn save_config(&mut self) {
        let _ = self.config.save(&self.config_path);
        self.last_config_mtime = std::fs::metadata(&self.config_path)
            .and_then(|m| m.modified())
            .ok();
    }

    fn poll_config_hot_reload(&mut self) {
        if self.last_config_check.elapsed() < Duration::from_millis(350) {
            return;
        }
        self.last_config_check = Instant::now();
        if let Ok(meta) = std::fs::metadata(&self.config_path) {
            if let Ok(mtime) = meta.modified() {
                if self.last_config_mtime != Some(mtime) {
                    self.last_config_mtime = Some(mtime);
                    self.config = AppConfig::load_or_default(&self.config_path);
                }
            }
        }
    }

    fn poll_auto_profiles(&mut self) {
        if self.last_app_check.elapsed() < Duration::from_millis(900) {
            return;
        }
        self.last_app_check = Instant::now();
        if !self.config.auto_profiles.iter().any(|r| r.enabled) {
            return;
        }
        let Some(ref probe) = self.active_app_probe else {
            return;
        };
        let Some(active_name) = probe() else {
            return;
        };
        let hay = active_name.to_lowercase();
        let matched_preset = self
            .config
            .auto_profiles
            .iter()
            .find(|rule| {
                rule.enabled
                    && !rule.process_pattern.trim().is_empty()
                    && hay.contains(&rule.process_pattern.trim().to_lowercase())
            })
            .map(|r| r.preset_name.clone());

        if let Some(preset_name) = matched_preset {
            if self.last_auto_preset.as_deref() != Some(preset_name.as_str()) {
                let rules = self.config.auto_profiles.clone();
                if let Ok(mut loaded) = presets::load_preset(&self.base_dir, &preset_name) {
                    loaded.auto_profiles = rules;
                    self.config = loaded;
                    self.last_auto_preset = Some(preset_name);
                }
            }
        }
    }

    fn check_global_hotkey(&mut self, key: &KeyEventInfo, mods: Modifiers, ctx: &egui::Context) -> bool {
        let hk = self.config.hotkeys.clone();
        let matches = |b: &HotkeyBinding| hotkey_matches(b, key, mods);

        if matches(&hk.toggle_pause) {
            self.state.paused = !self.state.paused;
            return true;
        }
        if matches(&hk.toggle_lock) {
            self.config.locked_click_through = !self.config.locked_click_through;
            self.save_config();
            return true;
        }
        if matches(&hk.open_studio) {
            self.spawn_studio(None);
            return true;
        }
        if matches(&hk.toggle_visible) {
            self.visible = !self.visible;
            return true;
        }
        if matches(&hk.cycle_theme) {
            self.config.theme = match self.config.theme {
                ThemePreset::BlenderMinimal => ThemePreset::BlenderOrange,
                ThemePreset::BlenderOrange => ThemePreset::MinimalLight,
                ThemePreset::MinimalLight => ThemePreset::HighContrast,
                ThemePreset::HighContrast => ThemePreset::BlenderMinimal,
            };
            self.save_config();
            return true;
        }
        if matches(&hk.cycle_mouse_style) {
            self.config.mouse_widget.style = match &self.config.mouse_widget.style {
                MouseStyle::BlenderMinimal => MouseStyle::GamingMouse,
                MouseStyle::GamingMouse => MouseStyle::CadProMouse,
                MouseStyle::CadProMouse => MouseStyle::CompactModern,
                MouseStyle::CompactModern => MouseStyle::BlenderSoft,
                MouseStyle::BlenderSoft => MouseStyle::MinimalWire,
                MouseStyle::MinimalWire => MouseStyle::BlenderMinimal,
                _ => MouseStyle::BlenderMinimal,
            };
            self.save_config();
            return true;
        }
        if matches(&hk.toggle_spotlight) {
            self.state.spotlight_override = !self.state.spotlight_override;
            return true;
        }
        if matches(&hk.quit) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return true;
        }
        false
    }
}

pub fn hotkey_matches(binding: &HotkeyBinding, key: &KeyEventInfo, mods: Modifiers) -> bool {
    let target = binding.key.trim().to_uppercase();
    if target.is_empty() {
        return false;
    }
    let key_upper = key.label.trim().to_uppercase();
    if key_upper != target {
        return false;
    }
    let ctrl_or_cmd = mods.ctrl || mods.win;
    let ctrl_ok = if binding.ctrl { ctrl_or_cmd } else { !mods.ctrl };
    ctrl_ok && (binding.alt == mods.alt) && (binding.shift == mods.shift)
}

impl eframe::App for CrossPlatformOverlayApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().clamp(0.001, 0.05);
        self.last_frame = now;

        let mut received_any = false;
        while let Ok(ev) = self.rx.try_recv() {
            received_any = true;
            if let InputEvent::KeyDown(ref k) = ev {
                let mut check_mods = self.state.modifiers;
                if let Some(m) = k.modifier {
                    check_mods.set(m, true);
                }
                if k.modifier.is_none() && self.check_global_hotkey(k, check_mods, ctx) {
                    continue;
                }
            }
            self.state.handle_event(ev, &self.config);
        }

        self.poll_config_hot_reload();
        self.poll_auto_profiles();

        let _ = &self.assets_dir;
        let animating = self.state.tick(dt, &self.config);

        if self.config.locked_click_through != self.last_passthrough {
            self.last_passthrough = self.config.locked_click_through;
            ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(
                self.config.locked_click_through,
            ));
        }

        let panel_frame = egui::Frame::none().fill(egui::Color32::TRANSPARENT);
        egui::CentralPanel::default().frame(panel_frame).show(ctx, |ui| {
            let rect = ui.max_rect();
            let viewport_w = rect.width().max(320.0);
            let viewport_h = rect.height().max(140.0);

            let pointer_pos = ui.input(|i| i.pointer.hover_pos());
            let hovered = if self.config.locked_click_through {
                false
            } else {
                pointer_pos.is_some_and(|p| {
                    let lx = p.x - rect.left();
                    let ly = p.y - rect.top();
                    self.last_layout
                        .panel_rect
                        .is_some_and(|pr| pr.contains(lx, ly))
                })
            };

            if self.visible {
                let measurer = EguiTextMeasurer { ctx };
                let scene = build_scene(
                    &self.state,
                    &self.config,
                    viewport_w,
                    viewport_h,
                    hovered,
                    false,
                    &measurer,
                );
                self.last_layout = scene.layout;

                // Keep Dynamic Island smooth size synced with window bounds
                self.state.target_panel_w = scene.layout.target_panel_w;
                self.state.target_panel_h = scene.layout.target_panel_h;
                if self.state.smooth_panel_w < 1.0 {
                    self.state.smooth_panel_w = scene.layout.target_panel_w;
                    self.state.smooth_panel_h = scene.layout.target_panel_h;
                }

                render_draw_list(ui.painter(), rect.min, &scene.draw_list);

                if let Some(ref hint) = self.status_hint {
                    ui.painter().text(
                        egui::pos2(rect.left() + 18.0, rect.bottom() - 12.0),
                        egui::Align2::LEFT_BOTTOM,
                        hint,
                        egui::FontId::proportional(11.0),
                        egui::Color32::from_rgba_unmultiplied(251, 191, 36, 220),
                    );
                }
            }

            // Direct mouse interaction when unlocked
            if !self.config.locked_click_through && self.visible {
                let resp = ui.interact(rect, egui::Id::new("kp_overlay_surface"), egui::Sense::click_and_drag());

                if resp.clicked() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let lx = pos.x - rect.left();
                        let ly = pos.y - rect.top();
                        if self.last_layout.shortcuts_btn.is_some_and(|b| b.contains(lx, ly)) {
                            self.spawn_studio(Some("shortcuts"));
                        } else if self.last_layout.zoom_btn.is_some_and(|b| b.contains(lx, ly)) {
                            self.spawn_studio(Some("zoom"));
                        } else if self.last_layout.pause_btn.is_some_and(|b| b.contains(lx, ly)) {
                            self.state.paused = !self.state.paused;
                        } else if self.last_layout.lock_btn.is_some_and(|b| b.contains(lx, ly)) {
                            self.config.locked_click_through = true;
                            self.save_config();
                        } else if self
                            .last_layout
                            .hide_controls_btn
                            .is_some_and(|b| b.contains(lx, ly))
                        {
                            self.config.show_overlay_controls = false;
                            self.save_config();
                        }
                    }
                }

                if resp.drag_started() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let lx = pos.x - rect.left();
                        let ly = pos.y - rect.top();
                        if self.last_layout.resize_grip.is_some_and(|r| r.contains(lx, ly)) {
                            self.drag_mode = DragMode::EqualScale;
                            self.drag_start_pos = pos;
                            self.drag_start_scale = self.config.mouse_widget.scale;
                        } else if self.last_layout.right_edge_grip.is_some_and(|r| r.contains(lx, ly)) {
                            self.drag_mode = DragMode::SidewaysWidth;
                            self.drag_start_pos = pos;
                            self.drag_start_extra_w = self.config.panel.extra_width_dip;
                        } else if self.last_layout.panel_rect.is_some_and(|r| r.contains(lx, ly)) {
                            self.drag_mode = DragMode::None;
                            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }
                    }
                }

                if resp.dragged() && self.drag_mode != DragMode::None {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let dx = pos.x - self.drag_start_pos.x;
                        let dy = pos.y - self.drag_start_pos.y;
                        match self.drag_mode {
                            DragMode::EqualScale => {
                                let delta = (dx + dy) * 0.5 / 190.0;
                                let s = (self.drag_start_scale + delta).clamp(0.55, 2.2);
                                self.config.mouse_widget.scale = s;
                                self.config.key_pills.scale = s;
                            }
                            DragMode::SidewaysWidth => {
                                self.config.panel.extra_width_dip =
                                    (self.drag_start_extra_w + dx).clamp(0.0, 600.0);
                            }
                            DragMode::None => {}
                        }
                    }
                }

                if resp.drag_stopped() && self.drag_mode != DragMode::None {
                    self.drag_mode = DragMode::None;
                    self.save_config();
                }

                // Right-click context menu for quick Studio / Lock / Pause / Quit on macOS & Linux
                resp.context_menu(|ui| {
                    if ui.button("⚙ Open Settings Studio").clicked() {
                        self.spawn_studio(None);
                        ui.close_menu();
                    }
                    if ui.button("⌨ Shortcuts & Rebinding").clicked() {
                        self.spawn_studio(Some("shortcuts"));
                        ui.close_menu();
                    }
                    ui.separator();
                    let pause_lbl = if self.state.paused {
                        "▶ Resume Capture"
                    } else {
                        "⏸ Pause Capture (Privacy)"
                    };
                    if ui.button(pause_lbl).clicked() {
                        self.state.paused = !self.state.paused;
                        ui.close_menu();
                    }
                    let ctrl_lbl = if self.config.show_overlay_controls {
                        "✓ Hide On-Screen Controls (Move / Shortcuts)"
                    } else {
                        "Show On-Screen Controls (Move / Shortcuts)"
                    };
                    if ui.button(ctrl_lbl).clicked() {
                        self.config.show_overlay_controls = !self.config.show_overlay_controls;
                        self.save_config();
                        ui.close_menu();
                    }
                    if ui.button("🔒 Lock Click-Through").clicked() {
                        self.config.locked_click_through = true;
                        self.save_config();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("✕ Quit KeyPulse Studio").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        ui.close_menu();
                    }
                });
            }
        });

        // Demand-driven frame pacing: 60Hz when active, ~12Hz light poll when idle
        if animating || received_any || self.drag_mode != DragMode::None {
            ctx.request_repaint_after(Duration::from_millis(16));
        } else {
            ctx.request_repaint_after(Duration::from_millis(80));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgba_conversion_clamps_cleanly() {
        let c = rgba_to_color32(Rgba::new(1.0, 0.5, 0.0, 1.0));
        assert_eq!(c.r(), 255);
        assert_eq!(c.b(), 0);
        assert_eq!(c.a(), 255);
    }

    #[test]
    fn hotkey_matching_works_cross_platform() {
        let binding = HotkeyBinding::new(true, true, false, "P");
        let key = KeyEventInfo {
            vk: 0,
            label: "P".to_string(),
            modifier: None,
        };
        let mods = Modifiers {
            ctrl: true,
            alt: true,
            shift: false,
            win: false,
        };
        assert!(hotkey_matches(&binding, &key, mods));

        // On macOS, Cmd (win) also satisfies Ctrl shortcuts naturally
        let mac_mods = Modifiers {
            ctrl: false,
            alt: true,
            shift: false,
            win: true,
        };
        assert!(hotkey_matches(&binding, &key, mac_mods));
    }
}
