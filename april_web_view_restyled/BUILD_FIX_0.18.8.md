# April Web View 0.18.8 build fix

The 0.18.7 GitHub Actions log reports Kotlin parser errors in `WebActivity.kt`:
- Expecting `)` at lines around 568, 734, 1014, 1067 and 1090.
- `setOnClickListener` unresolved as a follow-on parser error.

Root cause: several `setBackground(GradientDrawable().apply { ... })` calls had a closing `}` but were missing the closing `)` for `setBackground`.

This release closes those calls in:
- tab cards
- extension cards
- settings rows
- search-engine selector
- clear-data button

Android versionName: 0.18.8
Android versionCode: 32

This is a source-level fix; Gradle was not available in the editing environment, so the APK build is not claimed as verified.
