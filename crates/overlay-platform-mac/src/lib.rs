//! macOS Platform Adapter (`overlay-platform-mac`)
//!
//! - Global Passive Input Capture: Native CoreGraphics `CGEventTapCreate`
//!   (`kCGSessionEventTap`, `kCGEventTapOptionListenOnly`) via direct
//!   `ApplicationServices.framework` FFI — zero third-party native crates required.
//! - Transparent Always-on-Top Overlay: Shared `overlay-egui-overlay` renderer
//!   drawing all 6 mouse templates, keystroke pills, NohBoard keyboards, and CPS/KPM.
//! - Per-App Auto-Profile Detection: Queries the frontmost macOS app name when
//!   auto-profile rules are enabled.

use overlay_core::input::{KeyEventInfo, ModifierKey};
use std::path::PathBuf;

/// Maps macOS virtual keycodes (`CGKeyCode` / Carbon `kVK_*`) to `KeyEventInfo`.
/// Tested cross-platform so regressions are caught even when building on Windows/Linux.
pub fn map_macos_keycode(keycode: u16) -> Option<KeyEventInfo> {
    let (label, modifier): (&str, Option<ModifierKey>) = match keycode {
        // Letters (ANSI US layout physical keycodes)
        0x00 => ("A", None),
        0x0B => ("B", None),
        0x08 => ("C", None),
        0x02 => ("D", None),
        0x0E => ("E", None),
        0x03 => ("F", None),
        0x05 => ("G", None),
        0x04 => ("H", None),
        0x22 => ("I", None),
        0x26 => ("J", None),
        0x28 => ("K", None),
        0x25 => ("L", None),
        0x2E => ("M", None),
        0x2D => ("N", None),
        0x1F => ("O", None),
        0x23 => ("P", None),
        0x0C => ("Q", None),
        0x0F => ("R", None),
        0x01 => ("S", None),
        0x11 => ("T", None),
        0x20 => ("U", None),
        0x09 => ("V", None),
        0x0D => ("W", None),
        0x07 => ("X", None),
        0x10 => ("Y", None),
        0x06 => ("Z", None),

        // Digits
        0x1D => ("0", None),
        0x12 => ("1", None),
        0x13 => ("2", None),
        0x14 => ("3", None),
        0x15 => ("4", None),
        0x17 => ("5", None),
        0x16 => ("6", None),
        0x1A => ("7", None),
        0x1C => ("8", None),
        0x19 => ("9", None),

        // Punctuation & symbols
        0x32 => ("`", None),
        0x1B => ("-", None),
        0x18 => ("=", None),
        0x21 => ("[", None),
        0x1E => ("]", None),
        0x2A => ("\\", None),
        0x29 => (";", None),
        0x27 => ("'", None),
        0x2B => (",", None),
        0x2F => (".", None),
        0x2C => ("/", None),

        // Navigation & editing
        0x24 | 0x4C => ("Enter", None),
        0x30 => ("Tab", None),
        0x31 => ("Space", None),
        0x33 => ("Backspace", None),
        0x35 => ("Esc", None),
        0x75 => ("Del", None),
        0x73 => ("Home", None),
        0x77 => ("End", None),
        0x74 => ("PgUp", None),
        0x79 => ("PgDn", None),
        0x7B => ("Left", None),
        0x7C => ("Right", None),
        0x7D => ("Down", None),
        0x7E => ("Up", None),
        0x39 => ("Caps", None),

        // Function keys
        0x7A => ("F1", None),
        0x78 => ("F2", None),
        0x63 => ("F3", None),
        0x76 => ("F4", None),
        0x60 => ("F5", None),
        0x61 => ("F6", None),
        0x62 => ("F7", None),
        0x64 => ("F8", None),
        0x65 => ("F9", None),
        0x6D => ("F10", None),
        0x67 => ("F11", None),
        0x6F => ("F12", None),

        // Modifiers
        0x3B | 0x3E => ("Ctrl", Some(ModifierKey::Ctrl)),
        0x38 | 0x3C => ("Shift", Some(ModifierKey::Shift)),
        0x3A | 0x3D => ("Alt", Some(ModifierKey::Alt)),
        0x37 | 0x36 => ("Cmd", Some(ModifierKey::Win)),

        _ => return None,
    };

    Some(KeyEventInfo {
        vk: keycode,
        label: label.to_string(),
        modifier,
    })
}

#[cfg(target_os = "macos")]
mod macos_tap {
    use super::map_macos_keycode;
    use overlay_core::input::{InputEvent, KeyEventInfo, ModifierKey, MouseButton, ScrollDirection};
    use std::ffi::c_void;
    use std::sync::mpsc::Sender;

    type CGEventTapProxy = *mut c_void;
    type CGEventRef = *mut c_void;
    type CFMachPortRef = *mut c_void;
    type CFRunLoopSourceRef = *mut c_void;
    type CFRunLoopRef = *mut c_void;
    type CFStringRef = *const c_void;

    type CGEventTapCallBack = extern "C" fn(
        proxy: CGEventTapProxy,
        event_type: u32,
        event: CGEventRef,
        user_info: *mut c_void,
    ) -> CGEventRef;

    const K_CG_SESSION_EVENT_TAP: u32 = 1;
    const K_CG_HEAD_INSERT_EVENT_TAP: u32 = 0;
    const K_CG_EVENT_TAP_OPTION_LISTEN_ONLY: u32 = 1;

    const K_CG_EVENT_LEFT_MOUSE_DOWN: u32 = 1;
    const K_CG_EVENT_LEFT_MOUSE_UP: u32 = 2;
    const K_CG_EVENT_RIGHT_MOUSE_DOWN: u32 = 3;
    const K_CG_EVENT_RIGHT_MOUSE_UP: u32 = 4;
    const K_CG_EVENT_KEY_DOWN: u32 = 10;
    const K_CG_EVENT_KEY_UP: u32 = 11;
    const K_CG_EVENT_FLAGS_CHANGED: u32 = 12;
    const K_CG_EVENT_SCROLL_WHEEL: u32 = 22;
    const K_CG_EVENT_OTHER_MOUSE_DOWN: u32 = 25;
    const K_CG_EVENT_OTHER_MOUSE_UP: u32 = 26;
    const K_CG_EVENT_TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFFFFFE;

    const K_CG_MOUSE_EVENT_BUTTON_NUMBER: u32 = 3;
    const K_CG_KEYBOARD_EVENT_KEYCODE: u32 = 9;
    const K_CG_SCROLL_WHEEL_EVENT_DELTA_AXIS_1: u32 = 11;
    const K_CG_SCROLL_WHEEL_EVENT_DELTA_AXIS_2: u32 = 12;

    const K_CG_EVENT_FLAG_MASK_SHIFT: u64 = 1 << 17;
    const K_CG_EVENT_FLAG_MASK_CONTROL: u64 = 1 << 18;
    const K_CG_EVENT_FLAG_MASK_ALTERNATE: u64 = 1 << 19;
    const K_CG_EVENT_FLAG_MASK_COMMAND: u64 = 1 << 20;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn CGEventTapCreate(
            tap: u32,
            place: u32,
            options: u32,
            events_of_interest: u64,
            callback: CGEventTapCallBack,
            user_info: *mut c_void,
        ) -> CFMachPortRef;
        fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
        fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
        fn CGEventGetFlags(event: CGEventRef) -> u64;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        static kCFRunLoopCommonModes: CFStringRef;
        fn CFMachPortCreateRunLoopSource(
            allocator: *const c_void,
            port: CFMachPortRef,
            order: isize,
        ) -> CFRunLoopSourceRef;
        fn CFRunLoopGetCurrent() -> CFRunLoopRef;
        fn CFRunLoopAddSource(rl: CFRunLoopRef, source: CFRunLoopSourceRef, mode: CFStringRef);
        fn CFRunLoopRun();
    }

    struct TapContext {
        tx: Sender<InputEvent>,
        tap_port: CFMachPortRef,
        last_flags: u64,
    }

    extern "C" fn tap_callback(
        _proxy: CGEventTapProxy,
        event_type: u32,
        event: CGEventRef,
        user_info: *mut c_void,
    ) -> CGEventRef {
        if user_info.is_null() {
            return event;
        }
        unsafe {
            let ctx = &mut *(user_info as *mut TapContext);

            if event_type == K_CG_EVENT_TAP_DISABLED_BY_TIMEOUT {
                if !ctx.tap_port.is_null() {
                    CGEventTapEnable(ctx.tap_port, true);
                }
                return event;
            }

            match event_type {
                K_CG_EVENT_LEFT_MOUSE_DOWN => {
                    let _ = ctx.tx.send(InputEvent::MouseDown(MouseButton::Left));
                }
                K_CG_EVENT_LEFT_MOUSE_UP => {
                    let _ = ctx.tx.send(InputEvent::MouseUp(MouseButton::Left));
                }
                K_CG_EVENT_RIGHT_MOUSE_DOWN => {
                    let _ = ctx.tx.send(InputEvent::MouseDown(MouseButton::Right));
                }
                K_CG_EVENT_RIGHT_MOUSE_UP => {
                    let _ = ctx.tx.send(InputEvent::MouseUp(MouseButton::Right));
                }
                K_CG_EVENT_OTHER_MOUSE_DOWN | K_CG_EVENT_OTHER_MOUSE_UP => {
                    let btn_num = CGEventGetIntegerValueField(event, K_CG_MOUSE_EVENT_BUTTON_NUMBER);
                    let btn = match btn_num {
                        2 => Some(MouseButton::Middle),
                        3 => Some(MouseButton::Side1),
                        4 => Some(MouseButton::Side2),
                        _ => None,
                    };
                    if let Some(b) = btn {
                        let ev = if event_type == K_CG_EVENT_OTHER_MOUSE_DOWN {
                            InputEvent::MouseDown(b)
                        } else {
                            InputEvent::MouseUp(b)
                        };
                        let _ = ctx.tx.send(ev);
                    }
                }
                K_CG_EVENT_SCROLL_WHEEL => {
                    let dy = CGEventGetIntegerValueField(event, K_CG_SCROLL_WHEEL_EVENT_DELTA_AXIS_1);
                    let dx = CGEventGetIntegerValueField(event, K_CG_SCROLL_WHEEL_EVENT_DELTA_AXIS_2);
                    if dy > 0 {
                        let _ = ctx.tx.send(InputEvent::MouseScroll(ScrollDirection::Up));
                    } else if dy < 0 {
                        let _ = ctx.tx.send(InputEvent::MouseScroll(ScrollDirection::Down));
                    } else if dx > 0 {
                        let _ = ctx.tx.send(InputEvent::MouseScroll(ScrollDirection::Left));
                    } else if dx < 0 {
                        let _ = ctx.tx.send(InputEvent::MouseScroll(ScrollDirection::Right));
                    }
                }
                K_CG_EVENT_KEY_DOWN => {
                    let code = CGEventGetIntegerValueField(event, K_CG_KEYBOARD_EVENT_KEYCODE) as u16;
                    if let Some(info) = map_macos_keycode(code) {
                        let _ = ctx.tx.send(InputEvent::KeyDown(info));
                    }
                }
                K_CG_EVENT_KEY_UP => {
                    let code = CGEventGetIntegerValueField(event, K_CG_KEYBOARD_EVENT_KEYCODE) as u16;
                    if let Some(info) = map_macos_keycode(code) {
                        let _ = ctx.tx.send(InputEvent::KeyUp(info));
                    }
                }
                K_CG_EVENT_FLAGS_CHANGED => {
                    let flags = CGEventGetFlags(event);
                    let diff = flags ^ ctx.last_flags;
                    ctx.last_flags = flags;
                    let checks = [
                        (K_CG_EVENT_FLAG_MASK_CONTROL, "Ctrl", ModifierKey::Ctrl, 0x3B),
                        (K_CG_EVENT_FLAG_MASK_SHIFT, "Shift", ModifierKey::Shift, 0x38),
                        (K_CG_EVENT_FLAG_MASK_ALTERNATE, "Alt", ModifierKey::Alt, 0x3A),
                        (K_CG_EVENT_FLAG_MASK_COMMAND, "Cmd", ModifierKey::Win, 0x37),
                    ];
                    for (mask, lbl, mod_key, vk) in checks {
                        if (diff & mask) != 0 {
                            let info = KeyEventInfo {
                                vk,
                                label: lbl.to_string(),
                                modifier: Some(mod_key),
                            };
                            if (flags & mask) != 0 {
                                let _ = ctx.tx.send(InputEvent::KeyDown(info));
                            } else {
                                let _ = ctx.tx.send(InputEvent::KeyUp(info));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        event
    }

    pub fn spawn_event_tap(tx: Sender<InputEvent>) -> Option<String> {
        let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<(), String>>();

        std::thread::spawn(move || unsafe {
            let mask: u64 = (1 << K_CG_EVENT_LEFT_MOUSE_DOWN)
                | (1 << K_CG_EVENT_LEFT_MOUSE_UP)
                | (1 << K_CG_EVENT_RIGHT_MOUSE_DOWN)
                | (1 << K_CG_EVENT_RIGHT_MOUSE_UP)
                | (1 << K_CG_EVENT_KEY_DOWN)
                | (1 << K_CG_EVENT_KEY_UP)
                | (1 << K_CG_EVENT_FLAGS_CHANGED)
                | (1 << K_CG_EVENT_SCROLL_WHEEL)
                | (1 << K_CG_EVENT_OTHER_MOUSE_DOWN)
                | (1 << K_CG_EVENT_OTHER_MOUSE_UP);

            let ctx = Box::into_raw(Box::new(TapContext {
                tx,
                tap_port: std::ptr::null_mut(),
                last_flags: 0,
            }));

            let tap = CGEventTapCreate(
                K_CG_SESSION_EVENT_TAP,
                K_CG_HEAD_INSERT_EVENT_TAP,
                K_CG_EVENT_TAP_OPTION_LISTEN_ONLY,
                mask,
                tap_callback,
                ctx as *mut c_void,
            );

            if tap.is_null() {
                drop(Box::from_raw(ctx));
                let _ = ready_tx.send(Err(
                    "Grant Input Monitoring & Accessibility in System Settings → Privacy & Security"
                        .to_string(),
                ));
                return;
            }

            (*ctx).tap_port = tap;
            let source = CFMachPortCreateRunLoopSource(std::ptr::null(), tap, 0);
            let run_loop = CFRunLoopGetCurrent();
            CFRunLoopAddSource(run_loop, source, kCFRunLoopCommonModes);
            CGEventTapEnable(tap, true);
            let _ = ready_tx.send(Ok(()));
            CFRunLoopRun();
        });

        match ready_rx.recv_timeout(std::time::Duration::from_secs(2)) {
            Ok(Ok(())) => None,
            Ok(Err(msg)) => Some(msg),
            Err(_) => None,
        }
    }

    pub fn probe_frontmost_app() -> Option<String> {
        let out = std::process::Command::new("osascript")
            .args([
                "-e",
                "tell application \"System Events\" to get name of first application process whose frontmost is true",
            ])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if s.is_empty() { None } else { Some(s) }
    }
}

pub fn run_macos_overlay(config_path: PathBuf, assets_dir: PathBuf) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let (tx, rx) = std::sync::mpsc::channel();
        let hint = macos_tap::spawn_event_tap(tx);
        overlay_egui_overlay::run_cross_platform_overlay(
            config_path,
            assets_dir,
            rx,
            hint,
            Some(Box::new(macos_tap::probe_frontmost_app)),
        )
    }

    #[cfg(not(target_os = "macos"))]
    {
        let _ = (config_path, assets_dir);
        Err("macOS native CGEventTap runtime must be compiled and run on macOS.".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_keycode_mapping_covers_core_keys() {
        assert_eq!(map_macos_keycode(0x00).unwrap().label, "A");
        assert_eq!(map_macos_keycode(0x31).unwrap().label, "Space");
        assert_eq!(map_macos_keycode(0x37).unwrap().modifier, Some(ModifierKey::Win));
        assert_eq!(map_macos_keycode(0x3B).unwrap().modifier, Some(ModifierKey::Ctrl));
    }
}
