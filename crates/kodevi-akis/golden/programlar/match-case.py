gun = input("Gün: ")
match gun:
    case "Cumartesi" | "Pazar":
        print("Hafta sonu")
    case "Cuma":
        print("Neredeyse hafta sonu")
    case _:
        print("Okul günü")
