import ctypes, time, calc
for f in (lambda: calc.sum([7, 8, 9]), lambda: calc.sum("hello"), lambda: calc.sum([3_000_000_000]), lambda: calc.divide(7, 0)):
    try: print(f())
    except BaseException as e: print(type(e).__name__ + ":", e)
r = ctypes.CDLL("./libtwice.so")
N = 1_000_000
def twice(n): return n * 2
t = time.perf_counter()
for i in range(N): twice(i)
python = time.perf_counter() - t
t = time.perf_counter()
for i in range(N): r.twice(i)
crossing = time.perf_counter() - t
H = 10_000_000
t = time.perf_counter(); a = sum(n * n % 7 for n in range(H)); tp = time.perf_counter() - t
t = time.perf_counter(); b = calc.squares(H); tr = time.perf_counter() - t
print(a == b, a)
print(f"~ twice: python {python:.3f} s, crossing {crossing:.3f} s, {crossing / python:.1f} times")
print(f"~ squares: python {tp:.3f} s, rust {tr:.4f} s, {tp / tr:.0f} times")
