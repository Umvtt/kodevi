try:
    a = int(input("Bölünen: "))
    b = int(input("Bölen: "))
    print(a / b)
except ValueError:
    print("Lütfen bir sayı yaz")
except ZeroDivisionError:
    print("Sıfıra bölünmez")
finally:
    print("Bitti")
