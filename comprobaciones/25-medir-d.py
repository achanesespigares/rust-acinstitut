import ctypes, statistics, timeit, calc

r = ctypes.CDLL("./libdoble.so")
N, H = 1_000_000, 10_000_000

def doble(n):
    return n * 2

def en_python():
    for i in range(N):
        doble(i)

def cruzando():
    f = r.doble
    for i in range(N):
        f(i)

def cuadrados_python():
    return sum(n * n % 7 for n in range(H))

def cuadrados_rust():
    return calc.cuadrados(H)

def mediana(f):
    return statistics.median(timeit.repeat(f, number=1, repeat=7))

print("los cuadrados dan lo mismo:", cuadrados_python() == cuadrados_rust())
tp, tr = mediana(cuadrados_python), mediana(cuadrados_rust)
dp, dc = mediana(en_python), mediana(cruzando)
print(f"~ cuadrados: python {tp:.3f} s, rust {tr:.4f} s, {tp / tr:.0f} veces")
print(f"~ doble: python {dp:.4f} s, cruzando {dc:.4f} s, {dc / dp:.1f} veces")
print("Rust, más de veinte veces más rápido:", tp / tr > 20)
print("cruzar la frontera, más lento que quedarse en Python:", dc > dp)
