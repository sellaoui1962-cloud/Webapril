//! Android bridge. There are no `unsafe` blocks; the only unsafe-adjacent
//! items are the `#[no_mangle]` JNI exports, whose names Kotlin looks up.

mod page;
pub use page::Page;

use jni::objects::{JObject, JString};
use jni::sys::{jbyteArray, jfloat, jint};
use jni::JNIEnv;
use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};

thread_local! {
    /// The open page. Kotlin calls only from the UI thread.
    static PAGE: RefCell<Option<Page>> = const { RefCell::new(None) };
}

/// Returns the page height in device pixels, or -1 on failure.
#[no_mangle]
pub extern "system" fn Java_org_aprilwebview_demo_Native_open<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
    html: JString<'l>,
    width: jint,
    min_height: jint,
    density: jfloat,
) -> jint {
    let html: String = match env.get_string(&html) {
        Ok(s) => s.into(),
        Err(_) => return -1,
    };
    // A panic must not unwind into Java.
    catch_unwind(|| {
        let page = Page::open(&html, width.max(1) as u32, min_height.max(0) as u32, density);
        let height = page.as_ref().map_or(-1, |p| p.height() as jint);
        PAGE.with(|slot| *slot.borrow_mut() = page);
        height
    })
    .unwrap_or(-1)
}

/// Returns RGBA pixels of a horizontal strip, or null.
#[no_mangle]
pub extern "system" fn Java_org_aprilwebview_demo_Native_tile<'l>(
    env: JNIEnv<'l>,
    _this: JObject<'l>,
    top: jint,
    height: jint,
) -> jbyteArray {
    let pixels = catch_unwind(AssertUnwindSafe(|| {
        PAGE.with(|slot| {
            slot.borrow()
                .as_ref()
                .and_then(|p| p.tile(top.max(0) as u32, height.max(0) as u32))
        })
    }))
    .ok()
    .flatten();
    pixels
        .and_then(|p| env.byte_array_from_slice(&p).ok())
        .map_or(std::ptr::null_mut(), |array| array.into_raw())
}
