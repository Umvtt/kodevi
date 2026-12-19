# Bir sayının faktöriyelini hem döngüyle hem de kendini çağıran bir fonksiyonla hesaplar.

def faktoriyel_dongu(n):
    sonuc = 1
    for i in range(2, n + 1):
        sonuc *= i
    return sonuc

def faktoriyel_ozyineli(n):
    if n <= 1:
        return 1
    return n * faktoriyel_ozyineli(n - 1)

sayi = int(input("Faktöriyeli alınacak sayı: "))
if sayi < 0:
    print("Negatif sayıların faktöriyeli yoktur.")
else:
    print("Döngüyle:", faktoriyel_dongu(sayi))
    print("Özyinelemeyle:", faktoriyel_ozyineli(sayi))
