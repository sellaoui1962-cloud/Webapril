use crate::{Bitmap, Command, Fonts};
use awv_css::Color;
use awv_layout::Rect;
use std::io::Write;

const MAX_WIDTH: u32 = 4096;
const MAX_HEIGHT: u32 = 8192;

/// An opaque RGBA image.
pub struct Canvas {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl Canvas {
    /// A white canvas. Dimensions are clamped to 1..=4096 by 1..=8192.
    pub fn new(width: u32, height: u32) -> Canvas {
        let width = width.clamp(1, MAX_WIDTH);
        let height = height.clamp(1, MAX_HEIGHT);
        Canvas {
            width,
            height,
            pixels: vec![255; width as usize * height as usize * 4],
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// RGBA bytes, row by row.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub fn pixel(&self, x: u32, y: u32) -> Option<Color> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let i = (y as usize * self.width as usize + x as usize) * 4;
        let p = &self.pixels[i..i + 4];
        Some(Color {
            r: p[0],
            g: p[1],
            b: p[2],
            a: p[3],
        })
    }

    /// Blends `color` over one pixel. Out of bounds pixels are ignored.
    fn blend(&mut self, x: i64, y: i64, color: Color, coverage: u8) {
        if x < 0 || y < 0 || x >= i64::from(self.width) || y >= i64::from(self.height) {
            return;
        }
        let alpha = u32::from(color.a) * u32::from(coverage) / 255;
        let i = (y as usize * self.width as usize + x as usize) * 4;
        for (slot, source) in self.pixels[i..i + 3].iter_mut().zip([color.r, color.g, color.b]) {
            let mixed = u32::from(source) * alpha + u32::from(*slot) * (255 - alpha);
            *slot = ((mixed + 127) / 255) as u8;
        }
    }

    pub fn fill_rect(&mut self, rect: Rect, color: Color) {
        let x0 = (rect.x.round() as i64).max(0);
        let y0 = (rect.y.round() as i64).max(0);
        let x1 = ((rect.x + rect.width).round() as i64).min(i64::from(self.width));
        let y1 = ((rect.y + rect.height).round() as i64).min(i64::from(self.height));
        for y in y0..y1 {
            for x in x0..x1 {
                self.blend(x, y, color, 255);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn text(
        &mut self,
        fonts: &Fonts,
        text: &str,
        line: Rect,
        size: f32,
        bold: bool,
        rtl: bool,
        color: Color,
    ) {
        let face = fonts.face(bold);
        let Some(m) = face.raster.horizontal_line_metrics(size) else {
            return;
        };
        // Center the font's ascent and descent in the line box.
        let baseline = line.y + (line.height - (m.ascent - m.descent)) / 2.0 + m.ascent;
        let mut pen = line.x;
        for shaped in face.shape(text, size, Some(rtl)) {
            let (glyph, coverage) = face.raster.rasterize_indexed(shaped.id, size);
            let left = (pen + shaped.x_offset).round() as i64 + i64::from(glyph.xmin);
            let top = (baseline - shaped.y_offset).round() as i64
                - glyph.height as i64
                - i64::from(glyph.ymin);
            if glyph.width > 0 {
                for (row, values) in coverage.chunks(glyph.width).enumerate() {
                    for (column, &value) in values.iter().enumerate() {
                        self.blend(left + column as i64, top + row as i64, color, value);
                    }
                }
            }
            pen += shaped.advance;
        }
    }

    /// Scales `bitmap` into `rect` with nearest neighbour sampling.
    fn image(&mut self, bitmap: &Bitmap, rect: Rect) {
        let size = bitmap.width as usize * bitmap.height as usize * 4;
        if rect.width <= 0.0 || rect.height <= 0.0 || bitmap.rgba.len() < size || size == 0 {
            return;
        }
        let x0 = (rect.x.round() as i64).max(0);
        let y0 = (rect.y.round() as i64).max(0);
        let x1 = ((rect.x + rect.width).round() as i64).min(i64::from(self.width));
        let y1 = ((rect.y + rect.height).round() as i64).min(i64::from(self.height));
        for y in y0..y1 {
            let v = ((y as f32 + 0.5 - rect.y) / rect.height * bitmap.height as f32).max(0.0);
            let row = (v as usize).min(bitmap.height as usize - 1);
            for x in x0..x1 {
                let u = ((x as f32 + 0.5 - rect.x) / rect.width * bitmap.width as f32).max(0.0);
                let column = (u as usize).min(bitmap.width as usize - 1);
                let i = (row * bitmap.width as usize + column) * 4;
                let p = &bitmap.rgba[i..i + 4];
                let color = Color {
                    r: p[0],
                    g: p[1],
                    b: p[2],
                    a: p[3],
                };
                self.blend(x, y, color, 255);
            }
        }
    }

    pub fn write_png(&self, writer: impl Write) -> Result<(), png::EncodingError> {
        let mut encoder = png::Encoder::new(writer, self.width, self.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header()?.write_image_data(&self.pixels)
    }
}

/// Paints `list` onto `canvas`, scrolled by `scroll_y` CSS pixels and then
/// magnified by `scale` device pixels per CSS pixel.
pub fn render(canvas: &mut Canvas, fonts: &Fonts, list: &[Command], scroll_y: f32, scale: f32) {
    let place = |r: Rect| Rect {
        x: r.x * scale,
        y: (r.y - scroll_y) * scale,
        width: r.width * scale,
        height: r.height * scale,
    };
    for command in list {
        match command {
            Command::Clear(color) => {
                let all = Rect {
                    x: 0.0,
                    y: 0.0,
                    width: canvas.width as f32,
                    height: canvas.height as f32,
                };
                canvas.fill_rect(all, *color);
            }
            Command::Rect { rect, color } => canvas.fill_rect(place(*rect), *color),
            Command::Image { rect, bitmap } => canvas.image(bitmap, place(*rect)),
            Command::Text {
                rect,
                text,
                size,
                bold,
                rtl,
                color,
            } => {
                let line = place(*rect);
                let visible = line.y < canvas.height as f32 && line.y + line.height > 0.0;
                // The size cap bounds glyph bitmap memory for hostile input.
                if visible {
                    let size = (size * scale).min(512.0);
                    canvas.text(fonts, text, line, size, *bold, *rtl, *color);
                }
            }
        }
    }
}
