use awv_platform::Page;

#[test]
fn opens_and_paints_strips() {
    let page = Page::open("<div style='height:100px'>x</div>", 200, 0, 2.0).unwrap();
    assert!(page.height() >= 200);
    assert_eq!(page.tile(0, 50).unwrap().len(), 200 * 50 * 4);
    assert!(page.tile(page.height(), 50).is_none());
    assert!(Page::open("x", 200, 0, 0.0).is_none());
}
