# TeleOFlow

[English](README.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · **Türkçe** · [Suomi](README.fi.md) · [العربية](README.ar.md)

Rust ve Tauri ile geliştirilmiş, Windows için hafif bir teleprompter; başka uygulamalarda çalışmaya devam ederken video kaydetmek için tasarlandı.

Depo: <https://github.com/Harveyhase68/teleoflow>

## Flow temel alınmıştır

TeleOFlow, **[LumoRez](https://github.com/LumoRez07) (Waled Alturkmani)** tarafından geliştirilen **[Flow](https://github.com/LumoRez07/Flow)** üzerine kurulmuştur. Flow bu projenin temelidir: metin düzenleyici, oynatma modları, Vosk ile ses takibi, uzaktan mesajlar ve tüm arayüz oradan gelir. Açık kaynak olarak yayımladığı için teşekkürler.

TeleOFlow bağımsız bir projedir; özgün yazarla bir bağlantısı yoktur ve onun tarafından onaylanmamıştır.

## TeleOFlow'un eklediği özellikler (Aralık 2026)

- **Serbest katman penceresi:** pencereyi taşıyın ve herhangi bir kenardan ya da köşeden boyutlandırın; metin, oynatma sırasında da uyum sağlar.
- **Genel kısayollu iki mod:**
  - `Ctrl+Shift+F9`, düzenleme modu: pencereye tıklanabilir (bir sözcüğe tıklayınca oraya atlanır).
  - `Ctrl+Shift+F10`, hayalet mod: saydam, her zaman üstte, tüm fare tıklamaları alttaki uygulamaya geçer.
- Yerel bir [whisper.cpp](https://github.com/ggml-org/whisper.cpp) kurulumu üzerinden **Whisper ile ses takibi**; çevrimdışı çalışır, doğruluk ayarlanabilir (%50-95). Vosk seçilebilir olmaya devam eder.
- Otomatik güncelleme kapalıdır.

## Gereksinimler

- WebView2 yüklü Windows 10 veya 11
- Whisper için: `whisper-server.exe` içeren bir whisper.cpp derlemesi ve çok dilli bir model, örneğin `models/ggml-large-v3-turbo.bin`. Klasörü `PATH` değişkenine ekleyin veya ayarlara girin. GPU önerilir.

## Derleme

[Rust](https://rustup.rs) ve [Node.js](https://nodejs.org) gerekir.

```powershell
npm install
cd src-tauri
cargo build --release
.\target\release\teleoflow.exe
```

## Notlar

- Sesli komutların uyandırma sözcüğü hâlâ “Hey Flow”dur.
- Uzaktan mesajlar ve gerçek zamanlı düzenleme, özgün yazarın flowremote.app hizmetini kullanır; bkz. [privacy-policy.md](privacy-policy.md) (Flow için yazılmıştır).

## Lisans

[GNU General Public License v3.0](LICENSE), Flow ile aynı. Özgün eser Telif Hakkı (C) 2026 Waled Alturkmani; değişiklikler Telif Hakkı (C) 2026 Alexander Predl.
