//! Linux backend: BlueZ (`org.bluez`) passive BLE burst scanner +
//! StatusNotifierItem (`org.kde.StatusNotifierItem`) & DBusMenu (`com.canonical.dbusmenu`) tray.

mod config;
mod dbus;

use core::ffi::{CStr, c_int};
use std::ffi::CString;
use std::time::{Duration, Instant};

use crate::bthome::{
    BTHOME_UUID_LE, BthomeReading, format_icon_text, is_reading_stale, parse_mac,
    parse_service_data, round_temp_tenths,
};
use crate::font::render_text_to_pixels;

use dbus::*;

const INITIAL_SCAN_TIMEOUT: Duration = Duration::from_secs(120);
const SCAN_TIMEOUT: Duration = Duration::from_secs(50);

const IDM_CHECK_NOW: i32 = 1001;
const IDM_INTERVAL_SUBMENU: i32 = 2000;
const IDM_INTERVAL_1: i32 = 2001;
const IDM_INTERVAL_5: i32 = 2005;
const IDM_INTERVAL_15: i32 = 2015;
const IDM_INTERVAL_30: i32 = 2030;
const IDM_INTERVAL_60: i32 = 2060;
const IDM_SEP_1: i32 = 2999;
const IDM_AUTOSTART: i32 = 3001;
const IDM_SEP_2: i32 = 3999;
const IDM_EXIT: i32 = 4001;

const BTHOME_UUID_STR: &str = "0000fcd2-0000-1000-8000-00805f9b34fb";

const POLLIN: i16 = 1;

#[repr(C)]
struct PollFd {
    fd: c_int,
    events: i16,
    revents: i16,
}

unsafe extern "C" {
    fn poll(fds: *mut PollFd, nfds: usize, timeout: c_int) -> c_int;
}

struct CliArgs {
    mac: Option<u64>,
    interval_minutes: Option<u32>,
    dark_icon: bool,
}

fn parse_cli_args() -> CliArgs {
    let mut parsed = CliArgs {
        mac: None,
        interval_minutes: None,
        dark_icon: false,
    };

    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        let Some(s) = arg.to_str() else {
            continue;
        };
        if s == "--mac" {
            if let Some(val) = args.next()
                && let Some(val_str) = val.to_str()
            {
                parsed.mac = parse_mac(val_str);
            }
        } else if s == "--interval" {
            if let Some(val) = args.next()
                && let Some(val_str) = val.to_str()
                && let Ok(mins) = val_str.parse::<u32>()
                && (1..=1440).contains(&mins)
            {
                parsed.interval_minutes = Some(mins);
            }
        } else if s == "--dark-icon" {
            parsed.dark_icon = true;
        }
    }
    parsed
}

struct AppState {
    cli_mac: Option<u64>,
    target_mac: Option<u64>,
    interval_minutes: u32,
    dark_icon: bool,
    last_reading: Option<BthomeReading>,
    last_received_at: Option<Instant>,
    scanning: bool,
    scan_deadline: Option<Instant>,
    next_scan_at: Instant,
    menu_revision: u32,
    running: bool,
    icon_text: [u8; 8],
    icon_text_len: usize,
    pixmap_16: Vec<u8>,
    pixmap_32: Vec<u8>,
    tooltip: String,
    adapter_path: Option<CString>,
}

impl AppState {
    fn new(cli_mac: Option<u64>, interval_minutes: u32, dark_icon: bool) -> Self {
        let mut s = Self {
            cli_mac,
            target_mac: cli_mac,
            interval_minutes,
            dark_icon,
            last_reading: None,
            last_received_at: None,
            scanning: false,
            scan_deadline: None,
            next_scan_at: Instant::now(),
            menu_revision: 1,
            running: true,
            icon_text: [0u8; 8],
            icon_text_len: 0,
            pixmap_16: Vec::with_capacity(16 * 16 * 4),
            pixmap_32: Vec::with_capacity(32 * 32 * 4),
            tooltip: String::new(),
            adapter_path: None,
        };
        s.rebuild_visuals();
        s
    }

    fn is_stale(&self) -> bool {
        match self.last_received_at {
            Some(at) => is_reading_stale(at.elapsed().as_secs(), self.interval_minutes),
            None => false,
        }
    }

    fn rebuild_visuals(&mut self) -> (bool, bool) {
        let mut text_buf = [0u8; 8];
        let temp_centi = self.last_reading.as_ref().and_then(|r| r.temp_centi);
        let text = format_icon_text(temp_centi, &mut text_buf);
        let icon_changed = text.as_bytes() != &self.icon_text[..self.icon_text_len];

        if icon_changed {
            let fg: u32 = if self.dark_icon {
                0xFF14_1414
            } else {
                0xFFFF_FFFF
            };
            render_argb_be(text, 16, fg, &mut self.pixmap_16);
            render_argb_be(text, 32, fg, &mut self.pixmap_32);
            let bytes = text.as_bytes();
            let n = bytes.len().min(self.icon_text.len());
            self.icon_text[..n].copy_from_slice(&bytes[..n]);
            self.icon_text_len = n;
        }

        let new_tooltip = format_tooltip(self.last_reading.as_ref(), self.is_stale(), self.interval_minutes);
        let tip_changed = new_tooltip != self.tooltip;
        if tip_changed {
            self.tooltip = new_tooltip;
        }

        (icon_changed, tip_changed)
    }
}

fn render_argb_be(text: &str, size: i32, fg_argb: u32, out: &mut Vec<u8>) {
    let count = (size as usize) * (size as usize);
    let mut pixels = vec![0u32; count];
    let _ = render_text_to_pixels(text, size, size, fg_argb, &mut pixels);
    out.clear();
    out.reserve(count * 4);
    for p in pixels {
        out.extend_from_slice(&p.to_be_bytes());
    }
}

fn format_tooltip(reading: Option<&BthomeReading>, stale: bool, interval_minutes: u32) -> String {
    let Some(r) = reading else {
        return "Scanning BTHome v2...".to_string();
    };

    let mut out = String::with_capacity(64);
    if let Some(tc) = r.temp_centi {
        let tenths = round_temp_tenths(tc);
        if tenths < 0 {
            out.push('-');
        }
        let abs = tenths.unsigned_abs();
        use std::fmt::Write;
        let _ = write!(out, "{}.{} \u{00B0}C", abs / 10, abs % 10);
    } else {
        out.push_str("-- \u{00B0}C");
    }

    if let Some(hc) = r.humidity_centi {
        let pct = ((hc as u32) + 50) / 100;
        use std::fmt::Write;
        let _ = write!(out, " | {pct}%");
    }

    if let Some(bat) = r.battery {
        use std::fmt::Write;
        let _ = write!(out, " | Bat: {bat}%");
    } else if let Some(mv) = r.voltage_mv {
        let centi_v = ((mv as u32) + 5) / 10;
        use std::fmt::Write;
        let _ = write!(out, " | {}.{:02}V", centi_v / 100, centi_v % 100);
    }

    use std::fmt::Write;
    if stale {
        let _ = write!(out, " ({interval_minutes}m, stale)");
    } else {
        let _ = write!(out, " ({interval_minutes}m)");
    }
    out
}

fn find_bluez_adapter(sys: &Conn) -> Option<CString> {
    let msg = Msg::method_call(
        c"org.bluez",
        c"/",
        c"org.freedesktop.DBus.ObjectManager",
        c"GetManagedObjects",
    )?;
    let reply = sys.call(&msg, 3000)?;
    let mut root = reply.init_read()?;
    if iter_arg_type(&mut root) != DBUS_TYPE_ARRAY {
        return None;
    }

    let mut objs = iter_recurse(&mut root);
    while iter_arg_type(&mut objs) == DBUS_TYPE_DICT_ENTRY {
        let mut obj_entry = iter_recurse(&mut objs);
        let Some(path) = iter_get_str(&mut obj_entry) else {
            iter_next(&mut objs);
            continue;
        };
        if iter_next(&mut obj_entry) && iter_arg_type(&mut obj_entry) == DBUS_TYPE_ARRAY {
            let mut ifaces = iter_recurse(&mut obj_entry);
            while iter_arg_type(&mut ifaces) == DBUS_TYPE_DICT_ENTRY {
                let mut iface_entry = iter_recurse(&mut ifaces);
                if iter_get_str(&mut iface_entry) == Some("org.bluez.Adapter1") {
                    return CString::new(path).ok();
                }
                iter_next(&mut ifaces);
            }
        }
        iter_next(&mut objs);
    }
    None
}

fn start_bluez_scan(sys: &Conn, state: &mut AppState) {
    if state.scanning {
        return;
    }
    if state.adapter_path.is_none() {
        state.adapter_path = find_bluez_adapter(sys);
    }
    let Some(adapter) = state.adapter_path.as_deref() else {
        state.next_scan_at =
            Instant::now() + Duration::from_secs((state.interval_minutes as u64) * 60);
        return;
    };

    if let Some(filter_msg) = Msg::method_call(
        c"org.bluez",
        adapter,
        c"org.bluez.Adapter1",
        c"SetDiscoveryFilter",
    ) {
        let mut args = filter_msg.init_append();
        let mut dict = open_container(&mut args, DBUS_TYPE_ARRAY, Some(c"{sv}"));
        append_dict_entry_variant_str(&mut dict, c"Transport", "le");
        append_dict_entry_variant_bool(&mut dict, c"DuplicateData", true);
        close_container(&mut args, &mut dict);
        let _ = sys.call(&filter_msg, 2000);
    }

    if let Some(start_msg) = Msg::method_call(
        c"org.bluez",
        adapter,
        c"org.bluez.Adapter1",
        c"StartDiscovery",
    ) && sys.call(&start_msg, 3000).is_some()
    {
        let timeout = if state.last_reading.is_none() {
            INITIAL_SCAN_TIMEOUT
        } else {
            SCAN_TIMEOUT
        };
        state.scanning = true;
        state.scan_deadline = Some(Instant::now() + timeout);
        return;
    }

    state.next_scan_at =
        Instant::now() + Duration::from_secs((state.interval_minutes as u64) * 60);
}

fn stop_bluez_scan(sys: &Conn, state: &mut AppState) {
    if let Some(adapter) = state.adapter_path.as_deref()
        && state.scanning
        && let Some(msg) = Msg::method_call(
            c"org.bluez",
            adapter,
            c"org.bluez.Adapter1",
            c"StopDiscovery",
        )
    {
        let _ = sys.call(&msg, 2000);
    }
    state.scanning = false;
    state.scan_deadline = None;
    state.next_scan_at =
        Instant::now() + Duration::from_secs((state.interval_minutes as u64) * 60);
}

fn parse_mac_from_bluez_path(path: &str) -> Option<u64> {
    let idx = path.rfind("/dev_")?;
    let suffix = &path[idx + 5..];
    if suffix.len() < 17 {
        return None;
    }
    let mut mac_str = [0u8; 17];
    for (i, &b) in suffix.as_bytes()[..17].iter().enumerate() {
        mac_str[i] = if b == b'_' { b':' } else { b };
    }
    parse_mac(core::str::from_utf8(&mac_str).ok()?)
}

fn extract_bthome_from_device_props(
    props_iter: &mut DBusMessageIter,
    path_hint: Option<&str>,
) -> Option<(Option<u64>, BthomeReading)> {
    if iter_arg_type(props_iter) != DBUS_TYPE_ARRAY {
        return None;
    }

    let mut mac = path_hint.and_then(parse_mac_from_bluez_path);
    let mut reading: Option<BthomeReading> = None;

    let mut dict = iter_recurse(props_iter);
    while iter_arg_type(&mut dict) == DBUS_TYPE_DICT_ENTRY {
        let mut entry = iter_recurse(&mut dict);
        let key = iter_get_str(&mut entry);
        if iter_next(&mut entry) && iter_arg_type(&mut entry) == DBUS_TYPE_VARIANT {
            let mut val = iter_recurse(&mut entry);
            match key {
                Some("Address") if iter_arg_type(&mut val) == DBUS_TYPE_STRING => {
                    if let Some(addr) = iter_get_str(&mut val) {
                        mac = parse_mac(addr);
                    }
                }
                Some("ServiceData") if iter_arg_type(&mut val) == DBUS_TYPE_ARRAY => {
                    let mut svc = iter_recurse(&mut val);
                    while iter_arg_type(&mut svc) == DBUS_TYPE_DICT_ENTRY {
                        let mut se = iter_recurse(&mut svc);
                        let uuid = iter_get_str(&mut se);
                        if uuid.is_some_and(|u| u.eq_ignore_ascii_case(BTHOME_UUID_STR))
                            && iter_next(&mut se)
                            && iter_arg_type(&mut se) == DBUS_TYPE_VARIANT
                        {
                            let mut sv = iter_recurse(&mut se);
                            if iter_arg_type(&mut sv) == DBUS_TYPE_ARRAY {
                                let mut bytes_iter = iter_recurse(&mut sv);
                                let bytes = if iter_arg_type(&mut bytes_iter) == DBUS_TYPE_BYTE {
                                    iter_get_bytes(&mut bytes_iter)
                                } else {
                                    &[]
                                };
                                if bytes.len() <= 126 {
                                    let mut raw = [0u8; 128];
                                    raw[0] = BTHOME_UUID_LE[0];
                                    raw[1] = BTHOME_UUID_LE[1];
                                    raw[2..2 + bytes.len()].copy_from_slice(bytes);
                                    if let Some(r) = parse_service_data(&raw[..2 + bytes.len()])
                                        && r.temp_centi.is_some()
                                    {
                                        reading = Some(r);
                                    }
                                }
                            }
                        }
                        iter_next(&mut svc);
                    }
                }
                _ => {}
            }
        }
        iter_next(&mut dict);
    }

    reading.map(|r| (mac, r))
}

fn handle_system_msg(sys: &Conn, session: &Conn, state: &mut AppState, msg: &Msg) {
    if !state.scanning || msg.msg_type() != DBUS_MESSAGE_TYPE_SIGNAL {
        return;
    }

    let captured = match (msg.interface(), msg.member()) {
        (Some("org.freedesktop.DBus.ObjectManager"), Some("InterfacesAdded")) => {
            let Some(mut iter) = msg.init_read() else {
                return;
            };
            let path = iter_get_str(&mut iter);
            if !iter_next(&mut iter) || iter_arg_type(&mut iter) != DBUS_TYPE_ARRAY {
                return;
            }
            let mut found = None;
            let mut ifaces = iter_recurse(&mut iter);
            while iter_arg_type(&mut ifaces) == DBUS_TYPE_DICT_ENTRY {
                let mut ie = iter_recurse(&mut ifaces);
                if iter_get_str(&mut ie) == Some("org.bluez.Device1") && iter_next(&mut ie) {
                    found = extract_bthome_from_device_props(&mut ie, path);
                    if found.is_some() {
                        break;
                    }
                }
                iter_next(&mut ifaces);
            }
            found
        }
        (Some("org.freedesktop.DBus.Properties"), Some("PropertiesChanged")) => {
            let Some(mut iter) = msg.init_read() else {
                return;
            };
            if iter_get_str(&mut iter) != Some("org.bluez.Device1") {
                return;
            }
            if !iter_next(&mut iter) {
                return;
            }
            extract_bthome_from_device_props(&mut iter, msg.path())
        }
        _ => None,
    };

    let Some((mac, reading)) = captured else {
        return;
    };
    if let (Some(target), Some(got)) = (state.target_mac, mac)
        && target != got
    {
        return;
    }

    if state.target_mac.is_none() {
        state.target_mac = mac;
    }
    state.last_reading = Some(reading);
    state.last_received_at = Some(Instant::now());
    stop_bluez_scan(sys, state);
    notify_visual_change(session, state);
}

fn emit_signal(session: &Conn, path: &CStr, iface: &CStr, name: &CStr) {
    if let Some(sig) = Msg::signal(path, iface, name) {
        session.send(&sig);
    }
}

fn notify_visual_change(session: &Conn, state: &mut AppState) {
    let (icon_changed, tip_changed) = state.rebuild_visuals();
    if icon_changed {
        emit_signal(
            session,
            c"/StatusNotifierItem",
            c"org.kde.StatusNotifierItem",
            c"NewIcon",
        );
    }
    if tip_changed {
        emit_signal(
            session,
            c"/StatusNotifierItem",
            c"org.kde.StatusNotifierItem",
            c"NewToolTip",
        );
    }
}

fn emit_menu_updated(session: &Conn, state: &mut AppState) {
    state.menu_revision = state.menu_revision.wrapping_add(1);
    if let Some(sig) = Msg::signal(c"/MenuBar", c"com.canonical.dbusmenu", c"LayoutUpdated") {
        let mut args = sig.init_append();
        append_u32(&mut args, state.menu_revision);
        append_i32(&mut args, 0);
        session.send(&sig);
    }
}

fn register_status_notifier(session: &Conn, bus_name: &CStr) -> bool {
    let Some(msg) = Msg::method_call(
        c"org.kde.StatusNotifierWatcher",
        c"/StatusNotifierWatcher",
        c"org.kde.StatusNotifierWatcher",
        c"RegisterStatusNotifierItem",
    ) else {
        return false;
    };
    let mut args = msg.init_append();
    append_cstr(&mut args, DBUS_TYPE_STRING, bus_name);
    session.call(&msg, 3000).is_some()
}

fn append_pixmap_entry(arr: &mut DBusMessageIter, size: i32, bytes: &[u8]) {
    let mut st = open_container(arr, DBUS_TYPE_STRUCT, None);
    append_i32(&mut st, size);
    append_i32(&mut st, size);
    let mut ay = open_container(&mut st, DBUS_TYPE_ARRAY, Some(c"y"));
    append_bytes(&mut ay, bytes);
    close_container(&mut st, &mut ay);
    close_container(arr, &mut st);
}

fn append_icon_pixmap_variant(iter: &mut DBusMessageIter, state: &AppState) {
    let mut var = open_container(iter, DBUS_TYPE_VARIANT, Some(c"a(iiay)"));
    let mut arr = open_container(&mut var, DBUS_TYPE_ARRAY, Some(c"(iiay)"));
    append_pixmap_entry(&mut arr, 16, &state.pixmap_16);
    append_pixmap_entry(&mut arr, 32, &state.pixmap_32);
    close_container(&mut var, &mut arr);
    close_container(iter, &mut var);
}

fn append_tooltip_variant(iter: &mut DBusMessageIter, tooltip: &str) {
    let mut var = open_container(iter, DBUS_TYPE_VARIANT, Some(c"(sa(iiay)ss)"));
    let mut st = open_container(&mut var, DBUS_TYPE_STRUCT, None);
    append_cstr(&mut st, DBUS_TYPE_STRING, c"");
    let mut arr = open_container(&mut st, DBUS_TYPE_ARRAY, Some(c"(iiay)"));
    close_container(&mut st, &mut arr);
    append_cstr(&mut st, DBUS_TYPE_STRING, c"BTHome Tray");
    append_str(&mut st, tooltip);
    close_container(&mut var, &mut st);
    close_container(iter, &mut var);
}

fn append_sni_property_variant(iter: &mut DBusMessageIter, prop: &str, state: &AppState) -> bool {
    match prop {
        "Category" => {
            let mut v = open_container(iter, DBUS_TYPE_VARIANT, Some(c"s"));
            append_cstr(&mut v, DBUS_TYPE_STRING, c"Hardware");
            close_container(iter, &mut v);
            true
        }
        "Id" => {
            let mut v = open_container(iter, DBUS_TYPE_VARIANT, Some(c"s"));
            append_cstr(&mut v, DBUS_TYPE_STRING, c"bthome-tray");
            close_container(iter, &mut v);
            true
        }
        "Title" => {
            let mut v = open_container(iter, DBUS_TYPE_VARIANT, Some(c"s"));
            append_cstr(&mut v, DBUS_TYPE_STRING, c"BTHome Tray");
            close_container(iter, &mut v);
            true
        }
        "Status" => {
            let mut v = open_container(iter, DBUS_TYPE_VARIANT, Some(c"s"));
            append_cstr(&mut v, DBUS_TYPE_STRING, c"Active");
            close_container(iter, &mut v);
            true
        }
        "IconName" => {
            let mut v = open_container(iter, DBUS_TYPE_VARIANT, Some(c"s"));
            append_cstr(&mut v, DBUS_TYPE_STRING, c"");
            close_container(iter, &mut v);
            true
        }
        "IconPixmap" => {
            append_icon_pixmap_variant(iter, state);
            true
        }
        "ItemIsMenu" => {
            let mut v = open_container(iter, DBUS_TYPE_VARIANT, Some(c"b"));
            append_bool(&mut v, true);
            close_container(iter, &mut v);
            true
        }
        "Menu" => {
            let mut v = open_container(iter, DBUS_TYPE_VARIANT, Some(c"o"));
            append_object_path(&mut v, c"/MenuBar");
            close_container(iter, &mut v);
            true
        }
        "ToolTip" => {
            append_tooltip_variant(iter, &state.tooltip);
            true
        }
        _ => false,
    }
}

fn append_menu_node_label(children: &mut DBusMessageIter, id: i32, label: &str) {
    let mut var = open_container(children, DBUS_TYPE_VARIANT, Some(c"(ia{sv}av)"));
    let mut node = open_container(&mut var, DBUS_TYPE_STRUCT, None);
    append_i32(&mut node, id);
    let mut props = open_container(&mut node, DBUS_TYPE_ARRAY, Some(c"{sv}"));
    append_dict_entry_variant_str(&mut props, c"label", label);
    close_container(&mut node, &mut props);
    let mut sub = open_container(&mut node, DBUS_TYPE_ARRAY, Some(c"v"));
    close_container(&mut node, &mut sub);
    close_container(&mut var, &mut node);
    close_container(children, &mut var);
}

fn append_menu_node_toggle(
    children: &mut DBusMessageIter,
    id: i32,
    label: &str,
    toggle_type: &str,
    checked: bool,
) {
    let mut var = open_container(children, DBUS_TYPE_VARIANT, Some(c"(ia{sv}av)"));
    let mut node = open_container(&mut var, DBUS_TYPE_STRUCT, None);
    append_i32(&mut node, id);
    let mut props = open_container(&mut node, DBUS_TYPE_ARRAY, Some(c"{sv}"));
    append_dict_entry_variant_str(&mut props, c"label", label);
    append_dict_entry_variant_str(&mut props, c"toggle-type", toggle_type);
    append_dict_entry_variant_i32(&mut props, c"toggle-state", if checked { 1 } else { 0 });
    close_container(&mut node, &mut props);
    let mut sub = open_container(&mut node, DBUS_TYPE_ARRAY, Some(c"v"));
    close_container(&mut node, &mut sub);
    close_container(&mut var, &mut node);
    close_container(children, &mut var);
}

fn append_menu_node_separator(children: &mut DBusMessageIter, id: i32) {
    let mut var = open_container(children, DBUS_TYPE_VARIANT, Some(c"(ia{sv}av)"));
    let mut node = open_container(&mut var, DBUS_TYPE_STRUCT, None);
    append_i32(&mut node, id);
    let mut props = open_container(&mut node, DBUS_TYPE_ARRAY, Some(c"{sv}"));
    append_dict_entry_variant_str(&mut props, c"type", "separator");
    close_container(&mut node, &mut props);
    let mut sub = open_container(&mut node, DBUS_TYPE_ARRAY, Some(c"v"));
    close_container(&mut node, &mut sub);
    close_container(&mut var, &mut node);
    close_container(children, &mut var);
}

fn append_interval_submenu_children(sub: &mut DBusMessageIter, current_minutes: u32) {
    let items = [
        (IDM_INTERVAL_1, 1, "1 minute"),
        (IDM_INTERVAL_5, 5, "5 minutes"),
        (IDM_INTERVAL_15, 15, "15 minutes"),
        (IDM_INTERVAL_30, 30, "30 minutes"),
        (IDM_INTERVAL_60, 60, "60 minutes"),
    ];
    for (id, mins, label) in items {
        append_menu_node_toggle(sub, id, label, "radio", current_minutes == mins);
    }
}

fn append_menu_layout(args: &mut DBusMessageIter, parent_id: i32, state: &AppState) {
    let mut node = open_container(args, DBUS_TYPE_STRUCT, None);
    append_i32(&mut node, parent_id);
    let mut props = open_container(&mut node, DBUS_TYPE_ARRAY, Some(c"{sv}"));
    append_dict_entry_variant_str(&mut props, c"children-display", "submenu");
    close_container(&mut node, &mut props);

    let mut children = open_container(&mut node, DBUS_TYPE_ARRAY, Some(c"v"));
    if parent_id == IDM_INTERVAL_SUBMENU {
        append_interval_submenu_children(&mut children, state.interval_minutes);
    } else {
        append_menu_node_label(&mut children, IDM_CHECK_NOW, "Check Now");

        let mut ivar = open_container(&mut children, DBUS_TYPE_VARIANT, Some(c"(ia{sv}av)"));
        let mut inode = open_container(&mut ivar, DBUS_TYPE_STRUCT, None);
        append_i32(&mut inode, IDM_INTERVAL_SUBMENU);
        let mut iprops = open_container(&mut inode, DBUS_TYPE_ARRAY, Some(c"{sv}"));
        append_dict_entry_variant_str(&mut iprops, c"label", "Check Interval");
        append_dict_entry_variant_str(&mut iprops, c"children-display", "submenu");
        close_container(&mut inode, &mut iprops);
        let mut ichildren = open_container(&mut inode, DBUS_TYPE_ARRAY, Some(c"v"));
        append_interval_submenu_children(&mut ichildren, state.interval_minutes);
        close_container(&mut inode, &mut ichildren);
        close_container(&mut ivar, &mut inode);
        close_container(&mut children, &mut ivar);

        append_menu_node_separator(&mut children, IDM_SEP_1);
        append_menu_node_toggle(
            &mut children,
            IDM_AUTOSTART,
            "Start on Login",
            "checkmark",
            config::is_autostart_enabled(),
        );
        append_menu_node_separator(&mut children, IDM_SEP_2);
        append_menu_node_label(&mut children, IDM_EXIT, "Exit");
    }
    close_container(&mut node, &mut children);
    close_container(args, &mut node);
}

fn handle_menu_click(session: &Conn, sys: &Conn, state: &mut AppState, id: i32) {
    match id {
        IDM_CHECK_NOW => start_bluez_scan(sys, state),
        IDM_INTERVAL_1 | IDM_INTERVAL_5 | IDM_INTERVAL_15 | IDM_INTERVAL_30 | IDM_INTERVAL_60 => {
            let mins = match id {
                IDM_INTERVAL_1 => 1,
                IDM_INTERVAL_5 => 5,
                IDM_INTERVAL_15 => 15,
                IDM_INTERVAL_30 => 30,
                _ => 60,
            };
            state.interval_minutes = mins;
            let _ = config::save_interval_minutes(mins);
            notify_visual_change(session, state);
            emit_menu_updated(session, state);
            start_bluez_scan(sys, state);
        }
        IDM_AUTOSTART => {
            let enabled = config::is_autostart_enabled();
            let _ = config::set_autostart(!enabled, state.cli_mac, state.dark_icon);
            emit_menu_updated(session, state);
        }
        IDM_EXIT => {
            stop_bluez_scan(sys, state);
            state.running = false;
        }
        _ => {}
    }
}

fn handle_session_msg(session: &Conn, sys: &Conn, state: &mut AppState, msg: &Msg) {
    if msg.msg_type() != DBUS_MESSAGE_TYPE_METHOD_CALL {
        return;
    }

    let iface = msg.interface().unwrap_or("");
    let member = msg.member().unwrap_or("");
    let path = msg.path().unwrap_or("");

    if iface == "org.freedesktop.DBus.Peer" && member == "Ping" {
        if let Some(reply) = msg.method_return() {
            session.send(&reply);
        }
        return;
    }

    if path == "/StatusNotifierItem" {
        if iface == "org.freedesktop.DBus.Properties" {
            match member {
                "Get" => {
                    let mut iter = msg.init_read();
                    let _ = iter.as_mut().and_then(iter_get_str);
                    let prop = iter
                        .as_mut()
                        .and_then(|i| iter_next(i).then_some(i))
                        .and_then(iter_get_str)
                        .unwrap_or("");
                    if let Some(reply) = msg.method_return() {
                        let mut args = reply.init_append();
                        if append_sni_property_variant(&mut args, prop, state) {
                            session.send(&reply);
                            return;
                        }
                    }
                    if let Some(err) = msg.error_reply(
                        c"org.freedesktop.DBus.Error.InvalidArgs",
                        c"Unknown property",
                    ) {
                        session.send(&err);
                    }
                }
                "GetAll" => {
                    if let Some(reply) = msg.method_return() {
                        let mut args = reply.init_append();
                        let mut dict = open_container(&mut args, DBUS_TYPE_ARRAY, Some(c"{sv}"));
                        let keys = [
                            "Category",
                            "Id",
                            "Title",
                            "Status",
                            "IconName",
                            "IconPixmap",
                            "ItemIsMenu",
                            "Menu",
                            "ToolTip",
                        ];
                        for key in keys {
                            let mut entry = open_container(&mut dict, DBUS_TYPE_DICT_ENTRY, None);
                            append_str(&mut entry, key);
                            let _ = append_sni_property_variant(&mut entry, key, state);
                            close_container(&mut dict, &mut entry);
                        }
                        close_container(&mut args, &mut dict);
                        session.send(&reply);
                    }
                }
                _ => {}
            }
            return;
        }

        if iface == "org.kde.StatusNotifierItem"
            && let Some(reply) = msg.method_return()
        {
            session.send(&reply);
        }
        return;
    }

    if path == "/MenuBar" {
        if iface == "org.freedesktop.DBus.Properties" {
            match member {
                "Get" => {
                    let mut iter = msg.init_read();
                    let _ = iter.as_mut().and_then(iter_get_str);
                    let prop = iter
                        .as_mut()
                        .and_then(|i| iter_next(i).then_some(i))
                        .and_then(iter_get_str)
                        .unwrap_or("");
                    if let Some(reply) = msg.method_return() {
                        let mut args = reply.init_append();
                        let ok = match prop {
                            "Version" => {
                                let mut v = open_container(&mut args, DBUS_TYPE_VARIANT, Some(c"u"));
                                append_u32(&mut v, 3);
                                close_container(&mut args, &mut v);
                                true
                            }
                            "TextDirection" => {
                                let mut v = open_container(&mut args, DBUS_TYPE_VARIANT, Some(c"s"));
                                append_cstr(&mut v, DBUS_TYPE_STRING, c"ltr");
                                close_container(&mut args, &mut v);
                                true
                            }
                            "Status" => {
                                let mut v = open_container(&mut args, DBUS_TYPE_VARIANT, Some(c"s"));
                                append_cstr(&mut v, DBUS_TYPE_STRING, c"normal");
                                close_container(&mut args, &mut v);
                                true
                            }
                            "IconThemePath" => {
                                let mut v =
                                    open_container(&mut args, DBUS_TYPE_VARIANT, Some(c"as"));
                                let mut arr = open_container(&mut v, DBUS_TYPE_ARRAY, Some(c"s"));
                                close_container(&mut v, &mut arr);
                                close_container(&mut args, &mut v);
                                true
                            }
                            _ => false,
                        };
                        if ok {
                            session.send(&reply);
                            return;
                        }
                    }
                    if let Some(err) = msg.error_reply(
                        c"org.freedesktop.DBus.Error.InvalidArgs",
                        c"Unknown property",
                    ) {
                        session.send(&err);
                    }
                }
                "GetAll" => {
                    if let Some(reply) = msg.method_return() {
                        let mut args = reply.init_append();
                        let mut dict = open_container(&mut args, DBUS_TYPE_ARRAY, Some(c"{sv}"));
                        {
                            let mut e = open_container(&mut dict, DBUS_TYPE_DICT_ENTRY, None);
                            append_cstr(&mut e, DBUS_TYPE_STRING, c"Version");
                            let mut v = open_container(&mut e, DBUS_TYPE_VARIANT, Some(c"u"));
                            append_u32(&mut v, 3);
                            close_container(&mut e, &mut v);
                            close_container(&mut dict, &mut e);
                        }
                        append_dict_entry_variant_str(&mut dict, c"TextDirection", "ltr");
                        append_dict_entry_variant_str(&mut dict, c"Status", "normal");
                        close_container(&mut args, &mut dict);
                        session.send(&reply);
                    }
                }
                _ => {}
            }
            return;
        }

        if iface == "com.canonical.dbusmenu" {
            match member {
                "GetLayout" => {
                    let parent_id = msg
                        .init_read()
                        .as_mut()
                        .and_then(|i| (iter_arg_type(i) == DBUS_TYPE_INT32).then_some(i))
                        .map_or(0, iter_get_i32);
                    if let Some(reply) = msg.method_return() {
                        let mut args = reply.init_append();
                        append_u32(&mut args, state.menu_revision);
                        append_menu_layout(&mut args, parent_id, state);
                        session.send(&reply);
                    }
                }
                "GetGroupProperties" => {
                    if let Some(reply) = msg.method_return() {
                        let mut args = reply.init_append();
                        let mut arr = open_container(&mut args, DBUS_TYPE_ARRAY, Some(c"(ia{sv})"));
                        close_container(&mut args, &mut arr);
                        session.send(&reply);
                    }
                }
                "AboutToShow" => {
                    if let Some(reply) = msg.method_return() {
                        let mut args = reply.init_append();
                        append_bool(&mut args, true);
                        session.send(&reply);
                    }
                }
                "Event" => {
                    if let Some(mut iter) = msg.init_read() {
                        let id = if iter_arg_type(&mut iter) == DBUS_TYPE_INT32 {
                            iter_get_i32(&mut iter)
                        } else {
                            0
                        };
                        let event_id = if iter_next(&mut iter)
                            && iter_arg_type(&mut iter) == DBUS_TYPE_STRING
                        {
                            iter_get_str(&mut iter)
                        } else {
                            None
                        };
                        if event_id == Some("clicked") {
                            handle_menu_click(session, sys, state, id);
                        }
                    }
                    if let Some(reply) = msg.method_return() {
                        session.send(&reply);
                    }
                }
                _ => {
                    if let Some(reply) = msg.method_return() {
                        session.send(&reply);
                    }
                }
            }
        }
    }
}

pub fn run() {
    let Some(_lock) = config::SingleInstanceLock::acquire() else {
        return;
    };

    let cli = parse_cli_args();
    let interval_minutes = cli
        .interval_minutes
        .unwrap_or_else(config::load_interval_minutes);

    let Some(session) = Conn::open(DBUS_BUS_SESSION) else {
        eprintln!("bthome-tray: failed to connect to session D-Bus");
        return;
    };
    let Some(sys) = Conn::open(DBUS_BUS_SYSTEM) else {
        eprintln!("bthome-tray: failed to connect to system D-Bus (BlueZ)");
        return;
    };

    let bus_name = format!("org.kde.StatusNotifierItem-{}-1", std::process::id());
    let Ok(bus_name_c) = CString::new(bus_name) else {
        return;
    };
    let _ = session.request_name(&bus_name_c);
    let _ = register_status_notifier(&session, &bus_name_c);

    let _ = sys.add_match(
        c"type='signal',sender='org.bluez',interface='org.freedesktop.DBus.ObjectManager',member='InterfacesAdded'",
    );
    let _ = sys.add_match(
        c"type='signal',sender='org.bluez',interface='org.freedesktop.DBus.Properties',member='PropertiesChanged',arg0='org.bluez.Device1'",
    );

    let mut state = AppState::new(cli.mac, interval_minutes, cli.dark_icon);
    start_bluez_scan(&sys, &mut state);

    let Some(session_fd) = session.unix_fd() else {
        return;
    };
    let Some(system_fd) = sys.unix_fd() else {
        return;
    };

    while state.running {
        let now = Instant::now();
        if state.scanning {
            if let Some(deadline) = state.scan_deadline
                && now >= deadline
            {
                stop_bluez_scan(&sys, &mut state);
                notify_visual_change(&session, &mut state);
            }
        } else if now >= state.next_scan_at {
            notify_visual_change(&session, &mut state);
            start_bluez_scan(&sys, &mut state);
        }

        let _ = session.read_write(0);
        let _ = sys.read_write(0);

        while let Some(msg) = session.pop_message() {
            handle_session_msg(&session, &sys, &mut state, &msg);
        }
        while let Some(msg) = sys.pop_message() {
            handle_system_msg(&sys, &session, &mut state, &msg);
        }
        if !state.running {
            break;
        }

        let next_deadline = if state.scanning {
            state.scan_deadline.unwrap_or(state.next_scan_at)
        } else {
            state.next_scan_at
        };
        let timeout_ms = next_deadline
            .saturating_duration_since(Instant::now())
            .as_millis()
            .min(i32::MAX as u128) as c_int;

        let mut fds = [
            PollFd {
                fd: session_fd,
                events: POLLIN,
                revents: 0,
            },
            PollFd {
                fd: system_fd,
                events: POLLIN,
                revents: 0,
            },
        ];
        unsafe {
            let _ = poll(fds.as_mut_ptr(), fds.len(), timeout_ms);
        }
    }
}
