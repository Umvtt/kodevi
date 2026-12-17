# Sade tasarım (5. tur)

Kodevi bir kod düzenleyici gibi değil, 12 yaşında bir öğrencinin ilk
programını yazdığı bir defter gibi görünmeli. Bu sayfa ekranın nasıl
sadeleşeceğini anlatır; her adımdan sonra ekran görüntüleri aşağıdaki
listeyle denetlenir (sonuçlar `docs/ILERLEME.md` içinde).

## Denetim listesi

1. 12 yaşında bir öğrenci 5 saniyede neye basacağını bilir.
2. Diyagram dışında en çok 7 kadar tıklanabilir şey var; tek bir güçlü
   renkli düğme (Çalıştır).
3. Teknik söz yok; gövde yazısından küçük yazı yalnızca sessiz ipuçlarında.
4. Her şey en çok 2 tık uzakta.
5. Tıklanan şeyler en az 40 px yüksek, aralar ferah; hiçbir şey bir IDE'ye
   benzemez.
6. 1366×768'de %100 ve %125 ölçekte çalışır.

## Ekran

```text
+--------------------------------------------------------------------+
| [logo]  Programım 3 ✎   [ Akış diyagramı | Kod ]  Adım adım [Çalıştır] ☰ |
+--------------------------------------------------------------------+
|                                                                    |
|            akış diyagramı ya da kod (tek program)                  |
|                                                     [yan kart]     |
|                                                                    |
|                                              [- 100% +]           |
+--------------------------------------------------------------------+
| (yalnızca gerektiğinde) çıktı / soru kutusu / hata kartı           |
+--------------------------------------------------------------------+
```

- **Logo** Başlangıç'a döner.
- **Programın adı**: tıklayınca adını değiştirirsin. Yanında sessiz bir
  "Kaydedildi" yazısı.
- **[Akış diyagramı | Kod]**: büyük iki parçalı düğme.
- **Adım adım**: sakin bir düğme.
- **Çalıştır**: ekrandaki tek güçlü renkli düğme.
- **☰**: geri kalan her şey.

## Kaldırılanlar (VS Code parçaları)

| Eskisi | Yenisi |
| --- | --- |
| Soldaki simge çubuğu | Yok. Alıştırmalar ve Örnekler Başlangıç'ta, Rehber ve Ayarlar ☰ içinde. |
| Dosya ağacı, "Klasör aç" | Yok. Programlarım Başlangıç'ta; başka bir dosya ☰ → Aç ile. |
| Arama paneli | Yok. Ctrl+F (bul ve değiştir) kalır. |
| Dosya sekmeleri | Yok. Aynı anda tek program açık. |
| Durum çubuğu (satır, kodlama, LF…) | Yok. |
| Alt panel (Çıktı, Hatalar, Değişkenler, İz tablosu, Hızlı dene sekmeleri) | Yok. Çıktı yalnızca bir program çalışınca alta açılır; hata kartı orada; değişkenler ve İz tablosu Adım adım kartında ("Tabloyu göster"). |
| Hızlı dene | ☰ içinde küçük bir pencere olarak sığarsa kalır, sığmazsa kaldırılır. |
| Kaydet düğmesi | Yok. Kodevi kendisi kaydeder; Ctrl+S yine hemen kaydeder. |
| Akış araç çubuğu: Türkçe/Python | Ayarlar'a taşındı. |
| Akış araç çubuğu: yakınlaştırma | Fare tekerleği ve diyagramın sağ kenarındaki ince bir sütun (D-083). |
| Akış araç çubuğu: Dışa aktar | ☰ → Resim / PDF olarak kaydet. |
| Fonksiyon seçici | Yalnızca programda fonksiyon varsa görünür. |
| Yan kart: "Python kodu" kutusu | Yalnızca sade alan; altta "Python olarak düzenle" bağlantısı. |
| Kod modunda mini akış diyagramı | Varsayılan olarak kapalı (Ayarlar'dan açılır). |
| Kısayol rozetleri her yerde | Yalnızca ☰ ve F1 komut listesinde. |

## ☰ menüsü

Yeni program · Aç… · Farklı kaydet… · Python dosyası olarak kaydet (.py) ·
Resim olarak kaydet · PDF olarak kaydet · (Yazdır, ucuzsa) · Sunum modu ·
Python Rehberi · Ayarlar · Kodevi hakkında

## Başlangıç

Hoş geldin sekmesinin yerine:

1. **Yeni program** (büyük düğme).
2. **Programlarım**: Belgeler\Kodevi klasöründeki programlar, küçük akış
   resimleriyle, en yenisi önce. Her birinde Yeniden adlandır ve Sil.
   Sonunda "Başka bir dosya aç".
3. **Örnekler**.
4. **Alıştırmalar** (ve "Hatalarım" bağlantısı: Hata Defteri).

## Kendiliğinden kaydetme

- Yeni program hemen `Belgeler\Kodevi\Programım N.kdv` olarak oluşur.
- Her değişiklikten kısa bir süre sonra kaydedilir; ad yanında sessiz bir
  "Kaydedildi" görünür. Ctrl+S hemen kaydeder.
- Açılan `.py` dosyaları da kendiliğinden kaydedilir (kendi biçimleriyle).
- Kurtarma kopyaları olduğu gibi kalır.
- Belgeler klasörü yoksa ya da taşınmışsa Kodevi kendi veri klasöründeki
  bir Programlarım klasörünü kullanır ve bunu söyler.

## Ayarlar

Tek sayfa, 6 kadar seçim: Tema · Yazı boyutu · Akışta Türkçe ya da
Python sözleri · Koddaki küçük akış resmi · Güncellemeler · Kodevi'yi
kaldır. Eski ayar dosyaları hata vermeden okunur; bilinmeyen alanlar
yok sayılır.

## Sözler

Teknik sözler yerine gündelik sözler: "dosya" yerine "program",
"kodlama", "LF", "terminal", "sekme" yok. İlk açılıştaki tanıtım en çok 3
adım.

## Sıra

1. Üst çubuk, ☰ menüsü; simge çubuğu, sekmeler, durum çubuğu ve alt panel
   kalkar.
2. Kendiliğinden kaydetme ve Programlarım klasörü.
3. Başlangıç sayfası.
4. Çıktı yalnızca gerektiğinde; Adım adım kartında değişkenler ve tablo.
5. Akış araç çubuğu ve yan kart.
6. Kod modu, Ayarlar sayfası, sözler.
7. README, ekran görüntüleri, GIF, test listesi.
