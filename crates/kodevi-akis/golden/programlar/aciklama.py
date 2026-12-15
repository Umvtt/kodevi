# Açıklama notları: her yorum kendi adımının yanında görünür.

# Kullanıcıdan bir sayı alınır
sayi = int(input("Sayı: "))
toplam = 0  # toplam burada tutulur

# 1'den sayıya kadar döner
for i in range(1, sayi + 1):
    # çift sayılar toplanır
    if i % 2 == 0:
        toplam += i  # i eklenir
    elif i == 7:
        break  # yedi gelince dur
    else:
        continue

# toplam büyükse uyar, değilse yaz
while toplam > 100:
    toplam -= 100  # yüzer yüzer azalt
# print(toplam)
print("Toplam:", toplam)  # sonucu göster


# İki sayının büyüğünü verir
def buyuk(a, b):
    # a daha büyükse onu ver
    if a > b:
        return a
    return b  # yoksa b
