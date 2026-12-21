//! XDG config persistence, XDG autostart `.desktop` entry, and `flock` single-instance guard.

use core::ffi::{c_char, c_int};
use std::ffi::CString;
use std::fs;
use std::path::PathBuf;

use crate::bthome::{ALLOWED_INTERVALS, DEFAULT_INTERVAL_MINUTES, format_mac};

const O_CREAT: c_int = 0o100;
const O_RDWR: c_int = 0o2;
const LOCK_EX: c_int = 2;
const LOCK_NB: c_int = 4;

unsafe extern "C" {
    fn open(path: *const c_char, oflag: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn flock(fd: c_int, operation: c_int) -> c_int;
    fn getuid() -> u32;
}

pub struct SingleInstanceLock {
    fd: c_int,
}

impl SingleInstanceLock {
    pub fn acquire() -> Option<Self> {
        let lock_path = match std::env::var_os("XDG_RUNTIME_DIR") {
            Some(dir) if !dir.is_empty() => PathBuf::from(dir).join("bthome-tray.lock"),
            _ => {
                let uid = unsafe { getuid() };
                PathBuf::from(format!("/tmp/bthome-tray-{uid}.lock"))
            }
        };
        let c_path = CString::new(lock_path.to_str()?).ok()?;
        let fd = unsafe { open(c_path.as_ptr(), O_CREAT | O_RDWR, 0o600 as c_int) };
        if fd < 0 {
            return None;
        }
        if unsafe { flock(fd, LOCK_EX | LOCK_NB) } != 0 {
            unsafe {
                let _ = close(fd);
            }
            return None;
        }
        Some(Self { fd })
    }
}

impl Drop for SingleInstanceLock {
    fn drop(&mut self) {
        if self.fd >= 0 {
            unsafe {
                let _ = close(self.fd);
            }
        }
    }
}

fn xdg_config_home() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME")
        && !dir.is_empty()
    {
        return Some(PathBuf::from(dir));
    }
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join(".config"))
}

fn config_file_path() -> Option<PathBuf> {
    Some(xdg_config_home()?.join(env!("CARGO_PKG_NAME")).join("config"))
}

fn autostart_desktop_path() -> Option<PathBuf> {
    Some(
        xdg_config_home()?
            .join("autostart")
            .join(concat!(env!("CARGO_PKG_NAME"), ".desktop")),
    )
}

pub fn load_interval_minutes() -> u32 {
    let Some(path) = config_file_path() else {
        return DEFAULT_INTERVAL_MINUTES;
    };
    let Ok(content) = fs::read_to_string(path) else {
        return DEFAULT_INTERVAL_MINUTES;
    };
    for line in content.lines() {
        if let Some(val) = line.strip_prefix("interval_minutes=")
            && let Ok(mins) = val.trim().parse::<u32>()
            && ALLOWED_INTERVALS.contains(&mins)
        {
            return mins;
        }
    }
    DEFAULT_INTERVAL_MINUTES
}

pub fn save_interval_minutes(minutes: u32) -> bool {
    let Some(path) = config_file_path() else {
        return false;
    };
    if let Some(parent) = path.parent()
        && fs::create_dir_all(parent).is_err()
    {
        return false;
    }
    let content = format!("interval_minutes={minutes}\n");
    fs::write(path, content).is_ok()
}

pub fn is_autostart_enabled() -> bool {
    autostart_desktop_path().is_some_and(|p| p.exists())
}

pub fn set_autostart(enabled: bool, cli_mac: Option<u64>, dark_icon: bool) -> bool {
    let Some(path) = autostart_desktop_path() else {
        return false;
    };
    if !enabled {
        return match fs::remove_file(path) {
            Ok(()) => true,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => true,
            Err(_) => false,
        };
    }

    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let exe_str = exe.to_string_lossy();
    let mut exec_line = format!("\"{exe_str}\"");
    if let Some(mac) = cli_mac {
        let mut mac_buf = [0u8; 17];
        let mac_str = format_mac(mac, &mut mac_buf);
        exec_line.push_str(" --mac ");
        exec_line.push_str(mac_str);
    }
    if dark_icon {
        exec_line.push_str(" --dark-icon");
    }

    if let Some(parent) = path.parent()
        && fs::create_dir_all(parent).is_err()
    {
        return false;
    }

    let desktop = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=BTHome Tray\n\
         Comment=Ultra-lightweight BTHome v2 BLE temperature tray utility\n\
         Exec={exec_line}\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n"
    );
    fs::write(path, desktop).is_ok()
}
