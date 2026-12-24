# TeleOFlow

**English** · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Türkçe](README.tr.md) · [Suomi](README.fi.md) · [العربية](README.ar.md)

A lightweight teleprompter for Windows, built with Rust and Tauri, made for recording videos while you keep working in other apps.

Repository: <https://github.com/Harveyhase68/teleoflow>

## Based on Flow

TeleOFlow is built on **[Flow](https://github.com/LumoRez07/Flow)** by **[LumoRez](https://github.com/LumoRez07) (Waled Alturkmani)**. Flow is the foundation of this project: script editor, playback modes, Vosk voice tracking, remote messaging and the whole user interface come from there. Thank you for publishing it as open source.

TeleOFlow is an independent project and is not affiliated with or endorsed by the original author.

## What TeleOFlow adds (December 2026)

- **Free overlay window:** move it and resize it from any edge or corner; the text adapts, also while playing.
- **Two modes with global hotkeys:**
  - `Ctrl+Shift+F9` edit mode: the overlay is clickable (click a word to jump there).
  - `Ctrl+Shift+F10` ghost mode: transparent, always on top, all mouse clicks go to the app below.
- **Whisper voice tracking** through a local [whisper.cpp](https://github.com/ggml-org/whisper.cpp) installation, offline, with adjustable recognition accuracy (50-95 %). Vosk remains selectable.
- The automatic updater is switched off.

## Requirements

- Windows 10 or 11 with WebView2
- For Whisper: a whisper.cpp build containing `whisper-server.exe`, with a multilingual model such as `models/ggml-large-v3-turbo.bin` next to it. Put the folder on your `PATH` or enter it in the settings. A GPU is recommended.

## Build

You need [Rust](https://rustup.rs) and [Node.js](https://nodejs.org).

```powershell
npm install
cd src-tauri
cargo build --release
.\target\release\teleoflow.exe
```

## Notes

- The spoken wake word for app-wide voice commands is still "Hey Flow".
- Remote messaging and realtime editing use the original author's service at flowremote.app; see [privacy-policy.md](privacy-policy.md) (written for Flow).

## License

[GNU General Public License v3.0](LICENSE), the same as Flow. Original work Copyright (C) 2026 Waled Alturkmani; modifications Copyright (C) 2026 Alexander Predl.
