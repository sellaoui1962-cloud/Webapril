use awv_css::{parse_stylesheet, style_document, Color, ComputedStyle, Display, Length};

/// Style of the element with id="t".
fn styled(html: &str) -> ComputedStyle {
    let doc = awv_html::parse(html).unwrap();
    let id = doc
        .descendants(doc.root())
        .into_iter()
        .find(|&n| doc.attribute(n, "id") == Some("t"))
        .unwrap();
    style_document(&doc).get(id).unwrap().clone()
}

#[test]
fn parses_rules_and_skips_unsupported_ones() {
    let sheet = parse_stylesheet(
        "@import 'x'; @media print { p { color: red } } a:hover { color: red } \
         /* c */ div > p.x, #y { color: blue; broken; margin: 0 !important }",
    );
    assert_eq!(sheet.rules.len(), 1);
    assert_eq!(sheet.rules[0].selectors.len(), 2);
    assert_eq!(sheet.rules[0].declarations.len(), 2);
    assert!(sheet.rules[0].declarations[1].important);
    assert_eq!(sheet.rules[0].selectors[0].specificity(), (0, 1, 2));
    assert_eq!(sheet.rules[0].selectors[1].specificity(), (1, 0, 0));
}

#[test]
fn cascade_order() {
    let red = Color::rgb(255, 0, 0);
    let blue = Color::rgb(0, 0, 255);
    let page = |css: &str, inline: &str| {
        styled(&format!(
            "<style>{css}</style><p id=t class=c style='{inline}'>x</p>"
        ))
        .color
    };
    assert_eq!(page("p { color: red } p { color: blue }", ""), blue);
    assert_eq!(page(".c { color: red } p { color: blue }", ""), red);
    assert_eq!(page("#t { color: red }", "color: blue"), blue);
    assert_eq!(page("p { color: red !important }", "color: blue"), red);
    assert_eq!(page("p { color: red; color: nonsense }", ""), red);
}

#[test]
fn combinators_and_attributes() {
    let html = "<style>div p { width: 1px } div > p { height: 2px }
        h1 + p { color: red } h1 ~ p[id=t] { background: #0f0 }</style>
        <div><h1>a</h1><span></span><p id=t>b</p></div>";
    let s = styled(html);
    assert_eq!(s.width, Length::Px(1.0));
    assert_eq!(s.height, Length::Px(2.0));
    assert_eq!(s.color, Color::BLACK);
    assert_eq!(s.background_color, Color::rgb(0, 255, 0));
}

#[test]
fn inheritance_and_units() {
    let s = styled(
        "<style>div { font-size: 20px; color: #123456; margin: 4px }</style>\
         <div><span id=t style='font-size: 150%; padding: 1em 2rem'>x</span></div>",
    );
    assert_eq!(s.font_size, 30.0);
    assert_eq!(s.color, Color::rgb(0x12, 0x34, 0x56));
    assert_eq!(s.margin.top, Length::Px(0.0));
    assert_eq!(s.padding.top, Length::Px(30.0));
    assert_eq!(s.padding.left, Length::Px(32.0));
}

#[test]
fn borders_fonts_and_user_agent_defaults() {
    let s = styled(
        "<h1 id=t style=\"border: 2px solid rgb(1, 2, 3); border-left-width: 9px; \
         border-top: dashed; font-family: 'Noto Sans', serif\">x</h1>",
    );
    assert_eq!(s.display, Display::Block);
    assert_eq!(s.font_size, 32.0);
    assert_eq!(s.font_weight, 700);
    assert_eq!(s.border.right.width, 2.0);
    assert_eq!(s.border.right.color, Some(Color::rgb(1, 2, 3)));
    assert_eq!(s.border.top.width, 3.0);
    assert_eq!(s.border.left.width, 9.0);
    assert_eq!(s.font_family, ["Noto Sans", "serif"]);
}

#[test]
fn malformed_css_does_not_panic() {
    let input = "p { color: rgb(1,2 ; } [a= { \"é\\ } #12 { } @x { { ";
    for (end, _) in input.char_indices() {
        parse_stylesheet(&input[..end]);
    }
}

#[test]
fn style_tree_index_keeps_every_element_lookupable() {
    let doc = awv_html::parse(
        "<main id='root'><section id='a'><p id='b'>text</p></section><aside id='c'></aside></main>",
    )
    .unwrap();
    let styles = style_document(&doc);
    let elements = doc
        .descendants(doc.root())
        .into_iter()
        .filter(|&node| doc.tag_name(node).is_some())
        .collect::<Vec<_>>();

    assert_eq!(styles.iter().count(), elements.len());
    for node in elements {
        assert!(styles.get(node).is_some());
    }
}
