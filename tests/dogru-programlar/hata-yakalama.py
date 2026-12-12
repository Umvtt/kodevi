# girdi: abc
# girdi: 12
while True:
    try:
        sayi = int(input("Bir sayı: "))
        break
    except ValueError:
        print("Bu bir sayı değil, tekrar dene.")
print("Teşekkürler:", sayi)
