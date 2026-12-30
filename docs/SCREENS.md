# Trying the screens

Every screen of the design, as real programs for the computer and the phone. All devices, files and folders in them are **made up**: nothing is sent, saved or read, and the phone app can't use the network.

## Computer

The window starts a small background program, `file-drop-background`, which goes on after the window is closed. `pkill -f file-drop-background` ends it.

Needs GTK 4.6 or newer, and looks right with the fonts Inter (or Adwaita Sans) and JetBrains Mono installed.

```sh
cargo build --release -p background -p file-drop-window
target/release/file-drop-window
```

## Phone

```sh
ANDROID_HOME=~/Android/Sdk android/build.sh   # android/screens/build/outputs/apk/debug/screens-debug.apk
```

## What to try

1. Tap a device, choose files and send them.
2. Under Settings, "Try a situation (made up)" shows what can go wrong. "Get files" there lets a device send you something. This list is not part of the design.
3. On the computer, drag a file onto a device.

## How it works

- `crates/screens` decides what is on each screen and what every tap does. The made-up devices and files come from `crates/made-up`. How it all fits together is in [ARCHITECTURE.md](ARCHITECTURE.md).
- `crates/window` draws that with GTK 4.
- `android/screens` draws the same with Android's own views. The Rust program runs behind it and writes one line of JSON for each screen.

## Tests

```sh
xvfb-run -a bash scripts/check.sh                                               # all of the Rust code. xvfb-run is only for a computer without a screen
cargo build -p screens && (cd android && gradle :screens:cleanTestDebugUnitTest :screens:testDebugUnitTest)     # the phone's screens
```
