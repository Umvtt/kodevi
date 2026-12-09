# Girilen sayının asal olup olmadığını bulur.

def asal_mi(sayi):
    if sayi < 2:
        return False
    for bolen in range(2, int(sayi ** 0.5) + 1):
        if sayi % bolen == 0:
            return False
    return True

sayi = int(input("Bir sayı yaz: "))

if asal_mi(sayi):
    print(sayi, "asal bir sayı.")
else:
    print(sayi, "asal değil.")
