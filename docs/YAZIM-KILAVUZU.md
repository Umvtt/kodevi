# Yazım Kılavuzu

Kodevi'de öğrencinin gördüğü her kelime doğal ve doğru Türkçedir. Bu kılavuz,
metinleri yazan herkesin aynı sesle konuşması içindir.

## Ses tonu

- Öğrenciye "sen" diye, kısa ve sıcak bir dille seslen.
  Örnek: "Bu satırda bir parantez açmışsın ama kapatmayı unutmuşsun."
- Kısa cümleler kur. Her cümlede tek bir fikir olsun.
- Yalnızca neyin yanlış olduğunu değil, ne yapılacağını da söyle.
- Asla suçlama, alay etme ya da tek başına "Hata!" yazma.
- Hata mesajlarında şaka yok. Başlangıç ekranında biraz sıcaklık olabilir.
- İyi bir Türkçe karşılığı varsa İngilizce kelime kullanma; ama öğrencilerin
  derste öğrendiği terimleri koru.

## Biçimler

- Sayılar: `1.234,56` (binlik ayırıcı nokta, ondalık ayırıcı virgül).
- Tarih: `09.12.2026`.
- Dosya boyutu: `1,2 MB`, `512 bayt`.
- Süre: `0,42 sn`, `1 dk 15 sn`.
- Büyük harfe çevirirken Türkçe kuralları kullan: `i` → `İ`, `ı` → `I`
  (kodda `tr_upper`, `tr_lower`).
- Klavye kısayolları: `Ctrl+Shift+A` biçiminde yazılır.

## Sözlük

Her terimi her yerde aynı biçimde kullan. Okul ders kitabındaki kullanıma göre
güncellenir.

| İngilizce | Kodevi'de |
| --- | --- |
| variable | değişken |
| string | metin (karakter dizisi) |
| integer / float | tam sayı / ondalık sayı |
| list / dictionary | liste / sözlük |
| element / item | eleman |
| loop | döngü |
| condition | koşul (şart) |
| function | fonksiyon (işlev) |
| indentation | girinti |
| bracket / parenthesis | köşeli parantez / parantez |
| error / bug | hata |
| run / stop | çalıştır / durdur |
| flowchart | akış diyagramı |
| start / process / decision / input-output | Başla (Bitir) / İşlem / Karar / Girdi-Çıktı |

## Metinler nerede?

Tüm metinler `crates/kodevi-i18n/locales/tr.toml` dosyasındadır. Arayüz kodunda
hiçbir Türkçe cümle doğrudan yazılmaz. Yeni bir metin eklerken anahtarını bu
dosyaya ekle ve kodda `t!("anahtar")` ile kullan. Testler eksik, kullanılmayan
ve yer tutucusu uyuşmayan anahtarları yakalar.
