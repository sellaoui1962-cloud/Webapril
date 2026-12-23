# awv_render 0.4.0
Display list plus a CPU rasterizer writing PNG: backgrounds, solid borders,
transparency, clipping to the canvas, scrolling, scaling, Latin text.

Missing: `wgpu` backend, images, italics, font-family selection, kerning, shaping,
right-to-left text, element clipping (`overflow`).

Dependencies: `fontdue` (font rasterizing), `png` (encoding). Bundled fonts:
DejaVu Sans, see `crates/awv_render/fonts/LICENSE-DejaVu.txt`.
