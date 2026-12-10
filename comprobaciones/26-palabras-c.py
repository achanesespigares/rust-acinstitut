from collections import Counter
texto = open("quijote.txt", encoding="utf-8").read()
palabras = "".join(c.lower() if c.isalpha() else " " for c in texto).split()
cuenta = Counter(palabras)
print(len(palabras), "palabras,", len(cuenta), "distintas")
for p, n in cuenta.most_common(10):
    print(f"{n:7d} {p}")
