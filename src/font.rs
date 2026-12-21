//! Shared pixel-font rasterizer for both Windows (`HICON`) and Linux (SNI `IconPixmap`).

pub struct Glyph<const H: usize> {
    pub width: i32,
    pub rows: [u8; H],
}

/// Bold 7x16 pixel font (2px strokes) designed to fill 16x16 and 32x32 tray icons edge-to-edge.
pub const fn glyph_bold_7x16(ch: u8) -> Glyph<16> {
    match ch {
        b'0' => Glyph {
            width: 7,
            rows: [
                0b0111110, 0b1111111, 0b1100011, 0b1100011, 0b1100011, 0b1100011, 0b1100011,
                0b1100011, 0b1100011, 0b1100011, 0b1100011, 0b1100011, 0b1100011, 0b1100011,
                0b1111111, 0b0111110,
            ],
        },
        b'1' => Glyph {
            width: 7,
            rows: [
                0b0001100, 0b0011100, 0b0111100, 0b1101100, 0b0001100, 0b0001100, 0b0001100,
                0b0001100, 0b0001100, 0b0001100, 0b0001100, 0b0001100, 0b0001100, 0b0001100,
                0b1111111, 0b1111111,
            ],
        },
        b'2' => Glyph {
            width: 7,
            rows: [
                0b0111110, 0b1111111, 0b1100011, 0b0000011, 0b0000011, 0b0000011, 0b0000110,
                0b0001100, 0b0011000, 0b0110000, 0b1100000, 0b1100000, 0b1100000, 0b1100000,
                0b1111111, 0b1111111,
            ],
        },
        b'3' => Glyph {
            width: 7,
            rows: [
                0b0111110, 0b1111111, 0b1100011, 0b0000011, 0b0000011, 0b0000011, 0b0000011,
                0b0011110, 0b0011110, 0b0000011, 0b0000011, 0b0000011, 0b0000011, 0b1100011,
                0b1111111, 0b0111110,
            ],
        },
        b'4' => Glyph {
            width: 7,
            rows: [
                0b0000110, 0b0001110, 0b0011110, 0b0110110, 0b1100110, 0b1100110, 0b1100110,
                0b1100110, 0b1111111, 0b1111111, 0b0000110, 0b0000110, 0b0000110, 0b0000110,
                0b0000110, 0b0000110,
            ],
        },
        b'5' => Glyph {
            width: 7,
            rows: [
                0b1111111, 0b1111111, 0b1100000, 0b1100000, 0b1100000, 0b1100000, 0b1111110,
                0b1111111, 0b0000011, 0b0000011, 0b0000011, 0b0000011, 0b0000011, 0b1100011,
                0b1111111, 0b0111110,
            ],
        },
        b'6' => Glyph {
            width: 7,
            rows: [
                0b0111110, 0b1111111, 0b1100011, 0b1100000, 0b1100000, 0b1100000, 0b1111110,
                0b1111111, 0b1100011, 0b1100011, 0b1100011, 0b1100011, 0b1100011, 0b1100011,
                0b1111111, 0b0111110,
            ],
        },
        b'7' => Glyph {
            width: 7,
            rows: [
                0b1111111, 0b1111111, 0b0000011, 0b0000011, 0b0000110, 0b0000110, 0b0001100,
                0b0001100, 0b0011000, 0b0011000, 0b0011000, 0b0011000, 0b0011000, 0b0011000,
                0b0011000, 0b0011000,
            ],
        },
        b'8' => Glyph {
            width: 7,
            rows: [
                0b0111110, 0b1111111, 0b1100011, 0b1100011, 0b1100011, 0b1100011, 0b1100011,
                0b0111110, 0b0111110, 0b1100011, 0b1100011, 0b1100011, 0b1100011, 0b1100011,
                0b1111111, 0b0111110,
            ],
        },
        b'9' => Glyph {
            width: 7,
            rows: [
                0b0111110, 0b1111111, 0b1100011, 0b1100011, 0b1100011, 0b1100011, 0b1100011,
                0b1111111, 0b0111111, 0b0000011, 0b0000011, 0b0000011, 0b0000011, 0b1100011,
                0b1111111, 0b0111110,
            ],
        },
        b'-' => Glyph {
            width: 5,
            rows: [0, 0, 0, 0, 0, 0, 0, 0b11111, 0b11111, 0, 0, 0, 0, 0, 0, 0],
        },
        _ => Glyph {
            width: 5,
            rows: [0; 16],
        },
    }
}

/// Compact 5x12 pixel font for 3-character strings (`-12`) and 150% DPI (`24x24` @ 2x).
pub const fn glyph_compact_5x12(ch: u8) -> Glyph<12> {
    match ch {
        b'0' => Glyph {
            width: 5,
            rows: [
                0b01110, 0b10001, 0b10001, 0b10011, 0b10101, 0b10101, 0b11001, 0b10001, 0b10001,
                0b10001, 0b10001, 0b01110,
            ],
        },
        b'1' => Glyph {
            width: 5,
            rows: [
                0b00100, 0b01100, 0b10100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
                0b00100, 0b00100, 0b11111,
            ],
        },
        b'2' => Glyph {
            width: 5,
            rows: [
                0b01110, 0b10001, 0b00001, 0b00001, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000,
                0b10000, 0b10000, 0b11111,
            ],
        },
        b'3' => Glyph {
            width: 5,
            rows: [
                0b01110, 0b10001, 0b00001, 0b00001, 0b00001, 0b00110, 0b00001, 0b00001, 0b00001,
                0b00001, 0b10001, 0b01110,
            ],
        },
        b'4' => Glyph {
            width: 5,
            rows: [
                0b00010, 0b00110, 0b01010, 0b10010, 0b10010, 0b10010, 0b11111, 0b00010, 0b00010,
                0b00010, 0b00010, 0b00010,
            ],
        },
        b'5' => Glyph {
            width: 5,
            rows: [
                0b11111, 0b10000, 0b10000, 0b10000, 0b11110, 0b00001, 0b00001, 0b00001, 0b00001,
                0b00001, 0b10001, 0b01110,
            ],
        },
        b'6' => Glyph {
            width: 5,
            rows: [
                0b01110, 0b10001, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b10001,
                0b10001, 0b10001, 0b01110,
            ],
        },
        b'7' => Glyph {
            width: 5,
            rows: [
                0b11111, 0b00001, 0b00001, 0b00010, 0b00010, 0b00100, 0b00100, 0b01000, 0b01000,
                0b01000, 0b01000, 0b01000,
            ],
        },
        b'8' => Glyph {
            width: 5,
            rows: [
                0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b10001,
                0b10001, 0b10001, 0b01110,
            ],
        },
        b'9' => Glyph {
            width: 5,
            rows: [
                0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b00001,
                0b00001, 0b10001, 0b01110,
            ],
        },
        b'-' => Glyph {
            width: 3,
            rows: [0, 0, 0, 0, 0, 0b111, 0b111, 0, 0, 0, 0, 0],
        },
        _ => Glyph {
            width: 3,
            rows: [0; 12],
        },
    }
}

fn measure_bold(bytes: &[u8], gap: i32) -> i32 {
    let mut w = 0i32;
    for (idx, &ch) in bytes.iter().enumerate() {
        if idx > 0 {
            w += gap;
        }
        w += glyph_bold_7x16(ch).width;
    }
    w
}

fn measure_compact(bytes: &[u8], gap: i32) -> i32 {
    let mut w = 0i32;
    for (idx, &ch) in bytes.iter().enumerate() {
        if idx > 0 {
            w += gap;
        }
        w += glyph_compact_5x12(ch).width;
    }
    w
}

struct Canvas<'a> {
    pixels: &'a mut [u32],
    w: i32,
    h: i32,
    fg_pixel: u32,
}

impl<'a> Canvas<'a> {
    fn blit_glyph<const H: usize>(
        &mut self,
        g: Glyph<H>,
        cursor_x: i32,
        start_y: i32,
        scale: i32,
    ) {
        for (row_idx, &row_bits) in g.rows.iter().enumerate() {
            for col in 0..g.width {
                let bit_pos = g.width - 1 - col;
                if (row_bits >> bit_pos) & 1 != 0 {
                    for sy in 0..scale {
                        let py = start_y + (row_idx as i32) * scale + sy;
                        if py < 0 || py >= self.h {
                            continue;
                        }
                        for sx in 0..scale {
                            let px = cursor_x + col * scale + sx;
                            if px >= 0 && px < self.w {
                                self.pixels[(py as usize) * (self.w as usize) + (px as usize)] =
                                    self.fg_pixel;
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Renders `text` centered at the largest crisp integer scale into `pixels` (`w * h`).
/// Caller chooses the pixel encoding (e.g. `0xAARRGGBB` for Win32 DIB or big-endian ARGB32 for SNI).
pub fn render_text_to_pixels(text: &str, w: i32, h: i32, fg_pixel: u32, pixels: &mut [u32]) -> bool {
    let bytes = text.as_bytes();
    if bytes.is_empty() || w <= 0 || h <= 0 {
        return false;
    }
    let expected = (w as usize) * (h as usize);
    if pixels.len() < expected {
        return false;
    }
    pixels[..expected].fill(0x0000_0000);

    let bold_gap = 2;
    let bold_base_w = measure_bold(bytes, bold_gap);
    let bold_scale = if bold_base_w <= w && 16 <= h {
        (w / bold_base_w).min(h / 16)
    } else {
        0
    };

    let compact_gap = 1;
    let compact_base_w = measure_compact(bytes, compact_gap);
    let compact_scale = if compact_base_w <= w && 12 <= h {
        (w / compact_base_w).min(h / 12)
    } else {
        0
    };

    let use_bold = bold_scale >= 1 && (bold_scale * 16 >= compact_scale * 12);
    let mut canvas = Canvas {
        pixels: &mut pixels[..expected],
        w,
        h,
        fg_pixel,
    };

    if use_bold {
        let draw_w = bold_base_w * bold_scale;
        let draw_h = 16 * bold_scale;
        let mut cursor_x = (w - draw_w) / 2;
        let start_y = (h - draw_h) / 2;
        for (idx, &ch) in bytes.iter().enumerate() {
            if idx > 0 {
                cursor_x += bold_gap * bold_scale;
            }
            let g = glyph_bold_7x16(ch);
            let gw = g.width;
            canvas.blit_glyph(g, cursor_x, start_y, bold_scale);
            cursor_x += gw * bold_scale;
        }
    } else {
        let scale = compact_scale.max(1);
        let draw_w = compact_base_w * scale;
        let draw_h = 12 * scale;
        let mut cursor_x = (w - draw_w) / 2;
        let start_y = (h - draw_h) / 2;
        for (idx, &ch) in bytes.iter().enumerate() {
            if idx > 0 {
                cursor_x += compact_gap * scale;
            }
            let g = glyph_compact_5x12(ch);
            let gw = g.width;
            canvas.blit_glyph(g, cursor_x, start_y, scale);
            cursor_x += gw * scale;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_non_empty_pixels_for_digits_and_dashes() {
        let mut pixels = [0u32; 16 * 16];
        assert!(render_text_to_pixels("24", 16, 16, 0xFFFF_FFFF, &mut pixels));
        assert!(pixels.iter().any(|&p| p != 0));

        assert!(render_text_to_pixels("-5", 16, 16, 0xFFFF_FFFF, &mut pixels));
        assert!(pixels.iter().any(|&p| p != 0));

        assert!(render_text_to_pixels("--", 16, 16, 0xFFFF_FFFF, &mut pixels));
        assert!(pixels.iter().any(|&p| p != 0));

        let mut pixels32 = [0u32; 32 * 32];
        assert!(render_text_to_pixels("-12", 32, 32, 0xFFFF_FFFF, &mut pixels32));
        assert!(pixels32.iter().any(|&p| p != 0));
    }
}
