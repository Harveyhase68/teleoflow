# TeleOFlow

[English](README.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Türkçe](README.tr.md) · [Suomi](README.fi.md) · **العربية**

ملقّن نصوص خفيف لنظام Windows، مبني باستخدام Rust و Tauri، ومصمَّم لتسجيل مقاطع الفيديو بينما تواصل العمل في تطبيقات أخرى.

المستودع: <https://github.com/Harveyhase68/teleoflow>

## مبني على Flow

بُني TeleOFlow على **[Flow](https://github.com/LumoRez07/Flow)** من تطوير **[LumoRez](https://github.com/LumoRez07) (Waled Alturkmani)**. يُعدّ Flow أساس هذا المشروع: محرر النصوص وأنماط التشغيل وتتبع الصوت عبر Vosk والرسائل عن بُعد والواجهة كاملةً مأخوذة منه. شكرًا على نشره مفتوح المصدر.

TeleOFlow مشروع مستقل لا يرتبط بالمؤلف الأصلي ولا يحظى بتزكيته.

## ما يضيفه TeleOFlow (ديسمبر 2026)

- **نافذة علوية حرة:** حرّكها وغيّر حجمها من أي حافة أو زاوية، ويتكيّف النص معها حتى أثناء التشغيل.
- **نمطان باختصارات عامة:**
  - `Ctrl+Shift+F9` نمط التحرير: يمكن النقر على النافذة (النقر على كلمة ينقلك إليها).
  - `Ctrl+Shift+F10` النمط الشبحي: شفاف ودائمًا في المقدمة، وتمر جميع نقرات الفأرة إلى التطبيق الموجود تحته.
- **تتبع الصوت باستخدام Whisper** عبر تثبيت محلي لـ [whisper.cpp](https://github.com/ggml-org/whisper.cpp)، دون اتصال بالإنترنت ومع دقة قابلة للضبط (50-95 %). ويبقى Vosk متاحًا.
- التحديث التلقائي متوقف.

## المتطلبات

- Windows 10 أو 11 مع WebView2
- لاستخدام Whisper: نسخة من whisper.cpp تحتوي على `whisper-server.exe` مع نموذج متعدد اللغات مثل `models/ggml-large-v3-turbo.bin`. أضف المجلد إلى `PATH` أو أدخله في الإعدادات. يُنصح باستخدام معالج رسومي.

## البناء

تحتاج إلى [Rust](https://rustup.rs) و [Node.js](https://nodejs.org).

```powershell
npm install
cd src-tauri
cargo build --release
.\target\release\teleoflow.exe
```

## ملاحظات

- كلمة التنبيه للأوامر الصوتية ما زالت "Hey Flow".
- تستخدم الرسائل عن بُعد والتحرير المشترك خدمة المؤلف الأصلي على flowremote.app؛ راجع [privacy-policy.md](privacy-policy.md) (المكتوبة لـ Flow).

## الترخيص

[GNU General Public License v3.0](LICENSE)، وهو ترخيص Flow نفسه. حقوق العمل الأصلي (C) 2026 Waled Alturkmani؛ وحقوق التعديلات (C) 2026 Alexander Predl.
