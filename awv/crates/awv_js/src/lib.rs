//! JavaScript through Boa, behind a small replaceable interface.
//!
//! The DOM is mirrored into JavaScript (`dom.js`) and serialized back to HTML.
//! Scripts get no network, file or platform access. Loops and recursion are
//! limited; memory use is not.

use awv_dom::{Document, NodeData, NodeId};
use boa_engine::{js_string, Context, JsResult, JsString, JsValue, NativeFunction, Source};

const PRELUDE: &str = include_str!("dom.js");

/// Whether a page has anything that needs the runtime.
pub fn needed(doc: &Document) -> bool {
    ["script", "input", "textarea", "button"]
        .iter()
        .any(|tag| !doc.elements_by_tag_name(tag).is_empty())
}

fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c < ' ' || c == '\u{2028}' || c == '\u{2029}' => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The subtree below `root` as a flat JSON list: `[parent, text]` or
/// `[parent, tag, attributes]`, parents first.
fn snapshot(doc: &Document, root: NodeId) -> String {
    let mut items = Vec::new();
    let mut stack: Vec<(NodeId, i64)> = doc.children(root).iter().rev().map(|&c| (c, -1)).collect();
    while let Some((id, parent)) = stack.pop() {
        match doc.node(id).map(|n| n.data()) {
            Some(NodeData::Text(t)) => items.push(format!("[{parent},{}]", quote(t))),
            Some(NodeData::Element { name, attributes }) => {
                let attrs: Vec<String> = attributes
                    .iter()
                    .map(|a| format!("{}:{}", quote(&a.name), quote(&a.value)))
                    .collect();
                let index = items.len() as i64;
                items.push(format!("[{parent},{},{{{}}}]", quote(name), attrs.join(",")));
                stack.extend(doc.children(id).iter().rev().map(|&c| (c, index)));
            }
            _ => {}
        }
    }
    format!("[{}]", items.join(","))
}

/// `__parse(html)`: parses a fragment for `innerHTML`.
fn parse_fragment(_: &JsValue, args: &[JsValue], context: &mut Context) -> JsResult<JsValue> {
    let html = match args.first() {
        Some(v) => v.to_string(context)?.to_std_string_escaped(),
        None => String::new(),
    };
    let list = awv_html::parse(&format!("<body>{html}"))
        .ok()
        .and_then(|doc| {
            let body = *doc.elements_by_tag_name("body").first()?;
            Some(snapshot(&doc, body))
        })
        .unwrap_or_else(|| "[]".to_string());
    Ok(JsValue::from(JsString::from(list.as_str())))
}

pub struct Runtime {
    context: Context,
}

impl Runtime {
    /// Mirrors `doc`, runs its scripts in order and fires the load events.
    pub fn start(doc: &Document, url: &str) -> Option<Runtime> {
        let mut context = Context::default();
        context
            .runtime_limits_mut()
            .set_loop_iteration_limit(2_000_000);
        context.runtime_limits_mut().set_recursion_limit(400);
        context
            .register_global_builtin_callable(
                js_string!("__parse"),
                1,
                NativeFunction::from_fn_ptr(parse_fragment),
            )
            .ok()?;
        let mut runtime = Runtime { context };
        runtime.eval(PRELUDE)?;
        let load = format!(
            "__location({}); __build({}, document);",
            quote(url),
            snapshot(doc, doc.root())
        );
        runtime.eval(&load)?;
        for script in doc.elements_by_tag_name("script") {
            let kind = doc.attribute(script, "type").unwrap_or("");
            if kind.is_empty() || kind.to_ascii_lowercase().contains("javascript") {
                // A failing script does not stop the others.
                let _ = runtime.eval(&doc.text_content(script));
            }
        }
        runtime.eval("__ready()");
        Some(runtime)
    }

    fn eval(&mut self, code: &str) -> Option<String> {
        let value = self.context.eval(Source::from_bytes(code.as_bytes())).ok()?;
        let _ = self.context.run_jobs();
        let text = value.to_string(&mut self.context).ok()?;
        Some(text.to_std_string_escaped())
    }

    /// The current page. Elements carry `data-awv` ids for [`Runtime::click`].
    pub fn html(&mut self) -> Option<String> {
        self.eval("__serialize(document, true)")
    }

    pub fn click(&mut self, id: u32) {
        let _ = self.eval(&format!("__click({id}); __run();"));
    }

    /// The value of a text field, or `None` if `id` is not one.
    pub fn field_value(&mut self, id: u32) -> Option<String> {
        let value = self.eval(&format!("__field({id})"))?;
        value.strip_prefix('=').map(str::to_string)
    }

    pub fn set_value(&mut self, id: u32, text: &str) {
        let _ = self.eval(&format!("__input({id}, {});", quote(text)));
    }

    fn take(&mut self, variable: &str) -> Option<String> {
        let value = self.eval(&format!("var v = {variable}; {variable} = ''; v"))?;
        (!value.is_empty()).then_some(value)
    }

    /// An address a script, link or form asked to open.
    pub fn take_navigation(&mut self) -> Option<String> {
        self.take("__nav")
    }

    pub fn take_alert(&mut self) -> Option<String> {
        self.take("__alert")
    }
}
