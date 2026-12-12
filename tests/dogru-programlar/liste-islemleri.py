sayilar = [5, 3, 8, 1]
sayilar.sort()
print(sayilar[0], sayilar[-1], sayilar[1:3])
cift = [s for s in sayilar if s % 2 == 0]
print(cift, len(cift))
