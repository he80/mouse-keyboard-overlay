use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Side1,
    Side2,
}

impl MouseButton {
    pub fn short_label(self) -> &'static str {
        match self {
            MouseButton::Left => "LMB",
            MouseButton::Right => "RMB",
            MouseButton::Middle => "MMB",
            MouseButton::Side1 => "X1",
            MouseButton::Side2 => "X2",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ScrollDirection {
    Up,
    Down,
    Left,
    Right,
}

impl ScrollDirection {
    pub fn short_label(self) -> &'static str {
        match self {
            ScrollDirection::Up => "Scroll ↑",
            ScrollDirection::Down => "Scroll ↓",
            ScrollDirection::Left => "Scroll ←",
            ScrollDirection::Right => "Scroll →",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModifierKey {
    Ctrl,
    Shift,
    Alt,
    Win,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub win: bool,
}

impl Modifiers {
    pub fn any(self) -> bool {
        self.ctrl || self.shift || self.alt || self.win
    }

    pub fn set(&mut self, key: ModifierKey, pressed: bool) {
        match key {
            ModifierKey::Ctrl => self.ctrl = pressed,
            ModifierKey::Shift => self.shift = pressed,
            ModifierKey::Alt => self.alt = pressed,
            ModifierKey::Win => self.win = pressed,
        }
    }

    pub fn active_labels(self) -> Vec<String> {
        let mut out = Vec::with_capacity(4);
        if self.ctrl {
            out.push("Ctrl".to_string());
        }
        if self.shift {
            out.push("Shift".to_string());
        }
        if self.alt {
            out.push("Alt".to_string());
        }
        if self.win {
            out.push("Win".to_string());
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyEventInfo {
    pub vk: u16,
    pub label: String,
    pub modifier: Option<ModifierKey>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum InputEvent {
    MouseDown(MouseButton),
    MouseUp(MouseButton),
    MouseScroll(ScrollDirection),
    MouseMove { x: i32, y: i32 },
    KeyDown(KeyEventInfo),
    KeyUp(KeyEventInfo),
}
