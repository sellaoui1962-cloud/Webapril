# April Web View 0.18.6 build fix

The previous Android build failed because local variables named `background` and `text` inside `buildUi()` shadowed Android View properties in Kotlin `apply` scopes.

Fixes:
- Header container now assigns `this.background`.
- Microphone button now assigns `this.text` and `this.background`.
- Android versionName is 0.18.6 and versionCode is 30.

This is a source-level correction. Gradle/Android SDK were not available here, so a successful APK build has not been verified. Run the Android GitHub Actions workflow.
