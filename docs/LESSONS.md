# Lessons

- Gradle said that the Kotlin plugin "was not found", although it exists: Maven Central turns away many downloads at once in a cloud session. `gradle --max-workers=1 assembleDebug` got through, and `android/build.sh` does it that way.
- The Android emulator needs `ANDROID_I_WANT_MY_TCG=yes` where the computer has no hardware acceleration, such as a cloud session. It is slow.
