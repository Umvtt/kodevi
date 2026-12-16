# Güvenlik

## Güncellemeler

Kodevi kendini [Velopack](https://velopack.io) ile günceller. Akış:

1. `releases.win.json` listesi HTTPS ile GitHub'dan indirilir (bkz.
   `AG-ISTEKLERI.md`). TLS doğrulaması rustls ve gömülü Mozilla kök
   sertifikalarıyla (webpki-roots) yapılır, Windows sertifika deposu
   kullanılmaz. Bu yüzden HTTPS trafiğini kendi sertifikasıyla açan okul
   filtrelerinde denetim başarısız olur; Kodevi bunu sessizce geçer ve
   kurulu sürümle çalışmaya devam eder.
2. Daha yeni bir sürüm varsa paket `%LocalAppData%\Kodevi\packages`
   klasörüne indirilir ve listedeki **SHA-256** özetiyle karşılaştırılır.
   Uyuşmazsa paket kullanılmaz.
3. Paket öğrenci "Yeniden başlat ve güncelle"ye bastığında ya da Kodevi'yi
   kapattığında uygulanır. Kodevi açıkken hiçbir dosya değiştirilmez.
4. Uygulama yarıda kalırsa (elektrik kesilmesi vb.) eski sürüm çalışmaya
   devam eder; Velopack yeni sürümü ayrı bir klasöre hazırlayıp sonra
   yer değiştirir.

### Bu neyi korur, neyi korumaz

- **Korur:** bozuk ya da yarım indirmeler, yoldaki değişiklikler (HTTPS +
  SHA-256), sahte bir sunucu (TLS sertifikası doğrulanır).
- **Korumaz:** GitHub hesabının ele geçirilmesi. Liste ve paket aynı yerden
  geldiği için, hesabı ele geçiren biri ikisini birlikte değiştirebilir.
  Bu riski azaltmak için:
  - Sürümler yalnızca `main` dalında sürüm numarası değişince, testler
    geçtikten sonra CI'da oluşturulur (`.github/workflows/release.yml`).
    Sürüm numarası, proje sahibi onay vermeden değiştirilmez. Paket
    yayımlanmadan önce taslak olarak yüklenir ve dosyaları denetlenir.
    Güncelleme dosyaları ancak yayımlandıktan sonra `guncellemeler`
    kanalına taşınır (`.github/workflows/guncelleme-kanali.yml`).
  - GitHub hesabında iki adımlı doğrulama açık olmalıdır.
  - İleride kod imzalama (SignPath gibi açık kaynak programları) eklenince
    paketler imzalı olacak. Bu, kullanıcıya sorulmadan başvurulmayacak.

## Kod imzalama

Kodevi şimdilik **imzasızdır**. Windows SmartScreen ilk kurulumda
"Windows bilgisayarınızı korudu" uyarısı gösterebilir. Öğretmenler ve
öğrenciler için açıklama: `OKUL-BILGISAYARLARI.md`.

## Öğrenci kodu

Bir dosya, alıştırma ya da ödev paketi açıldığında kod hiçbir zaman
kendiliğinden çalıştırılmaz. Öğrencinin kodu her zaman Kodevi'den ayrı bir
Python sürecinde çalışır (`kodevi-runner`). Aşağıdaki sınırlar 0.1.6'daki
koddan okunmuş ve testlerle denenmiştir (2026-12-16).

### Her çalıştırmada

- Python `-I -X utf8 -u -B` ile başlar: `PYTHON*` ortam değişkenleri ve
  kullanıcının site klasörü yok sayılır, `__pycache__` yazılmaz.
- Ortam değişkenleri temizlenir; yalnızca Windows'un ve Python'un
  çalışması için gerekenler kalır (`PATH`, `SYSTEMROOT`, `TEMP` gibi).
- Windows'ta program bir iş nesnesine (Job Object) konur: Durdur'a
  basınca ya da çalıştırma bitince programın başlattığı her şey de kapanır.
  Program normalden biraz düşük öncelikle çalışır, böylece sonsuz bir
  döngü yazmayı yavaşlatmaz.
- Bellek: program 1 GB'tan fazla bellek kullanırsa durdurulur. Bellek
  yaklaşık 150 ms'de bir ölçülür; bu yüzden çok hızlı büyüyen bir program
  kısa bir an bu sınırı geçebilir (Windows'ta sert bir bellek sınırı
  koymak, Kodevi'de olmayan bir kütüphane ister).
- Kodevi'ye giden iletiler her çalıştırmada değişen rastgele bir değerle
  başlar; programın yazdığı bir metin Kodevi'ye ileti gibi görünemez.

### Çalıştır (F5) ve Adım adım çalıştır

- Süre sınırı yoktur; program 5 saniye çıktı vermeden çalışırsa Kodevi
  "takılmış olabilir" der ve Durdur önerir.
- Çıktı ekranı uzun çıktıyı keser, programı durdurmaz.
- Program, öğrencinin kendisi bir Python programını Windows'ta
  çalıştırmış gibi dosyalara erişebilir: öğrencinin klasöründe dosya
  okuyup yazabilir. Bu bilerek böyledir: dosya okuma ve yazma Python
  derslerinin bir parçasıdır. Dosya silen ya da başka program çalıştıran
  kodda, çalıştırmadan önce bir İpucu kartı uyarır (`risky.rs`); bu bir
  uyarıdır, engel değildir.

### Kontrol et (alıştırmalar ve ödev paketleri) ve Hızlı dene

| Sınır | Kontrol et | Hızlı dene |
| --- | --- | --- |
| Süre | Her durum için 4 sn | 3 sn |
| Çıktı | Her durum için 20.000 karakter | 10.000 karakter |
| `input()` | Durumun girdileri sırayla verilir, istemler yazılmaz; girdiler bitince `EOFError` | Cevaplanamaz; öğrenciye bunu bir dosyada Çalıştır ile denemesi söylenir |
| Bellek | 1 GB | 1 GB |
| Satır | — | 2.000 karakter |

Bunlara ek olarak, 0.1.6'dan sonraki sürümde (henüz yayımlanmadı) bu iki
yerde program:

- dosya **yazamaz**, silemez, adını değiştiremez, klasör açamaz,
- başka bir program **çalıştıramaz** (`os.system`, `subprocess` …),
- `ctypes` gibi yerel kod yükleyemez, Windows kayıt defterine yazamaz,
- **internete bağlanamaz**.

Bunu Python'un "audit hook" özelliği yapar (`kodevi_runner.py`,
`install_guard`). Python belgeleri bunun tam bir kum havuzu (sandbox)
olmadığını söyler; bu yüzden ikinci bir çit olarak görülmelidir. Alıştırma
cevapları yalnızca `input()` ve `print()` kullandığı için öğrenci farkı
görmez. Dosya okumak serbesttir (çıktı yalnızca o bilgisayarın ekranında
görünür).

### Teslimleri kontrol et (öğretmen)

- Klasör seçilince yalnızca dosyalar okunur; hiçbir kod çalışmaz. Kod
  yalnızca öğretmen "Kontrol et" ya da "Hepsini kontrol et"e basınca,
  sırayla, her seferinde tek bir teslim çalışır.
- Her teslim, Kodevi'nin kendi çalışma klasöründe boşaltılıp yeniden
  açılan bir klasörde çalışır; bir teslimin bıraktığı dosya (örneğin
  `random.py`) bir sonrakini etkileyemez.
- Dosya silen ya da program çalıştıran kod hiç çalıştırılmaz; "önce oku"
  denir. Geri kalanı yukarıdaki Kontrol et sınırlarıyla çalışır.
- İki durumda 4 saniyeyi aşan bir teslimin kalan durumları çalıştırılmaz
  ve geçmedi sayılır; takılan bir teslim sırayı 10 saniye kadar bekletir
  (0.1.6'da her durum ayrı ayrı 4 saniye bekletebiliyordu).
- Bozuk, çok büyük (2 MB üstü) ya da Kodevi'nin yazmadığı bir dosya
  listede bir hata satırı olarak görünür, diğerlerini durdurmaz.
- Paketlerdeki ad, sınıf, numara, son tarih ve dosya adları tek satıra
  indirilir, görünmez ve yön değiştiren karakterler atılır, uzun olanlar
  kısaltılır.

### Ödev paketi dosyası (`.kodevi-odev`)

Kodevi kendi yazdığı küçük ZIP biçimini okur (D-072): yalnızca altı
bilinen dosya adı, her biri bir kez, sıkıştırmasız, en çok 16 kayıt ve
2 MB. Klasör, `..`, sürücü harfi ya da başka bir ad içeren paket
reddedilir; paket okunurken diske hiçbir şey yazılmaz. Binlerce bozuk ve
rastgele paketle yapılan test (`package.rs`) okumanın hiç çökmediğini ve
uzun sürmediğini denetler.

## Bildirim

Bir güvenlik sorunu bulursan lütfen herkese açık bir "issue" yerine
GitHub'daki "Report a vulnerability" (Security advisories) bölümünü kullan.
