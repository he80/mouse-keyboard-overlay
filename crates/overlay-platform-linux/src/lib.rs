//! Linux Platform Adapter (`overlay-platform-linux`)
//!
//! - Global Passive Input Capture (X11 & Wayland): Pure-Rust `/dev/input/event*`
//!   (`evdev`) kernel input stream reader — works identically under Wayland and X11
//!   with zero external C libraries or crates!
//! - Transparent Always-on-Top Overlay: Shared `overlay-egui-overlay` renderer
//!   drawing all 6 mouse templates, keystroke pills, NohBoard keyboards, and CPS/KPM.
//! - Per-App Auto-Profile Detection: Queries active window via `xdotool` (X11) or
//!   `hyprctl` (Hyprland) / `swaymsg` (Sway) when auto-profile rules are enabled.

use overlay_core::input::{InputEvent, KeyEventInfo, ModifierKey, MouseButton, ScrollDirection};
use std::path::PathBuf;

// Linux `input-event-codes.h` constants
pub const EV_KEY: u16 = 0x01;
pub const EV_REL: u16 = 0x02;

pub const REL_HWHEEL: u16 = 0x06;
pub const REL_WHEEL: u16 = 0x08;

pub const BTN_LEFT: u16 = 0x110;
pub const BTN_RIGHT: u16 = 0x111;
pub const BTN_MIDDLE: u16 = 0x112;
pub const BTN_SIDE: u16 = 0x113;
pub const BTN_EXTRA: u16 = 0x114;

/// Translates a Linux `evdev` `(type, code, value)` triple into an `InputEvent`.
/// Unit-tested cross-platform!
pub fn translate_linux_evdev(ev_type: u16, code: u16, value: i32) -> Option<InputEvent> {
    match ev_type {
        EV_REL => match code {
            REL_WHEEL if value > 0 => Some(InputEvent::MouseScroll(ScrollDirection::Up)),
            REL_WHEEL if value < 0 => Some(InputEvent::MouseScroll(ScrollDirection::Down)),
            REL_HWHEEL if value > 0 => Some(InputEvent::MouseScroll(ScrollDirection::Right)),
            REL_HWHEEL if value < 0 => Some(InputEvent::MouseScroll(ScrollDirection::Left)),
            _ => None,
        },
        EV_KEY => {
            // value: 0 = release, 1 = press, 2 = repeat
            if value == 2 {
                return None;
            }
            let pressed = value == 1;

            // Mouse buttons
            let mouse_btn = match code {
                BTN_LEFT => Some(MouseButton::Left),
                BTN_RIGHT => Some(MouseButton::Right),
                BTN_MIDDLE => Some(MouseButton::Middle),
                BTN_SIDE => Some(MouseButton::Side1),
                BTN_EXTRA => Some(MouseButton::Side2),
                _ => None,
            };
            if let Some(b) = mouse_btn {
                return Some(if pressed {
                    InputEvent::MouseDown(b)
                } else {
                    InputEvent::MouseUp(b)
                });
            }

            // Keyboard keys
            let info = map_linux_keycode(code)?;
            Some(if pressed {
                InputEvent::KeyDown(info)
            } else {
                InputEvent::KeyUp(info)
            })
        }
        _ => None,
    }
}

/// Maps Linux `KEY_*` codes from `<linux/input-event-codes.h>` to `KeyEventInfo`.
pub fn map_linux_keycode(code: u16) -> Option<KeyEventInfo> {
    let (label, modifier): (&str, Option<ModifierKey>) = match code {
        1 => ("Esc", None),
        2 => ("1", None),
        3 => ("2", None),
        4 => ("3", None),
        5 => ("4", None),
        6 => ("5", None),
        7 => ("6", None),
        8 => ("7", None),
        9 => ("8", None),
        10 => ("9", None),
        11 => ("0", None),
        12 => ("-", None),
        13 => ("=", None),
        14 => ("Backspace", None),
        15 => ("Tab", None),
        16 => ("Q", None),
        17 => ("W", None),
        18 => ("E", None),
        19 => ("R", None),
        20 => ("T", None),
        21 => ("Y", None),
        22 => ("U", None),
        23 => ("I", None),
        24 => ("O", None),
        25 => ("P", None),
        26 => ("[", None),
        27 => ("]", None),
        28 | 96 => ("Enter", None),
        29 | 97 => ("Ctrl", Some(ModifierKey::Ctrl)),
        30 => ("A", None),
        31 => ("S", None),
        32 => ("D", None),
        33 => ("F", None),
        34 => ("G", None),
        35 => ("H", None),
        36 => ("J", None),
        37 => ("K", None),
        38 => ("L", None),
        39 => (";", None),
        40 => ("'", None),
        41 => ("`", None),
        42 | 54 => ("Shift", Some(ModifierKey::Shift)),
        43 => ("\\", None),
        44 => ("Z", None),
        45 => ("X", None),
        46 => ("C", None),
        47 => ("V", None),
        48 => ("B", None),
        49 => ("N", None),
        50 => ("M", None),
        51 => (",", None),
        52 => (".", None),
        53 => ("/", None),
        56 | 100 => ("Alt", Some(ModifierKey::Alt)),
        57 => ("Space", None),
        58 => ("Caps", None),
        59 => ("F1", None),
        60 => ("F2", None),
        61 => ("F3", None),
        62 => ("F4", None),
        63 => ("F5", None),
        64 => ("F6", None),
        65 => ("F7", None),
        66 => ("F8", None),
        67 => ("F9", None),
        68 => ("F10", None),
        87 => ("F11", None),
        88 => ("F12", None),
        102 => ("Home", None),
        103 => ("Up", None),
        104 => ("PgUp", None),
        105 => ("Left", None),
        106 => ("Right", None),
        107 => ("End", None),
        108 => ("Down", None),
        109 => ("PgDn", None),
        110 => ("Ins", None),
        111 => ("Del", None),
        125 | 126 => ("Super", Some(ModifierKey::Win)),
        _ => return None,
    };

    Some(KeyEventInfo {
        vk: code,
        label: label.to_string(),
        modifier,
    })
}

#[cfg(target_os = "linux")]
mod linux_evdev {
    use super::translate_linux_evdev;
    use overlay_core::input::InputEvent;
    use std::fs::{File, OpenOptions};
    use std::io::Read;
    use std::sync::mpsc::Sender;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct RawInputEvent {
        tv_sec: isize,
        tv_usec: isize,
        ev_type: u16,
        code: u16,
        value: i32,
    }

    /// Opens readable `/dev/input/event*` devices and spawns blocking kernel-driven
    /// reader threads (0% CPU when idle!). Returns a setup hint if none could be opened.
    pub fn spawn_evdev_readers(tx: Sender<InputEvent>) -> Option<String> {
        let mut opened = 0usize;
        let Ok(entries) = std::fs::read_dir("/dev/input") else {
            return Some("No /dev/input found — run: sudo usermod -aG input $USER && reboot".to_string());
        };

        for entry in entries.flatten() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if !name_str.starts_with("event") {
                continue;
            }
            let path = entry.path();
            if let Ok(file) = OpenOptions::new().read(true).open(&path) {
                opened += 1;
                let tx_clone = tx.clone();
                std::thread::spawn(move || read_device_loop(file, tx_clone));
            }
        }

        if opened == 0 {
            Some("Permission needed for global keys: sudo usermod -aG input $USER (then re-login)".to_string())
        } else {
            None
        }
    }

    fn read_device_loop(mut file: File, tx: Sender<InputEvent>) {
        let struct_size = std::mem::size_of::<RawInputEvent>();
        let mut buf = vec![0u8; struct_size * 16];
        loop {
            match file.read(&mut buf) {
                Ok(n) if n >= struct_size => {
                    let count = n / struct_size;
                    for i in 0..count {
                        let offset = i * struct_size;
                        let ev: RawInputEvent = unsafe {
                            std::ptr::read_unaligned(buf.as_ptr().add(offset) as *const RawInputEvent)
                        };
                        if let Some(input_ev) =
                            translate_linux_evdev(ev.ev_type, ev.code, ev.value)
                        {
                            if tx.send(input_ev).is_err() {
                                return;
                            }
                        }
                    }
                }
                Ok(0) | Err(_) => return,
                _ => {}
            }
        }
    }

    pub fn probe_active_window() -> Option<String> {
        // 1. X11 via xdotool
        if let Ok(out) = std::process::Command::new("xdotool")
            .args(["getactivewindow", "getwindowname"])
            .output()
        {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    return Some(s);
                }
            }
        }
        // 2. Wayland Hyprland via hyprctl
        if let Ok(out) = std::process::Command::new("hyprctl")
            .args(["activewindow"])
            .output()
        {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    return Some(s);
                }
            }
        }
        None
    }
}

pub fn run_linux_overlay(config_path: PathBuf, assets_dir: PathBuf) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        let (tx, rx) = std::sync::mpsc::channel();
        let hint = linux_evdev::spawn_evdev_readers(tx);
        overlay_egui_overlay::run_cross_platform_overlay(
            config_path,
            assets_dir,
            rx,
            hint,
            Some(Box::new(linux_evdev::probe_active_window)),
        )
    }

    #[cfg(not(target_os = "linux"))]
    {
        let _ = (config_path, assets_dir);
        Err("Linux native evdev runtime must be compiled and run on Linux.".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_evdev_translates_mouse_scroll_and_keys() {
        assert_eq!(
            translate_linux_evdev(EV_KEY, BTN_LEFT, 1),
            Some(InputEvent::MouseDown(MouseButton::Left))
        );
        assert_eq!(
            translate_linux_evdev(EV_KEY, BTN_MIDDLE, 0),
            Some(InputEvent::MouseUp(MouseButton::Middle))
        );
        assert_eq!(
            translate_linux_evdev(EV_REL, REL_WHEEL, 1),
            Some(InputEvent::MouseScroll(ScrollDirection::Up))
        );
        assert_eq!(
            translate_linux_evdev(EV_KEY, 29, 1).and_then(|e| match e {
                InputEvent::KeyDown(k) => k.modifier,
                _ => None,
            }),
            Some(ModifierKey::Ctrl)
        );
        assert_eq!(map_linux_keycode(30).unwrap().label, "A");
    }
}
