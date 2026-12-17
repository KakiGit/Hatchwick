use crossterm::style::Color;

use super::Canvas;

/// A 24-bit color used only while composing pixel-art scenes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub const fn hex(value: u32) -> Self {
        Self {
            r: ((value >> 16) & 0xff) as u8,
            g: ((value >> 8) & 0xff) as u8,
            b: (value & 0xff) as u8,
        }
    }

    pub fn lerp(self, other: Self, amount: f64) -> Self {
        let t = amount.clamp(0.0, 1.0);
        let mix = |a: u8, b: u8| -> u8 {
            (f64::from(a) + (f64::from(b) - f64::from(a)) * t).round() as u8
        };
        Self {
            r: mix(self.r, other.r),
            g: mix(self.g, other.g),
            b: mix(self.b, other.b),
        }
    }

    pub fn shade(self, factor: f64) -> Self {
        let scale =
            |value: u8| -> u8 { (f64::from(value) * factor).clamp(0.0, 255.0).round() as u8 };
        Self {
            r: scale(self.r),
            g: scale(self.g),
            b: scale(self.b),
        }
    }

    pub fn luminance(self) -> f64 {
        (0.2126 * f64::from(self.r) + 0.7152 * f64::from(self.g) + 0.0722 * f64::from(self.b))
            / 255.0
    }

    pub fn color(self) -> Color {
        Color::Rgb {
            r: self.r,
            g: self.g,
            b: self.b,
        }
    }
}

/// Deterministic integer hash for scattering stars and flowers.
pub(crate) fn hash2(x: i32, y: i32) -> u32 {
    let mut value = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    value ^= value >> 16;
    value = value.wrapping_mul(0x7FEB_352D);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846C_A68B);
    value ^ (value >> 16)
}

/// A grid of RGB pixels. One terminal cell holds two vertical pixels, so scene
/// heights are always even and the same number of terminal rows.
#[derive(Debug, Clone)]
pub(crate) struct PixelCanvas {
    width: i32,
    height: i32,
    pixels: Vec<Rgb>,
}

impl PixelCanvas {
    pub fn new(width: i32, height: i32, fill: Rgb) -> Self {
        let width = width.max(0);
        let height = height.max(0);
        Self {
            width,
            height,
            pixels: vec![fill; (width as usize) * (height as usize)],
        }
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        self.index(x, y).map(|idx| self.pixels[idx])
    }

    pub fn set(&mut self, x: i32, y: i32, color: Rgb) {
        if let Some(idx) = self.index(x, y) {
            self.pixels[idx] = color;
        }
    }

    pub fn blend(&mut self, x: i32, y: i32, color: Rgb, amount: f64) {
        let Some(idx) = self.index(x, y) else {
            return;
        };
        self.pixels[idx] = self.pixels[idx].lerp(color, amount);
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: Rgb) {
        for row in y..y + height {
            for col in x..x + width {
                self.set(col, row, color);
            }
        }
    }

    pub fn blend_rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: Rgb, amount: f64) {
        for row in y..y + height {
            for col in x..x + width {
                self.blend(col, row, color, amount);
            }
        }
    }

    pub fn circle_blend(&mut self, cx: i32, cy: i32, radius: i32, color: Rgb, amount: f64) {
        let radius_sq = radius * radius;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx * dx + dy * dy <= radius_sq {
                    self.blend(cx + dx, cy + dy, color, amount);
                }
            }
        }
    }

    pub fn ellipse_blend(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, color: Rgb, amount: f64) {
        if rx <= 0 || ry <= 0 {
            return;
        }
        for dy in -ry..=ry {
            for dx in -rx..=rx {
                let nx = f64::from(dx) / f64::from(rx);
                let ny = f64::from(dy) / f64::from(ry);
                if nx * nx + ny * ny <= 1.0 {
                    self.blend(cx + dx, cy + dy, color, amount);
                }
            }
        }
    }

    /// A four-point twinkle. `size` is the arm length in pixels.
    pub fn sparkle(&mut self, cx: i32, cy: i32, color: Rgb, size: i32, amount: f64) {
        for offset in -size..=size {
            let falloff = 1.0 - f64::from(offset.abs()) / f64::from(size + 1);
            self.blend(cx + offset, cy, color, amount * falloff);
            self.blend(cx, cy + offset, color, amount * falloff);
        }
    }

    /// Convert to half-block characters. Only cells inside the destination
    /// canvas are written.
    pub fn blit(&self, canvas: &mut Canvas, ox: i32, oy: i32) {
        let rows = (self.height + 1) / 2;
        for cell_y in 0..rows {
            for x in 0..self.width {
                let top = self.get(x, cell_y * 2).unwrap_or(Rgb::new(0, 0, 0));
                let bottom = self.get(x, cell_y * 2 + 1).unwrap_or(top);
                canvas.paint(ox + x, oy + cell_y, '▀', top.color(), bottom.color(), false);
            }
        }
    }

    /// Monochrome fallback for `NO_COLOR`: quantize each cell's brightness to a
    /// small ASCII ramp so shapes, writing, and motion remain readable.
    pub fn blit_mono(&self, canvas: &mut Canvas, ox: i32, oy: i32) {
        const RAMP: [char; 8] = [' ', ' ', '.', ':', '+', '*', '#', '@'];
        let rows = (self.height + 1) / 2;
        for cell_y in 0..rows {
            for x in 0..self.width {
                let top = self.get(x, cell_y * 2).unwrap_or(Rgb::new(0, 0, 0));
                let bottom = self.get(x, cell_y * 2 + 1).unwrap_or(top);
                let brightness = (top.luminance() + bottom.luminance()) * 0.5;
                let index = ((brightness - 0.2).max(0.0) / 0.8 * 7.0).round() as usize;
                canvas.put(
                    ox + x,
                    oy + cell_y,
                    RAMP[index.min(RAMP.len() - 1)],
                    Color::Reset,
                );
            }
        }
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return None;
        }
        Some((y * self.width + x) as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_blending_stays_in_range() {
        let a = Rgb::hex(0x102030);
        let b = Rgb::hex(0xF0E0D0);
        let mid = a.lerp(b, 0.5);
        assert_eq!(mid, Rgb::new(0x80, 0x80, 0x80));
        assert_eq!(a.lerp(b, 5.0), b);
        assert_eq!(Rgb::new(200, 100, 50).shade(0.5), Rgb::new(100, 50, 25));
    }

    #[test]
    fn pixels_are_clipped_to_the_canvas() {
        let mut pixels = PixelCanvas::new(4, 4, Rgb::new(0, 0, 0));
        pixels.fill_rect(-2, 3, 10, 10, Rgb::new(255, 255, 255));
        assert_eq!(pixels.get(0, 3), Some(Rgb::new(255, 255, 255)));
        assert_eq!(pixels.get(0, 2), Some(Rgb::new(0, 0, 0)));
        assert_eq!(pixels.get(10, 10), None);
    }

    #[test]
    fn blit_packs_two_pixels_per_cell() {
        let mut pixels = PixelCanvas::new(2, 2, Rgb::new(0, 0, 0));
        pixels.set(0, 0, Rgb::new(255, 0, 0));
        pixels.set(0, 1, Rgb::new(0, 0, 255));
        let mut canvas = Canvas::new(2, 1);
        pixels.blit(&mut canvas, 0, 0);
        let cell = canvas.get(0, 0).unwrap();
        assert_eq!(cell.ch, '▀');
        assert_eq!(cell.fg, Color::Rgb { r: 255, g: 0, b: 0 });
        assert_eq!(cell.bg, Color::Rgb { r: 0, g: 0, b: 255 });
    }

    #[test]
    fn deterministic_hash_is_stable() {
        assert_eq!(hash2(4, 9), hash2(4, 9));
        assert_ne!(hash2(4, 9), hash2(9, 4));
    }
}
