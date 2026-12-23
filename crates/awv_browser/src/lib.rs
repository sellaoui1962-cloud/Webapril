//! Address handling, history and page loading.

pub mod images;
mod store;

use awv_adblock::Kind;
pub use store::command;
use url::Url;

pub const HOME: &str = "awv:home";
const SEARCH: &str = "https://html.duckduckgo.com/html/";
const PAGE_LIMIT: u64 = 4 * 1024 * 1024;
const SHEET_LIMIT: u64 = 512 * 1024;
const MAX_SHEETS: usize = 6;
const SCRIPT_LIMIT: u64 = 512 * 1024;
const MAX_SCRIPTS: usize = 8;

/// Turns address bar text into a URL, or into a search for it.
pub fn resolve_input(input: &str) -> String {
    let input = input.trim();
    if input.is_empty() || input == HOME {
        return HOME.to_string();
    }
    let lower = input.to_ascii_lowercase();
    let typed = if lower.starts_with("http://") || lower.starts_with("https://") {
        Url::parse(input).ok()
    } else if input.contains(char::is_whitespace) || !input.contains('.') {
        None
    } else {
        // HTTPS first when no scheme is typed.
        Url::parse(&format!("https://{input}")).ok()
    };
    typed
        .or_else(|| Url::parse_with_params(SEARCH, &[("q", input)]).ok())
        .map_or_else(|| HOME.to_string(), String::from)
}

/// Resolves a link against its page. Only web links are followed.
pub fn resolve_link(base: &str, href: &str) -> Option<String> {
    let url = Url::parse(href)
        .or_else(|_| Url::parse(base)?.join(href))
        .ok()?;
    matches!(url.scheme(), "http" | "https").then(|| url.into())
}

/// Back and forward history of one tab, held in memory only.
#[derive(Default)]
pub struct History {
    entries: Vec<String>,
    /// Number of entries up to and including the current one.
    position: usize,
}

impl History {
    pub const fn new() -> History {
        History {
            entries: Vec::new(),
            position: 0,
        }
    }

    pub fn visit(&mut self, url: &str) {
        self.entries.truncate(self.position);
        self.entries.push(url.to_string());
        self.position = self.entries.len();
    }

    /// Replaces the current entry, for example after a redirect.
    pub fn replace(&mut self, url: &str) {
        if let Some(entry) = self.position.checked_sub(1).and_then(|i| self.entries.get_mut(i)) {
            *entry = url.to_string();
        }
    }

    pub fn current(&self) -> Option<&str> {
        let i = self.position.checked_sub(1)?;
        self.entries.get(i).map(String::as_str)
    }

    pub fn can_back(&self) -> bool {
        self.position > 1
    }

    pub fn can_forward(&self) -> bool {
        self.position < self.entries.len()
    }

    pub fn back(&mut self) -> Option<String> {
        if !self.can_back() {
            return None;
        }
        self.position -= 1;
        self.entries.get(self.position - 1).cloned()
    }

    pub fn forward(&mut self) -> Option<String> {
        let next = self.entries.get(self.position).cloned()?;
        self.position += 1;
        Some(next)
    }
}

const MAX_TABS: usize = 20;

/// Open tabs, each with its own history. There is always at least one.
pub struct Tabs {
    list: Vec<History>,
    active: usize,
}

impl Default for Tabs {
    fn default() -> Self {
        Self::new()
    }
}

impl Tabs {
    pub const fn new() -> Tabs {
        Tabs {
            list: Vec::new(),
            active: 0,
        }
    }

    pub fn count(&self) -> usize {
        self.list.len().max(1)
    }

    pub fn active(&self) -> usize {
        self.active
    }

    /// The history of the active tab.
    pub fn history(&mut self) -> &mut History {
        if self.list.is_empty() {
            self.list.push(History::new());
        }
        &mut self.list[self.active]
    }

    /// Opens and selects a tab. Returns false at the limit.
    pub fn open(&mut self) -> bool {
        self.history();
        if self.list.len() >= MAX_TABS {
            return false;
        }
        self.list.push(History::new());
        self.active = self.list.len() - 1;
        true
    }

    pub fn select(&mut self, index: usize) {
        if index < self.list.len() {
            self.active = index;
        }
    }

    /// Closes a tab; closing the only one leaves a fresh tab.
    pub fn close(&mut self, index: usize) {
        if index >= self.list.len() {
            return;
        }
        self.list.remove(index);
        if index < self.active || self.active >= self.list.len() {
            self.active = self.active.saturating_sub(1);
        }
        self.history();
    }

    /// The address shown by a tab.
    pub fn address(&self, index: usize) -> &str {
        self.list
            .get(index)
            .and_then(History::current)
            .unwrap_or(HOME)
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn error_page(message: &str) -> String {
    format!(
        "<meta charset=utf-8><body dir=rtl><h2>تعذّر فتح الصفحة</h2>\
         <p>تحقّق من العنوان واتصال الإنترنت.</p><p dir=ltr>{}</p>",
        escape(message)
    )
}

/// Downloads a page and its stylesheets. Blocking. Returns the final address
/// and HTML; failures become an error page.
pub fn load_page(address: &str) -> (String, String) {
    store::begin_page();
    let response = match awv_network::fetch(address, PAGE_LIMIT) {
        Ok(r) => r,
        Err(e) => return (address.to_string(), error_page(&e)),
    };
    let html = match response.content_type.as_str() {
        "text/html" | "application/xhtml+xml" => inline_styles(&response.url, &response.body),
        t if t.starts_with("text/") => format!("<pre>{}</pre>", escape(&response.body)),
        t if response.status == 200 => format!("awv:download\n{t}"),
        t => error_page(&format!("unsupported content: {t} ({})", response.status)),
    };
    (response.url, html)
}

/// Fetches linked stylesheets one by one and places them in `<style>` elements.
fn inline_styles(base: &str, html: &str) -> String {
    let Ok(mut doc) = awv_html::parse(html) else {
        return error_page("page too large");
    };
    let links: Vec<_> = doc
        .elements_by_tag_name("link")
        .into_iter()
        .filter(|&id| {
            doc.attribute(id, "rel")
                .is_some_and(|r| r.eq_ignore_ascii_case("stylesheet"))
                && !doc
                    .attribute(id, "media")
                    .is_some_and(|m| m.trim().eq_ignore_ascii_case("print"))
        })
        .take(MAX_SHEETS)
        .collect();
    for link in links {
        let Some(url) = doc.attribute(link, "href").and_then(|h| resolve_link(base, h)) else {
            continue;
        };
        // No mixed content: a secure page only loads secure sheets.
        if base.starts_with("https:") && !url.starts_with("https:") {
            continue;
        }
        if !store::permits(&url, base, Kind::Stylesheet) {
            continue;
        }
        let Ok(sheet) = awv_network::fetch(&url, SHEET_LIMIT) else {
            continue;
        };
        if sheet.status != 200 || sheet.content_type != "text/css" {
            continue;
        }
        let Ok(style) = doc.create_element("style") else {
            continue;
        };
        // "</" would end the style element when the page is parsed again.
        let css = sheet.body.replace("</", "<\\/");
        if doc.append_text(style, &css).is_ok() {
            let _ = doc.insert_before(style, link);
        }
    }
    images::load(base, &doc);
    inline_scripts(base, &mut doc);
    let hiding = store::hiding_css(base);
    if let (false, Some(&body), Ok(style)) = (
        hiding.is_empty(),
        doc.elements_by_tag_name("body").first(),
        doc.create_element("style"),
    ) {
        if doc.append_text(style, &hiding).is_ok() {
            let _ = doc.append_child(body, style);
        }
    }
    awv_html::serialize(&doc)
}

/// Places external classic scripts inside their `<script>` elements.
fn inline_scripts(base: &str, doc: &mut awv_dom::Document) {
    let scripts: Vec<_> = doc
        .elements_by_tag_name("script")
        .into_iter()
        .filter(|&id| doc.attribute(id, "src").is_some())
        .take(MAX_SCRIPTS)
        .collect();
    for script in scripts {
        let Some(url) = doc.attribute(script, "src").and_then(|h| resolve_link(base, h)) else {
            continue;
        };
        if base.starts_with("https:") && !url.starts_with("https:") {
            continue;
        }
        if !store::permits(&url, base, Kind::Script) {
            // Removing the address keeps the script from counting as pending.
            let _ = doc.remove_attribute(script, "src");
            continue;
        }
        let Ok(file) = awv_network::fetch(&url, SCRIPT_LIMIT) else {
            continue;
        };
        if file.status == 200 {
            let code = file.body.replace("</", "<\\/");
            let _ = doc.append_text(script, &code);
        }
    }
}
