# awv_layout 0.3.0
Supported: block stacking, sibling margin collapsing, padding, borders, px/% widths,
auto-margin centering, px heights, word wrapping, `<br>`, viewport and scroll range.

Not supported: right-to-left and bidirectional text (including Arabic), real font
metrics, parent/child margin collapsing, percentage heights, positioning, floats,
flex, grid, tables, list markers, text-align, preformatted whitespace, box styling on
inline elements. `inline-block` behaves as block. Words only break at ASCII spaces.
Content nested deeper than 256 levels is not laid out.
