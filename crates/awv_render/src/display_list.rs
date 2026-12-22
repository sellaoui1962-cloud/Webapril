use awv_css::{Color, ComputedStyle, StyleTree};
use awv_dom::{Document, NodeId};
use awv_layout::{Layout, LayoutBox, Rect};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Fills the whole canvas.
    Clear(Color),
    Rect {
        rect: Rect,
        color: Color,
    },
    Text {
        /// The line box of the word.
        rect: Rect,
        text: String,
        size: f32,
        bold: bool,
        rtl: bool,
        color: Color,
    },
}

type Styles<'a> = HashMap<NodeId, &'a ComputedStyle>;

/// Commands in painting order, in document coordinates.
pub fn build_display_list(doc: &Document, styles: &StyleTree, layout: &Layout) -> Vec<Command> {
    let styles: Styles = styles.iter().map(|(id, s)| (*id, s)).collect();
    let mut out = Vec::new();
    // As in browsers, the background of <html>, else <body>, covers the canvas.
    let canvas = layout.root.as_ref().and_then(|root| {
        std::iter::once(root)
            .chain(root.children.iter())
            .filter_map(|b| styles.get(&b.node))
            .map(|s| s.background_color)
            .find(|c| c.a > 0)
    });
    out.push(Command::Clear(canvas.unwrap_or(Color::rgb(255, 255, 255))));
    if let Some(root) = &layout.root {
        paint(doc, &styles, root, &mut out);
    }
    out
}

fn paint(doc: &Document, styles: &Styles, b: &LayoutBox, out: &mut Vec<Command>) {
    if let Some(style) = styles.get(&b.node) {
        let outer = b.border_box();
        if style.background_color.a > 0 {
            out.push(Command::Rect {
                rect: outer,
                color: style.background_color,
            });
        }
        let w = b.border;
        let edges = [
            (w.top, style.border.top, Rect { height: w.top, ..outer }),
            (
                w.bottom,
                style.border.bottom,
                Rect {
                    y: outer.y + outer.height - w.bottom,
                    height: w.bottom,
                    ..outer
                },
            ),
            (w.left, style.border.left, Rect { width: w.left, ..outer }),
            (
                w.right,
                style.border.right,
                Rect {
                    x: outer.x + outer.width - w.right,
                    width: w.right,
                    ..outer
                },
            ),
        ];
        // Dashed and dotted borders are painted solid for now.
        for (width, border, rect) in edges {
            if width > 0.0 {
                out.push(Command::Rect {
                    rect,
                    color: border.color.unwrap_or(style.color),
                });
            }
        }
    }
    for fragment in &b.text {
        let style = doc.parent(fragment.node).and_then(|p| styles.get(&p));
        if let Some(style) = style {
            out.push(Command::Text {
                rect: fragment.rect,
                text: fragment.text.clone(),
                size: style.font_size,
                bold: style.font_weight >= 600,
                rtl: fragment.rtl,
                color: style.color,
            });
        }
    }
    for child in &b.children {
        paint(doc, styles, child, out);
    }
}
