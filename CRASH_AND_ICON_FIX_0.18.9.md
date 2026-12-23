# April Web View 0.18.9 — startup resilience and launcher icon

The reported symptom is that the app opens and immediately closes. The exact runtime exception is not present in the supplied screenshot, so the root cause cannot be confirmed without Logcat. This patch hardens one high-risk startup path: loading the optional Rust JNI library. If `libawv_platform.so` is absent or fails to load, the Android System WebView browser shell now remains launchable and native-only protection commands fall back safely.

Also replaces the legacy launcher drawable reference with a proper Android adaptive icon using custom vector artwork and a deep navy background.

Version: 0.18.9; versionCode: 33.

Important: this is a defensive source patch, not a verified runtime fix. If it still closes, capture the `FATAL EXCEPTION` block from Android Logcat (or use `adb logcat -d -s AndroidRuntime:E`) so the actual exception can be fixed precisely.
