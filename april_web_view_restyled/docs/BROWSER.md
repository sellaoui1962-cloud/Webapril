# Browser feature and architecture status

| Feature | Current implementation | Important limitation |
|---|---|---|
| Tabs | WebActivity tab list, tab groups, restore recently closed | In-memory/session persistence is basic |
| Bookmarks | Local SharedPreferences list | No folder hierarchy or import/export UI yet |
| History | Local bounded list with title and URL | No database-backed indexing; private/no-history paths must be tested |
| Downloads | Android DownloadManager with confirmation | No in-app queue controls for pause/resume |
| Ad/tracker blocking | Rust filter engine invoked for subresource requests | Subset of filter syntax; not comprehensive; classification is basic |
| Private tabs | Android WebView multi-profile when supported | Provider-dependent; do not assume isolation on unsupported providers |
| Desktop mode | User-agent and viewport setting | Not a full desktop browser environment |
| Fullscreen | Immersive system UI and video custom view | Requires device testing for edge-to-edge and gesture navigation |
| Extensions | User-installed matching JavaScript snippets | Not a sandboxed general-purpose extension API; scripts have page privileges |
| Developer tools | Console, request log, DOM/source inspection, JS evaluation | Lightweight diagnostics, not full DevTools |
| Rust renderer | HTML/CSS/layout/painter path via JNI | Experimental; not the daily browser renderer |

## Required before a public release

1. Build and run CI on a clean checkout; verify ARM64 `.so` packaging and APK installation.
2. Test TLS failures, redirects, mixed content, downloads, and navigation on-device.
3. Replace arbitrary extension snippets with a permissioned and isolated extension model before promoting extensions as a secure feature.
4. Add persistent bookmark/history database, export/import, and clear-data tests.
5. Test private-profile deletion and confirm cookies/storage are isolated on each supported WebView provider.
6. Improve adblock filter parsing and test against maintained filter-list fixtures.
7. Do not advertise the Rust renderer as a replacement for Android WebView until it passes meaningful web-platform compatibility tests.
