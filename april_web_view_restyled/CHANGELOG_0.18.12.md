# April Web View 0.18.12

## Full-page browser controls
- The top browser header/search row and bottom navigation dock automatically hide after 2.6 seconds of inactivity.
- The web page expands into the freed space; no page content is hidden or resized internally.
- Touching the web page reveals the controls temporarily. The touch is still passed to the website, preserving taps and scrolling.
- Focusing the address field keeps the controls visible while typing.
- Added a persistent **قفل ملء الشاشة** menu option. When enabled, Android system bars stay hidden; touching the page reveals browser controls temporarily. The setting persists across launches.
- Back exits the persistent full-screen lock.

The Android APK was not built or device-tested in this environment because no Android SDK/Gradle installation is available.
