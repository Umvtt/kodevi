# Okul bilgisayarlarında Kodevi

## Kurulum

- `Kodevi-win-Setup.exe` dosyasını çalıştır. Kodevi yalnızca o kullanıcı
  için, `%LocalAppData%\Kodevi` klasörüne kurulur; **yönetici izni
  gerekmez.**
- Masaüstüne ve Başlat menüsüne kısayol eklenir. Kaldırmak için Başlat
  menüsündeki **Kodevi'yi kaldır** kısayolunu, Kodevi'de **Ayarlar →
  Kodevi'yi kaldır** düğmesini ya da Windows "Uygulamalar" listesini
  kullanabilirsin. Kaldırma, öğrencinin kaydettiği kod dosyalarına dokunmaz;
  ayarlar ve kurtarma kopyaları silinir. Taşınabilir sürümü kaldırmak için
  klasörünü silmek yeter.
- Kurulum yapılamayan bilgisayarlarda `Kodevi-win-Portable.zip` dosyasını bir
  klasöre (ya da USB belleğe) çıkarıp içindeki Kodevi programını
  çalıştırabilirsin. Taşınabilir sürüm de kendini günceller.
- Kodevi kendi Python'u ile gelir (Python 3.15, `tkinter` ve `turtle` dahil).
  Bilgisayara ayrıca Python kurmak gerekmez; kurulu bir Python varsa ona
  dokunulmaz. Öğrencinin programı yalnızca **Çalıştır**'a basınca, ayrı bir
  işlem olarak çalışır; bir dosyayı ya da klasörü açmak hiçbir kodu
  çalıştırmaz. `pip` ve internetten paket kurma yoktur.

## "Windows bilgisayarınızı korudu" uyarısı

Kodevi henüz dijital olarak imzalı değil (imza sertifikası ücretli). Bu
yüzden Windows SmartScreen ilk açılışta mavi bir uyarı gösterebilir:

1. **Ek bilgi**'ye tıkla.
2. **Yine de çalıştır**'a tıkla.

Kodevi açık kaynaktır; kurulum dosyası GitHub'da herkesin görebildiği
adımlarla (`.github/workflows/release.yml`) üretilir.

## Güncellemeler

- Kodevi günde en fazla bir kez yeni sürüm var mı diye bakar ve varsa arka
  planda indirir. Hazır olunca sağ altta "Yeni sürüm hazır" kartı ve alt
  çubukta "Güncelleme hazır" düğmesi görünür.
- Öğrenci "Sonra" derse güncelleme, Kodevi kapatıldığında sessizce uygulanır.
- İnternet yoksa ya da okul filtresi GitHub'ı engelliyorsa Kodevi hata
  göstermez, çalışmaya devam eder.
- Güvenlik duvarında izin verilecek adresler: `github.com`,
  `objects.githubusercontent.com`, `release-assets.githubusercontent.com`.
- Okulun bilgisayar sorumlusu güncellemeyi elle başlatabilir:
  `"%LocalAppData%\Kodevi\current\kodevi.exe" --guncelle`
  (çıkış kodları: 0 güncelleme uygulanıyor, 3 güncel, 4 kurulu değil,
  5 denetlenemedi).
- Güncellemeleri okulun kendi sunucusundan vermek için
  `KODEVI_GUNCELLEME_ADRESI` ortam değişkenine bir adres ya da ağ klasörü
  yazılabilir (içinde `releases.win.json` ve paketler olmalı).

## Kaydedilmemiş çalışmanın kurtarılması

- Kodevi, kaydedilmemiş değişikliklerin bir kopyasını birkaç saniyede bir
  `%LocalAppData%\Kodevi\kurtarma` klasörüne yazar (taşınabilir sürümde
  Kodevi'nin çıkarıldığı klasördeki `kurtarma`). Elektrik kesilir ya da
  bilgisayar kapanırsa, Kodevi bir sonraki açılışta bu çalışmayı geri
  getirmeyi önerir. Kodevi düzgün kapatılınca kopyalar silinir.
- Kopyalar yalnızca o bilgisayarda durur, hiçbir yere gönderilmez.
- Aynı klasörde `ayarlar.toml` (tema, kod boyutu) ve `oturum.toml` (açık
  dosyalar, açık klasör ve son açılanların yolları) da tutulur. Bunlar da yalnızca o
  bilgisayarda kalır; silinirlerse Kodevi varsayılan ayarlarla açılır.
- Hata Defteri de `ayarlar.toml` içinde durur: yalnızca karşılaşılan hata
  türlerinin adı, kaç kez görüldüğü ve hangi gün (kod ya da dosya adı
  yok). Ortak bir bilgisayarda öğrenciler aynı defteri görür; Hatalar
  panelindeki "Defteri temizle" düğmesi defteri siler.
- Bitirilen alıştırmaların adları da `ayarlar.toml` içinde
  (`alistirmalar-cozulen`) durur; cevapların kendisi saklanmaz. Alıştırma
  kontrolleri yalnızca Kontrol et'e basınca, Çalıştır ile aynı sınırlı
  şekilde çalışır ve dosyayı Kodevi'nin `calistir` klasörüne yazar.
- Hızlı dene satırları da yalnızca Enter'a basınca, aynı sınırlı şekilde
  çalışır (`calistir/hizli-dene/satir.py`). Denenen satırların listesi
  diske yazılmaz; Kodevi kapanınca unutulur.
- Akış diyagramını kaydederken yazılan ad, sınıf ve numara diske
  yazılmaz; Kodevi kapanınca unutulur. Böylece ortak kullanılan
  bilgisayarlarda bir sonraki öğrenci başkasının adını görmez.
- Her yeniden başlatmada diski sıfırlayan programlar (ör. Deep Freeze)
  kullanılıyorsa kurtarma kopyaları da silinir; bu bilgisayarlarda
  öğrencilerin çalışmalarını kalıcı bir klasöre ya da USB belleğe
  kaydetmesi gerekir.

## Eski ya da zayıf bilgisayarlar

Ekran kartı sürücüsü eski olan bilgisayarlarda Kodevi kendiliğinden yazılımla
çizime geçer. Gerçek bir ekran kartı yoksa (Windows yalnızca kendi yazılım
sürücüsünü sunuyorsa) Kodevi bunu ilk açılışta fark eder ve ikinci açılıştan
itibaren yazılımla çizer; bu daha az bellek kullanır. Bu sonuç Kodevi'nin
veri klasöründeki `cizim.txt` dosyasında tutulur. Görüntü yine bozuksa
Kodevi'yi `--yazilim-cizimi` ile başlat.
