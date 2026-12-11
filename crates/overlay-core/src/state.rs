use crate::config::AppConfig;
use crate::input::{InputEvent, KeyEventInfo, Modifiers, MouseButton, ScrollDirection};
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Copy, Default)]
pub struct ButtonVisual {
    pub pressed: bool,
    pub glow: f32,
}

impl ButtonVisual {
    pub fn press(&mut self) {
        self.pressed = true;
        self.glow = 1.0;
    }

    pub fn release(&mut self) {
        self.pressed = false;
    }

    pub fn tick(&mut self, dt: f32) -> bool {
        if self.pressed {
            self.glow = 1.0;
            false
        } else if self.glow > 0.004 {
            self.glow = (self.glow - dt * 7.8).max(0.0);
            self.glow > 0.004
        } else {
            self.glow = 0.0;
            false
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct MouseVisualState {
    pub left: ButtonVisual,
    pub right: ButtonVisual,
    pub middle: ButtonVisual,
    pub side1: ButtonVisual,
    pub side2: ButtonVisual,
    pub scroll_up_impulse: f32,
    pub scroll_down_impulse: f32,
    pub cursor_x: i32,
    pub cursor_y: i32,
}

impl MouseVisualState {
    pub fn any_active(&self) -> bool {
        self.left.glow > 0.004
            || self.right.glow > 0.004
            || self.middle.glow > 0.004
            || self.side1.glow > 0.004
            || self.side2.glow > 0.004
            || self.scroll_up_impulse > 0.004
            || self.scroll_down_impulse > 0.004
    }

    pub fn tick(&mut self, dt: f32) -> bool {
        let mut active = false;
        active |= self.left.tick(dt);
        active |= self.right.tick(dt);
        active |= self.middle.tick(dt);
        active |= self.side1.tick(dt);
        active |= self.side2.tick(dt);

        if self.scroll_up_impulse > 0.004 {
            self.scroll_up_impulse = (self.scroll_up_impulse - dt * 3.8).max(0.0);
            active |= self.scroll_up_impulse > 0.004;
        } else {
            self.scroll_up_impulse = 0.0;
        }

        if self.scroll_down_impulse > 0.004 {
            self.scroll_down_impulse = (self.scroll_down_impulse - dt * 3.8).max(0.0);
            active |= self.scroll_down_impulse > 0.004;
        } else {
            self.scroll_down_impulse = 0.0;
        }

        active
    }
}

#[derive(Debug, Clone)]
pub struct ClickRipple {
    pub x: f32,
    pub y: f32,
    pub button: MouseButton,
    pub age: f32,
    pub duration: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct TrailPoint {
    pub x: f32,
    pub y: f32,
    pub age: f32,
}

#[derive(Debug, Clone)]
pub struct KeystrokePill {
    pub id: u64,
    pub tokens: Vec<String>,
    pub repeat_count: u32,
    pub age: f32,
    pub enter_t: f32,
    pub pop_t: f32,
    pub opacity: f32,
}

#[derive(Debug, Clone)]
pub struct StatusToast {
    pub text: String,
    pub age: f32,
    pub duration: f32,
}

#[derive(Debug, Default)]
pub struct OverlayState {
    pub mouse: MouseVisualState,
    pub modifiers: Modifiers,
    pub pressed_vks: HashSet<u16>,
    /// Smooth glow map for the visual Mini-Keyboard (vk -> glow 0..=1)
    pub key_glows: HashMap<u16, f32>,
    pub pills: Vec<KeystrokePill>,
    pub ripples: Vec<ClickRipple>,
    pub trail: VecDeque<TrailPoint>,
    pub toast: Option<StatusToast>,
    /// Privacy / quick pause flag: suppresses live input visualization while typing passwords.
    pub paused: bool,
    /// Standalone Spotlight Flash override (works even if Pointer Profile is Off!).
    pub spotlight_override: bool,
    /// Rolling age buffers for live CPS (1s window) & KPM (60s window) metrics.
    click_ages: VecDeque<f32>,
    key_ages: VecDeque<f32>,
    /// Dynamic-Island smooth panel size glide (current vs target DIPs).
    pub smooth_panel_w: f32,
    pub smooth_panel_h: f32,
    pub target_panel_w: f32,
    pub target_panel_h: f32,
    next_pill_id: u64,
    dirty: bool,
}

impl OverlayState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn take_dirty(&mut self) -> bool {
        let was_dirty = self.dirty;
        self.dirty = false;
        was_dirty
    }

    pub fn show_toast(&mut self, text: impl Into<String>) {
        self.toast = Some(StatusToast {
            text: text.into(),
            age: 0.0,
            duration: 1.4,
        });
        self.dirty = true;
    }

    pub fn record_cursor_pos(&mut self, x: i32, y: i32, trail_enabled: bool) {
        if self.mouse.cursor_x == x && self.mouse.cursor_y == y {
            return;
        }
        self.mouse.cursor_x = x;
        self.mouse.cursor_y = y;
        if trail_enabled {
            self.trail.push_back(TrailPoint {
                x: x as f32,
                y: y as f32,
                age: 0.0,
            });
            while self.trail.len() > 24 {
                self.trail.pop_front();
            }
        }
    }

    pub fn spawn_ripple(&mut self, x: f32, y: f32, button: MouseButton) {
        self.ripples.push(ClickRipple {
            x,
            y,
            button,
            age: 0.0,
            duration: 0.38,
        });
        if self.ripples.len() > 12 {
            self.ripples.remove(0);
        }
    }

    pub fn sync_target_panel_size(&mut self, w: f32, h: f32) {
        self.target_panel_w = w;
        self.target_panel_h = h;
        if self.smooth_panel_w <= 1.0 || self.smooth_panel_h <= 1.0 {
            self.smooth_panel_w = w;
            self.smooth_panel_h = h;
        }
    }

    pub fn current_cps(&self) -> usize {
        self.click_ages.len()
    }

    pub fn current_kpm(&self) -> usize {
        self.key_ages.len()
    }

    pub fn handle_event(&mut self, event: InputEvent, config: &AppConfig) {
        if self.paused {
            return;
        }
        match event {
            InputEvent::MouseDown(btn) => {
                if config.show_metrics {
                    self.click_ages.push_back(0.0);
                    while self.click_ages.len() > 200 {
                        self.click_ages.pop_front();
                    }
                }
                match btn {
                    MouseButton::Left => self.mouse.left.press(),
                    MouseButton::Right => self.mouse.right.press(),
                    MouseButton::Middle => self.mouse.middle.press(),
                    MouseButton::Side1 => self.mouse.side1.press(),
                    MouseButton::Side2 => self.mouse.side2.press(),
                }
                if let Some(prof) = config.pointer.current() {
                    if prof.enabled && prof.ripples_enabled {
                        self.spawn_ripple(
                            self.mouse.cursor_x as f32,
                            self.mouse.cursor_y as f32,
                            btn,
                        );
                    }
                }
                let emit_mouse_pill = config.key_pills.enabled
                    && (config.key_pills.show_all_mouse_actions
                        || (config.key_pills.show_mouse_combos && self.modifiers.any()));
                if emit_mouse_pill {
                    let mut tokens = self.modifiers.active_labels();
                    tokens.push(btn.short_label().to_string());
                    self.push_pill(tokens, config);
                }
                self.dirty = true;
            }
            InputEvent::MouseUp(btn) => {
                match btn {
                    MouseButton::Left => self.mouse.left.release(),
                    MouseButton::Right => self.mouse.right.release(),
                    MouseButton::Middle => self.mouse.middle.release(),
                    MouseButton::Side1 => self.mouse.side1.release(),
                    MouseButton::Side2 => self.mouse.side2.release(),
                }
                self.dirty = true;
            }
            InputEvent::MouseScroll(dir) => {
                match dir {
                    ScrollDirection::Up => {
                        self.mouse.scroll_up_impulse = 1.0;
                        self.mouse.scroll_down_impulse = 0.0;
                    }
                    ScrollDirection::Down => {
                        self.mouse.scroll_down_impulse = 1.0;
                        self.mouse.scroll_up_impulse = 0.0;
                    }
                    ScrollDirection::Left | ScrollDirection::Right => {}
                }
                let emit_scroll_pill = config.key_pills.enabled
                    && (config.key_pills.show_all_mouse_actions
                        || (config.key_pills.show_mouse_combos && self.modifiers.any()));
                if emit_scroll_pill {
                    let mut tokens = self.modifiers.active_labels();
                    tokens.push(dir.short_label().to_string());
                    self.push_pill(tokens, config);
                }
                self.dirty = true;
            }
            InputEvent::MouseMove { x, y } => {
                let trail = config
                    .pointer
                    .current()
                    .map(|p| p.enabled && p.trail_enabled)
                    .unwrap_or(false);
                self.record_cursor_pos(x, y, trail);
            }
            InputEvent::KeyDown(info) => self.handle_key_down(info, config),
            InputEvent::KeyUp(info) => self.handle_key_up(info),
        }
    }

    fn handle_key_down(&mut self, info: KeyEventInfo, config: &AppConfig) {
        let is_shortcut_or_special = self.modifiers.ctrl
            || self.modifiers.alt
            || self.modifiers.win
            || is_special_non_typing_vk(info.vk);

        if !(config.key_pills.shortcuts_only && !is_shortcut_or_special && info.modifier.is_none()) {
            self.key_glows.insert(info.vk, 1.0);
        }

        if let Some(mod_key) = info.modifier {
            self.modifiers.set(mod_key, true);
            self.pressed_vks.insert(info.vk);
            self.dirty = true;
            return;
        }

        if !self.pressed_vks.insert(info.vk) {
            return;
        }

        if config.show_metrics {
            self.key_ages.push_back(0.0);
            while self.key_ages.len() > 1500 {
                self.key_ages.pop_front();
            }
        }

        if !config.key_pills.enabled || info.label.is_empty() {
            self.dirty = true;
            return;
        }

        // Privacy / Shortcuts-Only mode suppresses normal paragraph & password typing!
        if config.key_pills.shortcuts_only && !is_shortcut_or_special {
            return;
        }

        let mut tokens = self.modifiers.active_labels();
        tokens.push(info.label);
        self.push_pill(tokens, config);
        self.dirty = true;
    }

    fn handle_key_up(&mut self, info: KeyEventInfo) {
        self.pressed_vks.remove(&info.vk);
        if let Some(mod_key) = info.modifier {
            self.modifiers.set(mod_key, false);
        }
        self.dirty = true;
    }

    fn push_pill(&mut self, tokens: Vec<String>, config: &AppConfig) {
        if let Some(last) = self.pills.last_mut() {
            if last.tokens == tokens && last.age < config.key_pills.dwell_seconds {
                last.repeat_count = last.repeat_count.saturating_add(1);
                last.age = 0.0;
                last.pop_t = 1.0;
                last.opacity = 1.0;
                return;
            }
        }

        self.next_pill_id += 1;
        self.pills.push(KeystrokePill {
            id: self.next_pill_id,
            tokens,
            repeat_count: 1,
            age: 0.0,
            enter_t: 0.0,
            pop_t: 0.0,
            opacity: 0.0,
        });

        let max_visible = config.key_pills.max_visible.max(1);
        if self.pills.len() > max_visible {
            let overflow = self.pills.len() - max_visible;
            self.pills.drain(0..overflow);
        }
    }

    pub fn tick(&mut self, dt: f32, config: &AppConfig) -> bool {
        let dt = dt.clamp(0.0, 0.05);
        let mut still_animating = self.mouse.tick(dt);

        // Decay mini-keyboard glows
        let pressed = &self.pressed_vks;
        self.key_glows.retain(|vk, glow| {
            if pressed.contains(vk) {
                *glow = 1.0;
                true
            } else {
                *glow = (*glow - dt * 6.5).max(0.0);
                if *glow > 0.005 {
                    still_animating = true;
                    true
                } else {
                    false
                }
            }
        });

        // Advance keystroke pills
        let dwell = config.key_pills.dwell_seconds.max(0.2);
        let fade = config.key_pills.fade_seconds.max(0.05);
        let total_life = dwell + fade;

        for pill in &mut self.pills {
            pill.age += dt;
            if pill.enter_t < 1.0 {
                pill.enter_t = (pill.enter_t + dt * 7.5).min(1.0);
            }
            if pill.pop_t > 0.0 {
                pill.pop_t = (pill.pop_t - dt * 5.5).max(0.0);
            }
            let enter_alpha = ease_out_cubic(pill.enter_t);
            let exit_alpha = if pill.age > dwell {
                1.0 - ((pill.age - dwell) / fade).clamp(0.0, 1.0)
            } else {
                1.0
            };
            pill.opacity = enter_alpha * exit_alpha;
        }
        self.pills.retain(|p| p.age < total_life);
        if !self.pills.is_empty() {
            still_animating = true;
        }

        // Advance pointer click ripples
        for r in &mut self.ripples {
            r.age += dt;
        }
        self.ripples.retain(|r| r.age < r.duration);
        if !self.ripples.is_empty() {
            still_animating = true;
        }

        // Advance pointer trails
        for pt in &mut self.trail {
            pt.age += dt;
        }
        while let Some(front) = self.trail.front() {
            if front.age > 0.24 {
                self.trail.pop_front();
            } else {
                break;
            }
        }
        if !self.trail.is_empty() {
            still_animating = true;
        }

        // Advance toast notification
        if let Some(ref mut toast) = self.toast {
            toast.age += dt;
            if toast.age >= toast.duration {
                self.toast = None;
            } else {
                still_animating = true;
            }
        }

        // Advance rolling CPS (1.0s) and KPM (60.0s) windows
        if !self.click_ages.is_empty() {
            for a in &mut self.click_ages {
                *a += dt;
            }
            while self.click_ages.front().is_some_and(|&a| a > 1.0) {
                self.click_ages.pop_front();
            }
            if config.show_metrics {
                still_animating = true;
            }
        }
        if !self.key_ages.is_empty() {
            for a in &mut self.key_ages {
                *a += dt;
            }
            while self.key_ages.front().is_some_and(|&a| a > 60.0) {
                self.key_ages.pop_front();
            }
            if config.show_metrics && !self.key_ages.is_empty() {
                still_animating = true;
            }
        }

        // Smooth Dynamic-Island glide on outer panel dimensions
        if self.target_panel_w > 1.0 && self.target_panel_h > 1.0 {
            let k = (16.0 * dt).clamp(0.18, 0.55);
            let dw = self.target_panel_w - self.smooth_panel_w;
            let dh = self.target_panel_h - self.smooth_panel_h;
            if dw.abs() > 0.4 {
                self.smooth_panel_w += dw * k;
                still_animating = true;
            } else {
                self.smooth_panel_w = self.target_panel_w;
            }
            if dh.abs() > 0.4 {
                self.smooth_panel_h += dh * k;
                still_animating = true;
            } else {
                self.smooth_panel_h = self.target_panel_h;
            }
        }

        still_animating
    }

    pub fn is_animating(&self) -> bool {
        self.mouse.any_active()
            || !self.pills.is_empty()
            || !self.ripples.is_empty()
            || !self.trail.is_empty()
            || self.toast.is_some()
            || (self.target_panel_w - self.smooth_panel_w).abs() > 0.5
            || (self.target_panel_h - self.smooth_panel_h).abs() > 0.5
            || self.key_glows.values().any(|&g| g > 0.005 && g < 0.999)
    }
}

fn is_special_non_typing_vk(vk: u16) -> bool {
    matches!(
        vk,
        0x09 | 0x0D | 0x1B | 0x21..=0x28 | 0x2D | 0x2E | 0x70..=0x87
    )
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::ModifierKey;

    #[test]
    fn coalesces_combos_and_counts_repeats() {
        let cfg = AppConfig::default();
        let mut st = OverlayState::new();

        st.handle_event(
            InputEvent::KeyDown(KeyEventInfo {
                vk: 0x11,
                label: "Ctrl".into(),
                modifier: Some(ModifierKey::Ctrl),
            }),
            &cfg,
        );
        st.handle_event(
            InputEvent::KeyDown(KeyEventInfo {
                vk: 0x10,
                label: "Shift".into(),
                modifier: Some(ModifierKey::Shift),
            }),
            &cfg,
        );

        let s_key = KeyEventInfo {
            vk: 0x53,
            label: "S".into(),
            modifier: None,
        };
        st.handle_event(InputEvent::KeyDown(s_key.clone()), &cfg);
        st.handle_event(InputEvent::KeyUp(s_key.clone()), &cfg);
        st.handle_event(InputEvent::KeyDown(s_key.clone()), &cfg);
        st.handle_event(InputEvent::KeyUp(s_key), &cfg);

        assert_eq!(st.pills.len(), 1);
        assert_eq!(st.pills[0].tokens, vec!["Ctrl", "Shift", "S"]);
        assert_eq!(st.pills[0].repeat_count, 2);
    }

    #[test]
    fn emits_modifier_mouse_combo_and_decays_idle_cleanly() {
        let cfg = AppConfig::default();
        let mut st = OverlayState::new();

        st.handle_event(
            InputEvent::KeyDown(KeyEventInfo {
                vk: 0x10,
                label: "Shift".into(),
                modifier: Some(ModifierKey::Shift),
            }),
            &cfg,
        );
        st.handle_event(InputEvent::MouseDown(MouseButton::Left), &cfg);
        st.handle_event(InputEvent::MouseUp(MouseButton::Left), &cfg);
        st.handle_event(
            InputEvent::KeyUp(KeyEventInfo {
                vk: 0x10,
                label: "Shift".into(),
                modifier: Some(ModifierKey::Shift),
            }),
            &cfg,
        );

        assert_eq!(st.pills.len(), 1);
        assert_eq!(st.pills[0].tokens, vec!["Shift", "LMB"]);

        for _ in 0..80 {
            st.tick(0.05, &cfg);
        }
        assert!(st.pills.is_empty());
        assert!(!st.is_animating());
    }

    #[test]
    fn tracks_rolling_cps_and_kpm_when_enabled() {
        let mut cfg = AppConfig::default();
        cfg.show_metrics = true;
        let mut st = OverlayState::new();

        st.handle_event(InputEvent::MouseDown(MouseButton::Left), &cfg);
        st.handle_event(InputEvent::MouseUp(MouseButton::Left), &cfg);
        st.handle_event(InputEvent::MouseDown(MouseButton::Right), &cfg);
        st.handle_event(
            InputEvent::KeyDown(KeyEventInfo {
                vk: 0x41,
                label: "A".into(),
                modifier: None,
            }),
            &cfg,
        );
        assert_eq!(st.current_cps(), 2);
        assert_eq!(st.current_kpm(), 1);

        // Advance > 1.0s so CPS expires while KPM (60s window) remains
        for _ in 0..25 {
            st.tick(0.05, &cfg);
        }
        assert_eq!(st.current_cps(), 0);
        assert_eq!(st.current_kpm(), 1);
    }
}
