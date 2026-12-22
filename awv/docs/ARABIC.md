# Arabic and right-to-left text (0.5.0)
Supported: joining and ligatures (`rustybuzz`), bidirectional reordering
(`unicode-bidi`), `dir="rtl"`, CSS `direction`, right-aligned RTL lines.

Not supported: `dir="auto"`, `text-align`, `unicode-bidi` CSS, mirrored list and
table layout. Joining is lost when one word is split across elements.
Bracket pairs are resolved per line, not per paragraph.
