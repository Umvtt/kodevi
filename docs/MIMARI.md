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
| `kodevi-python` | Python renklendirme | Hayır |
| `kodevi-ui` | iced ile arayüz: tema, ekranlar, ekran görüntüsü alma | Evet |
| `kodevi-app` | `kodevi.exe`: pencere, komut satırı, Windows simgesi ve manifest | Evet |

Sonraki aşamalarda gelecekler: `kodevi-editor` (metin tamponu), `kodevi-hata`
(Hata Yardımcısı), `kodevi-akis` (akış diyagramı), `kodevi-runner` (Python'u
çalıştırma), `kodevi-update` (güncelleme).

Geliştirici araçları `xtask` içindedir:

- `cargo xtask check`: CI'daki tüm denetimleri çalıştırır.
- `cargo xtask icon`: logodan PNG ve `.ico` üretir.
- `cargo xtask snapshots`: her ekranı her temada PNG olarak çizer.
