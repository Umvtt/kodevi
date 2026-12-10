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

Öğrencinin yazdığı kod ayrı bir süreçte, sınırlarla çalışacak (2. aşama).
Bir dosya açıldığında kod hiçbir zaman kendiliğinden çalıştırılmaz.

## Bildirim

Bir güvenlik sorunu bulursan lütfen herkese açık bir "issue" yerine
GitHub'daki "Report a vulnerability" (Security advisories) bölümünü kullan.
