# File-drop: brief

**Approved on 29 December 2026, and again the same day with Tailscale added (must-have 11).** A change to it needs a new yes. It replaces [PLAN.md](PLAN.md) where the two differ.

## Who it is for

One person, sending files between their own Linux computer and Android phone. It may be shared with others later.

It has to be safe enough for private files. So this is a **Full** project with the extra safety checks.

## Must-haves

1. Send from the phone: tap Share, tap the computer, and accept on the computer.
2. Send from the computer: pick a file, pick the phone, and tap Accept on the phone.
3. No accounts, and no codes to type.
4. Nothing has to be open on the receiving side, and the phone can be locked.
5. A ready device in the same home network (LAN) is found every time, within two seconds. Each device can be on Wi-Fi or on a cable.
6. A file arrives whole, or both sides are told that it didn't.
7. Files are encrypted on the way, and only the chosen device can read them.
8. The first time two devices meet, both show the same few symbols and you confirm once on each that they match. After that, never again. Without this, another device on the network could pretend to be yours.
9. Nothing is saved until the receiver accepts.
10. A device can be removed, and is then a stranger again.
11. It also works when the devices are not in the same home network but are joined by Tailscale:
    - Devices that have met before are found there by themselves. The two seconds of must-have 5 count only in the home network.
    - A device that hasn't been met there is added once by its address, and the symbols are compared as usual.

## Before the release

- A qualified person reviews the security and any legal duties. Who that is, and what it costs, is still open.
- Only made-up files are used for testing until then.

## Out of the first version

- A server of our own for sending over the internet
- iPhone, Mac and Windows
- Sending without a shared home network or Tailscale
- Twingate. It is for a later version: its documentation shows no way to reach a phone, so the phone would have to keep a connection open

## Built with

Rust, with a thin layer of Kotlin for Android's screens and share menu. No GPL code without asking.

## Time budget

About 5 hours of your time in all, for approvals and for trying things on your own devices. If that runs out, we cut must-haves or stop.

## Reasons to stop

- Android's own Quick Share with the free app Packet turns out to be good enough, also for private files. Then there is nothing to build.
- Taildrop, which is part of Tailscale and already sends files between one person's Linux and Android devices, turns out to be good enough.
- Neither Quick Share nor our own app finds a locked phone reliably.
- No qualified person can be found for the security review at a price you accept.
