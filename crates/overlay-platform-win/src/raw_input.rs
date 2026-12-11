use overlay_core::input::{InputEvent, KeyEventInfo, ModifierKey, MouseButton, ScrollDirection};
use std::mem::size_of;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::thread;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE,
    RAWINPUTHEADER, RIDEV_INPUTSINK, RID_INPUT, RIM_TYPEKEYBOARD, RIM_TYPEMOUSE,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyNameTextW, GetKeyboardLayout, MapVirtualKeyW, ToUnicodeEx, MAPVK_VK_TO_VSC, VIRTUAL_KEY,
    VK_BACK, VK_CAPITAL, VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_F1, VK_F24,
    VK_HOME, VK_INSERT, VK_LCONTROL, VK_LEFT, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU, VK_NEXT,
    VK_NUMLOCK, VK_NUMPAD0, VK_NUMPAD9, VK_PAUSE, VK_PRIOR, VK_RCONTROL, VK_RETURN, VK_RIGHT,
    VK_RMENU, VK_RSHIFT, VK_RWIN, VK_SCROLL, VK_SHIFT, VK_SNAPSHOT, VK_SPACE, VK_TAB, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetForegroundWindow, GetMessageW,
    GetWindowLongPtrW, GetWindowThreadProcessId, PostMessageW, RegisterClassW, SetWindowLongPtrW,
    TranslateMessage, GWLP_USERDATA, HWND_MESSAGE, MSG, RI_KEY_BREAK, RI_KEY_E0,
    RI_MOUSE_BUTTON_4_DOWN, RI_MOUSE_BUTTON_4_UP, RI_MOUSE_BUTTON_5_DOWN, RI_MOUSE_BUTTON_5_UP,
    RI_MOUSE_HWHEEL, RI_MOUSE_LEFT_BUTTON_DOWN, RI_MOUSE_LEFT_BUTTON_UP,
    RI_MOUSE_MIDDLE_BUTTON_DOWN, RI_MOUSE_MIDDLE_BUTTON_UP, RI_MOUSE_RIGHT_BUTTON_DOWN,
    RI_MOUSE_RIGHT_BUTTON_UP, RI_MOUSE_WHEEL, WINDOW_EX_STYLE, WINDOW_STYLE, WM_INPUT, WNDCLASSW,
};

pub const WM_APP_INPUT_WAKE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 1;

struct RawInputCtx {
    tx: Sender<InputEvent>,
    target_hwnd: isize,
    wake_pending: Arc<AtomicBool>,
}

pub fn spawn_raw_input_thread(
    tx: Sender<InputEvent>,
    target_hwnd: HWND,
    wake_pending: Arc<AtomicBool>,
) {
    let target_raw = target_hwnd.0 as isize;
    thread::Builder::new()
        .name("raw-input-listener".to_string())
        .spawn(move || unsafe {
            run_raw_input_loop(tx, target_raw, wake_pending);
        })
        .expect("Failed to spawn raw input thread");
}

unsafe fn run_raw_input_loop(
    tx: Sender<InputEvent>,
    target_hwnd: isize,
    wake_pending: Arc<AtomicBool>,
) {
    let hinstance = GetModuleHandleW(PCWSTR::null()).unwrap_or_default();
    let class_name = w!("KeyPulseRawInputSink");

    let wc = WNDCLASSW {
        lpfnWndProc: Some(raw_wnd_proc),
        hInstance: hinstance.into(),
        lpszClassName: class_name,
        ..Default::default()
    };
    let _ = RegisterClassW(&wc);

    let hwnd = match CreateWindowExW(
        WINDOW_EX_STYLE(0),
        class_name,
        w!("KeyPulseRawInput"),
        WINDOW_STYLE(0),
        0,
        0,
        0,
        0,
        HWND_MESSAGE,
        None,
        hinstance,
        None,
    ) {
        Ok(h) => h,
        Err(_) => return,
    };

    let ctx = Box::new(RawInputCtx {
        tx,
        target_hwnd,
        wake_pending,
    });
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(ctx) as isize);

    let devices = [
        // Mouse
        RAWINPUTDEVICE {
            usUsagePage: 0x01,
            usUsage: 0x02,
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        },
        // Keyboard
        RAWINPUTDEVICE {
            usUsagePage: 0x01,
            usUsage: 0x06,
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        },
    ];

    let _ = RegisterRawInputDevices(&devices, size_of::<RAWINPUTDEVICE>() as u32);

    let mut msg = MSG::default();
    while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
        let _ = TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
}

unsafe extern "system" fn raw_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_INPUT {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const RawInputCtx;
        if !ptr.is_null() {
            let ctx = &*ptr;
            handle_wm_input(HRAWINPUT(lparam.0 as *mut _), ctx);
        }
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe fn handle_wm_input(hraw: HRAWINPUT, ctx: &RawInputCtx) {
    // Zero-allocation stack fast-path (RAWINPUT is 48 bytes on x64; handles 1000Hz mice with 0 heap allocs)
    let header_size = size_of::<RAWINPUTHEADER>() as u32;
    let mut stack_buf = [0u64; 16]; // 128 bytes aligned to 8 bytes
    let mut size: u32 = (stack_buf.len() * size_of::<u64>()) as u32;
    let res = GetRawInputData(
        hraw,
        RID_INPUT,
        Some(stack_buf.as_mut_ptr() as *mut _),
        &mut size,
        header_size,
    );
    if res == u32::MAX || size < header_size {
        return;
    }

    let raw = &*(stack_buf.as_ptr() as *const RAWINPUT);
    let mut sent = false;

    if raw.header.dwType == RIM_TYPEMOUSE.0 {
        let mouse = &raw.data.mouse;
        let flags = mouse.Anonymous.Anonymous.usButtonFlags as u32;
        if flags == 0 {
            // Pure mouse motion with no button/scroll change — skip immediately at 0 cost!
            return;
        }

        if flags & RI_MOUSE_LEFT_BUTTON_DOWN != 0 {
            let _ = ctx.tx.send(InputEvent::MouseDown(MouseButton::Left));
            sent = true;
        }
        if flags & RI_MOUSE_LEFT_BUTTON_UP != 0 {
            let _ = ctx.tx.send(InputEvent::MouseUp(MouseButton::Left));
            sent = true;
        }
        if flags & RI_MOUSE_RIGHT_BUTTON_DOWN != 0 {
            let _ = ctx.tx.send(InputEvent::MouseDown(MouseButton::Right));
            sent = true;
        }
        if flags & RI_MOUSE_RIGHT_BUTTON_UP != 0 {
            let _ = ctx.tx.send(InputEvent::MouseUp(MouseButton::Right));
            sent = true;
        }
        if flags & RI_MOUSE_MIDDLE_BUTTON_DOWN != 0 {
            let _ = ctx.tx.send(InputEvent::MouseDown(MouseButton::Middle));
            sent = true;
        }
        if flags & RI_MOUSE_MIDDLE_BUTTON_UP != 0 {
            let _ = ctx.tx.send(InputEvent::MouseUp(MouseButton::Middle));
            sent = true;
        }
        if flags & RI_MOUSE_BUTTON_4_DOWN != 0 {
            let _ = ctx.tx.send(InputEvent::MouseDown(MouseButton::Side1));
            sent = true;
        }
        if flags & RI_MOUSE_BUTTON_4_UP != 0 {
            let _ = ctx.tx.send(InputEvent::MouseUp(MouseButton::Side1));
            sent = true;
        }
        if flags & RI_MOUSE_BUTTON_5_DOWN != 0 {
            let _ = ctx.tx.send(InputEvent::MouseDown(MouseButton::Side2));
            sent = true;
        }
        if flags & RI_MOUSE_BUTTON_5_UP != 0 {
            let _ = ctx.tx.send(InputEvent::MouseUp(MouseButton::Side2));
            sent = true;
        }
        if flags & RI_MOUSE_WHEEL != 0 {
            let delta = mouse.Anonymous.Anonymous.usButtonData as i16;
            let dir = if delta >= 0 {
                ScrollDirection::Up
            } else {
                ScrollDirection::Down
            };
            let _ = ctx.tx.send(InputEvent::MouseScroll(dir));
            sent = true;
        }
        if flags & RI_MOUSE_HWHEEL != 0 {
            let delta = mouse.Anonymous.Anonymous.usButtonData as i16;
            let dir = if delta >= 0 {
                ScrollDirection::Right
            } else {
                ScrollDirection::Left
            };
            let _ = ctx.tx.send(InputEvent::MouseScroll(dir));
            sent = true;
        }
    } else if raw.header.dwType == RIM_TYPEKEYBOARD.0 {
        let kb = &raw.data.keyboard;
        let vk = kb.VKey;
        if vk == 0 || vk == 0xFF {
            return;
        }

        let is_up = (kb.Flags as u32 & RI_KEY_BREAK) != 0;
        let is_e0 = (kb.Flags as u32 & RI_KEY_E0) != 0;
        let info = translate_vk(vk, kb.MakeCode as u32, is_e0);

        if is_up {
            let _ = ctx.tx.send(InputEvent::KeyUp(info));
        } else {
            let _ = ctx.tx.send(InputEvent::KeyDown(info));
        }
        sent = true;
    }

    if sent && !ctx.wake_pending.swap(true, Ordering::AcqRel) {
        let target = HWND(ctx.target_hwnd as *mut _);
        let _ = PostMessageW(target, WM_APP_INPUT_WAKE, WPARAM(0), LPARAM(0));
    }
}

unsafe fn translate_vk(vk: u16, make_code: u32, is_e0: bool) -> KeyEventInfo {
    let vkey = VIRTUAL_KEY(vk);
    let modifier = match vkey {
        VK_CONTROL | VK_LCONTROL | VK_RCONTROL => Some(ModifierKey::Ctrl),
        VK_SHIFT | VK_LSHIFT | VK_RSHIFT => Some(ModifierKey::Shift),
        VK_MENU | VK_LMENU | VK_RMENU => Some(ModifierKey::Alt),
        VK_LWIN | VK_RWIN => Some(ModifierKey::Win),
        _ => None,
    };

    let label = match vkey {
        VK_CONTROL | VK_LCONTROL | VK_RCONTROL => "Ctrl".to_string(),
        VK_SHIFT | VK_LSHIFT | VK_RSHIFT => "Shift".to_string(),
        VK_MENU | VK_LMENU | VK_RMENU => "Alt".to_string(),
        VK_LWIN | VK_RWIN => "Win".to_string(),
        VK_RETURN => "Enter".to_string(),
        VK_SPACE => "Space".to_string(),
        VK_TAB => "Tab".to_string(),
        VK_ESCAPE => "Esc".to_string(),
        VK_BACK => "Backspace".to_string(),
        VK_DELETE => "Del".to_string(),
        VK_INSERT => "Ins".to_string(),
        VK_HOME => "Home".to_string(),
        VK_END => "End".to_string(),
        VK_PRIOR => "PgUp".to_string(),
        VK_NEXT => "PgDn".to_string(),
        VK_UP => "↑".to_string(),
        VK_DOWN => "↓".to_string(),
        VK_LEFT => "←".to_string(),
        VK_RIGHT => "→".to_string(),
        VK_CAPITAL => "Caps".to_string(),
        VK_NUMLOCK => "NumLock".to_string(),
        VK_SCROLL => "ScrLk".to_string(),
        VK_SNAPSHOT => "PrtSc".to_string(),
        VK_PAUSE => "Pause".to_string(),
        _ if vk >= VK_F1.0 && vk <= VK_F24.0 => format!("F{}", vk - VK_F1.0 + 1),
        _ if vk >= VK_NUMPAD0.0 && vk <= VK_NUMPAD9.0 => {
            format!("Num {}", vk - VK_NUMPAD0.0)
        }
        _ if (b'A' as u16..=b'Z' as u16).contains(&vk) => char::from(vk as u8).to_string(),
        _ if (b'0' as u16..=b'9' as u16).contains(&vk) => char::from(vk as u8).to_string(),
        _ => {
            // Query active foreground window keyboard layout for international glyphs & punctuation
            // (flag 0x4 = do not disturb dead-key state of the active app!).
            let sc = if make_code != 0 {
                make_code
            } else {
                MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC)
            };
            let fg = GetForegroundWindow();
            let tid = GetWindowThreadProcessId(fg, None);
            let hkl = GetKeyboardLayout(tid);
            let key_state = [0u8; 256];
            let mut uni_buf = [0u16; 8];
            let count = ToUnicodeEx(vk as u32, sc, &key_state, &mut uni_buf, 0x04, hkl);
            if count > 0 {
                let s = String::from_utf16_lossy(&uni_buf[..count as usize])
                    .trim()
                    .to_uppercase();
                if !s.is_empty() && !s.chars().any(|c| c.is_control()) {
                    return KeyEventInfo {
                        vk,
                        label: s,
                        modifier,
                    };
                }
            }

            let mut lparam = (sc & 0xFF) << 16;
            if is_e0 {
                lparam |= 1 << 24;
            }
            let mut buf = [0u16; 32];
            let len = GetKeyNameTextW(lparam as i32, &mut buf);
            if len > 0 {
                String::from_utf16_lossy(&buf[..len as usize])
                    .trim()
                    .to_string()
            } else {
                format!("Key {:#X}", vk)
            }
        }
    };

    KeyEventInfo {
        vk,
        label,
        modifier,
    }
}
