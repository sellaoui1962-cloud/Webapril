# Changelog

## 0.12.0 — CSS style lookup optimization

- Added a NodeId-to-entry index to `StyleTree`, changing repeated `get(node)` lookups from a linear scan to an average constant-time hash lookup.
- Preserved document-order iteration through the existing entries vector; the index is an internal acceleration structure.
- Updated Cargo workspace and Android app metadata to 0.12.0 (versionCode 18).
- This is a targeted Rust-side performance improvement; it does not change CSS feature coverage or make the experimental renderer a complete browser engine.

Verification: source changes only. The current editing environment has no `rustc`, `cargo`, Gradle, Android SDK or device runtime. Compilation, tests, benchmarks and APK generation have NOT been verified here.

## 0.11.0 — Rust engine hardening

- Hardened ad-block request host extraction by using the standards-aware `url` parser instead of manually splitting URL authority strings.
- Correctly handles URL user-info, explicit ports and IPv6 host syntax during request classification.
- Invalid request/page URLs are now excluded from third-party classification rather than being parsed as arbitrary host text.
- Added regression tests for malformed URLs and deceptive hostname suffixes.
- Bumped Cargo workspace and Android app metadata to 0.11.0 (versionCode 17).
- Kept the Rust renderer and Android System WebView browser path explicitly separate; this release does not claim the Rust engine is a complete modern-site browser.

Verification: source changes only. The current editing environment has no `rustc`, `cargo`, Gradle, Android SDK or device runtime. Compilation, tests and APK generation have NOT been verified here.

## 0.10.2 — browser workflow improvements

- Added in-page text search with next/previous result navigation and match clearing.
- Added a lightweight reader-mode toggle that extracts the main article/main/body content into a removable reading overlay. This is best-effort and may not work on every site.
- Added offline page archiving through Android WebView's MHTML archive API, stored in the app-specific Documents directory.
- Kept media playback user-gesture gated and retained secure mixed-content and local-file restrictions.
- Updated Android app version metadata to 0.10.2 (versionCode 16).

Verification note: this environment does not include the Android SDK, Gradle, Kotlin compiler, Rust toolchain, or device runtime. These changes are source-level only and have not been compiled or device-tested here.


## 0.10.0 — project audit and documentation correction
- Documented the two distinct execution paths: Android System WebView browser UI and experimental Rust rendering engine.
- Documented implemented browser features and security/compatibility limitations.
- Added reproducible Rust and Android build instructions.
- No compile, test, or APK success is claimed: this editing environment has no Rust/Android build toolchain.

## Earlier history
- See Git history and crate-level tests for implementation details. Previous version labels in older documents were inconsistent and should not be treated as verified release tags.

## 0.10.1 — conservative performance and safety defaults

- Enabled explicit hardware acceleration for the Android browser activity.
- Kept the WebView HTTP cache on the provider's default cache policy.
- Enabled Safe Browsing when supported by the installed provider.
- Disallowed mixed-content loads and retained disabled file/content access for remote pages.
- Bounded background renderer priority to help Android reclaim memory under pressure.
- Added user-visible main-frame network and server-error feedback.
- Added `PERFORMANCE.md` with an honest, repeatable benchmark protocol and next optimization priorities.

No speed ranking or benchmark result is claimed; this environment does not include the Android build toolchain or a test device.
