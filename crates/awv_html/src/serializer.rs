use crate::{is_raw_text, is_void};
use awv_dom::{Document, NodeData, NodeId};

enum Step {
    Open(NodeId),
    Close(NodeId),
}

fn escape(out: &mut String, text: &str, in_attribute: bool) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '\u{A0}' => out.push_str("&nbsp;"),
            '<' if !in_attribute => out.push_str("&lt;"),
            '>' if !in_attribute => out.push_str("&gt;"),
            '"' if in_attribute => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
}

/// Serializes the whole document. Iterative, so depth cannot overflow the stack.
/// Output is not sanitized and must not be treated as safe HTML.
pub fn serialize(doc: &Document) -> String {
    let mut out = String::new();
    let mut steps = vec![Step::Open(doc.root())];
    while let Some(step) = steps.pop() {
        let id = match step {
            Step::Open(id) => id,
            Step::Close(id) => {
                if let Some(name) = doc.tag_name(id) {
                    out.push_str("</");
                    out.push_str(name);
                    out.push('>');
                }
                continue;
            }
        };
        let Some(node) = doc.node(id) else { continue };
        match node.data() {
            NodeData::Document => {}
            NodeData::Doctype(name) => {
                out.push_str("<!DOCTYPE ");
                out.push_str(name);
                out.push('>');
            }
            NodeData::Comment(text) => {
                out.push_str("<!--");
                out.push_str(&text.replace("-->", "--&gt;"));
                out.push_str("-->");
            }
            NodeData::Text(text) => {
                let parent = node.parent().and_then(|p| doc.tag_name(p));
                if parent.is_some_and(is_raw_text) {
                    out.push_str(text);
                } else {
                    escape(&mut out, text, false);
                }
            }
            NodeData::Element { name, attributes } => {
                out.push('<');
                out.push_str(name);
                for a in attributes {
                    out.push(' ');
                    out.push_str(&a.name);
                    out.push_str("=\"");
                    escape(&mut out, &a.value, true);
                    out.push('"');
                }
                out.push('>');
                if is_void(name) {
                    continue;
                }
                // The parser drops one leading newline here, so add one back.
                if (name == "pre" || name == "textarea") && doc.text_content(id).starts_with('\n') {
                    out.push('\n');
                }
                steps.push(Step::Close(id));
            }
        }
        steps.extend(node.children().iter().rev().map(|&c| Step::Open(c)));
    }
    out
}
