use awv_layout::{layout_document, Layout, LayoutBox, Viewport};

fn run(html: &str) -> (awv_dom::Document, Layout) {
    let doc = awv_html::parse(html).unwrap();
    let styles = awv_css::style_document(&doc);
    let viewport = Viewport {
        width: 800.0,
        height: 600.0,
    };
    let layout = layout_document(&doc, &styles, viewport);
    (doc, layout)
}

fn get<'a>(doc: &awv_dom::Document, layout: &'a Layout, id: &str) -> &'a LayoutBox {
    let node = doc
        .descendants(doc.root())
        .into_iter()
        .find(|&n| doc.attribute(n, "id") == Some(id))
        .unwrap();
    layout.root.as_ref().unwrap().find(node).unwrap()
}

#[test]
fn stacks_blocks_and_collapses_sibling_margins() {
    let (d, l) = run("<body style='margin:0'>\
        <div id=a style='height:10px;margin:5px 0'></div>\n\
        <div id=b style='height:10px;margin:8px 0'></div>");
    assert_eq!(get(&d, &l, "a").content.y, 5.0);
    assert_eq!(get(&d, &l, "b").content.y, 23.0);
}

#[test]
fn box_model_and_centering() {
    let (d, l) = run("<div id=a style='padding:10px;border:2px solid'></div>\
        <div id=b style='width:50%;margin:0 auto'></div>");
    let a = get(&d, &l, "a");
    assert_eq!(a.content.x, 20.0);
    assert_eq!(a.content.width, 760.0);
    assert_eq!(a.border_box().width, 784.0);
    let b = get(&d, &l, "b");
    assert_eq!(b.content.width, 392.0);
    assert_eq!(b.content.x, 204.0);
}

#[test]
fn wraps_words() {
    let (d, l) = run("<div id=a style='width:100px;font-size:10px'>\
        aaaa bbbb <b></b>cccc dddd eeee</div>");
    let a = get(&d, &l, "a");
    assert_eq!(a.text.len(), 5);
    assert_eq!(a.text[3].rect.y, a.text[0].rect.y);
    assert!(a.text[4].rect.y > a.text[0].rect.y);
    assert_eq!(a.text[4].rect.x, a.content.x);
    assert!((a.content.height - 24.0).abs() < 0.01);
}

#[test]
fn line_breaks_and_hidden_content() {
    let (d, l) = run("<div id=a style='font-size:10px'>x<br>y\
        <span style='display:none'>no</span></div>");
    let a = get(&d, &l, "a");
    assert_eq!(a.text.len(), 2);
    assert!(a.text[1].rect.y > a.text[0].rect.y);
}

#[test]
fn scroll_range() {
    let (_, l) = run("<body style='margin:0'><div style='height:2000px'></div>");
    assert_eq!(l.content_height, 2000.0);
    assert_eq!(l.max_scroll_y(), 1400.0);
    assert_eq!(l.clamp_scroll(-5.0), 0.0);
    assert_eq!(l.clamp_scroll(9999.0), 1400.0);
}

#[test]
fn deep_documents_do_not_overflow() {
    let (_, l) = run(&"<div>".repeat(2000));
    assert!(l.root.is_some());
}

#[test]
fn right_to_left_line_starts_at_the_right() {
    let (d, l) = run("<div id=a dir=rtl style='font-size:10px'>مرحبا بكم</div>");
    let a = get(&d, &l, "a");
    assert_eq!(a.text[0].text, "بكم");
    assert_eq!(a.text[1].text, "مرحبا");
    assert!(a.text[0].rtl && a.text[1].rtl);
    let right = a.text[1].rect.x + a.text[1].rect.width;
    assert_eq!(right, a.content.x + a.content.width);
}

#[test]
fn arabic_inside_left_to_right_text_is_reordered() {
    let (d, l) = run("<div id=a>a مرحبا بكم b</div>");
    let words: Vec<&str> = get(&d, &l, "a")
        .text
        .iter()
        .map(|f| f.text.as_str())
        .collect();
    assert_eq!(words, ["a", "بكم", "مرحبا", "b"]);
}

#[test]
fn flex_and_inline_blocks_share_a_row() {
    for display in ["flex", "block"] {
        let (d, l) = run(&format!(
            "<body style='margin:0'><div style='display:{display}'>\
             <div id=a style='display:inline-block'>aa</div>\
             <div id=b style='display:inline-block'>bb</div></div>"
        ));
        let (a, b) = (get(&d, &l, "a"), get(&d, &l, "b"));
        assert_eq!(a.content.y, b.content.y, "{display}");
        assert!(b.content.x >= a.content.x + a.content.width, "{display}");
    }
}

#[test]
fn media_queries_and_centering() {
    let (d, l) = run("<style>@media (min-width: 600px) { #a { width: 100px } }\
        @media print { #a { width: 5px } }</style><body style='margin:0'>\
        <div id=a style='text-align:center'>x</div>");
    let a = get(&d, &l, "a");
    // The test styles for the default 400px, so neither block applies.
    assert_eq!(a.content.width, 800.0);
    assert!(a.text[0].rect.x > 390.0);
}

#[test]
fn images_take_space_and_fit_their_container() {
    let (d, l) = run("<body style='margin:0'>\
        <div id=a><img width=100 height=50></div>\
        <div id=b style='width:200px'><img data-w=400 data-h=100></div>");
    let a = get(&d, &l, "a");
    assert_eq!((a.text[0].rect.width, a.content.height), (100.0, 50.0));
    let b = get(&d, &l, "b");
    assert_eq!((b.text[0].rect.width, b.text[0].rect.height), (200.0, 50.0));
}

#[test]
fn hidden_and_absolute_content_does_not_intrude() {
    let (d, l) = run("<body style='margin:0'>\
        <div style='position:absolute;top:500px'>abs</div>\
        <div id=a style='visibility:hidden'>no</div>\
        <div id=b style='height:5px'>tall</div><div id=c>next</div>");
    assert_eq!(get(&d, &l, "a").content.y, 0.0);
    assert!(get(&d, &l, "a").text.is_empty());
    let (b, c) = (get(&d, &l, "b"), get(&d, &l, "c"));
    assert!(c.content.y >= b.content.y + b.content.height && b.content.height > 5.0);
}

#[test]
fn text_flows_beside_a_float() {
    let (d, l) = run("<body style='margin:0'><div id=a>\
        <div id=fl style='float:left;width:100px;height:50px'></div>text</div>");
    let a = get(&d, &l, "a");
    let fl = get(&d, &l, "fl");
    assert_eq!(fl.content.x, 0.0);
    assert_eq!(fl.content.width, 100.0);
    assert_eq!(a.text[0].rect.x, 100.0);
    assert!(a.content.height >= 50.0);
}

#[test]
fn right_float_keeps_exact_css_width_and_text_wraps_before_it() {
    let (d, l) = run("<body style='margin:0'><div id=a>\
        <div id=fl style='float:right;width:120px;height:50px'></div>text</div>");
    let a = get(&d, &l, "a");
    let fl = get(&d, &l, "fl");
    assert_eq!(fl.content.width, 120.0);
    assert_eq!(fl.content.x + fl.content.width, 800.0);
    assert!(a.text[0].rect.x + a.text[0].rect.width <= fl.content.x);
    assert!(a.content.height >= 50.0);
}
