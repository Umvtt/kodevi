<p align="center">
  <img src="assets/logo/kodevi-128.png" width="96" alt="Kodevi logosu">
</p>

<h1 align="center">Kodevi</h1>

<p align="center"><b>Kod yaz, hatanı anla, akışını gör.</b></p>

Kodevi, okuldaki en yavaş bilgisayarlarda bile hızlı çalışan, tamamen Türkçe,
ücretsiz ve açık kaynak bir Python editörüdür. Hatalarını Türkçe ve adım adım
açıklar, kodunu akış diyagramına dönüştürür.

![Kodevi hoş geldin ekranı](docs/ekran-goruntuleri/hosgeldin-gece-1366x768-100.png)
![Kodevi akış diyagramı görünümü](docs/ekran-goruntuleri/akis-gunduz-1366x768-100.png)

> **Durum:** Kodevi yapım aşamasında (sürüm 0.1.4). Kod editörü hazır: yazma,
> açma, kaydetme, bul ve değiştir, klasör açma, kurtarma kopyaları. Kod
> çalıştırma da hazır: Kodevi kendi Python'u ile gelir. Akış diyagramı artık
> ana ekran: kodun diyagramı kendiliğinden çizilir, diyagramdan da kod
> yazılabilir. Hata Yardımcısı ilk hâliyle hazır. Kodevi kendini güncellediği
> için yeni özellikler kurulu sürüme kendiliğinden gelecek.

## Neler olacak?

- **Hata Yardımcısı:** Python'un İngilizce hata mesajları yerine, hatanın
  nerede olduğunu, neden olduğunu ve nasıl düzelteceğini Türkçe anlatır.
  İnternetsiz ve yapay zekâsız çalışır.
- **Akış Diyagramı:** Elle çiz, koddan diyagram üret, diyagramdan kod üret;
  ödev için PNG, SVG ya da PDF olarak kaydet.
- **Hafif editör:** 2 çekirdekli, 4 GB belleği olan eski okul bilgisayarlarında
  bile akıcı çalışır. Yönetici izni gerektirmez, Python'u içinde taşır.
- **Telemetri yok, hesap yok, reklam yok.**

## Kurulum

[Sürümler](https://github.com/Umvtt/kodevi/releases/latest) sayfasından
`Kodevi-win-Setup.exe` dosyasını indirip çalıştır. Yönetici izni istemez ve
kendini günceller. Kodevi henüz imzalı olmadığı için Windows "bilgisayarınızı
korudu" uyarısı gösterebilir: **Ek bilgi** → **Yine de çalıştır**.
Okullar için notlar: [docs/OKUL-BILGISAYARLARI.md](docs/OKUL-BILGISAYARLARI.md).
Kodevi'nin yaptığı tek ağ isteği güncelleme denetimidir:
[docs/AG-ISTEKLERI.md](docs/AG-ISTEKLERI.md).

## Kaynaktan derleme

[Rust](https://rustup.rs) kurulu olmalı.

```bash
cargo run --release -p kodevi-app
```

Denetimler (biçim, lint, testler, lisanslar):

```bash
cargo xtask check
```

Bir ekranı pencere açmadan PNG olarak çizmek için:

```bash
cargo run --release -p kodevi-app -- --snapshot hosgeldin --tema gunduz
```

## Lisans

MIT. Kullanılan yazı tipleri ve simgelerin lisansları için
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) dosyasına bak.

---

## English

Kodevi ("code house") is a free, open-source, fully Turkish code editor for
Windows, written in Rust, for students on very weak school PCs. It will explain
Python errors in friendly Turkish, and turn code into flowcharts and back.

**Status:** early development (0.1.4). The interface, themes, example
programs, installer, auto-update, the code editor and running code (with a
bundled Python) are in place. The flowchart is the main screen: drawn from
the code, and code can be written from it. The error helper's first part
explains crashes in Turkish. Build with `cargo run --release -p kodevi-app`.
Code, comments and commit messages are in English; everything the student sees
is in Turkish. Design and architecture decisions are in
[docs/DECISIONS.md](docs/DECISIONS.md). License: MIT.
