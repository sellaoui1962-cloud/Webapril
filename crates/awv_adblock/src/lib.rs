//! A subset of Adblock Plus filter syntax: `||domain^`, plain substrings,
//! `@@` exceptions, the `third-party`, `script`, `image` and `stylesheet`
//! options, and generic `##` element hiding. Other rules are ignored.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Script,
    Image,
    Stylesheet,
}

/// Well known advertising and tracking hosts, used before any list update.
pub const BUILT_IN: &str = "
||doubleclick.net^$third-party
||googlesyndication.com^$third-party
||googleadservices.com^$third-party
||google-analytics.com^$third-party
||googletagmanager.com^$third-party
||googletagservices.com^$third-party
||adservice.google.com^
||amazon-adsystem.com^$third-party
||adnxs.com^$third-party
||adsrvr.org^$third-party
||criteo.com^$third-party
||criteo.net^$third-party
||taboola.com^$third-party
||outbrain.com^$third-party
||scorecardresearch.com^$third-party
||quantserve.com^$third-party
||hotjar.com^$third-party
||connect.facebook.net^$third-party
||rubiconproject.com^$third-party
||pubmatic.com^$third-party
||openx.net^$third-party
||moatads.com^$third-party
##.adsbygoogle
##.ad-banner
";

#[derive(Debug, Clone, Default)]
struct Options {
    third_party: bool,
    kinds: Vec<Kind>,
}

impl Options {
    fn matches(&self, third_party: bool, kind: Kind) -> bool {
        (!self.third_party || third_party) && (self.kinds.is_empty() || self.kinds.contains(&kind))
    }
}

#[derive(Debug, Default)]
struct Set {
    domains: HashMap<String, Options>,
    parts: Vec<(String, Options)>,
}

impl Set {
    fn matches(&self, url: &str, host: &str, third_party: bool, kind: Kind) -> bool {
        // The host itself, then each parent domain.
        let by_domain = std::iter::successors(Some(host), |h| h.split_once('.').map(|p| p.1))
            .filter_map(|h| self.domains.get(h))
            .any(|o| o.matches(third_party, kind));
        by_domain
            || self
                .parts
                .iter()
                .any(|(p, o)| o.matches(third_party, kind) && url.contains(p.as_str()))
    }
}

#[derive(Debug, Default)]
pub struct Engine {
    block: Set,
    allow: Set,
    hide: Vec<String>,
}

fn host(url: &str) -> String {
    // Use the URL parser rather than splitting authority strings: manual
    // parsing mishandles user-info, ports, IPv6 literals and malformed URLs.
    url::Url::parse(url)
        .ok()
        .and_then(|parsed| parsed.host_str().map(str::to_ascii_lowercase))
        .unwrap_or_default()
}

/// The last two labels. An approximation without the public suffix list.
fn site(host: &str) -> &str {
    match host.rmatch_indices('.').nth(1) {
        Some((i, _)) => &host[i + 1..],
        None => host,
    }
}

impl Engine {
    pub fn new(list: &str) -> Engine {
        let mut engine = Engine::default();
        engine.add(list);
        engine
    }

    pub fn add(&mut self, list: &str) {
        for line in list.lines().map(str::trim) {
            if line.is_empty() || line.starts_with(['!', '[']) {
                continue;
            }
            if let Some(selector) = line.strip_prefix("##") {
                // Keep only simple class and id selectors.
                let simple = selector.len() > 1
                    && selector.starts_with(['.', '#'])
                    && selector[1..]
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
                if simple && self.hide.len() < 4000 {
                    self.hide.push(selector.to_string());
                }
                continue;
            }
            if line.contains('#') {
                continue;
            }
            let (set, rule) = match line.strip_prefix("@@") {
                Some(rest) => (&mut self.allow, rest),
                None => (&mut self.block, line),
            };
            let (pattern, raw) = rule.split_once('$').unwrap_or((rule, ""));
            let mut options = Options::default();
            let understood = raw.split(',').filter(|o| !o.is_empty()).all(|o| {
                match o {
                    "third-party" => options.third_party = true,
                    "script" => options.kinds.push(Kind::Script),
                    "image" => options.kinds.push(Kind::Image),
                    "stylesheet" => options.kinds.push(Kind::Stylesheet),
                    _ => return false,
                }
                true
            });
            // Ignoring an unknown option would block more than intended.
            if !understood {
                continue;
            }
            let domain = pattern
                .strip_prefix("||")
                .and_then(|p| p.strip_suffix('^'))
                .filter(|d| !d.contains(['/', '*', '^']));
            if let Some(domain) = domain {
                set.domains.insert(domain.to_ascii_lowercase(), options);
            } else if pattern.len() >= 6 && !pattern.contains(['*', '^', '|']) {
                set.parts.push((pattern.to_string(), options));
            }
        }
    }

    pub fn blocks(&self, url: &str, page: &str, kind: Kind) -> bool {
        let target = host(url);
        let page_host = host(page);
        // Invalid/non-web URLs are never considered blockable network requests.
        if target.is_empty() || page_host.is_empty() {
            return false;
        }
        let third_party = site(&target) != site(&page_host);
        self.block.matches(url, &target, third_party, kind)
            && !self.allow.matches(url, &target, third_party, kind)
    }

    /// A stylesheet that hides known advertising elements.
    pub fn hiding_css(&self) -> String {
        self.hide
            .iter()
            .map(|s| format!("{s}{{display:none !important}}\n"))
            .collect()
    }
}
