use awv_core::{AwvError, Limits};
use awv_html::{parse, parse_with_limits, serialize, Token, Tokenizer};

fn body(input: &str) -> String {
    let out = serialize(&parse(input).unwrap());
    let start = out.find("<body>").unwrap() + "<body>".len();
    let end = out.rfind("</body>").unwrap();
    out[start..end].to_string()
}

#[test]
fn tokenizes_tags_and_attributes() {
    let tokens: Vec<Token> = Tokenizer::new("<A x=1 y='2' x=3 z/>hi</a>").collect();
    let Token::StartTag {
        name,
        attributes,
        self_closing,
    } = &tokens[0]
    else {
        panic!("expected start tag");
    };
    assert_eq!(name, "a");
    assert!(*self_closing);
    let pairs: Vec<_> = attributes
        .iter()
        .map(|a| (a.name.as_str(), a.value.as_str()))
        .collect();
    assert_eq!(pairs, [("x", "1"), ("y", "2"), ("z", "")]);
    assert_eq!(tokens[1], Token::Text("hi".into()));
    assert_eq!(tokens[2], Token::EndTag("a".into()));
}

#[test]
fn builds_the_milestone_tree() {
    let doc = parse(
        "<!DOCTYPE html>\n<html>\n<head>\n<title>April Web View</title>\n</head>\n<body>\n<h1>Hello April</h1>\n<p>Independent Rust Web Engine</p>\n</body>\n</html>",
    )
    .unwrap();
    for tag in ["html", "head", "title", "body", "h1", "p"] {
        assert_eq!(doc.elements_by_tag_name(tag).len(), 1, "{tag}");
    }
    let h1 = doc.elements_by_tag_name("h1")[0];
    assert_eq!(doc.text_content(h1), "Hello April");
    assert_eq!(doc.parent(h1), Some(doc.elements_by_tag_name("body")[0]));
}

#[test]
fn adds_implied_structure() {
    assert_eq!(
        serialize(&parse("hi").unwrap()),
        "<html><head></head><body>hi</body></html>"
    );
}

#[test]
fn recovers_from_malformed_input() {
    assert_eq!(body("<p>a<p>b</div>"), "<p>a</p><p>b</p>");
    assert_eq!(body("<ul><li>1<li>2</ul>x"), "<ul><li>1</li><li>2</li></ul>x");
    assert_eq!(body("<div><b>x</div>y"), "<div><b>x</b></div>y");
    assert_eq!(body("a < b"), "a &lt; b");
    assert_eq!(body("ok<div class=\"x"), "ok");
}

#[test]
fn handles_entities_void_and_raw_text() {
    assert_eq!(body("&amp;&#x41;&#0;&bogus;"), "&amp;A\u{FFFD}&amp;bogus;");
    assert_eq!(body("a<br>b"), "a<br>b");
    let script = "<script>if (a<b && c) \"</p>\"</script>";
    assert!(serialize(&parse(script).unwrap()).contains(script));
}

#[test]
fn round_trip_is_stable() {
    for input in [
        "<!DOCTYPE html><!--c--><p title='a\"b'>x&nbsp;y</p>",
        "<pre>\n\nline</pre>",
        "<textarea></p>&lt;</textarea>",
        "<meta charset=utf-8><template><div>t</div></template>",
    ] {
        let once = serialize(&parse(input).unwrap());
        assert_eq!(serialize(&parse(&once).unwrap()), once, "{input}");
    }
}

#[test]
fn enforces_limits() {
    let small = Limits {
        max_input_bytes: 4,
        ..Limits::default()
    };
    assert!(matches!(
        parse_with_limits("12345", small),
        Err(AwvError::InputTooLarge { .. })
    ));
    let deep = "<div>".repeat(5000);
    let doc = parse(&deep).unwrap();
    assert_eq!(doc.elements_by_tag_name("div").len(), 5000);
}

#[test]
fn survives_truncated_and_non_ascii_input() {
    let input = "<!DOCTYPE é><a b='ü'>日本&é;</a><!-- x --><script>ñ</scr";
    for (end, _) in input.char_indices() {
        parse(&input[..end]).unwrap();
    }
}
