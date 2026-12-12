class Ogrenci:
    def __init__(self, ad, notlar):
        self.ad = ad
        self.notlar = notlar

    def ortalama(self):
        if not self.notlar:
            return 0
        return sum(self.notlar) / len(self.notlar)


ogrenciler = [Ogrenci("Ayşe", [90, 80]), Ogrenci("Can", [])]
for o in ogrenciler:
    print(o.ad, o.ortalama())
