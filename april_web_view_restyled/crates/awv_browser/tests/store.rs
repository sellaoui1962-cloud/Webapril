use awv_browser::command;

#[test]
fn bookmarks_history_and_private_mode() {
    assert_eq!(command("bookmark", "https://a.com/"), "1");
    assert_eq!(command("bookmarks", ""), "https://a.com/");
    assert_eq!(command("bookmark", "https://a.com/"), "0");
    command("record", "https://a.com/");
    command("private", "1");
    command("record", "https://secret.com/");
    assert_eq!(command("history", ""), "https://a.com/");
    command("clear", "");
    assert_eq!(command("history", ""), "");
    assert_eq!(command("level", "2"), "2");
    assert_eq!(command("level", "9"), "2");
}
