use crate::Page;
use awv_browser::resolve_link;
use awv_js::Runtime;

/// An open page with its script state.
pub struct Session {
    runtime: Option<Runtime>,
    page: Page,
    base: String,
    width: u32,
    min_height: u32,
    density: f32,
}

impl Session {
    pub fn open(
        html: &str,
        base: &str,
        width: u32,
        min_height: u32,
        density: f32,
    ) -> Option<Session> {
        let doc = awv_html::parse(html).ok()?;
        let mut runtime = awv_js::needed(&doc)
            .then(|| Runtime::start(&doc, base))
            .flatten();
        let scripted = runtime.as_mut().and_then(Runtime::html);
        let source = scripted.as_deref().unwrap_or(html);
        let page = Page::open(source, base, width, min_height, density)?;
        Some(Session {
            runtime,
            page,
            base: base.to_string(),
            width,
            min_height,
            density,
        })
    }

    pub fn page(&self) -> &Page {
        &self.page
    }

    pub fn take_alert(&mut self) -> Option<String> {
        self.runtime.as_mut()?.take_alert()
    }

    /// A navigation requested by a script: `N<url>`, or empty.
    pub fn pending(&mut self) -> String {
        match self.runtime.as_mut().and_then(Runtime::take_navigation) {
            Some(href) => match resolve_link(&self.base, &href) {
                Some(url) if url != self.base => format!("N{url}"),
                _ => String::new(),
            },
            None => String::new(),
        }
    }

    /// Returns `N<url>` to navigate, `I<id>\n<value>` to edit a field,
    /// `R<height>` after the page changed, or an empty string.
    pub fn tap(&mut self, x: f32, y: f32) -> String {
        let target = self.page.target_at(x, y);
        match (self.runtime.as_mut(), target) {
            (Some(runtime), Some(id)) => {
                if let Some(value) = runtime.field_value(id) {
                    return format!("I{id}\n{value}");
                }
                runtime.click(id);
                self.refresh()
            }
            _ => self
                .page
                .link_at(x, y)
                .map_or_else(String::new, |url| format!("N{url}")),
        }
    }

    pub fn input(&mut self, id: u32, text: &str) -> String {
        if let Some(runtime) = self.runtime.as_mut() {
            runtime.set_value(id, text);
        }
        self.refresh()
    }

    fn refresh(&mut self) -> String {
        let navigation = self.pending();
        if !navigation.is_empty() {
            return navigation;
        }
        let Some(html) = self.runtime.as_mut().and_then(Runtime::html) else {
            return String::new();
        };
        let size = (self.width, self.min_height);
        match Page::open(&html, &self.base, size.0, size.1, self.density) {
            Some(page) => {
                self.page = page;
                format!("R{}", self.page.height())
            }
            None => String::new(),
        }
    }
}
