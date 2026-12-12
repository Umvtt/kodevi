# beklenen: genel/kendi-hatasi
class NotHatasi(Exception):
    pass

not_ = 120
if not_ > 100:
    raise NotHatasi("Not 100'den büyük olamaz")
