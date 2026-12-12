with open("deneme.txt", "w", encoding="utf-8") as f:
    f.write("Çağrı 95\nİpek 88\n")
with open("deneme.txt", encoding="utf-8") as f:
    for satir in f:
        ad, puan = satir.split()
        print(ad, int(puan))
