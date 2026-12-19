# Hata Yardımcısı'na kural yazmak

Kodevi bir Python hatasını açıklarken **kural dosyalarına** bakar. Her kural
küçük bir metin dosyasıdır: hangi hataya baktığını ve öğrenciye ne
söyleyeceğini yazar. Rust bilmene gerek yok. Bu rehberle on dakikada yeni bir
kural ekleyebilirsin.

## Kurallar nerede?

```text
rules/
  calisma-zamani/   program çalışırken çıkan hatalar için özel kurallar
  sozdizimi/        Python'un programı hiç okuyamadığı satırlar (sözdizimi hataları)
  genel/            her Python hata türü için genel bir kart
```

Dosyanın adı kuralın kimliğidir: `rules/calisma-zamani/sifira-bolme.toml`
dosyasının içindeki `id` de `"calisma-zamani/sifira-bolme"` olmalı.

## Bir kuralın parçaları

Örnek: `int("on beş")` yazan öğrenci için.

```toml
id = "calisma-zamani/int-donusum"
kind = "runtime"
severity = "hata"
exception = "ValueError"
message_regex = "invalid literal for int\\(\\) with base 10: (?P<deger>.+)"
title = "{deger} tam sayıya çevrilemez"
ne_oldu = "{satir}. satırda {deger} metnini `int(...)` ile tam sayıya çevirmeye çalıştın."
neden = "`int()` yalnızca rakamlardan oluşan metni çevirebilir."
ne_yapmali = [
    "Girilen değer yalnızca rakam olmalı: programı yeniden çalıştır ve rakamla yaz, örneğin `90`.",
    "Ondalık bir sayıysa `float(...)` kullan.",
]
ornek = "int('on beş')\n"
```

| Alan | Ne işe yarar |
| --- | --- |
| `id` | Kuralın kimliği, dosyanın yoluyla aynı. |
| `kind` | Şimdilik `runtime` (program çalışırken çıkan hata). |
| `severity` | `hata`, `uyari` ya da `ipucu`. |
| `exception` | Python'un hata türü: `ValueError`, `NameError`... |
| `message_regex` | Python'un İngilizce mesajına uyan bir kalıp. Mesajın **tamamına** uymalı. `(?P<ad>...)` ile yakaladığın parça metinde `{ad}` olarak kullanılır. |
| `priority` | İsteğe bağlı. Aynı hataya birkaç kural uyuyorsa büyük sayı önce denenir. Varsayılan 0. |
| `detector` | İsteğe bağlı. Mantık gerektiren işler için Rust'ta yazılmış bir yardımcının adı (aşağıda). |
| `title` | Kartın kısa başlığı. |
| `defter` | Başlıkta `{yer_tutucu}` varsa gerekli. Hata Defteri kod saklamaz, o yüzden başlık yerine bu ad görünür: yer tutucusuz, kısa bir ad (ör. "Bir ad henüz tanımlanmadı"). |
| `defter_ipucu` | `ne_yapmali`'nın ilk adımında `{yer_tutucu}` varsa gerekli. Hata Defteri'nde "Ne yapabilirsin?" altında görünür: bu tür her hataya uyan, yer tutucusuz tek bir adım (ör. "Değişkeni kullandığın satırdan önce ona bir değer ver, örneğin `toplam = 0`."). |
| `defter_neden` | `neden`'de `{yer_tutucu}` varsa gerekli. Hata Defteri'nde "Neden oldu?" altında görünür: aynı nedeni yer tutucusuz anlatan kısa bir metin. |
| `ne_oldu` | Bir iki cümle: ne oldu? |
| `neden` | En olası sebep, sade bir dille. |
| `ne_yapmali` | Somut adımlar, bir liste. |
| `yanlis`, `dogru` | İsteğe bağlı, ikisi birlikte. Kısa bir yanlış ve doğru kod örneği. |
| `ornek` | Bu hatayı **gerçekten** çıkaran küçük bir program. Test bunu çalıştırır. |
| `[ornek_dosyalar]` | İsteğe bağlı. Örnek çalışırken yanında olması gereken dosyalar (ör. `"notlar.txt.txt" = "Ali 90\n"`). |

Metinlerde `` `ters tırnak` `` arasına yazdığın kod, kartta kod yazı tipiyle
gösterilir.

Öğrenciyi Kodevi'de bir yere gönderiyorsan o yerin ekrandaki adını aynen
yaz: **Adım adım** düğmesi ve onun **Değişkenler** listesi, karttaki
**Python'un kendi mesajı** bölümü. Kodevi'de olmayan bir sekmeye ya da
pencereye gönderme. Liste, metin ve sözlükteki parçalara **eleman** de.

## Hazır yer tutucular

Her kuralda şunlar kullanılabilir:

| Yer tutucu | Değeri |
| --- | --- |
| `{satir}` | Hatanın olduğu satır numarası |
| `{dosya}` | Dosyanın adı |
| `{fonksiyon}` | Hatanın olduğu fonksiyon |
| `{kod}` | Hatalı satırın kendisi |
| `{ifade}` | Satırın hatalı parçası (Python biliyorsa) |
| `{mesaj}` | Python'un İngilizce mesajı |
| `{hata}` | Hata türünün adı |

Bir yer tutucunun değeri yoksa kural **uygulanmaz** ve sıradaki kural
denenir. Böylece öğrenci yarım doldurulmuş bir kart görmez.

## Yardımcılar (detector)

Bazı ipuçları biraz düşünmeyi gerektirir. Bunlar Rust'ta yazılmıştır, kural
yalnızca adını verir. Yardımcı emin değilse hiçbir şey döndürmez ve kural
atlanır: yanlış bir ipucu, genel karttan daha kötüdür.

| Ad | Eklediği yer tutucular | Ne yapar |
| --- | --- | --- |
| `benzer_isim` | `oneri` | Yanlış yazılmış bir ada en yakın adı bulur (`toplm` → `toplam`). `ad` yakalanmış olmalı. |
| `ad_listesi` | `eksikler` | Python'un İngilizce ad listesini (`'a', 'b', and 'c'`) Türkçe yazar: `'a', 'b' ve 'c'`. `adlar` yakalanmış olmalı. |
| `buyuk_harf` | `oneri` | `benzer_isim` gibi, ama yalnızca en yakın ad sadece büyük/küçük harfte ayrılıyorsa (`Print` → `print`). |
| `turkce_kelime` | `dogru` | `yazdır` gibi Türkçe kelimenin Python karşılığı. |
| `diger_dil` | `dogru` | `null`, `length` gibi başka dillerden gelen kelimenin karşılığı. |
| `liste_sinir` | `liste`, `uzunluk`, `son`, `istenen` | Hangi listenin kaç öğesi olduğu ve hangi sıranın istendiği. |
| `bos_liste` | `liste` | Liste boşsa adı. |
| `sifir_bolen` | `bolen` | Sıfır olan bölenin yazılışı. |
| `virgullu_sayi` | `duzgun` | `3,5` → `3.5`. `deger` yakalanmış olmalı. |
| `sozluk_adi` | `sozluk` | `notlar['ayse']` içindeki sözlüğün adı. |
| `metot_oner` | `oneri` | Liste, metin ve sözlük metotlarında yazım hatası (`apend` → `append`). `tur` ve `ad` yakalanmış olmalı. |
| `golge_modul` | `dosya_adi` | Klasörde Python'un modülüyle aynı adlı bir dosya varsa (`random.py`). `modul` yakalanmış olmalı. |
| `calisma_klasoru` | `klasor` | Programın çalıştığı klasör. |
| `cift_uzanti` | `klasor`, `gercek_ad` | `notlar.txt` yerine `notlar.txt.txt` olan dosya. `yol` yakalanmış olmalı. |
| `golge_yerlesik` | `ad` | `print = 5` gibi Python'un kendi fonksiyonunun üzerine yazılmışsa adı. |
| `turkce_anahtar` | `ad`, `dogru` | Satır `eğer`, `için` gibi Türkçe bir kelimeyle başlıyorsa kelime ve Python karşılığı. |
| `anahtar_degisken` | `ad` | `class = 5` gibi Python'un kendi kelimesine değer verilmişse kelime. |
| `diger_dil_isaret` | `isaret`, `dogru` | Satırda `&&`, `\|\|`, `++`, `--` varsa (metin ve yorum dışında) işaret ve Python karşılığı. |
| `else_if` | (yok) | Satır `else if` ile başlıyorsa uyar. |
| `kosul_satiri` | (yok) | Hatalı satır `if`, `elif` ya da `while` ise uyar. |
| `rakamla_ad` | `ad` | Satır `1inci` gibi rakamla başlayan bir adla başlıyorsa adı. |
| `buyuk_anahtar` | `ad`, `dogru` | Satır `If`, `Else` gibi büyük harfle yazılmış bir Python kelimesiyle başlıyorsa kelime ve küçük harfli hâli. |
| `else_yalniz` | `ad` | Hatalı satır `else` ya da `elif` ile başlıyorsa (`else if` hariç) kelime. |

Sözdizimi hatalarında henüz bir satır çalışmadığı için `{fonksiyon}`, `{kod}`
ve `{ifade}` yoktur; `{satir}`, `{mesaj}` ve `{hata}` vardır.

## Hangi kural seçilir?

1. Python hatanın türünü ve türün "ebeveynlerini" gönderir
   (`FileNotFoundError` → `OSError` → `Exception`).
2. Kodevi her tür için önce özel kuralları (`priority` sırasıyla), sonra o
   türün genel kartını dener.
3. Hiçbiri uymazsa `genel/bilinmeyen` kartı gösterilir. Programın kendi
   tanımladığı bir hata sınıfı için `genel/kendi-hatasi` gösterilir.

## Yazım kuralları

- Öğrenciye "sen" diye, kısa ve sıcak cümlelerle yaz. Her cümlede bir fikir.
- Yalnızca ne yanlış olduğunu değil, **ne yapacağını** da söyle.
- Şaka yapma, "Hata!" diye tek başına bağırma.
- Ders kitabındaki kelimeleri kullan: değişken, liste, sözlük, fonksiyon,
  döngü. Ayrıntılar `docs/YAZIM-KILAVUZU.md` dosyasında.

## Denemek

Kuralı yazdıktan sonra şunu çalıştır:

```text
cargo run -p kodevi-app -- rules test
```

Bu komut:

- her kural dosyasının doğru okunduğunu,
- her yer tutucunun bir değeri olabileceğini,
- yardımcının adının doğru olduğunu,
- her `ornek` programının gerçekten çalıştırıldığında **senin kuralını**
  seçtirdiğini

kontrol eder. Python'un mesajları sürümden sürüme biraz değişebilir
(örneğin 3.14 ile `unhashable type: 'list'` mesajının başına
`cannot use 'list' as a dict key` eklendi). Kalıbını yazarken eski ve yeni
hâlini birlikte düşün; CI testi Kodevi'nin kendi Python'uyla da çalıştırır.

Örnek başka bir kurala giderse hangisine gittiğini yazar; o
zaman ya örneği ya da `priority` değerini düzelt. Python'u
`KODEVI_TEST_PYTHON` ortam değişkeniyle seçebilirsin; yoksa PATH'teki Python
kullanılır.

## Gerçek programlar (test derlemi)

Bir öğrencinin gerçek bir programında kuralın doğru çalıştığını da göster:
`tests/hata-corpus/` klasörüne çöken programı ekle ve ilk satırına hangi
kuralın açıklaması gerektiğini yaz. Program `input()` ile bir şey soruyorsa
cevapları `# girdi:` satırlarıyla sırayla ver:

```python
# beklenen: calisma-zamani/metin-sayi-karsilastirma
# girdi: 15
yas = input("Yaşın: ")
if yas >= 18:
    print("Ehliyet alabilirsin")
```

`tests/dogru-programlar/` ise **hatasız** programları tutar: bunlar hiçbir
hata vermeden çalışmalıdır. İkisi de `cargo test -p kodevi-errors` ile
denenir.
