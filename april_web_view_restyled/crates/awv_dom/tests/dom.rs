use awv_dom::Document;

#[test]
fn append_move_and_insert() {
    let mut d = Document::new();
    let a = d.create_element("div").unwrap();
    let b = d.create_element("p").unwrap();
    let c = d.create_element("span").unwrap();
    d.append_child(d.root(), a).unwrap();
    d.append_child(a, b).unwrap();
    d.insert_before(c, b).unwrap();
    assert_eq!(d.children(a), &[c, b]);
    d.append_child(a, c).unwrap();
    assert_eq!(d.children(a), &[b, c]);
    d.detach(b).unwrap();
    assert_eq!(d.parent(b), None);
    assert_eq!(d.children(a), &[c]);
}

#[test]
fn rejects_cycles_and_bad_parents() {
    let mut d = Document::new();
    let a = d.create_element("div").unwrap();
    let b = d.create_element("div").unwrap();
    let t = d.create_text("x");
    d.append_child(a, b).unwrap();
    assert!(d.append_child(b, a).is_err());
    assert!(d.append_child(a, a).is_err());
    assert!(d.append_child(t, b).is_err());
    assert!(d.create_element("bad name").is_err());
}

#[test]
fn attributes_and_text() {
    let mut d = Document::new();
    let a = d.create_element("A").unwrap();
    d.set_attribute(a, "HREF", "/x").unwrap();
    d.set_attribute(a, "href", "/y").unwrap();
    assert_eq!(d.attributes(a).len(), 1);
    assert_eq!(d.attribute(a, "Href"), Some("/y"));
    d.remove_attribute(a, "href").unwrap();
    assert_eq!(d.attribute(a, "href"), None);
    d.append_text(a, "Hello ").unwrap();
    d.append_text(a, "April").unwrap();
    assert_eq!(d.children(a).len(), 1);
    assert_eq!(d.text_content(a), "Hello April");
}
