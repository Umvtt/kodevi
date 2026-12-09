# İki sınav ve bir proje notundan ortalamayı ve harf notunu hesaplar.

sinav1 = float(input("1. sınav notu: "))
sinav2 = float(input("2. sınav notu: "))
proje = float(input("Proje notu: "))

ortalama = (sinav1 + sinav2 + proje) / 3

if ortalama >= 85:
    harf = "Pekiyi"
elif ortalama >= 70:
    harf = "İyi"
elif ortalama >= 50:
    harf = "Orta"
else:
    harf = "Geliştirilmeli"

print(f"Ortalaman: {ortalama:.2f} ({harf})")
