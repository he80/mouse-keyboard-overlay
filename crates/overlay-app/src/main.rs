#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};

fn dir_is_writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".keypulse_write_probe_{}", std::process::id()));
    if std::fs::write(&probe, b"ok").is_ok() {
        let _ = std::fs::remove_file(&probe);
        true
    } else {
        false
    }
}

fn resolve_paths() -> (PathBuf, PathBuf) {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));

    let cwd = std::env::current_dir().unwrap_or_else(|_| exe_dir.clone());
    let assets_dir = if exe_dir.join("assets").exists() {
        exe_dir.join("assets")
    } else {
        cwd.join("assets")
    };

    // Prefer portable config next to exe (or workspace root), with safe fallback to %APPDATA%
    // so settings NEVER fail with Access Denied (os error 5) in protected folders!
    let portable_dir = if exe_dir.join("assets").exists() {
        exe_dir.clone()
    } else {
        cwd.clone()
    };

    let config_path = if dir_is_writable(&portable_dir) {
        portable_dir.join("config.json")
    } else if let Ok(appdata) = std::env::var("APPDATA") {
        PathBuf::from(appdata)
            .join("KeyPulseStudio")
            .join("config.json")
    } else if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        PathBuf::from(xdg)
            .join("keypulse-studio")
            .join("config.json")
    } else if let Ok(home) = std::env::var("HOME") {
        #[cfg(target_os = "macos")]
        {
            PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("KeyPulseStudio")
                .join("config.json")
        }
        #[cfg(not(target_os = "macos"))]
        {
            PathBuf::from(home)
                .join(".config")
                .join("keypulse-studio")
                .join("config.json")
        }
    } else {
        std::env::temp_dir()
            .join("KeyPulseStudio")
            .join("config.json")
    };

    (config_path, assets_dir)
}

fn main() {
    let (config_path, assets_dir) = resolve_paths();
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--studio") {
        let owner_hwnd = args
            .windows(2)
            .find(|w| w[0] == "--owner")
            .and_then(|w| w[1].parse::<isize>().ok());
        let initial_tab = args
            .windows(2)
            .find(|w| w[0] == "--tab")
            .map(|w| w[1].clone());
        if let Err(err) =
            overlay_studio::run_studio(config_path, assets_dir, owner_hwnd, initial_tab.as_deref())
        {
            eprintln!("{err}");
            std::process::exit(1);
        }
        return;
    }

    #[cfg(windows)]
    {
        if let Err(err) = overlay_platform_win::run_windows_overlay(config_path, assets_dir) {
            eprintln!("KeyPulse Studio failed to start: {err}");
            std::process::exit(1);
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Err(err) = overlay_platform_mac::run_macos_overlay(config_path, assets_dir) {
            eprintln!("KeyPulse Studio (macOS) failed to start: {err}");
            std::process::exit(1);
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Err(err) = overlay_platform_linux::run_linux_overlay(config_path, assets_dir) {
            eprintln!("KeyPulse Studio (Linux) failed to start: {err}");
            std::process::exit(1);
        }
    }

    #[cfg(all(not(windows), not(target_os = "macos"), not(target_os = "linux")))]
    {
        let _ = (config_path, assets_dir);
        eprintln!("Unsupported OS target.");
    }
}
