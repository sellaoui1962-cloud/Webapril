use awv_browser::{images, resolve_link};
use awv_dom::Document;
use awv_layout::{layout_with, LayoutBox, Rect, Viewport};
use awv_render::{build_display_list_with, render, Canvas, Command, Fonts};

const MAX_PAGE_HEIGHT: u32 = 16384;
const MAX_TILE_HEIGHT: u32 = 2048;

/// A loaded page, painted on demand in horizontal strips.
pub struct Page {
    fonts: Fonts,
    list: Vec<Command>,
    scale: f32,
    width: u32,
    height: u32,
    links: Vec<(Rect, String)>,
    targets: Vec<(Rect, u32)>,
}

/// Areas of scriptable elements, outer ones first.
fn collect_targets(doc: &Document, b: &LayoutBox, out: &mut Vec<(Rect, u32)>) {
    let id_of = |n| doc.attribute(n, "data-awv").and_then(|v| v.parse::<u32>().ok());
    if let Some(id) = id_of(b.node) {
        out.push((b.border_box(), id));
    }
    for fragment in &b.text {
        let id = std::iter::successors(doc.parent(fragment.node), |&n| doc.parent(n)).find_map(id_of);
        if let Some(id) = id {
            out.push((fragment.rect, id));
        }
    }
    for child in &b.children {
        collect_targets(doc, child, out);
    }
}

/// Records the area of every word that sits inside an `<a href>`.
fn collect_links(doc: &Document, b: &LayoutBox, base: &str, out: &mut Vec<(Rect, String)>) {
    for fragment in &b.text {
        let link = std::iter::successors(doc.parent(fragment.node), |&n| doc.parent(n))
            .find(|&n| doc.tag_name(n) == Some("a"))
            .and_then(|n| doc.attribute(n, "href"))
            .and_then(|href| resolve_link(base, href));
        if let Some(url) = link {
            out.push((fragment.rect, url));
        }
    }
    for child in &b.children {
        collect_links(doc, child, base, out);
    }
}

impl Page {
    pub fn open(html: &str, base: &str, width: u32, min_height: u32, density: f32) -> Option<Page> {
        if !density.is_finite() || density <= 0.0 {
            return None;
        }
        let width = width.clamp(1, 4096);
        let fonts = Fonts::load().ok()?;
        let mut doc = awv_html::parse(html).ok()?;
        // Record each downloaded image's address and natural size for layout.
        for id in doc.elements_by_tag_name("img") {
            let Some(url) = images::source(&doc, id, base) else {
                continue;
            };
            let Some(bitmap) = images::get(&url) else {
                continue;
            };
            doc.set_attribute(id, "data-awv-img", &url).ok()?;
            doc.set_attribute(id, "data-w", &bitmap.width.to_string()).ok()?;
            doc.set_attribute(id, "data-h", &bitmap.height.to_string()).ok()?;
        }
        let viewport = Viewport {
            width: width as f32 / density,
            height: min_height as f32 / density,
        };
        let styles = awv_css::style_document_for(&doc, viewport.width);
        let layout = layout_with(&doc, &styles, viewport, &fonts);
        let list = build_display_list_with(&doc, &styles, &layout, &|id| {
            doc.attribute(id, "data-awv-img").and_then(images::get)
        });
        let height = ((layout.content_height * density).ceil() as u32)
            .max(min_height)
            .clamp(1, MAX_PAGE_HEIGHT);
        let mut links = Vec::new();
        let mut targets = Vec::new();
        if let Some(root) = &layout.root {
            collect_targets(&doc, root, &mut targets);
            collect_links(&doc, root, base, &mut links);
        }
        Some(Page {
            links,
            targets,
            fonts,
            list,
            scale: density,
            width,
            height,
        })
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// The innermost scriptable element under a point in device pixels.
    pub fn target_at(&self, x: f32, y: f32) -> Option<u32> {
        let (x, y) = (x / self.scale, y / self.scale);
        self.targets
            .iter()
            .rev()
            .find(|(r, _)| x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height)
            .map(|&(_, id)| id)
    }

    /// The link under a point given in device pixels.
    pub fn link_at(&self, x: f32, y: f32) -> Option<&str> {
        let (x, y) = (x / self.scale, y / self.scale);
        self.links
            .iter()
            .find(|(r, _)| x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height)
            .map(|(_, url)| url.as_str())
    }

    pub fn tile(&self, top: u32, height: u32) -> Option<Vec<u8>> {
        if top >= self.height || height == 0 {
            return None;
        }
        let height = height.min(self.height - top).min(MAX_TILE_HEIGHT);
        let mut canvas = Canvas::new(self.width, height);
        let scroll = top as f32 / self.scale;
        render(&mut canvas, &self.fonts, &self.list, scroll, self.scale);
        Some(canvas.pixels().to_vec())
    }
}
