# Lessons

- Gradle said that the Kotlin plugin "was not found", although it exists: Maven Central turns away many downloads at once in a cloud session. `gradle --max-workers=1 assembleDebug` got through, and `android/build.sh` does it that way.
- The Android emulator needs `ANDROID_I_WANT_MY_TCG=yes` where the computer has no hardware acceleration, such as a cloud session. It is slow.
- A GTK `line-height` in CSS multiplies the font's own line height, not the letter size: 1.15 there looks like 1.45 on a web page (`crates/window/src/style.css`).
- `*:focus-visible` in GTK also matches everything around the widget with the focus. Use `button:focus-visible`.
- `cargo mutants` in this folder only looks at the main package, so `scripts/mutation.sh` says "No mutants to test" for a change in `crates/`. Run `xvfb-run -a cargo mutants --workspace --in-diff <a file with the diff>` for those.
- Maven Central can refuse a cloud session with "429 Too Many Requests". The mirror `https://maven-central.storage-download.googleapis.com/maven2` has the same files, also for Robolectric (`robolectric.dependency.repo.url`).
- Gradle doesn't see that the Rust program behind the phone's screens changed, and gives the old result. Run `gradle :screens:cleanTestDebugUnitTest :screens:testDebugUnitTest`, and look at the time in the result.
- Two GTK applications without a name clash in one program when there is a session bus, as on GitHub and a normal desktop, but not in a cloud session. Give each test its own name, and try the window's tests with `dbus-run-session -- xvfb-run -a cargo test -p file-drop-window`.
