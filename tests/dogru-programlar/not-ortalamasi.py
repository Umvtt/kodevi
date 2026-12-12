# girdi: 70
# girdi: 85
# girdi: 90
notlar = []
for i in range(3):
    notlar.append(int(input(f"{i + 1}. not: ")))
ortalama = sum(notlar) / len(notlar)
print(f"Ortalama: {ortalama:.1f}")
