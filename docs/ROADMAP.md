# Roadmap
- 0.1.1: get CI green; run html5lib-tests; fuzz the parser.
- 0.2: CSS tokenizer, parser, selectors, cascade.
- 0.3: layout. 0.4: wgpu rendering. 0.5: JavaScript behind a trait.
- 0.6: networking (HTTPS, cookies, origin isolation). 0.7: Android (JNI, Kotlin, NDK).


## 0.12.0 completed
- [x] Index computed styles by `NodeId` to avoid repeated linear scans.
- [ ] Measure the time and memory trade-off on representative small and large documents before claiming a measured speedup.


## 0.16.0
- Persist history-saving and desktop-mode preferences.
- Surface the tab-cap preference and clarify the two rendering paths in About.
- Build and device verification remain required.


## 0.17.0
- [x] Reuse the indexed CSS `StyleTree` directly during layout instead of allocating a temporary style map per layout pass.
- [ ] Benchmark layout time and peak memory on small, medium, and large documents before publishing performance claims.
- [ ] Add incremental style/layout invalidation only after DOM mutation and dependency tracking are defined.


## 0.18.0
- [x] Remove the 0.5 CSS-pixel float-width inflation identified by CI.
- [x] Add regression tests for left and right float sizing/text flow.
- [ ] Run the full workspace CI and fix any additional failures.
