# TeleOFlow

[English](README.md) · **Deutsch** · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Türkçe](README.tr.md) · [Suomi](README.fi.md) · [العربية](README.ar.md)

Ein schlanker Teleprompter für Windows, gebaut mit Rust und Tauri, für Videoaufnahmen, während man in anderen Programmen weiterarbeitet.

Repository: <https://github.com/Harveyhase68/teleoflow>

## Basiert auf Flow

TeleOFlow baut auf **[Flow](https://github.com/LumoRez07/Flow)** von **[LumoRez](https://github.com/LumoRez07) (Waled Alturkmani)** auf. Flow ist die Basis dieses Projekts: Skript-Editor, Wiedergabemodi, Vosk-Sprachverfolgung, Fernnachrichten und die gesamte Oberfläche stammen von dort. Vielen Dank für die Veröffentlichung als Open Source.

TeleOFlow ist ein unabhängiges Projekt und steht in keiner Verbindung zum ursprünglichen Autor.

## Was TeleOFlow ergänzt (Dezember 2026)

- **Freies Overlay-Fenster:** verschieben und an jedem Rand oder jeder Ecke skalieren; der Text passt sich an, auch beim Abspielen.
- **Zwei Modi mit globalen Hotkeys:**
  - `Strg+Umschalt+F9` Bedienmodus: Das Overlay ist anklickbar (Klick auf ein Wort springt dorthin).
  - `Strg+Umschalt+F10` Ghost-Modus: durchsichtig, immer oben, alle Mausklicks gehen an die App darunter.
- **Sprachsteuerung mit Whisper** über eine lokale [whisper.cpp](https://github.com/ggml-org/whisper.cpp)-Installation, offline, mit einstellbarer Erkennungsgenauigkeit (50-95 %). Vosk bleibt wählbar.
- Die automatische Update-Prüfung ist abgeschaltet.

## Voraussetzungen

- Windows 10 oder 11 mit WebView2
- Für Whisper: ein whisper.cpp-Build mit `whisper-server.exe` und einem mehrsprachigen Modell, z. B. `models/ggml-large-v3-turbo.bin`. Den Ordner in den `PATH` aufnehmen oder in den Einstellungen eintragen. Eine Grafikkarte wird empfohlen.

## Bauen

Benötigt werden [Rust](https://rustup.rs) und [Node.js](https://nodejs.org).

```powershell
npm install
cd src-tauri
cargo build --release
.\target\release\teleoflow.exe
```

## Hinweise

- Das Aktivierungswort der appweiten Sprachbefehle heißt weiterhin „Hey Flow“.
- Fernnachrichten und gemeinsames Bearbeiten nutzen den Dienst des ursprünglichen Autors auf flowremote.app; siehe [privacy-policy.md](privacy-policy.md) (für Flow verfasst).

## Lizenz

[GNU General Public License v3.0](LICENSE), wie Flow. Ursprüngliches Werk Copyright (C) 2026 Waled Alturkmani; Änderungen Copyright (C) 2026 Alexander Predl.
