import ctypes, struct
r = ctypes.CDLL("./libborder.so")
print(r.twice(21), r.twice(4294967301))
try: r.twice(2.5)
except Exception as e: print(type(e).__name__ + ":", e)
try: r.average(7.0, 8.0)
except Exception as e: print(type(e).__name__ + ":", e)
r.average.argtypes = [ctypes.c_double, ctypes.c_double]
print("~ without restype:", r.average(7.0, 8.0))
r.average.restype = ctypes.c_double
print(r.average(7.0, 8.0))
print([struct.pack("<d", x).hex(" ") for x in (7.0, 8.0, 7.5)], struct.pack("<i", 21).hex(" "), struct.pack("<i", 42).hex(" "))
try: r.triple
except Exception as e: print(type(e).__name__ + ":", e)
r.sum.argtypes = [ctypes.POINTER(ctypes.c_int), ctypes.c_size_t]
grades = (ctypes.c_int * 3)(7, 8, 9)
print(r.sum(grades, 3), r.sum((ctypes.c_int * 0)(), 0))
r.new.restype = ctypes.c_void_p
for f in (r.insert, r.count, r.discard): f.argtypes = [ctypes.c_void_p] + ([ctypes.c_uint] if f is r.insert else [])
class PiggyBank:
    def __enter__(self):
        self.p = r.new()
        return self
    def __exit__(self, *_):
        r.discard(self.p)
with PiggyBank() as p:
    r.insert(p.p, 5); r.insert(p.p, 2); print(r.count(p.p))
out = ctypes.c_int()
print(r.divide_safely(7, 2, ctypes.byref(out)), out.value, r.divide_safely(7, 0, ctypes.byref(out)))
TYPE = ctypes.CFUNCTYPE(ctypes.c_int, ctypes.c_int)
plus_one = TYPE(lambda n: n + 1)
print(r.apply(plus_one, 5))
r.vowels.argtypes = [ctypes.c_char_p]
print(r.vowels(b"education"))
