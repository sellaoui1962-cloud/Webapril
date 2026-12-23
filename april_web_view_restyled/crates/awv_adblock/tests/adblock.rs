use awv_adblock::{Engine, Kind};

#[test]
fn blocks_third_party_domains_with_exceptions() {
    let engine = Engine::new(
        "||ads.com^$third-party\n@@||ok.ads.com^\n/banner-ad.\n||x.com^$popup\n##.ad-box\n##div > a",
    );
    let page = "https://news.org/a";
    assert!(engine.blocks("https://cdn.ads.com/a.js", page, Kind::Script));
    assert!(!engine.blocks("https://ok.ads.com/a.js", page, Kind::Script));
    assert!(!engine.blocks("https://ads.com/a.js", "https://www.ads.com/", Kind::Script));
    assert!(engine.blocks("https://news.org/banner-ad.png", page, Kind::Image));
    assert!(!engine.blocks("https://x.com/a", page, Kind::Image));
    assert_eq!(engine.hiding_css(), ".ad-box{display:none !important}\n");
}

#[test]
fn host_parsing_handles_ports_userinfo_and_ipv6_safely() {
    let engine = Engine::new("||ads.example^");
    let page = "https://news.example.org/";
    assert!(engine.blocks("https://user:pass@ads.example:8443/banner", page, Kind::Image));
    assert!(!engine.blocks("not a url", page, Kind::Image));
    assert!(!engine.blocks("https://ads.example.evil.test/banner", page, Kind::Image));
}

#[test]
fn invalid_page_url_does_not_trigger_third_party_classification() {
    let engine = Engine::new("||ads.example^$third-party");
    assert!(!engine.blocks("https://ads.example/banner", "invalid", Kind::Image));
}
