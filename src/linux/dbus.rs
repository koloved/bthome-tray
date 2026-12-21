//! Minimal safe-ish FFI bindings to `libdbus-1` (zero external Rust dependencies on Linux).

#![allow(dead_code)]

use core::ffi::{CStr, c_char, c_int, c_uint, c_void};
use core::ptr;
use std::ffi::CString;

pub type DBusBool = c_uint;

pub const DBUS_BUS_SESSION: c_int = 0;
pub const DBUS_BUS_SYSTEM: c_int = 1;

pub const DBUS_MESSAGE_TYPE_METHOD_CALL: c_int = 1;
pub const DBUS_MESSAGE_TYPE_SIGNAL: c_int = 4;

pub const DBUS_NAME_FLAG_REPLACE_EXISTING: c_uint = 0x2;
pub const DBUS_NAME_FLAG_DO_NOT_QUEUE: c_uint = 0x4;
pub const DBUS_REQUEST_NAME_REPLY_PRIMARY_OWNER: c_int = 1;

pub const DBUS_TYPE_INVALID: c_int = 0;
pub const DBUS_TYPE_BYTE: c_int = b'y' as c_int;
pub const DBUS_TYPE_BOOLEAN: c_int = b'b' as c_int;
pub const DBUS_TYPE_INT32: c_int = b'i' as c_int;
pub const DBUS_TYPE_UINT32: c_int = b'u' as c_int;
pub const DBUS_TYPE_STRING: c_int = b's' as c_int;
pub const DBUS_TYPE_OBJECT_PATH: c_int = b'o' as c_int;
pub const DBUS_TYPE_ARRAY: c_int = b'a' as c_int;
pub const DBUS_TYPE_VARIANT: c_int = b'v' as c_int;
pub const DBUS_TYPE_STRUCT: c_int = b'r' as c_int;
pub const DBUS_TYPE_DICT_ENTRY: c_int = b'e' as c_int;

#[repr(C)]
pub struct DBusConnection {
    _private: [u8; 0],
}

#[repr(C)]
pub struct DBusMessage {
    _private: [u8; 0],
}

#[repr(C)]
pub struct DBusError {
    pub name: *const c_char,
    pub message: *const c_char,
    pub flags: c_uint,
    pub padding1: *mut c_void,
}

impl Default for DBusError {
    fn default() -> Self {
        Self {
            name: ptr::null(),
            message: ptr::null(),
            flags: 0,
            padding1: ptr::null_mut(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DBusMessageIter {
    dummy1: *mut c_void,
    dummy2: *mut c_void,
    dummy3: u32,
    dummy4: c_int,
    dummy5: c_int,
    dummy6: c_int,
    dummy7: c_int,
    dummy8: c_int,
    dummy9: c_int,
    dummy10: c_int,
    dummy11: c_int,
    pad1: c_int,
    pad2: *mut c_void,
    pad3: *mut c_void,
}

impl Default for DBusMessageIter {
    fn default() -> Self {
        Self {
            dummy1: ptr::null_mut(),
            dummy2: ptr::null_mut(),
            dummy3: 0,
            dummy4: 0,
            dummy5: 0,
            dummy6: 0,
            dummy7: 0,
            dummy8: 0,
            dummy9: 0,
            dummy10: 0,
            dummy11: 0,
            pad1: 0,
            pad2: ptr::null_mut(),
            pad3: ptr::null_mut(),
        }
    }
}

#[link(name = "dbus-1")]
unsafe extern "C" {
    pub fn dbus_error_init(error: *mut DBusError);
    pub fn dbus_error_free(error: *mut DBusError);
    pub fn dbus_error_is_set(error: *const DBusError) -> DBusBool;

    pub fn dbus_bus_get_private(bus_type: c_int, error: *mut DBusError) -> *mut DBusConnection;
    pub fn dbus_bus_request_name(
        conn: *mut DBusConnection,
        name: *const c_char,
        flags: c_uint,
        error: *mut DBusError,
    ) -> c_int;
    pub fn dbus_bus_add_match(
        conn: *mut DBusConnection,
        rule: *const c_char,
        error: *mut DBusError,
    );

    pub fn dbus_connection_close(conn: *mut DBusConnection);
    pub fn dbus_connection_unref(conn: *mut DBusConnection);
    pub fn dbus_connection_set_exit_on_disconnect(
        conn: *mut DBusConnection,
        exit_on_disconnect: DBusBool,
    );
    pub fn dbus_connection_get_unix_fd(conn: *mut DBusConnection, fd: *mut c_int) -> DBusBool;
    pub fn dbus_connection_read_write(conn: *mut DBusConnection, timeout_ms: c_int) -> DBusBool;
    pub fn dbus_connection_pop_message(conn: *mut DBusConnection) -> *mut DBusMessage;
    pub fn dbus_connection_send(
        conn: *mut DBusConnection,
        msg: *mut DBusMessage,
        serial: *mut u32,
    ) -> DBusBool;
    pub fn dbus_connection_flush(conn: *mut DBusConnection);
    pub fn dbus_connection_send_with_reply_and_block(
        conn: *mut DBusConnection,
        msg: *mut DBusMessage,
        timeout_ms: c_int,
        error: *mut DBusError,
    ) -> *mut DBusMessage;

    pub fn dbus_message_new_method_call(
        dest: *const c_char,
        path: *const c_char,
        iface: *const c_char,
        method: *const c_char,
    ) -> *mut DBusMessage;
    pub fn dbus_message_new_method_return(method_call: *mut DBusMessage) -> *mut DBusMessage;
    pub fn dbus_message_new_error(
        reply_to: *mut DBusMessage,
        error_name: *const c_char,
        error_message: *const c_char,
    ) -> *mut DBusMessage;
    pub fn dbus_message_new_signal(
        path: *const c_char,
        iface: *const c_char,
        name: *const c_char,
    ) -> *mut DBusMessage;
    pub fn dbus_message_unref(msg: *mut DBusMessage);

    pub fn dbus_message_get_type(msg: *mut DBusMessage) -> c_int;
    pub fn dbus_message_get_path(msg: *mut DBusMessage) -> *const c_char;
    pub fn dbus_message_get_interface(msg: *mut DBusMessage) -> *const c_char;
    pub fn dbus_message_get_member(msg: *mut DBusMessage) -> *const c_char;

    pub fn dbus_message_iter_init(msg: *mut DBusMessage, iter: *mut DBusMessageIter) -> DBusBool;
    pub fn dbus_message_iter_init_append(msg: *mut DBusMessage, iter: *mut DBusMessageIter);
    pub fn dbus_message_iter_get_arg_type(iter: *mut DBusMessageIter) -> c_int;
    pub fn dbus_message_iter_next(iter: *mut DBusMessageIter) -> DBusBool;
    pub fn dbus_message_iter_recurse(iter: *mut DBusMessageIter, sub: *mut DBusMessageIter);
    pub fn dbus_message_iter_get_basic(iter: *mut DBusMessageIter, value: *mut c_void);
    pub fn dbus_message_iter_get_fixed_array(
        iter: *mut DBusMessageIter,
        value: *mut c_void,
        n_elements: *mut c_int,
    );

    pub fn dbus_message_iter_append_basic(
        iter: *mut DBusMessageIter,
        arg_type: c_int,
        value: *const c_void,
    ) -> DBusBool;
    pub fn dbus_message_iter_append_fixed_array(
        iter: *mut DBusMessageIter,
        element_type: c_int,
        value: *const c_void,
        n_elements: c_int,
    ) -> DBusBool;
    pub fn dbus_message_iter_open_container(
        iter: *mut DBusMessageIter,
        container_type: c_int,
        contained_signature: *const c_char,
        sub: *mut DBusMessageIter,
    ) -> DBusBool;
    pub fn dbus_message_iter_close_container(
        iter: *mut DBusMessageIter,
        sub: *mut DBusMessageIter,
    ) -> DBusBool;
}

pub struct Conn(*mut DBusConnection);

impl Conn {
    pub fn open(bus_type: c_int) -> Option<Self> {
        let mut err = DBusError::default();
        unsafe {
            dbus_error_init(&mut err);
            let raw = dbus_bus_get_private(bus_type, &mut err);
            if dbus_error_is_set(&err) != 0 || raw.is_null() {
                dbus_error_free(&mut err);
                if !raw.is_null() {
                    dbus_connection_close(raw);
                    dbus_connection_unref(raw);
                }
                return None;
            }
            dbus_connection_set_exit_on_disconnect(raw, 0);
            Some(Self(raw))
        }
    }

    pub fn as_raw(&self) -> *mut DBusConnection {
        self.0
    }

    pub fn unix_fd(&self) -> Option<c_int> {
        let mut fd: c_int = -1;
        let ok = unsafe { dbus_connection_get_unix_fd(self.0, &mut fd) };
        if ok != 0 && fd >= 0 { Some(fd) } else { None }
    }

    pub fn request_name(&self, name: &CStr) -> bool {
        let mut err = DBusError::default();
        unsafe {
            dbus_error_init(&mut err);
            let reply = dbus_bus_request_name(
                self.0,
                name.as_ptr(),
                DBUS_NAME_FLAG_REPLACE_EXISTING | DBUS_NAME_FLAG_DO_NOT_QUEUE,
                &mut err,
            );
            let had_err = dbus_error_is_set(&err) != 0;
            dbus_error_free(&mut err);
            !had_err && reply == DBUS_REQUEST_NAME_REPLY_PRIMARY_OWNER
        }
    }

    pub fn add_match(&self, rule: &CStr) -> bool {
        let mut err = DBusError::default();
        unsafe {
            dbus_error_init(&mut err);
            dbus_bus_add_match(self.0, rule.as_ptr(), &mut err);
            let ok = dbus_error_is_set(&err) == 0;
            dbus_error_free(&mut err);
            dbus_connection_flush(self.0);
            ok
        }
    }

    pub fn read_write(&self, timeout_ms: c_int) -> bool {
        unsafe { dbus_connection_read_write(self.0, timeout_ms) != 0 }
    }

    pub fn pop_message(&self) -> Option<Msg> {
        let raw = unsafe { dbus_connection_pop_message(self.0) };
        if raw.is_null() { None } else { Some(Msg(raw)) }
    }

    pub fn send(&self, msg: &Msg) {
        unsafe {
            let _ = dbus_connection_send(self.0, msg.0, ptr::null_mut());
            dbus_connection_flush(self.0);
        }
    }

    pub fn call(&self, msg: &Msg, timeout_ms: c_int) -> Option<Msg> {
        let mut err = DBusError::default();
        unsafe {
            dbus_error_init(&mut err);
            let reply = dbus_connection_send_with_reply_and_block(self.0, msg.0, timeout_ms, &mut err);
            let had_err = dbus_error_is_set(&err) != 0;
            dbus_error_free(&mut err);
            if had_err || reply.is_null() {
                if !reply.is_null() {
                    dbus_message_unref(reply);
                }
                None
            } else {
                Some(Msg(reply))
            }
        }
    }
}

impl Drop for Conn {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                dbus_connection_close(self.0);
                dbus_connection_unref(self.0);
            }
        }
    }
}

pub struct Msg(*mut DBusMessage);

impl Msg {
    pub fn method_call(dest: &CStr, path: &CStr, iface: &CStr, method: &CStr) -> Option<Self> {
        let raw = unsafe {
            dbus_message_new_method_call(dest.as_ptr(), path.as_ptr(), iface.as_ptr(), method.as_ptr())
        };
        if raw.is_null() { None } else { Some(Self(raw)) }
    }

    pub fn method_return(&self) -> Option<Self> {
        let raw = unsafe { dbus_message_new_method_return(self.0) };
        if raw.is_null() { None } else { Some(Self(raw)) }
    }

    pub fn error_reply(&self, name: &CStr, message: &CStr) -> Option<Self> {
        let raw = unsafe { dbus_message_new_error(self.0, name.as_ptr(), message.as_ptr()) };
        if raw.is_null() { None } else { Some(Self(raw)) }
    }

    pub fn signal(path: &CStr, iface: &CStr, name: &CStr) -> Option<Self> {
        let raw = unsafe { dbus_message_new_signal(path.as_ptr(), iface.as_ptr(), name.as_ptr()) };
        if raw.is_null() { None } else { Some(Self(raw)) }
    }

    pub fn as_raw(&self) -> *mut DBusMessage {
        self.0
    }

    pub fn msg_type(&self) -> c_int {
        unsafe { dbus_message_get_type(self.0) }
    }

    pub fn path(&self) -> Option<&str> {
        unsafe { cstr_to_str(dbus_message_get_path(self.0)) }
    }

    pub fn interface(&self) -> Option<&str> {
        unsafe { cstr_to_str(dbus_message_get_interface(self.0)) }
    }

    pub fn member(&self) -> Option<&str> {
        unsafe { cstr_to_str(dbus_message_get_member(self.0)) }
    }

    pub fn init_read(&self) -> Option<DBusMessageIter> {
        let mut iter = DBusMessageIter::default();
        if unsafe { dbus_message_iter_init(self.0, &mut iter) } != 0 {
            Some(iter)
        } else {
            None
        }
    }

    pub fn init_append(&self) -> DBusMessageIter {
        let mut iter = DBusMessageIter::default();
        unsafe { dbus_message_iter_init_append(self.0, &mut iter) };
        iter
    }
}

impl Drop for Msg {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { dbus_message_unref(self.0) };
        }
    }
}

pub unsafe fn cstr_to_str<'a>(ptr: *const c_char) -> Option<&'a str> {
    if ptr.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(ptr) }.to_str().ok()
}

pub fn iter_arg_type(iter: &mut DBusMessageIter) -> c_int {
    unsafe { dbus_message_iter_get_arg_type(iter) }
}

pub fn iter_next(iter: &mut DBusMessageIter) -> bool {
    unsafe { dbus_message_iter_next(iter) != 0 }
}

pub fn iter_recurse(iter: &mut DBusMessageIter) -> DBusMessageIter {
    let mut sub = DBusMessageIter::default();
    unsafe { dbus_message_iter_recurse(iter, &mut sub) };
    sub
}

pub fn iter_get_str<'a>(iter: &mut DBusMessageIter) -> Option<&'a str> {
    let mut ptr: *const c_char = ptr::null();
    unsafe {
        dbus_message_iter_get_basic(iter, (&mut ptr as *mut *const c_char).cast::<c_void>());
        cstr_to_str(ptr)
    }
}

pub fn iter_get_i32(iter: &mut DBusMessageIter) -> i32 {
    let mut v: i32 = 0;
    unsafe { dbus_message_iter_get_basic(iter, (&mut v as *mut i32).cast::<c_void>()) };
    v
}

pub fn iter_get_bytes<'a>(iter: &mut DBusMessageIter) -> &'a [u8] {
    let mut ptr: *const u8 = ptr::null();
    let mut len: c_int = 0;
    unsafe {
        dbus_message_iter_get_fixed_array(
            iter,
            (&mut ptr as *mut *const u8).cast::<c_void>(),
            &mut len,
        );
        if ptr.is_null() || len <= 0 {
            &[]
        } else {
            core::slice::from_raw_parts(ptr, len as usize)
        }
    }
}

pub fn append_cstr(iter: &mut DBusMessageIter, arg_type: c_int, s: &CStr) {
    let p = s.as_ptr();
    unsafe {
        let _ = dbus_message_iter_append_basic(
            iter,
            arg_type,
            (&p as *const *const c_char).cast::<c_void>(),
        );
    }
}

pub fn append_str(iter: &mut DBusMessageIter, s: &str) {
    if let Ok(cs) = CString::new(s) {
        append_cstr(iter, DBUS_TYPE_STRING, &cs);
    }
}

pub fn append_object_path(iter: &mut DBusMessageIter, path: &CStr) {
    append_cstr(iter, DBUS_TYPE_OBJECT_PATH, path);
}

pub fn append_bool(iter: &mut DBusMessageIter, v: bool) {
    let b: DBusBool = if v { 1 } else { 0 };
    unsafe {
        let _ = dbus_message_iter_append_basic(
            iter,
            DBUS_TYPE_BOOLEAN,
            (&b as *const DBusBool).cast::<c_void>(),
        );
    }
}

pub fn append_i32(iter: &mut DBusMessageIter, v: i32) {
    unsafe {
        let _ = dbus_message_iter_append_basic(
            iter,
            DBUS_TYPE_INT32,
            (&v as *const i32).cast::<c_void>(),
        );
    }
}

pub fn append_u32(iter: &mut DBusMessageIter, v: u32) {
    unsafe {
        let _ = dbus_message_iter_append_basic(
            iter,
            DBUS_TYPE_UINT32,
            (&v as *const u32).cast::<c_void>(),
        );
    }
}

pub fn append_bytes(iter: &mut DBusMessageIter, bytes: &[u8]) {
    let ptr = bytes.as_ptr();
    unsafe {
        let _ = dbus_message_iter_append_fixed_array(
            iter,
            DBUS_TYPE_BYTE,
            (&ptr as *const *const u8).cast::<c_void>(),
            bytes.len() as c_int,
        );
    }
}

pub fn open_container(
    iter: &mut DBusMessageIter,
    container_type: c_int,
    sig: Option<&CStr>,
) -> DBusMessageIter {
    let mut sub = DBusMessageIter::default();
    let sig_ptr = sig.map_or(ptr::null(), CStr::as_ptr);
    unsafe {
        let _ = dbus_message_iter_open_container(iter, container_type, sig_ptr, &mut sub);
    }
    sub
}

pub fn close_container(iter: &mut DBusMessageIter, sub: &mut DBusMessageIter) {
    unsafe {
        let _ = dbus_message_iter_close_container(iter, sub);
    }
}

pub fn append_dict_entry_variant_str(dict: &mut DBusMessageIter, key: &CStr, val: &str) {
    let mut entry = open_container(dict, DBUS_TYPE_DICT_ENTRY, None);
    append_cstr(&mut entry, DBUS_TYPE_STRING, key);
    let mut var = open_container(&mut entry, DBUS_TYPE_VARIANT, Some(c"s"));
    append_str(&mut var, val);
    close_container(&mut entry, &mut var);
    close_container(dict, &mut entry);
}

pub fn append_dict_entry_variant_bool(dict: &mut DBusMessageIter, key: &CStr, val: bool) {
    let mut entry = open_container(dict, DBUS_TYPE_DICT_ENTRY, None);
    append_cstr(&mut entry, DBUS_TYPE_STRING, key);
    let mut var = open_container(&mut entry, DBUS_TYPE_VARIANT, Some(c"b"));
    append_bool(&mut var, val);
    close_container(&mut entry, &mut var);
    close_container(dict, &mut entry);
}

pub fn append_dict_entry_variant_i32(dict: &mut DBusMessageIter, key: &CStr, val: i32) {
    let mut entry = open_container(dict, DBUS_TYPE_DICT_ENTRY, None);
    append_cstr(&mut entry, DBUS_TYPE_STRING, key);
    let mut var = open_container(&mut entry, DBUS_TYPE_VARIANT, Some(c"i"));
    append_i32(&mut var, val);
    close_container(&mut entry, &mut var);
    close_container(dict, &mut entry);
}
