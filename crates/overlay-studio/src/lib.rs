mod win_helpers;

use eframe::egui;
use overlay_core::config::{
    AppConfig, AppProfileRule, CustomCursorStyle, HotkeyBinding, HotkeysConfig, KeyboardLayout,
    KeyboardPlacement, MouseStyle, PillLayoutDirection, Rgba, ThemePreset, ZoomMode,
};
use overlay_core::presets;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const WM_APP_RELOAD_CONFIG: u32 = 0x8000 + 25;

// Refined Pro Studio Dark Palette
const BG_CANVAS: egui::Color32 = egui::Color32::from_rgb(13, 15, 20);
const BG_SIDEBAR: egui::Color32 = egui::Color32::from_rgb(18, 21, 28);
const BG_CARD: egui::Color32 = egui::Color32::from_rgb(24, 28, 37);
const BG_CARD_ALT: egui::Color32 = egui::Color32::from_rgb(30, 35, 46);
const BORDER_SUBTLE: egui::Color32 = egui::Color32::from_rgb(42, 48, 62);
const ACCENT_BLUE: egui::Color32 = egui::Color32::from_rgb(59, 130, 246);
const ACCENT_SOFT: egui::Color32 = egui::Color32::from_rgba_premultiplied(59, 130, 246, 38);
const TEXT_MUTED: egui::Color32 = egui::Color32::from_rgb(148, 158, 178);
const TEXT_SUCCESS: egui::Color32 = egui::Color32::from_rgb(74, 222, 128);
const TEXT_WARN: egui::Color32 = egui::Color32::from_rgb(251, 191, 36);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StudioTab {
    General,
    Devices,
    Appearance,
    Pointers,
    Zoom,
    Shortcuts,
    Presets,
}

impl StudioTab {
    fn label(self) -> &'static str {
        match self {
            StudioTab::General => "Layout & Timing",
            StudioTab::Devices => "Mouse & Keyboard",
            StudioTab::Appearance => "Style & Colors",
            StudioTab::Pointers => "Pointer Profiles",
            StudioTab::Zoom => "Screen Zoom",
            StudioTab::Shortcuts => "Shortcuts",
            StudioTab::Presets => "Presets",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            StudioTab::General => "◫",
            StudioTab::Devices => "⌨",
            StudioTab::Appearance => "◐",
            StudioTab::Pointers => "◎",
            StudioTab::Zoom => "⌕",
            StudioTab::Shortcuts => "⚡",
            StudioTab::Presets => "◧",
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            StudioTab::General => {
                "Keystroke stay duration, privacy mode, startup, scale, and OBS capture window."
            }
            StudioTab::Devices => {
                "Mouse templates, custom PNG skin importer, and optional NohBoard keyboard layouts (L/R/T/B)."
            }
            StudioTab::Appearance => {
                "Customize themes, colors, corner roundness, borders, and typography."
            }
            StudioTab::Pointers => {
                "Configure hotkey-switchable cursor halos, click ripples, crosshairs, custom PNG pointers & spotlights."
            }
            StudioTab::Zoom => {
                "Fine-tune multi-monitor smooth zoom, drag-to-select region zoom & freeze-frame drawing pen."
            }
            StudioTab::Shortcuts => {
                "View all active shortcuts at a glance and click Record to rebind any hotkey live."
            }
            StudioTab::Presets => {
                "Save, load, export, and import complete overlay setups in one click."
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HotkeySlot {
    ZoomQuick,
    ZoomFreezeQuick,
    ZoomRegion,
    ZoomFreezeRegion,
    ZoomToggleMode,
    ZoomIn,
    ZoomOut,
    AnnotateScreen,
    ToggleSpotlight,
    TogglePause,
    ToggleLock,
    OpenStudio,
    ToggleObs,
    PointerCycle,
    ToggleVisible,
    CycleTheme,
    CycleMouseStyle,
    Quit,
}

#[derive(Default)]
struct SkinImporterDraft {
    skin_name: String,
    idle_png: Option<PathBuf>,
    lmb_png: Option<PathBuf>,
    rmb_png: Option<PathBuf>,
    mmb_png: Option<PathBuf>,
    scroll_up_png: Option<PathBuf>,
    scroll_down_png: Option<PathBuf>,
}

pub fn run_studio(
    config_path: PathBuf,
    assets_dir: PathBuf,
    owner_hwnd: Option<isize>,
    initial_tab: Option<&str>,
) -> Result<(), String> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([880.0, 640.0])
            .with_min_inner_size([720.0, 500.0])
            .with_title("KeyPulse Studio — Preferences"),
        ..Default::default()
    };

    let app = StudioApp::new(config_path, assets_dir, owner_hwnd, initial_tab);
    eframe::run_native(
        "KeyPulse Studio",
        options,
        Box::new(|cc| {
            configure_studio_visuals(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| format!("Failed to launch Settings Studio: {e}"))
}

fn configure_studio_visuals(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_rounding = egui::Rounding::same(12.0);
    visuals.panel_fill = BG_CANVAS;
    visuals.extreme_bg_color = egui::Color32::from_rgb(10, 12, 16);
    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.noninteractive.rounding = egui::Rounding::same(8.0);
    visuals.widgets.inactive.bg_fill = BG_CARD_ALT;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.inactive.rounding = egui::Rounding::same(7.0);
    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(42, 49, 64);
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, ACCENT_BLUE);
    visuals.widgets.hovered.rounding = egui::Rounding::same(7.0);
    visuals.widgets.active.bg_fill = ACCENT_BLUE;
    visuals.widgets.active.rounding = egui::Rounding::same(7.0);
    visuals.selection.bg_fill = ACCENT_BLUE;
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, egui::Color32::WHITE);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.slider_width = 220.0;
    ctx.set_style(style);
}

fn section_card(ui: &mut egui::Ui, title: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::none()
        .fill(BG_CARD)
        .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::symmetric(16.0, 14.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(title)
                    .size(14.5)
                    .strong()
                    .color(egui::Color32::from_rgb(235, 240, 250)),
            );
            ui.add_space(6.0);
            add_contents(ui);
        });
    ui.add_space(10.0);
}

fn rgba_to_c32(c: Rgba) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(
        (c.r * 255.0) as u8,
        (c.g * 255.0) as u8,
        (c.b * 255.0) as u8,
        (c.a * 255.0) as u8,
    )
}

fn selectable_tile(
    ui: &mut egui::Ui,
    selected: bool,
    title: &str,
    desc: &str,
    width: f32,
) -> bool {
    let fill = if selected { ACCENT_SOFT } else { BG_CARD_ALT };
    let stroke = if selected {
        egui::Stroke::new(1.5_f32, ACCENT_BLUE)
    } else {
        egui::Stroke::new(1.0_f32, BORDER_SUBTLE)
    };
    let resp = egui::Frame::none()
        .fill(fill)
        .stroke(stroke)
        .rounding(egui::Rounding::same(8.0))
        .inner_margin(egui::Margin::symmetric(12.0, 10.0))
        .show(ui, |ui| {
            ui.set_width(width);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(if selected { "●" } else { "○" })
                        .color(if selected { ACCENT_BLUE } else { TEXT_MUTED })
                        .size(12.0),
                );
                ui.label(
                    egui::RichText::new(title)
                        .strong()
                        .size(13.0)
                        .color(egui::Color32::from_rgb(240, 244, 252)),
                );
            });
            if !desc.is_empty() {
                ui.add_space(2.0);
                ui.label(egui::RichText::new(desc).size(11.0).color(TEXT_MUTED));
            }
        });
    ui.interact(resp.response.rect, resp.response.id, egui::Sense::click())
        .clicked()
}

struct StudioApp {
    config: AppConfig,
    config_path: PathBuf,
    base_dir: PathBuf,
    assets_dir: PathBuf,
    owner_hwnd: Option<isize>,
    tab: StudioTab,
    editing_profile_idx: usize,
    recording_hotkey: Option<HotkeySlot>,
    start_with_windows: bool,
    skin_draft: SkinImporterDraft,
    new_preset_name: String,
    new_rule_pattern: String,
    new_rule_preset: String,
    available_presets: Vec<String>,
    available_skins: Vec<String>,
    dirty: bool,
    last_edit: Instant,
    status_msg: Option<(String, bool)>,
}

impl StudioApp {
    fn new(
        config_path: PathBuf,
        assets_dir: PathBuf,
        owner_hwnd: Option<isize>,
        initial_tab: Option<&str>,
    ) -> Self {
        let config = AppConfig::load_or_default(&config_path);
        let base_dir = config_path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        let available_presets = presets::list_presets(&base_dir);
        let available_skins = scan_skins(&assets_dir);
        let editing_profile_idx = config.pointer.active_profile;
        let start_with_windows = win_helpers::is_start_with_windows();
        let tab = match initial_tab {
            Some("shortcuts") => StudioTab::Shortcuts,
            Some("zoom") => StudioTab::Zoom,
            Some("pointers") => StudioTab::Pointers,
            Some("style") => StudioTab::Appearance,
            Some("devices") => StudioTab::Devices,
            _ => StudioTab::General,
        };

        Self {
            config,
            config_path,
            base_dir,
            assets_dir,
            owner_hwnd,
            tab,
            editing_profile_idx,
            recording_hotkey: None,
            start_with_windows,
            skin_draft: SkinImporterDraft::default(),
            new_preset_name: String::new(),
            new_rule_pattern: String::new(),
            new_rule_preset: available_presets.first().cloned().unwrap_or_default(),
            available_presets,
            available_skins,
            dirty: false,
            last_edit: Instant::now(),
            status_msg: None,
        }
    }

    fn commit_live(&mut self, explicit: bool) {
        match self.config.save(&self.config_path) {
            Ok(_) => {
                self.dirty = false;
                notify_owner_reload(self.owner_hwnd);
                let msg = if explicit {
                    "✓ Settings saved & applied"
                } else {
                    "✓ Synced live"
                };
                self.status_msg = Some((msg.to_string(), false));
            }
            Err(err) => {
                self.status_msg = Some((format!("Save error: {err}"), true));
            }
        }
    }

    fn hotkey_mut(&mut self, slot: HotkeySlot) -> &mut HotkeyBinding {
        match slot {
            HotkeySlot::ZoomQuick => &mut self.config.hotkeys.zoom_quick,
            HotkeySlot::ZoomFreezeQuick => &mut self.config.hotkeys.zoom_freeze_quick,
            HotkeySlot::ZoomRegion => &mut self.config.hotkeys.zoom_region,
            HotkeySlot::ZoomFreezeRegion => &mut self.config.hotkeys.zoom_freeze_region,
            HotkeySlot::ZoomToggleMode => &mut self.config.hotkeys.zoom_toggle_mode,
            HotkeySlot::ZoomIn => &mut self.config.hotkeys.zoom_in,
            HotkeySlot::ZoomOut => &mut self.config.hotkeys.zoom_out,
            HotkeySlot::AnnotateScreen => &mut self.config.hotkeys.annotate_screen,
            HotkeySlot::ToggleSpotlight => &mut self.config.hotkeys.toggle_spotlight,
            HotkeySlot::TogglePause => &mut self.config.hotkeys.toggle_pause,
            HotkeySlot::ToggleLock => &mut self.config.hotkeys.toggle_lock,
            HotkeySlot::OpenStudio => &mut self.config.hotkeys.open_studio,
            HotkeySlot::ToggleObs => &mut self.config.hotkeys.toggle_obs,
            HotkeySlot::PointerCycle => &mut self.config.hotkeys.pointer_cycle,
            HotkeySlot::ToggleVisible => &mut self.config.hotkeys.toggle_visible,
            HotkeySlot::CycleTheme => &mut self.config.hotkeys.cycle_theme,
            HotkeySlot::CycleMouseStyle => &mut self.config.hotkeys.cycle_mouse_style,
            HotkeySlot::Quit => &mut self.config.hotkeys.quit,
        }
    }

    fn capture_recorded_hotkey(&mut self, ctx: &egui::Context) -> bool {
        let Some(slot) = self.recording_hotkey else {
            return false;
        };

        let mut captured: Option<HotkeyBinding> = None;
        let mut cancel = false;
        ctx.input(|i| {
            for ev in &i.events {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = ev
                {
                    if *key == egui::Key::Escape {
                        cancel = true;
                        return;
                    }
                    if let Some(kstr) = egui_key_to_label(*key) {
                        captured = Some(HotkeyBinding::new(
                            modifiers.ctrl || modifiers.command,
                            modifiers.alt,
                            modifiers.shift,
                            kstr,
                        ));
                        return;
                    }
                }
            }
        });

        if cancel {
            self.recording_hotkey = None;
            self.status_msg = Some(("Hotkey recording cancelled".to_string(), false));
            return false;
        }
        if let Some(binding) = captured {
            let disp = binding.display_string();
            *self.hotkey_mut(slot) = binding;
            self.recording_hotkey = None;
            self.status_msg = Some((format!("✓ Recorded shortcut: {disp}"), false));
            return true;
        }
        false
    }

    fn create_custom_skin_pack(&mut self) -> Result<String, String> {
        let raw_name = self.skin_draft.skin_name.trim();
        let slug: String = raw_name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        let slug = slug.trim_matches('-').to_string();
        if slug.is_empty() {
            return Err("Please enter a name for your custom mouse skin.".to_string());
        }
        if self.skin_draft.idle_png.is_none()
            && self.skin_draft.lmb_png.is_none()
            && self.skin_draft.rmb_png.is_none()
        {
            return Err("Please pick at least one PNG (e.g. Idle or LMB).".to_string());
        }

        let target_dir = self.assets_dir.join("skins").join(&slug);
        std::fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;

        let mut sprites: HashMap<String, Option<String>> = HashMap::new();
        let copy_slot = |key: &str, src: &Option<PathBuf>, map: &mut HashMap<String, Option<String>>| -> Result<(), String> {
            if let Some(src_path) = src {
                let dst_name = format!("mouse_{key}.png");
                let dst_path = target_dir.join(&dst_name);
                std::fs::copy(src_path, &dst_path).map_err(|e| format!("Copy failed: {e}"))?;
                map.insert(key.to_string(), Some(dst_name));
            } else {
                map.insert(key.to_string(), None);
            }
            Ok(())
        };

        copy_slot("idle", &self.skin_draft.idle_png, &mut sprites)?;
        copy_slot("lmb", &self.skin_draft.lmb_png, &mut sprites)?;
        copy_slot("rmb", &self.skin_draft.rmb_png, &mut sprites)?;
        copy_slot("mmb", &self.skin_draft.mmb_png, &mut sprites)?;
        copy_slot("scroll_up", &self.skin_draft.scroll_up_png, &mut sprites)?;
        copy_slot("scroll_down", &self.skin_draft.scroll_down_png, &mut sprites)?;

        let manifest = serde_json::json!({
            "id": slug,
            "name": raw_name,
            "mode": "state_sprites",
            "aspect_ratio": 1.0,
            "sprites": sprites,
        });
        let json = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
        std::fs::write(target_dir.join("skin.json"), json).map_err(|e| e.to_string())?;

        self.available_skins = scan_skins(&self.assets_dir);
        self.config.mouse_widget.style = MouseStyle::CustomSkin {
            skin_id: slug.clone(),
        };
        self.skin_draft = SkinImporterDraft::default();
        Ok(slug)
    }
}

fn egui_key_to_label(key: egui::Key) -> Option<&'static str> {
    use egui::Key::*;
    Some(match key {
        A => "A",
        B => "B",
        C => "C",
        D => "D",
        E => "E",
        F => "F",
        G => "G",
        H => "H",
        I => "I",
        J => "J",
        K => "K",
        L => "L",
        M => "M",
        N => "N",
        O => "O",
        P => "P",
        Q => "Q",
        R => "R",
        S => "S",
        T => "T",
        U => "U",
        V => "V",
        W => "W",
        X => "X",
        Y => "Y",
        Z => "Z",
        Num0 => "0",
        Num1 => "1",
        Num2 => "2",
        Num3 => "3",
        Num4 => "4",
        Num5 => "5",
        Num6 => "6",
        Num7 => "7",
        Num8 => "8",
        Num9 => "9",
        F1 => "F1",
        F2 => "F2",
        F3 => "F3",
        F4 => "F4",
        F5 => "F5",
        F6 => "F6",
        F7 => "F7",
        F8 => "F8",
        F9 => "F9",
        F10 => "F10",
        F11 => "F11",
        F12 => "F12",
        Equals | Plus => "=",
        Minus => "-",
        _ => return None,
    })
}

fn scan_skins(assets_dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(assets_dir.join("skins")) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() && p.join("skin.json").exists() {
                if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
                    out.push(name.to_string());
                }
            }
        }
    }
    out.sort();
    out
}

fn notify_owner_reload(owner_hwnd: Option<isize>) {
    #[cfg(windows)]
    if let Some(raw) = owner_hwnd {
        use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
        use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
        unsafe {
            let _ = PostMessageW(
                HWND(raw as *mut _),
                WM_APP_RELOAD_CONFIG,
                WPARAM(0),
                LPARAM(0),
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = owner_hwnd;
    }
}

fn edit_rgba(ui: &mut egui::Ui, label: &str, color: &mut Rgba) -> bool {
    let mut arr = color.to_array();
    let mut changed = false;
    ui.horizontal(|ui| {
        if ui
            .color_edit_button_rgba_unmultiplied(&mut arr)
            .changed()
        {
            *color = Rgba::from_array(arr);
            changed = true;
        }
        ui.label(label);
    });
    changed
}

impl eframe::App for StudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut changed = self.capture_recorded_hotkey(ctx);

        // 1. Left Navigation Sidebar
        egui::SidePanel::left("studio_sidebar")
            .resizable(false)
            .exact_width(194.0)
            .frame(
                egui::Frame::none()
                    .fill(BG_SIDEBAR)
                    .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(12.0, 14.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    egui::Frame::none()
                        .fill(ACCENT_BLUE)
                        .rounding(egui::Rounding::same(7.0))
                        .inner_margin(egui::Margin::symmetric(7.0, 4.0))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new("KP")
                                    .strong()
                                    .size(13.0)
                                    .color(egui::Color32::WHITE),
                            );
                        });
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("KeyPulse")
                                .strong()
                                .size(15.0)
                                .color(egui::Color32::WHITE),
                        );
                        ui.label(egui::RichText::new("Studio v1.0").size(10.5).color(TEXT_MUTED));
                    });
                });

                ui.add_space(16.0);

                for tab in [
                    StudioTab::General,
                    StudioTab::Devices,
                    StudioTab::Appearance,
                    StudioTab::Pointers,
                    StudioTab::Zoom,
                    StudioTab::Shortcuts,
                    StudioTab::Presets,
                ] {
                    let active = self.tab == tab;
                    let btn_fill = if active {
                        ACCENT_SOFT
                    } else {
                        egui::Color32::TRANSPARENT
                    };
                    let btn_stroke = if active {
                        egui::Stroke::new(1.0_f32, ACCENT_BLUE)
                    } else {
                        egui::Stroke::NONE
                    };
                    let text_col = if active {
                        egui::Color32::WHITE
                    } else {
                        egui::Color32::from_rgb(190, 200, 218)
                    };

                    let btn = egui::Button::new(
                        egui::RichText::new(format!("{}  {}", tab.icon(), tab.label()))
                            .size(13.0)
                            .color(text_col),
                    )
                    .min_size(egui::vec2(ui.available_width(), 32.0))
                    .fill(btn_fill)
                    .stroke(btn_stroke)
                    .rounding(egui::Rounding::same(8.0));

                    if ui.add(btn).clicked() {
                        self.recording_hotkey = None;
                        self.tab = tab;
                    }
                    ui.add_space(2.0);
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    egui::Frame::none()
                        .fill(BG_CARD)
                        .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
                        .rounding(egui::Rounding::same(8.0))
                        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let kb_status = if self.config.mini_keyboard.enabled {
                                format!(
                                    "{} ({})",
                                    self.config.mini_keyboard.layout.display_name(),
                                    self.config.mini_keyboard.placement.display_name()
                                )
                            } else {
                                "Off".to_string()
                            };
                            ui.label(
                                egui::RichText::new(format!(
                                    "Mouse: {}",
                                    self.config.mouse_widget.style.display_name()
                                ))
                                .size(11.0)
                                .color(TEXT_MUTED),
                            );
                            ui.label(
                                egui::RichText::new(format!("Keyboard: {kb_status}"))
                                    .size(11.0)
                                    .color(TEXT_MUTED),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "Privacy: {}",
                                    if self.config.key_pills.shortcuts_only {
                                        "Shortcuts Only"
                                    } else {
                                        "All Keys"
                                    }
                                ))
                                .size(11.0)
                                .color(if self.config.key_pills.shortcuts_only {
                                    TEXT_WARN
                                } else {
                                    TEXT_MUTED
                                }),
                            );
                        });
                });
            });

        // 2. Bottom Action Footer (Save & Apply + Reset Defaults)
        egui::TopBottomPanel::bottom("studio_footer")
            .frame(
                egui::Frame::none()
                    .fill(BG_SIDEBAR)
                    .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(16.0, 10.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let save_btn = egui::Button::new(
                        egui::RichText::new("💾  Save & Apply")
                            .strong()
                            .size(13.0)
                            .color(egui::Color32::WHITE),
                    )
                    .fill(ACCENT_BLUE)
                    .rounding(egui::Rounding::same(7.0))
                    .min_size(egui::vec2(130.0, 30.0));
                    if ui.add(save_btn).clicked() {
                        self.commit_live(true);
                    }

                    let reset_btn = egui::Button::new(
                        egui::RichText::new("↺  Reset Defaults")
                            .size(12.5)
                            .color(egui::Color32::from_rgb(220, 226, 238)),
                    )
                    .fill(BG_CARD_ALT)
                    .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .rounding(egui::Rounding::same(7.0))
                    .min_size(egui::vec2(124.0, 30.0));
                    if ui.add(reset_btn).clicked() {
                        self.config = AppConfig::default();
                        self.editing_profile_idx = 0;
                        self.recording_hotkey = None;
                        self.commit_live(true);
                        self.status_msg =
                            Some(("↺ Restored all default settings".to_string(), false));
                    }

                    ui.add_space(8.0);
                    if self.dirty {
                        ui.label(
                            egui::RichText::new("● Applying changes...")
                                .size(12.0)
                                .color(TEXT_WARN),
                        );
                    } else if let Some((ref msg, is_err)) = self.status_msg {
                        ui.label(
                            egui::RichText::new(msg)
                                .size(12.0)
                                .color(if is_err {
                                    egui::Color32::from_rgb(248, 113, 113)
                                } else {
                                    TEXT_SUCCESS
                                }),
                        );
                    } else {
                        ui.label(
                            egui::RichText::new("Closing this window frees 100% of its RAM & GPU.")
                                .size(11.5)
                                .color(TEXT_MUTED),
                        );
                    }
                });
            });

        // 3. Main Content Canvas
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(BG_CANVAS)
                    .inner_margin(egui::Margin::symmetric(20.0, 16.0)),
            )
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(self.tab.label())
                        .size(20.0)
                        .strong()
                        .color(egui::Color32::WHITE),
                );
                ui.label(
                    egui::RichText::new(self.tab.subtitle())
                        .size(12.5)
                        .color(TEXT_MUTED),
                );
                ui.add_space(12.0);

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.tab {
                        StudioTab::General => changed |= self.ui_general(ui),
                        StudioTab::Devices => changed |= self.ui_devices(ui),
                        StudioTab::Appearance => changed |= self.ui_appearance(ui),
                        StudioTab::Pointers => changed |= self.ui_pointers(ui),
                        StudioTab::Zoom => changed |= self.ui_zoom(ui),
                        StudioTab::Shortcuts => changed |= self.ui_shortcuts(ui),
                        StudioTab::Presets => changed |= self.ui_presets(ui),
                    });
            });

        if changed {
            self.dirty = true;
            self.last_edit = Instant::now();
        }

        if self.dirty && self.last_edit.elapsed() >= Duration::from_millis(140) {
            self.commit_live(false);
        } else if self.dirty {
            ctx.request_repaint_after(Duration::from_millis(60));
        }
    }
}

impl StudioApp {
    fn ui_general(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;

        section_card(ui, "Keystroke & Action Timing", |ui| {
            changed |= ui
                .add(
                    egui::Slider::new(&mut self.config.key_pills.dwell_seconds, 0.3..=15.0)
                        .text("Stay Time (seconds)")
                        .fixed_decimals(2),
                )
                .changed();
            changed |= ui
                .add(
                    egui::Slider::new(&mut self.config.key_pills.fade_seconds, 0.05..=2.0)
                        .text("Fade-Out Time (seconds)")
                        .fixed_decimals(2),
                )
                .changed();
            changed |= ui
                .add(
                    egui::Slider::new(&mut self.config.key_pills.max_visible, 1..=10)
                        .text("Max Visible Keystroke Pills"),
                )
                .changed();
        });

        section_card(ui, "Privacy, Startup & Input Filter", |ui| {
            changed |= ui
                .checkbox(
                    &mut self.config.key_pills.shortcuts_only,
                    "Shortcuts-Only Privacy Mode (hides plain typing & passwords; shows Ctrl/Alt/Win combos, mouse & special keys)",
                )
                .changed();

            let mut autostart = self.start_with_windows;
            if ui
                .checkbox(&mut autostart, "Start KeyPulse Studio automatically at login")
                .changed()
            {
                match win_helpers::set_start_with_windows(autostart) {
                    Ok(_) => {
                        self.start_with_windows = autostart;
                        self.status_msg = Some((
                            if autostart {
                                "✓ Added to system startup".to_string()
                            } else {
                                "✓ Removed from system startup".to_string()
                            },
                            false,
                        ));
                    }
                    Err(e) => self.status_msg = Some((e, true)),
                }
            }
            changed |= ui
                .checkbox(
                    &mut self.config.show_metrics,
                    "Show Live CPS / KPM Speed Badge (Clicks/sec & Keys/min micro-counter)",
                )
                .changed();
        });

        section_card(ui, "Size, Stretch & Keystroke Flow", |ui| {
            let mut uniform_scale = self.config.mouse_widget.scale;
            if ui
                .add(
                    egui::Slider::new(&mut uniform_scale, 0.55..=2.2)
                        .text("Equal Scale (X & Y Together)")
                        .fixed_decimals(2),
                )
                .changed()
            {
                self.config.mouse_widget.scale = uniform_scale;
                self.config.key_pills.scale = uniform_scale;
                changed = true;
            }
            changed |= ui
                .add(
                    egui::Slider::new(&mut self.config.panel.extra_width_dip, 0.0..=600.0)
                        .text("Stretch Sideways Only (Extra Width px)")
                        .fixed_decimals(0),
                )
                .changed();

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Keystroke Flow:");
                changed |= ui
                    .radio_value(
                        &mut self.config.key_pills.layout_direction,
                        PillLayoutDirection::Horizontal,
                        "Horizontal (Left → Right)",
                    )
                    .changed();
                changed |= ui
                    .radio_value(
                        &mut self.config.key_pills.layout_direction,
                        PillLayoutDirection::Vertical,
                        "Vertical (Bottom → Top)",
                    )
                    .changed();
            });

            ui.add_space(4.0);
            changed |= ui
                .checkbox(&mut self.config.key_pills.enabled, "Show Keystroke Pills")
                .changed();
            changed |= ui
                .checkbox(
                    &mut self.config.key_pills.show_all_mouse_actions,
                    "Write Mouse Actions as Text (LMB, RMB, MMB, X1, X2, Scroll ↑/↓)",
                )
                .changed();
            changed |= ui
                .checkbox(
                    &mut self.config.key_pills.show_live_modifiers,
                    "Show Held Modifier Preview (Ctrl / Shift / Alt)",
                )
                .changed();
            changed |= ui
                .checkbox(
                    &mut self.config.panel.enabled,
                    "Show Active Area Background & Border Card",
                )
                .changed();
            changed |= ui
                .checkbox(
                    &mut self.config.show_overlay_controls,
                    "Show On-Screen Controls (Drag Handle, Resize Grips & Shortcuts Bar)",
                )
                .changed();
            changed |= ui
                .checkbox(
                    &mut self.config.locked_click_through,
                    "Lock Overlay Click-Through (disable dragging on the card)",
                )
                .changed();
        });

        section_card(ui, "OBS Studio Dedicated Transparent Window", |ui| {
            changed |= ui
                .checkbox(
                    &mut self.config.obs_window.enabled,
                    "Enable Dedicated Transparent OBS Capture Window",
                )
                .changed();
            ui.label(
                egui::RichText::new(
                    "OBS Setup: Add Source → Window Capture → 'KeyPulse Studio - OBS Capture' → Capture Method: Windows 10 (1903+) → Allow Transparency.",
                )
                .size(11.5)
                .color(TEXT_MUTED),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut self.config.obs_window.width)
                            .range(360..=1920)
                            .prefix("Width: ")
                            .suffix(" px"),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut self.config.obs_window.height)
                            .range(160..=1080)
                            .prefix("Height: ")
                            .suffix(" px"),
                    )
                    .changed();
            });
        });

        changed
    }

    fn ui_devices(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;

        section_card(ui, "Visual Keyboard Layout (Optional — NohBoard Style)", |ui| {
            changed |= ui
                .checkbox(
                    &mut self.config.mini_keyboard.enabled,
                    "Enable On-Screen Visual Keyboard",
                )
                .changed();

            ui.add_space(6.0);
            let tile_w = ((ui.available_width() - 36.0) * 0.5).max(180.0);
            ui.horizontal_wrapped(|ui| {
                for layout in [
                    KeyboardLayout::GamingWasd,
                    KeyboardLayout::Compact60,
                    KeyboardLayout::FullTkl,
                    KeyboardLayout::FullNumpad,
                ] {
                    let selected = self.config.mini_keyboard.enabled
                        && self.config.mini_keyboard.layout == layout;
                    if selectable_tile(
                        ui,
                        selected,
                        layout.display_name(),
                        layout.description(),
                        tile_w,
                    ) {
                        self.config.mini_keyboard.enabled = true;
                        self.config.mini_keyboard.layout = layout;
                        changed = true;
                    }
                }
            });

            if self.config.mini_keyboard.enabled {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Keyboard Position:").strong());
                    for place in [
                        KeyboardPlacement::Left,
                        KeyboardPlacement::Right,
                        KeyboardPlacement::Top,
                        KeyboardPlacement::Bottom,
                    ] {
                        changed |= ui
                            .radio_value(
                                &mut self.config.mini_keyboard.placement,
                                place,
                                place.display_name(),
                            )
                            .changed();
                    }
                });
                ui.add_space(4.0);
                changed |= ui
                    .add(
                        egui::Slider::new(&mut self.config.mini_keyboard.scale, 0.55..=1.6)
                            .text("Keyboard Size Scale")
                            .fixed_decimals(2),
                    )
                    .changed();
            }
        });

        section_card(ui, "Mouse Template Gallery", |ui| {
            changed |= ui
                .checkbox(&mut self.config.mouse_widget.enabled, "Show Mouse Widget")
                .changed();

            ui.add_space(6.0);
            let tile_w = ((ui.available_width() - 36.0) * 0.5).max(180.0);
            let templates = [
                (
                    MouseStyle::BlenderMinimal,
                    "Blender Minimal",
                    "Ultra-clean Blender Screencast Keys capsule",
                ),
                (
                    MouseStyle::GamingMouse,
                    "Gaming Mouse",
                    "Sculpted triggers, flank accent strips & thumb buttons",
                ),
                (
                    MouseStyle::CadProMouse,
                    "CAD Pro (Ergo)",
                    "MX Master-style thumb wing & precision wheel",
                ),
                (
                    MouseStyle::CompactModern,
                    "Compact Modern",
                    "Low-profile minimalist squircle touch mouse",
                ),
                (
                    MouseStyle::BlenderSoft,
                    "Blender Soft",
                    "Extra-rounded organic pill contour",
                ),
                (
                    MouseStyle::MinimalWire,
                    "Minimal Wire",
                    "Transparent hairline wireframe for dense viewports",
                ),
                (
                    MouseStyle::ClassicSprites,
                    "Classic Sprites",
                    "Bundled custom PNG sprite pack",
                ),
            ];
            ui.horizontal_wrapped(|ui| {
                for (style, title, desc) in templates {
                    let selected = self.config.mouse_widget.style == style;
                    if selectable_tile(ui, selected, title, desc, tile_w) {
                        self.config.mouse_widget.style = style;
                        changed = true;
                    }
                }
            });

            if !self.available_skins.is_empty() {
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new("Custom Skin Packs (assets/skins/):").color(TEXT_MUTED),
                    );
                    for skin in self.available_skins.clone() {
                        let target = MouseStyle::CustomSkin {
                            skin_id: skin.clone(),
                        };
                        if ui
                            .selectable_label(self.config.mouse_widget.style == target, &skin)
                            .clicked()
                        {
                            self.config.mouse_widget.style = target;
                            changed = true;
                        }
                    }
                    if ui.small_button("↻ Refresh").clicked() {
                        self.available_skins = scan_skins(&self.assets_dir);
                    }
                });
            }
        });

        section_card(ui, "Create / Import Custom Mouse PNG Skin", |ui| {
            ui.label(
                egui::RichText::new(
                    "Pick PNG images for your own custom mouse graphic (zero JSON editing required).",
                )
                .size(11.5)
                .color(TEXT_MUTED),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Skin Name:");
                ui.text_edit_singleline(&mut self.skin_draft.skin_name);
            });

            let png_filter = [("PNG Images (*.png)", "*.png")];
            egui::Grid::new("skin_importer_grid")
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    let slots: [(&str, &mut Option<PathBuf>); 6] = [
                        ("Idle / Neutral PNG:", &mut self.skin_draft.idle_png),
                        ("Left Click (LMB) PNG:", &mut self.skin_draft.lmb_png),
                        ("Right Click (RMB) PNG:", &mut self.skin_draft.rmb_png),
                        ("Middle Click (MMB) PNG:", &mut self.skin_draft.mmb_png),
                        ("Scroll Up PNG:", &mut self.skin_draft.scroll_up_png),
                        ("Scroll Down PNG:", &mut self.skin_draft.scroll_down_png),
                    ];
                    for (label, slot) in slots {
                        ui.label(label);
                        if ui.small_button("Browse PNG...").clicked() {
                            if let Some(p) = win_helpers::pick_open_file(label, &png_filter) {
                                *slot = Some(p);
                            }
                        }
                        if let Some(ref p) = slot {
                            let fname = p
                                .file_name()
                                .and_then(|s| s.to_str())
                                .unwrap_or("selected.png");
                            ui.label(egui::RichText::new(fname).color(TEXT_SUCCESS).size(11.5));
                        } else {
                            ui.label(egui::RichText::new("(optional)").color(TEXT_MUTED).size(11.0));
                        }
                        ui.end_row();
                    }
                });

            ui.add_space(6.0);
            if ui.button("✨ Create & Activate Custom Mouse Skin").clicked() {
                match self.create_custom_skin_pack() {
                    Ok(slug) => {
                        self.status_msg =
                            Some((format!("✓ Created & activated custom skin '{slug}'"), false));
                        changed = true;
                    }
                    Err(e) => self.status_msg = Some((e, true)),
                }
            }
        });

        changed
    }

    fn ui_appearance(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;

        let tokens = self.config.resolved_theme();
        section_card(ui, "Live Theme Preview", |ui| {
            egui::Frame::none()
                .fill(rgba_to_c32(tokens.panel_bg))
                .stroke(egui::Stroke::new(
                    self.config.panel.border_width.max(0.5),
                    rgba_to_c32(tokens.panel_border),
                ))
                .rounding(egui::Rounding::same(self.config.panel.corner_radius.min(24.0)))
                .inner_margin(egui::Margin::symmetric(16.0, 12.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        egui::Frame::none()
                            .fill(rgba_to_c32(tokens.mouse_active))
                            .rounding(egui::Rounding::same(6.0))
                            .inner_margin(egui::Margin::symmetric(10.0, 5.0))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new("LMB")
                                        .strong()
                                        .color(rgba_to_c32(tokens.pill_repeat_text)),
                                );
                            });
                        egui::Frame::none()
                            .fill(rgba_to_c32(tokens.pill_key_bg))
                            .stroke(egui::Stroke::new(
                                1.0_f32,
                                rgba_to_c32(tokens.pill_key_border),
                            ))
                            .rounding(egui::Rounding::same(tokens.key_radius))
                            .inner_margin(egui::Margin::symmetric(10.0, 5.0))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new("Ctrl + Shift + S")
                                        .strong()
                                        .color(rgba_to_c32(tokens.pill_text)),
                                );
                            });
                        egui::Frame::none()
                            .fill(rgba_to_c32(tokens.mouse_scroll_accent))
                            .rounding(egui::Rounding::same(10.0))
                            .inner_margin(egui::Margin::symmetric(8.0, 5.0))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new("×3")
                                        .strong()
                                        .color(rgba_to_c32(tokens.pill_repeat_text)),
                                );
                            });
                    });
                });
        });

        section_card(ui, "Theme Presets", |ui| {
            let tile_w = ((ui.available_width() - 36.0) * 0.5).max(180.0);
            ui.horizontal_wrapped(|ui| {
                for preset in [
                    ThemePreset::BlenderMinimal,
                    ThemePreset::BlenderOrange,
                    ThemePreset::MinimalLight,
                    ThemePreset::HighContrast,
                ] {
                    let pt = preset.tokens();
                    let selected = self.config.theme == preset;
                    let resp = egui::Frame::none()
                        .fill(if selected { ACCENT_SOFT } else { BG_CARD_ALT })
                        .stroke(if selected {
                            egui::Stroke::new(1.5_f32, ACCENT_BLUE)
                        } else {
                            egui::Stroke::new(1.0_f32, BORDER_SUBTLE)
                        })
                        .rounding(egui::Rounding::same(8.0))
                        .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                        .show(ui, |ui| {
                            ui.set_width(tile_w);
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(preset.display_name())
                                        .strong()
                                        .color(egui::Color32::WHITE),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        for col in [pt.mouse_active, pt.panel_border, pt.panel_bg] {
                                            let (rect, _) = ui.allocate_exact_size(
                                                egui::vec2(14.0, 14.0),
                                                egui::Sense::hover(),
                                            );
                                            ui.painter().circle_filled(
                                                rect.center(),
                                                6.5,
                                                rgba_to_c32(col),
                                            );
                                            ui.painter().circle_stroke(
                                                rect.center(),
                                                6.5,
                                                egui::Stroke::new(1.0_f32, BORDER_SUBTLE),
                                            );
                                        }
                                    },
                                );
                            });
                        });
                    if ui
                        .interact(resp.response.rect, resp.response.id, egui::Sense::click())
                        .clicked()
                    {
                        self.config.theme = preset;
                        changed = true;
                    }
                }
            });
        });

        section_card(ui, "Shape, Border & Font", |ui| {
            changed |= ui
                .add(
                    egui::Slider::new(&mut self.config.panel.corner_radius, 0.0..=32.0)
                        .text("Card Corner Roundness"),
                )
                .changed();
            changed |= ui
                .add(
                    egui::Slider::new(&mut self.config.panel.border_width, 0.0..=5.0)
                        .text("Card Border Thickness")
                        .fixed_decimals(1),
                )
                .changed();
            changed |= ui
                .add(
                    egui::Slider::new(&mut self.config.panel.padding, 4.0..=32.0)
                        .text("Card Padding"),
                )
                .changed();

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Font Family:");
                changed |= ui
                    .text_edit_singleline(&mut self.config.key_pills.font_family)
                    .changed();
                for font in ["Segoe UI", "Consolas", "Cascadia Code", "Arial"] {
                    if ui.small_button(font).clicked() {
                        self.config.key_pills.font_family = font.to_string();
                        changed = true;
                    }
                }
            });
        });

        section_card(ui, "Custom Color & Stroke Overrides", |ui| {
            changed |= ui
                .checkbox(
                    &mut self.config.custom_theme.enabled,
                    "Enable Custom Color & Stroke Overrides",
                )
                .changed();

            if self.config.custom_theme.enabled {
                ui.add_space(6.0);
                let base = self.config.theme.tokens();
                egui::Grid::new("custom_colors_grid")
                    .spacing([20.0, 6.0])
                    .show(ui, |ui| {
                        let panel_bg = self
                            .config
                            .custom_theme
                            .panel_bg
                            .get_or_insert(base.panel_bg);
                        changed |= edit_rgba(ui, "Panel Background", panel_bg);

                        let panel_border = self
                            .config
                            .custom_theme
                            .panel_border
                            .get_or_insert(base.panel_border);
                        changed |= edit_rgba(ui, "Panel Border", panel_border);
                        ui.end_row();

                        let mouse_active = self
                            .config
                            .custom_theme
                            .mouse_active
                            .get_or_insert(base.mouse_active);
                        changed |= edit_rgba(ui, "Active Button Accent", mouse_active);

                        let scroll_col = self
                            .config
                            .custom_theme
                            .mouse_scroll_accent
                            .get_or_insert(base.mouse_scroll_accent);
                        changed |= edit_rgba(ui, "Scroll Highlight", scroll_col);
                        ui.end_row();

                        let stroke_col = self
                            .config
                            .custom_theme
                            .mouse_stroke
                            .get_or_insert(base.mouse_stroke);
                        changed |= edit_rgba(ui, "Mouse Outline", stroke_col);

                        let pill_text = self
                            .config
                            .custom_theme
                            .pill_text
                            .get_or_insert(base.pill_text);
                        changed |= edit_rgba(ui, "Keystroke Text", pill_text);
                        ui.end_row();
                    });

                ui.add_space(6.0);
                let sw = self
                    .config
                    .custom_theme
                    .stroke_width
                    .get_or_insert(base.stroke_width);
                changed |= ui
                    .add(egui::Slider::new(sw, 0.8..=4.5).text("Mouse Outline Thickness"))
                    .changed();

                let pr = self
                    .config
                    .custom_theme
                    .pill_radius
                    .get_or_insert(base.pill_radius);
                changed |= ui
                    .add(egui::Slider::new(pr, 0.0..=20.0).text("Keystroke Pill Roundness"))
                    .changed();
            }
        });

        changed
    }

    fn ui_pointers(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;

        section_card(ui, "Active Pointer Profile (Ctrl + Alt + 1..4 or Cycle)", |ui| {
            let tile_w = ((ui.available_width() - 36.0) * 0.5).max(180.0);
            ui.horizontal_wrapped(|ui| {
                for idx in 0..self.config.pointer.profiles.len() {
                    let name = self.config.pointer.profiles[idx].name.clone();
                    let active = self.config.pointer.active_profile == idx;
                    let sub = format!("Shortcut: Ctrl + Alt + {}", idx + 1);
                    if selectable_tile(ui, active, &name, &sub, tile_w) {
                        self.editing_profile_idx = idx;
                        self.config.pointer.active_profile = idx;
                        changed = true;
                    }
                }
            });
        });

        if let Some(prof) = self
            .config
            .pointer
            .profiles
            .get_mut(self.editing_profile_idx)
        {
            section_card(ui, "Profile Customization", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Profile Name:");
                    changed |= ui.text_edit_singleline(&mut prof.name).changed();
                });
                changed |= ui
                    .checkbox(&mut prof.enabled, "Enable Pointer Effects for this Profile")
                    .changed();

                ui.separator();
                changed |= ui.checkbox(&mut prof.halo_enabled, "Cursor Halo Ring").changed();
                if prof.halo_enabled {
                    changed |= ui
                        .add(
                            egui::Slider::new(&mut prof.halo_radius, 8.0..=70.0)
                                .text("Halo Radius"),
                        )
                        .changed();
                    changed |= ui
                        .add(
                            egui::Slider::new(&mut prof.halo_thickness, 1.0..=8.0)
                                .text("Halo Thickness"),
                        )
                        .changed();
                    ui.horizontal(|ui| {
                        changed |= edit_rgba(ui, "Ring Color", &mut prof.halo_color);
                        changed |= edit_rgba(ui, "Inner Fill", &mut prof.halo_fill);
                    });
                }

                ui.separator();
                changed |= ui
                    .checkbox(&mut prof.ripples_enabled, "Per-Button Click Ripples")
                    .changed();
                if prof.ripples_enabled {
                    changed |= ui
                        .add(
                            egui::Slider::new(&mut prof.ripple_max_radius, 18.0..=90.0)
                                .text("Ripple Radius"),
                        )
                        .changed();
                    ui.horizontal(|ui| {
                        changed |= edit_rgba(ui, "LMB", &mut prof.ripple_lmb_color);
                        changed |= edit_rgba(ui, "RMB", &mut prof.ripple_rmb_color);
                        changed |= edit_rgba(ui, "MMB", &mut prof.ripple_mmb_color);
                    });
                }

                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.label("Custom Pointer:");
                    changed |= ui
                        .radio_value(&mut prof.cursor_style, CustomCursorStyle::None, "None")
                        .changed();
                    changed |= ui
                        .radio_value(
                            &mut prof.cursor_style,
                            CustomCursorStyle::HighContrastRing,
                            "High-Contrast Ring",
                        )
                        .changed();
                    changed |= ui
                        .radio_value(
                            &mut prof.cursor_style,
                            CustomCursorStyle::Crosshair,
                            "CAD Crosshair",
                        )
                        .changed();
                    changed |= ui
                        .radio_value(
                            &mut prof.cursor_style,
                            CustomCursorStyle::DotPointer,
                            "Dot Pointer",
                        )
                        .changed();
                    changed |= ui
                        .radio_value(
                            &mut prof.cursor_style,
                            CustomCursorStyle::CustomImage,
                            "Custom PNG",
                        )
                        .changed();
                });

                if prof.cursor_style != CustomCursorStyle::None {
                    changed |= ui
                        .add(
                            egui::Slider::new(&mut prof.cursor_size, 12.0..=96.0)
                                .text("Pointer Size"),
                        )
                        .changed();
                    if prof.cursor_style == CustomCursorStyle::CustomImage {
                        ui.horizontal(|ui| {
                            if ui.button("Browse Custom Pointer PNG...").clicked() {
                                if let Some(p) = win_helpers::pick_open_file(
                                    "Choose Custom Pointer PNG",
                                    &[("PNG Images (*.png)", "*.png")],
                                ) {
                                    prof.cursor_image_path = Some(p.to_string_lossy().to_string());
                                    changed = true;
                                }
                            }
                            if let Some(ref p) = prof.cursor_image_path {
                                ui.label(egui::RichText::new(p).size(11.0).color(TEXT_SUCCESS));
                            } else {
                                ui.label(
                                    egui::RichText::new("No PNG selected")
                                        .size(11.0)
                                        .color(TEXT_MUTED),
                                );
                            }
                        });
                    } else {
                        changed |= edit_rgba(ui, "Pointer Color", &mut prof.cursor_color);
                    }
                }

                ui.separator();
                changed |= ui
                    .checkbox(&mut prof.trail_enabled, "Smooth Cursor Motion Trail")
                    .changed();
                if prof.trail_enabled {
                    changed |= edit_rgba(ui, "Trail Color", &mut prof.trail_color);
                }

                changed |= ui
                    .checkbox(&mut prof.spotlight_enabled, "Presentation Dim Spotlight")
                    .changed();
                if prof.spotlight_enabled {
                    changed |= ui
                        .add(
                            egui::Slider::new(&mut prof.spotlight_radius, 50.0..=300.0)
                                .text("Spotlight Radius"),
                        )
                        .changed();
                    changed |= ui
                        .add(
                            egui::Slider::new(&mut prof.spotlight_dim_alpha, 0.15..=0.82)
                                .text("Outside Dim Opacity"),
                        )
                        .changed();
                }
            });
        }

        changed
    }

    fn ui_zoom(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;

        section_card(ui, "Multi-Monitor Zoom Engine Mode", |ui| {
            let tile_w = ((ui.available_width() - 36.0) * 0.5).max(180.0);
            ui.horizontal_wrapped(|ui| {
                if selectable_tile(
                    ui,
                    self.config.zoom.mode == ZoomMode::LiveInteractive,
                    "Live Interactive Zoom",
                    "Keep clicking & typing live inside the zoomed screen (Windows Magnification API)",
                    tile_w,
                ) {
                    self.config.zoom.mode = ZoomMode::LiveInteractive;
                    changed = true;
                }
                if selectable_tile(
                    ui,
                    self.config.zoom.mode == ZoomMode::FreezeFrame,
                    "Static Freeze-Frame + Drawing Pen",
                    "Freeze the monitor cleanly and draw freehand strokes, boxes & arrows live!",
                    tile_w,
                ) {
                    self.config.zoom.mode = ZoomMode::FreezeFrame;
                    changed = true;
                }
            });
        });

        section_card(ui, "Zoom Camera Tuning", |ui| {
            changed |= ui
                .add(
                    egui::Slider::new(&mut self.config.zoom.default_scale, 1.25..=5.0)
                        .text("Quick Zoom Magnification (×)")
                        .fixed_decimals(2),
                )
                .changed();
            changed |= ui
                .add(
                    egui::Slider::new(&mut self.config.zoom.smoothness, 0.06..=0.40)
                        .text("Smoothness (lower = snappier)")
                        .fixed_decimals(2),
                )
                .changed();
            changed |= ui
                .add(
                    egui::Slider::new(&mut self.config.zoom.deadzone_px, 0.0..=240.0)
                        .text("Cursor Pan Dead-Zone (px)"),
                )
                .changed();
        });

        section_card(ui, "Zoom & Freeze-Frame Drawing Controls", |ui| {
            ui.label(format!(
                "• {} — Live Interactive Quick Zoom (keep clicking live inside zoomed view)",
                self.config.hotkeys.zoom_quick.display_string()
            ));
            ui.label(format!(
                "• {} — Freeze-Frame Quick Zoom + Draw Pen",
                self.config.hotkeys.zoom_freeze_quick.display_string()
            ));
            ui.label(format!(
                "• {} — Drag-to-Select Region (Live Interactive Zoom)",
                self.config.hotkeys.zoom_region.display_string()
            ));
            ui.label(format!(
                "• {} — Drag-to-Select Region (Freeze-Frame + Draw Pen)",
                self.config.hotkeys.zoom_freeze_region.display_string()
            ));
            ui.label(format!(
                "• {} / {} — Zoom deeper / wider while live zoomed",
                self.config.hotkeys.zoom_in.display_string(),
                self.config.hotkeys.zoom_out.display_string()
            ));
            ui.label(format!(
                "• {} — Full-Screen Chalkboard / Annotate Mode (1.0× no zoom — draw directly on screen!)",
                self.config.hotkeys.annotate_screen.display_string()
            ));
            ui.label(format!(
                "• {} — Presentation Spotlight Flash (dim screen around cursor anytime)",
                self.config.hotkeys.toggle_spotlight.display_string()
            ));
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("While in Freeze-Frame Zoom:")
                    .strong()
                    .color(egui::Color32::from_rgb(130, 195, 255)),
            );
            ui.label("• Drag with Left Mouse (key 1) — Freehand Pen Drawing");
            ui.label("• Hold Shift + Drag (or key 2) — Highlight Box");
            ui.label("• Hold Ctrl + Drag (or key 3) — Pointer Arrow");
            ui.label("• R / Y / B / G — Switch Pen Color (Red / Yellow / Blue / Green)");
            ui.label("• Z — Undo last drawing  ·  C — Clear all  ·  Esc / Right-Click — Exit Zoom");
        });

        changed
    }

    fn ui_shortcuts(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;

        // TOP: Scannable Shortcuts Overview right on top (as requested!)
        section_card(ui, "Active Shortcuts Overview", |ui| {
            egui::Grid::new("shortcuts_summary_grid")
                .striped(true)
                .spacing([20.0, 5.0])
                .show(ui, |ui| {
                    let hk = &self.config.hotkeys;
                    let summary = [
                        ("Live Interactive Zoom (Cursor)", hk.zoom_quick.display_string()),
                        ("Freeze-Frame Zoom + Draw Pen (Cursor)", hk.zoom_freeze_quick.display_string()),
                        ("Region Select — Live Zoom", hk.zoom_region.display_string()),
                        ("Region Select — Freeze + Draw Pen", hk.zoom_freeze_region.display_string()),
                        ("Full-Screen Chalkboard / Annotate (1.0×)", hk.annotate_screen.display_string()),
                        ("Presentation Spotlight Flash", hk.toggle_spotlight.display_string()),
                        ("Pause Input (Privacy)", hk.toggle_pause.display_string()),
                        ("Lock / Unlock Click-Through", hk.toggle_lock.display_string()),
                        ("Open Settings Studio", hk.open_studio.display_string()),
                        ("OBS Capture Window", hk.toggle_obs.display_string()),
                        ("Pointer Profiles 1–4 / Cycle", format!("Ctrl + Alt + 1..4  |  {}", hk.pointer_cycle.display_string())),
                        ("Cycle Mouse Template", hk.cycle_mouse_style.display_string()),
                        ("Show / Hide Overlay", hk.toggle_visible.display_string()),
                        ("Quit KeyPulse Studio", hk.quit.display_string()),
                    ];
                    for (name, key_str) in summary {
                        ui.label(name);
                        ui.label(
                            egui::RichText::new(key_str)
                                .strong()
                                .color(egui::Color32::from_rgb(130, 195, 255)),
                        );
                        ui.end_row();
                    }
                });

            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(
                    "Direct On-Screen: Drag card to move · Drag corner (◢) equal scale · Drag right edge (│) stretch sideways · Click ⌨ Shortcuts · ⌕ Zoom · ⏸ Pause · 🔓 Lock",
                )
                .size(11.5)
                .color(TEXT_MUTED),
            );
        });

        // BOTTOM (underneath): Customize Every Global Shortcut with Click-to-Record Live Rebinding!
        section_card(ui, "Customize Global Shortcuts (Instant Live Rebinding)", |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(
                        "Click ⏺ Record and press any combo (Esc cancels), or edit modifiers manually.",
                    )
                    .size(11.5)
                    .color(TEXT_MUTED),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Reset Shortcuts Only").clicked() {
                        self.config.hotkeys = HotkeysConfig::default();
                        self.recording_hotkey = None;
                        changed = true;
                    }
                });
            });
            ui.add_space(6.0);

            let rows = [
                ("Live Interactive Zoom (Cursor)", HotkeySlot::ZoomQuick),
                ("Freeze-Frame Zoom + Draw (Cursor)", HotkeySlot::ZoomFreezeQuick),
                ("Region Select — Live Zoom", HotkeySlot::ZoomRegion),
                ("Region Select — Freeze + Draw", HotkeySlot::ZoomFreezeRegion),
                ("Toggle Default Zoom Mode", HotkeySlot::ZoomToggleMode),
                ("Zoom Deeper (+)", HotkeySlot::ZoomIn),
                ("Zoom Wider (-)", HotkeySlot::ZoomOut),
                ("Full-Screen Chalkboard / Annotate", HotkeySlot::AnnotateScreen),
                ("Presentation Spotlight Flash", HotkeySlot::ToggleSpotlight),
                ("Pause Input (Privacy)", HotkeySlot::TogglePause),
                ("Lock / Unlock Click-Through", HotkeySlot::ToggleLock),
                ("Open Shortcuts & Settings", HotkeySlot::OpenStudio),
                ("Toggle OBS Capture Window", HotkeySlot::ToggleObs),
                ("Cycle Pointer Profile", HotkeySlot::PointerCycle),
                ("Show / Hide Overlay", HotkeySlot::ToggleVisible),
                ("Cycle Theme", HotkeySlot::CycleTheme),
                ("Cycle Mouse Template", HotkeySlot::CycleMouseStyle),
                ("Quit KeyPulse Studio", HotkeySlot::Quit),
            ];

            egui::Grid::new("hotkeys_grid")
                .striped(true)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    for (label, slot) in rows {
                        let is_recording = self.recording_hotkey == Some(slot);
                        ui.label(label);

                        let rec_btn = if is_recording {
                            egui::Button::new(
                                egui::RichText::new("Press keys...")
                                    .strong()
                                    .color(egui::Color32::WHITE),
                            )
                            .fill(egui::Color32::from_rgb(220, 60, 60))
                        } else {
                            egui::Button::new("⏺ Record")
                        };
                        if ui.add(rec_btn).clicked() {
                            self.recording_hotkey = if is_recording { None } else { Some(slot) };
                        }

                        let binding = self.hotkey_mut(slot);
                        ui.horizontal(|ui| {
                            changed |= ui.checkbox(&mut binding.ctrl, "Ctrl").changed();
                            changed |= ui.checkbox(&mut binding.alt, "Alt").changed();
                            changed |= ui.checkbox(&mut binding.shift, "Shift").changed();
                            let resp = ui.add(
                                egui::TextEdit::singleline(&mut binding.key)
                                    .desired_width(40.0)
                                    .char_limit(3),
                            );
                            if resp.changed() {
                                binding.key = binding.key.trim().to_uppercase();
                                changed = true;
                            }
                        });

                        let disp = binding.display_string();
                        ui.label(
                            egui::RichText::new(disp)
                                .strong()
                                .color(egui::Color32::from_rgb(130, 195, 255)),
                        );
                        ui.end_row();
                    }
                });
        });

        changed
    }

    fn ui_presets(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;

        section_card(ui, "Save, Export & Import Setups", |ui| {
            ui.horizontal(|ui| {
                ui.label("Preset Name:");
                ui.text_edit_singleline(&mut self.new_preset_name);
                if ui.button("Save Preset").clicked() {
                    match presets::save_preset(&self.base_dir, &self.new_preset_name, &self.config)
                    {
                        Ok(_) => {
                            self.status_msg = Some((
                                format!("✓ Saved preset '{}'", self.new_preset_name),
                                false,
                            ));
                            self.new_preset_name.clear();
                            self.available_presets = presets::list_presets(&self.base_dir);
                        }
                        Err(e) => {
                            self.status_msg = Some((e, true));
                        }
                    }
                }
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let json_filter = [("KeyPulse Preset (*.json)", "*.json")];
                if ui.button("📤 Export Preset File...").clicked() {
                    if let Some(path) = win_helpers::pick_save_file(
                        "Export KeyPulse Preset",
                        "my-keypulse-preset.json",
                        &json_filter,
                    ) {
                        match self.config.save(&path) {
                            Ok(_) => {
                                self.status_msg =
                                    Some((format!("✓ Exported to {}", path.display()), false));
                            }
                            Err(e) => self.status_msg = Some((e, true)),
                        }
                    }
                }
                if ui.button("📥 Import Preset File...").clicked() {
                    if let Some(path) =
                        win_helpers::pick_open_file("Import KeyPulse Preset", &json_filter)
                    {
                        match std::fs::read_to_string(&path)
                            .map_err(|e| e.to_string())
                            .and_then(|s| serde_json::from_str::<AppConfig>(&s).map_err(|e| e.to_string()))
                        {
                            Ok(loaded) => {
                                self.config = loaded;
                                self.editing_profile_idx = self.config.pointer.active_profile;
                                self.status_msg = Some((
                                    format!("✓ Imported preset from {}", path.display()),
                                    false,
                                ));
                                changed = true;
                            }
                            Err(e) => self.status_msg = Some((format!("Import failed: {e}"), true)),
                        }
                    }
                }
            });
        });

        section_card(ui, "Saved Presets", |ui| {
            if self.available_presets.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "No saved presets yet — save one above to switch setups anytime.",
                    )
                    .color(TEXT_MUTED),
                );
            } else {
                let list = self.available_presets.clone();
                for name in list {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&name).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Delete").clicked() {
                                let _ = presets::delete_preset(&self.base_dir, &name);
                                self.available_presets = presets::list_presets(&self.base_dir);
                                self.status_msg = Some((format!("Deleted preset '{name}'"), false));
                            }
                            if ui.button("Load").clicked() {
                                match presets::load_preset(&self.base_dir, &name) {
                                    Ok(loaded) => {
                                        self.config = loaded;
                                        self.editing_profile_idx =
                                            self.config.pointer.active_profile;
                                        self.status_msg =
                                            Some((format!("✓ Loaded preset '{name}'"), false));
                                        changed = true;
                                    }
                                    Err(e) => self.status_msg = Some((e, true)),
                                }
                            }
                        });
                    });
                    ui.separator();
                }
            }
        });

        section_card(ui, "Per-App Auto-Profile Switching", |ui| {
            ui.label(
                egui::RichText::new(
                    "Automatically switch to a saved preset whenever a matching app window becomes active (e.g. 'blender', 'code', 'valorant', 'photoshop').",
                )
                .size(11.5)
                .color(TEXT_MUTED),
            );
            ui.add_space(6.0);

            if self.available_presets.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "Save at least one preset above first, then bind it to any app here.",
                    )
                    .color(TEXT_WARN)
                    .size(12.0),
                );
            } else {
                if self.new_rule_preset.is_empty()
                    || !self.available_presets.contains(&self.new_rule_preset)
                {
                    self.new_rule_preset = self.available_presets[0].clone();
                }

                ui.horizontal(|ui| {
                    ui.label("App / Window:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.new_rule_pattern)
                            .hint_text("e.g. blender, code, obs")
                            .desired_width(170.0),
                    );
                    ui.label("→ Preset:");
                    egui::ComboBox::from_id_salt("auto_profile_preset_combo")
                        .selected_text(&self.new_rule_preset)
                        .show_ui(ui, |ui| {
                            for p in &self.available_presets {
                                ui.selectable_value(&mut self.new_rule_preset, p.clone(), p);
                            }
                        });
                    if ui.button("+ Add Rule").clicked() {
                        let pat = self.new_rule_pattern.trim().to_string();
                        if pat.is_empty() {
                            self.status_msg = Some((
                                "Enter an app name or window title pattern (e.g. blender)".to_string(),
                                true,
                            ));
                        } else {
                            self.config.auto_profiles.push(AppProfileRule {
                                process_pattern: pat.clone(),
                                preset_name: self.new_rule_preset.clone(),
                                enabled: true,
                            });
                            self.new_rule_pattern.clear();
                            self.status_msg = Some((
                                format!("✓ Added auto-profile rule for '{pat}'"),
                                false,
                            ));
                            changed = true;
                        }
                    }
                });
            }

            if !self.config.auto_profiles.is_empty() {
                ui.add_space(8.0);
                let mut remove_idx: Option<usize> = None;
                for (idx, rule) in self.config.auto_profiles.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        changed |= ui.checkbox(&mut rule.enabled, "").changed();
                        ui.label(
                            egui::RichText::new(&rule.process_pattern)
                                .strong()
                                .color(egui::Color32::WHITE),
                        );
                        ui.label(egui::RichText::new("→").color(TEXT_MUTED));
                        ui.label(
                            egui::RichText::new(&rule.preset_name)
                                .strong()
                                .color(egui::Color32::from_rgb(130, 195, 255)),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Remove").clicked() {
                                remove_idx = Some(idx);
                            }
                        });
                    });
                }
                if let Some(idx) = remove_idx {
                    self.config.auto_profiles.remove(idx);
                    changed = true;
                }
            }
        });

        changed
    }
}
