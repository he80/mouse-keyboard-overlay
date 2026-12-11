use overlay_core::config::Rgba;
use overlay_core::skin::LoadedSkin;
use overlay_render::draw::{DrawCommand, DrawList, Rect, TextAlign, TextMeasurer};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use windows::core::{Interface, HSTRING, PCWSTR};
use windows::Win32::Foundation::{GENERIC_READ, HWND};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap1, ID2D1Device, ID2D1DeviceContext, ID2D1Factory1,
    ID2D1SolidColorBrush, ID2D1StrokeStyle, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
    D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES1,
    D2D1_CAP_STYLE_ROUND, D2D1_COMBINE_MODE_EXCLUDE, D2D1_DEVICE_CONTEXT_OPTIONS_NONE,
    D2D1_ELLIPSE, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_INTERPOLATION_MODE_LINEAR,
    D2D1_LAYER_OPTIONS1_NONE, D2D1_LAYER_PARAMETERS1, D2D1_LINE_JOIN_ROUND, D2D1_ROUNDED_RECT,
    D2D1_STROKE_STYLE_PROPERTIES1,
};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_1,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
};
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_REGULAR,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TEXT_METRICS,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory2, IDXGIDevice, IDXGIFactory2, IDXGISurface, IDXGISwapChain1,
    DXGI_CREATE_FACTORY_FLAGS, DXGI_PRESENT, DXGI_SCALING_STRETCH, DXGI_SWAP_CHAIN_DESC1,
    DXGI_SWAP_CHAIN_FLAG, DXGI_SWAP_EFFECT_FLIP_DISCARD, DXGI_USAGE_RENDER_TARGET_OUTPUT,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapPaletteTypeMedianCut, WICDecodeMetadataCacheOnLoad,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};

pub struct D2dOverlayRenderer {
    _d3d_device: ID3D11Device,
    _d2d_factory: ID2D1Factory1,
    _d2d_device: ID2D1Device,
    d2d_ctx: ID2D1DeviceContext,
    dwrite_factory: IDWriteFactory,
    wic_factory: Option<IWICImagingFactory>,
    dcomp_device: IDCompositionDevice,
    _dcomp_target: IDCompositionTarget,
    _dcomp_visual: IDCompositionVisual,
    swap_chain: IDXGISwapChain1,
    target_bitmap: Option<ID2D1Bitmap1>,
    brush: ID2D1SolidColorBrush,
    round_stroke: ID2D1StrokeStyle,
    dpi: f32,
    assets_dir: PathBuf,
    skins: HashMap<String, LoadedSkin>,
    bitmap_cache: HashMap<(String, String), Option<ID2D1Bitmap1>>,
    file_bitmap_cache: HashMap<String, Option<ID2D1Bitmap1>>,
    text_formats: RefCell<HashMap<(String, u32, bool), IDWriteTextFormat>>,
    text_metrics_cache: RefCell<HashMap<(String, String, u32, bool), (f32, f32)>>,
}

impl D2dOverlayRenderer {
    pub fn new(
        hwnd: HWND,
        width_px: u32,
        height_px: u32,
        dpi: f32,
        assets_dir: PathBuf,
    ) -> Result<Self, String> {
        unsafe {
            let feature_levels = [D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0];
            let mut d3d_device: Option<ID3D11Device> = None;
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                None,
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&feature_levels),
                D3D11_SDK_VERSION,
                Some(&mut d3d_device),
                None,
                None,
            )
            .map_err(|e| format!("D3D11CreateDevice failed: {e}"))?;
            let d3d_device = d3d_device.ok_or("D3D11CreateDevice returned null")?;
            let dxgi_device: IDXGIDevice = d3d_device
                .cast()
                .map_err(|e| format!("Cast IDXGIDevice failed: {e}"))?;

            let dxgi_factory: IDXGIFactory2 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0))
                .map_err(|e| format!("CreateDXGIFactory2 failed: {e}"))?;

            let sc_desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: width_px.max(1),
                Height: height_px.max(1),
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                Stereo: false.into(),
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                Scaling: DXGI_SCALING_STRETCH,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
                Flags: 0,
            };

            let swap_chain: IDXGISwapChain1 = dxgi_factory
                .CreateSwapChainForComposition(&dxgi_device, &sc_desc, None)
                .map_err(|e| format!("CreateSwapChainForComposition failed: {e}"))?;

            let d2d_factory: ID2D1Factory1 =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)
                    .map_err(|e| format!("D2D1CreateFactory failed: {e}"))?;
            let d2d_device = d2d_factory
                .CreateDevice(&dxgi_device)
                .map_err(|e| format!("D2D CreateDevice failed: {e}"))?;
            let d2d_ctx = d2d_device
                .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)
                .map_err(|e| format!("D2D CreateDeviceContext failed: {e}"))?;

            let dwrite_factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)
                .map_err(|e| format!("DWriteCreateFactory failed: {e}"))?;

            let wic_factory: Option<IWICImagingFactory> =
                CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok();

            let dcomp_device: IDCompositionDevice = DCompositionCreateDevice(&dxgi_device)
                .map_err(|e| format!("DCompositionCreateDevice failed: {e}"))?;
            let dcomp_target = dcomp_device
                .CreateTargetForHwnd(hwnd, true)
                .map_err(|e| format!("CreateTargetForHwnd failed: {e}"))?;
            let dcomp_visual = dcomp_device
                .CreateVisual()
                .map_err(|e| format!("CreateVisual failed: {e}"))?;
            dcomp_visual
                .SetContent(&swap_chain)
                .map_err(|e| format!("Visual SetContent failed: {e}"))?;
            dcomp_target
                .SetRoot(&dcomp_visual)
                .map_err(|e| format!("Target SetRoot failed: {e}"))?;
            dcomp_device
                .Commit()
                .map_err(|e| format!("DComposition Commit failed: {e}"))?;

            let brush = d2d_ctx
                .CreateSolidColorBrush(&D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }, None)
                .map_err(|e| format!("CreateSolidColorBrush failed: {e}"))?;

            let stroke_props = D2D1_STROKE_STYLE_PROPERTIES1 {
                startCap: D2D1_CAP_STYLE_ROUND,
                endCap: D2D1_CAP_STYLE_ROUND,
                dashCap: D2D1_CAP_STYLE_ROUND,
                lineJoin: D2D1_LINE_JOIN_ROUND,
                miterLimit: 10.0,
                ..Default::default()
            };
            let round_stroke: ID2D1StrokeStyle = d2d_factory
                .CreateStrokeStyle(&stroke_props, None)
                .map_err(|e| format!("CreateStrokeStyle failed: {e}"))?
                .into();

            let mut renderer = Self {
                _d3d_device: d3d_device,
                _d2d_factory: d2d_factory,
                _d2d_device: d2d_device,
                d2d_ctx,
                dwrite_factory,
                wic_factory,
                dcomp_device,
                _dcomp_target: dcomp_target,
                _dcomp_visual: dcomp_visual,
                swap_chain,
                target_bitmap: None,
                brush,
                round_stroke,
                dpi,
                assets_dir,
                skins: HashMap::new(),
                bitmap_cache: HashMap::new(),
                file_bitmap_cache: HashMap::new(),
                text_formats: RefCell::new(HashMap::new()),
                text_metrics_cache: RefCell::new(HashMap::new()),
            };
            renderer.bind_swapchain_target()?;
            renderer.load_bundled_skins();
            Ok(renderer)
        }
    }

    pub fn reload_skins(&mut self) {
        self.skins.clear();
        self.bitmap_cache.clear();
        self.file_bitmap_cache.clear();
        self.load_bundled_skins();
    }

    pub fn load_bgra_bitmap(
        &self,
        width: u32,
        height: u32,
        bgra_pixels: &[u8],
    ) -> Result<ID2D1Bitmap1, String> {
        unsafe {
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                ..Default::default()
            };
            self.d2d_ctx
                .CreateBitmap(
                    windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_U { width, height },
                    Some(bgra_pixels.as_ptr() as *const _),
                    width * 4,
                    &props,
                )
                .map_err(|e| format!("CreateBitmap failed: {e}"))
        }
    }

    pub fn render_bitmap_crop(
        &mut self,
        bmp: &ID2D1Bitmap1,
        src_rect: Rect,
        dst_rect: Rect,
        overlay: Option<&DrawList>,
    ) {
        unsafe {
            self.d2d_ctx.BeginDraw();
            self.d2d_ctx.Clear(Some(&D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            }));
            self.d2d_ctx.DrawBitmap(
                bmp,
                Some(&to_d2d_rect(dst_rect)),
                1.0,
                D2D1_INTERPOLATION_MODE_LINEAR,
                Some(&to_d2d_rect(src_rect)),
                None,
            );
            if let Some(dl) = overlay {
                self.execute_commands(dl);
            }
            let _ = self.d2d_ctx.EndDraw(None, None);
            let _ = self.swap_chain.Present(0, DXGI_PRESENT(0));
        }
    }

    fn load_bundled_skins(&mut self) {
        let skins_root = self.assets_dir.join("skins");
        if let Ok(entries) = std::fs::read_dir(&skins_root) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if let Ok(skin) = LoadedSkin::load_from_dir(&path) {
                        self.skins.insert(skin.manifest.id.clone(), skin);
                    }
                }
            }
        }
    }

    unsafe fn bind_swapchain_target(&mut self) -> Result<(), String> {
        let surface: IDXGISurface = self
            .swap_chain
            .GetBuffer(0)
            .map_err(|e| format!("SwapChain GetBuffer failed: {e}"))?;

        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: self.dpi,
            dpiY: self.dpi,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            ..Default::default()
        };

        let bmp = self
            .d2d_ctx
            .CreateBitmapFromDxgiSurface(&surface, Some(&props))
            .map_err(|e| format!("CreateBitmapFromDxgiSurface failed: {e}"))?;

        self.d2d_ctx.SetTarget(&bmp);
        self.d2d_ctx.SetDpi(self.dpi, self.dpi);
        self.target_bitmap = Some(bmp);
        Ok(())
    }

    pub fn resize(&mut self, width_px: u32, height_px: u32, dpi: f32) -> Result<(), String> {
        unsafe {
            self.dpi = dpi;
            self.d2d_ctx.SetTarget(None);
            self.target_bitmap = None;
            self.swap_chain
                .ResizeBuffers(
                    0,
                    width_px.max(1),
                    height_px.max(1),
                    DXGI_FORMAT_B8G8R8A8_UNORM,
                    DXGI_SWAP_CHAIN_FLAG(0),
                )
                .map_err(|e| format!("ResizeBuffers failed: {e}"))?;
            self.bind_swapchain_target()?;
            let _ = self.dcomp_device.Commit();
            Ok(())
        }
    }

    pub fn render(&mut self, draw_list: &DrawList) {
        unsafe {
            self.d2d_ctx.BeginDraw();
            self.d2d_ctx.Clear(Some(&D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            }));
            self.execute_commands(draw_list);
            let _ = self.d2d_ctx.EndDraw(None, None);
            // DComp swapchains are already VSync-composited by DWM; syncInterval=0 never stalls UI thread!
            let _ = self.swap_chain.Present(0, DXGI_PRESENT(0));
        }
    }

    unsafe fn execute_commands(&mut self, draw_list: &DrawList) {
        for cmd in &draw_list.commands {
                match cmd {
                    DrawCommand::PushRoundedClip { rect, radius } => {
                        let d2d_rect = to_d2d_rect(*rect);
                        let rr = D2D1_ROUNDED_RECT {
                            rect: d2d_rect,
                            radiusX: *radius,
                            radiusY: *radius,
                        };
                        if let Ok(geom) = self._d2d_factory.CreateRoundedRectangleGeometry(&rr) {
                            let params = D2D1_LAYER_PARAMETERS1 {
                                // Tight content bounds avoid full-screen offscreen layer allocation!
                                contentBounds: d2d_rect,
                                geometricMask: std::mem::ManuallyDrop::new(Some(geom.into())),
                                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                                maskTransform: windows::Foundation::Numerics::Matrix3x2::identity(),
                                opacity: 1.0,
                                opacityBrush: std::mem::ManuallyDrop::new(None),
                                layerOptions: D2D1_LAYER_OPTIONS1_NONE,
                            };
                            self.d2d_ctx.PushLayer(&params, None);
                            let mut p = params;
                            std::mem::ManuallyDrop::drop(&mut p.geometricMask);
                            std::mem::ManuallyDrop::drop(&mut p.opacityBrush);
                        }
                    }
                    DrawCommand::PopClip => {
                        self.d2d_ctx.PopLayer();
                    }
                    DrawCommand::FillRect { rect, color } => {
                        self.brush.SetColor(&to_d2d_color(*color));
                        self.d2d_ctx.FillRectangle(&to_d2d_rect(*rect), &self.brush);
                    }
                    DrawCommand::FillRoundedRect {
                        rect,
                        radius,
                        color,
                    } => {
                        self.brush.SetColor(&to_d2d_color(*color));
                        let rr = D2D1_ROUNDED_RECT {
                            rect: to_d2d_rect(*rect),
                            radiusX: *radius,
                            radiusY: *radius,
                        };
                        self.d2d_ctx.FillRoundedRectangle(&rr, &self.brush);
                    }
                    DrawCommand::StrokeRoundedRect {
                        rect,
                        radius,
                        color,
                        stroke_width,
                    } => {
                        self.brush.SetColor(&to_d2d_color(*color));
                        let rr = D2D1_ROUNDED_RECT {
                            rect: to_d2d_rect(*rect),
                            radiusX: *radius,
                            radiusY: *radius,
                        };
                        self.d2d_ctx.DrawRoundedRectangle(
                            &rr,
                            &self.brush,
                            *stroke_width,
                            Some(&self.round_stroke),
                        );
                    }
                    DrawCommand::FillCircle {
                        cx,
                        cy,
                        radius,
                        color,
                    } => {
                        self.brush.SetColor(&to_d2d_color(*color));
                        let ell = D2D1_ELLIPSE {
                            point: D2D_POINT_2F { x: *cx, y: *cy },
                            radiusX: *radius,
                            radiusY: *radius,
                        };
                        self.d2d_ctx.FillEllipse(&ell, &self.brush);
                    }
                    DrawCommand::StrokeCircle {
                        cx,
                        cy,
                        radius,
                        color,
                        stroke_width,
                    } => {
                        self.brush.SetColor(&to_d2d_color(*color));
                        let ell = D2D1_ELLIPSE {
                            point: D2D_POINT_2F { x: *cx, y: *cy },
                            radiusX: *radius,
                            radiusY: *radius,
                        };
                        self.d2d_ctx
                            .DrawEllipse(&ell, &self.brush, *stroke_width, Some(&self.round_stroke));
                    }
                    DrawCommand::FillSpotlightMask {
                        bounds,
                        cx,
                        cy,
                        hole_radius,
                        dim_color,
                    } => {
                        if let (Ok(rect_geom), Ok(ell_geom), Ok(path_geom)) = (
                            self._d2d_factory
                                .CreateRectangleGeometry(&to_d2d_rect(*bounds)),
                            self._d2d_factory.CreateEllipseGeometry(&D2D1_ELLIPSE {
                                point: D2D_POINT_2F { x: *cx, y: *cy },
                                radiusX: *hole_radius,
                                radiusY: *hole_radius,
                            }),
                            self._d2d_factory.CreatePathGeometry(),
                        ) {
                            if let Ok(sink) = path_geom.Open() {
                                let _ = rect_geom.CombineWithGeometry(
                                    &ell_geom,
                                    D2D1_COMBINE_MODE_EXCLUDE,
                                    None,
                                    0.25,
                                    &sink,
                                );
                                let _ = sink.Close();
                                self.brush.SetColor(&to_d2d_color(*dim_color));
                                self.d2d_ctx.FillGeometry(&path_geom, &self.brush, None);
                            }
                        }
                    }
                    DrawCommand::DrawLine {
                        x1,
                        y1,
                        x2,
                        y2,
                        color,
                        stroke_width,
                    } => {
                        self.brush.SetColor(&to_d2d_color(*color));
                        self.d2d_ctx.DrawLine(
                            D2D_POINT_2F { x: *x1, y: *y1 },
                            D2D_POINT_2F { x: *x2, y: *y2 },
                            &self.brush,
                            *stroke_width,
                            Some(&self.round_stroke),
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
                        self.brush.SetColor(&to_d2d_color(*color));
                        let half_w = *width * 0.5;
                        let half_h = *height * 0.5;
                        let (tip_y, base_y) = if *up {
                            (*cy - half_h, *cy + half_h)
                        } else {
                            (*cy + half_h, *cy - half_h)
                        };
                        let left = D2D_POINT_2F {
                            x: *cx - half_w,
                            y: base_y,
                        };
                        let tip = D2D_POINT_2F { x: *cx, y: tip_y };
                        let right = D2D_POINT_2F {
                            x: *cx + half_w,
                            y: base_y,
                        };
                        self.d2d_ctx.DrawLine(
                            left,
                            tip,
                            &self.brush,
                            *stroke_width,
                            Some(&self.round_stroke),
                        );
                        self.d2d_ctx.DrawLine(
                            tip,
                            right,
                            &self.brush,
                            *stroke_width,
                            Some(&self.round_stroke),
                        );
                    }
                    DrawCommand::DrawText {
                        rect,
                        text,
                        font_family,
                        font_size,
                        bold,
                        color,
                        align,
                    } => {
                        if let Some(fmt) = self.get_or_create_text_format(font_family, *font_size, *bold) {
                            let d_align = match align {
                                TextAlign::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
                                TextAlign::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
                                TextAlign::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
                            };
                            let _ = fmt.SetTextAlignment(d_align);
                            self.brush.SetColor(&to_d2d_color(*color));
                            let wide: Vec<u16> = text.encode_utf16().collect();
                            self.d2d_ctx.DrawText(
                                &wide,
                                &fmt,
                                &to_d2d_rect(*rect),
                                &self.brush,
                                windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                                windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
                            );
                        }
                    }
                    DrawCommand::DrawSprite {
                        rect,
                        skin_id,
                        sprite_key,
                        opacity,
                    } => {
                        if let Some(bmp) = self.get_or_load_sprite(skin_id, sprite_key) {
                            self.d2d_ctx.DrawBitmap(
                                &bmp,
                                Some(&to_d2d_rect(*rect)),
                                *opacity,
                                D2D1_INTERPOLATION_MODE_LINEAR,
                                None,
                                None,
                            );
                        } else {
                            // Clean fallback outline when e.g. `idle` sprite isn't supplied yet
                            self.brush.SetColor(&D2D1_COLOR_F {
                                r: 0.08,
                                g: 0.09,
                                b: 0.11,
                                a: 0.72 * *opacity,
                            });
                            let rr = D2D1_ROUNDED_RECT {
                                rect: to_d2d_rect(*rect),
                                radiusX: rect.w * 0.42,
                                radiusY: rect.w * 0.42,
                            };
                            self.d2d_ctx.FillRoundedRectangle(&rr, &self.brush);
                            self.brush.SetColor(&D2D1_COLOR_F {
                                r: 1.0,
                                g: 1.0,
                                b: 1.0,
                                a: 0.85 * *opacity,
                            });
                            self.d2d_ctx.DrawRoundedRectangle(&rr, &self.brush, 2.0, None);
                        }
                    }
                    DrawCommand::DrawImageFile {
                        rect,
                        path,
                        opacity,
                    } => {
                        if let Some(bmp) = self.get_or_load_file_bitmap(path) {
                            self.d2d_ctx.DrawBitmap(
                                &bmp,
                                Some(&to_d2d_rect(*rect)),
                                *opacity,
                                D2D1_INTERPOLATION_MODE_LINEAR,
                                None,
                                None,
                            );
                        }
                    }
                }
            }
    }

    fn get_or_load_file_bitmap(&mut self, path: &str) -> Option<ID2D1Bitmap1> {
        if let Some(cached) = self.file_bitmap_cache.get(path) {
            return cached.clone();
        }
        let loaded = self.load_wic_bitmap(Path::new(path));
        self.file_bitmap_cache
            .insert(path.to_string(), loaded.clone());
        loaded
    }

    fn get_or_create_text_format(
        &self,
        family: &str,
        font_size: f32,
        bold: bool,
    ) -> Option<IDWriteTextFormat> {
        let key = (family.to_string(), (font_size * 10.0) as u32, bold);
        if let Some(existing) = self.text_formats.borrow().get(&key) {
            return Some(existing.clone());
        }
        unsafe {
            let weight = if bold {
                DWRITE_FONT_WEIGHT_SEMI_BOLD
            } else {
                DWRITE_FONT_WEIGHT_REGULAR
            };
            let fam_h = HSTRING::from(family);
            let locale = HSTRING::from("en-us");
            let fmt = self
                .dwrite_factory
                .CreateTextFormat(
                    &fam_h,
                    None,
                    weight,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    font_size,
                    &locale,
                )
                .ok()?;
            let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            self.text_formats.borrow_mut().insert(key, fmt.clone());
            Some(fmt)
        }
    }

    fn get_or_load_sprite(&mut self, skin_id: &str, sprite_key: &str) -> Option<ID2D1Bitmap1> {
        let cache_key = (skin_id.to_string(), sprite_key.to_string());
        if let Some(cached) = self.bitmap_cache.get(&cache_key) {
            return cached.clone();
        }

        let path = self
            .skins
            .get(skin_id)
            .and_then(|s| s.sprite_path(sprite_key));
        let loaded = path.and_then(|p| self.load_wic_bitmap(&p));
        self.bitmap_cache.insert(cache_key, loaded.clone());
        loaded
    }

    fn load_wic_bitmap(&self, path: &Path) -> Option<ID2D1Bitmap1> {
        let wic = self.wic_factory.as_ref()?;
        unsafe {
            let hpath = HSTRING::from(path.as_os_str());
            let decoder = wic
                .CreateDecoderFromFilename(
                    PCWSTR(hpath.as_ptr()),
                    None,
                    GENERIC_READ,
                    WICDecodeMetadataCacheOnLoad,
                )
                .ok()?;
            let frame = decoder.GetFrame(0).ok()?;
            let converter = wic.CreateFormatConverter().ok()?;
            converter
                .Initialize(
                    &frame,
                    &GUID_WICPixelFormat32bppPBGRA,
                    WICBitmapDitherTypeNone,
                    None,
                    0.0,
                    WICBitmapPaletteTypeMedianCut,
                )
                .ok()?;
            self.d2d_ctx.CreateBitmapFromWicBitmap(&converter, None).ok()
        }
    }
}

impl TextMeasurer for D2dOverlayRenderer {
    fn measure_text(&self, text: &str, font_family: &str, font_size: f32, bold: bool) -> (f32, f32) {
        let cache_key = (
            text.to_string(),
            font_family.to_string(),
            (font_size * 10.0) as u32,
            bold,
        );
        if let Some(&dims) = self.text_metrics_cache.borrow().get(&cache_key) {
            return dims;
        }
        let dims = unsafe {
            let Some(fmt) = self.get_or_create_text_format(font_family, font_size, bold) else {
                return (text.chars().count() as f32 * font_size * 0.6, font_size * 1.25);
            };
            let wide: Vec<u16> = text.encode_utf16().collect();
            let layout = match self
                .dwrite_factory
                .CreateTextLayout(&wide, &fmt, 2000.0, 200.0)
            {
                Ok(l) => l,
                Err(_) => return (text.chars().count() as f32 * font_size * 0.6, font_size * 1.25),
            };
            let mut metrics = DWRITE_TEXT_METRICS::default();
            if layout.GetMetrics(&mut metrics).is_ok() {
                (metrics.widthIncludingTrailingWhitespace, metrics.height)
            } else {
                (text.chars().count() as f32 * font_size * 0.6, font_size * 1.25)
            }
        };
        let mut cache = self.text_metrics_cache.borrow_mut();
        if cache.len() < 512 {
            cache.insert(cache_key, dims);
        }
        dims
    }
}

fn to_d2d_rect(r: Rect) -> D2D_RECT_F {
    D2D_RECT_F {
        left: r.x,
        top: r.y,
        right: r.x + r.w,
        bottom: r.y + r.h,
    }
}

fn to_d2d_color(c: Rgba) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: c.r,
        g: c.g,
        b: c.b,
        a: c.a,
    }
}
