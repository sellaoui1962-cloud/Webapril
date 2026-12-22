# Roadmap
- 0.1.1: get CI green; run html5lib-tests; fuzz the parser.
- 0.2: CSS tokenizer, parser, selectors, cascade.
- 0.3: layout. 0.4: wgpu rendering. 0.5: JavaScript behind a trait.
- 0.6: networking (HTTPS, cookies, origin isolation). 0.7: Android (JNI, Kotlin, NDK).


## 0.12.0 completed
- [x] Index computed styles by `NodeId` to avoid repeated linear scans.
- [ ] Measure the time and memory trade-off on representative small and large documents before claiming a measured speedup.
