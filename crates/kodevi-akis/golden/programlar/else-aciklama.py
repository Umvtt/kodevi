# Her dalın açıklaması kendi yanında görünür.
puan = int(input("Puan: "))
# yüksek puan
if puan >= 85:
    print("Pekiyi")
# 70 ile 84 arası
elif puan >= 70:
    print("İyi")
# kalan puanlar
else:
    # önce uyarı
    print("Biraz daha çalış")
    print("Puan:", puan)

sayac = 3
while sayac > 0:
    if sayac == 1:
        print("son tur")
    # diğer turlar
    else:
        print("tur", sayac)
    sayac -= 1
