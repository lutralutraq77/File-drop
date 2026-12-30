# Status: File-drop

Updated: 30 December 2026

## Pieces

0 of 4 done

Finished when: a file goes from the phone to the computer, or back, with Share, one tap on the device and one tap on Accept.

1. Prove the connection: in progress (left: the test on the real phone and computer, and the choice)
2. Clickable mock-up: in progress (left: the owner tries the screens on the real computer and phone, two rounds of changes at most, and approves the design)
3. The app: in progress (done: the structure of both apps, with a made-up engine, see [ARCHITECTURE.md](ARCHITECTURE.md). Left: the approved design and spec, then every feature)
4. Test and release: not started

## Decisions

- The approved [brief](brief.md) sets the target, and [progress.md](progress.md) tracks the workflow's steps.
- Working without shared Wi-Fi is not in the first version.
- Rust, with Kotlin only for Android's screens and share menu.
- For one person now, maybe shared later. So nothing under GPL is copied without asking.
- GTK 4 draws the computer's window, and Android's own views the phone's screens. Both draw the same description, made in `crates/screens`. Chosen on 29 December 2026.
- On the computer a small background program does the work, and the window only shows it.
- The test app has no encryption. The real one will.

## Next step

Do the test in [TEST.md](TEST.md) and write down the results. Try the made-up screens with [SCREENS.md](SCREENS.md).
