/// A CSS token. Comments are dropped.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Ident(String),
    Function(String),
    AtKeyword(String),
    Hash(String),
    Str(String),
    Number(f32),
    Percentage(f32),
    Dimension(f32, String),
    Whitespace,
    Colon,
    Semicolon,
    Comma,
    Open(char),
    Close(char),
    Delim(char),
}

fn is_name(c: char) -> bool {
    c.is_alphanumeric() || c == '-' || c == '_'
}

/// Reads name characters. `\x` yields `x`; hex escapes are not decoded.
fn name(chars: &[char], pos: &mut usize) -> String {
    let mut out = String::new();
    while let Some(&c) = chars.get(*pos) {
        if is_name(c) {
            out.push(c);
            *pos += 1;
        } else if c == '\\' && chars.get(*pos + 1).is_some_and(|&n| n != '\n') {
            out.push(chars[*pos + 1]);
            *pos += 2;
        } else {
            break;
        }
    }
    out
}

fn starts_number(chars: &[char], pos: usize) -> bool {
    let at = |i: usize| chars.get(pos + i).copied().unwrap_or(' ');
    match at(0) {
        '+' | '-' => at(1).is_ascii_digit() || (at(1) == '.' && at(2).is_ascii_digit()),
        '.' => at(1).is_ascii_digit(),
        c => c.is_ascii_digit(),
    }
}

pub fn tokenize(input: &str) -> Vec<Token> {
    let chars: Vec<char> = input.chars().collect();
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < chars.len() {
        let c = chars[pos];
        let next = chars.get(pos + 1).copied();
        if c == '/' && next == Some('*') {
            pos += 2;
            while pos < chars.len() && !(chars[pos] == '*' && chars.get(pos + 1) == Some(&'/')) {
                pos += 1;
            }
            pos += 2;
            continue;
        }
        if c.is_whitespace() {
            while chars.get(pos).is_some_and(|c| c.is_whitespace()) {
                pos += 1;
            }
            out.push(Token::Whitespace);
            continue;
        }
        if starts_number(&chars, pos) {
            let start = pos;
            pos += 1;
            while chars.get(pos).is_some_and(|c| c.is_ascii_digit()) {
                pos += 1;
            }
            if c != '.'
                && chars.get(pos) == Some(&'.')
                && chars.get(pos + 1).is_some_and(|c| c.is_ascii_digit())
            {
                pos += 1;
                while chars.get(pos).is_some_and(|c| c.is_ascii_digit()) {
                    pos += 1;
                }
            }
            let text: String = chars[start..pos].iter().collect();
            let value: f32 = text.parse().unwrap_or(0.0);
            if chars.get(pos) == Some(&'%') {
                pos += 1;
                out.push(Token::Percentage(value));
            } else {
                let unit = name(&chars, &mut pos);
                out.push(if unit.is_empty() {
                    Token::Number(value)
                } else {
                    Token::Dimension(value, unit.to_ascii_lowercase())
                });
            }
            continue;
        }
        if is_name(c) || c == '\\' {
            let word = name(&chars, &mut pos);
            if word.is_empty() {
                pos += 1;
                out.push(Token::Delim(c));
            } else if chars.get(pos) == Some(&'(') {
                pos += 1;
                out.push(Token::Function(word.to_ascii_lowercase()));
            } else {
                out.push(Token::Ident(word));
            }
            continue;
        }
        pos += 1;
        out.push(match c {
            '"' | '\'' => {
                let mut s = String::new();
                while let Some(&n) = chars.get(pos) {
                    pos += 1;
                    if n == c || n == '\n' {
                        break;
                    }
                    if n == '\\' {
                        if let Some(&escaped) = chars.get(pos) {
                            s.push(escaped);
                            pos += 1;
                        }
                    } else {
                        s.push(n);
                    }
                }
                Token::Str(s)
            }
            '#' => Token::Hash(name(&chars, &mut pos)),
            '@' => Token::AtKeyword(name(&chars, &mut pos)),
            ':' => Token::Colon,
            ';' => Token::Semicolon,
            ',' => Token::Comma,
            '(' | '[' | '{' => Token::Open(c),
            ')' | ']' | '}' => Token::Close(c),
            _ => Token::Delim(c),
        });
    }
    out
}
