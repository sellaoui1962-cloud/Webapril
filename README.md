# April Web View (AWV)

**Source release: 0.18.5** — persistent privacy and desktop preferences, refined settings, and tab-limit controls. This is not a claim of full browser-engine compatibility.

April Web View is an experimental Android browser project with two deliberately separate paths. The 0.18.5 source update refreshes the daily browser chrome and home page with a navy / neon glass-inspired theme while retaining existing navigation and browser actions.

1. **AWV Browser (daily browser UI):** the current `WebActivity` uses Android System WebView for modern-site compatibility. It includes tabs, bookmarks, history, downloads, private-profile support when the installed provider supports it, desktop user-agent mode, fullscreen, basic user-script extensions, developer diagnostics, and Rust-backed request filtering.
2. **April Rust Engine (research engine):** the `MainActivity` / `awv_*` crates implement an independent Rust HTML/CSS/layout/paint pipeline. It is an experimental renderer, not yet a standards-complete replacement for Chromium/WebView. It currently cannot reliably run the modern web as a daily browser.

This distinction is intentional and must remain visible in product claims. The launcher currently starts `WebActivity`; the Rust renderer can be opened from its menu as **محرّك AWV**.

## Build and verification

Requirements: Rust toolchain, Android NDK, JDK 17, Android SDK, and Gradle 8.9.

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace
```

Android ARM64 build (the CI workflow also performs these steps):

```bash
rustup target add aarch64-linux-android
# Configure CC_aarch64_linux_android, AR_aarch64_linux_android and
# CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER for your installed NDK.
cargo build --release --target aarch64-linux-android -p awv_platform
mkdir -p android/app/src/main/jniLibs/arm64-v8a
cp target/aarch64-linux-android/release/libawv_platform.so android/app/src/main/jniLibs/arm64-v8a/
gradle -p android :app:assembleDebug
```

The local editing environment used for this package did not have `rustc`, `cargo`, Gradle, or the Android SDK installed, so no new compile, test, or APK result is claimed here. Use CI or a configured Android development machine to verify it.

## Important limitations

- The daily browser is currently based on Android System WebView. It is not rendered by the custom Rust engine.
- The Rust engine is experimental and has limited HTML/CSS/JavaScript/web-platform compatibility. It is not a drop-in WebView provider and cannot replace the system provider yet.
- The network crate currently implements bounded HTTP/HTTPS text fetching; it is not a complete browser networking stack (no full cookie model, HTTP/2/3 browser pipeline, service workers, or full resource scheduler).
- The ad blocker supports only a documented subset of filter syntax. It is not equivalent to uBlock Origin and cannot block every ad or tracker.
- The user-script extension feature is not a general WebExtensions runtime. Only install scripts you trust; scripts execute in matching pages and can read or modify their page content.
- Developer tools are a lightweight diagnostic panel, not a complete Chrome DevTools replacement.
- Private-profile behavior depends on the installed Android WebView provider's multi-profile support. Verify provider support on-device.
- Desktop mode changes the user agent and viewport behavior; it does not turn Android into a desktop OS or guarantee desktop-site compatibility.

## Security notes

TLS certificate validation must remain enabled. Do not add a certificate-error bypass. File/content access is disabled for remote pages. Keep remote debugging disabled in production. Treat user-installed scripts and filter lists as untrusted input.

## Project structure

- `crates/awv_html`, `awv_dom`, `awv_css`, `awv_layout`, `awv_render`: independent rendering-engine components.
- `crates/awv_network`: bounded HTTP/HTTPS fetch layer.
- `crates/awv_adblock`: subset filter engine.
- `crates/awv_browser`: browser state, persistence and resource orchestration.
- `crates/awv_platform`: JNI exports for Android.
- `android/app`: Android browser UI and Rust-engine demonstration activity.


## 0.13.0 interface update
The daily browser now has a branded April home page, matching rounded blue/violet navigation surfaces, a custom vector launcher icon, and an in-app settings panel. Settings include appearance preference (system/light/dark), search engine, history saving, protection level, desktop mode, developer tools, and a confirmed browsing-data clearing action. Theme changes are persisted and take effect when the activity is reopened. The Android browser still uses the installed Android System WebView for modern-site compatibility; the independent Rust renderer remains experimental. This source update has not been compiled or device-tested in this environment.


## 0.14.0 interface update
The tabs manager now uses branded cards with active-tab state, URL/title labels, private-tab indication, and close controls. The user-script manager now uses matching cards with enabled state and URL match details, plus direct enable/disable, edit, and delete actions. These are user-script controls, not a full browser extension platform. This source update has not been compiled or device-tested in this environment.

## 0.15.0 interface update
The Android shell now includes a dedicated Arabic settings dialog and a persisted appearance choice (system, light, or dark). The Material 3 palette uses April blue/violet accents and coordinated dark/light surfaces. This is an Android UI update; it does not change the experimental status or standards coverage of the independent Rust rendering pipeline. Advanced desktop-mode and extension-runtime settings are not represented as active controls until they are implemented end-to-end.


## 0.16.0 reliability and settings update

- Persist the "save browsing history" preference across app restarts.
- Persist desktop-site mode and restore it when the browser starts.
- Keep the tab-cap preference in the settings panel alongside the existing 5/30-tab behavior.
- Add a clear note in About explaining the distinction between the daily Android System WebView path and the experimental Rust renderer.
- Android versionCode is 22 and versionName is 0.16.0.

This is a source-level update. It has not been compiled or device-tested in this environment.


## 0.17.0 Rust layout update

The layout engine now borrows the CSS `StyleTree` directly and reuses its existing `NodeId` index. Earlier layout passes rebuilt a temporary `HashMap` from all computed styles; this version removes that repeated allocation and duplication. This is a structural allocation reduction, not a measured speed claim. Benchmarks and Android/device verification are still required. The daily browser continues to use Android System WebView; the Rust renderer remains experimental. Android versionCode is 23 and versionName is 0.17.0.


## 0.18.1 Float layout regression fix

The float placement code previously added an unexplained 0.5 CSS-pixel allowance to the computed float width. That made a 100px CSS float occupy 100.5px and shifted adjacent text, matching the failure shown in the supplied GitHub Actions log. The allowance has been removed, and regression tests now cover exact left/right float widths and text placement. This is a targeted correctness fix, not a claim of full CSS float conformance. Android versionCode is 24 and versionName is 0.18.1. The Rust and Android builds still need to be run in CI; this environment does not have the Rust toolchain installed.


## 0.18.2 visual update
The Android browser start page has a refreshed responsive layout and requests favicons for quick links, bookmarks, and recent pages from Google's S2 favicon service. If a favicon cannot be loaded, the tile falls back to a styled initial. This requires network access and the icon service may return a generic icon for some domains. The launcher icon is a custom vector mark.


## 0.18.3 visual update
The home page uses a deep-navy, blue/violet visual system inspired by the supplied reference image. Quick links request site favicons from Google's S2 favicon endpoint; the existing Rust image pipeline downloads and decodes these images within its configured limits. If a favicon cannot be fetched or decoded, the image area may remain blank in this experimental renderer. The launcher mark is a custom Android vector drawable, not an emoji.

This is a source-level update. Build and runtime verification were not available during preparation.


### Start page refresh (0.18.4)
The Android browser start page now follows the supplied April visual reference more closely and includes working native shortcuts for tabs, bookmarks, history, downloads, settings, private browsing, and April Shield. The start-page UI is HTML/CSS hosted inside Android System WebView; this does not mean the experimental Rust renderer is now the daily browsing renderer.
