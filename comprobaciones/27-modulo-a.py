import statistics, time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import palabras

texto = open("quijote.txt", encoding="utf-8").read()

def con_counter(t):
    return Counter("".join(c.lower() if c.isalpha() else " " for c in t).split())

def mediana_ms(f, veces=7):
    ts = []
    for _ in range(veces):
        t = time.perf_counter()
        f()
        ts.append(time.perf_counter() - t)
    return statistics.median(ts) * 1e3

# Apartado 1: lo mismo que Counter
c = con_counter(texto)
d = palabras.cuenta(texto)
print("cuenta devuelve un", type(d).__name__, "con", len(d), "palabras; igual que Counter:", d == dict(c))
print("las diez primeras, iguales:", palabras.mas_comunes(texto, 10) == c.most_common(10))
print(palabras.mas_comunes(texto, 3))
print("distintas:", palabras.distintas(texto))
print("la ayuda:", palabras.cuenta.__doc__)

# Apartado 2: la frontera, llamada a llamada
# un HashMap no guarda orden: se ordena por veces para que la salida sea siempre la misma
print(dict(sorted(palabras.cuenta("¡Él, SEÑOR! Él").items(), key=lambda kv: -kv[1])))
print(palabras.mas_comunes("¡Él, SEÑOR! Él", 1))
print(palabras.cuenta(""))
for llamada in ['palabras.cuenta(b"hola")', 'palabras.cuenta(None)', 'palabras.cuenta("\\ud800 hola")',
                'palabras.mas_comunes("sí", 0)', 'palabras.mas_comunes("sí", -1)', 'palabras.primera("1605")']:
    try:
        print(llamada, "→", eval(llamada))
    except BaseException as e:
        print(llamada, "→", type(e).__name__ + ":", e, "| ¿es Exception?", isinstance(e, Exception))
print(palabras.primera("¡Hola, mundo!"))

# Apartado 5: dos hilos de Python, con el GIL y sin él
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

print("dos hilos, con el GIL, igual:", dos_hilos(palabras.cuenta) == c)
print("dos hilos, sin el GIL, igual:", dos_hilos(palabras.cuenta_suelta) == c)

# Ejercicio 5: las diez primeras, en Python o en Rust
print("Counter(cuenta).most_common(10) == mas_comunes(10):", Counter(d).most_common(10) == palabras.mas_comunes(texto, 10))
print(f"~ Python con Counter {mediana_ms(lambda: con_counter(texto), 3):.0f} ms; Rust, el dict entero {mediana_ms(lambda: palabras.cuenta(texto)):.1f} ms")
print(f"~ solo contar {mediana_ms(lambda: palabras.distintas(texto)):.1f} ms; diez primeras {mediana_ms(lambda: palabras.mas_comunes(texto, 10)):.1f} ms")
print(f"~ dos hilos con el GIL {mediana_ms(lambda: dos_hilos(palabras.cuenta)):.1f} ms; sin el GIL {mediana_ms(lambda: dos_hilos(palabras.cuenta_suelta)):.1f} ms")
print(f"~ diez primeras en Python, sobre el dict de Rust {mediana_ms(lambda: Counter(palabras.cuenta(texto)).most_common(10)):.1f} ms")
