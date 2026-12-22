//! Android bridge. There are no `unsafe` blocks; the only unsafe-adjacent
//! items are the `#[no_mangle]` JNI exports, whose names Kotlin looks up.

mod page;
mod session;
pub use page::Page;
pub use session::Session;

use jni::objects::{JObject, JString};
use jni::sys::{jbyteArray, jfloat, jint, jstring};
use jni::JNIEnv;
use awv_browser::History;
use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Mutex, MutexGuard, PoisonError};

thread_local! {
    /// The open page. Kotlin calls only from the UI thread.
    static PAGE: RefCell<Option<Session>> = const { RefCell::new(None) };
}

/// Returns the page height in device pixels, or -1 on failure.
#[no_mangle]
pub extern "system" fn Java_org_aprilwebview_demo_Native_open<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
    html: JString<'l>,
    base: JString<'l>,
    width: jint,
    min_height: jint,
    density: jfloat,
) -> jint {
    let html: String = match env.get_string(&html) {
        Ok(s) => s.into(),
        Err(_) => return -1,
    };
    let base = text(&mut env, &base);
    // A panic must not unwind into Java.
    catch_unwind(|| {
        let page = Session::open(&html, &base, width.max(1) as u32, min_height.max(0) as u32, density);
        let height = page.as_ref().map_or(-1, |p| p.page().height() as jint);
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
                .and_then(|p| p.page().tile(top.max(0) as u32, height.max(0) as u32))
        })
    }))
    .ok()
    .flatten();
    pixels
        .and_then(|p| env.byte_array_from_slice(&p).ok())
        .map_or(std::ptr::null_mut(), |array| array.into_raw())
}

static HISTORY: Mutex<History> = Mutex::new(History::new());

fn history() -> MutexGuard<'static, History> {
    HISTORY.lock().unwrap_or_else(PoisonError::into_inner)
}

fn text(env: &mut JNIEnv, value: &JString) -> String {
    env.get_string(value).map(String::from).unwrap_or_default()
}

fn java(env: &mut JNIEnv, value: Option<String>) -> jstring {
    value
        .and_then(|v| env.new_string(v).ok())
        .map_or(std::ptr::null_mut(), |s| s.into_raw())
}

/// Blocking download; call off the UI thread. Returns "url\nhtml".
#[no_mangle]
pub extern "system" fn Java_org_aprilwebview_demo_Native_fetch<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
    url: JString<'l>,
) -> jstring {
    let url = text(&mut env, &url);
    let result = catch_unwind(|| awv_browser::load_page(&url))
        .ok()
        .map(|(url, html)| format!("{url}\n{html}"));
    java(&mut env, result)
}

/// Adds address bar input to history and returns the URL to load.
#[no_mangle]
pub extern "system" fn Java_org_aprilwebview_demo_Native_visit<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
    input: JString<'l>,
) -> jstring {
    let url = awv_browser::resolve_input(&text(&mut env, &input));
    history().visit(&url);
    java(&mut env, Some(url))
}

/// Moves back (-1) or forward (1). Null when there is nowhere to go.
#[no_mangle]
pub extern "system" fn Java_org_aprilwebview_demo_Native_step<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
    direction: jint,
) -> jstring {
    let url = if direction < 0 {
        history().back()
    } else {
        history().forward()
    };
    java(&mut env, url)
}

#[no_mangle]
pub extern "system" fn Java_org_aprilwebview_demo_Native_redirected<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
    url: JString<'l>,
) {
    let url = text(&mut env, &url);
    history().replace(&url);
}

/// Bit 1: can go back. Bit 2: can go forward.
#[no_mangle]
pub extern "system" fn Java_org_aprilwebview_demo_Native_flags<'l>(
    _env: JNIEnv<'l>,
    _this: JObject<'l>,
) -> jint {
    let h = history();
    jint::from(h.can_back()) | (jint::from(h.can_forward()) << 1)
}

/// Runs `action` on the open page; panics in scripts do not reach Java.
fn with_session(action: impl FnOnce(&mut Session) -> Option<String>) -> Option<String> {
    catch_unwind(AssertUnwindSafe(|| {
        PAGE.with(|slot| slot.borrow_mut().as_mut().and_then(action))
    }))
    .ok()
    .flatten()
}

#[no_mangle]
pub extern "system" fn Java_org_aprilwebview_demo_Native_tap<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
    x: jfloat,
    y: jfloat,
) -> jstring {
    let result = with_session(|s| Some(s.tap(x, y)));
    java(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_org_aprilwebview_demo_Native_input<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
    id: jint,
    value: JString<'l>,
) -> jstring {
    let value = text(&mut env, &value);
    let result = with_session(|s| Some(s.input(id.max(0) as u32, &value)));
    java(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_org_aprilwebview_demo_Native_pending<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
) -> jstring {
    let result = with_session(|s| Some(s.pending()));
    java(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_org_aprilwebview_demo_Native_alertText<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
) -> jstring {
    let result = with_session(Session::take_alert);
    java(&mut env, result)
}
