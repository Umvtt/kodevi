boy = int(input("Kaç satır? "))
for satir in range(1, boy + 1):
    yazi = ""
    for sutun in range(satir):
        yazi += "*"
    print(yazi)
print("Üçgen tamam")
