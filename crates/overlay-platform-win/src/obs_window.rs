use crate::d2d_renderer::D2dOverlayRenderer;
use overlay_core::config::AppConfig;
use overlay_core::state::OverlayState;
use overlay_render::scene::build_scene;
use std::path::PathBuf;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, LoadCursorW, RegisterClassW, SendMessageW,
    SetWindowPos, ShowWindow, HTCAPTION, HWND_NOTOPMOST, IDC_ARROW, SWP_NOACTIVATE, SW_HIDE,
    SW_SHOWNOACTIVATE, WM_LBUTTONDOWN, WM_NCLBUTTONDOWN, WNDCLASSW, WS_EX_NOREDIRECTIONBITMAP,
    WS_POPUP,
};

/// Dedicated, selectable top-level capture window for OBS Studio Window Capture (WGC).
///
/// Key OBS invariants:
/// - Does NOT set `WS_EX_TOOLWINDOW` so it appears directly in OBS Studio's Window Capture picker.
/// - Uses `WS_POPUP` (no titlebar/borders to crop) + `WS_EX_NOREDIRECTIONBITMAP` + DirectComposition
///   premultiplied-alpha swapchain so OBS WGC "Allow Transparency" captures crisp per-pixel alpha!
pub struct ObsCaptureWindow {
    hwnd: HWND,
    renderer: D2dOverlayRenderer,
    width_px: u32,
    height_px: u32,
    dpi: f32,
    visible: bool,
}

impl ObsCaptureWindow {
    pub fn new(width: u32, height: u32, assets_dir: PathBuf) -> Result<Self, String> {
        unsafe {
            let hinstance = GetModuleHandleW(PCWSTR::null()).unwrap_or_default();
            let class_name = w!("KeyPulseObsCaptureWindow");

            let wc = WNDCLASSW {
                lpfnWndProc: Some(obs_wnd_proc),
                hInstance: hinstance.into(),
                lpszClassName: class_name,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);

            let w_px = width.max(320);
            let h_px = height.max(160);

            let hwnd = CreateWindowExW(
                WS_EX_NOREDIRECTIONBITMAP,
                class_name,
                w!("KeyPulse Studio - OBS Capture"),
                WS_POPUP,
                80,
                80,
                w_px as i32,
                h_px as i32,
                None,
                None,
                hinstance,
                None,
            )
            .map_err(|e| format!("CreateWindowExW (OBS) failed: {e}"))?;

            let dpi = GetDpiForWindow(hwnd).max(96) as f32;
            let renderer = D2dOverlayRenderer::new(hwnd, w_px, h_px, dpi, assets_dir)?;

            Ok(Self {
                hwnd,
                renderer,
                width_px: w_px,
                height_px: h_px,
                dpi,
                visible: false,
            })
        }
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

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        let w = width.max(320);
        let h = height.max(160);
        if w == self.width_px && h == self.height_px {
            return;
        }
        self.width_px = w;
        self.height_px = h;
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                HWND_NOTOPMOST,
                0,
                0,
                w as i32,
                h as i32,
                SWP_NOACTIVATE | windows::Win32::UI::WindowsAndMessaging::SWP_NOMOVE,
            );
            let _ = self.renderer.resize(w, h, self.dpi);
        }
    }

    pub fn reload_skins(&mut self) {
        self.renderer.reload_skins();
    }

    pub fn render(&mut self, state: &OverlayState, config: &AppConfig) {
        if !self.visible {
            return;
        }
        let scale = (self.dpi / 96.0).max(1.0);
        let vw = self.width_px as f32 / scale;
        let vh = self.height_px as f32 / scale;
        let out = build_scene(state, config, vw, vh, false, true, &self.renderer);
        self.renderer.render(&out.draw_list);
    }
}

impl Drop for ObsCaptureWindow {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

unsafe extern "system" fn obs_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_LBUTTONDOWN {
        let _ = ReleaseCapture();
        let _ = SendMessageW(hwnd, WM_NCLBUTTONDOWN, WPARAM(HTCAPTION as usize), LPARAM(0));
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}
