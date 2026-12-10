/* vigia.c · avisa a gdb de cada bloque que el programa pide o devuelve al montón.
   Rust pide memoria con malloc, calloc y realloc, y la devuelve con free. El enlazador cambia esas
   llamadas por estas (--wrap), que hacen lo mismo y además llaman a rastro_evento, donde gdb escucha. */
#include <stddef.h>
void *__real_malloc(size_t);
void *__real_calloc(size_t, size_t);
void *__real_realloc(void *, size_t);
void __real_free(void *);
__attribute__((noinline)) void rastro_evento(int tipo, void *p, size_t tam, void *antes) { __asm__ volatile("" : : "r"(tipo), "r"(p), "r"(tam), "r"(antes) : "memory"); }
void *__wrap_malloc(size_t n) { void *p = __real_malloc(n); rastro_evento(1, p, n, 0); return p; }
void *__wrap_calloc(size_t n, size_t t) { void *p = __real_calloc(n, t); rastro_evento(2, p, n * t, 0); return p; }
void *__wrap_realloc(void *a, size_t n) { void *p = __real_realloc(a, n); rastro_evento(3, p, n, a); return p; }
void __wrap_free(void *p) { if (p) rastro_evento(4, p, 0, 0); __real_free(p); }
#ifdef AZAR_FIJO
/* Un HashMap reparte sus parejas al azar, y en cada ejecución de otra forma. Para que la traza salga
   siempre igual, aquí el azar es siempre el mismo. */
long getrandom(void *b, size_t n, unsigned f) { (void) f; for (size_t i = 0; i < n; i++) ((unsigned char *) b)[i] = (unsigned char) (7 * i + 1); return (long) n; }
#endif
