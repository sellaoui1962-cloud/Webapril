use awv_css::ComputedStyle;
use awv_layout::TextMeasurer;
use fontdue::{Font, FontSettings};
use rustybuzz::{Direction, Face, UnicodeBuffer};

/// One font, parsed once for shaping and once for rasterizing.
pub(crate) struct Typeface {
    shaper: Face<'static>,
    pub(crate) raster: Font,
}

/// A positioned glyph, in pixels.
pub(crate) struct Glyph {
    pub(crate) id: u16,
    pub(crate) advance: f32,
    pub(crate) x_offset: f32,
    pub(crate) y_offset: f32,
}

impl Typeface {
    fn load(data: &'static [u8]) -> Result<Typeface, &'static str> {
        Ok(Typeface {
            shaper: Face::from_slice(data, 0).ok_or("invalid font")?,
            raster: Font::from_bytes(data, FontSettings::default())?,
        })
    }

    /// Shapes a single-direction piece of text, returning glyphs left to right.
    /// `None` guesses the direction from the script.
    pub(crate) fn shape(&self, text: &str, size: f32, rtl: Option<bool>) -> Vec<Glyph> {
        let mut buffer = UnicodeBuffer::new();
        buffer.push_str(text);
        buffer.guess_segment_properties();
        if let Some(rtl) = rtl {
            buffer.set_direction(if rtl {
                Direction::RightToLeft
            } else {
                Direction::LeftToRight
            });
        }
        let shaped = rustybuzz::shape(&self.shaper, &[], buffer);
        let scale = size / self.shaper.units_per_em() as f32;
        shaped
            .glyph_infos()
            .iter()
            .zip(shaped.glyph_positions())
            .map(|(info, position)| Glyph {
                id: info.glyph_id as u16,
                advance: position.x_advance as f32 * scale,
                x_offset: position.x_offset as f32 * scale,
                y_offset: position.y_offset as f32 * scale,
            })
            .collect()
    }
}

/// The bundled DejaVu Sans faces. `font-family` and italics are not honoured yet.
pub struct Fonts {
    regular: Typeface,
    bold: Typeface,
}

impl Fonts {
    pub fn load() -> Result<Fonts, &'static str> {
        Ok(Fonts {
            regular: Typeface::load(include_bytes!("../fonts/DejaVuSans.ttf"))?,
            bold: Typeface::load(include_bytes!("../fonts/DejaVuSans-Bold.ttf"))?,
        })
    }

    pub(crate) fn face(&self, bold: bool) -> &Typeface {
        if bold {
            &self.bold
        } else {
            &self.regular
        }
    }
}

impl TextMeasurer for Fonts {
    fn width(&self, text: &str, style: &ComputedStyle) -> f32 {
        self.face(style.font_weight >= 600)
            .shape(text, style.font_size, None)
            .iter()
            .map(|g| g.advance)
            .sum()
    }
}
