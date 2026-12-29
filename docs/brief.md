# File-drop: brief

**Draft, not approved yet.** Lines marked (suggested) are Claude's and still need your yes or a change. The rest comes from the plan in [PLAN.md](PLAN.md).

## Who it is for

One person, sending files between their own Linux computer and Android phone. It may be shared with others later.

## Must-haves

1. Send from the phone: tap Share, tap the computer, and accept on the computer.
2. Send from the computer: pick a file, pick the phone, and tap Accept on the phone.
3. No accounts and no codes.
4. Nothing has to be open on the receiving side, and the phone can be locked.
5. A ready device is found every time, within two seconds.
6. A file arrives whole, or both sides are told that it didn't.
7. Files are encrypted on the way.
8. Nothing is saved until the receiver accepts. (suggested)

## Out of the first version

- Sending over the internet
- iPhone, Mac and Windows
- Working without shared Wi-Fi (suggested)

## Built with

Rust, with a thin layer of Kotlin for Android's screens and share menu. No GPL code without asking.

## Time budget (suggested)

About 5 hours of your time in all, for approvals and for trying things on your own devices. If that runs out, we cut must-haves or stop.

## Reasons to stop (suggested)

- Android's own Quick Share with the free app Packet turns out to be good enough. Then there is nothing to build.
- Neither Quick Share nor our own app finds a locked phone reliably.
