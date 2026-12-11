use crate::d2d_renderer::D2dOverlayRenderer;
use crate::obs_window::ObsCaptureWindow;
use crate::pointer_overlay::PointerOverlayWindow;
use crate::raw_input::{spawn_raw_input_thread, WM_APP_INPUT_WAKE};
use crate::zoom::ZoomController;
use overlay_core::config::{
    AppConfig, HotkeyBinding, HotkeysConfig, KeyboardPlacement, PillLayoutDirection,
    PointerProfile, ThemePreset, ZoomMode,
};
use overlay_core::input::InputEvent;
use overlay_core::presets;
use overlay_core::state::OverlayState;
use overlay_render::mini_keyboard::mini_keyboard_size;
use overlay_render::scene::{build_scene, SceneLayout};
use std::cell::RefCell;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::time::Instant;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::Graphics::Gdi::{
    CreateBitmap, CreateDIBSection, CreateRectRgn, DeleteObject, ScreenToClient, SetWindowRgn,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HRGN,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, ReleaseCapture, SetCapture, TrackMouseEvent, UnregisterHotKey,
    HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, TME_LEAVE, TRACKMOUSEEVENT,
    VK_ESCAPE,
};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DestroyIcon, DestroyMenu, DispatchMessageW, GetCursorPos, GetForegroundWindow, GetMessageW,
    GetSystemMetrics, GetWindowLongPtrW, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId,
    KillTimer, LoadCursorW, LoadIconW, PostQuitMessage, RegisterClassW, SendMessageW, SetCursor,
    SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    SystemParametersInfoW, TrackPopupMenu, TranslateMessage, GWL_EXSTYLE, HICON, HTCAPTION,
    HWND_TOPMOST, ICONINFO, IDC_ARROW, IDC_HAND, IDC_SIZEALL, IDC_SIZENWSE, IDC_SIZEWE,
    IDI_APPLICATION, MF_CHECKED, MF_SEPARATOR, MF_STRING, MF_UNCHECKED, MSG, SM_CXVIRTUALSCREEN,
    SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SPI_GETWORKAREA, SWP_FRAMECHANGED,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE, SW_SHOWNOACTIVATE,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, TPM_BOTTOMALIGN, TPM_LEFTALIGN, WM_APP, WM_COMMAND,
    WM_DESTROY, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_EXITSIZEMOVE, WM_HOTKEY, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCLBUTTONDOWN, WM_RBUTTONUP, WM_SETCURSOR,
    WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

const WM_MOUSELEAVE: u32 = 0x02A3;

const WM_APP_TRAY: u32 = WM_APP + 10;
const WM_APP_RELOAD_CONFIG: u32 = WM_APP + 25;
const TIMER_ANIM_ID: usize = 1;
const TIMER_APP_WATCH_ID: usize = 2;

// Global Hotkey IDs
const HOTKEY_CYCLE_THEME: i32 = 101;
const HOTKEY_TOGGLE_MOUSE_STYLE: i32 = 102;
const HOTKEY_TOGGLE_VISIBILITY: i32 = 103;
const HOTKEY_QUIT: i32 = 104;
const HOTKEY_TOGGLE_LOCK: i32 = 105;
const HOTKEY_OPEN_STUDIO: i32 = 106;
const HOTKEY_TOGGLE_OBS: i32 = 107;
const HOTKEY_POINTER_CYCLE: i32 = 108;
const HOTKEY_TOGGLE_PAUSE: i32 = 109;
const HOTKEY_POINTER_1: i32 = 111;
const HOTKEY_POINTER_2: i32 = 112;
const HOTKEY_POINTER_3: i32 = 113;
const HOTKEY_POINTER_4: i32 = 114;
const HOTKEY_ZOOM_QUICK: i32 = 120;
const HOTKEY_ZOOM_REGION: i32 = 121;
const HOTKEY_ZOOM_TOGGLE_MODE: i32 = 122;
const HOTKEY_ZOOM_IN: i32 = 123;
const HOTKEY_ZOOM_OUT: i32 = 124;
const HOTKEY_ZOOM_FREEZE_QUICK: i32 = 125;
const HOTKEY_ZOOM_FREEZE_REGION: i32 = 126;
const HOTKEY_ANNOTATE_SCREEN: i32 = 127;
const HOTKEY_SPOTLIGHT_FLASH: i32 = 128;

// Tray Menu Commands
const CMD_OPEN_STUDIO: usize = 1000;
const CMD_OPEN_SHORTCUTS: usize = 1050;
const CMD_TOGGLE_PAUSE: usize = 1051;
const CMD_TOGGLE_SHORTCUTS_ONLY: usize = 1052;
const CMD_ANNOTATE_SCREEN: usize = 1053;
const CMD_SPOTLIGHT_FLASH: usize = 1054;
const CMD_TOGGLE_METRICS: usize = 1055;
const CMD_TOGGLE_CONTROLS: usize = 1056;
const CMD_TOGGLE_VISIBLE: usize = 1001;
const CMD_TOGGLE_LOCK: usize = 1002;
const CMD_TOGGLE_OBS_WINDOW: usize = 1003;
const CMD_TOGGLE_MINI_KB: usize = 1004;
const CMD_TOGGLE_PANEL: usize = 1005;
const CMD_TOGGLE_MOUSE_LABELS: usize = 1006;
const CMD_LAYOUT_HORIZONTAL: usize = 1007;
const CMD_LAYOUT_VERTICAL: usize = 1008;
const CMD_RESET_POS: usize = 1009;
const CMD_ZOOM_QUICK: usize = 1010;
const CMD_ZOOM_REGION: usize = 1011;
const CMD_ZOOM_TOGGLE_MODE: usize = 1012;
const CMD_ZOOM_FREEZE_QUICK: usize = 1013;
const CMD_ZOOM_FREEZE_REGION: usize = 1014;
const CMD_POINTER_1: usize = 1020;
const CMD_POINTER_2: usize = 1021;
const CMD_POINTER_3: usize = 1022;
const CMD_POINTER_4: usize = 1023;
const CMD_THEME_BLENDER_MINIMAL: usize = 1030;
const CMD_THEME_BLENDER_ORANGE: usize = 1031;
const CMD_THEME_MINIMAL_LIGHT: usize = 1032;
const CMD_THEME_HIGH_CONTRAST: usize = 1033;
const CMD_EXIT: usize = 1099;

const HORIZ_OVERLAY_WIDTH_DIP: f32 = 820.0;
const HORIZ_OVERLAY_HEIGHT_DIP: f32 = 210.0;
const VERT_OVERLAY_WIDTH_DIP: f32 = 560.0;
const VERT_OVERLAY_HEIGHT_DIP: f32 = 300.0;

enum ResizeMode {
    EqualScale { start_scale: f32 },
    SidewaysWidth { start_extra_w: f32 },
}

struct ResizeDragState {
    start_screen_x: i32,
    start_screen_y: i32,
    mode: ResizeMode,
}

struct AppRuntime {
    hwnd: HWND,
    config: AppConfig,
    config_path: PathBuf,
    state: OverlayState,
    renderer: D2dOverlayRenderer,
    obs_window: Option<ObsCaptureWindow>,
    pointer_window: Option<PointerOverlayWindow>,
    zoom: Option<ZoomController>,
    rx: Receiver<InputEvent>,
    wake_pending: Arc<AtomicBool>,
    last_frame: Instant,
    timer_running: bool,
    app_watch_running: bool,
    last_auto_preset: Option<String>,
    visible: bool,
    hovered: bool,
    tracking_mouse_leave: bool,
    resizing: Option<ResizeDragState>,
    layout: SceneLayout,
    last_rgn_px: Option<(i32, i32, i32, i32)>,
    dpi: f32,
    viewport_w_dip: f32,
    viewport_h_dip: f32,
}

thread_local! {
    static APP_RUNTIME: RefCell<Option<AppRuntime>> = const { RefCell::new(None) };
}

fn compute_window_size_px(dpi: f32, config: &AppConfig) -> (i32, i32) {
    let dpi_scale = (dpi / 96.0).max(1.0);
    let content_scale = config.mouse_widget.scale.clamp(0.55, 2.2);
    let scale_for_base = content_scale.max(1.0);
    let (mut base_w, mut base_h) = match config.key_pills.layout_direction {
        PillLayoutDirection::Horizontal => (HORIZ_OVERLAY_WIDTH_DIP, HORIZ_OVERLAY_HEIGHT_DIP),
        PillLayoutDirection::Vertical => (VERT_OVERLAY_WIDTH_DIP, VERT_OVERLAY_HEIGHT_DIP),
    };
    let min_w_for_stretch = (140.0 * scale_for_base) + config.panel.extra_width_dip.clamp(0.0, 680.0);
    base_w = (base_w * scale_for_base).max(min_w_for_stretch);
    base_h *= scale_for_base;

    if config.mini_keyboard.enabled {
        let (kb_w, kb_h) = mini_keyboard_size(
            config.mini_keyboard.layout,
            config.mini_keyboard.scale * content_scale,
        );
        let pad_margin = (config.panel.padding + 24.0) * 2.0 * content_scale;
        match config.mini_keyboard.placement {
            KeyboardPlacement::Top | KeyboardPlacement::Bottom => {
                base_w = base_w.max(kb_w + pad_margin);
                base_h += kb_h + 24.0 * content_scale;
            }
            KeyboardPlacement::Left | KeyboardPlacement::Right => {
                base_w += kb_w + 26.0 * content_scale;
                base_h = base_h.max(kb_h + pad_margin + 36.0);
            }
        }
    }

    let w_px = (base_w * dpi_scale).round() as i32;
    let h_px = (base_h * dpi_scale).round() as i32;
    (w_px.max(360), h_px.max(175))
}

/// Ensures saved coordinates stay inside the currently connected multi-monitor virtual desktop.
fn clamp_to_virtual_desktop(x: i32, y: i32, w_px: i32, h_px: i32) -> (i32, i32) {
    unsafe {
        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(800);
        let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(600);
        let cx = x.clamp(vx - w_px / 2, vx + vw - 80);
        let cy = y.clamp(vy - h_px / 2, vy + vh - 60);
        (cx, cy)
    }
}

fn compute_default_origin_px(_w_px: i32, h_px: i32) -> (i32, i32) {
    let mut work = RECT::default();
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut work as *mut _ as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
    };

    if ok && work.right > work.left && work.bottom > work.top {
        (work.left, (work.bottom - h_px).max(work.top))
    } else {
        (0, 760)
    }
}

pub fn run_windows_overlay(config_path: PathBuf, assets_dir: PathBuf) -> Result<(), String> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

        let hinstance = GetModuleHandleW(PCWSTR::null()).unwrap_or_default();
        let class_name = w!("KeyPulseOverlayWindow");
        let tray_icon = create_brand_tray_icon()
            .unwrap_or_else(|| LoadIconW(None, IDI_APPLICATION).unwrap_or_default());
        let arrow_cursor = LoadCursorW(None, IDC_ARROW).unwrap_or_default();

        let wc = WNDCLASSW {
            lpfnWndProc: Some(overlay_wnd_proc),
            hInstance: hinstance.into(),
            lpszClassName: class_name,
            hIcon: tray_icon,
            hCursor: arrow_cursor,
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);

        let config = AppConfig::load_or_default(&config_path);
        let _ = config.save(&config_path);

        let (init_w, init_h) = compute_window_size_px(96.0, &config);
        let (def_x, def_y) = compute_default_origin_px(init_w, init_h);
        let init_x = config.window_x.unwrap_or(def_x);
        let init_y = config.window_y.unwrap_or(def_y);

        // When unlocked (default): SetWindowRgn clips hit-testing tightly to ONLY the drawn panel,
        // so empty space is 100% click-through to other apps while the panel itself can be
        // dragged directly, corner-resized, or clicked on the tiny ⌨ Shortcuts icon!
        let ex_style = if config.locked_click_through {
            WS_EX_TOPMOST
                | WS_EX_LAYERED
                | WS_EX_TRANSPARENT
                | WS_EX_NOACTIVATE
                | WS_EX_TOOLWINDOW
                | WS_EX_NOREDIRECTIONBITMAP
        } else {
            WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_NOREDIRECTIONBITMAP
        };

        let hwnd = CreateWindowExW(
            ex_style,
            class_name,
            w!("KeyPulse Studio Overlay"),
            WS_POPUP,
            init_x,
            init_y,
            init_w,
            init_h,
            None,
            None,
            hinstance,
            None,
        )
        .map_err(|e| format!("CreateWindowExW failed: {e}"))?;

        let dpi = GetDpiForWindow(hwnd).max(96) as f32;
        let (width_px, height_px) = compute_window_size_px(dpi, &config);
        let (def_x, def_y) = compute_default_origin_px(width_px, height_px);
        let (x, y) = clamp_to_virtual_desktop(
            config.window_x.unwrap_or(def_x),
            config.window_y.unwrap_or(def_y),
            width_px,
            height_px,
        );
        let _ = SetWindowPos(hwnd, HWND_TOPMOST, x, y, width_px, height_px, SWP_NOACTIVATE);

        let scale = dpi / 96.0;
        let viewport_w_dip = width_px as f32 / scale;
        let viewport_h_dip = height_px as f32 / scale;

        let renderer = D2dOverlayRenderer::new(
            hwnd,
            width_px as u32,
            height_px as u32,
            dpi,
            assets_dir.clone(),
        )?;

        let mut obs_window = ObsCaptureWindow::new(
            config.obs_window.width,
            config.obs_window.height,
            assets_dir.clone(),
        )
        .ok();
        if let Some(ref mut obs) = obs_window {
            obs.set_visible(config.obs_window.enabled);
        }

        let pointer_window = PointerOverlayWindow::new(assets_dir.clone()).ok();
        let zoom = ZoomController::new(assets_dir).ok();

        let (tx, rx) = mpsc::channel();
        let wake_pending = Arc::new(AtomicBool::new(false));
        spawn_raw_input_thread(tx, hwnd, Arc::clone(&wake_pending));

        add_tray_icon(hwnd, tray_icon);
        let conflicts = register_hotkeys(hwnd, &config.hotkeys);

        let mut runtime = AppRuntime {
            hwnd,
            config,
            config_path,
            state: OverlayState::new(),
            renderer,
            obs_window,
            pointer_window,
            zoom,
            rx,
            wake_pending,
            last_frame: Instant::now(),
            timer_running: false,
            app_watch_running: false,
            last_auto_preset: None,
            visible: true,
            hovered: false,
            tracking_mouse_leave: false,
            resizing: None,
            layout: SceneLayout::default(),
            last_rgn_px: None,
            dpi,
            viewport_w_dip,
            viewport_h_dip,
        };
        if !conflicts.is_empty() {
            runtime.state.show_toast(format!(
                "Shortcut busy ({}) — customize via ⌨ icon",
                conflicts.join(", ")
            ));
        }
        runtime.sync_cursor_pos();
        runtime.render_all();
        runtime.sync_animation_timer(runtime.needs_tick());
        runtime.sync_app_watch_timer();

        APP_RUNTIME.with(|cell| {
            *cell.borrow_mut() = Some(runtime);
        });

        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        unregister_hotkeys(hwnd);
        remove_tray_icon(hwnd);
        let _ = DestroyIcon(tray_icon);

        APP_RUNTIME.with(|cell| {
            *cell.borrow_mut() = None;
        });

        CoUninitialize();
        Ok(())
    }
}

impl AppRuntime {
    fn pointer_active(&self) -> bool {
        self.state.spotlight_override
            || self
                .config
                .pointer
                .current()
                .map(|p| p.enabled)
                .unwrap_or(false)
    }

    fn zoom_active(&self) -> bool {
        self.zoom.as_ref().map(|z| z.is_active()).unwrap_or(false)
    }

    fn needs_tick(&self) -> bool {
        self.state.is_animating() || self.pointer_active() || self.zoom_active()
    }

    fn sync_cursor_pos(&mut self) {
        let mut pt = POINT::default();
        unsafe {
            if GetCursorPos(&mut pt).is_ok() {
                let trail = self
                    .config
                    .pointer
                    .current()
                    .map(|p| p.enabled && p.trail_enabled)
                    .unwrap_or(false);
                self.state.record_cursor_pos(pt.x, pt.y, trail);
            }
        }
    }

    fn client_pos_dip(&self) -> Option<(f32, f32)> {
        unsafe {
            let mut pt = POINT::default();
            if GetCursorPos(&mut pt).is_ok() && ScreenToClient(self.hwnd, &mut pt).as_bool() {
                let inv = 96.0 / self.dpi.max(96.0);
                return Some((pt.x as f32 * inv, pt.y as f32 * inv));
            }
        }
        None
    }

    fn update_hit_region(&mut self) {
        if self.config.locked_click_through {
            if self.last_rgn_px.is_some() {
                unsafe {
                    let _ = SetWindowRgn(self.hwnd, HRGN::default(), true);
                }
                self.last_rgn_px = None;
            }
            return;
        }

        let Some(panel) = self.layout.panel_rect else {
            return;
        };
        let scale = (self.dpi / 96.0).max(1.0);
        // Pad +6px so anti-aliased rounded corners & soft shadow are never clipped by the GDI region,
        // while everything outside the panel stays 100% click-through to other desktop apps!
        let pad_px = (6.0 * scale).round() as i32;
        let left = ((panel.x * scale).floor() as i32 - pad_px).max(0);
        let top = ((panel.y * scale).floor() as i32 - pad_px).max(0);
        let right = ((panel.x + panel.w) * scale).ceil() as i32 + pad_px;
        let bottom = ((panel.y + panel.h) * scale).ceil() as i32 + pad_px;

        let new_box = (left, top, right, bottom);
        if self.last_rgn_px != Some(new_box) {
            unsafe {
                let rgn = CreateRectRgn(left, top, right, bottom);
                let _ = SetWindowRgn(self.hwnd, rgn, true);
            }
            self.last_rgn_px = Some(new_box);
        }
    }

    fn drain_input_and_update(&mut self) {
        self.wake_pending.store(false, Ordering::Release);
        let mut received_any = false;
        let ptr_on = self.pointer_active();

        while let Ok(ev) = self.rx.try_recv() {
            if let InputEvent::KeyDown(ref k) = ev {
                if k.vk == VK_ESCAPE.0 && self.zoom_active() {
                    if let Some(ref mut z) = self.zoom {
                        z.begin_exit();
                    }
                }
            }
            if ptr_on && matches!(ev, InputEvent::MouseDown(_)) {
                self.sync_cursor_pos();
            }
            self.state.handle_event(ev, &self.config);
            received_any = true;
        }
        if received_any {
            self.last_frame = Instant::now();
            let _ = self.state.tick(0.0, &self.config);
            self.render_all();
            self.sync_animation_timer(self.needs_tick());
        }
    }

    fn on_timer(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32();
        self.last_frame = now;

        self.wake_pending.store(false, Ordering::Release);
        if self.pointer_active() {
            self.sync_cursor_pos();
        }

        while let Ok(ev) = self.rx.try_recv() {
            if let InputEvent::KeyDown(ref k) = ev {
                if k.vk == VK_ESCAPE.0 && self.zoom_active() {
                    if let Some(ref mut z) = self.zoom {
                        z.begin_exit();
                    }
                }
            }
            self.state.handle_event(ev, &self.config);
        }

        let _ = self.state.tick(dt, &self.config);
        if let Some(ref mut zoom) = self.zoom {
            let _ = zoom.tick(dt, &self.config.zoom);
        }

        self.render_all();
        if !self.needs_tick() {
            self.sync_animation_timer(false);
        }
    }

    fn sync_animation_timer(&mut self, should_run: bool) {
        unsafe {
            if should_run && !self.timer_running {
                SetTimer(self.hwnd, TIMER_ANIM_ID, 16, None);
                self.timer_running = true;
            } else if !should_run && self.timer_running {
                let _ = KillTimer(self.hwnd, TIMER_ANIM_ID);
                self.timer_running = false;
            }
        }
    }

    fn render_all(&mut self) {
        if self.visible {
            let out = build_scene(
                &self.state,
                &self.config,
                self.viewport_w_dip,
                self.viewport_h_dip,
                self.hovered || self.resizing.is_some(),
                false,
                &self.renderer,
            );
            self.state
                .sync_target_panel_size(out.layout.target_panel_w, out.layout.target_panel_h);
            self.layout = out.layout;
            self.update_hit_region();
            self.renderer.render(&out.draw_list);
        }

        if let Some(ref mut obs) = self.obs_window {
            if obs.is_visible() {
                obs.render(&self.state, &self.config);
            }
        }

        if let Some(ref mut ptr) = self.pointer_window {
            if self.state.spotlight_override {
                let mut flash = PointerProfile::default_profiles()
                    .into_iter()
                    .nth(3)
                    .unwrap_or_else(|| PointerProfile::default_profiles()[0].clone());
                flash.enabled = true;
                flash.spotlight_enabled = true;
                flash.trail_enabled = false;
                ptr.update_and_render(&self.state, Some(&flash));
            } else {
                ptr.update_and_render(&self.state, self.config.pointer.current());
            }
        }
    }

    fn sync_app_watch_timer(&mut self) {
        let should_run = self.config.auto_profiles.iter().any(|r| r.enabled);
        unsafe {
            if should_run && !self.app_watch_running {
                SetTimer(self.hwnd, TIMER_APP_WATCH_ID, 900, None);
                self.app_watch_running = true;
            } else if !should_run && self.app_watch_running {
                let _ = KillTimer(self.hwnd, TIMER_APP_WATCH_ID);
                self.app_watch_running = false;
            }
        }
    }

    fn check_foreground_app_auto_profile(&mut self) {
        let Some((exe_lower, title_lower)) = active_foreground_app_identity() else {
            return;
        };
        let matched = self
            .config
            .auto_profiles
            .iter()
            .find(|r| {
                r.enabled && !r.process_pattern.trim().is_empty() && {
                    let pat = r.process_pattern.trim().to_lowercase();
                    exe_lower.contains(&pat) || title_lower.contains(&pat)
                }
            })
            .map(|r| (r.process_pattern.clone(), r.preset_name.clone()));

        let Some((pat, preset_name)) = matched else {
            return;
        };
        if self.last_auto_preset.as_deref() == Some(preset_name.as_str()) {
            return;
        }

        let base_dir = self
            .config_path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        if let Ok(mut loaded) = presets::load_preset(&base_dir, &preset_name) {
            // Preserve user's global hotkeys, auto-profile rules & window coordinates!
            loaded.auto_profiles = self.config.auto_profiles.clone();
            loaded.hotkeys = self.config.hotkeys.clone();
            loaded.window_x = self.config.window_x;
            loaded.window_y = self.config.window_y;

            self.last_auto_preset = Some(preset_name.clone());
            self.config = loaded;
            self.resize_window_preserving_bottom_left();
            self.state
                .show_toast(format!("Auto-Preset ({pat}): {preset_name}"));
            self.render_all();
            self.sync_animation_timer(self.needs_tick());
        }
    }

    fn reload_config_from_disk(&mut self) {
        let fresh = AppConfig::load_or_default(&self.config_path);
        let size_changed = (fresh.mouse_widget.scale - self.config.mouse_widget.scale).abs() > 0.005
            || (fresh.panel.extra_width_dip - self.config.panel.extra_width_dip).abs() > 1.0
            || fresh.key_pills.layout_direction != self.config.key_pills.layout_direction
            || fresh.mini_keyboard.enabled != self.config.mini_keyboard.enabled
            || fresh.mini_keyboard.layout != self.config.mini_keyboard.layout
            || fresh.mini_keyboard.placement != self.config.mini_keyboard.placement
            || (fresh.mini_keyboard.scale - self.config.mini_keyboard.scale).abs() > 0.005;
        let lock_changed = fresh.locked_click_through != self.config.locked_click_through;

        self.config = fresh;
        self.renderer.reload_skins();

        // Re-register all hotkeys live whenever user changes them in Shortcuts Studio!
        unsafe {
            unregister_hotkeys(self.hwnd);
            let conflicts = register_hotkeys(self.hwnd, &self.config.hotkeys);
            if !conflicts.is_empty() {
                self.state
                    .show_toast(format!("Shortcut conflict: {}", conflicts.join(", ")));
            }
        }

        if lock_changed {
            self.apply_lock_style();
        }
        if size_changed {
            self.resize_window_preserving_bottom_left();
        }

        if let Some(ref mut obs) = self.obs_window {
            obs.reload_skins();
            obs.resize(self.config.obs_window.width, self.config.obs_window.height);
            obs.set_visible(self.config.obs_window.enabled);
        }

        self.sync_cursor_pos();
        self.render_all();
        self.sync_animation_timer(self.needs_tick());
        self.sync_app_watch_timer();
    }

    fn open_studio(&self, initial_tab: Option<&str>) {
        if let Ok(exe) = std::env::current_exe() {
            let hwnd_arg = (self.hwnd.0 as isize).to_string();
            let mut cmd = Command::new(exe);
            cmd.args(["--studio", "--owner", &hwnd_arg]);
            if let Some(tab) = initial_tab {
                cmd.args(["--tab", tab]);
            }
            let _ = cmd.spawn();
        }
    }

    fn apply_lock_style(&mut self) {
        unsafe {
            let mut ex = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE) as u32;
            if self.config.locked_click_through {
                ex |= WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0 | WS_EX_NOACTIVATE.0;
                self.hovered = false;
                self.resizing = None;
            } else {
                ex &= !WS_EX_TRANSPARENT.0;
                ex &= !WS_EX_LAYERED.0;
                ex |= WS_EX_NOACTIVATE.0;
            }
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, ex as isize);
            let _ = SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED | SWP_NOACTIVATE,
            );
        }
        self.last_rgn_px = None;
        self.update_hit_region();
    }

    fn toggle_pause(&mut self) {
        self.state.paused = !self.state.paused;
        if self.state.paused {
            self.state.pills.clear();
            self.state.show_toast("Input Capture PAUSED (Privacy)");
        } else {
            self.state.show_toast("Input Capture Resumed");
        }
        self.render_all();
        self.sync_animation_timer(self.needs_tick());
    }

    fn toggle_controls_bar(&mut self) {
        self.config.show_overlay_controls = !self.config.show_overlay_controls;
        if self.config.show_overlay_controls {
            self.config.locked_click_through = false;
            self.apply_lock_style();
            self.state
                .show_toast("On-Screen Controls: SHOWN (Drag / Resize / Shortcuts)");
        } else {
            self.state
                .show_toast("Controls hidden · Right-click card or Tray to show");
        }
        self.save_and_redraw();
        self.sync_animation_timer(self.needs_tick());
    }

    fn toggle_lock(&mut self) {
        self.config.locked_click_through = !self.config.locked_click_through;
        self.apply_lock_style();
        let unlock_hk = self.config.hotkeys.toggle_lock.display_string();
        if self.config.locked_click_through {
            self.state
                .show_toast(format!("Locked click-through · {unlock_hk} to unlock"));
        } else {
            self.state
                .show_toast("Unlocked · Drag panel to move · Drag corner to resize");
        }
        self.save_and_redraw();
        self.sync_animation_timer(self.needs_tick());
    }

    fn select_pointer_profile(&mut self, idx: usize) {
        if idx < self.config.pointer.profiles.len() {
            self.config.pointer.active_profile = idx;
            let name = self.config.pointer.profiles[idx].name.clone();
            self.state.show_toast(format!("Pointer: {name}"));
            self.sync_cursor_pos();
            self.save_and_redraw();
            self.sync_animation_timer(self.needs_tick());
        }
    }

    fn cycle_pointer_profile(&mut self) {
        let idx = self.config.pointer.cycle_next();
        self.select_pointer_profile(idx);
    }

    fn toggle_obs_window(&mut self) {
        self.config.obs_window.enabled = !self.config.obs_window.enabled;
        if let Some(ref mut obs) = self.obs_window {
            obs.resize(self.config.obs_window.width, self.config.obs_window.height);
            obs.set_visible(self.config.obs_window.enabled);
        }
        let label = if self.config.obs_window.enabled {
            "OBS Capture Window: ON"
        } else {
            "OBS Capture Window: OFF"
        };
        self.state.show_toast(label);
        self.save_and_redraw();
        self.sync_animation_timer(self.needs_tick());
    }

    fn toggle_zoom_mode(&mut self) {
        self.config.zoom.mode = match self.config.zoom.mode {
            ZoomMode::LiveInteractive => ZoomMode::FreezeFrame,
            ZoomMode::FreezeFrame => ZoomMode::LiveInteractive,
        };
        let label = match self.config.zoom.mode {
            ZoomMode::LiveInteractive => "Zoom Mode: Live Interactive",
            ZoomMode::FreezeFrame => "Zoom Mode: Static Freeze-Frame",
        };
        self.state.show_toast(label);
        self.save_and_redraw();
        self.sync_animation_timer(self.needs_tick());
    }

    fn trigger_quick_zoom(&mut self, mode_override: Option<ZoomMode>) {
        if let Some(ref mut zoom) = self.zoom {
            zoom.toggle_quick_zoom(&self.config.zoom, mode_override);
        }
        self.last_frame = Instant::now();
        self.sync_animation_timer(true);
    }

    fn trigger_full_screen_annotate(&mut self) {
        if let Some(ref mut zoom) = self.zoom {
            zoom.toggle_full_screen_annotate();
        }
        self.last_frame = Instant::now();
        self.sync_animation_timer(true);
    }

    fn toggle_spotlight_flash(&mut self) {
        self.state.spotlight_override = !self.state.spotlight_override;
        self.sync_cursor_pos();
        self.state.show_toast(if self.state.spotlight_override {
            "Presentation Spotlight: ON"
        } else {
            "Presentation Spotlight: OFF"
        });
        self.render_all();
        self.sync_animation_timer(self.needs_tick());
    }

    fn trigger_region_zoom(&mut self, mode_override: Option<ZoomMode>) {
        let mode = mode_override.unwrap_or(self.config.zoom.mode);
        if let Some(ref mut zoom) = self.zoom {
            zoom.start_or_toggle_region_select(mode);
        }
        self.last_frame = Instant::now();
        self.sync_animation_timer(true);
    }

    fn save_current_window_position(&mut self) {
        unsafe {
            let mut rect = RECT::default();
            if GetWindowRect(self.hwnd, &mut rect).is_ok() {
                self.config.window_x = Some(rect.left);
                self.config.window_y = Some(rect.top);
                let _ = self.config.save(&self.config_path);
            }
        }
    }

    fn set_uniform_scale(&mut self, new_scale: f32, save: bool) {
        let clamped = new_scale.clamp(0.55, 2.2);
        if (clamped - self.config.mouse_widget.scale).abs() < 0.005 {
            return;
        }
        self.config.mouse_widget.scale = clamped;
        self.config.key_pills.scale = clamped;
        self.resize_window_preserving_bottom_left();
        if save {
            let _ = self.config.save(&self.config_path);
        }
        self.render_all();
    }

    fn set_sideways_width(&mut self, new_extra_w: f32, save: bool) {
        let clamped = new_extra_w.clamp(0.0, 600.0);
        if (clamped - self.config.panel.extra_width_dip).abs() < 1.0 {
            return;
        }
        self.config.panel.extra_width_dip = clamped;
        self.resize_window_preserving_bottom_left();
        if save {
            let _ = self.config.save(&self.config_path);
        }
        self.render_all();
    }

    fn reset_position(&mut self) {
        unsafe {
            let dpi = GetDpiForWindow(self.hwnd).max(96) as f32;
            self.dpi = dpi;
            let (w_px, h_px) = compute_window_size_px(dpi, &self.config);
            let (def_x, def_y) = compute_default_origin_px(w_px, h_px);
            self.config.window_x = None;
            self.config.window_y = None;
            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, def_x, def_y, w_px, h_px, SWP_NOACTIVATE);
            let scale = dpi / 96.0;
            self.viewport_w_dip = w_px as f32 / scale;
            self.viewport_h_dip = h_px as f32 / scale;
            let _ = self.renderer.resize(w_px as u32, h_px as u32, dpi);
            self.last_rgn_px = None;
            self.save_and_redraw();
        }
    }

    fn resize_window_preserving_bottom_left(&mut self) {
        unsafe {
            let dpi = GetDpiForWindow(self.hwnd).max(96) as f32;
            self.dpi = dpi;
            let (new_w, new_h) = compute_window_size_px(dpi, &self.config);
            let mut rect = RECT::default();
            let (x, y) = if GetWindowRect(self.hwnd, &mut rect).is_ok() {
                let bottom = rect.bottom;
                (rect.left, bottom - new_h)
            } else {
                compute_default_origin_px(new_w, new_h)
            };
            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, new_w, new_h, SWP_NOACTIVATE);
            self.config.window_x = Some(x);
            self.config.window_y = Some(y);
            let scale = dpi / 96.0;
            self.viewport_w_dip = new_w as f32 / scale;
            self.viewport_h_dip = new_h as f32 / scale;
            let _ = self.renderer.resize(new_w as u32, new_h as u32, dpi);
            self.last_rgn_px = None;
        }
    }

    fn toggle_visible(&mut self) {
        self.visible = !self.visible;
        unsafe {
            let _ = ShowWindow(
                self.hwnd,
                if self.visible {
                    SW_SHOWNOACTIVATE
                } else {
                    SW_HIDE
                },
            );
        }
        if self.visible {
            self.render_all();
        }
    }

    fn save_and_redraw(&mut self) {
        let _ = self.config.save(&self.config_path);
        self.render_all();
    }

    fn handle_display_or_dpi_change(&mut self) {
        self.resize_window_preserving_bottom_left();
        self.render_all();
    }
}

unsafe extern "system" fn overlay_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_APP_INPUT_WAKE => {
            APP_RUNTIME.with(|cell| {
                if let Some(rt) = cell.borrow_mut().as_mut() {
                    rt.drain_input_and_update();
                }
            });
            LRESULT(0)
        }
        WM_APP_RELOAD_CONFIG => {
            APP_RUNTIME.with(|cell| {
                if let Some(rt) = cell.borrow_mut().as_mut() {
                    rt.reload_config_from_disk();
                }
            });
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_ANIM_ID {
                APP_RUNTIME.with(|cell| {
                    if let Some(rt) = cell.borrow_mut().as_mut() {
                        rt.on_timer();
                    }
                });
            } else if wparam.0 == TIMER_APP_WATCH_ID {
                APP_RUNTIME.with(|cell| {
                    if let Some(rt) = cell.borrow_mut().as_mut() {
                        rt.check_foreground_app_auto_profile();
                    }
                });
            }
            LRESULT(0)
        }
        WM_SETCURSOR => {
            let cursor_id = APP_RUNTIME.with(|cell| {
                if let Some(rt) = cell.borrow().as_ref() {
                    if let Some(ref drag) = rt.resizing {
                        return match drag.mode {
                            ResizeMode::EqualScale { .. } => IDC_SIZENWSE,
                            ResizeMode::SidewaysWidth { .. } => IDC_SIZEWE,
                        };
                    }
                    if let Some((x, y)) = rt.client_pos_dip() {
                        if rt.layout.shortcuts_btn.is_some_and(|r| r.contains(x, y))
                            || rt.layout.zoom_btn.is_some_and(|r| r.contains(x, y))
                            || rt.layout.pause_btn.is_some_and(|r| r.contains(x, y))
                            || rt.layout.lock_btn.is_some_and(|r| r.contains(x, y))
                            || rt.layout.hide_controls_btn.is_some_and(|r| r.contains(x, y))
                        {
                            return IDC_HAND;
                        }
                        if rt.layout.resize_grip.is_some_and(|r| r.contains(x, y)) {
                            return IDC_SIZENWSE;
                        }
                        if rt.layout.right_edge_grip.is_some_and(|r| r.contains(x, y)) {
                            return IDC_SIZEWE;
                        }
                        if rt.layout.panel_rect.is_some_and(|r| r.contains(x, y)) {
                            return IDC_SIZEALL;
                        }
                    }
                }
                IDC_ARROW
            });
            if let Ok(cur) = LoadCursorW(None, cursor_id) {
                SetCursor(cur);
            }
            LRESULT(1)
        }
        WM_MOUSEMOVE => {
            APP_RUNTIME.with(|cell| {
                if let Some(rt) = cell.borrow_mut().as_mut() {
                    if let Some(ref drag) = rt.resizing {
                        let mut pt = POINT::default();
                        if GetCursorPos(&mut pt).is_ok() {
                            let dx = (pt.x - drag.start_screen_x) as f32;
                            let dy = (pt.y - drag.start_screen_y) as f32;
                            match drag.mode {
                                ResizeMode::EqualScale { start_scale } => {
                                    // Proportional equal scale on both X & Y!
                                    let delta = (dx + dy * 0.5) * 0.0042;
                                    rt.set_uniform_scale(start_scale + delta, false);
                                }
                                ResizeMode::SidewaysWidth { start_extra_w } => {
                                    // Sideways-only width stretch (height stays fixed!)
                                    let dpi_scale = (rt.dpi / 96.0).max(1.0);
                                    rt.set_sideways_width(start_extra_w + dx / dpi_scale, false);
                                }
                            }
                        }
                        return;
                    }
                    if !rt.tracking_mouse_leave {
                        let mut tme = TRACKMOUSEEVENT {
                            cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            dwHoverTime: 0,
                        };
                        let _ = TrackMouseEvent(&mut tme);
                        rt.tracking_mouse_leave = true;
                    }
                    if !rt.hovered {
                        rt.hovered = true;
                        rt.render_all();
                    }
                }
            });
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            APP_RUNTIME.with(|cell| {
                if let Some(rt) = cell.borrow_mut().as_mut() {
                    rt.tracking_mouse_leave = false;
                    if rt.hovered {
                        rt.hovered = false;
                        rt.render_all();
                    }
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            enum ClickAction {
                None,
                OpenShortcuts,
                RegionZoom,
                TogglePause,
                ToggleLock,
                HideControls,
                StartEqualResize(f32),
                StartSidewaysStretch(f32),
                StartDrag,
            }
            let action = APP_RUNTIME.with(|cell| {
                let mut borrow = cell.borrow_mut();
                let Some(rt) = borrow.as_mut() else {
                    return ClickAction::None;
                };
                if rt.config.locked_click_through {
                    return ClickAction::None;
                }
                if let Some((x, y)) = rt.client_pos_dip() {
                    if rt.layout.shortcuts_btn.is_some_and(|r| r.contains(x, y)) {
                        return ClickAction::OpenShortcuts;
                    }
                    if rt.layout.zoom_btn.is_some_and(|r| r.contains(x, y)) {
                        return ClickAction::RegionZoom;
                    }
                    if rt.layout.pause_btn.is_some_and(|r| r.contains(x, y)) {
                        return ClickAction::TogglePause;
                    }
                    if rt.layout.lock_btn.is_some_and(|r| r.contains(x, y)) {
                        return ClickAction::ToggleLock;
                    }
                    if rt.layout.hide_controls_btn.is_some_and(|r| r.contains(x, y)) {
                        return ClickAction::HideControls;
                    }
                    if rt.layout.resize_grip.is_some_and(|r| r.contains(x, y)) {
                        return ClickAction::StartEqualResize(rt.config.mouse_widget.scale);
                    }
                    if rt.layout.right_edge_grip.is_some_and(|r| r.contains(x, y)) {
                        return ClickAction::StartSidewaysStretch(rt.config.panel.extra_width_dip);
                    }
                    if rt.layout.panel_rect.is_some_and(|r| r.contains(x, y)) {
                        return ClickAction::StartDrag;
                    }
                }
                ClickAction::None
            });

            match action {
                ClickAction::OpenShortcuts => {
                    APP_RUNTIME.with(|cell| {
                        if let Some(rt) = cell.borrow().as_ref() {
                            rt.open_studio(Some("shortcuts"));
                        }
                    });
                }
                ClickAction::RegionZoom => {
                    APP_RUNTIME.with(|cell| {
                        if let Some(rt) = cell.borrow_mut().as_mut() {
                            rt.trigger_region_zoom(None);
                        }
                    });
                }
                ClickAction::TogglePause => {
                    APP_RUNTIME.with(|cell| {
                        if let Some(rt) = cell.borrow_mut().as_mut() {
                            rt.toggle_pause();
                        }
                    });
                }
                ClickAction::ToggleLock => {
                    APP_RUNTIME.with(|cell| {
                        if let Some(rt) = cell.borrow_mut().as_mut() {
                            rt.toggle_lock();
                        }
                    });
                }
                ClickAction::HideControls => {
                    APP_RUNTIME.with(|cell| {
                        if let Some(rt) = cell.borrow_mut().as_mut() {
                            rt.toggle_controls_bar();
                        }
                    });
                }
                ClickAction::StartEqualResize(start_scale) => {
                    let mut pt = POINT::default();
                    let _ = GetCursorPos(&mut pt);
                    APP_RUNTIME.with(|cell| {
                        if let Some(rt) = cell.borrow_mut().as_mut() {
                            rt.resizing = Some(ResizeDragState {
                                start_screen_x: pt.x,
                                start_screen_y: pt.y,
                                mode: ResizeMode::EqualScale { start_scale },
                            });
                        }
                    });
                    SetCapture(hwnd);
                }
                ClickAction::StartSidewaysStretch(start_extra_w) => {
                    let mut pt = POINT::default();
                    let _ = GetCursorPos(&mut pt);
                    APP_RUNTIME.with(|cell| {
                        if let Some(rt) = cell.borrow_mut().as_mut() {
                            rt.resizing = Some(ResizeDragState {
                                start_screen_x: pt.x,
                                start_screen_y: pt.y,
                                mode: ResizeMode::SidewaysWidth { start_extra_w },
                            });
                        }
                    });
                    SetCapture(hwnd);
                }
                ClickAction::StartDrag => {
                    let _ = ReleaseCapture();
                    let _ = SendMessageW(
                        hwnd,
                        WM_NCLBUTTONDOWN,
                        WPARAM(HTCAPTION as usize),
                        LPARAM(0),
                    );
                }
                ClickAction::None => {}
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            APP_RUNTIME.with(|cell| {
                if let Some(rt) = cell.borrow_mut().as_mut() {
                    if rt.resizing.take().is_some() {
                        let _ = ReleaseCapture();
                        let _ = rt.config.save(&rt.config_path);
                        rt.render_all();
                    }
                }
            });
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            // Right-clicking directly on the overlay card also opens the quick menu!
            show_tray_menu(hwnd);
            LRESULT(0)
        }
        WM_EXITSIZEMOVE => {
            APP_RUNTIME.with(|cell| {
                if let Some(rt) = cell.borrow_mut().as_mut() {
                    rt.save_current_window_position();
                }
            });
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            // Optional smooth resize when holding Ctrl and scrolling over the overlay panel
            let keys = (wparam.0 & 0xFFFF) as u32;
            if keys & 0x0008 != 0 {
                // MK_CONTROL
                let delta = ((wparam.0 >> 16) as i16) as f32 / 120.0;
                APP_RUNTIME.with(|cell| {
                    if let Some(rt) = cell.borrow_mut().as_mut() {
                        let next = rt.config.mouse_widget.scale + delta * 0.10;
                        rt.set_uniform_scale(next, true);
                    }
                });
            }
            LRESULT(0)
        }
        WM_HOTKEY => {
            let id = wparam.0 as i32;
            if id == HOTKEY_QUIT {
                PostQuitMessage(0);
                return LRESULT(0);
            }
            APP_RUNTIME.with(|cell| {
                if let Some(rt) = cell.borrow_mut().as_mut() {
                    match id {
                        HOTKEY_CYCLE_THEME => {
                            rt.config.theme = rt.config.theme.next();
                            rt.state
                                .show_toast(format!("Theme: {}", rt.config.theme.display_name()));
                            rt.save_and_redraw();
                            rt.sync_animation_timer(rt.needs_tick());
                        }
                        HOTKEY_TOGGLE_MOUSE_STYLE => {
                            rt.config.mouse_widget.style = rt.config.mouse_widget.style.cycle_next();
                            let name = rt.config.mouse_widget.style.display_name();
                            rt.state.show_toast(format!("Mouse: {name}"));
                            rt.save_and_redraw();
                            rt.sync_animation_timer(rt.needs_tick());
                        }
                        HOTKEY_TOGGLE_VISIBILITY => rt.toggle_visible(),
                        HOTKEY_TOGGLE_LOCK => rt.toggle_lock(),
                        HOTKEY_TOGGLE_PAUSE => rt.toggle_pause(),
                        HOTKEY_OPEN_STUDIO => rt.open_studio(None),
                        HOTKEY_TOGGLE_OBS => rt.toggle_obs_window(),
                        HOTKEY_POINTER_CYCLE => rt.cycle_pointer_profile(),
                        HOTKEY_POINTER_1 => rt.select_pointer_profile(0),
                        HOTKEY_POINTER_2 => rt.select_pointer_profile(1),
                        HOTKEY_POINTER_3 => rt.select_pointer_profile(2),
                        HOTKEY_POINTER_4 => rt.select_pointer_profile(3),
                        HOTKEY_ZOOM_QUICK => rt.trigger_quick_zoom(Some(ZoomMode::LiveInteractive)),
                        HOTKEY_ZOOM_FREEZE_QUICK => {
                            rt.trigger_quick_zoom(Some(ZoomMode::FreezeFrame))
                        }
                        HOTKEY_ZOOM_REGION => {
                            rt.trigger_region_zoom(Some(ZoomMode::LiveInteractive))
                        }
                        HOTKEY_ZOOM_FREEZE_REGION => {
                            rt.trigger_region_zoom(Some(ZoomMode::FreezeFrame))
                        }
                        HOTKEY_ANNOTATE_SCREEN => rt.trigger_full_screen_annotate(),
                        HOTKEY_SPOTLIGHT_FLASH => rt.toggle_spotlight_flash(),
                        HOTKEY_ZOOM_TOGGLE_MODE => rt.toggle_zoom_mode(),
                        HOTKEY_ZOOM_IN => {
                            if let Some(ref mut z) = rt.zoom {
                                z.adjust_zoom_scale(0.35);
                            }
                        }
                        HOTKEY_ZOOM_OUT => {
                            if let Some(ref mut z) = rt.zoom {
                                z.adjust_zoom_scale(-0.35);
                            }
                        }
                        _ => {}
                    }
                }
            });
            LRESULT(0)
        }
        WM_APP_TRAY => {
            let mouse_msg = lparam.0 as u32;
            if mouse_msg == WM_RBUTTONUP || mouse_msg == WM_LBUTTONUP {
                show_tray_menu(hwnd);
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            let cmd = wparam.0 & 0xFFFF;
            if cmd == CMD_EXIT {
                PostQuitMessage(0);
                return LRESULT(0);
            }
            APP_RUNTIME.with(|cell| {
                if let Some(rt) = cell.borrow_mut().as_mut() {
                    match cmd {
                        CMD_OPEN_STUDIO => rt.open_studio(None),
                        CMD_OPEN_SHORTCUTS => rt.open_studio(Some("shortcuts")),
                        CMD_TOGGLE_PAUSE => rt.toggle_pause(),
                        CMD_ANNOTATE_SCREEN => rt.trigger_full_screen_annotate(),
                        CMD_SPOTLIGHT_FLASH => rt.toggle_spotlight_flash(),
                        CMD_TOGGLE_METRICS => {
                            rt.config.show_metrics = !rt.config.show_metrics;
                            rt.save_and_redraw();
                        }
                        CMD_TOGGLE_SHORTCUTS_ONLY => {
                            rt.config.key_pills.shortcuts_only =
                                !rt.config.key_pills.shortcuts_only;
                            rt.state.show_toast(if rt.config.key_pills.shortcuts_only {
                                "Privacy: Shortcuts-Only Mode ON"
                            } else {
                                "Showing All Keys"
                            });
                            rt.save_and_redraw();
                            rt.sync_animation_timer(rt.needs_tick());
                        }
                        CMD_TOGGLE_VISIBLE => rt.toggle_visible(),
                        CMD_TOGGLE_CONTROLS => rt.toggle_controls_bar(),
                        CMD_TOGGLE_LOCK => rt.toggle_lock(),
                        CMD_TOGGLE_OBS_WINDOW => rt.toggle_obs_window(),
                        CMD_TOGGLE_MINI_KB => {
                            rt.config.mini_keyboard.enabled = !rt.config.mini_keyboard.enabled;
                            rt.resize_window_preserving_bottom_left();
                            rt.save_and_redraw();
                        }
                        CMD_TOGGLE_PANEL => {
                            rt.config.panel.enabled = !rt.config.panel.enabled;
                            rt.save_and_redraw();
                        }
                        CMD_TOGGLE_MOUSE_LABELS => {
                            rt.config.key_pills.show_all_mouse_actions =
                                !rt.config.key_pills.show_all_mouse_actions;
                            rt.save_and_redraw();
                        }
                        CMD_LAYOUT_HORIZONTAL => {
                            rt.config.key_pills.layout_direction = PillLayoutDirection::Horizontal;
                            rt.resize_window_preserving_bottom_left();
                            rt.save_and_redraw();
                        }
                        CMD_LAYOUT_VERTICAL => {
                            rt.config.key_pills.layout_direction = PillLayoutDirection::Vertical;
                            rt.resize_window_preserving_bottom_left();
                            rt.save_and_redraw();
                        }
                        CMD_RESET_POS => rt.reset_position(),
                        CMD_ZOOM_QUICK => rt.trigger_quick_zoom(Some(ZoomMode::LiveInteractive)),
                        CMD_ZOOM_FREEZE_QUICK => rt.trigger_quick_zoom(Some(ZoomMode::FreezeFrame)),
                        CMD_ZOOM_REGION => rt.trigger_region_zoom(Some(ZoomMode::LiveInteractive)),
                        CMD_ZOOM_FREEZE_REGION => {
                            rt.trigger_region_zoom(Some(ZoomMode::FreezeFrame))
                        }
                        CMD_ZOOM_TOGGLE_MODE => rt.toggle_zoom_mode(),
                        CMD_POINTER_1 => rt.select_pointer_profile(0),
                        CMD_POINTER_2 => rt.select_pointer_profile(1),
                        CMD_POINTER_3 => rt.select_pointer_profile(2),
                        CMD_POINTER_4 => rt.select_pointer_profile(3),
                        CMD_THEME_BLENDER_MINIMAL => {
                            rt.config.theme = ThemePreset::BlenderMinimal;
                            rt.save_and_redraw();
                        }
                        CMD_THEME_BLENDER_ORANGE => {
                            rt.config.theme = ThemePreset::BlenderOrange;
                            rt.save_and_redraw();
                        }
                        CMD_THEME_MINIMAL_LIGHT => {
                            rt.config.theme = ThemePreset::MinimalLight;
                            rt.save_and_redraw();
                        }
                        CMD_THEME_HIGH_CONTRAST => {
                            rt.config.theme = ThemePreset::HighContrast;
                            rt.save_and_redraw();
                        }
                        _ => {}
                    }
                }
            });
            LRESULT(0)
        }
        WM_DISPLAYCHANGE | WM_DPICHANGED => {
            APP_RUNTIME.with(|cell| {
                if let Some(rt) = cell.borrow_mut().as_mut() {
                    rt.handle_display_or_dpi_change();
                }
            });
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn reg_one(hwnd: HWND, id: i32, b: &HotkeyBinding, conflicts: &mut Vec<String>) {
    let Some(vk) = b.to_vk() else {
        return;
    };
    let mut mods = MOD_NOREPEAT.0;
    if b.ctrl {
        mods |= MOD_CONTROL.0;
    }
    if b.alt {
        mods |= MOD_ALT.0;
    }
    if b.shift {
        mods |= MOD_SHIFT.0;
    }
    if RegisterHotKey(hwnd, id, HOT_KEY_MODIFIERS(mods), vk).is_err() {
        conflicts.push(b.display_string());
    }
}

unsafe fn register_hotkeys(hwnd: HWND, hk: &HotkeysConfig) -> Vec<String> {
    let mut conflicts = Vec::new();
    reg_one(hwnd, HOTKEY_CYCLE_THEME, &hk.cycle_theme, &mut conflicts);
    reg_one(
        hwnd,
        HOTKEY_TOGGLE_MOUSE_STYLE,
        &hk.cycle_mouse_style,
        &mut conflicts,
    );
    reg_one(hwnd, HOTKEY_TOGGLE_VISIBILITY, &hk.toggle_visible, &mut conflicts);
    reg_one(hwnd, HOTKEY_QUIT, &hk.quit, &mut conflicts);
    reg_one(hwnd, HOTKEY_TOGGLE_LOCK, &hk.toggle_lock, &mut conflicts);
    reg_one(hwnd, HOTKEY_TOGGLE_PAUSE, &hk.toggle_pause, &mut conflicts);
    reg_one(hwnd, HOTKEY_OPEN_STUDIO, &hk.open_studio, &mut conflicts);
    reg_one(hwnd, HOTKEY_TOGGLE_OBS, &hk.toggle_obs, &mut conflicts);
    reg_one(hwnd, HOTKEY_POINTER_CYCLE, &hk.pointer_cycle, &mut conflicts);
    reg_one(hwnd, HOTKEY_ZOOM_QUICK, &hk.zoom_quick, &mut conflicts);
    reg_one(
        hwnd,
        HOTKEY_ZOOM_FREEZE_QUICK,
        &hk.zoom_freeze_quick,
        &mut conflicts,
    );
    reg_one(hwnd, HOTKEY_ZOOM_REGION, &hk.zoom_region, &mut conflicts);
    reg_one(
        hwnd,
        HOTKEY_ZOOM_FREEZE_REGION,
        &hk.zoom_freeze_region,
        &mut conflicts,
    );
    reg_one(hwnd, HOTKEY_ANNOTATE_SCREEN, &hk.annotate_screen, &mut conflicts);
    reg_one(hwnd, HOTKEY_SPOTLIGHT_FLASH, &hk.toggle_spotlight, &mut conflicts);
    reg_one(hwnd, HOTKEY_ZOOM_TOGGLE_MODE, &hk.zoom_toggle_mode, &mut conflicts);
    reg_one(hwnd, HOTKEY_ZOOM_IN, &hk.zoom_in, &mut conflicts);
    reg_one(hwnd, HOTKEY_ZOOM_OUT, &hk.zoom_out, &mut conflicts);

    let ca = HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_ALT.0 | MOD_NOREPEAT.0);
    let _ = RegisterHotKey(hwnd, HOTKEY_POINTER_1, ca, b'1' as u32);
    let _ = RegisterHotKey(hwnd, HOTKEY_POINTER_2, ca, b'2' as u32);
    let _ = RegisterHotKey(hwnd, HOTKEY_POINTER_3, ca, b'3' as u32);
    let _ = RegisterHotKey(hwnd, HOTKEY_POINTER_4, ca, b'4' as u32);

    conflicts
}

unsafe fn unregister_hotkeys(hwnd: HWND) {
    for id in [
        HOTKEY_CYCLE_THEME,
        HOTKEY_TOGGLE_MOUSE_STYLE,
        HOTKEY_TOGGLE_VISIBILITY,
        HOTKEY_QUIT,
        HOTKEY_TOGGLE_LOCK,
        HOTKEY_TOGGLE_PAUSE,
        HOTKEY_OPEN_STUDIO,
        HOTKEY_TOGGLE_OBS,
        HOTKEY_POINTER_CYCLE,
        HOTKEY_POINTER_1,
        HOTKEY_POINTER_2,
        HOTKEY_POINTER_3,
        HOTKEY_POINTER_4,
        HOTKEY_ZOOM_QUICK,
        HOTKEY_ZOOM_FREEZE_QUICK,
        HOTKEY_ZOOM_REGION,
        HOTKEY_ZOOM_FREEZE_REGION,
        HOTKEY_ANNOTATE_SCREEN,
        HOTKEY_SPOTLIGHT_FLASH,
        HOTKEY_ZOOM_TOGGLE_MODE,
        HOTKEY_ZOOM_IN,
        HOTKEY_ZOOM_OUT,
    ] {
        let _ = UnregisterHotKey(hwnd, id);
    }
}

unsafe fn create_brand_tray_icon() -> Option<HICON> {
    const SIZE: i32 = 32;
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: SIZE,
            biHeight: -SIZE,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let mut bits_ptr: *mut core::ffi::c_void = std::ptr::null_mut();
    let hbm_color = CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0).ok()?;
    if bits_ptr.is_null() {
        let _ = DeleteObject(hbm_color);
        return None;
    }

    let pixels = std::slice::from_raw_parts_mut(bits_ptr as *mut u32, (SIZE * SIZE) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            let dx = (fx - 16.0).abs() - 10.0;
            let dy = (fy - 16.0).abs() - 10.0;
            let badge_dist = (dx.max(0.0).hypot(dy.max(0.0))) + dx.max(dy).min(0.0) - 5.0;

            let color: u32 = if badge_dist <= 0.0 {
                let mx = (fx - 16.0).abs();
                let my = fy - 16.0;
                let in_mouse_x = mx <= 6.5;
                let in_mouse_y = my >= -9.5 && my <= 9.5;
                let corner_ok = if my < -3.0 {
                    mx.hypot(my + 3.0) <= 6.5
                } else if my > 3.0 {
                    mx.hypot(my - 3.0) <= 6.5
                } else {
                    true
                };
                let is_mouse = in_mouse_x && in_mouse_y && corner_ok;
                let is_seam = is_mouse && ((my + 1.5).abs() < 0.9 || (my < -1.5 && mx < 0.9));
                let is_lmb_accent = is_mouse && my < -1.8 && fx < 15.2;

                if is_lmb_accent {
                    0xFF_FF_D2_4C
                } else if is_seam {
                    0xFF_18_20_2C
                } else if is_mouse {
                    0xFF_FF_FF_FF
                } else {
                    0xFF_2B_7C_FF
                }
            } else {
                0x00_00_00_00
            };
            pixels[(y * SIZE + x) as usize] = color;
        }
    }

    let hbm_mask = CreateBitmap(SIZE, SIZE, 1, 1, None);
    let icon_info = ICONINFO {
        fIcon: true.into(),
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: hbm_mask,
        hbmColor: hbm_color,
    };
    let icon = CreateIconIndirect(&icon_info).ok();
    let _ = DeleteObject(hbm_color);
    let _ = DeleteObject(hbm_mask);
    icon
}

unsafe fn add_tray_icon(hwnd: HWND, icon: HICON) {
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: WM_APP_TRAY,
        hIcon: icon,
        ..Default::default()
    };
    let tip = "KeyPulse Studio — Drag panel to move | Click ⌨ for Shortcuts & Settings";
    for (i, ch) in tip.encode_utf16().take(nid.szTip.len() - 1).enumerate() {
        nid.szTip[i] = ch;
    }
    let _ = Shell_NotifyIconW(NIM_ADD, &nid);
}

unsafe fn remove_tray_icon(hwnd: HWND) {
    let nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        ..Default::default()
    };
    let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
}

unsafe fn show_tray_menu(hwnd: HWND) {
    let (visible, paused, shortcuts_only, locked, controls_on, obs_on, mini_kb, panel_on, is_horiz, mouse_labels, ptr_idx, zoom_live, theme) =
        APP_RUNTIME.with(|cell| {
            if let Some(rt) = cell.borrow().as_ref() {
                (
                    rt.visible,
                    rt.state.paused,
                    rt.config.key_pills.shortcuts_only,
                    rt.config.locked_click_through,
                    rt.config.show_overlay_controls,
                    rt.config.obs_window.enabled,
                    rt.config.mini_keyboard.enabled,
                    rt.config.panel.enabled,
                    matches!(
                        rt.config.key_pills.layout_direction,
                        PillLayoutDirection::Horizontal
                    ),
                    rt.config.key_pills.show_all_mouse_actions,
                    rt.config.pointer.active_profile,
                    rt.config.zoom.mode == ZoomMode::LiveInteractive,
                    rt.config.theme,
                )
            } else {
                (
                    true,
                    false,
                    false,
                    false,
                    true,
                    false,
                    false,
                    true,
                    true,
                    true,
                    0,
                    true,
                    ThemePreset::BlenderMinimal,
                )
            }
        });

    let Ok(menu) = CreatePopupMenu() else {
        return;
    };

    let chk = |cond: bool| if cond { MF_STRING | MF_CHECKED } else { MF_STRING | MF_UNCHECKED };

    let _ = AppendMenuW(
        menu,
        MF_STRING,
        CMD_OPEN_SHORTCUTS,
        w!("Shortcuts & Hotkeys..."),
    );
    let _ = AppendMenuW(
        menu,
        MF_STRING,
        CMD_OPEN_STUDIO,
        w!("Open Settings Studio... (Ctrl+Alt+S)"),
    );
    let _ = AppendMenuW(
        menu,
        chk(paused),
        CMD_TOGGLE_PAUSE,
        w!("Pause Input Capture / Privacy (Ctrl+Alt+B)"),
    );
    let _ = AppendMenuW(
        menu,
        chk(shortcuts_only),
        CMD_TOGGLE_SHORTCUTS_ONLY,
        w!("Shortcuts-Only Mode (Hide Passwords & Typing)"),
    );
    let _ = AppendMenuW(
        menu,
        chk(controls_on),
        CMD_TOGGLE_CONTROLS,
        w!("Show On-Screen Controls (Move / Resize / Shortcuts)"),
    );
    let _ = AppendMenuW(
        menu,
        chk(locked),
        CMD_TOGGLE_LOCK,
        w!("Lock Click-Through (Ctrl+Alt+L)"),
    );
    let _ = AppendMenuW(
        menu,
        chk(obs_on),
        CMD_TOGGLE_OBS_WINDOW,
        w!("OBS Transparent Capture Window (Ctrl+Alt+O)"),
    );
    let _ = AppendMenuW(
        menu,
        chk(visible),
        CMD_TOGGLE_VISIBLE,
        w!("Show Screen Overlay (Ctrl+Alt+H)"),
    );
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

    let _ = AppendMenuW(menu, chk(ptr_idx == 0), CMD_POINTER_1, w!("Pointer 1: Off (Ctrl+Alt+1)"));
    let _ = AppendMenuW(
        menu,
        chk(ptr_idx == 1),
        CMD_POINTER_2,
        w!("Pointer 2: Halo + Ripples (Ctrl+Alt+2)"),
    );
    let _ = AppendMenuW(
        menu,
        chk(ptr_idx == 2),
        CMD_POINTER_3,
        w!("Pointer 3: CAD Crosshair (Ctrl+Alt+3)"),
    );
    let _ = AppendMenuW(
        menu,
        chk(ptr_idx == 3),
        CMD_POINTER_4,
        w!("Pointer 4: Spotlight (Ctrl+Alt+4)"),
    );
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

    let _ = AppendMenuW(
        menu,
        MF_STRING,
        CMD_ZOOM_QUICK,
        w!("Live Interactive Zoom (Ctrl+Alt+Z)"),
    );
    let _ = AppendMenuW(
        menu,
        MF_STRING,
        CMD_ZOOM_FREEZE_QUICK,
        w!("Freeze-Frame Zoom + Draw Pen (Ctrl+Alt+F)"),
    );
    let _ = AppendMenuW(
        menu,
        MF_STRING,
        CMD_ZOOM_REGION,
        w!("Region Select — Live Zoom (Ctrl+Alt+X)"),
    );
    let _ = AppendMenuW(
        menu,
        MF_STRING,
        CMD_ZOOM_FREEZE_REGION,
        w!("Region Select — Freeze + Draw Pen (Ctrl+Alt+D)"),
    );
    let _ = AppendMenuW(
        menu,
        MF_STRING,
        CMD_ANNOTATE_SCREEN,
        w!("Full-Screen Chalkboard / Draw Pen (Ctrl+Alt+A)"),
    );
    let _ = AppendMenuW(
        menu,
        MF_STRING,
        CMD_SPOTLIGHT_FLASH,
        w!("Flash Presentation Spotlight (Ctrl+Alt+K)"),
    );
    let _ = AppendMenuW(
        menu,
        MF_STRING,
        CMD_TOGGLE_METRICS,
        w!("Toggle CPS / KPM Speed Badge"),
    );
    let _ = AppendMenuW(
        menu,
        chk(zoom_live),
        CMD_ZOOM_TOGGLE_MODE,
        if zoom_live {
            w!("Icon Default Mode: Live Interactive")
        } else {
            w!("Icon Default Mode: Static Freeze-Frame")
        },
    );
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

    let _ = AppendMenuW(menu, chk(mini_kb), CMD_TOGGLE_MINI_KB, w!("Show Visual Mini-Keyboard"));
    let _ = AppendMenuW(menu, chk(panel_on), CMD_TOGGLE_PANEL, w!("Active Area Border & Background"));
    let _ = AppendMenuW(
        menu,
        chk(mouse_labels),
        CMD_TOGGLE_MOUSE_LABELS,
        w!("Write Mouse Actions (LMB/RMB/MMB)"),
    );
    let _ = AppendMenuW(
        menu,
        chk(is_horiz),
        CMD_LAYOUT_HORIZONTAL,
        w!("Keystrokes: Horizontal (Left → Right)"),
    );
    let _ = AppendMenuW(
        menu,
        chk(!is_horiz),
        CMD_LAYOUT_VERTICAL,
        w!("Keystrokes: Vertical (Bottom → Top)"),
    );
    let _ = AppendMenuW(menu, MF_STRING, CMD_RESET_POS, w!("Reset Overlay Position"));
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

    let _ = AppendMenuW(
        menu,
        chk(theme == ThemePreset::BlenderMinimal),
        CMD_THEME_BLENDER_MINIMAL,
        w!("Theme: Blender Minimal"),
    );
    let _ = AppendMenuW(
        menu,
        chk(theme == ThemePreset::BlenderOrange),
        CMD_THEME_BLENDER_ORANGE,
        w!("Theme: Blender Orange"),
    );
    let _ = AppendMenuW(
        menu,
        chk(theme == ThemePreset::MinimalLight),
        CMD_THEME_MINIMAL_LIGHT,
        w!("Theme: Minimal Light"),
    );
    let _ = AppendMenuW(
        menu,
        chk(theme == ThemePreset::HighContrast),
        CMD_THEME_HIGH_CONTRAST,
        w!("Theme: High Contrast"),
    );
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(menu, MF_STRING, CMD_EXIT, w!("Exit KeyPulse Studio (Ctrl+Alt+Q)"));

    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let _ = SetForegroundWindow(hwnd);
    let _ = TrackPopupMenu(
        menu,
        TPM_BOTTOMALIGN | TPM_LEFTALIGN,
        pt.x,
        pt.y,
        0,
        hwnd,
        None,
    );
    let _ = DestroyMenu(menu);
}

fn active_foreground_app_identity() -> Option<(String, String)> {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() {
            return None;
        }
        let mut title_buf = [0u16; 256];
        let tlen = GetWindowTextW(fg, &mut title_buf);
        let title = if tlen > 0 {
            String::from_utf16_lossy(&title_buf[..tlen as usize]).to_lowercase()
        } else {
            String::new()
        };

        let mut pid: u32 = 0;
        let _ = GetWindowThreadProcessId(fg, Some(&mut pid));
        let mut exe_name = String::new();
        if pid != 0 {
            if let Ok(proc_handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                let mut path_buf = [0u16; 512];
                let mut sz = path_buf.len() as u32;
                if QueryFullProcessImageNameW(
                    proc_handle,
                    PROCESS_NAME_FORMAT(0),
                    windows::core::PWSTR(path_buf.as_mut_ptr()),
                    &mut sz,
                )
                .is_ok()
                {
                    let full = String::from_utf16_lossy(&path_buf[..sz as usize]);
                    exe_name = std::path::Path::new(&full)
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or(&full)
                        .to_lowercase();
                }
                let _ = CloseHandle(proc_handle);
            }
        }
        Some((exe_name, title))
    }
}
