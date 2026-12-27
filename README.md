<div align="center">
  <img src="src-tauri/icons/128x128.png" width="96" alt="">
  <h1>PeraPera</h1>
  <p><b>Voice typing that writes each word while you are still speaking.</b><br>
  Windows and macOS. Offline, no GPU needed.</p>
  <p><a href="https://github.com/mihashiradev/PeraPera/releases/latest">Download</a> · <a href="CHANGELOG.md">Changelog</a> · <a href="CONTRIBUTING.md">Contributing</a></p>
  <img src="docs/overlay.png" width="420" alt="PeraPera overlay settings">
</div>

## Features

- **Types as you talk.** A word usually lands in the text field about half a second after you say it. If the model changes its mind, the last words are corrected in place.
- **Works in any app** that has a text field.
- **Starts the way you like:** double tap, hold, a single key or a key combination.
- **Detects the language** at the start of each dictation. Russian, English and Ukrainian are built in, 14 more languages can be downloaded.
- **Shows an overlay** with a live waveform and your latest words. You choose where it sits and how the wave looks.
- **Keeps your voice on your computer.** The app only goes online when you download a model for another language.

The interface is available in English, Russian and Ukrainian.

## Install

Get the files from the [releases page](https://github.com/mihashiradev/PeraPera/releases/latest).

**Windows 10 and 11.** Run `PeraPera_…_x64-setup.exe`. The app is not code-signed yet, so SmartScreen may show a warning: choose "More info", then "Run anyway".

**macOS 11 or later, Apple Silicon and Intel.**

1. Open `PeraPera_…_universal.dmg` and drag PeraPera to Applications.
2. Launch it. macOS will refuse, because the app is not notarized by Apple. Open System Settings → Privacy & Security and click "Open Anyway".
3. Grant Accessibility (for hotkeys and typing) and Microphone access.

After an update macOS may need the Accessibility permission again: remove PeraPera from the list and add it back.

## Usage

1. Put the cursor where you want the text.
2. Quickly press `Ctrl` twice and speak.
3. Press `Ctrl` twice again to stop. `Esc` stops and erases what was typed.

There is no main window. PeraPera lives in the Windows tray or the macOS menu bar, and settings open from there.

| Hotkeys | Languages | General |
|---|---|---|
| ![Hotkey settings](docs/keys.png) | ![Languages and models](docs/languages.png) | ![General settings](docs/general.png) |

## Footprint

Measured on Windows 11 with the built-in model:

| | |
|---|---|
| Installer, model included | 41 MB |
| Memory, waiting in the tray | about 13 MB |
| Memory, while dictating | about 80 MB |

The settings window uses the system WebView and needs more, but only while it is open.

The model is loaded when you start speaking and unloaded a minute after you stop.

## Accuracy

Word error rate on FLEURS, lower is better. The numbers come from the [TinyASR benchmark](https://dkaraush.github.io/tinyasr/benchmark.html); we have not reproduced them.

| | TinyASR | Parakeet TDT 0.6B v3 |
|---|---|---|
| Russian | 5.1% | 4.8% |
| English | 7.8% | 4.9% |

TinyASR is slightly less accurate than large models. In return, the built-in model is a 38 MB file and keeps up with speech on an ordinary CPU.

## Known limits

- The language cannot change in the middle of a dictation.
- On Windows, typing into apps that run as administrator needs "Administrator mode": Settings → General → Restart.
- If an app autocorrects text as it is typed, correcting the last words may touch the wrong characters. Use the "By sentence" mode there.

## Build from source

You need [Node.js 22+](https://nodejs.org), [Rust](https://rustup.rs) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```
npm install
npm run tauri dev
```

The first build downloads the models (about 45 MB). See [CONTRIBUTING.md](CONTRIBUTING.md) for details.

## License

[GPL-3.0-or-later](LICENSE), the same as [TinyASR](https://github.com/dkaraush/tinyasr), which does the heavy lifting. You may use, change and share PeraPera; modified versions must be shared under the same license, with source code.

PeraPera also includes [Silero VAD](https://github.com/snakers4/silero-vad) (MIT), [Tauri](https://tauri.app) (MIT / Apache-2.0) and the Inter and Rubik fonts (OFL-1.1). The TinyASR models were trained mainly on [YODAS v3](https://huggingface.co/datasets/espnet/yodas3) (CC BY 3.0).
