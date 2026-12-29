# File-drop: brief

**Approved on 29 December 2026, except must-have 11 and the lines marked (new), which still need a yes.** A change to it needs a new yes. It replaces [PLAN.md](PLAN.md) where the two differ.

## Who it is for

One person, sending files between their own Linux computer and Android phone. It may be shared with others later.

It has to be safe enough for private files. So this is a **Full** project with the extra safety checks.

## Must-haves

1. Send from the phone: tap Share, tap the computer, and accept on the computer.
2. Send from the computer: pick a file, pick the phone, and tap Accept on the phone.
3. No accounts, and no codes to type.
4. Nothing has to be open on the receiving side, and the phone can be locked.
5. A ready device is found every time, within two seconds.
6. A file arrives whole, or both sides are told that it didn't.
7. Files are encrypted on the way, and only the chosen device can read them.
8. The first time two devices meet, both show the same few symbols and you confirm once on each that they match. After that, never again. Without this, another device on the Wi-Fi could pretend to be yours.
9. Nothing is saved until the receiver accepts.
10. A device can be removed, and is then a stranger again.
11. (new) It also works when the devices are not on the same Wi-Fi but are joined by a private network, such as Tailscale or Twingate:
    - Devices that have met before are found there by themselves. The two seconds of must-have 5 count only on Wi-Fi.
    - A device that hasn't been met there is added once by its address, and the symbols are compared as usual.
    - On Twingate the phone can open a connection to the computer, but not the other way round. So the phone keeps one open while receiving is on. It needs a Twingate Connector that can reach the computer.

## Before the release

- A qualified person reviews the security and any legal duties. Who that is, and what it costs, is still open.
- Only made-up files are used for testing until then.

## Out of the first version

- (new) A server of our own for sending over the internet
- iPhone, Mac and Windows
- (new) Sending without shared Wi-Fi or a private network that the owner has already set up

## Built with

Rust, with a thin layer of Kotlin for Android's screens and share menu. No GPL code without asking.

## Time budget

About 5 hours of your time in all, for approvals and for trying things on your own devices. If that runs out, we cut must-haves or stop.

## Reasons to stop

- Android's own Quick Share with the free app Packet turns out to be good enough, also for private files. Then there is nothing to build.
- (new) Taildrop, which is part of Tailscale and already sends files between one person's Linux and Android devices, turns out to be good enough.
- (new) Keeping a connection open for Twingate drains the phone's battery too much. Then only Twingate is dropped.
- Neither Quick Share nor our own app finds a locked phone reliably.
- No qualified person can be found for the security review at a price you accept.
