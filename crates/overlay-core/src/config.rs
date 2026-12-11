use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn with_alpha(self, a: f32) -> Self {
        Self {
            a: a.clamp(0.0, 1.0),
            ..self
        }
    }

    pub fn mul_alpha(self, factor: f32) -> Self {
        Self {
            a: (self.a * factor).clamp(0.0, 1.0),
            ..self
        }
    }

    pub fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }

    pub fn from_array(v: [f32; 4]) -> Self {
        Self {
            r: v[0],
            g: v[1],
            b: v[2],
            a: v[3],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Anchor {
    BottomLeft,
    BottomRight,
    TopLeft,
    TopRight,
    BottomCenter,
    TopCenter,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MouseStyle {
    BlenderMinimal,
    BlenderSoft,
    MinimalWire,
    GamingMouse,
    CadProMouse,
    CompactModern,
    ClassicSprites,
    CustomSkin { skin_id: String },
}

impl MouseStyle {
    pub fn display_name(&self) -> String {
        match self {
            MouseStyle::BlenderMinimal => "Blender Minimal".to_string(),
            MouseStyle::BlenderSoft => "Blender Soft".to_string(),
            MouseStyle::MinimalWire => "Minimal Wire".to_string(),
            MouseStyle::GamingMouse => "Gaming Mouse".to_string(),
            MouseStyle::CadProMouse => "CAD Pro (Ergo)".to_string(),
            MouseStyle::CompactModern => "Compact Modern".to_string(),
            MouseStyle::ClassicSprites => "Classic Sprites".to_string(),
            MouseStyle::CustomSkin { skin_id } => format!("Skin: {skin_id}"),
        }
    }

    pub fn cycle_next(&self) -> Self {
        match self {
            MouseStyle::BlenderMinimal => MouseStyle::GamingMouse,
            MouseStyle::GamingMouse => MouseStyle::CadProMouse,
            MouseStyle::CadProMouse => MouseStyle::CompactModern,
            MouseStyle::CompactModern => MouseStyle::BlenderSoft,
            MouseStyle::BlenderSoft => MouseStyle::MinimalWire,
            MouseStyle::MinimalWire => MouseStyle::ClassicSprites,
            _ => MouseStyle::BlenderMinimal,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemePreset {
    BlenderMinimal,
    BlenderOrange,
    MinimalLight,
    HighContrast,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ThemeTokens {
    pub panel_bg: Rgba,
    pub panel_border: Rgba,
    pub edit_accent: Rgba,
    pub mouse_bg: Rgba,
    pub mouse_stroke: Rgba,
    pub mouse_divider: Rgba,
    pub mouse_active: Rgba,
    pub mouse_scroll_accent: Rgba,
    pub mouse_wheel_bg: Rgba,
    pub pill_bg: Rgba,
    pub pill_border: Rgba,
    pub pill_key_bg: Rgba,
    pub pill_key_border: Rgba,
    pub pill_text: Rgba,
    pub pill_plus_text: Rgba,
    pub pill_repeat_bg: Rgba,
    pub pill_repeat_text: Rgba,
    pub shadow_color: Rgba,
    pub stroke_width: f32,
    pub pill_radius: f32,
    pub key_radius: f32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomThemeOverrides {
    #[serde(default)]
    pub enabled: bool,
    pub panel_bg: Option<Rgba>,
    pub panel_border: Option<Rgba>,
    pub mouse_active: Option<Rgba>,
    pub mouse_scroll_accent: Option<Rgba>,
    pub mouse_stroke: Option<Rgba>,
    pub pill_text: Option<Rgba>,
    pub stroke_width: Option<f32>,
    pub pill_radius: Option<f32>,
    pub key_radius: Option<f32>,
}

impl ThemePreset {
    pub fn tokens(self) -> ThemeTokens {
        match self {
            ThemePreset::BlenderMinimal => ThemeTokens {
                panel_bg: Rgba::new(0.05, 0.06, 0.08, 0.74),
                panel_border: Rgba::new(1.0, 1.0, 1.0, 0.24),
                edit_accent: Rgba::new(0.28, 0.62, 1.0, 0.95),
                mouse_bg: Rgba::new(0.09, 0.10, 0.13, 0.86),
                mouse_stroke: Rgba::new(1.0, 1.0, 1.0, 0.90),
                mouse_divider: Rgba::new(1.0, 1.0, 1.0, 0.42),
                mouse_active: Rgba::new(0.28, 0.62, 1.0, 0.94),
                mouse_scroll_accent: Rgba::new(0.45, 0.78, 1.0, 1.0),
                mouse_wheel_bg: Rgba::new(0.11, 0.13, 0.16, 0.92),
                pill_bg: Rgba::new(1.0, 1.0, 1.0, 0.06),
                pill_border: Rgba::new(1.0, 1.0, 1.0, 0.18),
                pill_key_bg: Rgba::new(1.0, 1.0, 1.0, 0.10),
                pill_key_border: Rgba::new(1.0, 1.0, 1.0, 0.26),
                pill_text: Rgba::new(0.97, 0.98, 1.0, 0.98),
                pill_plus_text: Rgba::new(1.0, 1.0, 1.0, 0.50),
                pill_repeat_bg: Rgba::new(0.28, 0.62, 1.0, 0.92),
                pill_repeat_text: Rgba::new(1.0, 1.0, 1.0, 1.0),
                shadow_color: Rgba::new(0.0, 0.0, 0.0, 0.34),
                stroke_width: 1.9,
                pill_radius: 10.0,
                key_radius: 6.0,
            },
            ThemePreset::BlenderOrange => ThemeTokens {
                panel_border: Rgba::new(0.98, 0.56, 0.22, 0.42),
                edit_accent: Rgba::new(0.98, 0.52, 0.18, 0.95),
                mouse_active: Rgba::new(0.98, 0.52, 0.18, 0.95),
                mouse_scroll_accent: Rgba::new(1.0, 0.66, 0.30, 1.0),
                pill_repeat_bg: Rgba::new(0.98, 0.52, 0.18, 0.95),
                ..ThemePreset::BlenderMinimal.tokens()
            },
            ThemePreset::MinimalLight => ThemeTokens {
                panel_bg: Rgba::new(0.96, 0.97, 0.99, 0.84),
                panel_border: Rgba::new(0.10, 0.12, 0.16, 0.26),
                edit_accent: Rgba::new(0.16, 0.48, 0.96, 0.95),
                mouse_bg: Rgba::new(0.99, 0.99, 1.0, 0.92),
                mouse_stroke: Rgba::new(0.10, 0.12, 0.16, 0.88),
                mouse_divider: Rgba::new(0.10, 0.12, 0.16, 0.32),
                mouse_active: Rgba::new(0.16, 0.48, 0.96, 0.94),
                mouse_scroll_accent: Rgba::new(0.16, 0.48, 0.96, 1.0),
                mouse_wheel_bg: Rgba::new(0.90, 0.92, 0.96, 0.96),
                pill_bg: Rgba::new(0.10, 0.12, 0.16, 0.05),
                pill_border: Rgba::new(0.10, 0.12, 0.16, 0.18),
                pill_key_bg: Rgba::new(0.10, 0.12, 0.16, 0.08),
                pill_key_border: Rgba::new(0.10, 0.12, 0.16, 0.24),
                pill_text: Rgba::new(0.08, 0.10, 0.14, 0.96),
                pill_plus_text: Rgba::new(0.10, 0.12, 0.16, 0.48),
                pill_repeat_bg: Rgba::new(0.16, 0.48, 0.96, 0.94),
                pill_repeat_text: Rgba::new(1.0, 1.0, 1.0, 1.0),
                shadow_color: Rgba::new(0.0, 0.0, 0.0, 0.22),
                stroke_width: 1.9,
                pill_radius: 10.0,
                key_radius: 6.0,
            },
            ThemePreset::HighContrast => ThemeTokens {
                panel_bg: Rgba::new(0.02, 0.02, 0.03, 0.92),
                panel_border: Rgba::new(1.0, 0.80, 0.08, 0.90),
                edit_accent: Rgba::new(1.0, 0.80, 0.08, 1.0),
                mouse_bg: Rgba::new(0.05, 0.05, 0.06, 0.96),
                mouse_stroke: Rgba::new(1.0, 1.0, 1.0, 1.0),
                mouse_divider: Rgba::new(1.0, 1.0, 1.0, 0.65),
                mouse_active: Rgba::new(1.0, 0.80, 0.08, 1.0),
                mouse_scroll_accent: Rgba::new(1.0, 0.86, 0.20, 1.0),
                mouse_wheel_bg: Rgba::new(0.08, 0.08, 0.10, 1.0),
                pill_bg: Rgba::new(1.0, 1.0, 1.0, 0.08),
                pill_border: Rgba::new(1.0, 1.0, 1.0, 0.65),
                pill_key_bg: Rgba::new(1.0, 1.0, 1.0, 0.14),
                pill_key_border: Rgba::new(1.0, 1.0, 1.0, 0.55),
                pill_text: Rgba::new(1.0, 1.0, 1.0, 1.0),
                pill_plus_text: Rgba::new(1.0, 0.80, 0.08, 0.95),
                pill_repeat_bg: Rgba::new(1.0, 0.80, 0.08, 1.0),
                pill_repeat_text: Rgba::new(0.05, 0.05, 0.06, 1.0),
                shadow_color: Rgba::new(0.0, 0.0, 0.0, 0.45),
                stroke_width: 2.2,
                pill_radius: 8.0,
                key_radius: 5.0,
            },
        }
    }

    pub fn next(self) -> Self {
        match self {
            ThemePreset::BlenderMinimal => ThemePreset::BlenderOrange,
            ThemePreset::BlenderOrange => ThemePreset::MinimalLight,
            ThemePreset::MinimalLight => ThemePreset::HighContrast,
            ThemePreset::HighContrast => ThemePreset::BlenderMinimal,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            ThemePreset::BlenderMinimal => "Blender Minimal",
            ThemePreset::BlenderOrange => "Blender Orange",
            ThemePreset::MinimalLight => "Minimal Light",
            ThemePreset::HighContrast => "High Contrast",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MouseWidgetConfig {
    pub enabled: bool,
    pub style: MouseStyle,
    pub anchor: Anchor,
    pub offset_x: f32,
    pub offset_y: f32,
    pub scale: f32,
    pub show_idle: bool,
    pub show_side_buttons: bool,
}

impl Default for MouseWidgetConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            style: MouseStyle::BlenderMinimal,
            anchor: Anchor::BottomLeft,
            offset_x: 34.0,
            offset_y: 34.0,
            scale: 1.0,
            show_idle: true,
            show_side_buttons: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PillLayoutDirection {
    Horizontal,
    Vertical,
}

impl Default for PillLayoutDirection {
    fn default() -> Self {
        PillLayoutDirection::Horizontal
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyPillsConfig {
    pub enabled: bool,
    pub anchor: Anchor,
    pub offset_x: f32,
    pub offset_y: f32,
    pub scale: f32,
    pub max_visible: usize,
    pub dwell_seconds: f32,
    pub fade_seconds: f32,
    pub show_mouse_combos: bool,
    #[serde(default = "default_true")]
    pub show_all_mouse_actions: bool,
    /// Privacy / Shortcuts-Only mode: hides plain letter/number typing (e.g. passwords),
    /// showing only modifier shortcuts (Ctrl/Alt/Win + key), mouse actions, and special keys!
    #[serde(default)]
    pub shortcuts_only: bool,
    #[serde(default)]
    pub layout_direction: PillLayoutDirection,
    pub show_live_modifiers: bool,
    pub font_family: String,
}

fn default_true() -> bool {
    true
}

impl Default for KeyPillsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            anchor: Anchor::BottomLeft,
            offset_x: 102.0,
            offset_y: 34.0,
            scale: 1.0,
            max_visible: 5,
            dwell_seconds: 2.2,
            fade_seconds: 0.30,
            show_mouse_combos: true,
            show_all_mouse_actions: true,
            shortcuts_only: false,
            layout_direction: PillLayoutDirection::Horizontal,
            show_live_modifiers: true,
            font_family: "Segoe UI".to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyboardLayout {
    GamingWasd,
    Compact60,
    FullTkl,
    FullNumpad,
}

impl Default for KeyboardLayout {
    fn default() -> Self {
        KeyboardLayout::Compact60
    }
}

impl KeyboardLayout {
    pub fn display_name(self) -> &'static str {
        match self {
            KeyboardLayout::GamingWasd => "Gaming WASD",
            KeyboardLayout::Compact60 => "60% Compact QWERTY",
            KeyboardLayout::FullTkl => "Full QWERTY (TKL)",
            KeyboardLayout::FullNumpad => "Full 100% + Numpad",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            KeyboardLayout::GamingWasd => "Compact FPS / MOBA left-hand cluster (NohBoard style)",
            KeyboardLayout::Compact60 => "Clean 60% alpha + modifiers + arrows",
            KeyboardLayout::FullTkl => "Full QWERTY + F1–F12 + Nav & Arrow block",
            KeyboardLayout::FullNumpad => "Complete 100% keyboard with Numpad (great for Blender)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyboardPlacement {
    Top,
    Bottom,
    Left,
    Right,
}

impl Default for KeyboardPlacement {
    fn default() -> Self {
        KeyboardPlacement::Top
    }
}

impl KeyboardPlacement {
    pub fn display_name(self) -> &'static str {
        match self {
            KeyboardPlacement::Top => "Top (T)",
            KeyboardPlacement::Bottom => "Bottom (B)",
            KeyboardPlacement::Left => "Left (L)",
            KeyboardPlacement::Right => "Right (R)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MiniKeyboardConfig {
    pub enabled: bool,
    pub scale: f32,
    #[serde(default)]
    pub layout: KeyboardLayout,
    #[serde(default)]
    pub placement: KeyboardPlacement,
}

impl Default for MiniKeyboardConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            scale: 0.95,
            layout: KeyboardLayout::Compact60,
            placement: KeyboardPlacement::Top,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomCursorStyle {
    None,
    HighContrastRing,
    Crosshair,
    DotPointer,
    CustomImage,
}

impl Default for CustomCursorStyle {
    fn default() -> Self {
        CustomCursorStyle::None
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PointerProfile {
    pub name: String,
    pub enabled: bool,
    pub halo_enabled: bool,
    pub halo_radius: f32,
    pub halo_thickness: f32,
    pub halo_color: Rgba,
    pub halo_fill: Rgba,
    pub ripples_enabled: bool,
    pub ripple_max_radius: f32,
    pub ripple_lmb_color: Rgba,
    pub ripple_rmb_color: Rgba,
    pub ripple_mmb_color: Rgba,
    pub cursor_style: CustomCursorStyle,
    pub cursor_size: f32,
    pub cursor_color: Rgba,
    #[serde(default)]
    pub cursor_image_path: Option<String>,
    pub trail_enabled: bool,
    pub trail_color: Rgba,
    pub spotlight_enabled: bool,
    pub spotlight_radius: f32,
    pub spotlight_dim_alpha: f32,
}

impl PointerProfile {
    pub fn default_profiles() -> Vec<Self> {
        vec![
            Self {
                name: "Off (Clean)".to_string(),
                enabled: false,
                halo_enabled: false,
                halo_radius: 22.0,
                halo_thickness: 2.0,
                halo_color: Rgba::new(0.28, 0.62, 1.0, 0.85),
                halo_fill: Rgba::new(0.28, 0.62, 1.0, 0.14),
                ripples_enabled: false,
                ripple_max_radius: 36.0,
                ripple_lmb_color: Rgba::new(0.28, 0.62, 1.0, 0.90),
                ripple_rmb_color: Rgba::new(0.98, 0.52, 0.18, 0.90),
                ripple_mmb_color: Rgba::new(0.26, 0.86, 0.54, 0.90),
                cursor_style: CustomCursorStyle::None,
                cursor_size: 16.0,
                cursor_color: Rgba::new(1.0, 0.84, 0.15, 0.95),
                cursor_image_path: None,
                trail_enabled: false,
                trail_color: Rgba::new(0.35, 0.72, 1.0, 0.65),
                spotlight_enabled: false,
                spotlight_radius: 130.0,
                spotlight_dim_alpha: 0.55,
            },
            Self {
                name: "Tutorial Halo + Ripples".to_string(),
                enabled: true,
                halo_enabled: true,
                halo_radius: 22.0,
                halo_thickness: 2.2,
                halo_color: Rgba::new(1.0, 0.82, 0.14, 0.90),
                halo_fill: Rgba::new(1.0, 0.82, 0.14, 0.16),
                ripples_enabled: true,
                ripple_max_radius: 40.0,
                ripple_lmb_color: Rgba::new(0.28, 0.62, 1.0, 0.92),
                ripple_rmb_color: Rgba::new(0.98, 0.52, 0.18, 0.92),
                ripple_mmb_color: Rgba::new(0.26, 0.86, 0.54, 0.92),
                cursor_style: CustomCursorStyle::None,
                cursor_size: 16.0,
                cursor_color: Rgba::new(1.0, 0.82, 0.14, 0.95),
                cursor_image_path: None,
                trail_enabled: false,
                trail_color: Rgba::new(1.0, 0.82, 0.14, 0.55),
                spotlight_enabled: false,
                spotlight_radius: 130.0,
                spotlight_dim_alpha: 0.55,
            },
            Self {
                name: "CAD Precision Crosshair".to_string(),
                enabled: true,
                halo_enabled: true,
                halo_radius: 18.0,
                halo_thickness: 1.6,
                halo_color: Rgba::new(0.28, 0.68, 1.0, 0.85),
                halo_fill: Rgba::new(0.28, 0.68, 1.0, 0.08),
                ripples_enabled: true,
                ripple_max_radius: 34.0,
                ripple_lmb_color: Rgba::new(0.28, 0.68, 1.0, 0.95),
                ripple_rmb_color: Rgba::new(0.98, 0.45, 0.20, 0.95),
                ripple_mmb_color: Rgba::new(0.30, 0.90, 0.60, 0.95),
                cursor_style: CustomCursorStyle::Crosshair,
                cursor_size: 20.0,
                cursor_color: Rgba::new(0.45, 0.85, 1.0, 0.95),
                cursor_image_path: None,
                trail_enabled: true,
                trail_color: Rgba::new(0.35, 0.75, 1.0, 0.65),
                spotlight_enabled: false,
                spotlight_radius: 130.0,
                spotlight_dim_alpha: 0.55,
            },
            Self {
                name: "Presentation Spotlight".to_string(),
                enabled: true,
                halo_enabled: true,
                halo_radius: 34.0,
                halo_thickness: 3.0,
                halo_color: Rgba::new(1.0, 0.54, 0.18, 0.95),
                halo_fill: Rgba::new(1.0, 0.54, 0.18, 0.12),
                ripples_enabled: true,
                ripple_max_radius: 48.0,
                ripple_lmb_color: Rgba::new(1.0, 0.82, 0.18, 0.95),
                ripple_rmb_color: Rgba::new(0.98, 0.36, 0.24, 0.95),
                ripple_mmb_color: Rgba::new(0.32, 0.88, 0.58, 0.95),
                cursor_style: CustomCursorStyle::HighContrastRing,
                cursor_size: 22.0,
                cursor_color: Rgba::new(1.0, 1.0, 1.0, 0.95),
                cursor_image_path: None,
                trail_enabled: true,
                trail_color: Rgba::new(1.0, 0.62, 0.24, 0.60),
                spotlight_enabled: true,
                spotlight_radius: 145.0,
                spotlight_dim_alpha: 0.52,
            },
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PointerConfig {
    pub active_profile: usize,
    pub profiles: Vec<PointerProfile>,
}

impl Default for PointerConfig {
    fn default() -> Self {
        Self {
            active_profile: 0,
            profiles: PointerProfile::default_profiles(),
        }
    }
}

impl PointerConfig {
    pub fn current(&self) -> Option<&PointerProfile> {
        self.profiles.get(self.active_profile)
    }

    pub fn cycle_next(&mut self) -> usize {
        if self.profiles.is_empty() {
            self.active_profile = 0;
        } else {
            self.active_profile = (self.active_profile + 1) % self.profiles.len();
        }
        self.active_profile
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ZoomMode {
    LiveInteractive,
    FreezeFrame,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoomConfig {
    pub mode: ZoomMode,
    pub default_scale: f32,
    pub smoothness: f32,
    #[serde(default = "default_deadzone")]
    pub deadzone_px: f32,
}

fn default_deadzone() -> f32 {
    90.0
}

impl Default for ZoomConfig {
    fn default() -> Self {
        Self {
            mode: ZoomMode::LiveInteractive,
            default_scale: 2.0,
            smoothness: 0.16,
            deadzone_px: 90.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanelConfig {
    pub enabled: bool,
    pub padding: f32,
    pub corner_radius: f32,
    pub border_width: f32,
    /// Optional sideways-only minimum width stretch (in DIPs, 0.0 = auto-fit content tightly).
    #[serde(default)]
    pub extra_width_dip: f32,
}

impl Default for PanelConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            padding: 14.0,
            corner_radius: 16.0,
            border_width: 1.4,
            extra_width_dip: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObsWindowConfig {
    pub enabled: bool,
    pub width: u32,
    pub height: u32,
}

impl Default for ObsWindowConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            width: 860,
            height: 280,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HotkeyBinding {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: String,
}

impl HotkeyBinding {
    pub fn new(ctrl: bool, alt: bool, shift: bool, key: &str) -> Self {
        Self {
            ctrl,
            alt,
            shift,
            key: key.to_uppercase(),
        }
    }

    pub fn display_string(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        let mut s = parts.join(" + ");
        if !s.is_empty() && !self.key.is_empty() {
            s.push_str(" + ");
        }
        s.push_str(&self.key);
        s
    }

    pub fn to_vk(&self) -> Option<u32> {
        let k = self.key.trim().to_uppercase();
        if k.len() == 1 {
            let b = k.as_bytes()[0];
            if b.is_ascii_alphanumeric() {
                return Some(b as u32);
            }
            if b == b'=' || b == b'+' {
                return Some(0xBB); // VK_OEM_PLUS
            }
            if b == b'-' {
                return Some(0xBD); // VK_OEM_MINUS
            }
        }
        if let Some(rest) = k.strip_prefix('F') {
            if let Ok(n) = rest.parse::<u32>() {
                if (1..=12).contains(&n) {
                    return Some(0x70 + (n - 1)); // VK_F1..VK_F12
                }
            }
        }
        None
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotkeysConfig {
    /// Quick smooth cursor zoom in Live Interactive mode
    pub zoom_quick: HotkeyBinding,
    /// Quick smooth cursor zoom in Freeze-Frame + Draw Pen mode
    #[serde(default = "default_zoom_freeze_quick")]
    pub zoom_freeze_quick: HotkeyBinding,
    /// Drag-to-select region zoom in Live Interactive mode
    pub zoom_region: HotkeyBinding,
    /// Drag-to-select region zoom in Freeze-Frame + Draw Pen mode
    #[serde(default = "default_zoom_freeze_region")]
    pub zoom_freeze_region: HotkeyBinding,
    /// Full-screen 1.0x Freehand Chalkboard / Annotate mode (no zoom)
    #[serde(default = "default_annotate_screen")]
    pub annotate_screen: HotkeyBinding,
    /// Standalone Presentation Spotlight flash toggle
    #[serde(default = "default_spotlight_flash")]
    pub toggle_spotlight: HotkeyBinding,
    pub zoom_toggle_mode: HotkeyBinding,
    pub zoom_in: HotkeyBinding,
    pub zoom_out: HotkeyBinding,
    pub open_studio: HotkeyBinding,
    pub toggle_lock: HotkeyBinding,
    #[serde(default = "default_pause_hk")]
    pub toggle_pause: HotkeyBinding,
    pub toggle_obs: HotkeyBinding,
    pub pointer_cycle: HotkeyBinding,
    pub toggle_visible: HotkeyBinding,
    pub cycle_theme: HotkeyBinding,
    pub cycle_mouse_style: HotkeyBinding,
    pub quit: HotkeyBinding,
}

fn default_pause_hk() -> HotkeyBinding {
    HotkeyBinding::new(true, true, false, "B")
}

fn default_zoom_freeze_quick() -> HotkeyBinding {
    HotkeyBinding::new(true, true, false, "F")
}

fn default_zoom_freeze_region() -> HotkeyBinding {
    HotkeyBinding::new(true, true, false, "D")
}

fn default_annotate_screen() -> HotkeyBinding {
    HotkeyBinding::new(true, true, false, "A")
}

fn default_spotlight_flash() -> HotkeyBinding {
    HotkeyBinding::new(true, true, false, "K")
}

impl Default for HotkeysConfig {
    fn default() -> Self {
        // Conflict-free defaults (avoids NVIDIA GeForce Experience Alt+Z!)
        Self {
            zoom_quick: HotkeyBinding::new(true, true, false, "Z"),
            zoom_freeze_quick: default_zoom_freeze_quick(),
            zoom_region: HotkeyBinding::new(true, true, false, "X"),
            zoom_freeze_region: default_zoom_freeze_region(),
            annotate_screen: default_annotate_screen(),
            toggle_spotlight: default_spotlight_flash(),
            zoom_toggle_mode: HotkeyBinding::new(true, true, true, "F"),
            zoom_in: HotkeyBinding::new(true, true, false, "="),
            zoom_out: HotkeyBinding::new(true, true, false, "-"),
            open_studio: HotkeyBinding::new(true, true, false, "S"),
            toggle_lock: HotkeyBinding::new(true, true, false, "L"),
            toggle_pause: default_pause_hk(),
            toggle_obs: HotkeyBinding::new(true, true, false, "O"),
            pointer_cycle: HotkeyBinding::new(true, true, false, "P"),
            toggle_visible: HotkeyBinding::new(true, true, false, "H"),
            cycle_theme: HotkeyBinding::new(true, true, false, "T"),
            cycle_mouse_style: HotkeyBinding::new(true, true, false, "M"),
            quit: HotkeyBinding::new(true, true, false, "Q"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppProfileRule {
    pub process_pattern: String,
    pub preset_name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub theme: ThemePreset,
    #[serde(default)]
    pub custom_theme: CustomThemeOverrides,
    #[serde(default)]
    pub panel: PanelConfig,
    pub mouse_widget: MouseWidgetConfig,
    pub key_pills: KeyPillsConfig,
    #[serde(default)]
    pub mini_keyboard: MiniKeyboardConfig,
    #[serde(default)]
    pub pointer: PointerConfig,
    pub zoom: ZoomConfig,
    #[serde(default)]
    pub hotkeys: HotkeysConfig,
    #[serde(default)]
    pub obs_window: ObsWindowConfig,
    #[serde(default)]
    pub locked_click_through: bool,
    /// Shows on-overlay drag handle, resize grips, and quick-action bar (Shortcuts, Zoom, Pause, Lock, Hide).
    /// Enabled by default so moving, resizing, and viewing shortcuts work immediately; can be hidden anytime.
    #[serde(default = "default_true")]
    pub show_overlay_controls: bool,
    /// Optional live Clicks-Per-Second (CPS) & Keys-Per-Minute (KPM) mini-badge.
    #[serde(default)]
    pub show_metrics: bool,
    /// Per-app auto-profile switching rules (e.g. "blender" -> "blender-tutorial").
    #[serde(default)]
    pub auto_profiles: Vec<AppProfileRule>,
    #[serde(default)]
    pub window_x: Option<i32>,
    #[serde(default)]
    pub window_y: Option<i32>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: ThemePreset::BlenderMinimal,
            custom_theme: CustomThemeOverrides::default(),
            panel: PanelConfig::default(),
            mouse_widget: MouseWidgetConfig::default(),
            key_pills: KeyPillsConfig::default(),
            mini_keyboard: MiniKeyboardConfig::default(),
            pointer: PointerConfig::default(),
            zoom: ZoomConfig::default(),
            hotkeys: HotkeysConfig::default(),
            obs_window: ObsWindowConfig::default(),
            locked_click_through: false,
            show_overlay_controls: true,
            show_metrics: false,
            auto_profiles: Vec::new(),
            window_x: None,
            window_y: None,
        }
    }
}

impl AppConfig {
    pub fn resolved_theme(&self) -> ThemeTokens {
        let mut t = self.theme.tokens();
        if self.custom_theme.enabled {
            if let Some(c) = self.custom_theme.panel_bg {
                t.panel_bg = c;
            }
            if let Some(c) = self.custom_theme.panel_border {
                t.panel_border = c;
            }
            if let Some(c) = self.custom_theme.mouse_active {
                t.mouse_active = c;
                t.pill_repeat_bg = c;
            }
            if let Some(c) = self.custom_theme.mouse_scroll_accent {
                t.mouse_scroll_accent = c;
            }
            if let Some(c) = self.custom_theme.mouse_stroke {
                t.mouse_stroke = c;
            }
            if let Some(c) = self.custom_theme.pill_text {
                t.pill_text = c;
            }
            if let Some(sw) = self.custom_theme.stroke_width {
                t.stroke_width = sw.clamp(0.8, 5.0);
            }
            if let Some(pr) = self.custom_theme.pill_radius {
                t.pill_radius = pr.clamp(0.0, 24.0);
            }
            if let Some(kr) = self.custom_theme.key_radius {
                t.key_radius = kr.clamp(0.0, 16.0);
            }
        }
        t
    }

    pub fn load_or_default(path: &Path) -> Self {
        if let Ok(raw) = fs::read_to_string(path) {
            if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw) {
                if cfg.pointer.profiles.is_empty() {
                    cfg.pointer.profiles = PointerProfile::default_profiles();
                }
                if cfg.pointer.active_profile >= cfg.pointer.profiles.len() {
                    cfg.pointer.active_profile = 0;
                }
                return cfg;
            }
        }
        Self::default()
    }

    /// Atomic temp-file + retry save that prevents Windows `os error 5` / sharing violations
    /// when the overlay and Settings Studio access `config.json` simultaneously.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| format!("Cannot create config dir: {e}"))?;
            }
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let pid = std::process::id();
        let tmp_name = format!(
            "{}.tmp.{pid}",
            path.file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("config.json")
        );
        let tmp_path = path.with_file_name(tmp_name);

        let mut last_err = String::new();
        for attempt in 0..6 {
            if let Err(e) = fs::write(&tmp_path, &json) {
                last_err = format!("{e}");
                std::thread::sleep(std::time::Duration::from_millis(15 * (attempt + 1)));
                continue;
            }
            // On Windows, fs::rename may fail if target is briefly opened by the overlay or AV;
            // retry cleanly and fall back to direct copy+remove if needed.
            if fs::rename(&tmp_path, path).is_ok() {
                return Ok(());
            }
            if fs::write(path, &json).is_ok() {
                let _ = fs::remove_file(&tmp_path);
                return Ok(());
            }
            last_err = "File busy (Access denied)".to_string();
            std::thread::sleep(std::time::Duration::from_millis(20 * (attempt + 1)));
        }
        let _ = fs::remove_file(&tmp_path);
        Err(format!(
            "Could not write {} ({last_err})",
            path.display()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_config_save_and_reload_roundtrip() {
        let mut dir = std::env::temp_dir();
        dir.push(format!("keypulse_cfg_test_{}", std::process::id()));
        let cfg_path = dir.join("config.json");

        let mut cfg = AppConfig::default();
        cfg.mouse_widget.style = MouseStyle::GamingMouse;
        cfg.panel.extra_width_dip = 140.0;
        cfg.key_pills.dwell_seconds = 4.5;
        cfg.save(&cfg_path).expect("save should succeed");

        let loaded = AppConfig::load_or_default(&cfg_path);
        assert_eq!(loaded.mouse_widget.style, MouseStyle::GamingMouse);
        assert!((loaded.panel.extra_width_dip - 140.0).abs() < 0.01);
        assert!((loaded.key_pills.dwell_seconds - 4.5).abs() < 0.01);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn hotkey_binding_parses_letters_function_keys_and_symbols() {
        assert_eq!(HotkeyBinding::new(true, true, false, "z").to_vk(), Some(b'Z' as u32));
        assert_eq!(HotkeyBinding::new(false, true, false, "F9").to_vk(), Some(0x78));
        assert_eq!(HotkeyBinding::new(true, true, false, "=").to_vk(), Some(0xBB));
        assert_eq!(HotkeyBinding::new(true, true, false, "-").to_vk(), Some(0xBD));
    }
}
