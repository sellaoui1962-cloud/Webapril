# April Web View (AWV) 0.1.0

An independent web engine written in Rust, targeting Android ARM64.
It is **not** a browser yet: 0.1.0 is an HTML parser and DOM only.

**Verification status: CI passed on GitHub Actions (check, tests, example).
**

## Build
Needs Rust 1.74 or newer (from the features used).

    cargo fmt --all
    cargo check --workspace
    cargo test --workspace
    cargo run -p awv_html --example basic

## Implemented 
Tokenizer, forgiving tree builder, arena DOM with manipulation and attributes,
serializer, input limits, errors, minimal stderr logging.

## Missing
CSS, layout, rendering, JavaScript, networking, storage, images, fonts, Android.

## Dependencies
None outside the standard library.

## Test results
14 tests, passing in CI.

## Known limitations
- Not WHATWG conforming; html5lib-tests have not been run.
- No adoption agency algorithm: misnested formatting (`<b><i></b></i>`) differs from browsers.
- No table fixups (implied `tbody`, foster parenting), no frameset, no SVG/MathML rules.
- `<template>` has no separate content fragment; stray `</p>` creates no element.
- Only `amp lt gt quot apos nbsp copy reg` and numeric references; `;` is required.
- Input must already be UTF-8 text; no charset detection.
- Comments and doctypes are simplified (doctype keeps only the name).
