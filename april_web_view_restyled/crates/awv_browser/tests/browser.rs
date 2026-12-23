use awv_browser::{resolve_input, resolve_link, History};

#[test]
fn resolves_addresses_searches_and_links() {
    assert_eq!(resolve_input("example.com"), "https://example.com/");
    assert_eq!(resolve_input("http://a.b/c"), "http://a.b/c");
    assert!(resolve_input("rust lang").contains("q=rust+lang"));
    assert!(resolve_input("javascript:alert(1)").starts_with("https://html.duckduckgo.com/"));
    assert_eq!(
        resolve_link("https://a.com/x/y", "../z").as_deref(),
        Some("https://a.com/z")
    );
    assert_eq!(resolve_link("https://a.com/", "javascript:1"), None);
}

#[test]
fn history_moves_and_truncates() {
    let mut h = History::new();
    h.visit("a");
    h.visit("b");
    assert_eq!(h.back().as_deref(), Some("a"));
    assert_eq!(h.back(), None);
    assert_eq!(h.forward().as_deref(), Some("b"));
    h.back();
    h.visit("c");
    assert!(!h.can_forward() && h.can_back());
}
