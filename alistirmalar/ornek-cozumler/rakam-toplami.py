sayi = int(input("Sayı: "))
toplam = 0
while sayi > 0:
    toplam = toplam + sayi % 10
    sayi = sayi // 10
print(toplam)
