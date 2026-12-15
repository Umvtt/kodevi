# tkinter ile düğmesi olan küçük bir pencere yapar. Düğmeye her
# tıklayışında sayı bir artar. Pencereyi kapatınca program biter.
import tkinter

sayi = 0

def tiklandi():
    global sayi
    sayi += 1
    yazi.config(text="Tıklama: " + str(sayi))

pencere = tkinter.Tk()
pencere.title("Tıklama sayacı")

yazi = tkinter.Label(pencere, text="Tıklama: 0", font=("Arial", 16))
yazi.pack(padx=30, pady=10)

dugme = tkinter.Button(pencere, text="Tıkla", command=tiklandi)
dugme.pack(pady=10)

pencere.mainloop()
