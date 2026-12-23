# April Web View — Performance plan

## Current status

The daily browsing activity (`WebActivity`) currently uses the Android System WebView provider. The Rust crates are a separate experimental rendering-engine path. Therefore, performance of daily browsing depends on the Android WebView provider, Android version, device, network, and the site's own scripts. AWV must not claim to be the fastest browser without repeatable device benchmarks.

## Changes in this update

- Keep hardware-accelerated WebView rendering enabled.
- Use the provider's normal HTTP cache policy (`LOAD_DEFAULT`) rather than bypassing cache.
- Keep third-party cookies disabled.
- Keep local file/content access disabled for remote pages.
- Reject mixed-content loads.
- Enable Safe Browsing when the installed provider exposes the feature.
- Bound the renderer's priority so Android can reclaim background renderer memory under pressure.
- Keep image loading enabled for normal site compatibility.
- Surface main-frame network/HTTP server errors to the user.

These are conservative defaults, not a guarantee of faster performance on every device.

## Benchmark protocol

Run on the same device, Android build, WebView provider version, network, and site set. Compare at least five cold and five warm runs per site. Record median and p90 for:

- app cold start;
- navigation start to DOM content loaded (where measurable);
- navigation start to page load;
- first contentful paint (where measurable);
- peak app memory (PSS);
- CPU time;
- number of requests and transferred bytes;
- blocked ad/tracker requests.

Test with cache cold and warm separately. Do not compare a warm-cache AWV run with a cold-cache competitor run. Use identical privacy/filter settings. Report device model, Android version, WebView provider/version, network type, test date, and exact URLs. Do not publish synthetic or fabricated results.

## Next engineering priorities

1. Move request filtering off expensive synchronous paths where the platform API permits it; keep interception decisions bounded and allocation-light.
2. Replace the current simple history/bookmark preference serialization with a transactional local database and bounded queries.
3. Add a real resource priority scheduler only to the independent Rust network engine after it supports subresources and cancellation.
4. Add repeatable Android macrobenchmarks and memory profiling before tuning cache sizes or tab limits.
5. Keep the Rust renderer and the daily WebView browser clearly distinguished until the Rust engine passes web-platform compatibility and security tests.


## 0.17.0 source-level change

The layout engine no longer collects the complete `StyleTree` into a fresh `HashMap` for every layout pass. It borrows `StyleTree` and performs lookups through the index already built by CSS computation. This should reduce temporary allocations and duplicate index storage during layout, but the effect has not been measured. Use the benchmark protocol above before describing it as a runtime speed improvement.
