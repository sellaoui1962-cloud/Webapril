use crate::tokenizer::Token;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const BLACK: Color = Color::rgb(0, 0, 0);
    pub const TRANSPARENT: Color = Color { r: 0, g: 0, b: 0, a: 0 };

    pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
        Color { r, g, b, a: 255 }
    }

    pub(crate) fn parse(tokens: &[Token]) -> Option<Color> {
        match tokens {
            [Token::Ident(n)] => named(&n.to_ascii_lowercase()),
            // Hex colors starting with a digit tokenize as Hash as well.
            [Token::Hash(h)] => hex(h),
            [Token::Function(f), args @ .., Token::Close(')')] if f == "rgb" || f == "rgba" => {
                let values: Vec<&Token> = args
                    .iter()
                    .filter(|t| !matches!(t, Token::Comma | Token::Delim('/')))
                    .collect();
                if !(3..=4).contains(&values.len()) {
                    return None;
                }
                let channel = |t: &Token, scale: f32| match t {
                    Token::Number(n) => Some((n * scale).round().clamp(0.0, 255.0) as u8),
                    Token::Percentage(p) => Some((p * 2.55).round().clamp(0.0, 255.0) as u8),
                    _ => None,
                };
                Some(Color {
                    r: channel(values[0], 1.0)?,
                    g: channel(values[1], 1.0)?,
                    b: channel(values[2], 1.0)?,
                    a: match values.get(3) {
                        Some(t) => channel(t, 255.0)?,
                        None => 255,
                    },
                })
            }
            _ => None,
        }
    }
}

fn hex(h: &str) -> Option<Color> {
    if !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let digit = |i: usize| u8::from_str_radix(&h[i..i + 1], 16).ok();
    let (short, alpha) = match h.len() {
        3 => (true, false),
        4 => (true, true),
        6 => (false, false),
        8 => (false, true),
        _ => return None,
    };
    let channel = |n: usize| -> Option<u8> {
        if short {
            Some(digit(n)? * 17)
        } else {
            Some(digit(n * 2)? * 16 + digit(n * 2 + 1)?)
        }
    };
    Some(Color {
        r: channel(0)?,
        g: channel(1)?,
        b: channel(2)?,
        a: if alpha { channel(3)? } else { 255 },
    })
}

fn named(name: &str) -> Option<Color> {
    let (r, g, b) = match name {
        "transparent" => return Some(Color::TRANSPARENT),
        "black" => (0, 0, 0),
        "white" => (255, 255, 255),
        "red" => (255, 0, 0),
        "green" => (0, 128, 0),
        "blue" => (0, 0, 255),
        "yellow" => (255, 255, 0),
        "gray" | "grey" => (128, 128, 128),
        "silver" => (192, 192, 192),
        "maroon" => (128, 0, 0),
        "purple" => (128, 0, 128),
        "fuchsia" => (255, 0, 255),
        "lime" => (0, 255, 0),
        "olive" => (128, 128, 0),
        "navy" => (0, 0, 128),
        "teal" => (0, 128, 128),
        "aqua" => (0, 255, 255),
        "orange" => (255, 165, 0),
        _ => return None,
    };
    Some(Color::rgb(r, g, b))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Length {
    Auto,
    Px(f32),
    Percent(f32),
}

impl Length {
    /// Resolves `em`, `rem` and `pt` to pixels.
    pub(crate) fn parse(token: &Token, em: f32, rem: f32) -> Option<Length> {
        match token {
            Token::Ident(n) if n.eq_ignore_ascii_case("auto") => Some(Length::Auto),
            Token::Number(n) if *n == 0.0 => Some(Length::Px(0.0)),
            Token::Percentage(p) => Some(Length::Percent(*p)),
            Token::Dimension(n, unit) => match unit.as_str() {
                "px" => Some(Length::Px(*n)),
                "em" => Some(Length::Px(n * em)),
                "rem" => Some(Length::Px(n * rem)),
                "pt" => Some(Length::Px(n * 4.0 / 3.0)),
                _ => None,
            },
            _ => None,
        }
    }

    pub(crate) fn is_negative(self) -> bool {
        matches!(self, Length::Px(v) | Length::Percent(v) if v < 0.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edges<T> {
    pub top: T,
    pub right: T,
    pub bottom: T,
    pub left: T,
}

impl<T: Copy> Edges<T> {
    pub(crate) fn all(v: T) -> Self {
        Edges { top: v, right: v, bottom: v, left: v }
    }

    /// The one-to-four value shorthand order.
    pub(crate) fn from_list(v: &[T]) -> Option<Self> {
        let (top, right, bottom, left) = match *v {
            [a] => (a, a, a, a),
            [a, b] => (a, b, a, b),
            [a, b, c] => (a, b, c, b),
            [a, b, c, d] => (a, b, c, d),
            _ => return None,
        };
        Some(Edges { top, right, bottom, left })
    }

    pub(crate) fn side_mut(&mut self, side: &str) -> Option<&mut T> {
        match side {
            "top" => Some(&mut self.top),
            "right" => Some(&mut self.right),
            "bottom" => Some(&mut self.bottom),
            "left" => Some(&mut self.left),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorderStyle {
    None,
    Solid,
    Dashed,
    Dotted,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Border {
    /// Specified width in pixels. Layout must treat it as 0 when style is `None`.
    pub width: f32,
    pub style: BorderStyle,
    /// `None` means the element's `color` (currentcolor).
    pub color: Option<Color>,
}

impl Border {
    pub const INITIAL: Border = Border {
        width: 3.0,
        style: BorderStyle::None,
        color: None,
    };
}
