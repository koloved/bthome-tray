//! Dynamic 32-bit ARGB tray icon renderer using Win32 GDI (`CreateDIBSection` + `CreateIconIndirect`).

use core::ffi::c_void;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS,
    DeleteObject, GetDC, HBITMAP, HGDIOBJ, ReleaseDC,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, DestroyIcon, GetSystemMetrics, HICON, ICONINFO, SM_CXSMICON, SM_CYSMICON,
};

use crate::font::render_text_to_pixels;

struct GdiBitmap(HBITMAP);

impl Drop for GdiBitmap {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(self.0.0));
            }
        }
    }
}

/// Returns the system small-icon dimensions `(width, height)` for the current DPI.
pub fn small_icon_size() -> (i32, i32) {
    let w = unsafe { GetSystemMetrics(SM_CXSMICON) }.clamp(16, 64);
    let h = unsafe { GetSystemMetrics(SM_CYSMICON) }.clamp(16, 64);
    (w, h)
}

/// Renders `text` (e.g. `"24"`, `"-5"`, `"--"`) into a 32-bit ARGB `HICON`.
///
/// The caller owns the returned `HICON` and must destroy it with `DestroyIcon`.
pub fn render_temp_icon(text: &str, light_taskbar: bool) -> Option<HICON> {
    let (w, h) = small_icon_size();
    let fg_argb: u32 = if light_taskbar {
        0xFF14_1414
    } else {
        0xFFFF_FFFF
    };

    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            // Negative height creates a top-down DIB so row 0 is the top edge.
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let hdc = unsafe { GetDC(None) };
    let mut bits_ptr: *mut c_void = core::ptr::null_mut();
    let color_bmp_res = unsafe {
        CreateDIBSection(
            Some(hdc),
            &bmi,
            DIB_RGB_COLORS,
            &mut bits_ptr,
            None,
            0,
        )
    };
    unsafe {
        let _ = ReleaseDC(None, hdc);
    }

    let color_bmp = color_bmp_res.ok()?;
    let _color_guard = GdiBitmap(color_bmp);
    if bits_ptr.is_null() {
        return None;
    }

    let pixel_count = (w as usize) * (h as usize);
    let pixels = unsafe { core::slice::from_raw_parts_mut(bits_ptr as *mut u32, pixel_count) };
    if !render_text_to_pixels(text, w, h, fg_argb, pixels) {
        return None;
    }

    // 1bpp monochrome AND mask (all zeros; alpha channel in hbmColor controls transparency).
    let mask_stride = (((w + 15) / 16) * 2) as usize;
    let mask_bytes = mask_stride * (h as usize);
    let mask_buf = [0u8; 512];
    let mask_ptr = if mask_bytes <= mask_buf.len() {
        Some(mask_buf.as_ptr() as *const c_void)
    } else {
        None
    };
    let mask_bmp = unsafe { CreateBitmap(w, h, 1, 1, mask_ptr) };
    if mask_bmp.is_invalid() {
        return None;
    }
    let _mask_guard = GdiBitmap(mask_bmp);

    let icon_info = ICONINFO {
        fIcon: true.into(),
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: mask_bmp,
        hbmColor: color_bmp,
    };

    unsafe { CreateIconIndirect(&icon_info) }.ok()
}

pub fn destroy_icon(icon: HICON) {
    if !icon.is_invalid() {
        unsafe {
            let _ = DestroyIcon(icon);
        }
    }
}
