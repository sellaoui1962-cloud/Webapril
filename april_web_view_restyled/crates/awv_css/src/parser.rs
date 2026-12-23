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

/// Parses a stylesheet for a 400px wide screen.
pub fn parse_stylesheet(input: &str) -> Stylesheet {
    parse_stylesheet_for(input, 400.0)
}

/// Parses a stylesheet, keeping `@media` blocks that match `width`. Other
/// at-rules and rules with unsupported selectors are skipped.
pub fn parse_stylesheet_for(input: &str, width: f32) -> Stylesheet {
    let mut sheet = Stylesheet::default();
    rules(&tokenize(input), width, 0, &mut sheet);
    sheet
}

/// Screen type and pixel or em width conditions. Anything unknown is false.
fn media_matches(query: &[Token], width: f32) -> bool {
    query.split(|t| *t == Token::Comma).any(|one| {
        let words: Vec<&Token> = one.iter().filter(|t| **t != Token::Whitespace).collect();
        let mut rest = words.as_slice();
        loop {
            match rest {
                [] => return true,
                [Token::Ident(w), tail @ ..]
                    if ["screen", "all", "and", "only"]
                        .iter()
                        .any(|k| w.eq_ignore_ascii_case(k)) =>
                {
                    rest = tail;
                }
                [Token::Open('('), Token::Ident(feature), Token::Colon, value, Token::Close(')'), tail @ ..] =>
                {
                    let limit = match value {
                        Token::Dimension(v, unit) if unit == "px" => *v,
                        Token::Dimension(v, unit) if unit == "em" || unit == "rem" => v * 16.0,
                        _ => return false,
                    };
                    let ok = match feature.to_ascii_lowercase().as_str() {
                        "min-width" => width >= limit,
                        "max-width" => width <= limit,
                        _ => false,
                    };
                    if !ok {
                        return false;
                    }
                    rest = tail;
                }
                _ => return false,
            }
        }
    })
}

fn rules(tokens: &[Token], width: f32, depth: usize, sheet: &mut Stylesheet) {
    let mut rest = tokens;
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
        if let Token::AtKeyword(name) = first {
            if name.eq_ignore_ascii_case("media")
                && depth < 8
                && media_matches(&rest[1..open], width)
            {
                rules(&body[..close], width, depth + 1, sheet);
            }
        } else if let Some(selectors) = Selector::parse_list(&rest[..open]) {
            sheet.rules.push(Rule {
                selectors,
                declarations: declarations(&body[..close]),
            });
        }
        rest = body.get(close + 1..).unwrap_or(&[]);
    }
}
