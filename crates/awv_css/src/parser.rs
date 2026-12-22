use crate::selector::Selector;
use crate::tokenizer::{tokenize, Token};

#[derive(Debug, Clone, PartialEq)]
pub struct Declaration {
    /// Lowercased property name.
    pub name: String,
    /// Value tokens without whitespace.
    pub value: Vec<Token>,
    pub important: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub selectors: Vec<Selector>,
    pub declarations: Vec<Declaration>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Stylesheet {
    pub rules: Vec<Rule>,
}

/// Index of the first token matching `stop` outside any brackets, or the length.
fn find_top(tokens: &[Token], stop: impl Fn(&Token) -> bool) -> usize {
    let mut depth = 0usize;
    for (i, t) in tokens.iter().enumerate() {
        if depth == 0 && stop(t) {
            return i;
        }
        match t {
            Token::Open(_) | Token::Function(_) => depth += 1,
            Token::Close(_) => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    tokens.len()
}

fn declarations(tokens: &[Token]) -> Vec<Declaration> {
    let mut out = Vec::new();
    let mut rest = tokens;
    while !rest.is_empty() {
        let end = find_top(rest, |t| *t == Token::Semicolon);
        let item: Vec<Token> = rest[..end]
            .iter()
            .filter(|t| **t != Token::Whitespace)
            .cloned()
            .collect();
        rest = rest.get(end + 1..).unwrap_or(&[]);
        let [Token::Ident(name), Token::Colon, value @ ..] = item.as_slice() else {
            continue;
        };
        let mut value = value.to_vec();
        let mut important = false;
        if let [.., Token::Delim('!'), Token::Ident(word)] = value.as_slice() {
            if word.eq_ignore_ascii_case("important") {
                important = true;
                value.truncate(value.len() - 2);
            }
        }
        if !value.is_empty() {
            out.push(Declaration {
                name: name.to_ascii_lowercase(),
                value,
                important,
            });
        }
    }
    out
}

/// Parses the contents of a `style` attribute.
pub fn parse_declarations(input: &str) -> Vec<Declaration> {
    declarations(&tokenize(input))
}

/// Parses a stylesheet. At-rules and rules with unsupported selectors are skipped.
pub fn parse_stylesheet(input: &str) -> Stylesheet {
    let tokens = tokenize(input);
    let mut rest = tokens.as_slice();
    let mut sheet = Stylesheet::default();
    while let Some(first) = rest.first() {
        if *first == Token::Whitespace {
            rest = &rest[1..];
            continue;
        }
        let at_rule = matches!(first, Token::AtKeyword(_));
        let open = find_top(rest, |t| {
            *t == Token::Open('{') || (at_rule && *t == Token::Semicolon)
        });
        if open == rest.len() {
            break;
        }
        if rest[open] == Token::Semicolon {
            rest = &rest[open + 1..];
            continue;
        }
        let body = &rest[open + 1..];
        let close = find_top(body, |t| *t == Token::Close('}'));
        if !at_rule {
            if let Some(selectors) = Selector::parse_list(&rest[..open]) {
                sheet.rules.push(Rule {
                    selectors,
                    declarations: declarations(&body[..close]),
                });
            }
        }
        rest = body.get(close + 1..).unwrap_or(&[]);
    }
    sheet
}
