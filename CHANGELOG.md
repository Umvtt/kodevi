# Değişiklikler

## Yayımlanmadı

- **Hızlı dene:** Alt paneldeki yeni "Hızlı dene" sekmesinde tek satır
  Python yazıp Enter'a basınca sonucu hemen görürsün: `2 + 3 * 4` ya da
  `len("Kodevi")` gibi. Satır, programlar gibi sınırlı çalışır. Son 20
  satır listede kalır; birine tıklayınca kutuya geri gelir.
- **Akış önizlemesi taşmıyor:** Kodun yanındaki küçük akış diyagramının
  yazıları artık alttaki panelin üstüne taşmıyor.
- **Alıştırmalar:** Soldaki yeni Alıştırmalar düğmesi (ya da Ctrl+Shift+L)
  10 küçük alıştırma açar. Görev panelde durur, cevap yandaki yeni dosyaya
  yazılır. "Kontrol et" cevabı örneklerle ve gizli kontrollerle sınar,
  geçmeyen durumu nazikçe açıklar; "İpucu" adım adım yardım eder. Hangi
  alıştırmaların bittiği yalnızca bu bilgisayarda saklanır.
- **Koda uygula:** Bir alıştırmayı "Akış diyagramıyla çöz" ile açınca kod
  gizli kalır; çözüm yalnızca akış diyagramıyla kurulur. "Koda uygula"
  diyagramın yazdığı Python kodunu gösterir ve çalıştırır.
- **Açıklama notları:** Koddaki `# yorum` satırları akış diyagramında kendi
  adımlarının yanında not olarak görünür; dışa aktarılan PNG, PDF ve SVG
  dosyalarında da yer alır. Dosyanın başındaki yorum "Başla"nın yanına
  gelir.
- **Çok sayfalı PDF:** Uzun bir akış diyagramı tek sayfada çok küçük
  kalacaksa PDF birkaç sayfaya bölünür. Ana çizgi sayfa sonunda numaralı
  bir bağlantı dairesiyle biter, sonraki sayfada aynı numarayla devam eder.
- **Hata Defteri:** Hatalar panelinde, bu bilgisayarda karşılaştığın hata
  türleri kaç kez ve en son ne zaman görüldükleriyle listelenir. Birine
  tıklayınca nedenini, ne yapabileceğini ve küçük bir örneği gösterir.
  Defter hiçbir yere gönderilmez; "Defteri temizle" ile silinebilir.
- **İz tablosu:** Program adım adım (F10) çalışırken alt paneldeki "İz
  tablosu" sekmesi her adımı bir satır olarak gösterir: adım, satır ve her
  basit değişkenin o anki değeri. Yeni değerler renklidir. "Kopyala" ile
  tablo bir hesap tablosuna yapıştırılabilir.
- **Lisans metinleri:** Kodevi hakkında penceresindeki "Lisans metinlerini
  aç" düğmesi, Kodevi'de kullanılan Rust kütüphanelerinin lisanslarını
  tarayıcıda açar. Sayfa Kodevi'nin klasöründe durur, internete bağlanmaz.
- **Daha güvenli Düzelt ve sürümler:** Kod değiştikten sonra eski düzeltme
  artık önerilmez. Çok uzun dosyalarda kodun yanındaki önizleme kapanır ve
  nedenini söyler. Aynı dosyanın sürümleri, adı büyük ya da küçük harfle
  açılsa da kaybolmaz.
- **Resim olarak kaydederken boyut ve saydamlık:** Diyagramı resim olarak
  kaydederken "Büyük (afiş için)" boyutu ve "Saydam arka plan" seçilebilir.
  Seçimler hatırlanır.
- **Kodun yanında akış önizlemesi:** Kod görünümünde sağda küçük bir akış
  diyagramı var. İmlecin bulunduğu adım çerçeveli görünür; bir şekle
  tıklayınca imleç o satıra gider. × düğmesiyle ya da komut listesinden
  (F1) gizlenebilir.
- **Klavyeyle daha kolay kullanım:** Sorularda Enter vurgulu düğmeye
  basar. Akış formlarında Tab ve Shift+Tab alanlar arasında gezer. Komut
  listesine (F1) Durdur, Akış/Kod, Dışa aktar, Hatalar, Hoş geldin ve
  Güncellemeleri denetle eklendi.
- **Daha okunur akış diyagramı:** Çalışan veya hata veren adımın üstündeki
  açıklama yazısı artık daha koyu ve okunur.
- **Daha hızlı yazma:** Kod görünümünde büyük dosyalarda her tuşta akış
  diyagramı yeniden hesaplanmıyor; yazarken gecikme azaldı.
- **Kısa tanıtım:** Kodevi ilk açıldığında 3 adımlık kısa bir tanıtım
  gösterir. "Geç" ile hemen kapatılabilir; komut listesinden (F1) yeniden
  açılabilir.
- **Örneklerin akış diyagramı:** Hoş geldin sayfasındaki her örneğin
  yanında akış diyagramının küçük bir resmi var.
- **Pencereli iki yeni örnek:** "Renkli yıldız" turtle ile çizim yapar,
  "Tıklama sayacı" tkinter ile düğmeli bir pencere açar.
- **Kodevi hakkında:** Ayarlar'ın en altında. Sürümü, lisansı, kaynak
  kodunun adresini ve Kodevi'de kullanılan açık kaynak çalışmaları
  gösterir.
- **Kodu resim olarak kaydet:** komut listesinde (F1) "Kodu resim olarak
  kaydet" ve "Kodu resim olarak kopyala" var. Renkli, satır numaralı bir
  PNG yapar; bir yer seçtiysen yalnızca o satırları alır.
- **Sunum modu:** F11'e basınca yalnızca kod ve çıktı kalır, ikisi de
  büyür; projeksiyonda arka sıralardan okunur. F11 ya da Esc ile çıkılır.
- **Python Rehberi:** soldaki Rehber düğmesi (ya da Ctrl+Shift+R) 112
  Python kelimesini, fonksiyonunu ve modülünü Türkçe anlatan bir rehber
  açar. İnternet gerekmez. Her maddede kısa bir örnek ve çıktısı var.
  Kodda bir ismin üzerinde fareyi biraz bekletince kısa bir kart çıkar.
- **Son çalışan sürüme dön:** kaydedilmiş bir dosyayı her çalıştırdığında
  Kodevi son 20 hâlini bu bilgisayarda saklar ve hatasız çalışanları
  işaretler. Bir şeyleri bozduysan Çıktı panelinden ya da komut listesinden
  en son çalışan hâline dönebilirsin. Önce neyin değişeceğini görürsün;
  Ctrl+Z tek seferde geri alır.
- Bir hatayla ilk kez karşılaştığında kart bunun normal olduğunu söylüyor.
  Hangi hataları gördüğün yalnızca bu bilgisayarda tutulur.
- **Düzelt:** unutulan `:`, kapanmayan parantez ya da tırnak, koşulda tek
  `=`, yanlış girinti gibi kesin düzeltmesi olan hatalarda kartta bir
  **Düzelt** düğmesi var. Önce satırın şimdiki ve düzeltilmiş hâlini
  görürsün; Uygula'ya basınca değişir, Ctrl+Z tek seferde geri alır.
- Hata Yardımcısı artık yazım hatalarını da tek tek anlatıyor: unutulan
  `:`, kapanmayan parantez ya da tırnak, koşulda tek `=`, `else if`,
  Word'den gelen kıvrık tırnaklar, `eğer` gibi Türkçe kelimeler, `&&` ve
  `++` gibi başka dillerin işaretleri ve girinti hataları için ayrı kartlar
  var.
- Bir satır gereksiz yere içeride olduğunda ya da girintisi hiçbir bloğa
  uymadığında artık hata kartı çıkıyor. Önceden program sessizce
  duruyordu.
- Akış diyagramını ödevin için kaydedebilirsin: araç çubuğundaki
  **Dışa aktar** düğmesiyle resim (PNG), yazdırmaya hazır tek sayfa A4
  (PDF) ya da her boyutta keskin bir çizim (SVG) olarak. İstersen üstüne
  başlık, adın, sınıfın, numaran ve tarih yazılır; boş bıraktıkların kâğıtta
  çizgi olarak çıkar. Adın hiçbir yere kaydedilmez.
- **Adım adım çalıştır** (F10): programın her satırdan önce durur, akış
  diyagramında sıradaki şekil yeşil yanar ve yanda o anki değişkenleri
  görürsün. F10 bir adım daha, F5 sonuna kadar, Shift+F5 durdurur.
  Fonksiyonun içine girince onun diyagramı açılır; program bitince Bitir
  yanar.
- Akış diyagramı artık bazı hataları sen çalıştırmadan fark eder: hiç
  bitmeyecek bir döngü (örneğin `i ← i + 1` unutulduysa) ya da hiç
  gelinmeyen bir adım varsa şeklin köşesinde sarı bir **?** çıkar; yandaki
  kart ne olduğunu ve nasıl düzelteceğini anlatır.
- **Hazır kalıplar:** oklardaki "+" işaretinde artık küçük hazır programlar
  da var (tek mi çift mi, 1'den n'e toplam, en büyüğü bul...). Önce hangi
  adımların ekleneceğini görürsün, sonra tek tıkla eklenir; Geri al hepsini
  birden geri alır.
- Dışa aktar kartında **Kopyala** düğmesi: akış diyagramının resmi panoya
  kopyalanır, Word'de ya da Docs'ta Ctrl+V ile yapıştırabilirsin.
- Ekran düzeni toparlandı: üstteki Akış diyagramı | Kod düğmesinin yazıları
  artık ortada ve sekmelerle aynı boyda; yan panel başlıkları sekmelerle
  aynı hizada; Ayarlar paneli diğer panellerle aynı renkte ve tema
  resimlerinin çerçevesi koyu temada da görünüyor.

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
