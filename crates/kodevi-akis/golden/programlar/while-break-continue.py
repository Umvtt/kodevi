toplam = 0
while True:
    sayi = int(input("Sayı (bitirmek için 0): "))
    if sayi == 0:
        break
    if sayi < 0:
        print("Negatif sayılar sayılmaz")
        continue
    toplam += sayi
print("Toplam:", toplam)
