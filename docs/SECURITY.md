# Security
Pre-release; do not use with untrusted content in production. Not audited or fuzzed.
- `unsafe` is forbidden workspace-wide.
- Input size, open-element depth and attributes per tag are limited. There is no
  total node-count limit.
- The serializer is not a sanitizer. Script or style text set through the DOM API
  can contain a closing tag and break out when re-parsed.
- No origin model exists yet; it is required before networking ships.
