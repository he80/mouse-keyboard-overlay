use overlay_core::config::Rgba;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone)]
pub enum DrawCommand {
    PushRoundedClip {
        rect: Rect,
        radius: f32,
    },
    PopClip,
    FillRect {
        rect: Rect,
        color: Rgba,
    },
    FillRoundedRect {
        rect: Rect,
        radius: f32,
        color: Rgba,
    },
    StrokeRoundedRect {
        rect: Rect,
        radius: f32,
        color: Rgba,
        stroke_width: f32,
    },
    FillCircle {
        cx: f32,
        cy: f32,
        radius: f32,
        color: Rgba,
    },
    StrokeCircle {
        cx: f32,
        cy: f32,
        radius: f32,
        color: Rgba,
        stroke_width: f32,
    },
    /// Fills `bounds` with `dim_color`, cutting out a crisp circular hole at `(cx, cy, hole_radius)`.
    FillSpotlightMask {
        bounds: Rect,
        cx: f32,
        cy: f32,
        hole_radius: f32,
        dim_color: Rgba,
    },
    DrawLine {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        color: Rgba,
        stroke_width: f32,
    },
    DrawChevron {
        cx: f32,
        cy: f32,
        width: f32,
        height: f32,
        up: bool,
        color: Rgba,
        stroke_width: f32,
    },
    DrawText {
        rect: Rect,
        text: String,
        font_family: String,
        font_size: f32,
        bold: bool,
        color: Rgba,
        align: TextAlign,
    },
    DrawSprite {
        rect: Rect,
        skin_id: String,
        sprite_key: String,
        opacity: f32,
    },
    DrawImageFile {
        rect: Rect,
        path: String,
        opacity: f32,
    },
}

#[derive(Debug, Default, Clone)]
pub struct DrawList {
    pub commands: Vec<DrawCommand>,
}

impl DrawList {
    pub fn push(&mut self, cmd: DrawCommand) {
        self.commands.push(cmd);
    }
}

pub trait TextMeasurer {
    fn measure_text(&self, text: &str, font_family: &str, font_size: f32, bold: bool) -> (f32, f32);
}

pub struct ApproxTextMeasurer;

impl TextMeasurer for ApproxTextMeasurer {
    fn measure_text(&self, text: &str, _font_family: &str, font_size: f32, bold: bool) -> (f32, f32) {
        let factor = if bold { 0.62 } else { 0.56 };
        let w = (text.chars().count() as f32 * font_size * factor).max(font_size * 0.65);
        (w, font_size * 1.25)
    }
}
