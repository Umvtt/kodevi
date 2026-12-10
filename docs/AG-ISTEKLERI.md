# Ağ istekleri

Kodevi'de **telemetri ve analiz yoktur**. Uygulamanın yaptığı tek ağ isteği
güncelleme denetimidir. Kodevi başka hiçbir adrese bağlanmaz; öğrencinin
yazdığı kodu, dosya adlarını, adını ya da bilgisayarın adını hiçbir yere
göndermez.

| Sürüm | İstek | Adres | Ne zaman | Gönderilen veri |
| --- | --- | --- | --- | --- |
| 0.1.1 | Güncelleme listesi | `https://github.com/Umvtt/kodevi/releases/download/guncellemeler/releases.win.json` (0.1.0'da: `.../releases/latest/download/releases.win.json`) | Açılıştan 3 sn sonra, en fazla günde bir kez; ayrıca öğrenci "Güncellemeleri denetle"ye bastığında. Başarısız olursa 15 dk, 1 sa, sonra 4 saatte bir yeniden dener. | Kurulu sürüm (`localVersion=0.1.0`), uygulama adı (`id=Kodevi`), boş bir `stagingId`. |
| 0.1.1 | Güncelleme paketi | Aynı adres, dosya adı `Kodevi-<sürüm>-full.nupkg` ya da `-delta.nupkg` | Yalnızca listede daha yeni bir sürüm varsa. | Yok (yalnızca dosya indirilir). |

## Ayrıntılar

- GitHub bu adresleri `objects.githubusercontent.com` /
  `release-assets.githubusercontent.com` adreslerine yönlendirir. Okul
  güvenlik duvarında izin verilmesi gereken adresler bunlardır.
- İstekleri Velopack kütüphanesi `ureq` ile, HTTPS (rustls) üzerinden yapar.
  Velopack her kuruluma rastgele bir "staging id" verip bunu istekle
  gönderir; Kodevi bunu **göndermez** (`crates/kodevi-update/src/lib.rs`,
  `PrivateSource`).
- Son başarılı denetimin zamanı yalnızca yerelde,
  `%LocalAppData%\Kodevi\son-guncelleme-denetimi.txt` dosyasında tutulur.
- Kurulum dosyasıyla yüklenmemiş Kodevi (örneğin `cargo run`) hiç istek
  yapmaz.
- Okullar güncellemeleri kendi sunucularından dağıtmak isterse
  `KODEVI_GUNCELLEME_ADRESI` ortam değişkenine bir adres ya da klasör yolu
  yazabilir; Kodevi o zaman yalnızca oraya bağlanır.
- `api.github.com` kullanılmaz: bir sınıftaki bütün bilgisayarlar aynı okul
  IP adresinden çıktığı için GitHub API'nin saatlik sınırına takılırdı.
