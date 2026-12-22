# Değişiklikler

## Yayımlanmadı

## 0.1.9 (2026-12-22)

- **Kod önerileri:** Kod yazarken iki harften sonra küçük bir liste açılır:
  `in` yazınca `input` ve `int` gibi. Her önerinin altında ne işe yaradığı
  Türkçe yazar. Tab ya da Enter ekler, ↑ ve ↓ seçer, Esc kapatır; Ctrl+Boşluk
  listeyi istediğin an açar.
- Kendi değişkenlerin ve fonksiyonların da önerilir. Noktadan sonra o şeyin
  yapabildikleri çıkar: `adlar.` yazınca `append`, `math.` yazınca `sqrt`
  gibi. Türkçe yazman da yeter: `yazdır` yazınca `print` çıkar.
- `range(` gibi bir fonksiyonun parantezini açınca nasıl yazıldığı üstte
  görünür: `range(başlangıç, bitiş, adım)`.
- Akış diyagramında bir adımın alanına yazarken programındaki adlar alanın
  altında çıkar; Tab ile eklenir.
- **Ayarlar:** "Kod yazarken öneri göster" kutusu önerileri açıp kapatır.

## 0.1.8 (2026-12-20)

- **Pencere başlığı:** Başlıktaki "●" işareti kalktı; Kodevi kendiliğinden
  kaydettiği için başlık artık her kayıtta değişmiyor.
- **Hız:** Program çok hızlı yazı yazarken kodu düzenlemek daha akıcı:
  sen yazarken Çıktı en fazla saniyede bir yenileniyor, durunca hemen
  yetişiyor. Hiçbir satır kaybolmuyor.
- **Denetimler:** Kurulum denetimi artık güncellemenin temanı, yazı
  boyutunu ve programlarını koruduğunu, kaldırmanın da programlarını
  Belgeler\Kodevi'de bıraktığını sınıyor.
- **Küçük pencere:** Üst çubuk en küçük pencerede de sığıyor; Çalıştır ve
  ☰ her zaman görünüyor, Adım adım dar pencerede simge olarak duruyor.
  ☰ menüsü sığmazsa kayıyor. Adım adım kartı açılınca sıradaki şekil
  diyagramda görünür kalıyor.
- **Kurtarma:** Kodevi beklenmedik bir sorunla kapanırsa bir sonraki
  açılışta bunu Türkçe söylüyor ve programlarının yerinde olduğunu
  yazıyor.
- **Komutlar:** F1 listesinde hata kartının Düzelt'i ve alıştırmanın
  Kontrol et'i de var; ikisi de klavyeden yapılabiliyor.
- **Bildirimler:** Bir dosya kaydedilemediğinde, silinemediğinde ya da
  program başlatılamadığında neden, Windows'un İngilizce sözleri yerine
  Türkçe yazıyor ("diskte yer kalmadı", "dosya başka bir programda açık").
- **Hata kartı:** Ne olduğundan sonra önce ne yapman gerektiği geliyor,
  sonra neden olduğu; küçük ekranda da kaydırmadan görünüyor. Adım adım
  çalışırken hata çıkınca kart hatanın adını da yazıyor.
- **Adım adım:** Kartın düğmeleri tek sırada; küçük ekranda da değişkenler
  kaydırmadan görünüyor. Kısa kod parçaları (`toplam = 0`) satır sonunda
  bölünmüyor.
- **Adım adım:** Döngüde aynı satıra yeniden gelince kart "bu satır 3. kez"
  diye kaçıncı kez olduğunu söylüyor.
- **Rehber:** "kaç kere", "sonsuz döngü", "atla" gibi gündelik sözlerle
  arayınca doğru madde çıkıyor; `while` maddesi döngü bitmezse Durdur'a
  basmayı söylüyor.
- **Hata Defteri:** Gruplar "Python'un okuyamadığı satırlar" ve "Program
  çalışırken çıkan hatalar" diye adlandırıldı; "yazım hatası" artık
  yalnızca yanlış yazılmış bir ad için kullanılıyor.
- **Düzelt:** `Print` gibi yalnızca büyük/küçük harfi yanlış yazılmış bir
  ad, Düzelt ile tek tıkla doğru yazılıyor.
- **Hata Yardımcısı:** `If` gibi büyük harfle yazılmış Python kelimeleri
  ve üstünde `if` olmayan `else`/`elif` için genel kart yerine kendi
  kartları var; `If` hatasında Düzelt de çalışıyor.
- **Alıştırmalar:** Listede çözülmemiş ilk alıştırma "Sıradaki" diye
  işaretli; sayım Başlangıç'taki gibi "çözdün" diyor.
- **Pencereler:** Soru soran pencerelerde "İptal" yerine, uygulamanın her
  yerindeki gibi "Vazgeç" yazıyor.
- **Güncellemeler:** Denetlenemediğinde olası nedeni (internet ya da okul
  ağı) söylüyor; kurulumsuz kopyada yeni sürümün nereden indirileceğini
  gösteriyor.
- **Sunum modu:** Adım adım düğmesi artık Sunum modunda da var; adım
  kartındaki kod ve değerler orada daha büyük.
- **Tanıtım:** Programların Programlarım'da durduğunu ve tanıtımın F1 ile
  yeniden açılabileceğini söylüyor; son adımda yalnızca Geri ve Başla
  var.
- **Bul:** Aa ya da ab açıkken hiçbir şey bulunmazsa ama onlar kapalıyken
  bulunacaksa bu söyleniyor; Satıra git'te son satırdan büyük bir sayı
  için kısa bir not çıkıyor.
- **Kaydet:** Akış diyagramı ya da kodun resmi kaydedildikten sonra
  çıkan notta "Klasörde göster" düğmesi var; dosyanın klasörü açılır.
- **Programlarım:** Bir program silindikten sonra çıkan notta "Geri al"
  düğmesi var; program eski yerine geri gelir.
- **Ayarlar:** Yazı boyutu düğmeleri en küçük ve en büyük boyutta
  kapanıyor; boyut değiştiyse "İlk boyutuna dön (Ctrl+0)" bağlantısı
  çıkıyor.
- **Adım adım:** Bir koşulda ve bir döngünün başında kart artık "Şimdi
  bakılacak koşul" ya da "Şimdi döngünün başı" diyor ve sonra hangi
  yoldan gidileceğini bir satırla anlatıyor.
- **Çıktı:** Durmadan yazan bir program bin satırı geçince, bir döngünün
  bitmiyor olabileceğini söyleyen bir not ve Durdur düğmesi çıkıyor;
  silinen eski satırlar için yazı daha açık.
- **Hızlı dene:** "eğer", "için" gibi Türkçe kelimeler artık dosyadaki gibi
  adıyla açıklanıyor; 3,5 + 1 gibi virgüllü bir sayı ve 0.1 + 0.2'nin
  uzun sonucu için kısa bir ipucu çıkıyor.
- **Python Rehberi:** input örneğinin çıktısı artık klavyeden yazılanı da
  Çıktı panelindeki gibi gösteriyor; = (atama) için yeni bir madde var.
- **Akış diyagramı:** Karar ve Döngü formunda koşula tek = ya da "ve",
  "veya", "değil" yazılınca, adım eklenmeden önce ne yazılması gerektiği
  söyleniyor (==, and, or, not).
- **Hata Defteri:** En sık görülen sekiz hata türü (tanımlanmamış ad,
  sayıya çevrilemeyen metin, boş liste, sözlükte olmayan anahtar gibi)
  artık kısa bir "Yanlış" ve "Doğru" örneği gösteriyor; hata kartında da.
- **Adım adım:** Bir metnin uzunluğu artık "karakter" olarak yazıyor,
  range "sayı aralığı" olarak görünüyor; uzun bir listeye eleman
  eklenince liste "yeni değer" olarak işaretleniyor.
- **Alıştırmalar:** Kontrol, yalnızca büyük/küçük harf farkı olduğunda
  bunu söylüyor; print'in parçalar arasına koyduğu boşluk yüzünden
  geçmeyen bir cevapta nedenini ve + ile nasıl birleştirileceğini
  gösteriyor.
- **Hata Yardımcısı:** Ondalık sayı beklenirken hiçbir şey yazmadan
  Enter'a basınca artık "Boş bir metin sayıya çevrilemez" kartı çıkıyor.
- **Örnekler:** Faktöriyel örneği negatif bir sayı için 1 yerine
  "Negatif sayıların faktöriyeli yoktur." yazıyor.
- **Hata Yardımcısı:** Yazdırılamayacak kadar uzun bir sayı için yeni bir
  kart var; çok derin özyineleme kartı, durma koşulu doğru olsa da büyük
  sayıların bin çağrıyı aşabileceğini söylüyor.
- **Çalıştırma:** Çok uzun bir tam sayı değişkeni artık hata kartını ve
  Adım adım'ı bozmuyor; "yaklaşık N basamaklı bir sayı" olarak görünüyor.
- **Hata Defteri:** "Neden oldu?" artık "…" boşlukları olmadan, her hata
  türü için açık bir cümleyle anlatıyor.
- **Hata Defteri:** "Ne yapabilirsin?" artık her hata türü için asıl
  çözümü söylüyor; önceden bazılarında yan bir not ya da hiçbir şey
  yoktu.
- **Güncelleme:** "Yeniden başlat ve güncelle" önce programları kaydediyor,
  böylece yeni sürüm "düzgün kapanmadı" penceresiyle açılmıyor. Ayarlar
  hazır olan sürümün numarasını söylüyor.
- **Kurtarılan çalışma:** Pencere, silmenin yalnızca kurtarılan son
  hâlleri sildiğini ve "Sonra karar ver"in bir dahaki açılışta yeniden
  soracağını söylüyor; düğmenin adı "Son hâlleri sil".
- **Diyagramı kaydet:** Başlık artık programın adıyla, ".py" olmadan
  başlıyor.
- **Bul ve değiştir:** Bulunanlardan bazıları farklı yazılmışsa (örneğin
  "sayi" ararken "sayı"), değiştirme satırının altında kaç tane olduğu ve
  Aa ile yalnızca tam aynısının seçilebileceği yazıyor.
- **Tüm komutlar (F1):** "Kodevi'yi kapat" eklendi; akış sözleri komutları
  Ayarlar'daki adlarla aynı. ☰ menüde Alıştırmalar'ın kısayolu
  (Ctrl+Shift+L) görünüyor.
- **Son çalışan sürüme dön:** Pencere, kırmızı (-) satırların gideceğini
  ve yeşil (+) satırların geleceğini söylüyor.
- **İz tablosu:** Tablonun üstünde, her sıranın o satır çalışmadan
  önceki değerleri gösterdiği yazıyor.
- **Adım adım:** Kod görünümünde de kart "Şimdi çalışacak:" ile sıradaki
  satırı gösteriyor; renkli satırın henüz çalışmadığı anlaşılıyor.
- **Hızlı dene:** `x = 5` gibi tek bir atamanın altında, değişkenin sonraki
  satırda bilinmeyeceği ve `x = 5; x` gibi denenecek bir satır yazıyor.
- **☰ menü:** Alıştırmalar artık menüde; Hızlı dene "tek satır Python"
  olduğunu söylüyor; Kodevi hakkında uyarı işareti yerine "i" simgesiyle.
- **Ayarlar:** "Kodun yanında akış resmi" kutusunun altında ne gösterdiği
  yazıyor; sayfa biraz kısaldı ve %125 ölçekte de kaydırmadan sığıyor.
- **Başlangıç:** İlk gün Alıştırmalar kartı "0 tanesini çözdün" yerine
  "10 kısa alıştırma, kolaydan zora" diyor; Hatalarım kartı henüz hata
  olmadığını söylüyor.
- **Alıştırmalar:** Girdi alan alıştırmaların kartında, girdi isterken
  yazılan sorunun kontrolde sayılmadığı yazıyor.
- **Python Rehberi:** Bir adın üzerine gelince çıkan kartta `range`,
  `randint`, `append`, `sort` ve `==` için en sık yapılan hata da
  yazıyor (örneğin `range`'de bitiş sayısı dahil değildir).
- **Akış diyagramı:** Hazır kalıplar artık ne yaptıklarını tek cümleyle
  söylüyor ve ekledikten sonra neyin değiştirileceğini gösteriyor. "1'den
  n'ye kadar topla" ve "Koşul doğru oldukça tekrarla" yeni adlar.
- **Akış diyagramı:** Şekillerde Python sözcükleri seçiliyken Kontroller
  notları da aynı sözcükleri kullanıyor: örnek "i = i + 1", "while True",
  "break" oluyor.
- **Hata Yardımcısı:** Eksik değer kartı artık eksik parametreleri Türkçe
  yazıyor ("'a' ve 'b'"); metin ile sayı, eksik ve fazla değer kartları
  hangi satırda neyin değişeceğini söylüyor. Metin ile sayı kartı,
  `input()`'tan gelen bir sayıyla hesap yapmak isteyenlere de yol
  gösteriyor.
- **Hata Yardımcısı:** Yalnızca büyük/küçük harfi farklı bir ad (`Print`,
  `Toplam`) artık kendi kartını alıyor: "'Print' değil, 'print'". Yanlış
  yazılmış adın kartı da hangi satırın düzeltileceğini söylüyor ve
  gereksiz büyük harf notunu artık göstermiyor.
- **Çıktı:** Program senden bir cevap beklerken, soruyu soran `input()`
  satırı kodda ve akış diyagramında yanıyor; altta "4. satır senden bir
  şey yazmanı bekliyor" gibi hangi satır olduğu yazıyor.
- **Çıktı:** Program çalışırken görünen "Girişi bitir" düğmesi artık
  "Yazacaklarım bitti" diyor; üzerine gelince ne işe yaradığını söylüyor.
- **Adım adım:** Son adımda yeni gelen ya da değeri değişen değişkenin
  yanında artık "yeni değer" yazıyor; neyin değiştiğini görmek için
  listeyi akılda tutmak gerekmiyor.
- **Hatalarım:** Hata Defteri'ndeki adlarda artık "'…' henüz
  tanımlanmadı" gibi boşluklar yok; her hata "Bir ad henüz tanımlanmadı"
  gibi tam bir adla görünüyor.
- **Ayarlar:** Yazı boyutu artık "Kodun yazı boyutu" ve − ile + arasında
  seçilen boyutta küçük bir kod örneği var; basınca hemen büyüyüp
  küçülüyor. Türkçe / Python seçiminin altında bir adımın diyagramda
  nasıl yazılacağı gösteriliyor.
- **Başlangıç:** Henüz programı olmayan öğrenciye "kaldığın yerden devam
  et" yerine örneklerle başlaması söyleniyor ve ilk açılacak örnek
  gösteriliyor. Örnek kartlarının altındaki satır artık her örneğin ne
  öğrettiğini aynı biçimde söylüyor.
- **Komut listesi (F1):** En uygun komut artık en üstte: "ara" önce
  Dosyada bul'u, "geri" önce Geri al'ı gösteriyor. Türkçe harfsiz yazmak
  da işe yarıyor ("calistir"). "başlat", "kayıt", "koyu", "yakınlaştır",
  "değişken", "konsol" ve "ekran görüntüsü" artık ilgili komutu buluyor.
- **Rehber:** Arama artık Türkçe sözleri de anlıyor: "eğer" `if`'i,
  "yazdır" `print`'i, "uzunluk" `len`'i, "liste ekle" `append`'i
  buluyor. Bir kelimenin içinde geçen eşleşmeler ("değer" içindeki
  "eğer") artık listeyi doldurmuyor. `range` ve `int` maddelerine birer
  cümle eklendi.
- **Hızlı dene:** Önceki satırda yapılan bir değişken bulunamayınca,
  sonuna `()` unutulmuş bir fonksiyon yazılınca ya da `range(5)`
  yazılınca altında kısa bir not ve denenecek bir satır çıkıyor; satıra
  basınca kutuya geliyor. `x = 5; x + 1` gibi birkaç adımlı bir satır
  artık son değeri (6) gösteriyor.
- **Alıştırmalar:** Bir örneğin çıktısı tutmayınca Kodevi artık ilk
  farkın yerini söylüyor: hangi satırda, hangi yazıdan sonra, beklenen
  ve yazılan karakter. Eksik bir boşluk ya da virgül artık gözle
  aranmıyor.
- **Alıştırmalar:** Kontrol sırasında program hata verirse artık
  Python'un İngilizce hata adı yerine hata kartındaki Türkçe başlık
  görünüyor (örneğin "'dört' tam sayıya çevrilemez"). Gizli bir kontrol
  geçmeyince verilen öneri her alıştırmaya uyuyor. Dikdörtgen ve
  rakamların toplamı görevleri daha açık yazıldı.
- **Adım adım:** Program adım adım çalışırken hata çıkarsa kart artık
  kaybolmuyor. Kırmızı "Program hata ile durdu" kartı, değişkenlerin
  hata çıktığı andaki değerlerini gösteriyor. Sonuna kadar'a basıldıktan
  sonra çıkan hata da kartı geri getiriyor, böylece uzun bir döngünün
  sonundaki hataya tek tuşla gelinebiliyor. Hata kartları öğrenciyi tam
  buraya gönderiyor.
- **Hata kartları:** Kartlar artık Kodevi'de gerçekten olan yerleri
  gösteriyor: değerlere bakmak için Adım adım çalıştırıp Değişkenler
  listesine, Python'un mesajı için karttaki "Python'un kendi mesajı"
  bölümüne. Listedeki parçalara her yerde "eleman" deniyor.
- **Python Rehberi:** Rehber paneli biraz genişledi; artık her örneğin
  tamamı yana kaydırmadan görünüyor. Bazı örnekler kısaldı, birkaç
  açıklama daha anlaşılır oldu.
- **Başlangıç:** Alıştırmalar ve Hatalarım artık "Öğren" başlığı altında.
- **İlk açılış:** Bilgisayar yeni açıldığında Kodevi'nin ilk açılışı daha
  kısa sürüyor. Windows'un yazı tipleri artık birkaç dosya birden
  okunuyor; deneme bilgisayarında pencere 2,5 saniye yerine 1,7 saniyede
  açıldı.
- **Ekran kartı olmayan bilgisayarlar:** Kodevi, gerçek bir ekran kartı
  olmayan (ya da sürücüsü kurulmamış) bir Windows bilgisayarda bunu ilk
  açılışta fark ediyor ve sonraki açılışlardan itibaren kendi yazılımla
  çizimini kullanıyor. Böyle bir deneme bilgisayarında bellek 99 MB'tan
  31 MB'a indi; program çok yazı yazarken tuşlar iki kat hızlı göründü.
- **Çok yazan programlar:** Binlerce satır yazan bir program artık
  pencerede de hızlı bitiyor. 20.000 satır yazan bir deneme programı
  pencerede 21 saniye yerine yarım saniyeden kısa sürdü.
- **Çıktı paneli hızı:** Çok yazı yazan bir program artık paneli
  yavaşlatmıyor. Panel bir çalıştırmadan en fazla 60.000 harf ve bir
  satırdan en fazla 3.000 harf tutuyor; daha uzun bir satır "…" ile
  bitiyor, en eski satırlar önceden olduğu gibi siliniyor.
- **Uzun satırlar:** Çıktı panelinde çok uzun bir satır artık panelin
  dışına taşmıyor, alt satıra geçiyor. Hata kartında, programa yazılan çok
  uzun bir değer (örneğin sayı yerine yazılmış uzun bir metin) ilk 40
  harfiyle ve "…" ile gösteriliyor; tamamı "Python'un kendi mesajı"nda.
- **Alıştırma sonucu:** Boşluksuz çok uzun bir satır artık kutunun dışına
  taşmıyor, alt satıra geçiyor. Program çok satır yazdıysa kutuda ilk 11
  satır ve "… ve 49 satır daha" gibi bir not görünüyor; kart ekranı
  doldurmuyor.
- **Esc tuşu:** ☰ menüsünü ve akış diyagramının kaydetme kartını artık Esc
  kapatıyor. Hazır kalıplardan birine bakarken Esc, Vazgeç gibi listeye
  geri döndürüyor.
- **Daha sade sözler:** Komut listesinde "Akış diyagramını dışa aktar"
  artık "Akış diyagramını resim ya da PDF olarak kaydet" diyor. Faktöriyel
  örneğinin açıklaması ve iki hata kartı "özyineleme" ve "kodlama" yerine
  günlük sözler kullanıyor.
- **Geri al düğmesi:** Akış diyagramında geri alınacak bir şey yokken geri al
  oku Gece temasında artık kaybolmuyor, Yüksek Kontrast'ta da açık gibi
  görünmüyor; diğer kapalı düğmeler gibi soluk.
- **İz tablosu:** Sütun başlıklarının altında ince bir çizgi var; satırlar
  kayarken yarım kalan satır başlıklarla karışmıyor.
- **Boş programda ilk adım:** Yeni ve boş bir programda ilk satırda
  "Python kodunu buraya yaz, sonra Çalıştır'a bas." yazıyor; ilk harfle
  birlikte kayboluyor.
- **Rehber'de sonuç yoksa:** Python Rehberi bir şey bulamayınca başka
  hangi kelimeleri deneyebileceğini söylüyor.
- **Her şeyin tek bir adı:** Hata paneli her yerde "Hatalarım" diye
  geçiyor; komut listesindeki "Yeni program" ve "Aç" menüdekiyle aynı.
  Değişkenlerin türü ve akış diyagramındaki Girdi kartı, Rehber ve hata
  kartları gibi "metin" diyor.
- **Daha sade mesajlar:** Satır sonları, düzenli ifade hatası ve Python'un
  kendi mesajı daha anlaşılır sözlerle anlatılıyor.
- **Klavyeyle Python Rehberi:** Ctrl+Shift+R ile açılan Python Rehberi
  artık hemen aramaya hazır; Enter ilk sonucu açıyor.
- **Ad değiştirirken belli olan alan:** Başlangıç ekranında bir programın
  adını değiştirirken yazı alanı artık diğer alanlar gibi renkli bir
  çerçeveyle gösteriliyor.
- **Görünür işaret kutuları:** Boş işaret kutularının kenarı artık her
  temada, özellikle Yüksek Kontrast'ta, açıkça görünüyor.
- **Yakınlaştırma düğmelerinin üstüne taşmayan diyagram:** Akış
  diyagramındaki uzun bir açıklama artık yanındaki yakınlaştırma
  düğmelerinin üstüne yazılmıyor.
- **Daha düzgün yan paneller:** Ayarlar, Rehber, Hatalar ve Alıştırmalar
  panellerinin başlığı artık altındaki yazılarla aynı hizada başlıyor.
- **Rehber'de bölünmeyen kod:** Örnek koddaki uzun bir satır artık ikiye
  bölünmüyor; sığmazsa yana kaydırılarak okunuyor.
- **Başlangıç ekranında aynı hizada kartlar:** Programlarım ve Örnekler
  kartları artık aynı sütunlara diziliyor.
- **Yazarken kıpırdamayan üst çubuk:** "Kaydedildi" yazısı gelip
  gittiğinde Kod/Akış düğmesi artık yana kaymıyor.
- **Alıştırma ipuçları:** İki ipucu daha basit sözcüklerle yazıldı.
- **Daha kısa hata açıklamaları:** Hata kartındaki birkaç uzun cümle
  (fonksiyondaki değişken, bulunamayan modül, `None` dönen liste
  komutları) daha kısa cümlelere bölündü.
- **F1 listesinde daha çok komut:** Hızlı dene, alttaki kartı gizleme ve
  gösterme, Adım adım sırasında İz tablosu artık F1 ile klavyeden de
  açılır.
- **Simgeli düğmelerin adı:** Yan panelin ve hata kartının × düğmesinin
  üstüne gelince ne yaptığı yazar; hata kartının × düğmesi de büyüdü.
- **Hızlı dene ve İz tablosu için daha çok yer:** Bu ikisi açıkken alttaki
  kart biraz daha uzun; küçük ekranlarda daha çok satır görünür.

## 0.1.7 (2026-12-17)

- **Kodevi programları (.kdv):** Yeni programlar artık `.kdv` dosyası
  olarak kaydedilir. İçinde yalnızca senin Python kodun vardır; Çalıştır,
  Adım adım, hata kartları ve Son çalışan sürüme dön eskisi gibi çalışır.
  Farklı kaydet `.kdv` ya da `.py` seçtirir, komut listesindeki "Python
  dosyası olarak kaydet (.py)" kodunu başka bir programda açmak için `.py`
  olarak kaydeder. Açtığın bir `.py` dosyası yine `.py` olarak kaydedilir.
- **Çift tıklayınca Kodevi'de açılır:** Kodevi kurulunca `.kdv` dosyaları
  Kodevi simgesiyle görünür ve çift tıklayınca Kodevi'de açılır. Açmak
  programı çalıştırmaz. Bu yalnızca senin Windows kullanıcın için geçerlidir
  ve yönetici izni istemez.

- **Kodevi kendisi kaydeder:** Programların Belgeler içindeki Kodevi
  klasöründe "Programım 1", "Programım 2" diye saklanır ve sen yazarken
  kendiliğinden kaydedilir. Kaydet'e basmayı unutmak artık bir şey
  kaybettirmez; Ctrl+S yine hemen kaydeder. Kapatırken de soru sorulmaz.

- **Daha sade bir ekran:** Üstte tek bir çubuk var: programının adı
  (tıklayıp değiştirebilirsin), Akış diyagramı ya da Kod seçimi, Adım adım
  ve büyük Çalıştır düğmesi. Geri kalan her şey ☰ menüsünde. Soldaki
  simgeler, dosya ağacı, arama paneli, sekmeler ve alttaki durum çubuğu
  kaldırıldı; aynı anda tek bir program açık olur. Ctrl+F ile arama
  duruyor.

- **Başlangıç:** Kodevi'nin ana sayfası yenilendi. Yeni program düğmesi,
  küçük akış resimleriyle Programlarım, Örnekler ve Alıştırmalar burada.
  Bir programın adını kalem simgesiyle değiştirebilir, çöp kutusuyla
  silebilirsin; silmeden önce Kodevi sorar.

- **Adım adım tek kartta:** Adım adım çalışırken değişkenler artık
  yandaki kartta, hem akış diyagramında hem kodda. Türleri de Türkçe
  yazıyor ("tam sayı", "yazı", "liste"). İz tablosunu kartın içindeki
  "Tabloyu göster" açar.

- **Daha sakin akış diyagramı:** Diyagramın üstündeki düğme çubuğu
  kalktı. Yakınlaştırmak için fare tekerleğini çevir ya da sağ alttaki
  küçük kutuyu kullan. Şekillerde Türkçe mi Python mu yazacağını artık
  Ayarlar'dan seçersin; diyagramı kaydetmek ☰ menüsünde. Fonksiyonların
  varsa üstte yalnızca onları seçtiğin ince bir sıra görünür.

- **Kısa Ayarlar:** Ayarlar artık tek sayfa: tema, yazı boyutu, akış
  diyagramındaki sözler, kodun yanındaki küçük akış resmi, güncellemeler.
  Küçük akış resmi kod görünümünde artık kapalı başlar; istersen
  Ayarlar'dan açarsın. Eski ayarların korunur.

- **Program bitti satırı:** Program bitince çıktının altında sakin bir
  "Program bitti." satırı çıkar; durdurulunca "Program durduruldu." yazar.
- **Büyük cevap kutusu:** Program bir şey sorduğunda cevap kutusu sorunun
  hemen altında, büyük ve renkli çerçeveli olarak çıkar. Yazıp Enter'a ya
  da yanındaki Gönder düğmesine basabilirsin.
- **İlk adımı ekle:** Boş bir akış programında Başla ile Bitir'in altında
  büyük bir "+ İlk adımı ekle" düğmesi var; küçük "+" işaretini aramana
  gerek yok.
- **Çıktıda İngilizce hata yazısı yok:** Program bir hatayla durunca
  çıktıda kırmızı İngilizce yazı yerine hatanın Türkçe başlığı ve satırı
  görünür; tıklayınca hata kartı açılır. Python'un kendi yazısı kartta
  "Ham Python çıktısı"nda durur.
- **Belgeler kaybolursa:** Kodevi açıkken Belgeler'deki Kodevi klasörü
  silinir ya da Belgeler taşınırsa programların kaybolmaz: klasör yeniden
  açılır ya da programlar Kodevi'nin kendi klasöründe saklanır.
- **Küçük ekranlarda daha çok yer:** 1366×768 ekranda, %125 ölçekte de
  Başlangıç'taki bütün başlıklar ve Ayarlar kaydırmadan görünür. Çıktı
  kartı ekranın yarısını değil, aşağıdaki küçük bir kısmını kaplar.
- **Yakınlaştırma düğmeleri yana geçti:** Akış diyagramındaki Geri al,
  +, − ve Sığdır artık diyagramın sağ kenarında ince bir sütunda; hiçbir
  adımın üstünü kapatmaz.
- **Daha sakin alıştırma kartı:** Kontrol et ve İpucu düğmeleri büyüdü ve
  çerçeveli oldu; ekranda tek dolu düğme üstteki Çalıştır.
- **Akış diyagramında tek dolu düğme:** Yan karttaki Ekle, Değiştir,
  Kaydet ve Sonraki adım çerçeveli oldu ve büyüdü; ekranda tek dolu düğme
  üstteki Çalıştır.
- **Daha kısa Ayarlar:** "Kodevi'yi kaldır…" güncelleme düğmesinin altında
  sade bir düğme oldu; Ayarlar %125 ölçekte de kaydırmadan sığar.
- **Alıştırma örnekleri tek tabloda:** Girdi ve Çıktı bir kez yazılır,
  her örnek bir satırdır.
- **Açılan kutulardaki düğmeler daha büyük:** Kaydetme ve silme soruları,
  kurtarma kutusu, tanıtım, Kodevi hakkında ve hata kartındaki düğmeler
  artık diğer düğmeler gibi rahat basılır büyüklükte.
- **Hata kartının düğmeleri hep görünür:** Ekran küçükken bile Düzelt,
  Satıra git ve Raporu kopyala kaydırmadan görünür; uzun açıklama kendi
  içinde kayar.
- **Alıştırma sonucu hemen görünür:** Kontrol et'e basınca sonuç
  düğmelerin hemen altında çıkar, kaydırmaya gerek kalmaz.
- **Bul çubuğu ve küçük düğmeler daha rahat:** Bul ve değiştir, Satıra
  git, Hızlı dene, İz tablosu, Rehber'deki "Örneği kopyala" ile ilgili
  kelimeler ve kod önizlemesinin × düğmesi artık diğer düğmeler gibi
  rahat basılır büyüklükte.
- **Ödev paketi kaldırıldı:** Ödev paketi kaldırıldı; Kodevi öğrenciler
  için sade kalıyor.
- **Kontrol et ve Hızlı dene daha güvenli:** Alıştırma kontrolünde ve
  Hızlı dene'de program artık dosya yazamaz ya da silemez, başka bir
  program çalıştıramaz ve internete bağlanamaz. Alıştırmalar yalnızca
  `input()` ve `print()` kullandığı için bir fark görmezsin. Çalıştır (F5)
  ile çalışan programlar eskisi gibi dosya yazabilir.

- **Bir dosyayla başlatma:** `kodevi dosya.py` Kodevi'yi o dosya açık
  olarak başlatır. Dosya
  yalnızca açılır, sen basmadan hiçbir şey çalışmaz.

- **Hata Defteri'nde doğru gün:** Gece yarısından sonra yapılan bir hata
  artık "dün" değil "bugün" sayılır; Kodevi bilgisayarın kendi saatini
  kullanır.

- **`else` üstündeki açıklamalar:** `else:` satırının üstüne ya da yanına
  yazdığın yorum artık kaybolmaz; akış diyagramında o dalın ilk adımının
  yanında görünür. `elif` üstündeki yorum eskisi gibi o sorunun yanındadır.

- **Döngüden çık ve Döngünün başına dön çizgileri:** Bu adımların
  çizgisi yolunda bir kutu ya da not varsa artık onun içinden geçmez,
  altından dolaşır.

- **Geniş ve uzun diyagramlar PDF'te:** Dik bir sayfaya ancak çok
  küçülterek sığan geniş bir diyagram, uzunsa artık yan çevrilmiş birkaç
  sayfaya bölünür, böylece yazılar okunur kalır.

## 0.1.6 (2026-12-16)

- **Ödev paketi:** Öğretmenin gönderdiği `.kodevi-odev` dosyasını Dosya aç
  ile ya da Kodevi'nin üstüne sürükleyerek açınca görev Alıştırmalar
  panelinde, cevabın yandaki yeni dosyada açılır; varsa son tarih de
  görünür. Bitirince "Teslim dosyası oluştur" kodunu ve son Kontrol et
  sonucunu öğretmenine göndereceğin tek bir dosyaya kaydeder. İstersen
  adını, sınıfını ve numaranı yazarsın; bunlar bilgisayara kaydedilmez.
- **Öğretmenler için:** Komut listesinde (F1) "Ödev paketi oluştur" bir
  alıştırmadan paket hazırlar; "Teslimleri kontrol et" bir klasördeki
  teslim dosyalarını listeler ve yalnızca öğretmen basınca, sırayla
  kontrol eder. Ayrıntılar proje sayfasındaki öğretmen rehberinde.

## 0.1.5 (2026-12-16)

- **Alıştırmalar:** Soldaki yeni Alıştırmalar düğmesi (ya da Ctrl+Shift+L)
  10 küçük alıştırma açar. Görev panelde durur, cevap yandaki yeni dosyaya
  yazılır. "Kontrol et" cevabı örneklerle ve gizli kontrollerle sınar,
  geçmeyen durumu nazikçe açıklar; "İpucu" adım adım yardım eder. "Akış
  diyagramıyla çöz" ile açınca kod gizli kalır; "Koda uygula" diyagramın
  yazdığı Python kodunu gösterir ve çalıştırır. Hangi alıştırmaların
  bittiği yalnızca bu bilgisayarda saklanır.
- **Adım adım çalıştır (F10):** Programın her satırdan önce durur, akış
  diyagramında sıradaki şekil yeşil yanar ve yanda o anki değişkenleri
  görürsün. F10 bir adım daha, F5 sonuna kadar, Shift+F5 durdurur.
  Fonksiyonun içine girince onun diyagramı açılır. Alt paneldeki "İz
  tablosu" her adımı bir satır olarak gösterir; "Kopyala" ile tablo bir
  hesap tablosuna yapıştırılabilir.
- **Akış diyagramını ödevin için kaydet:** Araç çubuğundaki "Dışa aktar"
  düğmesiyle resim (PNG), yazdırmaya hazır A4 (PDF) ya da her boyutta
  keskin bir çizim (SVG) olarak. İstersen üstüne başlık, adın, sınıfın,
  numaran ve tarih yazılır; adın hiçbir yere kaydedilmez. Resimde "Büyük
  (afiş için)" boyut ve saydam arka plan seçilebilir. Uzun bir diyagram
  PDF'te birkaç sayfaya bölünür ve numaralı bağlantı daireleriyle devam
  eder. "Kopyala" diyagramı panoya kopyalar; Word'e ya da Docs'a Ctrl+V ile
  yapıştırabilirsin.
- **Hata Yardımcısı yazım hatalarını da anlatıyor:** Unutulan `:`,
  kapanmayan parantez ya da tırnak, koşulda tek `=`, `else if`, Word'den
  gelen kıvrık tırnaklar, `eğer` gibi Türkçe kelimeler, `&&` ve `++` gibi
  başka dillerin işaretleri ve girinti hataları için ayrı kartlar var.
  Kesin düzeltmesi olan hatalarda **Düzelt** düğmesi önce satırın şimdiki
  ve düzeltilmiş hâlini gösterir; Ctrl+Z tek seferde geri alır. Önceden
  sessizce duran girinti hataları artık kart gösterir.
- **Hata Defteri:** Hatalar panelinde, bu bilgisayarda karşılaştığın hata
  türleri kaç kez ve en son ne zaman görüldükleriyle listelenir. Birine
  tıklayınca nedenini, ne yapabileceğini ve küçük bir örneği gösterir. Bir
  hatayla ilk kez karşılaştığında kart bunun normal olduğunu söyler. Defter
  hiçbir yere gönderilmez; "Defteri temizle" ile silinebilir.
- **Akış diyagramı hataları önceden fark eder:** Hiç bitmeyecek bir döngü
  (örneğin `i ← i + 1` unutulduysa) ya da hiç gelinmeyen bir adım varsa
  şeklin köşesinde sarı bir **?** çıkar; yandaki kart ne olduğunu ve nasıl
  düzelteceğini anlatır.
- **Hazır kalıplar:** Oklardaki "+" işaretinde küçük hazır programlar da
  var (tek mi çift mi, 1'den n'e toplam, en büyüğü bul...). Önce hangi
  adımların ekleneceğini görürsün; Geri al hepsini birden geri alır.
- **Kodun yanında akış önizlemesi:** Kod görünümünde sağda küçük bir akış
  diyagramı var. İmlecin bulunduğu adım çerçeveli görünür; bir şekle
  tıklayınca imleç o satıra gider. × düğmesiyle ya da komut listesinden
  (F1) gizlenebilir.
- **Açıklama notları:** Koddaki `# yorum` satırları akış diyagramında kendi
  adımlarının yanında not olarak görünür ve dışa aktarılan dosyalarda da
  yer alır. Dosyanın başındaki yorum "Başla"nın yanına gelir.
- **Son çalışan sürüme dön:** Kaydedilmiş bir dosyayı her çalıştırdığında
  Kodevi son 20 hâlini bu bilgisayarda saklar ve hatasız çalışanları
  işaretler. Bir şeyleri bozduysan Çıktı panelinden ya da komut listesinden
  en son çalışan hâline dönebilirsin. Önce neyin değişeceğini görürsün;
  Ctrl+Z tek seferde geri alır.
- **Python Rehberi:** Soldaki Rehber düğmesi (ya da Ctrl+Shift+R) 112
  Python kelimesini, fonksiyonunu ve modülünü Türkçe anlatır. İnternet
  gerekmez; her maddede kısa bir örnek ve çıktısı var. Kodda bir ismin
  üzerinde fareyi biraz bekletince kısa bir kart çıkar.
- **Hızlı dene:** Alt paneldeki "Hızlı dene" sekmesinde tek satır Python
  yazıp Enter'a basınca sonucu hemen görürsün: `2 + 3 * 4` ya da
  `len("Kodevi")` gibi. Son 20 satır listede kalır; birine tıklayınca
  kutuya geri gelir.
- **Sunum modu:** F11'e basınca yalnızca kod ve çıktı kalır, ikisi de
  büyür; projeksiyonda arka sıralardan okunur. F11 ya da Esc ile çıkılır.
- **Kodu resim olarak kaydet:** Komut listesinde (F1) "Kodu resim olarak
  kaydet" ve "Kodu resim olarak kopyala" var. Renkli, satır numaralı bir
  PNG yapar; bir yer seçtiysen yalnızca o satırları alır.
- **Hoş geldin sayfası:** Kodevi ilk açıldığında 3 adımlık kısa bir
  tanıtım gösterir ("Geç" ile kapatılır, F1'den yeniden açılır). Her
  örneğin yanında akış diyagramının küçük bir resmi var. İki yeni örnek:
  "Renkli yıldız" turtle ile çizer, "Tıklama sayacı" tkinter ile düğmeli
  bir pencere açar.
- **Kodevi hakkında:** Ayarlar'ın en altında. Sürümü, lisansı, kaynak
  kodunun adresini ve Kodevi'de kullanılan açık kaynak çalışmaları
  gösterir. "Lisans metinlerini aç" bu çalışmaların lisanslarını
  tarayıcıda açar; sayfa Kodevi'nin klasöründe durur, internete bağlanmaz.
- **Daha rahat kullanım:** Sorularda Enter vurgulu düğmeye basar; akış
  formlarında Tab ve Shift+Tab alanlar arasında gezer; komut listesine (F1)
  yeni komutlar eklendi. Büyük dosyalarda yazarken gecikme azaldı. Ekran
  düzeni toparlandı ve akış diyagramındaki yazılar daha okunur.

## 0.1.4 (2026-12-14)

- **Akış diyagramı artık Kodevi'nin ana ekranı.** Her dosyanın iki görünümü
  var: Akış diyagramı (açılışta bu) ve Kod. Üstteki düğmeyle ya da
  Ctrl+Shift+A ile geçersin; nerede kaldıysan orada devam edersin.
- Akış diyagramı kodundan kendiliğinden çizilir ve ders kitabındaki gibi
  Türkçe yazılır: "Oku: sayi (tam sayı)", "Yaz: …", "toplam ← 0",
  "i = 1 … n", "sayi > 0 ?". İstersen Python yazısıyla da gösterilir.
- Diyagramdan program yazabilirsin: oklardaki "+" işaretine tıkla, Girdi,
  Çıktı, İşlem, Karar ya da Döngü seç, kutuları doldur. Kodevi Python
  kodunu senin yerine yazar ve önce sana gösterir. Bir şekle tıklayınca onu
  değiştirebilir ya da silebilirsin; Ctrl+Z her adımı geri alır.
- Fonksiyonların kendi diyagramları var; çağrıldıkları yerdeki Alt program
  şekline çift tıklayınca açılır. Kodda bir yazım hatası varsa diyagram son
  doğru hâlini gösterir ve hatalı satıra götüren bir düğme çıkar. Program
  bir hatayla durursa durduğu şekil işaretlenir.
- Hata Yardımcısı: programın bir hatayla durunca, hatalı satırın altında
  Türkçe bir kart açılır. Kart ne olduğunu, neden olduğunu ve ne yapman
  gerektiğini söyler; hatalı parçanın altını çizer ve o andaki
  değişkenlerin değerlerini gösterir. "Satıra git" imleci hataya götürür,
  "Raporu kopyala" kartı öğretmenine gönderebileceğin bir metin olarak
  kopyalar, "Ham Python çıktısı" Python'un kendi mesajını gösterir. Esc
  kartı kapatır.
- Yaygın hataların çoğu için özel açıklamalar var: yanlış yazılmış adlar
  ("Bunu mu demek istedin: `toplam`?"), Türkçe yazılan Python kelimeleri
  (`yazdır`), metin ile sayıyı toplamak, `float("3,5")`, boş liste, listenin
  dışına çıkmak, sıfıra bölmek, `.txt.txt` olan dosyalar, `random.py` gibi
  Python'un modülünü gölgeleyen dosyalar ve daha fazlası. Özel bir
  açıklaması olmayan hatalar için de hatanın türünü anlatan bir kart çıkar.
- Hatalar sekmesi son hatayı, Değişkenler sekmesi hata anındaki bütün
  değişkenleri gösterir.

## 0.1.3 (2026-12-12)

- Yeni, Kodevi'ye özgü görünüm: soldaki menüde her simgenin altında adı
  yazıyor; üstte açık dosyalar ve her zaman aynı yerde duran "Kaydet" ile
  "Çalıştır" düğmeleri var; kod ve çıktı yuvarlak köşeli kartlarda.
- Kod çalıştırma: Çalıştır (F5) programı çalıştırır, Durdur (Shift+F5)
  durdurur. Program `input()` ile bir şey sorduğunda cevabını Çıktı
  panelinin altındaki satıra yazarsın. Çıktı anında gelir; program bitince
  ne kadar sürdüğü ya da hatayla bittiği yazar. Kaydedilmemiş dosyalar ve
  örnekler de çalıştırılabilir.
- Durdur, programın açtığı başka programları da kapatır. Çok fazla bellek
  kullanan (1 GB'tan fazla) bir program bilgisayarı kilitlemeden durdurulur.
- Bir program uzun süre hiçbir şey yazmadan çalışırsa Kodevi sonsuz
  döngüde olabileceğini söyler ve Durdur düğmesini gösterir.
- Dosya silen ya da başka bir komut çalıştıran kod (`os.remove`,
  `shutil.rmtree`, `os.system`, `subprocess`…) çalışmadan önce, hangi
  satırda olduğunu gösteren bir İpucu çıkar. "Yine de çalıştır" ile
  çalıştırabilirsin; Ayarlar'dan kapatılabilir.
- Kodevi'yi kaldırmak artık kolay: Başlat menüsünde "Kodevi'yi kaldır"
  kısayolu ve Ayarlar'da "Kodevi'yi kaldır" düğmesi var. Kaydettiğin kod
  dosyaları silinmez.
- Kodevi kendi Python'unu (3.15) getiriyor: okul bilgisayarına Python
  kurmak gerekmez. `turtle` ve `tkinter` de çalışır.

## 0.1.2 (2026-12-12)

- Gerçek kod editörü: yazma, seçme, çoklu imleç (Alt+tık, Ctrl+D), geri al ve
  yinele (kelime kelime), kes, kopyala, yapıştır.
- Python'a uygun yazma: `:` sonrası otomatik girinti, `return` sonrası bir
  seviye geri, akıllı Backspace, parantez ve tırnakların kendiliğinden
  kapanması.
- Satır komutları: Alt+↑/↓ taşı, Shift+Alt+↑/↓ çoğalt, Ctrl+Shift+K sil,
  Ctrl+/ (Türkçe klavyede Ctrl+Shift+7) yorum satırı yap.
- Dosya aç (Ctrl+O, ya da pencereye sürükle bırak), kaydet (Ctrl+S), farklı
  kaydet (Ctrl+Shift+S), yeni dosya (Ctrl+N). Eski Türkçe Windows dosyaları
  (Windows-1254), UTF-8 ve UTF-16 doğru açılır; satır sonları korunur.
  Kayıt, elektrik kesilse bile dosyayı yarım bırakmayacak şekilde yapılır.
- Kaydedilmemiş bir dosya kapatılırken Kaydet / Kaydetme / İptal sorulur.
- Dosyada bul (Ctrl+F) ve değiştir (Ctrl+H): büyük/küçük harf, tam kelime ve
  düzenli ifade seçenekleri; F3 / Shift+F3 ile sonraki ve önceki sonuç. Arama
  Türkçe harfleri tanır: "sayi" yazınca "SAYI" ve "sayı" da bulunur.
- Satıra git (Ctrl+G).
- Kaydedilmemiş çalışma kaybolmaz: Kodevi birkaç saniyede bir kurtarma
  kopyası tutar. Elektrik kesilir ya da bilgisayar kapanırsa bir sonraki
  açılışta "Geri getir" diye sorar.
- Kodevi açık dosyaları, seçtiğin temayı ve kod boyutunu hatırlar; bir
  sonraki açılışta kaldığın yerden devam edersin.
- Hoş geldin sekmesinde "Son açılanlar" listesi: bir tıkla aç.
- Klasör aç (Ctrl+Shift+O ya da klasörü pencereye sürükle): klasördeki
  dosyalar Dosyalar panelinde ağaç olarak görünür, bir tıkla açılır. Açtığın
  klasör bir sonraki açılışta da açık olur.
- Başka bir programda değişen dosyalar fark edilir: değiştirmediysen yeni
  hâli açılır, değiştirdiysen hangisinin kalacağı sorulur. Silinen dosya
  için uyarı çıkar.
- 10 MB'tan büyük dosyalar artık sorularak açılabilir (en çok 64 MB).
- Komut listesi (Ctrl+Shift+P ya da F1): her komut kısayoluyla birlikte
  listelenir; yazarak ara, Enter ile çalıştır. Kısayolları öğrenmek için de
  kullanılabilir.
- Ayarlar'da "Yazarken" bölümü: Tab tuşu 4 boşluk, 2 boşluk ya da sekme
  eklesin; parantez ve tırnakların kendiliğinden kapanması açılıp
  kapatılabilir.
- Büyük dosyalarda yazmak çok daha hızlı: renklendirme yalnızca değişen
  satırlar için yeniden yapılıyor.
- Örnek programlar artık değiştirilip denenebilir.
- Alt çubukta gerçek satır, sütun, kodlama ve satır sonu bilgisi.

## 0.1.1 (2026-12-10)

- Hoş geldin sayfası yeniden düzenlendi: ortalanmış, eşit sütunlu, simetrik
  bir yerleşim; pencere daraldıkça 3, 2 ya da 1 sütuna iner.
- Sekme adları, alt çubuktaki düğmeler ve güncelleme düğmesi dikeyde tam
  ortalandı.
- Sol çubukta logonun üstündeki ve ayarlar düğmesinin altındaki boşluklar
  eşitlendi.
- Arama sonuçları arama kutusuyla aynı hizada; uzun satırlar panelin
  kenarında kesilmek yerine "…" ile biter.
- Tema seçimi Ayarlar'da ve hoş geldin sayfasında daha sade bir listeye dönüştü.
- Yol haritasında "Kurulum ve güncelleme" tamamlandı olarak gösteriliyor.
- Sürüm sayfasında yalnızca `Kodevi-win-Setup.exe` ve `Kodevi-win-Portable.zip`
  var; güncelleme dosyaları ayrı bir "Güncelleme kanalı"na taşındı.
  **0.1.0 kuruluysa** bu sürümü bir kez Setup.exe ile kur; sonrakiler
  kendiliğinden gelir.

## 0.1.0 (2026-12-10)

- Kodevi'nin temeli: üç tema (Gece, Gündüz, Yüksek Kontrast), Türkçe metin
  sistemi, Türkçe büyük/küçük harf ve sıralama kuralları.
- Çalışma alanı: etkinlik çubuğu, dosya paneli, arama, ayarlar, sekmeler, alt
  panel ve durum çubuğu.
- Altı örnek program, renklendirilmiş kodla incelenebilir.
- Örneklerde Türkçe uyumlu arama (`İ` ile `i` eşleşir).
- Kod yazı boyutu ayarı ve klavye kısayolları.
- Yönetici izni gerektirmeyen Windows kurulum dosyası.
- Kendiliğinden güncelleme: yeni sürüm arka planda iner, açılışta "Yeni
  sürüm hazır" kartı ve alt çubukta "Güncelleme hazır" düğmesi görünür;
  Kodevi kapatılınca sessizce uygulanır.
