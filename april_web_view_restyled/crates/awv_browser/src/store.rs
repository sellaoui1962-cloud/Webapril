//! Settings, bookmarks, history and content blocking state.

use awv_adblock::{Engine, Kind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

const HISTORY_LIMIT: usize = 500;
const LIST_LIMIT: u64 = 6 * 1024 * 1024;
const LISTS: [&str; 2] = [
    "https://easylist.to/easylist/easylist.txt",
    "https://easylist.to/easylist/easyprivacy.txt",
];

struct State {
    dir: Option<PathBuf>,
    /// 0 off, 1 standard, 2 strict (also blocks third-party scripts).
    level: u8,
    private: bool,
    bookmarks: Vec<String>,
    history: Vec<String>,
    allowed: Vec<String>,
    engine: Option<Arc<Engine>>,
}

static STATE: Mutex<State> = Mutex::new(State {
    dir: None,
    level: 1,
    private: false,
    bookmarks: Vec::new(),
    history: Vec::new(),
    allowed: Vec::new(),
    engine: None,
});
static BLOCKED: AtomicUsize = AtomicUsize::new(0);

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

impl State {
    fn read(&self, name: &str) -> String {
        self.dir
            .as_ref()
            .and_then(|d| std::fs::read_to_string(d.join(name)).ok())
            .unwrap_or_default()
    }

    fn write(&self, name: &str, text: &str) {
        if let Some(dir) = &self.dir {
            if let Err(e) = std::fs::write(dir.join(name), text) {
                eprintln!("could not save {name}: {e}");
            }
        }
    }

    fn engine(&mut self) -> Arc<Engine> {
        if let Some(engine) = &self.engine {
            return engine.clone();
        }
        let mut engine = Engine::new(awv_adblock::BUILT_IN);
        engine.add(&self.read("filters.txt"));
        let engine = Arc::new(engine);
        self.engine = Some(engine.clone());
        engine
    }
}

fn host(url: &str) -> String {
    url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_default()
}

/// Call once at the start of each page load.
pub(crate) fn begin_page() {
    BLOCKED.store(0, Ordering::Relaxed);
}

/// Whether a subresource of `page` may be fetched. Counts refusals.
pub(crate) fn permits(url: &str, page: &str, kind: Kind) -> bool {
    let (engine, level) = {
        let mut s = state();
        if s.level == 0 || s.allowed.contains(&host(page)) {
            return true;
        }
        (s.engine(), s.level)
    };
    let strict = level >= 2 && kind == Kind::Script && host(url) != host(page);
    let blocked = strict || engine.blocks(url, page, kind);
    if blocked {
        BLOCKED.fetch_add(1, Ordering::Relaxed);
    }
    !blocked
}

pub(crate) fn hiding_css(page: &str) -> String {
    let mut s = state();
    if s.level == 0 || s.allowed.contains(&host(page)) {
        return String::new();
    }
    s.engine().hiding_css()
}

/// Downloads EasyList and EasyPrivacy over HTTPS. Blocking.
fn update_lists() -> Result<usize, String> {
    let mut all = String::new();
    for url in LISTS {
        let file = awv_network::fetch(url, LIST_LIMIT)?;
        if file.status != 200 || !file.body.starts_with("[Adblock") {
            return Err("not a filter list".to_string());
        }
        all.push_str(&file.body);
        all.push('\n');
    }
    let lines = all.lines().count();
    let mut s = state();
    s.write("filters.txt", &all);
    s.engine = None;
    Ok(lines)
}

/// The single entry point for the user interface. Lists are one URL per line.
pub fn command(name: &str, argument: &str) -> String {
    if name == "update" {
        return match update_lists() {
            Ok(lines) => format!("تم تحديث قوائم الحظر ({lines} سطرًا)"),
            Err(e) => format!("فشل التحديث: {e}"),
        };
    }
    if name == "blocked" {
        return BLOCKED.load(Ordering::Relaxed).to_string();
    }
    // "url\npage\nkind": answers "1" if blocked. Locks on its own.
    if name == "blocks" {
        let mut parts = argument.split('\n');
        let (url, page) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
        let kind = match parts.next() {
            Some("script") => Kind::Script,
            Some("stylesheet") => Kind::Stylesheet,
            _ => Kind::Image,
        };
        return u8::from(!permits(url, page, kind)).to_string();
    }
    let mut s = state();
    match name {
        "init" => {
            s.dir = Some(PathBuf::from(argument));
            s.bookmarks = s.read("bookmarks.txt").lines().map(str::to_string).collect();
            s.history = s.read("history.txt").lines().map(str::to_string).collect();
            s.allowed = s.read("allowed.txt").lines().map(str::to_string).collect();
            s.level = s.read("level.txt").parse().unwrap_or(1);
            s.engine = None;
        }
        "bookmark" => {
            let url = argument.to_string();
            let added = !s.bookmarks.contains(&url);
            if added {
                s.bookmarks.insert(0, url);
            } else {
                s.bookmarks.retain(|u| u != argument);
            }
            s.write("bookmarks.txt", &s.bookmarks.join("\n"));
            return u8::from(added).to_string();
        }
        "bookmarks" => return s.bookmarks.join("\n"),
        "record" => {
            if !s.private && argument.starts_with("http") {
                s.history.retain(|u| u != argument);
                s.history.insert(0, argument.to_string());
                s.history.truncate(HISTORY_LIMIT);
                s.write("history.txt", &s.history.join("\n"));
            }
        }
        "history" => return s.history.join("\n"),
        "clear" => {
            s.history.clear();
            s.write("history.txt", "");
        }
        "level" => {
            if let Ok(level @ 0..=2) = argument.parse() {
                s.level = level;
                s.write("level.txt", argument);
            }
            return s.level.to_string();
        }
        "private" => {
            if !argument.is_empty() {
                s.private = argument == "1";
            }
            return u8::from(s.private).to_string();
        }
        "allow" => {
            let site = host(argument);
            if !site.is_empty() {
                if s.allowed.contains(&site) {
                    s.allowed.retain(|h| *h != site);
                } else {
                    s.allowed.push(site.clone());
                }
                s.write("allowed.txt", &s.allowed.join("\n"));
            }
            return u8::from(s.allowed.contains(&site)).to_string();
        }
        _ => {}
    }
    String::new()
}
