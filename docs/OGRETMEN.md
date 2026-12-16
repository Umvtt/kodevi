# Öğretmen rehberi: Ödev paketi

Ödev paketi, öğrencilere tek bir dosya olarak gönderdiğin bir alıştırmadır.
Dosyanın uzantısı `.kodevi-odev`'dir. Öğrenci onu Kodevi'de açar, çözer,
Kodevi ile kendi cevabını kontrol eder ve sana bir teslim dosyası gönderir.
Sen de bütün teslimleri tek seferde Kodevi'de kontrol edersin.

İnternet, hesap ya da sunucu gerekmez. Dosyaları her zamanki gibi
gönderirsin: e-posta, okulun paylaşılan klasörü, USB bellek ya da bir ödev
sistemi.

## 1. Paketi hazırla

1. Kodevi'de bir alıştırma aç: Alıştırmalar panelindeki hazır alıştırmalardan
   biri olabilir ya da kendi yazdığın bir alıştırma dosyası (`.toml`).
   Kendi alıştırmanı nasıl yazacağın [ALISTIRMA-YAZMA.md](ALISTIRMA-YAZMA.md)
   sayfasında anlatılıyor.
2. F1'e bas ve **Öğretmen: Ödev paketi oluştur** komutunu seç.
3. İstersen bir son tarih yaz (örneğin `20.12.2026`). Son tarih öğrenciye
   gösterilir, ama Kodevi geç teslimi engellemez.
4. **Paketi kaydet…** ile dosyayı kaydet ve öğrencilere gönder.

## 2. Öğrenci ne yapar?

1. Paketi Kodevi'de açar: **Dosya aç** (Ctrl+O) penceresinde "Kodevi ödev
   paketi" türünü seçerek ya da dosyayı Kodevi'nin üstüne sürükleyerek.
   Şimdilik paket dosyasına çift tıklamak Kodevi'yi açmaz.
2. Görev Alıştırmalar panelinde görünür, cevap yandaki yeni dosyaya yazılır.
   Örnekler, ipuçları ve **Kontrol et** hazır alıştırmalardaki gibi çalışır.
3. Bitirince **Teslim dosyası oluştur**'a basar. İsterse adını, sınıfını ve
   numarasını yazar; bunlar öğrencinin bilgisayarına kaydedilmez, yalnızca
   teslim dosyasına yazılır.
4. Kodevi `…-teslim.kodevi-odev` adında bir dosya kaydeder. Öğrenci onu sana
   gönderir.

Teslim dosyasında öğrencinin kodu ve son **Kontrol et** sonucu vardır. Bu
sonuç yalnızca bir hatırlatmadır; sen kontrol edince Kodevi her şeyi yeniden
çalıştırır.

## 3. Teslimleri kontrol et

1. Bütün teslim dosyalarını bir klasöre koy.
2. F1'e bas ve **Öğretmen: Teslimleri kontrol et** komutunu seç, klasörü
   seç.
3. Kodevi her dosya için öğrencinin yazdığı adı (yazmadıysa dosya adını),
   öğrencinin kendi kontrol sonucunu ve iki düğme gösterir.
4. **Hepsini kontrol et** ya da tek bir dosyanın **Kontrol et** düğmesi
   kodu sırayla çalıştırır ve kaç örneğin, kaç kontrolün geçtiğini yazar.
   Kontrol, bir durum geçmese de bütün durumları dener.
5. **Kodu aç** öğrencinin kodunu Kodevi'de yeni bir sekmede açar. Kod
   kendiliğinden çalışmaz; istersen Çalıştır ile çalıştırırsın.

## Güvenlik

- Öğrenci kodu yalnızca sen bastığında, programlar gibi sınırlı çalışır:
  süre (her durum için 4 saniye), bellek ve çıktı sınırı vardır.
- Dosya silen ya da başka program çalıştıran bir kod (`os.remove`,
  `subprocess` gibi) kontrol edilirken çalıştırılmaz; Kodevi bunu yazar.
  Önce **Kodu aç** ile kodu oku.
- Kodevi yalnızca kendi yazdığı paketleri açar. Başka bir programla
  sıkıştırılmış ya da içine başka dosyalar konmuş bir dosyayı reddeder.

## Kontroller gizli değil

Paketin içindeki kontroller (örnekler ve "gizli" kontroller) gizli
**değildir**. `.kodevi-odev` bir ZIP dosyasıdır; açan biri içindeki
`odev.toml`'u okuyabilir ve yalnızca beklenen cevapları yazan bir program
hazırlayabilir. Paket alıştırma ve pratik için iyidir; not verirken buna
güvenme.

Not verirken kendi ek kontrollerini kullanabilirsin. Teslimlerin olduğu
klasöre `ek-kontrol.toml` adında bir dosya koy. İçindeki kontroller
yalnızca senin bilgisayarında, Teslimleri kontrol et ile kullanılır;
öğrenciye hiç gitmez. Biçimi alıştırma dosyasındaki `[[kontrol]]` ile
aynıdır:

```toml
[[kontrol]]
girdi = ["-3"]
cikti = "Tek"

[[kontrol]]
girdi = ["1000000"]
cikti = "Çift"
```

En fazla 50 ek kontrol olabilir. Klasördeki bütün teslimlere uygulanır,
bu yüzden her ödev için ayrı bir klasör kullan.

## Bir şey tutmazsa

- "Kodevi'nin yazdığı bir ödev paketi değil": dosya başka bir programla
  değiştirilmiş ya da yeniden sıkıştırılmış. Öğrenciden Kodevi'nin
  kaydettiği dosyayı doğrudan göndermesini iste.
- "Kodevi'nin daha yeni bir sürümüyle hazırlanmış": Kodevi'yi güncelle.
- "Bu dosyada cevap yok": klasöre teslim dosyası yerine dağıttığın paket
  konmuş.
