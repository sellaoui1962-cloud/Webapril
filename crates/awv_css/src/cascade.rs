use crate::parser::{parse_declarations, parse_stylesheet, parse_stylesheet_for, Declaration, Stylesheet};
use crate::tokenizer::Token;
use crate::values::{Border, BorderStyle, Color, Edges, Length};
use awv_dom::{Document, NodeId};
use std::collections::HashMap;

const USER_AGENT: &str = "
head, script, style, title, meta, link, base, template { display: none }
html, body, div, p, h1, h2, h3, h4, h5, h6, ul, ol, li, dl, dt, dd, section, article,
header, footer, nav, main, aside, pre, blockquote, form, table, hr { display: block }
body { margin: 8px }
p, ul, ol, dl, pre { margin: 1em 0 }
h1 { font-size: 2em; margin: 0.67em 0 }
h2 { font-size: 1.5em; margin: 0.83em 0 }
h3 { font-size: 1.17em; margin: 1em 0 }
h1, h2, h3, h4, h5, h6, b, strong { font-weight: bold }
i, em { font-style: italic }
ul, ol { padding-left: 40px }
h4, h5, h6, tbody, thead, tfoot, tr, caption, figure, figcaption, details, summary, center,
address, fieldset { display: block }
svg, select, textarea, [hidden] { display: none }
a { color: #0b57d0 }
center { text-align: center }
button, awv-button, awv-field { display: inline-block; border: 1px solid #888; padding: 6px 10px; color: #222 }
button, awv-button { background: #e8e8ee }
awv-field { background: white }
";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Display {
    Block,
    Inline,
    InlineBlock,
    Flex,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// The side where the base direction starts.
    Start,
    Left,
    Right,
    Center,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Float {
    None,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Justify {
    Start,
    Center,
    End,
    Between,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LineHeight {
    Normal,
    Number(f32),
    Px(f32),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ComputedStyle {
    pub display: Display,
    pub color: Color,
    pub background_color: Color,
    pub font_size: f32,
    pub font_family: Vec<String>,
    pub font_weight: u16,
    pub italic: bool,
    /// Base direction is right to left.
    pub rtl: bool,
    pub align: Align,
    pub column: bool,
    pub wrap: bool,
    pub gap: f32,
    pub justify: Justify,
    pub visible: bool,
    /// `opacity: 0` here or on an ancestor.
    pub transparent: bool,
    pub float: Float,
    pub clear: bool,
    /// `position: absolute` or `fixed`.
    pub out_of_flow: bool,
    /// `top`, `right`, `bottom`, `left`.
    pub offsets: Edges<Length>,
    pub line_height: LineHeight,
    pub width: Length,
    pub height: Length,
    pub margin: Edges<Length>,
    pub padding: Edges<Length>,
    pub border: Edges<Border>,
}

impl ComputedStyle {
    fn initial() -> Self {
        ComputedStyle {
            display: Display::Inline,
            color: Color::BLACK,
            background_color: Color::TRANSPARENT,
            font_size: 16.0,
            font_family: vec!["serif".to_string()],
            font_weight: 400,
            italic: false,
            rtl: false,
            align: Align::Start,
            column: false,
            wrap: false,
            gap: 0.0,
            justify: Justify::Start,
            visible: true,
            transparent: false,
            float: Float::None,
            clear: false,
            out_of_flow: false,
            offsets: Edges::all(Length::Auto),
            line_height: LineHeight::Normal,
            width: Length::Auto,
            height: Length::Auto,
            margin: Edges::all(Length::Px(0.0)),
            padding: Edges::all(Length::Px(0.0)),
            border: Edges::all(Border::INITIAL),
        }
    }

    /// Initial values, with inherited properties taken from `parent`.
    fn inherit_from(parent: &ComputedStyle) -> Self {
        ComputedStyle {
            color: parent.color,
            font_size: parent.font_size,
            font_family: parent.font_family.clone(),
            font_weight: parent.font_weight,
            italic: parent.italic,
            rtl: parent.rtl,
            align: parent.align,
            visible: parent.visible,
            transparent: parent.transparent,
            line_height: parent.line_height,
            ..Self::initial()
        }
    }
}

/// Computed styles of all elements, in document order.
#[derive(Debug, Clone, Default)]
pub struct StyleTree {
    entries: Vec<(NodeId, ComputedStyle)>,
    /// Node-to-entry index keeps repeated style lookups constant-time.
    index: HashMap<NodeId, usize>,
}

impl StyleTree {
    /// Linear lookup; use [`StyleTree::iter`] when walking the whole tree.
    pub fn get(&self, id: NodeId) -> Option<&ComputedStyle> {
        self.index.get(&id).and_then(|&i| self.entries.get(i)).map(|(_, s)| s)
    }

    pub fn iter(&self) -> impl Iterator<Item = &(NodeId, ComputedStyle)> {
        self.entries.iter()
    }
}

/// Styles a document using the built-in sheet, its `<style>` elements and
/// `style` attributes.
pub fn style_document(doc: &Document) -> StyleTree {
    style_document_for(doc, 400.0)
}

/// Like [`style_document`], evaluating `@media` for a viewport `width`.
pub fn style_document_for(doc: &Document, width: f32) -> StyleTree {
    let user_agent = parse_stylesheet(USER_AGENT);
    let author: Vec<Stylesheet> = doc
        .elements_by_tag_name("style")
        .into_iter()
        .map(|id| parse_stylesheet_for(&doc.text_content(id), width))
        .collect();
    let mut tree = StyleTree::default();
    let mut root_size = None;
    let mut stack: Vec<(NodeId, ComputedStyle)> = vec![(doc.root(), ComputedStyle::initial())];
    while let Some((id, parent)) = stack.pop() {
        let style = if doc.tag_name(id).is_some() {
            let style = compute(doc, id, &parent, root_size, &user_agent, &author);
            root_size.get_or_insert(style.font_size);
            let index = tree.entries.len();
            tree.entries.push((id, style.clone()));
            tree.index.insert(id, index);
            style
        } else {
            parent
        };
        for &child in doc.children(id).iter().rev() {
            stack.push((child, style.clone()));
        }
    }
    tree
}

fn compute(
    doc: &Document,
    id: NodeId,
    parent: &ComputedStyle,
    root_size: Option<f32>,
    user_agent: &Stylesheet,
    author: &[Stylesheet],
) -> ComputedStyle {
    let inline = doc
        .attribute(id, "style")
        .map(parse_declarations)
        .unwrap_or_default();
    // Key: (important, author origin, inline, specificity, source order).
    let mut matched = Vec::new();
    let mut order = 0usize;
    let sheets = std::iter::once((false, user_agent)).chain(author.iter().map(|s| (true, s)));
    for (is_author, sheet) in sheets {
        for rule in &sheet.rules {
            let best = rule
                .selectors
                .iter()
                .filter(|s| s.matches(doc, id))
                .map(|s| s.specificity())
                .max();
            if let Some(specificity) = best {
                for d in &rule.declarations {
                    order += 1;
                    matched.push(((d.important, is_author, false, specificity, order), d));
                }
            }
        }
    }
    for d in &inline {
        order += 1;
        matched.push(((d.important, true, true, (0, 0, 0), order), d));
    }
    matched.sort_by_key(|(key, _)| *key);

    let mut style = ComputedStyle::inherit_from(parent);
    // The `dir` attribute applies first, so CSS `direction` can override it.
    match doc.attribute(id, "dir") {
        Some(v) if v.eq_ignore_ascii_case("rtl") => style.rtl = true,
        Some(v) if v.eq_ignore_ascii_case("ltr") => style.rtl = false,
        _ => {}
    }
    let rem = root_size.unwrap_or(16.0);
    // font-size goes first because `em` in other properties depends on it.
    for (_, d) in matched.iter().filter(|(_, d)| d.name == "font-size") {
        if let Some(size) = font_size(d, parent.font_size, rem) {
            style.font_size = size;
        }
    }
    let rem = root_size.unwrap_or(style.font_size);
    for (_, d) in matched.iter().filter(|(_, d)| d.name != "font-size") {
        apply(&mut style, parent, d, rem);
    }
    style
}

fn keyword(value: &[Token]) -> Option<String> {
    match value {
        [Token::Ident(k)] => Some(k.to_ascii_lowercase()),
        _ => None,
    }
}

fn font_size(d: &Declaration, parent: f32, rem: f32) -> Option<f32> {
    match keyword(&d.value).as_deref() {
        Some("inherit" | "unset") => return Some(parent),
        Some("initial" | "medium") => return Some(16.0),
        Some("small") => return Some(13.0),
        Some("large") => return Some(18.0),
        _ => {}
    }
    let [token] = d.value.as_slice() else {
        return None;
    };
    match Length::parse(token, parent, rem)? {
        Length::Px(v) if v >= 0.0 => Some(v),
        Length::Percent(p) if p >= 0.0 => Some(parent * p / 100.0),
        _ => None,
    }
}

/// Applies one declaration. Invalid values leave the style untouched.
fn apply(style: &mut ComputedStyle, parent: &ComputedStyle, d: &Declaration, rem: f32) {
    let word = keyword(&d.value);
    let word = word.as_deref();
    if let Some(global @ ("inherit" | "initial" | "unset")) = word {
        reset(style, parent, &d.name, global);
        return;
    }
    let em = style.font_size;
    let length = |t: &Token| Length::parse(t, em, rem);
    let size = |t: &Token| length(t).filter(|l| !l.is_negative());
    match d.name.as_str() {
        "display" => match word {
            Some("block") => style.display = Display::Block,
            Some("inline") => style.display = Display::Inline,
            Some("inline-block") => style.display = Display::InlineBlock,
            Some("none") => style.display = Display::None,
            Some("flex" | "inline-flex") => style.display = Display::Flex,
            _ => {}
        },
        "direction" => match word {
            Some("rtl") => style.rtl = true,
            Some("ltr") => style.rtl = false,
            _ => {}
        },
        "text-align" => match word {
            Some("left") => style.align = Align::Left,
            Some("right") => style.align = Align::Right,
            Some("center") => style.align = Align::Center,
            Some("start") => style.align = Align::Start,
            _ => {}
        },
        "flex-direction" => style.column = word.is_some_and(|w| w.starts_with("column")),
        "flex-wrap" => style.wrap = word.is_some_and(|w| w.starts_with("wrap")),
        "gap" | "column-gap" => {
            if let Some(Length::Px(v)) = d.value.first().and_then(size) {
                style.gap = v;
            }
        }
        "justify-content" => match word {
            Some("center" | "space-around" | "space-evenly") => style.justify = Justify::Center,
            Some("flex-end" | "end") => style.justify = Justify::End,
            Some("space-between") => style.justify = Justify::Between,
            Some("flex-start" | "start") => style.justify = Justify::Start,
            _ => {}
        },
        "visibility" => match word {
            Some("hidden" | "collapse") => style.visible = false,
            Some("visible") => style.visible = true,
            _ => {}
        },
        "opacity" => {
            if let [Token::Number(n)] = d.value.as_slice() {
                style.transparent = parent.transparent || *n <= 0.01;
            }
        }
        "float" => match word {
            Some("left") => style.float = Float::Left,
            Some("right") => style.float = Float::Right,
            Some("none") => style.float = Float::None,
            _ => {}
        },
        "clear" => style.clear = word.is_some_and(|w| w != "none"),
        "position" => style.out_of_flow = matches!(word, Some("absolute" | "fixed")),
        "top" | "right" | "bottom" | "left" => {
            if let (Some(slot), [t]) = (style.offsets.side_mut(&d.name), d.value.as_slice()) {
                if let Some(l) = length(t) {
                    *slot = l;
                }
            }
        }
        "color" => {
            if let Some(c) = Color::parse(&d.value) {
                style.color = c;
            }
        }
        // `background` supports a single color only.
        "background-color" | "background" => {
            if let Some(c) = Color::parse(&d.value) {
                style.background_color = c;
            }
        }
        "font-family" => {
            let families: Vec<String> = d
                .value
                .split(|t| *t == Token::Comma)
                .filter_map(|part| {
                    let words: Vec<&str> = part
                        .iter()
                        .filter_map(|t| match t {
                            Token::Ident(s) | Token::Str(s) => Some(s.as_str()),
                            _ => None,
                        })
                        .collect();
                    (!words.is_empty()).then(|| words.join(" "))
                })
                .collect();
            if !families.is_empty() {
                style.font_family = families;
            }
        }
        "font-weight" => match (word, d.value.as_slice()) {
            (Some("normal"), _) => style.font_weight = 400,
            (Some("bold"), _) => style.font_weight = 700,
            (_, [Token::Number(n)]) if (1.0..=1000.0).contains(n) => {
                style.font_weight = *n as u16;
            }
            _ => {}
        },
        "font-style" => match word {
            Some("normal") => style.italic = false,
            Some("italic" | "oblique") => style.italic = true,
            _ => {}
        },
        "line-height" => match d.value.as_slice() {
            _ if word == Some("normal") => style.line_height = LineHeight::Normal,
            [Token::Number(n)] if *n >= 0.0 => style.line_height = LineHeight::Number(*n),
            [t] => match size(t) {
                Some(Length::Px(v)) => style.line_height = LineHeight::Px(v),
                Some(Length::Percent(p)) => style.line_height = LineHeight::Px(em * p / 100.0),
                _ => {}
            },
            _ => {}
        },
        "width" | "height" => {
            if let [t] = d.value.as_slice() {
                if let Some(l) = size(t) {
                    if d.name == "width" {
                        style.width = l;
                    } else {
                        style.height = l;
                    }
                }
            }
        }
        "margin" => {
            let values: Option<Vec<Length>> = d.value.iter().map(length).collect();
            if let Some(e) = values.and_then(|v| Edges::from_list(&v)) {
                style.margin = e;
            }
        }
        "padding" => {
            let values: Option<Vec<Length>> = d
                .value
                .iter()
                .map(|t| size(t).filter(|l| *l != Length::Auto))
                .collect();
            if let Some(e) = values.and_then(|v| Edges::from_list(&v)) {
                style.padding = e;
            }
        }
        "border" => {
            if let Some(b) = border(&d.value, em, rem) {
                style.border = Edges::all(b);
            }
        }
        name => {
            let [t] = d.value.as_slice() else {
                // Only per-side border shorthands take several values here.
                if let Some(side) = name.strip_prefix("border-") {
                    if let (Some(slot), Some(b)) =
                        (style.border.side_mut(side), border(&d.value, em, rem))
                    {
                        *slot = b;
                    }
                }
                return;
            };
            if let Some(side) = name.strip_prefix("margin-") {
                if let (Some(slot), Some(l)) = (style.margin.side_mut(side), length(t)) {
                    *slot = l;
                }
            } else if let Some(side) = name.strip_prefix("padding-") {
                let value = size(t).filter(|l| *l != Length::Auto);
                if let (Some(slot), Some(l)) = (style.padding.side_mut(side), value) {
                    *slot = l;
                }
            } else if let Some(rest) = name.strip_prefix("border-") {
                if let Some(slot) = style.border.side_mut(rest) {
                    if let Some(b) = border(&d.value, em, rem) {
                        *slot = b;
                    }
                    return;
                }
                let (only, property) = match rest.split_once('-') {
                    Some((side, property)) => (Some(side), property),
                    None => (None, rest),
                };
                let mut sides: Vec<&mut Border> = match only {
                    Some(side) => style.border.side_mut(side).into_iter().collect(),
                    None => vec![
                        &mut style.border.top,
                        &mut style.border.right,
                        &mut style.border.bottom,
                        &mut style.border.left,
                    ],
                };
                match property {
                    "width" => {
                        if let Some(Length::Px(w)) = size(t) {
                            sides.iter_mut().for_each(|b| b.width = w);
                        }
                    }
                    "style" => {
                        if let Some(s) = word.and_then(border_style) {
                            sides.iter_mut().for_each(|b| b.style = s);
                        }
                    }
                    "color" => {
                        if let Some(c) = Color::parse(&d.value) {
                            sides.iter_mut().for_each(|b| b.color = Some(c));
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

fn border_style(word: &str) -> Option<BorderStyle> {
    match word {
        "none" => Some(BorderStyle::None),
        "solid" => Some(BorderStyle::Solid),
        "dashed" => Some(BorderStyle::Dashed),
        "dotted" => Some(BorderStyle::Dotted),
        _ => None,
    }
}

/// Parses `width style color` in any order.
fn border(value: &[Token], em: f32, rem: f32) -> Option<Border> {
    let mut border = Border::INITIAL;
    let mut rest = value;
    while let Some(first) = rest.first() {
        let len = match first {
            Token::Function(_) => rest.iter().position(|t| *t == Token::Close(')'))? + 1,
            _ => 1,
        };
        let part = &rest[..len];
        if let Some(s) = keyword(part).as_deref().and_then(border_style) {
            border.style = s;
        } else if let Some(c) = Color::parse(part) {
            border.color = Some(c);
        } else {
            match Length::parse(first, em, rem)? {
                Length::Px(w) if w >= 0.0 => border.width = w,
                _ => return None,
            }
        }
        rest = &rest[len..];
    }
    Some(border)
}

/// Handles `inherit`, `initial` and `unset`. Per-side longhands are not covered.
fn reset(style: &mut ComputedStyle, parent: &ComputedStyle, name: &str, global: &str) {
    let inherited = matches!(
        name,
        "color" | "direction" | "font-family" | "font-weight" | "font-style" | "line-height"
    );
    let from = if global == "inherit" || (global == "unset" && inherited) {
        parent.clone()
    } else {
        ComputedStyle::initial()
    };
    match name {
        "display" => style.display = from.display,
        "color" => style.color = from.color,
        "direction" => style.rtl = from.rtl,
        "background" | "background-color" => style.background_color = from.background_color,
        "font-family" => style.font_family = from.font_family,
        "font-weight" => style.font_weight = from.font_weight,
        "font-style" => style.italic = from.italic,
        "line-height" => style.line_height = from.line_height,
        "width" => style.width = from.width,
        "height" => style.height = from.height,
        "margin" => style.margin = from.margin,
        "padding" => style.padding = from.padding,
        "border" => style.border = from.border,
        _ => {}
    }
}
