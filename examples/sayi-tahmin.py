# Bilgisayar 1 ile 100 arasında bir sayı tutar, sen tahmin edersin.
import random

tutulan = random.randint(1, 100)
deneme = 0

while True:
    tahmin = int(input("Tahminin: "))
    deneme += 1
    if tahmin < tutulan:
        print("Daha büyük bir sayı dene.")
    elif tahmin > tutulan:
        print("Daha küçük bir sayı dene.")
    else:
        print(f"Bildin! {deneme} denemede buldun.")
        break
