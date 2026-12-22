# 0.1.5'ten önce elle deneme listesi

Bu liste, Kodevi 0.1.5 yayımlanmadan önce gerçek bir Windows bilgisayarda
elle denemek içindir. Her satırda neyi yapacağın ve neye bakacağın yazıyor.
Mümkünse eski ya da yavaş bir okul bilgisayarı da kullan.

Kurulum dosyası için GitHub'da ana dalın son "CI" çalışmasını aç;
"Installer and auto-update, end to end (Windows)" işinin ürettiği dosyalar
orada. Bir adım tutmazsa satırın yanına ne gördüğünü yaz.

## Kurulum ve ilk açılış

- [ ] Kurulum dosyasını yönetici olmayan bir hesapla çalıştır: yönetici izni istemeden kurulmalı.
- [ ] Başlat menüsünde "Kodevi" ve "Kodevi'yi kaldır" görünmeli.
- [ ] Kodevi'yi ilk kez aç: üç adımlık tanıtım çıkmalı; İleri, Geri ve Geç çalışmalı. Yazılarda kısayol tuşu ya da artık olmayan bir yer (Dosyalar paneli) geçmemeli.
- [ ] Kodevi'yi kapatıp yeniden aç: tanıtım bir daha çıkmamalı.
- [ ] Açılış iki saniyeden kısa sürmeli; yazılar ve Türkçe harfler (ğ, ş, ı, İ) düzgün görünmeli. Bilgisayar yeni açıldıysa ilk açılış birkaç saniye sürebilir (Kodevi bilgisayardaki yazı tiplerini okur); ikinci açılış kısa olmalı. İki süreyi de not al.
- [ ] Kodevi açıkken Görev Yöneticisi'ni aç ve Kodevi'nin Bellek sayısını not al. Ekran kartı olmayan bulut bilgisayarda 100 MB kadardı; okul bilgisayarındaki sayı bunu karşılaştırmaya yarar.
- [ ] Kodevi'yi bir kez açıp 10 saniye beklet, kapat. Kodevi'nin klasöründeki (`%LOCALAPPDATA%\Kodevi`) `cizim.txt` ekran kartı olan bir bilgisayarda `kart` demeli. Ekran kartı olmayan bir bilgisayarda `yalniz-yazilim` der; o zaman ikinci açılışta Görev Yöneticisi'ndeki bellek 30 MB kadar olmalı.
- [ ] Ekran ölçeğini %125 ve %150 yapıp Kodevi'yi aç: yazılar keskin, düğmeler taşmamış olmalı.

## Akış diyagramı ve kod

- [ ] Kod modunda Türkçe Q klavyeyle yaz: ğ ü ş ı ö ç İ Ğ Ü Ş Ö Ç ve AltGr ile @ ~ ₺. Kaydet, kapat, yeniden aç: harflerin hepsi aynı kalmalı.
- [ ] Üstteki Akış diyagramı / Kod düğmeleri ve Ctrl+Shift+A ile geç: ikisi aynı programı göstermeli, imleç yerinde kalmalı.
- [ ] Yeni bir boş akış programı aç: Başla → Bitir'in altında büyük bir "+ İlk adımı ekle" düğmesi olmalı. Basınca adım seçme kartı açılmalı; ilk adım eklenince düğme kaybolmalı.
- [ ] Bir oktaki "+" ile Girdi, Çıktı, İşlem, Karar ve Döngü ekle: Kod modunda doğru satırlar çıkmalı.
- [ ] Bir "+" ile bir Hazır kalıp ekle: tamamı tek seferde gelmeli, Ctrl+Z ile tek adımda geri gitmeli.
- [ ] Kod modunda kodun yanında küçük akış resmi olmamalı. Ayarlar → "Kodun yanında küçük akış resmini göster"i aç: resim imleçle birlikte değişmeli, bir şekle tıklayınca imleç o satıra gitmeli.
- [ ] Küçük akış resmini × ile kapat; Kodevi'yi yeniden açınca kapalı kalmalı. Ayarlar'dan açıp Kodevi'yi yeniden aç: açık kalmalı.
- [ ] Eski bir Kodevi'de (0.1.6) ayar değiştirmiş bir bilgisayarda yeni sürümü aç: tema, yazı boyutu ve akış sözleri aynı kalmalı, hiçbir hata çıkmamalı.

## Üst çubuk ve ☰ menüsü

- [ ] Üst çubukta yalnızca logo, programın adı, Akış diyagramı / Kod, Adım adım, Çalıştır ve ☰ olmalı; Çalıştır tek renkli büyük düğme olmalı.
- [ ] Programın adına tıkla, yeni bir ad yaz, Enter: dosyanın adı Belgeler\Kodevi içinde de değişmeli. Aynı adda bir program varsa not çıkmalı.
- [ ] ☰'ye bas: menü açılmalı; dışına tıklayınca ya da Esc ile kapanmalı. Her öğe doğru şeyi açmalı.
- [ ] Bir program açıkken Yeni program ya da Aç: önceki program kaydedilip kapanmalı, sekme çıkmamalı.
- [ ] Kodevi'yi kapatıp aç: en son açık olan program yeniden açılmalı.
- [ ] Ekran ölçeği %100 ve %125, 1366×768: üst çubukta hiçbir şey taşmamalı ya da üst üste binmemeli.

## Başlangıç

- [ ] Logoya bas: Başlangıç açılmalı; Programlarım'da kaydettiğin programlar en yenisi başta, küçük akış resimleriyle görünmeli.
- [ ] Hiç programı olmayan yeni bir Windows kullanıcısıyla Kodevi'yi aç: "Merhaba!" altında örneklerle başlaman söylenmeli, Programlarım'da ilk açılacak örnek yazmalı; örnek kartlarının altında ne öğrettikleri yazmalı.
- [ ] Bir programın kalemine bas, yeni ad yaz, Enter: Belgeler\Kodevi içindeki dosyanın adı da değişmeli.
- [ ] Bir programın çöp kutusuna bas: önce soru çıkmalı; Vazgeç programı bırakmalı, Sil listeden kaldırmalı.
- [ ] Alıştırmalar kartı alıştırma listesini, Hatalarım kartı Hata Defteri'ni açmalı.
- [ ] Ekranı 1366×768 ve Windows'ta Ölçek %125 yap: Başlangıç'ta Programlarım, Alıştırmalar ve Örnekler başlıkları kaydırmadan görünmeli.

## Kodevi programları (.kdv)

- [ ] Yeni bir program yaz, sonra ☰ → Farklı kaydet: kaydetme penceresi "Kodevi programları" türüyle ve `.kdv` adıyla açılmalı. Kaydedilen dosya Not Defteri'nde düz Python olarak görünmeli.
- [ ] Bu `.kdv` dosyasında Çalıştır, Adım adım ve bir hata kartı dene: hepsi `.py` dosyasındaki gibi çalışmalı, hata kartı doğru satırı göstermeli.
- [ ] ☰ → "Python dosyası olarak kaydet (.py)": pencere "Python dosyaları" türüyle ve `.py` adıyla açılmalı.
- [ ] Bir `.py` dosyası aç, değiştir, Ctrl+S: dosya yine `.py` olarak kaydedilmeli, yeni bir `.kdv` oluşmamalı.
- [ ] Kurulumdan sonra Gezgin'de bir `.kdv` dosyası Kodevi simgesiyle ve "Kodevi programı" türüyle görünmeli; çift tıklayınca Kodevi'de açılmalı ve hiçbir şey kendiliğinden çalışmamalı.
- [ ] Kodevi'yi kaldır: `.kdv` dosyaları artık Kodevi simgesiyle görünmemeli.

## Kendiliğinden kaydetme

- [ ] İlk açılışta Belgeler içinde Kodevi klasörü oluşuyor; yeni program
      "Programım 1" adını alıyor ve bir şey yazınca oraya kaydediliyor.
- [ ] Yazmayı bırakınca bir iki saniye içinde dosya güncelleniyor; Kodevi'yi
      kapatınca soru sorulmuyor ve son satır da kaydedilmiş oluyor.
- [ ] Belgeler OneDrive'a taşınmışsa Kodevi klasörü oraya açılıyor.
- [ ] Belgeler'e yazılamıyorsa bir kez not çıkıyor ve programlar yine
      saklanıyor.
- [ ] Kodevi açıkken Belgeler\Kodevi klasörünü sil, sonra yeni bir
      program yaz: klasör yeniden oluşmalı ve program oraya kaydedilmeli.
- [ ] Kodevi açıkken Belgeler'in yerini değiştir (ya da USB'deki Belgeler'i
      çıkar), sonra yeni bir program yaz: bir kez not çıkmalı ve program
      Kodevi'nin kendi klasörüne kaydedilmeli; Başlangıç onu göstermeli.

## Çalıştırma ve adım adım

- [ ] Örneklerden "1'den n'ye toplam"ı F5 ile çalıştır, bir sayı gir: sonuç Çıktı'da görünmeli, kısa bir başarı mesajı çıkmalı.
- [ ] Aynı örneği F10 ile adım adım çalıştır: sıradaki şekil yanmalı, yandaki karttaki değişkenler güncellenmeli ve türleri Türkçe yazmalı ("tam sayı", "yazı").
- [ ] Kod görünümünde Adım adım'a bas: kart kodun yanında açılmalı, imleç çalışan satıra gitmeli, alttaki kart açılmamalı.
- [ ] not-hesaplama.py örneğini Adım adım çalıştır, ikinci nota "doksan" yaz: kart kırmızı "Program hata ile durdu" olarak kalmalı ve sinav1 = 85.0 görünmeli; "Hatayı açıkla" hata kartını açmalı, Kapat kartı kapatmalı.
- [ ] Aynısını yap ama ilk adımda Sonuna kadar'a bas, sonra "doksan" yaz: kırmızı kart yine açılmalı, 4. satırı ve sinav1 = 85.0'ı göstermeli.
- [ ] Tek mi, çift mi? alıştırmasında `int(input())` yerine `int("dört")` yaz ve Kontrol et'e bas: mesaj Türkçe olmalı ("tam sayıya çevrilemez"), İngilizce hata adı görünmemeli.
- [ ] Selam ver alıştırmasında virgülü unut (`"Merhaba " + ad + "!"`) ve Kontrol et'e bas: kartın altında "İlk fark 1. satırda, “Merhaba” yazısından sonra" diye başlayan bir cümle olmalı.
- [ ] Karttaki "Tabloyu göster"e bas: İz tablosu açılmalı.
- [ ] Pencereyi küçült (1024×640 gibi) ve İz tablosu'nda satırları yukarı kaydır: sütun başlıklarının altında ince bir çizgi olmalı; yarım kalan satır başlıkların üstüne binmiş gibi görünmemeli.
- [ ] Kodevi'yi 1024×640'lık küçük bir pencerede aç ve her ekranı gez: hiçbir düğme ya da yazı kesik kalmamalı; sığmayan listeler kaydırılabilmeli.
- [ ] Örneklerden "Not hesaplama"yı çalıştır: soru Çıktı'da görününce hemen altında büyük, renkli çerçeveli bir kutu ve Gönder düğmesi olmalı. Bir sayı yazıp Gönder'e bas (sonra bir de Enter ile dene): program devam etmeli.
- [ ] "Not hesaplama"da bir nota "doksan" yaz: çıktıda İngilizce "Traceback" yazısı olmamalı, hatanın Türkçe başlığı ve satırı görünmeli. Hata kartını × ile kapat, sonra bu satıra tıkla: kart yeniden açılmalı.
- [ ] Bir program bitince çıktının altında soluk renkte "Program bitti." yazmalı; Durdur ile durdurulunca "Program durduruldu." yazmalı. Hata ile bitince bu satır olmamalı, hata kartı çıkmalı.
- [ ] `while True: pass` yaz ve çalıştır: "Uzun süredir çalışıyor" uyarısı çıkmalı, Durdur programı durdurmalı.

## Hata kartı ve Düzelt

- [ ] `if x > 5` (iki nokta olmadan) yazıp çalıştır: Türkçe hata kartı çıkmalı, ilk kez görülen hatada "İlk kez karşılaştın, normal." yazmalı.
- [ ] Karttaki Düzelt'e bas: önce/sonra görünmeli; Uygula satırı düzeltmeli, Ctrl+Z geri almalı.
- [ ] Hata kartı açıkken kodu biraz değiştir: Düzelt artık görünmemeli.
- [ ] Windows'ta Ölçek %125 yapıp "Not hesaplama"da bir nota "doksan" yaz: hata kartının düğmeleri (Satıra git, Raporu kopyala) kaydırmadan görünmeli; uzun açıklama kartın içinde kaymalı.
- [ ] `print(1 / 0)` çalıştır: kartta Düzelt olmamalı, Satıra git doğru satıra gitmeli.
- [ ] Gece 00:00 ile 03:00 arasında bir hata yap, sonra Hata Defteri'ni aç: hata "bugün" altında görünmeli, "dün" değil.

## Son çalışan sürüme dön

- [ ] Bir programın adını Türkçe harfli ve boşluklu yap (örneğin "Çarpım tablosu"), hatasız çalıştır.
- [ ] Dosyayı bozup çalıştır, sonra F1'den "Son çalışan sürüme dön"ü seç: değişen satırlar gösterilmeli, O sürüme dön eski hâli getirmeli, Ctrl+Z geri almalı.

## Yardım ve görünüm

- [ ] Kodda `print` ya da `range` üzerinde fareyi bekle: Python Rehberi kartı çıkmalı.
- [ ] Ctrl+Shift+R ile Python Rehberi'ni aç, "liste" ara: sonuçlar Türkçe olmalı.
- [ ] Ctrl+Shift+R ile Python Rehberi'ni aç ve fareye dokunmadan "range" yaz, Enter'a bas: ilk sonuç açılmalı.
- [ ] Rehber'de `eğer`, `yazdır`, `uzunluk` ve `liste ekle` ara: ilk sırada sırasıyla `if`, `print`, `len` ve `append` olmalı; `eğer` aramasında `return` çıkmamalı.
- [ ] Başlangıç ekranında bir programın adını değiştirirken yazı alanının çevresi diğer alanlar gibi renkli görünmeli.
- [ ] Ctrl+Shift+M ile açılan panelin başlığı, başlangıç ekranındaki kart gibi "Hatalarım" olmalı.
- [ ] Yeni program aç, Kod'a geç: ilk satırda soluk bir "Python kodunu buraya yaz…" yazısı olmalı ve ilk harfi yazınca kaybolmalı.
- [ ] F11 ile Sunum modunu aç ve kapat: yazılar büyümeli, projeksiyonda okunmalı.
- [ ] Ayarlar'da Gece, Gündüz ve Yüksek kontrast temalarını dene: her yazı okunur olmalı.
- [ ] Yeni bir akış diyagramında (henüz geri alınacak bir şey yokken) sağ üstteki geri al okuna bak: üç temada da görünmeli ama soluk olmalı; bir adım ekleyince parlak olmalı.
- [ ] Akış diyagramındayken komut listesini aç ve "dışa aktar" yaz: "Akış diyagramını resim ya da PDF olarak kaydet" çıkmalı, basınca kaydetme kartı açılmalı.
- [ ] ☰ menüsünü aç ve Esc'ye bas: menü kapanmalı. Akış diyagramında ☰ → Resim / PDF olarak kaydet kartını aç ve Esc'ye bas: kart kapanmalı, diyagram olduğu gibi kalmalı.
- [ ] Bir alıştırmada `for i in range(100): print(i)` yaz ve Kontrol et'e bas: Programın yazdığı kutusunda 11 satır ve "… ve 89 satır daha" görünmeli. Sonra `print("ş" * 200)` dene: satır kutunun içinde alt satıra geçmeli.
- [ ] `print("ş" * 300)` çalıştır: Çıktı'da satır panelin içinde alt satıra geçmeli. Sonra `float(input())` çalıştırıp uzun bir kelime yaz: hata kartının başlığında kelimenin başı ve "…" görünmeli, kapat (×) düğmesinin altına girmemeli.
- [ ] `print("a" * 1000000)` çalıştır: Kodevi takılmadan satırın başını ve sonunda "…" göstermeli. `while True: print("x" * 500)` çalıştırıp birkaç saniye sonra Durdur'a bas: panel akıcı kalmalı, en üstte "En eski satırlar silindi." görünmeli.
- [ ] `for i in range(20000): print("satır", i)` çalıştır: program bir saniye içinde bitmeli, panelin sonunda `satır 19999` görünmeli ve pencere bu sırada donmamalı.
- [ ] `while True: print("x")` çalıştırırken kodun içine birkaç kelime yaz: harfler gecikmeden çıkmalı. Gecikme fark ediliyorsa not et (çevrimiçi Windows makinesinde tuş başına yaklaşık 65 ms ölçüldü).
- [ ] Ayarlar tek sayfada kaydırmadan sığmalı (1366×768): Tema, Yazı boyutu, Akış diyagramındaki sözler, Kod yazarken öneri göster, Kodun yanında akış diyagramı, Güncellemeler ve kurulu Kodevi'de Kodevi'yi kaldır. Ölçek %125'te Güncellemeleri denetle düğmesine kadar her şey kaydırmadan görünmeli; Kodevi'yi kaldır için biraz kaydırmak gerekebilir.
- [ ] Yalnız klavyeyle bir kaydetme kartını doldur: Tab alanlar arasında gezmeli, Enter vurgulu düğmeye basmalı.

## Alıştırmalar

- [ ] Ctrl+Shift+L ile Alıştırmalar'ı aç, "Tek mi, çift mi?"yi seç: yeni bir dosya açılmalı, görev solda durmalı.
- [ ] Bir alıştırma açıkken ekranda yalnızca üstteki Çalıştır dolu (turuncu) olmalı; Kontrol et ve İpucu çerçeveli, rahat basılır büyüklükte olmalı.
- [ ] Bir alıştırmada örnekler tek bir küçük tabloda görünmeli: üstte Girdi ve Çıktı, her örnek bir satır.
- [ ] Yanlış bir cevapla Kontrol et'e bas: hangi örneğin geçmediği, beklenen ve gelen çıktı görünmeli. Doğru cevapla ✓ çıkmalı; Kodevi kapanıp açılınca ✓ kalmalı.
- [ ] Ölçek %125'te yanlış bir cevapla Kontrol et'e bas: sonuç Kontrol et düğmesinin hemen altında, kaydırmadan görünmeli.
- [ ] Cevaba `while True: pass` yazıp Kontrol et'e bas: birkaç saniye sonra "bitmedi" açıklaması çıkmalı, bilgisayar yavaşlamamalı.
- [ ] Bir alıştırmada "Akış diyagramıyla çöz"e bas: Kod düğmesi kod göstermemeli, yan kartta Python kodu görünmemeli. "Koda uygula"ya basınca kod açılıp çalışmalı.

## Açıklama notları

- [ ] Bir satırın sonuna `# not` yaz: akış diyagramında o adımın yanında köşeli bir parantez içinde "not" görünmeli; Ayarlar'da Türkçe ya da Python sözleri seçince kaybolmamalı.
- [ ] `# print(x)` gibi kapatılmış bir kod satırı not olarak görünmemeli.
- [ ] `elif` ve `else:` satırının hemen üstüne birer yorum yaz: `elif` yorumu o sorunun yanında, `else` yorumu o dalın ilk adımının yanında görünmeli.
- [ ] Bir döngüde yan yana bir `break` ve bir `continue` olsun (örnek: `golden/programlar/aciklama.py`): çizgileri hiçbir kutunun ya da notun içinden geçmemeli.
- [ ] Akış diyagramını PDF ve PNG olarak dışa aktar: notlar dosyada da görünmeli.

## Çok sayfalı PDF

- [ ] 40 satırlık uzun bir programı PDF olarak dışa aktar: birkaç sayfa olmalı, her sayfanın altında ve bir sonrakinin üstünde aynı numaralı daire olmalı, hiçbir şekil iki sayfaya bölünmemeli.
- [ ] PDF'i yazdır: sayfalar sırayla ve okunur büyüklükte çıkmalı; alt satırda "Sayfa 1/3" gibi sayfa numarası olmalı.
- [ ] Üç `elif`'li geniş bir `if` zincirinin altına 25 `print` satırı yaz, PDF olarak dışa aktar: sayfalar yan (yatay) olmalı ve diyagram okunacak büyüklükte görünmeli.

## Hızlı dene

- [ ] ☰ → Hızlı dene'yi aç, `2 + 3 * 4` yaz ve Enter'a bas: altında 14 görünmeli, kutu boşalmalı ve yazmaya hazır olmalı.
- [ ] Hızlı dene'de `x = 5` yaz, sonra `x * 2` yaz: hatanın altında önceki satırın hatırlanmadığını söyleyen bir not ve `x = 5; x * 2` satırı olmalı; o satıra basınca kutuya gelmeli, Enter'a basınca 10 görünmeli. `'a'.upper` ve `range(5)` yazınca da kısa bir not çıkmalı.
- [ ] `"şeker".upper()` ve `print("merhaba")` dene: Türkçe harfler doğru görünmeli.
- [ ] `int("on iki")` dene: kırmızı, Türkçe bir hata satırı görünmeli. `input()` dene: dosyada Çalıştır ile denemen söylenmeli.
- [ ] `while True: pass` dene: 3 saniye sonra durduğu söylenmeli, Kodevi donmamalı.

## Akış diyagramı ekranı

- [ ] Fonksiyonu olmayan bir program aç: diyagramın üstünde hiçbir çubuk olmamalı. Fonksiyonu olan bir örnek (faktöriyel) aç: Ana program ve fonksiyonlar üstte görünmeli.
- [ ] Fare tekerleğini çevir: diyagram imlecin olduğu yere doğru büyüyüp küçülmeli. Shift'e basılıyken tekerlek diyagramı yukarı aşağı kaydırmalı; boş yerden sürüklemek de kaydırmalı.
- [ ] Diyagramın sağ kenarındaki ince sütun: Geri al, +, −, Sığdır çalışmalı; yüzde değişmeli. Uzun bir diyagramı sağa doğru kaydır: düğmeler hiçbir adımın üstünü kapatmamalı.
- [ ] Bir şekle tıkla: yan kartta yalnızca alan(lar), Değiştir / Vazgeç ve Sil olmalı; "Python kodu" kutusu olmamalı. Basit bir şekilde "Python olarak düzenle" bağlantısı olmalı.
- [ ] Bir şekle tıkla, sonra Adım adım çalıştır: ekranda yalnızca üstteki Çalıştır dolu (turuncu) olmalı; yan karttaki Ekle, Değiştir ve Sonraki adım çerçeveli ama kolay bulunur olmalı.
- [ ] Ayarlar → Akış diyagramındaki sözler: Python seçince şekillerde Python yazmalı; Kodevi'yi kapatıp açınca seçim kalmalı.

## Dışa aktarma ve kopyalama

- [ ] ☰ → Resim / PDF olarak kaydet → Resim (Normal ve Büyük, bir kez de Saydam arka plan), PDF ve SVG kaydet: dosyalar açılmalı, Türkçe harfler doğru görünmeli.
- [ ] PDF'i yazıcıdan A4 bastır (ya da PDF'e yazdır): diyagram sayfaya sığmalı, başlık alanları doğru olmalı.
- [ ] Akış diyagramında Kopyala'ya bas, Word'e yapıştır: resim beyaz zeminli ve net görünmeli.
- [ ] F1'den "Kodu resim olarak kopyala"yı seç, Word'e yapıştır: renkler ve satır numaraları görünmeli.

## Açılan kutular

- [ ] Kaydedilmemiş bir programı kapat, bir şekli sil ve ☰ → Kodevi hakkında'yı aç: kutulardaki düğmeler diğer düğmeler kadar büyük olmalı; her kutuda yalnızca bir dolu (turuncu) düğme olmalı.

## Küçük düğmeler

- [ ] Ctrl+F ve Ctrl+H ile Bul çubuğunu aç: kutular ve düğmeler (Aa, ab, oklar, ×, Değiştir, Tümünü değiştir) rahat basılır büyüklükte olmalı; çubuk açıkken kodun ilk satırları görünmeli.
- [ ] Hızlı dene'de bir şey yaz ve Dene'ye bas; Adım adım'da İz tablosu'nu açıp Kopyala'ya bas; Rehber'de "Örneği kopyala"ya ve İlgili kelimelerden birine bas: hepsi rahat basılmalı ve çalışmalı.
- [ ] %125 ölçekte Hızlı dene'yi ve Adım adım'da İz tablosu'nu aç: birkaç satır geçmiş ya da tablo satırı görünmeli; programın ilk satırları da görünmeli.

- [ ] F1'e bas, "hızlı" yaz, Enter: Hızlı dene açılmalı. F1, "alttaki", Enter: alttaki kart gizlenmeli; bir daha: geri gelmeli. Adım adım çalışırken F1, "iz", Enter: İz tablosu açılmalı.
- [ ] F1'e bas ve sırayla `ara`, `geri`, `calistir`, `koyu` yaz: en üstte sırasıyla Dosyada bul, Geri al, Çalıştır ve Temayı değiştir olmalı.
- [ ] Yan panelin (Ayarlar, Rehber) ve hata kartının × düğmesinin üstüne gel: "Paneli kapat" ve "Kartı kapat" yazmalı.

- [ ] %125 ölçekte F1 → "Kısa tanıtım": üç adımın hepsinde yazı ve Geç, Geri, İleri / Başla düğmeleri görünmeli.

## Pencere açan örnekler

- [ ] "Renkli yıldız" (turtle) örneğini çalıştır: bir pencerede yıldız çizilmeli; pencereyi kapatınca program bitmeli.
- [ ] "Tıklama sayacı" (tkinter) örneğini çalıştır: düğme her basışta sayıyı artırmalı.

## Güncelleme ve kaldırma

- [ ] Ayarlar → Güncellemeler → Güncellemeleri denetle'ye bas: "Kodevi güncel." ya da yeni sürüm haberi çıkmalı; internet yokken kibar bir mesaj çıkmalı.
- [ ] Kurulu Kodevi'de Ayarlar'ı aç: "Kodevi'yi kaldır…" güncelleme düğmesinin altında olmalı; basınca önce soru çıkmalı, Vazgeç hiçbir şey yapmamalı.
- [ ] "Yeni sürüm hazır" notunda "Sonra"ya bas: not kapanmalı, Ayarlar'da "Yeniden başlat ve güncelle" kalmalı.
- [ ] Başlat menüsündeki "Kodevi'yi kaldır" ile kaldır: Kodevi silinmeli, Belgeler\Kodevi içindeki programların yerinde kalmalı.
- [ ] Taşınabilir (Portable.zip) sürümü bir klasöre aç ve çalıştır: kurulum istemeden açılmalı.
- [ ] Ayarlar'da + ve −'ye bas: aradaki `x = 5` hemen büyüyüp küçülmeli. Türkçe / Python'a bas: altındaki satır "Yaz: x" ile "print(x)" arasında değişmeli.
- [ ] `print(sonuc)` yazıp Çalıştır'a bas, sonra Hatalarım'ı aç: Hata Defteri'nde "Bir ad henüz tanımlanmadı" görünmeli, içinde "'…'" olmamalı.
- [ ] Faktöriyel örneğini Adım adım ile çalıştır ve birkaç kez Sonraki adım'a bas: değeri değişen değişkenin yanında "yeni değer" görünmeli, değişmeyenlerde görünmemeli.
- [ ] Bir programı çalıştırırken altta "Yazacaklarım bitti" düğmesinin üzerine gel: ne işe yaradığını söyleyen kısa bir not çıkmalı.
- [ ] Not hesaplama örneğini çalıştır ve 1. soruya cevap ver: 4. satır kodda renkli görünmeli, altta "4. satır senden bir şey yazmanı bekliyor" yazmalı. Akış diyagramına geçince aynı satırın şekli yanmalı; cevap verince ışık sonraki satıra geçmeli.
- [ ] `Print("merhaba")` yazıp Çalıştır'a bas: kartın başlığı "'Print' değil, 'print'" olmalı ve tek adımı "1. satırda 'Print' yerine 'print' yaz." demeli. `toplam = 1` ve `print(toplm)` yazınca kartta büyük harf notu olmamalı.
- [ ] `def f(a, b):` altına `return a`, sonra `f()` yazıp Çalıştır'a bas: kart "'a' ve 'b'" demeli, içinde "and" olmamalı ve adımı "4. satırda" diye başlamalı.
- [ ] Ayarlar'da şekil sözcüklerini Python yap, sonra `i = 1`, `while i <= 5:`, `    print(i)` yazıp Akış diyagramına geç: sağdaki not "örneğin “i = i + 1”" demeli, içinde "←" olmamalı.
- [ ] Akış diyagramında bir + düğmesine bas, Hazır kalıplar'dan "1'den n'ye kadar topla"yı seç: adımların altında "Ekledikten sonra değiştirmek istersen" satırı olmalı. Ekle'ye bas, söylenen değişikliği yap (ilk değer 1, + yerine *) ve 5 ile çalıştır: 120 yazmalı.
- [ ] Kodda `range` yazan bir satırda farenin kelimenin üzerinde durmasını bekle: çıkan kart "bitiş sayısı diziye dahil değildir" demeli. `append` üzerinde de "bir şey döndürmez" yazmalı.
- [ ] Alıştırmalar'dan "Selam ver"i aç: Örnekler'in altında "Girdi isterken yazdığın soru (örneğin “Adın ne?”) kontrolde sayılmaz." yazmalı. `ad = input("Adın ne? ")` ve `print("Merhaba, " + ad + "!")` yazıp Kontrol et'e bas: bütün kontroller geçmeli.
- [ ] Kodevi'yi hiç kullanılmamış bir Windows hesabında aç: Başlangıç'ta Alıştırmalar kartı "10 kısa alıştırma, kolaydan zora." ve Hatalarım kartı "Henüz bir hatan yok." demeli. Bir alıştırma çözünce kart "10 alıştırmadan 1 tanesini çözdün." olmalı.
- [ ] Ayarlar'ı aç: "Kod yazarken öneri göster" (işaretli) ve "Kodun yanında akış diyagramı" kutuları alt alta olmalı. Windows ölçeği %125 iken Kodevi'yi kaldır'a kadar her şey kaydırmadan görünmeli.
- [ ] Bir program açıkken ☰ menüsünü aç: Python Rehberi'nin altında Alıştırmalar olmalı ve basınca alıştırma kartı açılmalı. Kodevi hakkında'nın yanında "i" simgesi olmalı.
- [ ] Hızlı dene'de `x = 5` yaz ve Enter'a bas: altında "'x' yalnızca bu satırda vardı" notu ve `x = 5; x` satırı çıkmalı. O satıra basıp Enter'a basınca 5 yazmalı.
- [ ] Faktöriyel örneğini Kod görünümünde Adım adım ile başlat: sağdaki kartta "Şimdi çalışacak:" ve renkli satırın kodu yazmalı; Sonraki adım'a basınca ikisi birlikte değişmeli.
- [ ] 1'den n'ye toplam örneğini Adım adım ile başlat, birkaç adım ilerle ve Tabloyu göster'e bas: tablonun üstünde "o satır çalışmadan hemen önceki değerleri gösterir" yazmalı.
- [ ] Bir programı hatasız çalıştır, sonra bir satırı boz ve F1'den "Son çalışan sürüme dön"ü seç: pencerede "kırmızı (-) satırlar gider, yeşil (+) satırlar gelir" yazmalı.
- [ ] F1'e bas ve "çık" yaz: "Kodevi'yi kapat" çıkmalı. Kaydedilmemiş bir değişiklik varken seçince Kodevi sormalı; yoksa kapanmalı.
- [ ] Asal sayı mı? örneğinde Ctrl+H'ye bas, "sayi" ara: değiştirme satırının altında "3 sonuç farklı yazılmış (örneğin “sayı”)" yazmalı. Aa'ya basınca bu satır kaybolmalı ve sayı 8'e inmeli.
- [ ] 1'den n'ye toplam örneğinde ☰ → Resim ya da PDF olarak kaydet: Başlık kutusunda "toplam-1-n" yazmalı, sonunda ".py" olmamalı.
- [ ] Bir programda kaydetmeden bir şey yaz ve Kodevi'yi Görev Yöneticisi'nden kapat; yeniden aç: pencerede "Son hâlleri sil" düğmesi ve "dosyaların kaydedilmiş hâli kalır" cümlesi olmalı. "Sonra karar ver"e basıp Kodevi'yi yeniden açınca aynı soru gelmeli.
- [ ] Yeni bir sürüm çıktığında bir programa bir şey yaz ve hemen "Yeniden başlat ve güncelle"ye bas: Kodevi yeni sürümle açılmalı, "düzgün kapanmadı" penceresi çıkmamalı ve yazdığın programda durmalı.
- [ ] `print(toplam)` yazıp çalıştır, sonra Hatalarım'ı aç ve "Bir ad henüz tanımlanmadı"ya bas: "Ne yapabilirsin?" altında "Değişkeni kullandığın satırdan önce ona bir değer ver" yazmalı.
- [ ] `x = null` yazıp çalıştır, sonra Hatalarım'da "Başka bir programlama dilinden bir kelime"ye bas: "Neden oldu?" altında "…" olmamalı, "`null` Python'da `None`'dır" yazmalı.
- [ ] Faktöriyel örneğini çalıştır ve 2000 yaz: "Sayı yazılamayacak kadar uzun" kartı çıkmalı. 1200 yazınca kart "Fonksiyon kendini çok fazla kez çağırdı" demeli. Aynı örneği Adım adım ile 2000 için birkaç döngü turu ilerlet: Kodevi takılmamalı.
- [ ] Not hesaplama örneğini çalıştır ve ilk soruda hiçbir şey yazmadan Enter'a bas: "Boş bir metin sayıya çevrilemez" kartı çıkmalı. Faktöriyel örneğinde -3 yaz: "Negatif sayıların faktöriyeli yoktur." yazmalı.
- [ ] "Selam ver" alıştırmasında çıktıyı küçük harfle yaz ve Kontrol et: mesaj "yalnızca büyük ve küçük harfler farklı" demeli. Sonra print("Merhaba,", ad, "!") yaz: altında print'in boşluğunu anlatan gri bir satır çıkmalı.
- [ ] `ad = "Deniz"` ve `sayilar = list(range(12))` yazıp ardından `sayilar.append(99)` ekle, Adım adım ile ilerle: ad "metin, 5 karakter" demeli; append satırından sonra sayilar "yeni değer" olarak işaretlenmeli.
- [ ] `print(sonuc)` yazıp çalıştır: kartın altında "Yanlış" ve "Doğru" örnekleri olmalı. Sonra Hatalarım'ı aç ve "Bir ad henüz tanımlanmadı"ya bas: aynı örnekler orada da görünmeli.
- [ ] Akış diyagramında bir + düğmesine bas, Karar seç ve koşula `sayi = 0` yaz, Ekle'ye bas: eklenmemeli, "iki eşittir yaz" demeli. Sonra `sayi > 0 ve sayi < 10` dene: "“ve” yerine “and”" demeli.
- [ ] ☰ menüsünden Python Rehberi'ni aç ve "atama" ara: "=" maddesi çıkmalı. Sonra input maddesini aç: Çıktısı "Adın ne? Deniz" ve altında "Merhaba Deniz" olmalı.
- [ ] Hızlı dene'ye `3,5 + 1` yaz: altında ondalık noktayı anlatan ipucu ve `3.5 + 1` çıkmalı. `0.1 + 0.2` yaz: `round(0.1 + 0.2, 2)` önerilmeli. `eğer 3 > 2: print(1)` yaz: "Python 'eğer' kelimesini bilmiyor" demeli.
- [ ] `while True: print(1)` yazıp çalıştır: birkaç saniye içinde Çıktı'nın altında "bir döngü hiç bitmiyor olabilir" notu ve Durdur düğmesi çıkmalı; Durdur'a basınca program durmalı.
- [ ] Faktöriyel örneğini Adım adım ile çalıştır ve for satırına gel: kart "Şimdi döngünün başı" demeli. Bir if satırına gelen bir programda kart "Şimdi bakılacak koşul" ve altında Evet/Hayır yolunu anlatan satırı göstermeli.
- [ ] Ayarlar'da + düğmesine durana kadar bas: en büyük boyutta + soluklaşmalı ve basılamamalı. Altta "İlk boyutuna dön (Ctrl+0)" çıkmalı; basınca kod ilk boyutuna dönmeli ve bağlantı kaybolmalı.
- [ ] Başlangıç'ta Programlarım'dan bir programı sil: çıkan notta "Geri al" olmalı; basınca program listeye geri gelmeli ve içi aynı olmalı.
- [ ] Akış diyagramını Resim olarak kaydet: çıkan notta "Klasörde göster" olmalı; basınca Dosya Gezgini o klasörde, dosya seçili açılmalı. Adında boşluk olan bir klasörde de dene.
- [ ] Bir programda Ctrl+F'ye bas, Aa'yı aç ve programda küçük harfle yazılmış bir kelimeyi büyük harfle ara: "Sonuç yok; Aa ve ab kapalıyken var" demeli. Ctrl+G'ye bas ve 999 yaz: "Programda N satır var; son satıra gidilir." çıkmalı.
- [ ] F1'e bas, "Kısa tanıtımı göster"i seç ve üç adımı da oku: ikinci adım Programlarım'ı, üçüncü adım F1'i anmalı; son adımda Geç olmamalı, Esc yine kapatmalı.
- [ ] Bir örneği aç, F11'e bas: üst çubukta Sunumdan çık, Adım adım ve Çalıştır olmalı. Adım adım'a bas: kartta "Şimdi çalışacak" satırı ve değişkenler normalden büyük görünmeli.
- [ ] İnterneti kapat, Ayarlar'da "Güncellemeleri denetle"ye bas: not internet ya da okul ağını anmalı.
- [ ] Bir programda hata çıkmadan önceki bir sürüm varken "Son çalışan sürüme dön"ü aç: düğmeler "O sürüme dön" ve "Vazgeç" olmalı.
- [ ] İlk alıştırmayı çöz ve Alıştırmalar listesine dön: ikinci alıştırmada "Sıradaki" yazmalı, üstte "… tanesini çözdün." olmalı.
- [ ] Bir programda `if` yerine `If` yaz ve çalıştır: kart "'If' değil, 'if'" demeli; Düzelt'e bas, satır `if` olmalı.
- [ ] `Print("Merhaba")` yaz ve çalıştır: kart "'Print' değil, 'print'" demeli; Düzelt'e bas, satır `print("Merhaba")` olmalı.
- [ ] Birkaç hata yaptıktan sonra Hatalarım'ı aç: gruplar "Python'un okuyamadığı satırlar" ve "Program çalışırken çıkan hatalar" olmalı.
- [ ] Rehber'de "kaç kere" ve "sonsuz döngü" ara: ilk sonuç sırayla range ve while olmalı; while maddesi Durdur'u anmalı.
- [ ] faktoriyel.py'yi aç, Adım adım'a bas, 5 yaz ve döngüde ilerle: satır 6'ya ikinci gelişte kart "bu satır 2. kez" demeli.
- [ ] Ekranı 1366×768 ve %125 yap, faktoriyel.py'de Adım adım ile döngüye gir: değişkenler kaydırmadan görünmeli; küçük iki düğmenin üstüne gelince "Sonuna kadar" ve "Durdur" yazmalı.
- [ ] Ekranı 1366×768 ve %125 yap, not-hesaplama.py'yi çalıştırıp ikinci nota "doksan" yaz: hata kartında "Ne yapmalısın?" kaydırmadan görünmeli, hatalı satır editörün üst kısmına gelmeli.
- [ ] Masaüstünde bir klasöre bir `.py` dosyası koy, Kodevi'de aç ve bir satır yaz. Gezgin'de o klasörü sil, sonra Kodevi'de Ctrl+S'ye bas: not Türkçe olmalı ("dosya ya da klasör bulunamadı"), yazdığın satır editörde kalmalı.
- [ ] Düzelt düğmesi olan bir hata kartı açıkken F1'e bas ve "düzelt" yaz: "Hatayı düzelt" çıkmalı, Enter önizlemeyi açmalı; yeniden F1, "düzelt", Enter düzeltmeyi uygulamalı. Bir alıştırmada F1 ve "kontrol" de "Alıştırmayı kontrol et"i bulmalı.
- [ ] Kodevi penceresini en küçük hâline getir (800×500), faktoriyel.py'yi aç: Çalıştır ve ☰ görünmeli; Adım adım simgesine bas, 5 yaz: diyagramda yanan şekil görünür olmalı; ☰ menüsünü aç, aşağı kaydırıp "Kodevi hakkında"ya ulaş.
- [ ] Ayarlar'da Gece temasını ve büyük kod yazısını seç, bir program kaydet. Kodevi güncellendikten sonra tema, yazı boyutu ve program yerinde olmalı; Kodevi'yi kaldırınca program Belgeler\Kodevi'de kalmalı.
- [ ] Program sürekli yazı yazarken (örneğin sonsuz bir print döngüsü) koda bir şey yaz: harfler hemen çıkmalı; yazmayı bırakınca Çıktı bir saniyeden kısa sürede yetişmeli.
- [ ] Yeni bir programda Kod görünümüne geç ve `sayi = in` yaz: altta `input` ve `int` çıkmalı, seçili olanın ne yaptığı Türkçe yazmalı. ↓ ve Tab'a bas: `int()` olmalı, imleç parantezin içinde durmalı. Ctrl+Z tek seferde `in`e dönmeli.
- [ ] `break` yazıp Enter'a bas: yeni satıra geçmeli, bir şey eklenmemeli. `yazdır` yaz: `print` çıkmalı. `adlar = []` altına `adlar.` yaz: `append` çıkmalı. Ctrl+Boşluk listeyi boş satırda da açmalı.
- [ ] Türkçe Q klavyede öneri listesi açıkken ş, ğ, ı, İ yaz: harfler doğru çıkmalı, liste ona göre değişmeli.
- [ ] Bir örneği Akış diyagramında aç, + ile Karar ekle ve Koşul'a programdaki bir değişkenin ilk iki harfini yaz: alanın altında adı çıkmalı, Tab onu tamamlamalı ve yazmaya devam edebilmelisin.
- [ ] Ayarlar'da "Kod yazarken öneri göster"i kapat: liste artık çıkmamalı; Kodevi'yi kapatıp açınca da kapalı kalmalı.
