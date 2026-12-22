plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "org.aprilwebview.demo"
    compileSdk = 34
    defaultConfig {
        applicationId = "org.aprilwebview.demo"
        minSdk = 29
        targetSdk = 34
        versionCode = 6
        versionName = "0.6.0"
        ndk { abiFilters += "arm64-v8a" }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions { jvmTarget = "17" }
}
