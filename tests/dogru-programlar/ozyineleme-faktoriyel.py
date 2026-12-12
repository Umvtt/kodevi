def faktoriyel(n):
    if n <= 1:
        return 1
    return n * faktoriyel(n - 1)

print(faktoriyel(10))
