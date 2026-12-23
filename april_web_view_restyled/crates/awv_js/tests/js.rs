use awv_js::Runtime;

fn start(html: &str) -> Runtime {
    let doc = awv_html::parse(html).unwrap();
    Runtime::start(&doc, "https://a.com/p").unwrap()
}

/// The `data-awv` id written just after `id="name"`.
fn id_of(html: &str, name: &str) -> u32 {
    let rest = &html[html.find(&format!("id=\"{name}\"")).unwrap()..];
    let rest = &rest[rest.find("data-awv=\"").unwrap() + 10..];
    rest[..rest.find('"').unwrap()].parse().unwrap()
}

#[test]
fn scripts_change_the_page_and_handle_clicks() {
    let mut js = start(
        "<p id=a>old</p><button id=b>go</button><script>
        const a = document.getElementById('a');
        a.innerHTML = '<b>new</b>';
        let n = 0;
        document.querySelector('#b').addEventListener('click', () => { a.textContent = `n=${++n}`; });
        </script>",
    );
    let html = js.html().unwrap();
    assert!(html.contains("<b data-awv="));
    js.click(id_of(&html, "b"));
    assert!(js.html().unwrap().contains(">n=1</p>"));
}

#[test]
fn endless_loops_stop_and_later_scripts_run() {
    let mut js = start("<script>while (true) {}</script><script>alert('ok')</script>");
    assert_eq!(js.take_alert().as_deref(), Some("ok"));
}

#[test]
fn forms_submit_with_get() {
    let mut js = start("<form action='/s'><input id=q name=q></form>");
    let id = id_of(&js.html().unwrap(), "q");
    assert_eq!(js.field_value(id).as_deref(), Some(""));
    js.set_value(id, "a b");
    assert_eq!(js.take_navigation().as_deref(), Some("/s?q=a%20b"));
}
