for i in range(1, 11):
    satir = ""
    for j in range(1, 11):
        satir += str(i * j).rjust(4)
    print(satir)
