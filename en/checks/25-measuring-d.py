import ctypes, statistics, timeit, calc

r = ctypes.CDLL("./libtwice.so")
N, H = 1_000_000, 10_000_000

def twice(n):
    return n * 2

def in_python():
    for i in range(N):
        twice(i)

def crossing():
    f = r.twice
    for i in range(N):
        f(i)

def squares_python():
    return sum(n * n % 7 for n in range(H))

def squares_rust():
    return calc.squares(H)

def median(f):
    return statistics.median(timeit.repeat(f, number=1, repeat=7))

print("the squares give the same:", squares_python() == squares_rust())
tp, tr = median(squares_python), median(squares_rust)
dp, dc = median(in_python), median(crossing)
print(f"~ squares: python {tp:.3f} s, rust {tr:.4f} s, {tp / tr:.0f} times")
print(f"~ twice: python {dp:.4f} s, crossing {dc:.4f} s, {dc / dp:.1f} times")
print("Rust, more than twenty times faster:", tp / tr > 20)
print("crossing the border, slower than staying in Python:", dc > dp)
