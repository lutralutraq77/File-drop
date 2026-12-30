# File-drop

Send files between Linux and Android, as easily as AirDrop.

**The app itself can't send anything yet.** Its screens and structure are there, with made-up devices. What does work is the test for step 1. It shows whether a computer and a phone find each other and swap a file. Nothing is encrypted yet, so use it at home and not for private files. The plan is in [docs/PLAN.md](docs/PLAN.md).

- `src/` is the test: the Rust program that finds devices and sends files. It runs on Linux, and inside the Android app.
- `android/app` is a plain test app around it, in Kotlin.
- The other folders in `crates/`, with `linux/` and `android/screens`, are the real app, with made-up data. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and [docs/SCREENS.md](docs/SCREENS.md).
- `crates/home-network` comes from Feature-stack.

## Try it

[docs/TEST.md](docs/TEST.md) has the steps.

## Build it

```sh
cargo build --release                       # target/release/file-drop
ANDROID_HOME=~/Android/Sdk android/build.sh # android/app/build/outputs/apk/debug/app-debug.apk
(cd android && gradle :app:testDebugUnitTest) # the test of the Android screen
bash scripts/check.sh                       # the check. It covers the Rust code, not the Android app
```
