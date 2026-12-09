# 1'den n'ye kadar olan sayıların toplamını bulur.

n = int(input("Kaça kadar toplayalım? "))
toplam = 0

for i in range(1, n + 1):
    toplam = toplam + i

print("1'den", n, "sayısına kadar toplam:", toplam)
