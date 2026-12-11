use crate::d2d_renderer::D2dOverlayRenderer;
use overlay_core::config::PointerProfile;
use overlay_core::state::OverlayState;
use overlay_render::pointer_scene::build_pointer_scene;
use std::path::PathBuf;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetSystemMetrics, LoadCursorW, RegisterClassW,
    SetWindowPos, ShowWindow, HWND_TOPMOST, IDC_ARROW, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
    SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SWP_NOACTIVATE, SW_HIDE, SW_SHOWNOACTIVATE, WNDCLASSW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP,
};

const MICRO_SIZE_DIP: f32 = 220.0;

/// Ultra-lightweight cursor-following overlay for Pointer Profiles.
///
/// Uses a tiny `220x220 DIP` click-through micro-window centered around the cursor when rendering
/// halos, click ripples, or custom pointers — and only expands to full monitor size when full-screen
/// Presentation Spotlight or Motion Trails are enabled!
pub struct PointerOverlayWindow {
    hwnd: HWND,
    renderer: D2dOverlayRenderer,
    dpi: f32,
    width_px: u32,
    height_px: u32,
    origin_x_px: i32,
    origin_y_px: i32,
    full_screen: bool,
    visible: bool,
}

impl PointerOverlayWindow {
    pub fn new(assets_dir: PathBuf) -> Result<Self, String> {
        unsafe {
            let hinstance = GetModuleHandleW(PCWSTR::null()).unwrap_or_default();
            let class_name = w!("KeyPulsePointerOverlay");

            let wc = WNDCLASSW {
                lpfnWndProc: Some(ptr_wnd_proc),
                hInstance: hinstance.into(),
                lpszClassName: class_name,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);

            let ex_style = WS_EX_TOPMOST
                | WS_EX_LAYERED
                | WS_EX_TRANSPARENT
                | WS_EX_NOACTIVATE
                | WS_EX_TOOLWINDOW
                | WS_EX_NOREDIRECTIONBITMAP;

            let init_px = MICRO_SIZE_DIP as i32;
            let hwnd = CreateWindowExW(
                ex_style,
                class_name,
                w!("KeyPulse Pointer Effects"),
                WS_POPUP,
                0,
                0,
                init_px,
                init_px,
                None,
                None,
                hinstance,
                None,
            )
            .map_err(|e| format!("CreateWindowExW (Pointer) failed: {e}"))?;

            let dpi = GetDpiForWindow(hwnd).max(96) as f32;
            let scale = (dpi / 96.0).max(1.0);
            let size_px = (MICRO_SIZE_DIP * scale).round() as u32;
            let _ = SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                size_px as i32,
                size_px as i32,
                SWP_NOACTIVATE,
            );
            let renderer = D2dOverlayRenderer::new(hwnd, size_px, size_px, dpi, assets_dir)?;

            Ok(Self {
                hwnd,
                renderer,
                dpi,
                width_px: size_px,
                height_px: size_px,
                origin_x_px: 0,
                origin_y_px: 0,
                full_screen: false,
                visible: false,
            })
        }
    }

    pub fn update_and_render(&mut self, state: &OverlayState, profile: Option<&PointerProfile>) {
        let Some(prof) = profile.filter(|p| p.enabled) else {
            self.set_visible(false);
            return;
        };

        let need_full = prof.spotlight_enabled || prof.trail_enabled;
        let dpi_scale = (self.dpi / 96.0).max(1.0);

        if need_full {
            let vx = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
            let vy = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
            let sw = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1) as u32 };
            let sh = unsafe { GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1) as u32 };
            if !self.full_screen
                || self.origin_x_px != vx
                || self.origin_y_px != vy
                || self.width_px != sw
                || self.height_px != sh
            {
                self.full_screen = true;
                self.origin_x_px = vx;
                self.origin_y_px = vy;
                self.width_px = sw;
                self.height_px = sh;
                unsafe {
                    let _ = SetWindowPos(
                        self.hwnd,
                        HWND_TOPMOST,
                        vx,
                        vy,
                        sw as i32,
                        sh as i32,
                        SWP_NOACTIVATE,
                    );
                }
                let _ = self.renderer.resize(sw, sh, self.dpi);
            }
        } else {
            let size_px = (MICRO_SIZE_DIP * dpi_scale).round() as u32;
            let new_x = state.mouse.cursor_x - (size_px as i32 / 2);
            let new_y = state.mouse.cursor_y - (size_px as i32 / 2);
            if self.full_screen || self.width_px != size_px || self.height_px != size_px {
                self.full_screen = false;
                self.width_px = size_px;
                self.height_px = size_px;
                self.origin_x_px = new_x;
                self.origin_y_px = new_y;
                unsafe {
                    let _ = SetWindowPos(
                        self.hwnd,
                        HWND_TOPMOST,
                        new_x,
                        new_y,
                        size_px as i32,
                        size_px as i32,
                        SWP_NOACTIVATE,
                    );
                }
                let _ = self.renderer.resize(size_px, size_px, self.dpi);
            } else if new_x != self.origin_x_px || new_y != self.origin_y_px {
                self.origin_x_px = new_x;
                self.origin_y_px = new_y;
                unsafe {
                    let _ = SetWindowPos(
                        self.hwnd,
                        HWND_TOPMOST,
                        new_x,
                        new_y,
                        0,
                        0,
                        SWP_NOACTIVATE | windows::Win32::UI::WindowsAndMessaging::SWP_NOSIZE,
                    );
                }
            }
        }

        self.set_visible(true);

        let inv_scale = 1.0 / dpi_scale;
        let dl = build_pointer_scene(
            state,
            prof,
            self.origin_x_px as f32 * inv_scale,
            self.origin_y_px as f32 * inv_scale,
            self.width_px as f32 * inv_scale,
            self.height_px as f32 * inv_scale,
            dpi_scale,
        );
        self.renderer.render(&dl);
    }

    pub fn set_visible(&mut self, visible: bool) {
        if self.visible == visible {
            return;
        }
        self.visible = visible;
        unsafe {
            let _ = ShowWindow(
                self.hwnd,
                if visible {
                    SW_SHOWNOACTIVATE
                } else {
                    SW_HIDE
                },
            );
        }
    }
}

impl Drop for PointerOverlayWindow {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

unsafe extern "system" fn ptr_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    DefWindowProcW(hwnd, msg, wparam, lparam)
}
