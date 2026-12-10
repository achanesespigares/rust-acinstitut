import statistics, time
from collections import Counter
texto = open("quijote.txt", encoding="utf-8").read()
tiempos = []
for _ in range(5):
    t = time.perf_counter()
    palabras = "".join(c.lower() if c.isalpha() else " " for c in texto).split()
    cuenta = Counter(palabras)
    tiempos.append(time.perf_counter() - t)
print(len(palabras), "palabras,", len(cuenta), "distintas")
print(f"~ Python, contar: {statistics.median(tiempos):.2f} s")
