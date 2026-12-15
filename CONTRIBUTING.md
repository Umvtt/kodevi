# Kodevi'ye katkı

Kodevi'ye yardım etmek istediğin için teşekkürler! Bu sayfa, nereden
başlayacağını kısaca anlatır. (English below.)

## Kod yazmadan yardım etmek

- **Hata bildir:** Bir şey yanlış çalışıyorsa "Hata bildir" şablonuyla bir
  issue aç. Ne yaptığını, ne beklediğini ve ne olduğunu yaz.
- **Öneri yap:** Derste işine yarayacak bir fikrin varsa "Öneri" şablonunu
  kullan.
- **Hata Yardımcısı'na kural yaz:** Python'un bir hatasını Türkçe
  açıklayan küçük bir metin dosyasıdır. Rust bilmen gerekmez:
  [docs/KURAL-YAZMA.md](docs/KURAL-YAZMA.md).
- **Metinleri gözden geçir:** Öğrencinin gördüğü tüm metinler
  `crates/kodevi-i18n/locales/tr.toml` dosyasındadır. Yazım kuralları:
  [docs/YAZIM-KILAVUZU.md](docs/YAZIM-KILAVUZU.md).

Lütfen issue'lara öğrencilerin adını, okul numarasını, fotoğrafını ya da
başka kişisel bilgisini yazma. Ekran görüntüsü eklersen bu bilgileri
kapat.

## Kod yazarak yardım etmek

1. [Rust](https://rustup.rs) kur.
2. Çalıştır: `cargo run --release -p kodevi-app`
3. Göndermeden önce denetle: `cargo xtask check` (biçim, lint, testler,
   lisanslar).
4. Ekranı değiştirdiysen görüntüleri yeniden çiz: `cargo xtask snapshots`.
5. Değişikliği küçük tut ve bir pull request aç. Ne değiştiğini ve nasıl
   denediğini yaz.

### Kurallar

- Kod, yorumlar ve commit mesajları İngilizce; öğrencinin gördüğü her şey
  Türkçe ve `t!` ile `tr.toml` dosyasından gelir.
- Telemetri ya da analiz yok. İzin verilen tek ağ isteği güncelleme
  denetimidir: [docs/AG-ISTEKLERI.md](docs/AG-ISTEKLERI.md).
- Öğrencinin kodu yalnızca ayrı ve sınırlı çalıştırma sürecinde çalışır;
  dosya açılınca asla kendiliğinden çalışmaz.
- Yeni bir bağımlılık eklemeden önce bir issue açıp sor. Kodevi eski okul
  bilgisayarlarında hızlı kalmalı:
  [docs/PERFORMANS.md](docs/PERFORMANS.md).
- `unsafe` kod yok (`unsafe_code = "forbid"`).
- Önemli kararlar [docs/DECISIONS.md](docs/DECISIONS.md) dosyasında,
  yapının özeti [docs/MIMARI.md](docs/MIMARI.md) dosyasındadır.

Başlamak için küçük işler: [docs/ILERLEME.md](docs/ILERLEME.md) içindeki
"Good first issue ideas" bölümü.

---

## English

Thanks for helping! Kodevi is a Turkish code editor for students, so
everything a student sees is in Turkish, while code, comments and commit
messages are in English.

- Build and run: `cargo run --release -p kodevi-app`
- Before a pull request: `cargo xtask check`; after changing a screen:
  `cargo xtask snapshots`.
- Student-facing text goes through `t!` and
  `crates/kodevi-i18n/locales/tr.toml` (every key must be used).
- No telemetry; the update check is the only network request.
- Student code runs only in the separate limited runner, never on open.
- Ask in an issue before adding a dependency; no `unsafe` code.
- New error explanations are TOML files in `rules/`, no Rust needed:
  [docs/KURAL-YAZMA.md](docs/KURAL-YAZMA.md).
- Please keep students' personal data out of issues and screenshots.

Decisions are in [docs/DECISIONS.md](docs/DECISIONS.md), starter tasks in
the "Good first issue ideas" section of [docs/ILERLEME.md](docs/ILERLEME.md).
