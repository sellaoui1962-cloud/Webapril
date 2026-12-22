# Architecture
- `awv_core`: errors, limits, logging.
- `awv_dom`: arena document; depends on core.
- `awv_html`: tokenizer -> tree builder -> serializer; depends on core and dom.

Planned crates (created when they have working code): css, layout, render, js,
network, storage, platform, plus `android/`. Tests live in each crate, because a
virtual workspace does not run a top-level `tests/` directory.

The tokenizer currently decides raw-text mode itself; conformance work should
move that control to the tree builder.


## CSS style lookup index (0.12.0)

`StyleTree` retains its document-order vector for iteration and also stores a private `NodeId -> entry index` map. Repeated `get(NodeId)` calls therefore avoid scanning the full style vector. This optimizes consumers such as layout and painting without changing cascade semantics or supported CSS syntax. The extra map uses additional memory proportional to the number of styled elements.
