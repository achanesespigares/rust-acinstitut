import ctypes, struct
r = ctypes.CDLL("./libfrontera.so")
print(r.doble(21), r.doble(4294967301))
try: r.doble(2.5)
except Exception as e: print(type(e).__name__ + ":", e)
try: r.media(7.0, 8.0)
except Exception as e: print(type(e).__name__ + ":", e)
r.media.argtypes = [ctypes.c_double, ctypes.c_double]
print("~ sin restype:", r.media(7.0, 8.0))
r.media.restype = ctypes.c_double
print(r.media(7.0, 8.0))
print([struct.pack("<d", x).hex(" ") for x in (7.0, 8.0, 7.5)], struct.pack("<i", 21).hex(" "), struct.pack("<i", 42).hex(" "))
try: r.triple
except Exception as e: print(type(e).__name__ + ":", e)
r.suma.argtypes = [ctypes.POINTER(ctypes.c_int), ctypes.c_size_t]
notas = (ctypes.c_int * 3)(7, 8, 9)
print(r.suma(notas, 3), r.suma((ctypes.c_int * 0)(), 0))
r.nueva.restype = ctypes.c_void_p
for f in (r.mete, r.cuenta, r.tira): f.argtypes = [ctypes.c_void_p] + ([ctypes.c_uint] if f is r.mete else [])
class Hucha:
    def __enter__(self):
        self.h = r.nueva()
        return self
    def __exit__(self, *_):
        r.tira(self.h)
with Hucha() as h:
    r.mete(h.h, 5); r.mete(h.h, 2); print(r.cuenta(h.h))
sale = ctypes.c_int()
print(r.divide_bien(7, 2, ctypes.byref(sale)), sale.value, r.divide_bien(7, 0, ctypes.byref(sale)))
TIPO = ctypes.CFUNCTYPE(ctypes.c_int, ctypes.c_int)
mas_uno = TIPO(lambda n: n + 1)
print(r.aplica(mas_uno, 5))
r.vocales.argtypes = [ctypes.c_char_p]
print(r.vocales(b"murcielago"))
