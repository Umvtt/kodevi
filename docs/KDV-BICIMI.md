# .kdv dosya biçimi

Kodevi'de yazılan yeni programlar `.kdv` uzantısıyla kaydedilir
(D-075).

## İçinde ne var?

Yalnızca programın Python kodu:

- **UTF-8** olarak yazılır, başında BOM yoktur.
- Satır sonları **LF**'dir (`\n`).
- Başka hiçbir bilgi yoktur: ad, tarih, ayar ya da gizli bir bölüm yok.

Yani bir `.kdv` dosyası, adı değişmiş bir `.py` dosyasıdır. Not Defteri
ya da başka bir düzenleyici onu düz metin olarak açar; uzantısını `.py`
yapınca her Python onu çalıştırır.

## Kodevi onu nasıl kullanır?

- **Yeni program** ve alıştırma cevapları (`<alıştırma>.kdv`) `.kdv`
  olarak kaydedilir.
- **Farklı kaydet** `.kdv` (önce) ya da `.py` seçtirir. Komut
  listesindeki **Python dosyası olarak kaydet (.py)** doğrudan `.py`
  önerir.
- Açılan bir **`.py` dosyası yine `.py`** olarak kaydedilir; kodlaması ve
  satır sonları korunur. `.kdv` olarak kaydedilen bir dosya ise her zaman
  UTF-8 ve LF olur.
- Çalıştır, Adım adım, hata kartları, İz tablosu, Son çalışan sürüme dön,
  kurtarma kopyaları ve son dosyalar `.kdv` ile de `.py` ile olduğu gibi
  çalışır.
- Bir `.kdv` dosyasını **açmak onu asla çalıştırmaz**. Çalıştır'a basmak
  gerekir.

## Windows'ta çift tıklama

Kodevi kurulunca `.kdv` dosyaları yalnızca o kullanıcı için Kodevi'ye
bağlanır (`HKCU\Software\Classes`, yönetici izni gerekmez). Dosyalar
Kodevi'nin simgesiyle ve "Kodevi programı" türüyle görünür; çift tıklama
dosyayı Kodevi'de açar. Güncelleme bu kaydı yeniler, kaldırma onu siler.
Taşınabilir (portable) Kodevi hiçbir şey kaydetmez.

## Sınırlar

- Python, `import` ile yalnızca `.py` dosyalarını bulur. Bir programın
  başka bir dosyadan bir şey alması gerekiyorsa o dosya `.py` olmalıdır.
