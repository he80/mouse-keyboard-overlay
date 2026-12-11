use std::path::PathBuf;

#[cfg(windows)]
pub fn pick_open_file(title: &str, filter_pairs: &[(&str, &str)]) -> Option<PathBuf> {
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };

    let mut filter_w: Vec<u16> = Vec::new();
    for (desc, pat) in filter_pairs {
        filter_w.extend(desc.encode_utf16());
        filter_w.push(0);
        filter_w.extend(pat.encode_utf16());
        filter_w.push(0);
    }
    filter_w.push(0);

    let mut title_w: Vec<u16> = title.encode_utf16().collect();
    title_w.push(0);

    let mut file_buf = vec![0u16; 1024];
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: PCWSTR(filter_w.as_ptr()),
        lpstrFile: PWSTR(file_buf.as_mut_ptr()),
        nMaxFile: file_buf.len() as u32,
        lpstrTitle: PCWSTR(title_w.as_ptr()),
        Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };

    unsafe {
        if GetOpenFileNameW(&mut ofn).as_bool() {
            let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
            let path_str = String::from_utf16_lossy(&file_buf[..end]);
            if !path_str.is_empty() {
                return Some(PathBuf::from(path_str));
            }
        }
    }
    None
}

#[cfg(target_os = "macos")]
pub fn pick_open_file(title: &str, _filter_pairs: &[(&str, &str)]) -> Option<PathBuf> {
    let script = format!(
        "POSIX path of (choose file with prompt \"{}\")",
        title.replace('"', "\\\"")
    );
    let out = std::process::Command::new("osascript")
        .args(["-e", &script])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if path.is_empty() {
        None
    } else {
        Some(PathBuf::from(path))
    }
}

#[cfg(target_os = "linux")]
pub fn pick_open_file(title: &str, _filter_pairs: &[(&str, &str)]) -> Option<PathBuf> {
    let out = std::process::Command::new("zenity")
        .args(["--file-selection", "--title", title])
        .output()
        .or_else(|_| {
            std::process::Command::new("kdialog")
                .args(["--getopenfilename", ".", "--title", title])
                .output()
        })
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if path.is_empty() {
        None
    } else {
        Some(PathBuf::from(path))
    }
}

#[cfg(all(not(windows), not(target_os = "macos"), not(target_os = "linux")))]
pub fn pick_open_file(_title: &str, _filter_pairs: &[(&str, &str)]) -> Option<PathBuf> {
    None
}

#[cfg(windows)]
pub fn pick_save_file(
    title: &str,
    default_name: &str,
    filter_pairs: &[(&str, &str)],
) -> Option<PathBuf> {
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::UI::Controls::Dialogs::{
        GetSaveFileNameW, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OPENFILENAMEW,
    };

    let mut filter_w: Vec<u16> = Vec::new();
    for (desc, pat) in filter_pairs {
        filter_w.extend(desc.encode_utf16());
        filter_w.push(0);
        filter_w.extend(pat.encode_utf16());
        filter_w.push(0);
    }
    filter_w.push(0);

    let mut title_w: Vec<u16> = title.encode_utf16().collect();
    title_w.push(0);

    let mut file_buf = vec![0u16; 1024];
    for (i, ch) in default_name.encode_utf16().take(500).enumerate() {
        file_buf[i] = ch;
    }

    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: PCWSTR(filter_w.as_ptr()),
        lpstrFile: PWSTR(file_buf.as_mut_ptr()),
        nMaxFile: file_buf.len() as u32,
        lpstrTitle: PCWSTR(title_w.as_ptr()),
        Flags: OFN_OVERWRITEPROMPT | OFN_NOCHANGEDIR,
        ..Default::default()
    };

    unsafe {
        if GetSaveFileNameW(&mut ofn).as_bool() {
            let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
            let path_str = String::from_utf16_lossy(&file_buf[..end]);
            if !path_str.is_empty() {
                return Some(PathBuf::from(path_str));
            }
        }
    }
    None
}

#[cfg(target_os = "macos")]
pub fn pick_save_file(
    title: &str,
    default_name: &str,
    _filter_pairs: &[(&str, &str)],
) -> Option<PathBuf> {
    let script = format!(
        "POSIX path of (choose file name with prompt \"{}\" default name \"{}\")",
        title.replace('"', "\\\""),
        default_name.replace('"', "\\\"")
    );
    let out = std::process::Command::new("osascript")
        .args(["-e", &script])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if path.is_empty() {
        None
    } else {
        Some(PathBuf::from(path))
    }
}

#[cfg(target_os = "linux")]
pub fn pick_save_file(
    title: &str,
    default_name: &str,
    _filter_pairs: &[(&str, &str)],
) -> Option<PathBuf> {
    let out = std::process::Command::new("zenity")
        .args([
            "--file-selection",
            "--save",
            "--confirm-overwrite",
            "--filename",
            default_name,
            "--title",
            title,
        ])
        .output()
        .or_else(|_| {
            std::process::Command::new("kdialog")
                .args(["--getsavefilename", default_name, "--title", title])
                .output()
        })
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if path.is_empty() {
        None
    } else {
        Some(PathBuf::from(path))
    }
}

#[cfg(all(not(windows), not(target_os = "macos"), not(target_os = "linux")))]
pub fn pick_save_file(
    _title: &str,
    _default_name: &str,
    _filter_pairs: &[(&str, &str)],
) -> Option<PathBuf> {
    None
}

#[cfg(windows)]
pub fn is_start_with_windows() -> bool {
    use windows::core::w;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    };
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Run"),
            0,
            KEY_READ,
            &mut hkey,
        )
        .is_err()
        {
            return false;
        }
        let exists = RegQueryValueExW(hkey, w!("KeyPulseStudio"), None, None, None, None).is_ok();
        let _ = RegCloseKey(hkey);
        exists
    }
}

#[cfg(target_os = "macos")]
fn macos_launch_agent_path() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    Some(
        PathBuf::from(home)
            .join("Library")
            .join("LaunchAgents")
            .join("com.keypulse.studio.plist"),
    )
}

#[cfg(target_os = "linux")]
fn linux_autostart_path() -> Option<PathBuf> {
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .ok()
        .or_else(|| std::env::var("HOME").ok().map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("autostart").join("keypulse-studio.desktop"))
}

#[cfg(target_os = "macos")]
pub fn is_start_with_windows() -> bool {
    macos_launch_agent_path().is_some_and(|p| p.exists())
}

#[cfg(target_os = "linux")]
pub fn is_start_with_windows() -> bool {
    linux_autostart_path().is_some_and(|p| p.exists())
}

#[cfg(all(not(windows), not(target_os = "macos"), not(target_os = "linux")))]
pub fn is_start_with_windows() -> bool {
    false
}

#[cfg(windows)]
pub fn set_start_with_windows(enable: bool) -> Result<(), String> {
    use windows::core::w;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_WRITE, REG_SZ,
    };
    unsafe {
        let mut hkey = HKEY::default();
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Run"),
            0,
            KEY_WRITE,
            &mut hkey,
        )
        .ok()
        .map_err(|e| format!("Registry open failed: {e}"))?;

        let result = if enable {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let val = format!("\"{}\"", exe.display());
            let wide: Vec<u16> = val.encode_utf16().chain(std::iter::once(0)).collect();
            let bytes = std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
            RegSetValueExW(hkey, w!("KeyPulseStudio"), 0, REG_SZ, Some(bytes))
                .ok()
                .map_err(|e| format!("Registry write failed: {e}"))
        } else {
            let _ = RegDeleteValueW(hkey, w!("KeyPulseStudio"));
            Ok(())
        };

        let _ = RegCloseKey(hkey);
        result
    }
}

#[cfg(target_os = "macos")]
pub fn set_start_with_windows(enable: bool) -> Result<(), String> {
    let path = macos_launch_agent_path()
        .ok_or_else(|| "Could not locate ~/Library/LaunchAgents".to_string())?;
    if enable {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let plist = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>com.keypulse.studio</string>
  <key>ProgramArguments</key>
  <array>
    <string>{}</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
</dict>
</plist>
"#,
            exe.display()
        );
        std::fs::write(&path, plist).map_err(|e| e.to_string())?;
    } else if path.exists() {
        let _ = std::fs::remove_file(&path);
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn set_start_with_windows(enable: bool) -> Result<(), String> {
    let path = linux_autostart_path()
        .ok_or_else(|| "Could not locate ~/.config/autostart".to_string())?;
    if enable {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let desktop = format!(
            "[Desktop Entry]\nType=Application\nName=KeyPulse Studio\nComment=Mouse & Keyboard Input Overlay\nExec=\"{}\"\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
            exe.display()
        );
        std::fs::write(&path, desktop).map_err(|e| e.to_string())?;
    } else if path.exists() {
        let _ = std::fs::remove_file(&path);
    }
    Ok(())
}

#[cfg(all(not(windows), not(target_os = "macos"), not(target_os = "linux")))]
pub fn set_start_with_windows(_enable: bool) -> Result<(), String> {
    Ok(())
}
