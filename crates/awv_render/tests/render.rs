use awv_css::Color;
use awv_layout::{layout_with, Rect, Viewport};
use awv_render::{build_display_list, render, Canvas, Command, Fonts};

fn draw(html: &str) -> (Vec<Command>, Canvas) {
    let fonts = Fonts::load().unwrap();
    let doc = awv_html::parse(html).unwrap();
    let styles = awv_css::style_document(&doc);
    let viewport = Viewport {
        width: 100.0,
        height: 100.0,
    };
    let layout = layout_with(&doc, &styles, viewport, &fonts);
    let list = build_display_list(&doc, &styles, &layout);
    let mut canvas = Canvas::new(100, 100);
    render(&mut canvas, &fonts, &list, 0.0, 1.0);
    (list, canvas)
}

#[test]
fn paints_backgrounds_and_borders() {
    let (_, canvas) = draw(
        "<body style='margin:0'>\
         <div style='height:20px;background:blue;border:4px solid red'></div>",
    );
    assert_eq!(canvas.pixel(1, 1), Some(Color::rgb(255, 0, 0)));
    assert_eq!(canvas.pixel(50, 10), Some(Color::rgb(0, 0, 255)));
    assert_eq!(canvas.pixel(50, 50), Some(Color::rgb(255, 255, 255)));
}

#[test]
fn paints_text_in_the_element_color() {
    let (list, canvas) = draw("<body style='margin:0'><b style='color:red'>HHH</b>");
    assert!(list
        .iter()
        .any(|c| matches!(c, Command::Text { text, bold: true, .. } if text == "HHH")));
    let reddish = (0..100u32)
        .flat_map(|x| (0..30u32).map(move |y| (x, y)))
        .filter_map(|(x, y)| canvas.pixel(x, y))
        .any(|p| p.r == 255 && p.g < 100);
    assert!(reddish);
}

#[test]
fn blends_clips_and_encodes() {
    let mut canvas = Canvas::new(4, 4);
    let half_black = Color {
        r: 0,
        g: 0,
        b: 0,
        a: 128,
    };
    let huge = Rect {
        x: -1e9,
        y: -1e9,
        width: 2e9,
        height: 2e9,
    };
    canvas.fill_rect(huge, half_black);
    assert_eq!(canvas.pixel(3, 3), Some(Color::rgb(127, 127, 127)));
    let mut bytes = Vec::new();
    canvas.write_png(&mut bytes).unwrap();
    assert!(bytes.starts_with(b"\x89PNG"));
}

#[test]
fn arabic_letters_are_joined() {
    use awv_layout::TextMeasurer;
    let fonts = Fonts::load().unwrap();
    let doc = awv_html::parse("<p id=a>x</p>").unwrap();
    let styles = awv_css::style_document(&doc);
    let (_, style) = styles.iter().next().unwrap();
    // Initial and medial forms of beh are much narrower than the isolated form.
    assert!(fonts.width("ببب", style) < fonts.width("ب", style) * 2.5);
}
