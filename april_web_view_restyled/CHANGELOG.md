# April Web View 0.18.11

- Replaced the basic settings alert with a dedicated, scrollable settings screen.
- Added a branded hero header, dark navy/blue/purple gradient styling, outlined glass-like setting cards, and category icons.
- Added expandable General, Appearance, Privacy & Security, and About sections.
- Kept the existing theme preference and clear-history action connected to their existing handlers.
- Kept the browser engine and navigation behavior unchanged.
- Build status: not compiled in this environment (Android Gradle wrapper/SDK unavailable).

## 0.18.10 (not yet built)
- Fixed the launch crash: the bottom toolbar (`bottom`) was never created.
- Fixed the JNI name of `commandNative`, without which April Shield did nothing.
- A lost WebView renderer now reloads the tab instead of closing the app.

## 0.18.9
- Make optional Rust JNI loading failure non-fatal to the Android browser shell.
- Add safe fallback for native command bridge when the Rust library is unavailable.
- Replace legacy launcher graphic with a custom Android adaptive vector icon.

## 0.18.8\n- Fix missing closing parentheses in five `setBackground(GradientDrawable().apply { ... })` calls that prevented Kotlin parsing.\n- Android versionCode 32.\n\n## 0.18.7
- Replace ambiguous Kotlin synthetic `text` and `background` properties with explicit Android setters.
- Android versionCode 31.

## 0.18.6
- Fix Kotlin receiver-property shadowing in WebActivity glass header and microphone button (`this.background`, `this.text`).
- Android versionCode 30.

# Changelog

## 0.18.5
- Restyled the actual daily-browser `WebActivity` chrome with a glass-inspired header, centered tab-count pill, April Shield action, refreshed address/search row, and floating neon bottom dock.
- Reworked the start page hero with a custom A-and-orbit SVG mark, dark indigo waves/glows, neon search pill, live Shield state, and glass-style quick-access and quick-tool cards.
- Added a voice-search action on the start page that calls the existing Android speech-recognition flow.
- Quick Tools now present Private Mode, Clear Data, Settings, and Themes; routes continue to use existing browser actions.
- Preserved existing tab/session, history, bookmarks, downloads, menu, navigation, and search handlers.
- Android versionCode 29 and versionName 0.18.5. Source-only update; Gradle build and device rendering remain unverified.

## 0.18.3
- Reworked the Rust-rendered home page to follow the supplied April Web View visual reference: deep navy surfaces, blue/violet accents, branded hero panel, quick-site tiles, and privacy card.
- Quick-site tiles now use remote site favicons for Google, YouTube, X, and Wikipedia, with image downloads handled by the existing bounded Rust image cache.
- Refined Android bottom navigation into rounded dark controls and improved address-field colors.
- Refined the custom April launcher vector mark; no emoji artwork is used.
- Source update only: Android/Rust builds and device rendering have not been verified in this environment.


## 0.18.1
- Fix Kotlin receiver-name collisions in browser UI construction (`top`, `bottom`, `current`, and `background`).
- Use `WebSettingsCompat` for the Safe Browsing setting supported by AndroidX WebKit.
- Increment Android versionCode to 25.
- This is a source-level build fix; compilation still needs confirmation in GitHub Actions.


## 0.18.0
- Fixed float sizing: removed an unintended 0.5 CSS-pixel expansion that caused the `text_flows_beside_a_float` CI test to fail (100.5px instead of 100px).
- Added regression coverage for exact left/right float widths and text flow beside floats.
- Android versionCode is 24 and versionName is 0.18.0.
- CI/build verification is still required; no successful run is claimed here.

## 0.17.0
- Removed the per-layout temporary `HashMap` of computed styles.
- The layout engine now borrows `StyleTree` and uses its existing `NodeId` index for style lookups.
- This avoids rebuilding and duplicating the style index on each layout pass; no speedup is claimed without benchmarks.
- Android versionCode is 23 and versionName is 0.17.0.


## 0.15.0
- Added a dedicated Arabic settings dialog.
- Added persistent system/light/dark appearance selection.
- Introduced coordinated April blue, violet, and teal Material 3 color schemes.
- Refined the address field and browser navigation surfaces with rounded shapes and themed surfaces.
- Kept unsupported advanced preferences out of the settings UI rather than presenting nonfunctional switches.

## 0.14.0
- Browser interface and tab/extension source updates.

## 0.18.2
- Refreshed the Android start page with a more modern April visual system, responsive cards, and refined dark/light surfaces.
- Quick links, bookmarks, and recent pages now request site favicons automatically through the Google S2 favicon endpoint, with a styled letter fallback if an icon fails to load.
- Reworked the launcher vector mark into a distinctive geometric April A symbol; no emoji assets are used.
- Updated Android versionCode to 26.
- Build and device verification have not been performed in this environment.


## 0.18.4
- Reworked the Android start page to closely follow the supplied April Web View reference: dark navy layered background, illuminated blue-violet surfaces, custom vector A mark, branded hero, quick sites, April Shield, quick tools, bookmarks, and recent history.
- Added touch press feedback and functional start-page routes for tabs, bookmarks, history, downloads, settings, private tabs, and Shield level cycling.
- Added an address/search entry route from the home page.
- Android versionCode 28.
- Build and device verification remain pending.
