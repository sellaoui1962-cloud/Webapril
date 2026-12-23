# Changelog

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
