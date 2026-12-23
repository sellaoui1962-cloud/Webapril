# April Web View 0.19.0 — Interface redesign

## Browser chrome
- Reduced the top toolbar, address field, dock, button heights, and corner radii.
- Kept the browser chrome transient: it hides after inactivity and returns on page touch/scroll.
- Page content expands into the released space because the toolbar and dock are removed from layout when hidden.
- Kept the persistent immersive/full-screen lock and exposed it directly in the settings screen.
- Replaced the visible `MIC` label with a dedicated microphone vector icon.

## Home screen
- Reduced horizontal page margins and card corner radii to give content more usable width.
- Tightened the hero, search, shortcut, shield, and quick-tool surfaces while retaining the deep blue/violet visual identity.

## Settings
- Replaced the small generic settings alert with a full-height branded settings surface.
- Added compact grouped sections, theme selectors, live switches, and direct controls for privacy, April Shield, immersive mode, desktop mode, developer tools, search engine, tabs, extensions, and data clearing.

## Build status
- Source changes only. Android SDK/Gradle are not available in this environment, so APK compilation and device testing have not been performed.
