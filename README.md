<p align="center">
  <img src="assets/logo/kodevi-128.png" width="96" alt="Kodevi logosu">
</p>

<h1 align="center">Kodevi</h1>

<p align="center"><b>Kod yaz, hatanı anla, akışını gör.</b></p>

Kodevi, okuldaki en yavaş bilgisayarlarda bile hızlı çalışan, tamamen Türkçe,
ücretsiz ve açık kaynak bir Python editörüdür. Hatalarını Türkçe ve adım adım
açıklar, kodunu akış diyagramına dönüştürür.

![Kodevi'nin ekranları: Başlangıç, boş bir akış programı, adım ekleme, adım adım çalıştırma, kod, programın soru sorması, hata kartı ve Düzelt](docs/ekran-goruntuleri/kodevi-tanitim.gif)

> **Durum:** Kodevi yapım aşamasında (sürüm 0.1.9). Kodevi kendini
> güncellediği için yeni özellikler kurulu sürüme kendiliğinden gelir.

## Neler yapabilir?

- **Akış diyagramı:** Kodun diyagramı kendiliğinden, ders kitabındaki gibi
  Türkçe çizilir. Diyagramdan da program yazabilirsin: "+ İlk adımı ekle"
  ya da oklardaki "+" ile şekil veya hazır kalıp eklersin, Kodevi Python
  kodunu yazar.
- **Kendiliğinden kaydeder:** Programların Belgeler içindeki Kodevi
  klasöründe `.kdv` dosyası olarak saklanır; kaydetmeyi unutman sorun
  olmaz. Başlangıç ekranında hepsini küçük resimleriyle görürsün.
- **Adım adım çalıştır (F10):** Program her satırda durur; sıradaki şekil
  yanar, değişkenleri aynı kartta Türkçe türleriyle görürsün. İz tablosu
  her adımdaki değerleri bir tabloda gösterir; tabloyu kopyalayıp
  ödevine yapıştırabilirsin.
- **Sade ekran:** Üstte yalnızca birkaç büyük düğme var. Program bir şey
  sorduğunda cevap kutusu sorunun hemen altında çıkar.
- **Hata Yardımcısı:** Python'un İngilizce hataları yerine ne olduğunu,
  neden olduğunu ve ne yapman gerektiğini Türkçe anlatan bir kart. Kesin
  düzeltmesi olan yazım hatalarında **Düzelt** düğmesi. İnternetsiz ve
  yapay zekâsız çalışır.
- **Hata Defteri:** Karşılaştığın hata türleri açıklamalarıyla bir
  defterde toplanır. Defter yalnızca senin bilgisayarında kalır.
- **Alıştırmalar:** Kolaydan zora 10 alıştırma. Görevi okursun, cevabını
  programa yazarsın ya da akış diyagramıyla kurarsın. **Kontrol et**
  programını girdilerle dener ve ilk farkı Türkçe gösterir.
- **Hızlı dene:** Tek satır Python yazıp sonucunu hemen gör:
  `2 + 3 * 4` ya da `'merhaba'.upper()` gibi.
- **Diyagramı kaydet:** Diyagramı PNG, A4 PDF ya da SVG olarak kaydet;
  istersen adın, sınıfın ve tarihle. Ya da panoya kopyalayıp Word'e
  yapıştır. Kodun kendisini de resim olarak kaydedebilir ya da
  kopyalayabilirsin.
- **Kod önerileri:** Yazarken kelimeleri tamamlar ve ne işe yaradıklarını
  Türkçe söyler. İnternet ya da yapay zekâ kullanmaz.
- **Python Rehberi:** İnternetsiz, örnekli kısa bir Python başvuru
  kitapçığı.
- **Güvenli çalıştırma:** Kodevi kendi Python'u ile gelir. Program ayrı ve
  sınırlı bir süreçte çalışır; Durdur her şeyi kapatır, dosya silen kod
  çalışmadan önce uyarır.
- **Kaybolmaz:** Kurtarma kopyaları ve "Son çalışan sürüme dön". Kodevi
  beklenmedik biçimde kapanırsa kaydedilmemiş çalışman bir sonraki
  açılışta geri gelir.
- **Sınıf için:** Sunum modu (F11), yüksek kontrastlı tema, büyütülebilen
  yazı ve klavyeyle kullanım (F1 komut listesi).
- **Hafif:** 2 çekirdekli, 4 GB belleği olan okul bilgisayarlarında akıcı
  çalışmak için yazıldı. Yönetici izni istemez.
- **Telemetri yok, hesap yok, reklam yok.**

| Akış diyagramı | Hata kartı |
| --- | --- |
| ![Akış diyagramı](docs/ekran-goruntuleri/akis-gunduz-1366x768-100.png) | ![Hata kartı](docs/ekran-goruntuleri/hata-gunduz-1366x768-100.png) |
| **Adım adım çalıştır** | **Başlangıç** |
| ![Adım adım çalıştırma](docs/ekran-goruntuleri/akis-adim-gece-1366x768-100.png) | ![Başlangıç ekranı](docs/ekran-goruntuleri/baslangic-gece-1366x768-100.png) |

Bütün ekranların görüntüleri: [docs/ekran-goruntuleri](docs/ekran-goruntuleri).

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
cargo run --release -p kodevi-app -- --snapshot baslangic --tema gunduz
```

## Katkı

Hata bildirmek, öneri yapmak ya da kod yazmak için:
[CONTRIBUTING.md](CONTRIBUTING.md).

## Lisans

MIT. Kullanılan yazı tipleri ve simgelerin lisansları için
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) dosyasına bak.

---

## English

Kodevi ("code house") is a free, open-source, fully Turkish code editor for
Windows, written in Rust, for students on very weak school PCs. It explains
Python errors in friendly Turkish, and turns code into flowcharts and back.

**Status:** in development (0.1.9). Features: a flowchart drawn from the
code (and code written from the flowchart), programs saved by themselves as
`.kdv` files in Documents\Kodevi, a calm screen with a few big buttons,
step-by-step running with the current step lit, an error helper that
explains Python errors in Turkish with one-click fixes, an error notebook
kept only on the student's PC, 10 exercises checked against sample inputs
(solved in code or as a flowchart), a one-line "try it" box, a trace table
of every step, flowchart export (PNG, A4 PDF, SVG), code saved as a picture,
an offline Python guide, a bundled Python run in a separate limited process,
recovery copies (unsaved work comes back after a crash), presentation mode,
a high contrast theme and keyboard use. No telemetry.
Build with `cargo run --release -p kodevi-app`.
Code, comments and commit messages are in English; everything the student sees
is in Turkish. Design and architecture decisions are in
[docs/DECISIONS.md](docs/DECISIONS.md). Contributing:
[CONTRIBUTING.md](CONTRIBUTING.md). License: MIT.
