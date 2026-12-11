$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
$root = Split-Path -Parent $PSScriptRoot
$distDir = Join-Path $root "dist\KeyPulseStudio-win64"
$zipPath = Join-Path $root "dist\KeyPulseStudio-win64.zip"

if (Test-Path $distDir) { Remove-Item -Recurse -Force $distDir }
New-Item -ItemType Directory -Force -Path $distDir | Out-Null

Copy-Item (Join-Path $root "target\release\keypulse-overlay.exe") (Join-Path $distDir "keypulse-overlay.exe")
Copy-Item -Recurse (Join-Path $root "assets") (Join-Path $distDir "assets")

@"
KeyPulse Studio v0.1.0 (Portable Windows 64-bit)
================================================

Quick Start:
- Double-click keypulse-overlay.exe to launch.
- Drag anywhere on the overlay card to move it.
- Drag the bottom-right corner to scale equally (X & Y).
- Drag the right edge to stretch width sideways only.
- Click the small keyboard icon on the card to open Shortcuts & Settings.

Default Global Shortcuts (all editable in Settings):
- Ctrl + Alt + Z   : Quick Smooth Cursor Zoom
- Ctrl + Alt + X   : Drag-to-Select Region Zoom
- Ctrl + Alt + F   : Toggle Live Interactive vs. Freeze-Frame Zoom
- Ctrl + Alt + =/- : Zoom Deeper / Wider
- Ctrl + Alt + S   : Open Settings Studio
- Ctrl + Alt + L   : Lock / Unlock Click-Through Mode
- Ctrl + Alt + O   : Toggle Dedicated OBS Transparent Capture Window
- Ctrl + Alt + 1-4 : Switch Pointer Profiles (Off / Halo / Crosshair / Spotlight)
- Ctrl + Alt + P   : Cycle Pointer Profile
- Ctrl + Alt + M   : Cycle Mouse Template (Blender / Gaming / CAD Pro / Compact / etc.)
- Ctrl + Alt + T   : Cycle Theme
- Ctrl + Alt + H   : Show / Hide Overlay
- Ctrl + Alt + Q   : Quit KeyPulse Studio

OBS Studio Window Capture Setup:
1. Press Ctrl + Alt + O to open 'KeyPulse Studio - OBS Capture'.
2. In OBS: Add Source -> Window Capture -> pick 'KeyPulse Studio - OBS Capture'.
3. Set Capture Method to 'Windows 10 (1903 and up)' and check 'Allow Transparency'.
"@ | Set-Content -Encoding UTF8 (Join-Path $distDir "README.txt")

if (Test-Path $zipPath) { Remove-Item -Force $zipPath }
Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory($distDir, $zipPath)
Get-Item $zipPath | Select-Object FullName, Length
