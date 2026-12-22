use awv_css::ComputedStyle;
use awv_layout::TextMeasurer;
use fontdue::{Font, FontSettings};

/// The bundled DejaVu Sans faces. `font-family` and italics are not honoured yet.
pub struct Fonts {
    regular: Font,
    bold: Font,
}

impl Fonts {
    pub fn load() -> Result<Fonts, &'static str> {
        let regular: &[u8] = include_bytes!("../fonts/DejaVuSans.ttf");
        let bold: &[u8] = include_bytes!("../fonts/DejaVuSans-Bold.ttf");
        Ok(Fonts {
            regular: Font::from_bytes(regular, FontSettings::default())?,
            bold: Font::from_bytes(bold, FontSettings::default())?,
        })
    }

    pub(crate) fn face(&self, bold: bool) -> &Font {
        if bold {
            &self.bold
        } else {
            &self.regular
        }
    }
}

impl TextMeasurer for Fonts {
    fn width(&self, text: &str, style: &ComputedStyle) -> f32 {
        let font = self.face(style.font_weight >= 600);
        text.chars()
            .map(|c| font.metrics(c, style.font_size).advance_width)
            .sum()
    }
}
