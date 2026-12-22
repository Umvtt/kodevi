# Mimari

Kodevi, birlikte derlenen küçük Rust kütüphanelerinden (crate) oluşur.
Arayüzden bağımsız olanlar her sistemde `cargo test` ile denenebilir.

```text
kodevi-app ──> kodevi-ui ──> kodevi-theme   (renkler, ölçüler, kontrast denetimi)
                   │    └──> kodevi-i18n    (Türkçe metinler, büyük/küçük harf, sıralama, biçimler)
                   └───────> kodevi-python  (Python renklendirme; sonra sözdizimi ağacı)
```

| Crate | Görevi | Arayüze bağlı mı? |
| --- | --- | --- |
| `kodevi-i18n` | Türkçe metin kataloğu, `tr_upper`/`tr_lower`, Türkçe sıralama, sayı ve tarih biçimleri | Hayır |
| `kodevi-theme` | Tasarım değerleri (`assets/theme.toml`) ve WCAG kontrast denetimi | Hayır |
| `kodevi-editor` | Metin motoru: rope tampon, çoklu imleç, geri al/yinele, Python'a uygun yazma, satır komutları, bul/değiştir, kodlamalar (UTF-8, UTF-16, Windows-1254), güvenli kayıt | Hayır |
| `kodevi-python` | Python renklendirme, riskli kod, programdaki adlar (Kod önerileri) | Hayır |
| `kodevi-update` | Güncelleme denetimi ve uygulama (Velopack) | Hayır |
| `kodevi-runner` | Öğrencinin programını ayrı bir süreçte çalıştırma: `kodevi_runner.py`, çıktı, girdi, hata bilgisi, durdurma | Hayır |
| `kodevi-errors` | Hata Yardımcısı: Python hatalarını Türkçe açıklama kartlarına çevirir | Hayır |
| `kodevi-akis` | Python kodundan akış diyagramı: hoşgörülü deyim ayrıştırıcı, Türkçe etiketler, yerleşim, diyagramdan gelen satır düzenlemeleri | Hayır |
| `kodevi-ui` | iced ile arayüz: tema, ekranlar, ekran görüntüsü alma, kurtarma kopyaları | Evet |
| `kodevi-app` | `kodevi.exe`: pencere, komut satırı, Windows simgesi ve manifest | Evet |

Akış diyagramında Python kodu tek doğrudur: diyagram koddan çizilir,
diyagramdaki her değişiklik aynı belgede tek bir metin düzenlemesidir (D-043).

Geliştirici araçları `xtask` içindedir:

- `cargo xtask check`: CI'daki tüm denetimleri çalıştırır.
- `cargo xtask icon`: logodan PNG ve `.ico` üretir.
- `cargo xtask snapshots`: her ekranı her temada PNG olarak çizer.
- `cargo xtask gif`: README'deki tanıtım GIF'ini, `docs/ekran-goruntuleri`
  içindeki yedi Gündüz ekran görüntüsünden yeniden yapar. Yalnızca bu komut
  ffmpeg ister; derleme ve CI istemez. Ekranlar değiştiyse önce
  `cargo xtask snapshots`, sonra `cargo xtask gif` çalıştırılır.
