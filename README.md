<p align="center">
  <img src="docs/assets/banner.svg" alt="F75 Morph: automatic Windows and Mac mode switching for the AULA F75 mechanical keyboard" width="100%">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-0969da" alt="Platforms: Windows, macOS, Linux">
  <a href="https://github.com/muhep06/f75morph/releases/latest"><img src="https://img.shields.io/github/v/release/muhep06/f75morph?color=1a7f37" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-0969da" alt="GPL-3.0 license"></a>
  <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20Tauri-b7410e" alt="Built with Rust and Tauri">
</p>

<p align="center">
  <a href="#download">Download</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#features">Features</a> ·
  <a href="#install">Install</a> ·
  <a href="#faq">FAQ</a>
</p>

The AULA F75 mechanical keyboard has a Windows mode and a Mac mode, and you switch between them
by hand with <kbd>Fn</kbd>+<kbd>W</kbd> and <kbd>Fn</kbd>+<kbd>E</kbd>. Share one keyboard
between a PC and a Mac, through a KVM switch, the 2.4 GHz receiver or Bluetooth, and you press
them all day. **F75 Morph** is a small tray and menu bar app that does it for you: whichever
computer the keyboard is talking to, it gets that computer's mode. Command and Option land where
your Mac expects them, and the Windows key works again on the PC.

## Download

<p align="center">
  <a href="https://github.com/muhep06/f75morph/releases/latest"><img src="https://img.shields.io/badge/macOS-Download%20.dmg-1f2328?style=for-the-badge&logo=apple&logoColor=white" alt="Download for macOS"></a>
  <a href="https://github.com/muhep06/f75morph/releases/latest"><img src="https://img.shields.io/badge/Windows-Download%20.exe-0067c0?style=for-the-badge" alt="Download for Windows"></a>
  <a href="https://github.com/muhep06/f75morph/releases/latest"><img src="https://img.shields.io/badge/Linux-Download%20.deb-e95420?style=for-the-badge&logo=ubuntu&logoColor=white" alt="Download for Linux"></a>
</p>

Builds for macOS (Apple Silicon and Intel), Windows (x64) and Debian or Ubuntu (x64).

<p align="center">
  <img src="docs/assets/screenshot-macos.png" alt="F75 Morph in the macOS menu bar: keyboard on Bluetooth, in Mac mode" width="330">
  &nbsp;
  <img src="docs/assets/screenshot-windows.png" alt="F75 Morph on Windows: the same keyboard on Bluetooth, in Windows mode" width="300">
</p>
<p align="center"><sub>The same keyboard: Mac mode on the Mac, Windows mode on the PC.</sub></p>

## How it works

| 1. You switch | 2. F75 Morph notices | 3. The mode follows |
| --- | --- | --- |
| Flip the KVM, or move the keyboard between the 2.4 GHz receiver, Bluetooth and the cable. | The system or the receiver tells the app the keyboard arrived. Nothing polls the keyboard. | The app writes the mode setting, reads it back to check it, and leaves every other setting alone. |

## Features

- **Automatic mode** on all three connections: 2.4 GHz receiver, Bluetooth and cable.
- **Key mapping on macOS:** on the F75 only, turn one modifier into another. By default the
  Control key next to <kbd>Fn</kbd> becomes Option.
- **Sees <kbd>Fn</kbd>+<kbd>W</kbd> / <kbd>Fn</kbd>+<kbd>E</kbd>:** change the mode by hand and
  the window shows it at once.
- **Lives in the tray / menu bar**, starts at login if you want, and updates itself on macOS
  and Windows.
- **Safe by design:** it only changes the mode setting and checks it afterwards. It never
  touches the firmware, the key map or the lighting, and never reads what you type.

## Install

### macOS

The app is not notarized by Apple, so macOS asks once before the first start.

1. Open the `.dmg` and drag **F75 Morph** onto **Applications**.
2. Open F75 Morph. macOS says it cannot check the app: click **Done**.
3. Open **System Settings → Privacy & Security**, scroll down and click **Open Anyway** next to
   F75 Morph, then confirm with your password.
4. Open F75 Morph again and click **Open Anyway**.
5. The app asks for **Input Monitoring**: click **Open System Settings**, turn F75 Morph on,
   enter your password and let the app restart.

The app now lives in the menu bar. Later versions install from the app itself, without these
steps.

### Windows

1. Run `F75-Morph_x.y.z_x64-setup.exe`. It installs for your user only, no administrator rights
   needed.
2. If SmartScreen says "Windows protected your PC", click **More info → Run anyway**. The
   installer is not code-signed.

### Linux (Debian, Ubuntu)

```sh
sudo apt install ./F75-Morph_x.y.z_amd64.deb
```

The package adds a udev rule that lets your user reach the keyboard without root.
Other distributions: see [Build from source](#build-from-source).

## Connections

| Connection | Windows | macOS | Linux |
| --- | :---: | :---: | :---: |
| 2.4 GHz receiver | ✓ | ✓ | ✓ |
| Bluetooth | ✓ | ✓ | ✓ |
| USB cable | ✓ | ✓ | ✓ |

## Command line

The `f75morph` CLI does the same without the tray app (build it from source, below):

```console
$ f75morph get
$ f75morph set mac
$ f75morph watch win          # apply Windows mode every time the keyboard connects
$ f75morph --link bluetooth get
```

## Build from source

You need Rust (stable) and Node.js 22.

```sh
git clone https://github.com/muhep06/f75morph.git
cd f75morph
npm ci --prefix app/ui
cd app/src-tauri && ../ui/node_modules/.bin/tauri build   # the tray app
cargo build --release -p f75morph-cli                       # the CLI
```

On Linux also install the WebKitGTK, AppIndicator and udev development packages
(`libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libudev-dev` on Debian and
Ubuntu) and copy the udev rule:

```sh
sudo cp packaging/linux/70-f75morph.rules /usr/lib/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
```

## FAQ

<details>
<summary><b>Why does macOS ask for Input Monitoring?</b></summary>

macOS asks this of any app that opens a keyboard device. F75 Morph only opens the keyboard's
settings channel; key presses never reach it.
</details>

<details>
<summary><b>Can it break my keyboard?</b></summary>

It changes one setting, the mode, through the same settings channel the keyboard's own
shortcuts use, and reads it back to check it. It never writes the firmware, the key map or the
lighting. How it talks to the keyboard is described in [docs/protocol.md](docs/protocol.md).
</details>

<details>
<summary><b>The Windows key does nothing, or Alt and Win are swapped</b></summary>

The keyboard is in the wrong mode. Mac mode swaps the left Win and Alt keys into Command and
Option, so on a PC the Windows key stops working. Press <kbd>Fn</kbd>+<kbd>W</kbd> for Windows
or <kbd>Fn</kbd>+<kbd>E</kbd> for Mac, or let F75 Morph do it each time you switch.
</details>

<details>
<summary><b>Is this a driver? Can it change the lighting?</b></summary>

No. The official AULA driver is Windows-only and handles lighting, macros and the key map.
F75 Morph does one thing, on Windows, macOS and Linux: keep the mode right. It works next to
the official driver.
</details>

<details>
<summary><b>Which mode does Linux get?</b></summary>

Windows by default; pick another in the window. Linux uses the same keys as Windows.
</details>

## Supported keyboards

| Keyboard | Connections | Status |
| --- | --- | --- |
| AULA F75 (tri-mode: 2.4 GHz, Bluetooth, USB-C) | all three | tested |
| AULA F75 Pro, F75 Max, EPOMAKER x AULA F75 and other variants | | untested |

Other variants may use other USB ids or settings. If you have one, a
[bug report](https://github.com/muhep06/f75morph/issues/new/choose) with the output of
`f75morph list` helps add it.

## License

[GPL-3.0-or-later](LICENSE): you may use, change and share F75 Morph, and software built on
its code must be released under the same license, with its source. F75 Morph is an unofficial
project and is not affiliated with or endorsed by AULA.
