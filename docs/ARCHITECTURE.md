# How the app is put together

The structure of the real apps for Linux and Android. The work itself (finding devices, encryption, sending, saving) is **not in it yet**: a made-up engine stands in its place, so everything can be tried without touching a real file or the network.

```
 crates/contract     what the parts tell each other: the state, the commands, and the Engine
     |
     +-- crates/made-up      DEMO: an engine that makes everything up. The real one replaces it
     +-- crates/screens      what is on each screen, and what every tap does
     |
 Linux                                          Android
 crates/background   holds the engine,          android/screens   draws the screens with Android's
     |               always there, no window                       own views, in Kotlin
     | socket                                       | lines of text
 crates/window       draws the screens              |
                     with GTK 4                 crates/screens    runs as a program inside the app
 linux/              start menu, icon, start
                     at sign-in, install
```

## The rules

- **The screens never do the work.** They show a `State` and send a `Command`. Which page is open and what is being typed is theirs. Everything else belongs to the engine.
- **The engine never waits.** It answers a command at once, and says when it wants to be asked again. Slow work goes in threads of its own.
- **Nothing runs on a clock.** With nothing to do, every part sleeps until something happens (must-have 13).
- **On Linux only the background program has the engine.** The window can be closed in the middle of a transfer and opened again. If the program isn't there, the window starts it.
- **The socket is for this user only.** It is in a folder in `$XDG_RUNTIME_DIR` that no other user can open. Nothing is reachable from the network.
- Code that is only for the made-up part says `DEMO`.

## Where each must-have goes

| Must-have in [brief.md](brief.md) | Where |
| --- | --- |
| 1, 2. Send and receive | A real engine in a crate of its own, next to `made-up` |
| 1. Android's share menu | `android/screens`: an entry that hands the files to the Rust program |
| 2. Pick a file | The system's own file picker, in `crates/window` and `android/screens`. The made-up list goes away |
| 4. Nothing open on the receiving side | Linux: `crates/background`, there now. It still has to ask for Accept in a notification. Android: a service around the Rust program |
| 5, 11. Finding devices, and what a VPN changes | The engine. `Network` and `Looking` in `contract` carry it to the screens |
| 6. A file arrives whole | The engine. `Stage` in `contract` has every way it can end |
| 7, 8, 10. Encryption, symbols, removing a device | The engine. `known` in the state, and the commands `Match` and `Remove` |
| 9. Nothing is saved before Accept | The engine, after the command `Accept` |
| 12. The folder | The engine keeps it, with the name and the known devices |
| 13. As light as possible | Every part. A test checks that the background program stays under 10 MB and doesn't wake up |

## Still open

- **How files travel** waits for the test on the real phone and computer ([TEST.md](TEST.md)). If Android's own Quick Share is used, the phone needs no service of ours.
- **The Android app's final name.** `android/screens` is the real app, still under the name `io.github.lutralutraq77.filedrop.screens`, so that it can be installed next to the test app in `android/app`. It takes over the name without `.screens` when the test app goes.
- **The key that signs the Android app.** Needed for the release, and it can never change after that.
- **What the window says when the background program can't start.** Now it writes the reason in the terminal and ends. If the program goes missing later, the window shows "Looking" and offers no devices. The design has no screen for either.

## Install it on Linux

```sh
bash linux/install.sh            # for this user only, and also to update
bash linux/install.sh --remove
```
