# AWV Browser 0.7
Audit of 0.6: engine, Arabic text and Android demo worked in CI and on a device.
Missing: networking, navigation, browser UI.

Added: address bar and search (DuckDuckGo HTML), back, forward, home, reload,
stop, links, HTTPS/HTTP 1.1, redirects, gzip/Brotli, charsets, linked CSS.

Limits: no JavaScript, images, forms, cookies, cache, tabs or downloads; no
HTTP/2; no `@media`, flex or grid. Stylesheets load one at a time. Layout and
painting run on the UI thread and keep the whole page as bitmaps. Stop discards
the result but does not abort the connection. History is memory only and is lost
when Android ends the process. Trusted roots are bundled, not the system's.
