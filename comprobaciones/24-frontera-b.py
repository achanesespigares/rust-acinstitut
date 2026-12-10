import ctypes, time, calc
for f in (lambda: calc.suma([7, 8, 9]), lambda: calc.suma("hola"), lambda: calc.suma([3_000_000_000]), lambda: calc.divide(7, 0)):
    try: print(f())
    except BaseException as e: print(type(e).__name__ + ":", e)
r = ctypes.CDLL("./libdoble.so")
N = 1_000_000
def doble(n): return n * 2
t = time.perf_counter()
for i in range(N): doble(i)
python = time.perf_counter() - t
t = time.perf_counter()
for i in range(N): r.doble(i)
cruzando = time.perf_counter() - t
H = 10_000_000
t = time.perf_counter(); a = sum(n * n % 7 for n in range(H)); tp = time.perf_counter() - t
t = time.perf_counter(); b = calc.cuadrados(H); tr = time.perf_counter() - t
print(a == b, a)
print(f"~ doble: python {python:.3f} s, cruzando {cruzando:.3f} s, {cruzando / python:.1f} veces")
print(f"~ cuadrados: python {tp:.3f} s, rust {tr:.4f} s, {tp / tr:.0f} veces")
