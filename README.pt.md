# TeleOFlow

[English](README.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · **Português** · [Türkçe](README.tr.md) · [Suomi](README.fi.md) · [العربية](README.ar.md)

Um teleprompter leve para Windows, feito com Rust e Tauri, pensado para gravar vídeos enquanto continua a trabalhar noutras aplicações.

Repositório: <https://github.com/Harveyhase68/teleoflow>

## Baseado no Flow

O TeleOFlow é construído sobre o **[Flow](https://github.com/LumoRez07/Flow)** de **[LumoRez](https://github.com/LumoRez07) (Waled Alturkmani)**. O Flow é a base deste projeto: o editor de roteiros, os modos de reprodução, o acompanhamento por voz com Vosk, as mensagens remotas e toda a interface vêm dele. Obrigado por o publicar como código aberto.

O TeleOFlow é um projeto independente, sem ligação ao autor original nem o seu aval.

## O que o TeleOFlow acrescenta (dezembro de 2026)

- **Janela sobreposta livre:** mova-a e redimensione-a por qualquer borda ou canto; o texto adapta-se, mesmo durante a reprodução.
- **Dois modos com atalhos globais:**
  - `Ctrl+Shift+F9`, modo de edição: a janela é clicável (um clique numa palavra salta para ela).
  - `Ctrl+Shift+F10`, modo fantasma: transparente, sempre visível, e todos os cliques passam para a aplicação por baixo.
- **Acompanhamento por voz com Whisper** através de uma instalação local do [whisper.cpp](https://github.com/ggml-org/whisper.cpp), offline e com precisão ajustável (50-95 %). O Vosk continua disponível.
- A atualização automática está desativada.

## Requisitos

- Windows 10 ou 11 com WebView2
- Para o Whisper: uma compilação do whisper.cpp com `whisper-server.exe` e um modelo multilíngue, por exemplo `models/ggml-large-v3-turbo.bin`. Adicione a pasta ao `PATH` ou indique-a nas definições. Recomenda-se uma GPU.

## Compilação

Precisa do [Rust](https://rustup.rs) e do [Node.js](https://nodejs.org).

```powershell
npm install
cd src-tauri
cargo build --release
.\target\release\teleoflow.exe
```

## Notas

- A palavra de ativação dos comandos de voz continua a ser «Hey Flow».
- As mensagens remotas e a edição em tempo real usam o serviço do autor original em flowremote.app; veja [privacy-policy.md](privacy-policy.md) (escrita para o Flow).

## Licença

[GNU General Public License v3.0](LICENSE), a mesma do Flow. Obra original Copyright (C) 2026 Waled Alturkmani; modificações Copyright (C) 2026 Alexander Predl.
