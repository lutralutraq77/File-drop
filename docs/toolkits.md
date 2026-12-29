# Which toolkit draws the window

Measured on 29 December 2026 with the same small window (a row of tabs, a heading, four buttons, 960 by 1000), each made as a release build. Ubuntu 24.04, a virtual screen without a graphics card. Real use will be higher, because the real window holds more. The code was thrown away.

| Toolkit | Memory with the window open | Processor time to start | Own program size |
| --- | --- | --- | --- |
| Iced 0.13, drawn by the processor | 19 MB | 10 ms | 4.4 MB |
| Drawing everything ourselves (winit, softbuffer) | 24 MB | 30 ms | 1.7 MB |
| GTK 4.14, drawn by the processor | 45 MB | 100 ms | 0.3 MB, plus GTK from the system |
| GTK 4.14 with libadwaita 1.5, drawn by the processor | 54 MB | 130 ms | 0.3 MB, plus both from the system |
| egui 0.29 | 77 MB | 140 ms | 4.7 MB |
| GTK 4.14, its usual way of drawing | 169 MB | 640 ms | 0.3 MB, plus GTK from the system |

Memory is the program's fair share (PSS). GTK's usual way needs a graphics card, so its number here is too high for a normal computer. None of them used the processor while nothing happened, over ten seconds.

The part that waits for files needs no toolkit at all. The test program's `listen` used 1 MB and no processor time. It has no encryption and no notifications yet.

## What the light ones can't do

- Iced 0.14, the newest, is built on winit 0.30. On Wayland, that version can't take a file dragged onto the window. A test version of winit 0.31 can.
- Drawing everything ourselves means also writing text fields, keyboard control and support for screen readers.

## In Sway

The owner uses Sway, so the best two were measured there again, on a virtual screen: Iced used 29 MB and GTK 27 MB. File-drop's real window, with every screen in it, uses 29 MB. Its program is 0.7 MB.

## Chosen on 29 December 2026

- **Computer:** plain GTK 4, drawn by the processor, in a program that starts with the window and ends with it. The waiting part is a separate small program without a toolkit.
- **Phone:** Android's own views, with no toolkit added. The app with the made-up screens is 3.5 MB, with the programs for two kinds of processor in it.
