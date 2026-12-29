# File-drop: brief

**Approved on 29 December 2026. Must-have 11 has changed and 12 and 13 are new since then, so the brief waits for a new yes.** It replaces [PLAN.md](PLAN.md) where the two differ.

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
11. A VPN decides where a device can be found:
    - **No VPN on:** the device is found on the home network, as in must-have 5.
    - **Any VPN on:** the device is hidden on the home network, and can be reached only through that VPN.
    - **All devices on Tailscale:** they find each other by themselves, also away from home and also the first time. Nobody types an address. The symbols are still compared once. The two seconds of must-have 5 count only in the home network.
    - **Another VPN:** the first version finds nothing through it, and says that the VPN is why.
12. Files are saved to Downloads unless you choose another folder. On the computer you can also type its path.
13. It is as light as possible, without giving up safety or any other must-have. These are the limits it is tested against:

| What | Limit |
| --- | --- |
| Computer, waiting for files | 10 MB of memory, and no processor use anyone can measure over ten minutes |
| Computer, window open | 60 MB of memory, and on screen within half a second. A closed window uses nothing |
| Phone, waiting for files | 2% of the battery in a day |
| Size to install | 10 MB on the computer, 5 MB on the phone |
| Speed | At least 90% of what the same connection reaches with a plain, unprotected copy |
| Memory for big files | The same for 10 GB as for 10 MB |

The phone's battery use can only be measured on the real phone. If a limit turns out to be impossible, you decide what gives way.

What must-have 11 costs: a device with a VPN on and a device without one don't find each other, even in the same room. The computer does the finding on Tailscale, because an Android app can't see who else is there. So two phones without a computer don't find each other on Tailscale in the first version.

## Before the release

- A qualified person reviews the security and any legal duties. Who that is, and what it costs, is still open.
- Only made-up files are used for testing until then.

## Out of the first version

- A server of our own for sending over the internet
- iPhone, Mac and Windows
- Sending without a shared home network or Tailscale
- Finding devices through any VPN other than Tailscale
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
