use crate::{is_void, Token, Tokenizer};
use awv_core::{log, AwvError, Level, Limits};
use awv_dom::{Attribute, Document, NodeId};

/// Parses `input` with default [`Limits`].
pub fn parse(input: &str) -> Result<Document, AwvError> {
    parse_with_limits(input, Limits::default())
}

pub fn parse_with_limits(input: &str, limits: Limits) -> Result<Document, AwvError> {
    if input.len() > limits.max_input_bytes {
        return Err(AwvError::InputTooLarge {
            len: input.len(),
            max: limits.max_input_bytes,
        });
    }
    let normalized = input
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\0', "\u{FFFD}");
    let mut builder = Builder {
        doc: Document::new(),
        open: Vec::new(),
        html: None,
        head: None,
        body: None,
        skip_newline: false,
        limits,
    };
    for token in Tokenizer::with_max_attributes(&normalized, limits.max_attributes) {
        builder.token(token)?;
    }
    builder.ensure_body()?;
    Ok(builder.doc)
}

struct Builder {
    doc: Document,
    open: Vec<NodeId>,
    html: Option<NodeId>,
    head: Option<NodeId>,
    body: Option<NodeId>,
    skip_newline: bool,
    limits: Limits,
}

impl Builder {
    fn current(&self) -> NodeId {
        self.open.last().copied().unwrap_or_else(|| self.doc.root())
    }

    /// True before `<body>` when not inside an element within the head.
    fn before_body(&self) -> bool {
        let top = self.open.last().copied();
        self.body.is_none() && (top.is_none() || top == self.html || top == self.head)
    }

    fn element(&mut self, name: &str, attrs: &[Attribute]) -> Result<NodeId, AwvError> {
        let id = self.doc.create_element(name)?;
        for a in attrs {
            self.doc.set_attribute(id, &a.name, &a.value)?;
        }
        let parent = self.current();
        self.doc.append_child(parent, id)?;
        Ok(id)
    }

    fn merge(&mut self, id: NodeId, attrs: &[Attribute]) -> Result<(), AwvError> {
        for a in attrs {
            if self.doc.attribute(id, &a.name).is_none() {
                self.doc.set_attribute(id, &a.name, &a.value)?;
            }
        }
        Ok(())
    }

    fn ensure_html(&mut self) -> Result<NodeId, AwvError> {
        if let Some(id) = self.html {
            return Ok(id);
        }
        let id = self.element("html", &[])?;
        self.open.push(id);
        self.html = Some(id);
        Ok(id)
    }

    fn ensure_head(&mut self) -> Result<NodeId, AwvError> {
        let html = self.ensure_html()?;
        if let Some(id) = self.head {
            return Ok(id);
        }
        let id = self.element("head", &[])?;
        debug_assert_eq!(self.doc.parent(id), Some(html));
        self.open.push(id);
        self.head = Some(id);
        Ok(id)
    }

    fn ensure_body(&mut self) -> Result<NodeId, AwvError> {
        if let Some(id) = self.body {
            return Ok(id);
        }
        self.ensure_head()?;
        self.open.truncate(1);
        let id = self.element("body", &[])?;
        self.open.push(id);
        self.body = Some(id);
        Ok(id)
    }

    /// Closes the nearest open element in `names`, not searching past `barriers`.
    fn close_open(&mut self, names: &[&str], barriers: &[&str]) {
        for i in (0..self.open.len()).rev() {
            let name = self.doc.tag_name(self.open[i]).unwrap_or("");
            if names.contains(&name) {
                self.open.truncate(i);
                return;
            }
            if barriers.contains(&name) {
                return;
            }
        }
    }

    fn implied_end_tags(&mut self, name: &str) {
        match name {
            "li" => self.close_open(&["li"], &["ul", "ol", "table"]),
            "dt" | "dd" => self.close_open(&["dt", "dd"], &["dl", "table"]),
            "option" => self.close_open(&["option"], &["select"]),
            "tr" => self.close_open(&["tr"], &["table"]),
            "td" | "th" => self.close_open(&["td", "th"], &["tr", "table"]),
            _ => {}
        }
        if matches!(
            name,
            "address" | "article" | "aside" | "blockquote" | "div" | "dl" | "dt" | "dd"
                | "fieldset" | "footer" | "form" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6"
                | "header" | "hr" | "li" | "main" | "nav" | "ol" | "p" | "pre" | "section"
                | "table" | "ul"
        ) {
            self.close_open(&["p"], &["table", "td", "th", "button", "body"]);
        }
    }

    fn start_tag(&mut self, name: &str, attrs: &[Attribute]) -> Result<(), AwvError> {
        match name {
            "html" => {
                let id = self.ensure_html()?;
                return self.merge(id, attrs);
            }
            "head" => {
                if self.head.is_none() && self.body.is_none() {
                    let id = self.ensure_head()?;
                    self.merge(id, attrs)?;
                }
                return Ok(());
            }
            "body" => {
                let id = self.ensure_body()?;
                return self.merge(id, attrs);
            }
            _ => {}
        }
        if self.before_body() {
            if matches!(
                name,
                "base" | "link" | "meta" | "title" | "style" | "script" | "noscript"
                    | "template" | "noframes"
            ) {
                let head = self.ensure_head()?;
                if self.current() != head {
                    self.open.push(head);
                }
            } else {
                self.ensure_body()?;
            }
        }
        self.implied_end_tags(name);
        let id = self.element(name, attrs)?;
        if !is_void(name) {
            if self.open.len() < self.limits.max_depth {
                self.open.push(id);
            } else {
                log(Level::Warn, "maximum depth reached; flattening element");
            }
        }
        self.skip_newline = name == "pre" || name == "textarea";
        Ok(())
    }

    fn end_tag(&mut self, name: &str) {
        match name {
            // Content after these still belongs to the body.
            "html" | "body" => {}
            "head" => {
                if self.body.is_none() && self.head.is_some() {
                    self.open.truncate(1);
                }
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                self.close_open(&["h1", "h2", "h3", "h4", "h5", "h6"], &["body"]);
            }
            _ => self.close_open(&[name], &[]),
        }
    }

    fn text(&mut self, text: &str) -> Result<(), AwvError> {
        if self.before_body() {
            if text.chars().all(|c| c.is_ascii_whitespace()) {
                if self.html.is_some() {
                    let parent = self.current();
                    self.doc.append_text(parent, text)?;
                }
                return Ok(());
            }
            self.ensure_body()?;
        }
        let parent = self.current();
        self.doc.append_text(parent, text)
    }

    fn token(&mut self, token: Token) -> Result<(), AwvError> {
        let skip_newline = std::mem::take(&mut self.skip_newline);
        match token {
            Token::Doctype(name) => {
                if self.html.is_none() {
                    let id = self.doc.create_doctype(&name);
                    let root = self.doc.root();
                    self.doc.append_child(root, id)?;
                }
            }
            Token::Comment(text) => {
                let id = self.doc.create_comment(&text);
                let parent = self.current();
                self.doc.append_child(parent, id)?;
            }
            Token::StartTag {
                name, attributes, ..
            } => self.start_tag(&name, &attributes)?,
            Token::EndTag(name) => self.end_tag(&name),
            Token::Text(text) => {
                let text = match text.strip_prefix('\n') {
                    Some(rest) if skip_newline => rest,
                    _ => text.as_str(),
                };
                if !text.is_empty() {
                    self.text(text)?;
                }
            }
        }
        Ok(())
    }
}
