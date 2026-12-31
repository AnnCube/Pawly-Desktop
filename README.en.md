# Pawly

[简体中文](README.md) · **English**

**[Download Pawly for Windows x64 (v0.2.0)](https://github.com/AnnCube/Pawly-Desktop/releases/download/v0.2.0/Pawly-0.2.0-Windows-x64-Setup.exe)** · **[Download macOS DMG (universal preview)](https://github.com/AnnCube/Pawly-Desktop/releases/download/v0.2.0-macos.1/Pawly-0.2.0-macOS-universal.dmg)** · **[Download Fedora 44 RPM (x86_64 preview)](https://github.com/AnnCube/Pawly-Desktop/releases/download/v0.2.0-fedora.1/pawly-0.2.0-1.fc44.x86_64.rpm)** · [All releases](https://github.com/AnnCube/Pawly-Desktop/releases)

Pawly is a 3D desktop cat built with Rust and wgpu. Move your cursor and Pawly gives chase. Take a sharp turn and watch the paws skid. While you type, your cat might wander off, wash its face, or send a ball of yarn rolling across the desktop.

![Caramel Art skids and turns to chase a wind-up mouse cursor](docs/pawly-chase.gif)

## Get started on Windows

### Install Pawly

1. If Pawly is already running, quit it from the system tray.
2. Run `Pawly-0.2.0-Windows-x64-Setup.exe`. The installer adds a Start menu entry and offers an optional desktop shortcut. It installs to `%LOCALAPPDATA%\Programs\Pawly` for your account only.
3. Open Pawly from the Start menu and choose a cat from the **Style library**.

The installer is unsigned, so Windows may show an unknown publisher warning. You can check the SHA-256 checksum on the [v0.2.0 release page](https://github.com/AnnCube/Pawly-Desktop/releases/tag/v0.2.0).

Closing the settings window leaves your cat on the desktop. Click the tray icon to reopen settings or right-click it to quit. Press **Ctrl + Alt + Shift + C** to hide or show your cat.

To update, quit Pawly from the tray and run the new installer. Uninstalling through **Windows Settings → Apps** keeps your settings and saved styles. If you have the portable version, run `Pawly.exe` directly.

## macOS preview

**[Download macOS DMG (universal preview)](https://github.com/AnnCube/Pawly-Desktop/releases/download/v0.2.0-macos.1/Pawly-0.2.0-macOS-universal.dmg)**

The universal DMG targets macOS 12 and later on Apple Silicon and Intel Macs with Metal. This preview uses an ad hoc signature and has no Apple notarization. macOS may block it. See the [release notes](https://github.com/AnnCube/Pawly-Desktop/releases/tag/v0.2.0-macos.1) for the SHA-256 checksum or [build from source](rust/desktop/README.md#macos).

1. Open `Pawly-0.2.0-macOS-universal.dmg` and drag Pawly into Applications. Eject the disk image, then open Pawly from Applications.
2. Click the paw in the menu bar for settings, styles, yarn and Quit. Closing settings keeps the cat running. Use **Control + Option + Shift + C** to toggle visibility.
3. If scrolling or the shortcut does not work, check **Input Monitoring** for Pawly in your Mac’s privacy settings and restart Pawly. Typing detection uses an event count. Pawly does not record what you type.

## Fedora 44 preview

**[Download Fedora 44 RPM (x86_64 preview)](https://github.com/AnnCube/Pawly-Desktop/releases/download/v0.2.0-fedora.1/pawly-0.2.0-1.fc44.x86_64.rpm)**

The unsigned package includes Pawly and its GNOME Shell 50 extension for Wayland. You can [build the RPM](rust/desktop/README.md#fedora-44) or install the download. In the download directory, compare the SHA-256 hash with the [release notes](https://github.com/AnnCube/Pawly-Desktop/releases/tag/v0.2.0-fedora.1) before installing.

```bash
sha256sum pawly-0.2.0-1.fc44.x86_64.rpm
sudo dnf install ./pawly-0.2.0-1.fc44.x86_64.rpm
```

**Log out and back in**, then run `gnome-extensions enable pawly@anncube.github.io` or enable Pawly in Extensions. Leave Activities to see the cat. Use the paw in the top bar to open settings, toggle the yarn ball or pause Pawly. The extension starts automatically on subsequent logins.

The extension uses pointer position, mouse buttons, scrolling and idle time. It does not read typed text. Click and scroll reactions depend on events reaching Shell. Wayland keeps the system cursor and uses the panel menu for shortcuts. System volume reactions are unavailable. Tray and custom cursor instructions below apply to Windows.

## Play with your cat

**Nap update (unreleased)** — By default, each nap now lasts a random 20–60 seconds. Even if the pointer stays still, your cat wakes up, stretches and goes back to exploring. The nap timer resets on waking, so your cat stays awake for a while. Custom nap durations in **Play & rest** still apply.

| Marmalade bats the yarn | Matcha Bun washes up | Violet Mist catches a feather |
| :---: | :---: | :---: |
| ![Marmalade bats a ball of yarn between its paws](docs/pawly-yarn.gif) | ![Matcha Bun closes its eyes and wipes its face with a paw](docs/pawly-wash.gif) | ![Violet Mist reaches for a bobbing feather](docs/pawly-feather.gif) |

To preview these moves with your own cat, select **Yarn ball**, **Wash face**, or **Feather** under **Try an action**. Drag the cat in the preview to see it from another angle.

| Try this | How it works |
| --- | --- |
| Play chase | Turn on **Follow cursor**. Wait for your cat to catch up and click. It only swats if the cursor is within reach. |
| Pick up your cat | Turn off **Follow cursor**, then click and drag your cat. When you let go, it shakes its head and goes back to exploring. |
| Toss a ball of yarn | Click **Throw a ball of yarn**, drag the ball, and let go. Give your cat time to find it. Right-click the ball to put it away. |
| Set a daily routine | In **Play & rest**, choose toys and adjust how often and how long your cat wanders, licks its paws, washes its face, or naps. |
| Try a barrel roll | With **Follow cursor** on, spin the mouse wheel. In **Roll & dizziness**, adjust the roll speed, how many turns make your cat dizzy, and how long it takes to recover. |

## Fine-tune the chase

In **Chase & idle**, **Chase distance** sets how far away the cursor must move before your cat starts running. **Stop distance** sets how close it gets before stopping. Both default to 72 pixels and scale with your cat’s size.

Try **180 px** for the chase distance and **48 px** for the stop distance. Your cat will stay put while you make small movements, then run over and stop beside the cursor when you move farther away.

The stop distance cannot exceed the chase distance. If your cat stops too far away to swat when you click, lower the stop distance.

![Chase and idle settings with controls for speed, braking, chase distance, stop distance, and roaming delay](docs/pawly-motion-en.png)

## Choose a look and a voice

![The style library with Caramel Art selected and a live preview on the right](docs/pawly-styles-en.png)

- **Style library** includes 25 presets. Edit one to save a copy under **My styles** and keep the original intact.
- **Coat & color** lets you color 21 areas individually. In **Face & paws**, set each eye and pupil separately and choose colors for the nose and paw pads.
- **Accessories** lets you combine up to five pieces, one each for the head, neck, left ear, right ear, and tail.
- **Cat meows** lets you preview eight calls. Pick a sound for clicking, lifting, dragging, and setting your cat down, or let Pawly choose at random. Your cat can also purr while asleep.
- **Pointer** lets you keep the system arrow or swap it for a wind-up mouse, feather, or plush fish.

## Build from source

On Windows, install Git, stable Rust with the x64 MSVC toolchain, and Visual Studio C++ Build Tools. Clone the full repository so the build can find the language files and sound effects. Run these commands in PowerShell.

```powershell
git clone https://github.com/AnnCube/Pawly-Desktop.git
cd Pawly-Desktop/rust/desktop
cargo run --release --locked
```

### Build the Windows installer

Install NSIS 3 (tested with 3.13) and add `makensis.exe` to your PATH. From the repository root, run `.\installer\build.ps1`. You can also pass the full path to the compiler with `-MakeNSIS`. The script reads the desktop app version, builds the release executable, and writes the installer to `out\`.

## Platform support

Windows has been tested end to end. The Fedora 44 preview was tested on a virtual GNOME 50 Wayland desktop with XWayland disabled, including pointer tracking, yarn and the settings window. Other Wayland desktops are currently unsupported. The macOS preview still needs hands-on testing on both types of Mac.

For platform differences, configuration paths, and test commands, see the [desktop guide](rust/desktop/README.md) and [Rust engine notes](rust/README.md). Both are in Chinese.

## Credits

Pawly grew out of [Cat Cursor](https://github.com/brocketdesign/cat-cursor), inspired by [bitan paul’s original concept](https://x.com/bitan_builds/status/2136065279038029899). Thanks to the original creator and everyone who contributed translations.
