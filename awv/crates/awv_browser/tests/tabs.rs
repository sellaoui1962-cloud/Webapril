use awv_browser::{Tabs, HOME};

#[test]
fn tabs_keep_separate_histories() {
    let mut tabs = Tabs::new();
    tabs.history().visit("a");
    assert!(tabs.open());
    assert_eq!((tabs.count(), tabs.address(1)), (2, HOME));
    tabs.history().visit("b");
    tabs.select(0);
    assert_eq!(tabs.history().current(), Some("a"));
    tabs.close(0);
    assert_eq!((tabs.count(), tabs.address(0)), (1, "b"));
    tabs.close(0);
    assert_eq!((tabs.count(), tabs.address(0)), (1, HOME));
}
