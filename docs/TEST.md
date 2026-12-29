# The test for step 1

It takes about 20 minutes. You need a Linux computer and an Android phone (Android 10 or newer) on the same Wi-Fi.

## Part A: our own app

**On the computer**, in a terminal, in the folder with the downloaded `file-drop`:

1. Type `chmod +x file-drop`, then `./file-drop listen`. It says "Ready as ...".
2. If you have a firewall, let it through: `sudo ufw allow 47816` (Ubuntu, Mint), or `sudo firewall-cmd --add-port=47816/tcp --add-port=47816/udp` (Fedora, until the next restart).

**On the phone**:

3. Open `file-drop-test.apk` and install it. Android asks whether to allow apps from this source.
4. Open File-drop, allow notifications, and tap **Start receiving**.

**Phone to computer**:

5. In your photos, tap Share on a photo and choose **File-drop**. Tap **Send to** your computer. On the computer, type `y` and press Enter. The photo is in Downloads.

**Computer to phone**, in a second terminal:

6. Type `./file-drop send` and a file, such as `./file-drop send ~/Downloads/photo.jpg`. Tap **Accept** on the phone.

**How reliably the phone is found.** This matters most:

7. Phone on, with File-drop on the screen: `./file-drop check`
8. Lock the phone and wait 5 minutes: `./file-drop check`
9. Leave it locked for an hour or more, not charging: `./file-drop check`

Each ends with a line that starts with RESULT.

## Part B: Android's own Quick Share

1. On the computer, install Packet: `flatpak install flathub io.github.nozwock.Packet`. Turn Bluetooth on and open it.
2. On the phone, in the Quick Share settings, let everyone share with you.
3. Send a photo from the phone: Share, Quick Share, your computer. Do it 5 times, and count how often the computer shows up.
4. Send a file from Packet to the phone 5 times, and count how often the phone shows up. Then do it 5 times with the phone locked.

If the phone can't send to the computer, a firewall may be in the way: in Packet's Preferences, turn on the static port, and allow it (`sudo ufw allow 9300`).

## Results

| | Found |
| --- | --- |
| A7, phone on | |
| A8, locked 5 minutes | |
| A9, locked an hour | |
| B3, computer found | of 5 |
| B4, phone found, on | of 5 |
| B4, phone found, locked | of 5 |
