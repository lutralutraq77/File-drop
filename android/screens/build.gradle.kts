plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "io.github.lutralutraq77.filedrop.screens"
    compileSdk = 36
    buildToolsVersion = "36.0.0"
    defaultConfig {
        applicationId = "io.github.lutralutraq77.filedrop.screens"
        minSdk = 29
        targetSdk = 36
        versionCode = 1
        versionName = "screens 1"
    }
    // The Rust program is run as a program, so it has to be a real file on the phone.
    packaging { jniLibs { useLegacyPackaging = true } }
    testOptions { unitTests { isIncludeAndroidResources = true } }
}

kotlin { jvmToolchain(21) }

// Only for the tests. Nothing of these goes into the app.
dependencies {
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.robolectric:robolectric:4.16")
}
