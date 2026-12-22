# Security
Pre-release; do not use with untrusted content in production. Not audited or fuzzed.
- `unsafe` is forbidden workspace-wide.
- Input size, open-element depth and attributes per tag are limited. There is no
  total node-count limit.
- The serializer is not a sanitizer. Script or style text set through the DOM API
  can contain a closing tag and break out when re-parsed.
- No origin model exists yet; it is required before networking ships.


## 0.11.0 ad-block URL parsing

Request host extraction uses the `url` crate so user-info, ports and IPv6 literals are not interpreted by ad-hoc string splitting. Invalid URLs are not classified as third-party requests. The ad-block engine remains a limited filter-syntax implementation. Its registrable-domain comparison is an approximation and does not yet use the Public Suffix List; do not treat it as a complete third-party isolation boundary.
