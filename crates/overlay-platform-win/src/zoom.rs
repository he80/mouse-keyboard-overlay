use crate::d2d_renderer::D2dOverlayRenderer;
use overlay_core::config::{Rgba, ZoomConfig, ZoomMode};
use overlay_core::state::ease_out_cubic;
use overlay_render::draw::{DrawCommand, DrawList, Rect, TextAlign};
use std::cell::RefCell;
use std::path::PathBuf;
use windows::core::{s, w, PCWSTR};
use windows::Win32::Foundation::{BOOL, HMODULE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, GetMonitorInfoW,
    MonitorFromPoint, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    DIB_RGB_COLORS, MONITORINFO, MONITOR_DEFAULTTONEAREST, SRCCOPY,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_ESCAPE, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetCursorPos, GetSystemMetrics, LoadCursorW,
    RegisterClassW, SetCursor, SetForegroundWindow, SetWindowPos, ShowWindow, HWND_TOPMOST,
    IDC_ARROW, IDC_CROSS, SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE, SW_HIDE, SW_SHOW, WM_KEYDOWN,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONUP, WM_SETCURSOR, WNDCLASSW,
    WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

type MagInitializeFn = unsafe extern "system" fn() -> BOOL;
type MagUninitializeFn = unsafe extern "system" fn() -> BOOL;
type MagSetFullscreenTransformFn = unsafe extern "system" fn(f32, i32, i32) -> BOOL;

struct MagApi {
    _module: HMODULE,
    uninit: MagUninitializeFn,
    set_transform: MagSetFullscreenTransformFn,
}

impl MagApi {
    fn load() -> Option<Self> {
        unsafe {
            let module = LoadLibraryW(w!("Magnification.dll")).ok()?;
            let init_ptr = GetProcAddress(module, s!("MagInitialize"))?;
            let uninit_ptr = GetProcAddress(module, s!("MagUninitialize"))?;
            let set_ptr = GetProcAddress(module, s!("MagSetFullscreenTransform"))?;

            let init: MagInitializeFn = std::mem::transmute(init_ptr);
            let uninit: MagUninitializeFn = std::mem::transmute(uninit_ptr);
            let set_transform: MagSetFullscreenTransformFn = std::mem::transmute(set_ptr);

            if !init().as_bool() {
                return None;
            }
            Some(Self {
                _module: module,
                uninit,
                set_transform,
            })
        }
    }

    fn set_fullscreen(&self, factor: f32, x_offset: i32, y_offset: i32) {
        unsafe {
            let _ = (self.set_transform)(factor.max(1.0), x_offset, y_offset);
        }
    }
}

impl Drop for MagApi {
    fn drop(&mut self) {
        self.set_fullscreen(1.0, 0, 0);
        unsafe {
            let _ = (self.uninit)();
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ZoomOverlayMode {
    SelectingRegion,
    FreezeViewing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DrawTool {
    Freehand,
    Box,
    Arrow,
}

#[derive(Debug, Clone)]
enum AnnotationShape {
    Freehand {
        points: Vec<(f32, f32)>,
        color: Rgba,
    },
    Box {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        color: Rgba,
    },
    Arrow {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        color: Rgba,
    },
}

struct InteractiveZoomState {
    dragging: bool,
    start_x: i32,
    start_y: i32,
    cur_x: i32,
    cur_y: i32,
    mon_left: i32,
    mon_top: i32,
    dpi_scale: f32,
    completed_rect: Option<(i32, i32, i32, i32)>,
    cancelled: bool,
    exit_freeze_requested: bool,
    mode: Option<ZoomOverlayMode>,
    // Freeze-frame annotation studio state
    tool: DrawTool,
    pen_color: Rgba,
    annotations: Vec<AnnotationShape>,
    active_shape: Option<AnnotationShape>,
}

impl Default for InteractiveZoomState {
    fn default() -> Self {
        Self {
            dragging: false,
            start_x: 0,
            start_y: 0,
            cur_x: 0,
            cur_y: 0,
            mon_left: 0,
            mon_top: 0,
            dpi_scale: 1.0,
            completed_rect: None,
            cancelled: false,
            exit_freeze_requested: false,
            mode: None,
            tool: DrawTool::Freehand,
            pen_color: Rgba::new(1.0, 0.27, 0.23, 0.96), // Crisp studio red
            annotations: Vec::new(),
            active_shape: None,
        }
    }
}

thread_local! {
    static SELECT_STATE: RefCell<InteractiveZoomState> = RefCell::new(InteractiveZoomState::default());
}

#[derive(Debug, Clone, Copy)]
struct MonitorBounds {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
}

fn monitor_under_cursor() -> MonitorBounds {
    unsafe {
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let hmon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmon, &mut info).as_bool() {
            let w = (info.rcMonitor.right - info.rcMonitor.left).max(1);
            let h = (info.rcMonitor.bottom - info.rcMonitor.top).max(1);
            return MonitorBounds {
                left: info.rcMonitor.left,
                top: info.rcMonitor.top,
                width: w,
                height: h,
            };
        }
        MonitorBounds {
            left: 0,
            top: 0,
            width: GetSystemMetrics(SM_CXSCREEN).max(1),
            height: GetSystemMetrics(SM_CYSCREEN).max(1),
        }
    }
}

enum ActiveZoom {
    None,
    SelectingRegion { target_mode: ZoomMode },
    Live {
        mon: MonitorBounds,
        target_scale: f32,
        current_scale: f32,
        target_x: f32,
        target_y: f32,
        current_x: f32,
        current_y: f32,
        follow_cursor: bool,
        exiting: bool,
    },
    Freeze {
        bitmap: ID2D1Bitmap1,
        mon: MonitorBounds,
        target_src: Rect,
        progress: f32,
        exiting: bool,
    },
}

/// Multi-Monitor Screen Zoom & Region Magnification Controller with Freeze-Frame Drawing
/// (Freehand Pen, Highlight Boxes, and Arrows).
pub struct ZoomController {
    mag: Option<MagApi>,
    overlay_hwnd: HWND,
    renderer: D2dOverlayRenderer,
    active_mon: MonitorBounds,
    dpi: f32,
    state: ActiveZoom,
}

impl ZoomController {
    pub fn new(assets_dir: PathBuf) -> Result<Self, String> {
        unsafe {
            let hinstance = GetModuleHandleW(PCWSTR::null()).unwrap_or_default();
            let class_name = w!("KeyPulseZoomSurface");

            let wc = WNDCLASSW {
                lpfnWndProc: Some(zoom_wnd_proc),
                hInstance: hinstance.into(),
                lpszClassName: class_name,
                hCursor: LoadCursorW(None, IDC_CROSS).unwrap_or_default(),
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);

            let mon = monitor_under_cursor();
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOREDIRECTIONBITMAP,
                class_name,
                w!("KeyPulse Zoom Overlay"),
                WS_POPUP,
                mon.left,
                mon.top,
                mon.width,
                mon.height,
                None,
                None,
                hinstance,
                None,
            )
            .map_err(|e| format!("CreateWindowExW (Zoom) failed: {e}"))?;

            let dpi = GetDpiForWindow(hwnd).max(96) as f32;
            let renderer =
                D2dOverlayRenderer::new(hwnd, mon.width as u32, mon.height as u32, dpi, assets_dir)?;

            Ok(Self {
                mag: None,
                overlay_hwnd: hwnd,
                renderer,
                active_mon: mon,
                dpi,
                state: ActiveZoom::None,
            })
        }
    }

    pub fn is_active(&self) -> bool {
        !matches!(self.state, ActiveZoom::None)
    }

    fn sync_overlay_to_monitor(&mut self, mon: MonitorBounds) {
        self.active_mon = mon;
        unsafe {
            let _ = SetWindowPos(
                self.overlay_hwnd,
                HWND_TOPMOST,
                mon.left,
                mon.top,
                mon.width,
                mon.height,
                SWP_NOACTIVATE,
            );
            self.dpi = GetDpiForWindow(self.overlay_hwnd).max(96) as f32;
        }
        let _ = self
            .renderer
            .resize(mon.width as u32, mon.height as u32, self.dpi);
    }

    pub fn toggle_quick_zoom(&mut self, cfg: &ZoomConfig, mode_override: Option<ZoomMode>) {
        if self.is_active() {
            self.begin_exit();
            return;
        }

        let mon = monitor_under_cursor();
        let mut pt = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut pt);
        }
        let scale = cfg.default_scale.clamp(1.25, 5.0);
        let sw = mon.width as f32;
        let sh = mon.height as f32;
        let view_w = sw / scale;
        let view_h = sh / scale;
        let local_x = (pt.x - mon.left) as f32;
        let local_y = (pt.y - mon.top) as f32;
        let rx = (local_x - view_w * 0.5).clamp(0.0, (sw - view_w).max(0.0));
        let ry = (local_y - view_h * 0.5).clamp(0.0, (sh - view_h).max(0.0));

        match mode_override.unwrap_or(cfg.mode) {
            ZoomMode::LiveInteractive => {
                self.ensure_mag();
                self.state = ActiveZoom::Live {
                    mon,
                    target_scale: scale,
                    current_scale: 1.0,
                    target_x: mon.left as f32 + rx,
                    target_y: mon.top as f32 + ry,
                    current_x: mon.left as f32,
                    current_y: mon.top as f32,
                    follow_cursor: true,
                    exiting: false,
                };
            }
            ZoomMode::FreezeFrame => {
                self.start_freeze_zoom(mon, Rect::new(rx, ry, view_w, view_h), false);
            }
        }
    }

    /// Launches 1.0x Full-Screen Chalkboard / Freehand Annotate Mode (no zoom — draw arrows,
    /// boxes, and freehand strokes cleanly across the full current monitor!).
    pub fn toggle_full_screen_annotate(&mut self) {
        if self.is_active() {
            self.begin_exit();
            return;
        }
        let mon = monitor_under_cursor();
        self.start_freeze_zoom(
            mon,
            Rect::new(0.0, 0.0, mon.width as f32, mon.height as f32),
            true,
        );
    }

    pub fn start_or_toggle_region_select(&mut self, target_mode: ZoomMode) {
        if self.is_active() {
            self.begin_exit();
            return;
        }
        let mon = monitor_under_cursor();
        self.sync_overlay_to_monitor(mon);
        let dpi_scale = (self.dpi / 96.0).max(1.0);

        SELECT_STATE.with(|s| {
            let mut st = s.borrow_mut();
            *st = InteractiveZoomState {
                mode: Some(ZoomOverlayMode::SelectingRegion),
                mon_left: mon.left,
                mon_top: mon.top,
                dpi_scale,
                ..Default::default()
            };
        });
        self.state = ActiveZoom::SelectingRegion { target_mode };
        self.show_overlay(true);
        self.render_region_selector();
    }

    pub fn adjust_zoom_scale(&mut self, delta: f32) {
        if let ActiveZoom::Live {
            ref mut target_scale,
            exiting: false,
            ..
        } = self.state
        {
            *target_scale = (*target_scale + delta).clamp(1.25, 5.5);
        }
    }

    pub fn begin_exit(&mut self) {
        match &mut self.state {
            ActiveZoom::None => {}
            ActiveZoom::SelectingRegion { .. } => {
                self.state = ActiveZoom::None;
                self.show_overlay(false);
            }
            ActiveZoom::Live {
                mon,
                target_scale,
                target_x,
                target_y,
                exiting,
                ..
            } => {
                *target_scale = 1.0;
                *target_x = mon.left as f32;
                *target_y = mon.top as f32;
                *exiting = true;
            }
            ActiveZoom::Freeze { exiting, .. } => {
                *exiting = true;
            }
        }
    }

    pub fn tick(&mut self, dt: f32, cfg: &ZoomConfig) -> bool {
        let dt = dt.clamp(0.001, 0.05);

        match self.state {
            ActiveZoom::None => return false,
            ActiveZoom::SelectingRegion { target_mode } => {
                let (completed, cancelled) = SELECT_STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let comp = st.completed_rect.take();
                    let canc = st.cancelled;
                    (comp, canc)
                });

                if cancelled {
                    self.state = ActiveZoom::None;
                    self.show_overlay(false);
                    return false;
                }

                if let Some((x1, y1, x2, y2)) = completed {
                    self.show_overlay(false);
                    let mon = self.active_mon;
                    let rx = (x1.min(x2) - mon.left) as f32;
                    let ry = (y1.min(y2) - mon.top) as f32;
                    let rw = (x2 - x1).abs().max(48) as f32;
                    let rh = (y2 - y1).abs().max(48) as f32;
                    let sw = mon.width as f32;
                    let sh = mon.height as f32;

                    let factor = (sw / rw).min(sh / rh).clamp(1.25, 5.5);
                    let view_w = sw / factor;
                    let view_h = sh / factor;
                    let cx = rx + rw * 0.5;
                    let cy = ry + rh * 0.5;
                    let tx = (cx - view_w * 0.5).clamp(0.0, (sw - view_w).max(0.0));
                    let ty = (cy - view_h * 0.5).clamp(0.0, (sh - view_h).max(0.0));

                    match target_mode {
                        ZoomMode::LiveInteractive => {
                            self.ensure_mag();
                            self.state = ActiveZoom::Live {
                                mon,
                                target_scale: factor,
                                current_scale: 1.0,
                                target_x: mon.left as f32 + tx,
                                target_y: mon.top as f32 + ty,
                                current_x: mon.left as f32,
                                current_y: mon.top as f32,
                                follow_cursor: false,
                                exiting: false,
                            };
                        }
                        ZoomMode::FreezeFrame => {
                            self.start_freeze_zoom(mon, Rect::new(tx, ty, view_w, view_h), false);
                        }
                    }
                    return true;
                }

                self.render_region_selector();
                return true;
            }
            ActiveZoom::Live {
                mon,
                target_scale,
                ref mut current_scale,
                ref mut target_x,
                ref mut target_y,
                ref mut current_x,
                ref mut current_y,
                follow_cursor,
                exiting,
            } => {
                let sw = mon.width as f32;
                let sh = mon.height as f32;

                if follow_cursor && !exiting {
                    let mut pt = POINT::default();
                    unsafe {
                        let _ = GetCursorPos(&mut pt);
                    }
                    let view_w = sw / target_scale;
                    let view_h = sh / target_scale;
                    let local_x = (pt.x - mon.left) as f32;
                    let local_y = (pt.y - mon.top) as f32;
                    let desired_x = mon.left as f32
                        + (local_x - view_w * 0.5).clamp(0.0, (sw - view_w).max(0.0));
                    let desired_y = mon.top as f32
                        + (local_y - view_h * 0.5).clamp(0.0, (sh - view_h).max(0.0));

                    let dz = cfg.deadzone_px.clamp(0.0, 260.0) / target_scale;
                    if (desired_x - *target_x).abs() > dz {
                        *target_x = desired_x;
                    }
                    if (desired_y - *target_y).abs() > dz {
                        *target_y = desired_y;
                    }
                }

                let speed = (1.0 / cfg.smoothness.clamp(0.05, 0.5)) * dt;
                let alpha = speed.clamp(0.08, 0.45);
                *current_scale += (target_scale - *current_scale) * alpha;
                *current_x += (*target_x - *current_x) * alpha;
                *current_y += (*target_y - *current_y) * alpha;

                if exiting && (*current_scale - 1.0).abs() < 0.015 {
                    if let Some(ref mag) = self.mag {
                        mag.set_fullscreen(1.0, 0, 0);
                    }
                    self.state = ActiveZoom::None;
                    return false;
                }

                if let Some(ref mag) = self.mag {
                    mag.set_fullscreen(
                        *current_scale,
                        current_x.round() as i32,
                        current_y.round() as i32,
                    );
                }
                return true;
            }
            ActiveZoom::Freeze {
                ref bitmap,
                mon,
                target_src,
                ref mut progress,
                ref mut exiting,
            } => {
                let req_exit = SELECT_STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let v = st.exit_freeze_requested;
                    st.exit_freeze_requested = false;
                    v
                });
                if req_exit {
                    *exiting = true;
                }

                let rate = 1.0 / cfg.smoothness.clamp(0.08, 0.45);
                if *exiting {
                    *progress = (*progress - dt * rate * 0.45).max(0.0);
                } else {
                    *progress = (*progress + dt * rate * 0.45).min(1.0);
                }

                let t = ease_out_cubic(*progress);
                let sw = mon.width as f32;
                let sh = mon.height as f32;
                let src = Rect::new(
                    target_src.x * t,
                    target_src.y * t,
                    sw + (target_src.w - sw) * t,
                    sh + (target_src.h - sh) * t,
                );
                let dpi_scale = (self.dpi / 96.0).max(1.0);
                let vw = sw / dpi_scale;
                let vh = sh / dpi_scale;
                let dst = Rect::new(0.0, 0.0, vw, vh);

                let overlay = if !*exiting {
                    Some(build_freeze_annotations_drawlist(vw))
                } else {
                    None
                };

                self.renderer
                    .render_bitmap_crop(bitmap, src, dst, overlay.as_ref());

                if *exiting && *progress <= 0.005 {
                    self.state = ActiveZoom::None;
                    self.show_overlay(false);
                    SELECT_STATE.with(|s| {
                        let mut st = s.borrow_mut();
                        st.annotations.clear();
                        st.active_shape = None;
                    });
                    return false;
                }
                return true;
            }
        }
    }

    fn ensure_mag(&mut self) {
        if self.mag.is_none() {
            self.mag = MagApi::load();
        }
    }

    fn start_freeze_zoom(&mut self, mon: MonitorBounds, target_src: Rect, instant: bool) {
        self.show_overlay(false);
        self.sync_overlay_to_monitor(mon);
        let dpi_scale = (self.dpi / 96.0).max(1.0);

        if let Some(pixels) = capture_monitor_bgra(mon) {
            if let Ok(bitmap) =
                self.renderer
                    .load_bgra_bitmap(mon.width as u32, mon.height as u32, &pixels)
            {
                SELECT_STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    *st = InteractiveZoomState {
                        mode: Some(ZoomOverlayMode::FreezeViewing),
                        mon_left: mon.left,
                        mon_top: mon.top,
                        dpi_scale,
                        ..Default::default()
                    };
                });
                self.state = ActiveZoom::Freeze {
                    bitmap,
                    mon,
                    target_src,
                    progress: if instant { 1.0 } else { 0.0 },
                    exiting: false,
                };
                self.show_overlay(true);
            }
        }
    }

    fn show_overlay(&self, show: bool) {
        unsafe {
            if show {
                let _ = SetWindowPos(
                    self.overlay_hwnd,
                    HWND_TOPMOST,
                    self.active_mon.left,
                    self.active_mon.top,
                    self.active_mon.width,
                    self.active_mon.height,
                    SWP_NOACTIVATE,
                );
                let _ = ShowWindow(self.overlay_hwnd, SW_SHOW);
                let _ = SetForegroundWindow(self.overlay_hwnd);
            } else {
                let _ = ShowWindow(self.overlay_hwnd, SW_HIDE);
            }
        }
    }

    fn render_region_selector(&mut self) {
        let dpi_scale = (self.dpi / 96.0).max(1.0);
        let vw = self.active_mon.width as f32 / dpi_scale;
        let vh = self.active_mon.height as f32 / dpi_scale;
        let ml = self.active_mon.left;
        let mt = self.active_mon.top;

        let (dragging, sx, sy, cx, cy) = SELECT_STATE.with(|s| {
            let st = s.borrow();
            (st.dragging, st.start_x, st.start_y, st.cur_x, st.cur_y)
        });

        let mut list = DrawList::default();
        list.push(DrawCommand::FillRect {
            rect: Rect::new(0.0, 0.0, vw, vh),
            color: Rgba::new(0.02, 0.03, 0.05, 0.30),
        });

        let banner_w = 400.0;
        let banner_h = 34.0;
        let banner = Rect::new((vw - banner_w) * 0.5, 24.0, banner_w, banner_h);
        list.push(DrawCommand::FillRoundedRect {
            rect: banner,
            radius: 10.0,
            color: Rgba::new(0.06, 0.07, 0.10, 0.88),
        });
        list.push(DrawCommand::StrokeRoundedRect {
            rect: banner,
            radius: 10.0,
            color: Rgba::new(0.28, 0.62, 1.0, 0.90),
            stroke_width: 1.5,
        });
        list.push(DrawCommand::DrawText {
            rect: banner,
            text: "Drag to select zoom region  ·  Esc or Right-Click to cancel".to_string(),
            font_family: "Segoe UI".to_string(),
            font_size: 13.0,
            bold: true,
            color: Rgba::new(0.97, 0.98, 1.0, 0.98),
            align: TextAlign::Center,
        });

        if dragging {
            let x1 = (sx.min(cx) - ml) as f32 / dpi_scale;
            let y1 = (sy.min(cy) - mt) as f32 / dpi_scale;
            let w = (cx - sx).abs() as f32 / dpi_scale;
            let h = (cy - sy).abs() as f32 / dpi_scale;
            let sel = Rect::new(x1, y1, w, h);

            list.push(DrawCommand::FillRoundedRect {
                rect: sel,
                radius: 4.0,
                color: Rgba::new(0.28, 0.62, 1.0, 0.14),
            });
            list.push(DrawCommand::StrokeRoundedRect {
                rect: sel,
                radius: 4.0,
                color: Rgba::new(0.32, 0.68, 1.0, 0.98),
                stroke_width: 2.2,
            });

            let dim_label = format!("{} × {} px", (cx - sx).abs(), (cy - sy).abs());
            let badge = Rect::new(x1, (y1 - 26.0).max(4.0), 106.0, 22.0);
            list.push(DrawCommand::FillRoundedRect {
                rect: badge,
                radius: 6.0,
                color: Rgba::new(0.06, 0.07, 0.10, 0.90),
            });
            list.push(DrawCommand::DrawText {
                rect: badge,
                text: dim_label,
                font_family: "Segoe UI".to_string(),
                font_size: 11.5,
                bold: true,
                color: Rgba::new(0.95, 0.98, 1.0, 0.98),
                align: TextAlign::Center,
            });
        }

        self.renderer.render(&list);
    }
}

fn build_freeze_annotations_drawlist(viewport_w: f32) -> DrawList {
    let mut list = DrawList::default();
    SELECT_STATE.with(|s| {
        let st = s.borrow();

        for shape in st.annotations.iter().chain(st.active_shape.iter()) {
            emit_annotation(&mut list, shape);
        }

        // Sleek floating Freeze-Frame Drawing Toolbar at top center
        let tool_name = match st.tool {
            DrawTool::Freehand => "1 Pen",
            DrawTool::Box => "2 Box",
            DrawTool::Arrow => "3 Arrow",
        };
        let bar_w = 520.0;
        let bar_h = 30.0;
        let bx = (viewport_w - bar_w) * 0.5;
        let by = 16.0;
        let bar = Rect::new(bx, by, bar_w, bar_h);

        list.push(DrawCommand::FillRoundedRect {
            rect: bar,
            radius: 10.0,
            color: Rgba::new(0.06, 0.07, 0.10, 0.84),
        });
        list.push(DrawCommand::StrokeRoundedRect {
            rect: bar,
            radius: 10.0,
            color: st.pen_color.mul_alpha(0.85),
            stroke_width: 1.4,
        });
        // Active pen color dot
        list.push(DrawCommand::FillCircle {
            cx: bx + 16.0,
            cy: by + bar_h * 0.5,
            radius: 5.5,
            color: st.pen_color,
        });
        list.push(DrawCommand::DrawText {
            rect: Rect::new(bx + 26.0, by, bar_w - 32.0, bar_h),
            text: format!(
                "[{tool_name}]  1 Pen · 2 Box (Shift) · 3 Arrow (Ctrl) · R/Y/B/G · Z Undo · C Clear · Esc Exit"
            ),
            font_family: "Segoe UI".to_string(),
            font_size: 11.5,
            bold: true,
            color: Rgba::new(0.95, 0.97, 1.0, 0.95),
            align: TextAlign::Center,
        });
    });
    list
}

fn emit_annotation(list: &mut DrawList, shape: &AnnotationShape) {
    match shape {
        AnnotationShape::Freehand { points, color } => {
            if points.len() == 1 {
                list.push(DrawCommand::FillCircle {
                    cx: points[0].0,
                    cy: points[0].1,
                    radius: 2.5,
                    color: *color,
                });
            } else {
                for w in points.windows(2) {
                    list.push(DrawCommand::DrawLine {
                        x1: w[0].0,
                        y1: w[0].1,
                        x2: w[1].0,
                        y2: w[1].1,
                        color: *color,
                        stroke_width: 4.0,
                    });
                }
            }
        }
        AnnotationShape::Box {
            x1,
            y1,
            x2,
            y2,
            color,
        } => {
            let rx = x1.min(*x2);
            let ry = y1.min(*y2);
            let rw = (x2 - x1).abs();
            let rh = (y2 - y1).abs();
            let rect = Rect::new(rx, ry, rw, rh);
            list.push(DrawCommand::FillRoundedRect {
                rect,
                radius: 6.0,
                color: color.mul_alpha(0.14),
            });
            list.push(DrawCommand::StrokeRoundedRect {
                rect,
                radius: 6.0,
                color: *color,
                stroke_width: 3.4,
            });
        }
        AnnotationShape::Arrow {
            x1,
            y1,
            x2,
            y2,
            color,
        } => {
            list.push(DrawCommand::DrawLine {
                x1: *x1,
                y1: *y1,
                x2: *x2,
                y2: *y2,
                color: *color,
                stroke_width: 3.8,
            });
            let dx = x2 - x1;
            let dy = y2 - y1;
            let len = dx.hypot(dy);
            if len > 8.0 {
                let angle = dy.atan2(dx);
                let head_len = 16.0;
                let spread = 0.48;
                let lx = x2 - head_len * (angle - spread).cos();
                let ly = y2 - head_len * (angle - spread).sin();
                let rx = x2 - head_len * (angle + spread).cos();
                let ry = y2 - head_len * (angle + spread).sin();
                list.push(DrawCommand::DrawLine {
                    x1: *x2,
                    y1: *y2,
                    x2: lx,
                    y2: ly,
                    color: *color,
                    stroke_width: 3.8,
                });
                list.push(DrawCommand::DrawLine {
                    x1: *x2,
                    y1: *y2,
                    x2: rx,
                    y2: ry,
                    color: *color,
                    stroke_width: 3.8,
                });
            }
        }
    }
}

impl Drop for ZoomController {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.overlay_hwnd);
        }
    }
}

fn capture_monitor_bgra(mon: MonitorBounds) -> Option<Vec<u8>> {
    unsafe {
        let screen_dc = GetDC(HWND::default());
        if screen_dc.is_invalid() {
            return None;
        }
        let mem_dc = CreateCompatibleDC(screen_dc);
        if mem_dc.is_invalid() {
            ReleaseDC(HWND::default(), screen_dc);
            return None;
        }

        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: mon.width,
                biHeight: -mon.height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut bits_ptr: *mut core::ffi::c_void = std::ptr::null_mut();
        let Ok(dib) = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0) else {
            let _ = DeleteDC(mem_dc);
            ReleaseDC(HWND::default(), screen_dc);
            return None;
        };

        let old = SelectObject(mem_dc, dib);
        let ok = BitBlt(
            mem_dc,
            0,
            0,
            mon.width,
            mon.height,
            screen_dc,
            mon.left,
            mon.top,
            SRCCOPY,
        )
        .is_ok();
        let out = if ok && !bits_ptr.is_null() {
            let byte_len = (mon.width * mon.height * 4) as usize;
            let mut buf = vec![0u8; byte_len];
            std::ptr::copy_nonoverlapping(bits_ptr as *const u8, buf.as_mut_ptr(), byte_len);
            for chunk in buf.chunks_exact_mut(4) {
                chunk[3] = 255;
            }
            Some(buf)
        } else {
            None
        };

        SelectObject(mem_dc, old);
        let _ = DeleteObject(dib);
        let _ = DeleteDC(mem_dc);
        ReleaseDC(HWND::default(), screen_dc);
        out
    }
}

unsafe extern "system" fn zoom_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => {
            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let shift_down = (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;
            let ctrl_down = (GetAsyncKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;

            SELECT_STATE.with(|s| {
                let mut st = s.borrow_mut();
                match st.mode {
                    Some(ZoomOverlayMode::SelectingRegion) => {
                        st.dragging = true;
                        st.start_x = pt.x;
                        st.start_y = pt.y;
                        st.cur_x = pt.x;
                        st.cur_y = pt.y;
                    }
                    Some(ZoomOverlayMode::FreezeViewing) => {
                        let lx = (pt.x - st.mon_left) as f32 / st.dpi_scale;
                        let ly = (pt.y - st.mon_top) as f32 / st.dpi_scale;
                        let effective_tool = if shift_down {
                            DrawTool::Box
                        } else if ctrl_down {
                            DrawTool::Arrow
                        } else {
                            st.tool
                        };
                        let col = st.pen_color;
                        st.active_shape = Some(match effective_tool {
                            DrawTool::Freehand => AnnotationShape::Freehand {
                                points: vec![(lx, ly)],
                                color: col,
                            },
                            DrawTool::Box => AnnotationShape::Box {
                                x1: lx,
                                y1: ly,
                                x2: lx,
                                y2: ly,
                                color: col,
                            },
                            DrawTool::Arrow => AnnotationShape::Arrow {
                                x1: lx,
                                y1: ly,
                                x2: lx,
                                y2: ly,
                                color: col,
                            },
                        });
                    }
                    None => {}
                }
            });
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            SELECT_STATE.with(|s| {
                let mut st = s.borrow_mut();
                match st.mode {
                    Some(ZoomOverlayMode::SelectingRegion) => {
                        if st.dragging {
                            st.cur_x = pt.x;
                            st.cur_y = pt.y;
                        }
                    }
                    Some(ZoomOverlayMode::FreezeViewing) => {
                        let lx = (pt.x - st.mon_left) as f32 / st.dpi_scale;
                        let ly = (pt.y - st.mon_top) as f32 / st.dpi_scale;
                        if let Some(ref mut shape) = st.active_shape {
                            match shape {
                                AnnotationShape::Freehand { points, .. } => {
                                    if let Some(&(px, py)) = points.last() {
                                        if (lx - px).hypot(ly - py) >= 2.0 {
                                            points.push((lx, ly));
                                        }
                                    }
                                }
                                AnnotationShape::Box { x2, y2, .. }
                                | AnnotationShape::Arrow { x2, y2, .. } => {
                                    *x2 = lx;
                                    *y2 = ly;
                                }
                            }
                        }
                    }
                    None => {}
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            SELECT_STATE.with(|s| {
                let mut st = s.borrow_mut();
                match st.mode {
                    Some(ZoomOverlayMode::SelectingRegion) => {
                        if st.dragging {
                            st.dragging = false;
                            st.cur_x = pt.x;
                            st.cur_y = pt.y;
                            st.completed_rect = Some((st.start_x, st.start_y, pt.x, pt.y));
                        }
                    }
                    Some(ZoomOverlayMode::FreezeViewing) => {
                        if let Some(shape) = st.active_shape.take() {
                            st.annotations.push(shape);
                        }
                    }
                    None => {}
                }
            });
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            SELECT_STATE.with(|s| {
                let mut st = s.borrow_mut();
                match st.mode {
                    Some(ZoomOverlayMode::SelectingRegion) => st.cancelled = true,
                    Some(ZoomOverlayMode::FreezeViewing) => st.exit_freeze_requested = true,
                    _ => {}
                }
            });
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            SELECT_STATE.with(|s| {
                let mut st = s.borrow_mut();
                if vk == VK_ESCAPE.0 {
                    match st.mode {
                        Some(ZoomOverlayMode::SelectingRegion) => st.cancelled = true,
                        Some(ZoomOverlayMode::FreezeViewing) => st.exit_freeze_requested = true,
                        _ => {}
                    }
                    return;
                }
                if st.mode == Some(ZoomOverlayMode::FreezeViewing) {
                    match vk as u8 {
                        b'1' => st.tool = DrawTool::Freehand,
                        b'2' => st.tool = DrawTool::Box,
                        b'3' => st.tool = DrawTool::Arrow,
                        b'R' => st.pen_color = Rgba::new(1.0, 0.27, 0.23, 0.96),
                        b'Y' => st.pen_color = Rgba::new(1.0, 0.84, 0.08, 0.96),
                        b'B' => st.pen_color = Rgba::new(0.24, 0.64, 1.0, 0.96),
                        b'G' => st.pen_color = Rgba::new(0.20, 0.84, 0.44, 0.96),
                        b'Z' => {
                            st.annotations.pop();
                        }
                        b'C' => {
                            st.annotations.clear();
                            st.active_shape = None;
                        }
                        _ => {}
                    }
                }
            });
            LRESULT(0)
        }
        WM_SETCURSOR => {
            let cur_id = SELECT_STATE.with(|s| match s.borrow().mode {
                Some(ZoomOverlayMode::SelectingRegion) | Some(ZoomOverlayMode::FreezeViewing) => {
                    IDC_CROSS
                }
                _ => IDC_ARROW,
            });
            if let Ok(cur) = LoadCursorW(None, cur_id) {
                SetCursor(cur);
            }
            LRESULT(1)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
