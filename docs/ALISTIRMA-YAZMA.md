# Alıştırma yazma

Kodevi'nin Alıştırmalar panelindeki her alıştırma, `alistirmalar/` klasöründe
bir TOML dosyasıdır. Bu sayfa o dosyanın nasıl yazılacağını anlatır.

Öğrenci bir alıştırmayı açınca Kodevi yeni bir dosya açar ve görevi yanında
gösterir. **Kontrol et**'e basınca öğrencinin programı her örnek ve kontrol
için bir kez, sınırlı çalıştırıcıda çalıştırılır. Program kendiliğinden hiç
çalışmaz.

## Bir örnek

```toml
id = "tek-cift"
baslik = "Tek mi, çift mi?"
seviye = 1
taslak = true
gorev = """
Bir tam sayı al. Sayı çiftse Çift, tekse Tek yaz.
"""
ipuclari = [
    "Bir sayının 2'ye bölümünden kalan, sayının tek mi çift mi olduğunu söyler.",
    "Kalanı bulmak için % işareti kullanılır: 7 % 2 ifadesinin değeri 1'dir.",
    "if ile kalanın 0 olup olmadığına bak; olmuyorsa else kısmı çalışır.",
]

[[ornek]]
girdi = ["4"]
cikti = "Çift"

[[kontrol]]
girdi = ["-3"]
cikti = "Tek"
```

## Alanlar

| Alan | Gerekli mi | Ne yazılır |
|---|---|---|
| `id` | evet | Küçük İngilizce harf, rakam ve `-`. Dosyanın adı `NN-<id>.toml` olur. Öğrencinin ilerlemesi bu adla saklanır; sonradan değiştirilmemeli. |
| `baslik` | evet | Listede görünen kısa ad. |
| `seviye` | evet | 1 (ilk adımlar), 2 (koşullar, basit döngüler) ya da 3 (daha zor döngüler). Liste kolaydan zora sıralanır. |
| `taslak` | hayır | `true`: henüz gözden geçirilmedi. Öğrenci farkı görmez. |
| `gorev` | evet | Öğrencinin okuyacağı görev. Çıktının tam biçimini bir örnekle göster. |
| `baslangic` | hayır | Yeni dosyanın içinde hazır gelecek kod. Yoksa dosya yalnızca başlığı yazan bir açıklama satırıyla başlar. |
| `ipuclari` | evet | 2 ya da 3 ipucu. Her biri bir öncekinden biraz daha fazla yardım eder. Hiçbiri cevabı vermez. |
| `[[ornek]]` | en az bir | Öğrencinin gördüğü durumlar. Biri geçmezse beklenen ve gelen çıktı yan yana gösterilir. |
| `[[kontrol]]` | en az bir | Öğrencinin görmediği durumlar. Biri geçmezse yalnızca girdisi gösterilir, beklenen çıktı gösterilmez. |

Her `[[ornek]]` ve `[[kontrol]]` içinde:

- `girdi`: `input()` çağrılarına sırayla verilecek satırlar. Program
  hiç `input()` kullanmıyorsa boş bırakılabilir.
- `cikti`: programın yazması gereken her şey. Birden çok satır için
  `"""` kullan.

Toplamda en çok 30 örnek ve kontrol olabilir.

## Çıktı nasıl karşılaştırılır

- `input("Adın ne? ")` gibi sorular kontrol sırasında yazılmaz. Öğrenci soru
  yazsa da yazmasa da yalnızca cevapları karşılaştırılır.
- Satır sonundaki boşluklar ve en sondaki boş satırlar sayılmaz.
- Büyük-küçük harf, satır başındaki boşluklar ve noktalama sayılır.

## Öğrenci ne görür

- Program 4 saniyede bitmezse: "Program bitmedi. Bir döngü hiç bitmiyor
  olabilir."
- Program verilen girdilerden fazla `input()` isterse: kaç girdi verildiği
  ve görevin kaç girdi istediğine bakması söylenir.
- Program bir hatayla durursa: hatanın adı ve satırı. Ayrıntısı için
  programı Çalıştır ile normal çalıştırabilir.
- Bir alıştırmanın bütün durumları geçince yanında ✓ işareti çıkar. Bu
  yalnızca bu bilgisayarda, `ayarlar.toml` içinde saklanır; hiçbir yere
  gönderilmez.

## İpucu yazarken

- İlk ipucu yalnızca hangi fikrin gerektiğini söyler.
- İkincisi o fikrin Python'da nasıl yazıldığını genel olarak anlatır.
- Üçüncüsü sık yapılan bir hataya dikkat çeker.
- Cevabın bir satırını ipucuna yazma. Testler, bir ipucunun örnek cevabın
  bir satırını içerip içermediğine bakar.

## Yeni bir alıştırma eklemek

1. `alistirmalar/NN-<id>.toml` dosyasını yaz.
2. Örnek bir cevabı `alistirmalar/ornek-cozumler/<id>.py` olarak ekle. Bu
   dosya Kodevi'ye konmaz; yalnızca testler, cevabın her durumu geçtiğine
   bakmak için kullanır.
3. Dosyayı `crates/kodevi-ui/src/exercise.rs` içindeki `FILES` listesine ekle.
4. `cargo test -p kodevi-ui exercise` çalıştır.

Adlar uydurma olmalı; gerçek bir kişinin adı, okulu ya da bilgisi
yazılmaz.
