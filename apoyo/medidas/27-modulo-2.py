# Capítulo 27: lo que cuesta cada cosa que cruza la frontera, 101 veces cada una.
import time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import palabras

texto = open("quijote.txt", encoding="utf-8").read()
i = len(texto) // 2
while texto[i].isalpha():
    i += 1
mitades = [texto[:i], texto[i:]]

def dos_hilos(f):
    with ThreadPoolExecutor(2) as hilos:
        a, b = hilos.map(f, mitades)
    total = Counter(a)
    total.update(b)
    return total

pruebas = [
    ("Devuelve un número", lambda: palabras.distintas(texto)),
    ("Devuelve las diez primeras", lambda: palabras.mas_comunes(texto, 10)),
    ("Devuelve el dict entero", lambda: palabras.cuenta(texto)),
    ("Dos hilos, con el GIL", lambda: dos_hilos(palabras.cuenta)),
    ("Dos hilos, sin el GIL", lambda: dos_hilos(palabras.cuenta_suelta)),
]
for nombre, f in pruebas:
    for _ in range(101):
        t = time.perf_counter_ns()
        f()
        print(f"{nombre}\t{time.perf_counter_ns() - t}")
