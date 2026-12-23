use crate::{entities, is_raw_text};
use awv_dom::Attribute;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Doctype(String),
    StartTag {
        name: String,
        attributes: Vec<Attribute>,
        self_closing: bool,
    },
    EndTag(String),
    Text(String),
    Comment(String),
}

/// Iterator over the tokens of an HTML string. Input is expected to use `\n`
/// newlines ([`crate::parse`] normalizes them).
pub struct Tokenizer<'a> {
    input: &'a str,
    pos: usize,
    max_attributes: usize,
    /// Set after a start tag whose content is raw or escapable raw text.
    raw_end: Option<String>,
}

fn is_space(b: u8) -> bool {
    b.is_ascii_whitespace()
}

impl<'a> Tokenizer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self::with_max_attributes(input, awv_core::Limits::default().max_attributes)
    }

    pub fn with_max_attributes(input: &'a str, max_attributes: usize) -> Self {
        Self {
            input,
            pos: 0,
            max_attributes,
            raw_end: None,
        }
    }

    fn byte(&self, at: usize) -> Option<u8> {
        self.input.as_bytes().get(at).copied()
    }

    fn skip_while(&mut self, keep: impl Fn(u8) -> bool) {
        while self.byte(self.pos).is_some_and(&keep) {
            self.pos += 1;
        }
    }

    fn markup_at(&self, at: usize) -> bool {
        if self.byte(at) != Some(b'<') {
            return false;
        }
        match self.byte(at + 1) {
            Some(b'!' | b'?') => true,
            Some(b'/') => self.byte(at + 2).is_some(),
            Some(b) => b.is_ascii_alphabetic(),
            None => false,
        }
    }

    fn raw_text(&mut self, name: &str) -> Option<Token> {
        let bytes = self.input.as_bytes();
        let start = self.pos;
        let mut end = start;
        while end < bytes.len() {
            let after = end + 2 + name.len();
            if bytes[end..].starts_with(b"</")
                && bytes
                    .get(end + 2..after)
                    .is_some_and(|n| n.eq_ignore_ascii_case(name.as_bytes()))
                && bytes
                    .get(after)
                    .map_or(true, |&b| is_space(b) || b == b'/' || b == b'>')
            {
                break;
            }
            end += 1;
        }
        self.pos = end;
        if end == start {
            return None;
        }
        // `end` is at an ASCII '<' or at the end, so it is a char boundary.
        let text = &self.input[start..end];
        Some(Token::Text(if is_raw_text(name) {
            text.to_string()
        } else {
            entities::decode(text)
        }))
    }

    /// Consumes up to and including `end`, or to EOF. Returns what preceded it.
    fn take_until(&mut self, end: &str) -> &'a str {
        let input: &'a str = self.input;
        let rest = &input[self.pos..];
        match rest.find(end) {
            Some(i) => {
                self.pos += i + end.len();
                &rest[..i]
            }
            None => {
                self.pos = input.len();
                rest
            }
        }
    }

    fn declaration(&mut self) -> Token {
        let rest = &self.input[self.pos..];
        if rest.starts_with("<!-->") || rest.starts_with("<!--->") {
            self.take_until(">");
            return Token::Comment(String::new());
        }
        if rest.starts_with("<!--") {
            self.pos += 4;
            return Token::Comment(self.take_until("-->").to_string());
        }
        // "<!" or "<?"
        let question = rest.starts_with("<?");
        self.pos += if question { 1 } else { 2 };
        let body = self.take_until(">");
        match body.get(..7) {
            Some(k) if !question && k.eq_ignore_ascii_case("doctype") => {
                let name = body[7..].split_ascii_whitespace().next().unwrap_or("");
                Token::Doctype(name.to_ascii_lowercase())
            }
            _ => Token::Comment(body.to_string()),
        }
    }

    fn name(&mut self, stop_at_equals: bool) -> String {
        let start = self.pos;
        // An attribute name may begin with '='.
        if stop_at_equals && self.byte(self.pos) == Some(b'=') {
            self.pos += 1;
        }
        self.skip_while(|b| {
            !is_space(b) && b != b'/' && b != b'>' && !(stop_at_equals && b == b'=')
        });
        self.input[start..self.pos].to_ascii_lowercase()
    }

    /// Parses a tag starting at its name. `None` means EOF cut the tag off.
    fn tag(&mut self) -> Option<(String, Vec<Attribute>, bool)> {
        let name = self.name(false);
        let mut attributes: Vec<Attribute> = Vec::new();
        loop {
            self.skip_while(is_space);
            match self.byte(self.pos)? {
                b'>' => {
                    self.pos += 1;
                    return Some((name, attributes, false));
                }
                b'/' => {
                    self.pos += 1;
                    if self.byte(self.pos) == Some(b'>') {
                        self.pos += 1;
                        return Some((name, attributes, true));
                    }
                    continue;
                }
                _ => {}
            }
            let key = self.name(true);
            self.skip_while(is_space);
            let mut value = String::new();
            if self.byte(self.pos) == Some(b'=') {
                self.pos += 1;
                self.skip_while(is_space);
                match self.byte(self.pos)? {
                    q @ (b'"' | b'\'') => {
                        self.pos += 1;
                        let start = self.pos;
                        self.skip_while(|b| b != q);
                        self.byte(self.pos)?;
                        value = entities::decode(&self.input[start..self.pos]);
                        self.pos += 1;
                    }
                    _ => {
                        let start = self.pos;
                        self.skip_while(|b| !is_space(b) && b != b'>');
                        value = entities::decode(&self.input[start..self.pos]);
                    }
                }
            }
            if attributes.len() < self.max_attributes && !attributes.iter().any(|a| a.name == key) {
                attributes.push(Attribute { name: key, value });
            }
        }
    }
}

impl Iterator for Tokenizer<'_> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        loop {
            if let Some(name) = self.raw_end.take() {
                if let Some(text) = self.raw_text(&name) {
                    return Some(text);
                }
            }
            if self.pos >= self.input.len() {
                return None;
            }
            if !self.markup_at(self.pos) {
                let start = self.pos;
                self.pos += 1;
                while self.pos < self.input.len() && !self.markup_at(self.pos) {
                    self.pos += 1;
                }
                return Some(Token::Text(entities::decode(&self.input[start..self.pos])));
            }
            match self.byte(self.pos + 1) {
                Some(b'!' | b'?') => return Some(self.declaration()),
                Some(b'/') => {
                    self.pos += 2;
                    match self.byte(self.pos) {
                        Some(b'>') => self.pos += 1,
                        Some(b) if b.is_ascii_alphabetic() => {
                            let (name, _, _) = self.tag()?;
                            return Some(Token::EndTag(name));
                        }
                        _ => return Some(Token::Comment(self.take_until(">").to_string())),
                    }
                }
                _ => {
                    self.pos += 1;
                    let (name, attributes, self_closing) = self.tag()?;
                    if is_raw_text(&name) || name == "title" || name == "textarea" {
                        self.raw_end = Some(name.clone());
                    }
                    return Some(Token::StartTag {
                        name,
                        attributes,
                        self_closing,
                    });
                }
            }
        }
    }
}
