# TeleOFlow

[English](README.md) · [Deutsch](README.de.md) · **Español** · [Français](README.fr.md) · [Português](README.pt.md) · [Türkçe](README.tr.md) · [Suomi](README.fi.md) · [العربية](README.ar.md)

Un teleprompter ligero para Windows, creado con Rust y Tauri, pensado para grabar vídeos mientras sigues trabajando en otras aplicaciones.

Repositorio: <https://github.com/Harveyhase68/teleoflow>

## Basado en Flow

TeleOFlow se basa en **[Flow](https://github.com/LumoRez07/Flow)** de **[LumoRez](https://github.com/LumoRez07) (Waled Alturkmani)**. Flow es la base de este proyecto: el editor de guiones, los modos de reproducción, el seguimiento por voz con Vosk, los mensajes remotos y toda la interfaz provienen de él. Gracias por publicarlo como código abierto.

TeleOFlow es un proyecto independiente y no está afiliado al autor original ni cuenta con su respaldo.

## Qué añade TeleOFlow (diciembre de 2026)

- **Ventana superpuesta libre:** muévela y cambia su tamaño desde cualquier borde o esquina; el texto se adapta, también durante la reproducción.
- **Dos modos con atajos globales:**
  - `Ctrl+Shift+F9`, modo de edición: se puede hacer clic en la ventana (un clic en una palabra salta a ella).
  - `Ctrl+Shift+F10`, modo fantasma: transparente, siempre visible, y todos los clics pasan a la aplicación de debajo.
- **Seguimiento por voz con Whisper** mediante una instalación local de [whisper.cpp](https://github.com/ggml-org/whisper.cpp), sin conexión y con precisión ajustable (50-95 %). Vosk sigue disponible.
- El actualizador automático está desactivado.

## Requisitos

- Windows 10 u 11 con WebView2
- Para Whisper: una compilación de whisper.cpp con `whisper-server.exe` y un modelo multilingüe, por ejemplo `models/ggml-large-v3-turbo.bin`. Añade la carpeta al `PATH` o indícala en los ajustes. Se recomienda una GPU.

## Compilación

Necesitas [Rust](https://rustup.rs) y [Node.js](https://nodejs.org).

```powershell
npm install
cd src-tauri
cargo build --release
.\target\release\teleoflow.exe
```

## Notas

- La palabra de activación de los comandos de voz sigue siendo «Hey Flow».
- Los mensajes remotos y la edición en tiempo real usan el servicio del autor original en flowremote.app; consulta [privacy-policy.md](privacy-policy.md) (redactada para Flow).

## Licencia

[GNU General Public License v3.0](LICENSE), igual que Flow. Obra original Copyright (C) 2026 Waled Alturkmani; modificaciones Copyright (C) 2026 Alexander Predl.
