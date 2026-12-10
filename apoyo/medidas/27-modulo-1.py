# Capítulo 27: contar el Quijote con Counter y con el módulo de Rust, 31 veces cada uno.
import time
from collections import Counter
import palabras

texto = open("quijote.txt", encoding="utf-8").read()
for _ in range(31):
    t = time.perf_counter_ns()
    Counter("".join(c.lower() if c.isalpha() else " " for c in texto).split())
    print(f"Python, con Counter\t{time.perf_counter_ns() - t}")
for _ in range(31):
    t = time.perf_counter_ns()
    palabras.cuenta(texto)
    print(f"Rust, desde Python\t{time.perf_counter_ns() - t}")
