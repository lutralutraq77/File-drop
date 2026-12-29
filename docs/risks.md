# Risks

**Draft.** What could be lost, leaked or abused, by whom, and what is planned to stop it. Nothing here is built yet: the test app has no encryption.

| # | What could happen | By whom | What will stop it |
| --- | --- | --- | --- |
| 1 | A file is read on its way | Anyone on the same Wi-Fi | Encryption between the two devices |
| 2 | A file goes to a device that pretends to be yours | Someone on the same Wi-Fi | Checking matching symbols once, when two devices first meet. Known devices are recognised by a key, not by name |
| 3 | A file goes to the wrong device by mistake | You | Known devices are marked, and the name is shown before sending |
| 4 | Unwanted or harmful files arrive | Someone nearby | Nothing is saved before Accept, and a received file is never opened or run by itself |
| 5 | A file overwrites another or lands outside the download folder | A sender with a crafted file name | Names are cleaned, and an existing file is never replaced |
| 6 | The disk fills up, or the app is flooded with requests | Someone nearby | Limits on size, waiting requests and tries |
| 7 | A lost phone or computer can still send and receive | Whoever has it | Remove that device on the other one |
| 8 | A file arrives damaged or in part without anyone knowing | A bad connection | A check of the whole file, and a clear message on both sides |
| 9 | File names show up in logs or on a locked screen | Whoever sees the screen or logs | No file names in logs, and none on a locked screen |
| 10 | Your device name tells others on the Wi-Fi who you are | Anyone on the same Wi-Fi | The name can be changed. What strangers see is decided in the spec |
| 11 | Someone else on the same Tailscale network reaches the app | A colleague, a guest or a stolen device in that network | The same symbols, keys and Accept as on Wi-Fi. Being in the private network counts for nothing by itself |
| 12 | A device stays visible on the home network while a VPN is on | Someone else on a shared or public network | With a VPN on, the app answers only on the VPN's own address. A test checks that it is silent on the home network, also right after the VPN is switched on |

## Questions for a qualified person

1. Is the encryption, and the way devices recognise each other, sound?
2. Do any legal duties apply when you send other people's details with it for your own use?
3. What changes if the app is shared with other people?
