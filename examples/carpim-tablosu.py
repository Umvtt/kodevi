# 1'den 10'a kadar çarpım tablosunu yazdırır.

for satir in range(1, 11):
    for sutun in range(1, 11):
        print(f"{satir * sutun:4}", end="")
    print()
