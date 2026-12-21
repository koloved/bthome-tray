# bthome-tray

Ultra-lightweight native system tray utility for **Windows 11** and **Linux** that passively receives **BTHome v2** BLE advertisements (e.g. Xiaomi LYWSD03MMC running `pvvx` firmware) and displays the current temperature directly on the tray icon.

## Features

- **Minimal footprint:** zero third-party Rust dependencies on Linux (links directly to system `libdbus-1`) and only the official `windows` crate on Windows (`~134 KB` release binary, `< 1 MB` Private Working Set in idle on Windows, `0%` CPU between checks).
- **Burst passive scanning:**
  - **Windows:** WinRT `BluetoothLEAdvertisementWatcher` in `Passive` mode.
  - **Linux:** BlueZ (`org.bluez`) over system D-Bus with `Transport: "le"` and `DuplicateData: true`.
  - Stops immediately upon receiving the first valid unencrypted temperature packet (or on timeout: `50 s`, up to `120 s` on initial startup acquisition).
- **Crisp pixel-font tray icon:** shared `7×16` bold / `5×12` compact rasterizer.
  - **Windows:** 32-bit ARGB `HICON` sized to `SM_CXSMICON`/`SM_CYSMICON` and adapted to `SystemUsesLightTheme`.
  - **Linux:** StatusNotifierItem (`org.kde.StatusNotifierItem`) + DBusMenu (`com.canonical.dbusmenu`) with `16×16` and `32×32` ARGB32 `IconPixmap` (white by default; pass `--dark-icon` for light panels).
  - Displays `--` before the first reading and retains the last received temperature if subsequent checks miss a packet (marking the tooltip as `stale` after 2 consecutive missed intervals).
- **Single-instance:** named Win32 mutex on Windows, `flock()` lock file on Linux (`$XDG_RUNTIME_DIR/bthome-tray.lock`).

## Build

### Windows

```powershell
cargo build --release
```

Output binary: `target\release\bthome-tray.exe`.

### Linux

Prerequisites:
- Rust toolchain (`rustc` / `cargo`, edition 2024 support — Rust 1.85+)
- `libdbus-1` development headers (`dbus` runtime + BlueZ `bluetoothd`)
- A desktop environment / panel supporting **StatusNotifierItem** (KDE Plasma, XFCE, Waybar/Sway/Hyprland, Cinnamon, or GNOME with the *AppIndicator and KStatusNotifierItem Support* extension)

Install `libdbus-1` headers:

```bash
# Debian / Ubuntu
sudo apt install libdbus-1-dev

# Fedora
sudo dnf install dbus-devel

# Arch Linux
sudo pacman -S dbus
```

Build:

```bash
cargo build --release
```

Output binary: `target/release/bthome-tray`.

> Note: BlueZ BLE scanning requires the `bluetooth` service to be running (`sudo systemctl enable --now bluetooth`) and your user to have permission to access BlueZ on the system D-Bus (standard on desktop sessions; otherwise add your user to the `bluetooth` group if required by your distro).

## Usage & CLI Flags

```bash
# Windows
.\target\release\bthome-tray.exe [--mac AA:BB:CC:DD:EE:FF] [--interval 5]

# Linux
./target/release/bthome-tray [--mac AA:BB:CC:DD:EE:FF] [--interval 5] [--dark-icon]
```

- `--mac <AA:BB:CC:DD:EE:FF>` — pin a specific BTHome v2 sensor MAC address. If omitted, the utility locks onto the MAC address of the first valid sensor broadcasting temperature for the current session.
- `--interval <minutes>` — polling interval in minutes for the current session (overrides saved settings without overwriting them).
- `--dark-icon` *(Linux only)* — draw dark digits instead of white (useful for bright/light panels).

### Settings & Autostart Storage

- **Windows:** `HKCU\Software\bthome-tray` (`IntervalMinutes`, `REG_DWORD`) and `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
- **Linux:** `$XDG_CONFIG_HOME/bthome-tray/config` (fallback `~/.config/bthome-tray/config`) and `$XDG_CONFIG_HOME/autostart/bthome-tray.desktop`.

Default interval: **5 minutes**.

## Tray Context Menu (Right-Click)

- **Check Now** — immediately starts an out-of-schedule BLE scan burst.
- **Check Interval** — choose the polling period: `1 minute`, `5 minutes`, `15 minutes`, `30 minutes`, or `60 minutes`. Saves the selection and triggers an immediate check.
- **Start with Windows / Start on Login** — toggles autostart (preserving `--mac` and `--dark-icon` if passed at launch).
- **Exit** — stops the BLE scanner, removes the tray icon, and exits.
