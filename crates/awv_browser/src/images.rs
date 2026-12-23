//! Downloads and decodes page images into a bounded in-memory cache.

use crate::resolve_link;
use awv_dom::{Document, NodeId};
use awv_render::Bitmap;
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::{Arc, Mutex, PoisonError};

const MAX_IMAGES: usize = 24;
const FILE_LIMIT: u64 = 2 * 1024 * 1024;
const CACHE_LIMIT: usize = 48 * 1024 * 1024;

static CACHE: Mutex<Option<HashMap<String, Arc<Bitmap>>>> = Mutex::new(None);

pub fn get(url: &str) -> Option<Arc<Bitmap>> {
    let cache = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    cache.as_ref()?.get(url).cloned()
}

/// The absolute address of an `<img>`, including the common lazy `data-src`.
pub fn source(doc: &Document, id: NodeId, base: &str) -> Option<String> {
    ["data-src", "src"]
        .iter()
        .filter_map(|name| doc.attribute(id, name))
        .find_map(|value| resolve_link(base, value))
}

/// Decodes an image, refusing very large ones.
pub fn decode(bytes: &[u8]) -> Option<Bitmap> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(32 * 1024 * 1024);
    reader.limits(limits);
    let rgba = reader.decode().ok()?.to_rgba8();
    Some(Bitmap {
        width: rgba.width(),
        height: rgba.height(),
        rgba: rgba.into_raw(),
    })
}

/// Replaces the cache with the images of `doc`, four downloads at a time.
pub(crate) fn load(base: &str, doc: &Document) {
    let mut urls: Vec<String> = Vec::new();
    for id in doc.elements_by_tag_name("img") {
        let Some(url) = source(doc, id, base) else {
            continue;
        };
        let mixed = base.starts_with("https:") && !url.starts_with("https:");
        if !mixed
            && !urls.contains(&url)
            && urls.len() < MAX_IMAGES
            && crate::store::permits(&url, base, awv_adblock::Kind::Image)
        {
            urls.push(url);
        }
    }
    let mut cache = HashMap::new();
    let mut used = 0usize;
    for group in urls.chunks(4) {
        let decoded: Vec<(String, Bitmap)> = std::thread::scope(|scope| {
            let jobs: Vec<_> = group
                .iter()
                .map(|url| {
                    scope.spawn(move || {
                        let (status, bytes) = awv_network::fetch_bytes(url, FILE_LIMIT).ok()?;
                        (status == 200).then_some(())?;
                        Some((url.clone(), decode(&bytes)?))
                    })
                })
                .collect();
            jobs.into_iter()
                .filter_map(|job| job.join().ok().flatten())
                .collect()
        });
        for (url, bitmap) in decoded {
            if used + bitmap.rgba.len() <= CACHE_LIMIT {
                used += bitmap.rgba.len();
                cache.insert(url, Arc::new(bitmap));
            }
        }
    }
    *CACHE.lock().unwrap_or_else(PoisonError::into_inner) = Some(cache);
}
