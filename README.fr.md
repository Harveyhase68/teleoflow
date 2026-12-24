# TeleOFlow

[English](README.md) · [Deutsch](README.de.md) · [Español](README.es.md) · **Français** · [Português](README.pt.md) · [Türkçe](README.tr.md) · [Suomi](README.fi.md) · [العربية](README.ar.md)

Un téléprompteur léger pour Windows, développé avec Rust et Tauri, conçu pour enregistrer des vidéos tout en continuant à travailler dans d'autres applications.

Dépôt: <https://github.com/Harveyhase68/teleoflow>

## Basé sur Flow

TeleOFlow est construit à partir de **[Flow](https://github.com/LumoRez07/Flow)** de **[LumoRez](https://github.com/LumoRez07) (Waled Alturkmani)**. Flow est la base de ce projet : l'éditeur de scripts, les modes de lecture, le suivi vocal avec Vosk, les messages à distance et toute l'interface en proviennent. Merci de l'avoir publié en open source.

TeleOFlow est un projet indépendant, sans affiliation avec l'auteur d'origine ni approbation de sa part.

## Ce que TeleOFlow ajoute (décembre 2026)

- **Fenêtre superposée libre :** déplacez-la et redimensionnez-la depuis n'importe quel bord ou coin ; le texte s'adapte, y compris pendant la lecture.
- **Deux modes avec raccourcis globaux :**
  - `Ctrl+Maj+F9`, mode édition : la fenêtre est cliquable (un clic sur un mot y saute).
  - `Ctrl+Maj+F10`, mode fantôme : transparente, toujours au premier plan, et tous les clics passent à l'application située dessous.
- **Suivi vocal avec Whisper** via une installation locale de [whisper.cpp](https://github.com/ggml-org/whisper.cpp), hors ligne, avec une précision réglable (50-95 %). Vosk reste disponible.
- La mise à jour automatique est désactivée.

## Prérequis

- Windows 10 ou 11 avec WebView2
- Pour Whisper : une version compilée de whisper.cpp contenant `whisper-server.exe` et un modèle multilingue, par exemple `models/ggml-large-v3-turbo.bin`. Ajoutez le dossier au `PATH` ou indiquez-le dans les réglages. Un GPU est recommandé.

## Compilation

Il vous faut [Rust](https://rustup.rs) et [Node.js](https://nodejs.org).

```powershell
npm install
cd src-tauri
cargo build --release
.\target\release\teleoflow.exe
```

## Remarques

- Le mot d'activation des commandes vocales reste « Hey Flow ».
- Les messages à distance et l'édition en temps réel utilisent le service de l'auteur d'origine sur flowremote.app ; voir [privacy-policy.md](privacy-policy.md) (rédigée pour Flow).

## Licence

[GNU General Public License v3.0](LICENSE), comme Flow. Œuvre originale Copyright (C) 2026 Waled Alturkmani ; modifications Copyright (C) 2026 Alexander Predl.
