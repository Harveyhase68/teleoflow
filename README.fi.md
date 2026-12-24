# TeleOFlow

[English](README.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Türkçe](README.tr.md) · **Suomi** · [العربية](README.ar.md)

Kevyt teleprompteri Windowsille, tehty Rustilla ja Taurilla. Se on suunniteltu videoiden tallentamiseen samalla, kun työskentelet muissa sovelluksissa.

Koodivarasto: <https://github.com/Harveyhase68/teleoflow>

## Pohjana Flow

TeleOFlow on rakennettu **[Flow](https://github.com/LumoRez07/Flow)**-sovelluksen pohjalle, jonka on tehnyt **[LumoRez](https://github.com/LumoRez07) (Waled Alturkmani)**. Flow on tämän projektin perusta: käsikirjoitusten editori, toistotilat, Vosk-puheenseuranta, etäviestit ja koko käyttöliittymä tulevat sieltä. Kiitos, että julkaisit sen avoimena lähdekoodina.

TeleOFlow on itsenäinen projekti. Sillä ei ole yhteyttä alkuperäiseen tekijään, eikä hän ole hyväksynyt sitä.

## Mitä TeleOFlow lisää (joulukuu 2026)

- **Vapaa peittoikkuna:** siirrä sitä ja muuta sen kokoa mistä tahansa reunasta tai kulmasta; teksti mukautuu myös toiston aikana.
- **Kaksi tilaa yleisillä pikanäppäimillä:**
  - `Ctrl+Shift+F9`, muokkaustila: ikkunaa voi napsauttaa (sanan napsautus siirtyy siihen).
  - `Ctrl+Shift+F10`, haamutila: läpinäkyvä, aina päällimmäisenä, ja kaikki napsautukset menevät alla olevaan sovellukseen.
- **Puheenseuranta Whisperillä** paikallisen [whisper.cpp](https://github.com/ggml-org/whisper.cpp)-asennuksen kautta, ilman verkkoa ja säädettävällä tarkkuudella (50-95 %). Vosk on edelleen valittavissa.
- Automaattinen päivitys on poistettu käytöstä.

## Vaatimukset

- Windows 10 tai 11 ja WebView2
- Whisperiä varten: whisper.cpp-käännös, jossa on `whisper-server.exe`, sekä monikielinen malli, esimerkiksi `models/ggml-large-v3-turbo.bin`. Lisää kansio `PATH`-muuttujaan tai anna se asetuksissa. Näytönohjain on suositeltava.

## Kääntäminen

Tarvitset [Rustin](https://rustup.rs) ja [Node.js:n](https://nodejs.org).

```powershell
npm install
cd src-tauri
cargo build --release
.\target\release\teleoflow.exe
```

## Huomioita

- Äänikomentojen herätesana on edelleen ”Hey Flow”.
- Etäviestit ja reaaliaikainen muokkaus käyttävät alkuperäisen tekijän palvelua osoitteessa flowremote.app; katso [privacy-policy.md](privacy-policy.md) (kirjoitettu Flow'lle).

## Lisenssi

[GNU General Public License v3.0](LICENSE), sama kuin Flow'lla. Alkuperäisteos Copyright (C) 2026 Waled Alturkmani; muutokset Copyright (C) 2026 Alexander Predl.
