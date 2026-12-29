# File-drop: plan

Agreed on 29 December 2026. [brief.md](brief.md), approved later that day, replaces it where the two differ.

## Recommendation

An app for Linux and Android, in Rust, with a thin layer of Kotlin for Android's screens and share menu. It is for one person now, and may be shared later, so no GPL code goes in without asking.

## Done when

- Tap Share, tap the device, and the other side taps Accept. Nothing else is needed.
- No accounts and no codes.
- Nothing has to be open on the receiving side.
- A ready device is found every time, within a second or two.
- A file arrives whole, or both sides are told that it didn't.
- Files are encrypted on the way.

## Not in v1

- Sending over the internet
- iPhone, Mac and Windows

## Risks

1. **The phone isn't found**, above all with its screen off. Tested in step 1.
2. **Quick Share isn't ours.** Google can change it, and the known Rust versions for Linux are GPL-3.0. Tested in step 1.
3. **Both devices need the same Wi-Fi.** AirDrop doesn't. To look into in step 1.

## Milestones

1. Prove the connection: one file each way, with Quick Share and with our own app. Choose one.
2. A clickable mock-up of the device list, the Accept prompt and the progress view.
3. The app, one feature at a time: send, receive in the background, the share menus, several files.
4. Test on the real devices, and release.
