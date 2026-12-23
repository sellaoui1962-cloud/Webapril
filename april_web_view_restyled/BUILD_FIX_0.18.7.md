# April Web View 0.18.7 — Kotlin setter fix

The 0.18.6 build log still reports Kotlin synthetic-property resolution errors for the microphone Button: `text` is resolved as an immutable/integer symbol and `background` as an integer property. This release avoids those synthetic properties and calls the Android Java setters explicitly:

- `setText("MIC")`
- `setBackground(GradientDrawable { ... })` for the microphone button
- `setBackground(GradientDrawable(...))` for the header

Android versionName: 0.18.7; versionCode: 31.

Source-level correction only. The Android Gradle build has not been run in this environment. Please run GitHub Actions to verify compilation.
