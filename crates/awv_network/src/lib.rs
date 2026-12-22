//! HTTP/1.1 and HTTPS GET with certificate validation (rustls, bundled web
//! roots), gzip and Brotli, connection reuse and checked redirects.
//! No cookies, cache or referrer are stored or sent.

use std::io::Read;
use std::sync::OnceLock;
use std::time::Duration;
use url::Url;

const MAX_REDIRECTS: usize = 10;

#[derive(Debug)]
pub struct Response {
    /// Address after redirects.
    pub url: String,
    pub status: u16,
    /// Lowercased MIME type without parameters.
    pub content_type: String,
    pub body: String,
}

fn agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .redirects(0)
            .user_agent("Mozilla/5.0 (Android; Mobile) AprilWebView/0.7")
            .build()
    })
}

/// Fetches `address` as text, reading at most `limit` bytes of the body.
pub fn fetch(address: &str, limit: u64) -> Result<Response, String> {
    let (mut response, bytes, charset) = request(address, limit)?;
    response.body = decode(&bytes, charset.as_deref());
    Ok(response)
}

/// Fetches raw bytes, returning the status with them.
pub fn fetch_bytes(address: &str, limit: u64) -> Result<(u16, Vec<u8>), String> {
    let (response, bytes, _) = request(address, limit)?;
    Ok((response.status, bytes))
}

type Raw = (Response, Vec<u8>, Option<String>);

fn request(address: &str, limit: u64) -> Result<Raw, String> {
    let mut url = Url::parse(address).map_err(|e| e.to_string())?;
    for _ in 0..=MAX_REDIRECTS {
        if !matches!(url.scheme(), "http" | "https") {
            return Err(format!("unsupported scheme: {}", url.scheme()));
        }
        let response = match agent().get(url.as_str()).call() {
            Ok(r) | Err(ureq::Error::Status(_, r)) => r,
            Err(e) => return Err(e.to_string()),
        };
        let status = response.status();
        if matches!(status, 301 | 302 | 303 | 307 | 308) {
            let location = response.header("location").ok_or("redirect without location")?;
            let next = url.join(location).map_err(|e| e.to_string())?;
            if url.scheme() == "https" && next.scheme() != "https" {
                return Err("refused a redirect from HTTPS to HTTP".into());
            }
            url = next;
            continue;
        }
        let content_type = response.content_type().to_ascii_lowercase();
        let charset = response.header("content-type").and_then(charset_in);
        let mut bytes = Vec::new();
        response
            .into_reader()
            .take(limit)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        let head = Response {
            url: url.to_string(),
            status,
            content_type,
            body: String::new(),
        };
        return Ok((head, bytes, charset));
    }
    Err("too many redirects".into())
}

/// Finds `charset=...` in a header value or the start of a document.
fn charset_in(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    let rest = &lower[lower.find("charset=")? + 8..];
    let label: String = rest
        .trim_start_matches(['"', '\''])
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    (!label.is_empty()).then_some(label)
}

/// Decodes using the header charset, else a `<meta>` charset, else UTF-8.
pub fn decode(bytes: &[u8], header_charset: Option<&str>) -> String {
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(1024)]);
    let label = header_charset.map(str::to_string).or_else(|| charset_in(&head));
    let encoding = label
        .and_then(|l| encoding_rs::Encoding::for_label(l.as_bytes()))
        .unwrap_or(encoding_rs::UTF_8);
    encoding.decode(bytes).0.into_owned()
}
