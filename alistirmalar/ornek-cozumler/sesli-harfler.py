kelime = input("Kelime: ")
sesliler = "aeıioöuü"
sayac = 0
for harf in kelime:
    if harf in sesliler:
        sayac = sayac + 1
print(sayac)
