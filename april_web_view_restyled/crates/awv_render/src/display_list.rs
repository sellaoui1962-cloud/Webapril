use awv_css::{Color, ComputedStyle, StyleTree};
use awv_dom::{Document, NodeId};
use awv_layout::{Layout, LayoutBox, Rect};
use std::collections::HashMap;
use std::sync::Arc;

/// A decoded RGBA image.
#[derive(Debug, PartialEq)]
pub struct Bitmap {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

type Images<'a> = dyn Fn(NodeId) -> Option<Arc<Bitmap>> + 'a;

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Fills the whole canvas.
    Clear(Color),
    Image {
        rect: Rect,
        bitmap: Arc<Bitmap>,
    },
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
    build_display_list_with(doc, styles, layout, &|_| None)
}

/// Like [`build_display_list`], looking up the bitmap of each `<img>`.
pub fn build_display_list_with(
    doc: &Document,
    styles: &StyleTree,
    layout: &Layout,
    images: &Images,
) -> Vec<Command> {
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
        paint(doc, &styles, root, images, &mut out);
    }
    out
}

fn paint(
    doc: &Document,
    styles: &Styles,
    b: &LayoutBox,
    images: &Images,
    out: &mut Vec<Command>,
) {
    let shown = |s: &&&ComputedStyle| s.visible && !s.transparent;
    if let Some(style) = styles.get(&b.node).filter(shown) {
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
        if doc.tag_name(fragment.node) == Some("img") {
            if let Some(bitmap) = images(fragment.node) {
                out.push(Command::Image {
                    rect: fragment.rect,
                    bitmap,
                });
            }
            continue;
        }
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
        paint(doc, styles, child, images, out);
    }
}
