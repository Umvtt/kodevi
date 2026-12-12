metin = "bir iki bir üç iki bir"
sayilar = {}
for kelime in metin.split():
    sayilar[kelime] = sayilar.get(kelime, 0) + 1
for kelime, adet in sorted(sayilar.items()):
    print(kelime, adet)
