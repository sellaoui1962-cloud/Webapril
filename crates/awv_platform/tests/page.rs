use awv_platform::Page;

#[test]
fn opens_and_paints_strips() {
    let page = Page::open("<div style='height:100px'>x</div>", "awv:home", 200, 0, 2.0).unwrap();
    assert!(page.height() >= 200);
    assert_eq!(page.tile(0, 50).unwrap().len(), 200 * 50 * 4);
    assert!(page.tile(page.height(), 50).is_none());
    assert!(Page::open("x", "awv:home", 200, 0, 0.0).is_none());
}

#[test]
fn finds_links_under_a_point() {
    let html = "<body style='margin:0'><a href='/next'>go</a>";
    let page = Page::open(html, "https://a.com/", 200, 0, 1.0).unwrap();
    assert_eq!(page.link_at(2.0, 5.0), Some("https://a.com/next"));
    assert_eq!(page.link_at(150.0, 5.0), None);
}
