---
title: Rust desde Python y con C
subtitle: El idioma de la torre de control
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

Un avión japonés aterriza en Lima. El piloto no habla español, y el controlador de la torre no habla japonés. Y, sin embargo, se entienden perfectamente.

Hablan **inglés de aviación**, que es la lengua materna de casi ninguno. Desde 2008, [la OACI exige](https://www.icao.int/operational-safety/language-proficency) a pilotos y controladores un nivel mínimo para los vuelos internacionales. Y es un inglés muy pobre. No sirve para contar un chiste ni para hablar de poesía. Tiene números, nombres de pista y unas cuantas frases fijas. Y cuando el piloto recibe una orden, la **repite** palabra por palabra, para que la torre compruebe que ha entendido bien.

Es poca cosa, pero es lo que **todos** saben hablar.

## La pregunta

El capítulo anterior acabó en el trabajo, con un programa en Python que nadie va a tirar.

¿Cómo se hablan dos programas escritos en idiomas distintos? ¿Puede Python usar tu función de Rust, y Rust usar una de C?

## La idea

Los programas también tienen su inglés de la torre de control: **el idioma de C**. Python sabe hablarlo, porque está escrito en C. Rust, también.

Y es igual de pobre. Por la frontera solo cruzan **números** y **direcciones**. Nada de `String`, `Vec` ni `Option`; nada de dueños ni de préstamos.

Para hablarlo, Rust necesita tres cosas:

| | Qué es | En la torre |
|---|---|---|
| `extern "C"` | Esta función habla el idioma común | Hablar en inglés de aviación |
| `#[unsafe(no_mangle)]` | Su nombre se escribe tal cual | Decir el indicativo, sin apodos |
| Una `cdylib` | Una biblioteca que pueden cargar los demás | Tener una frecuencia de radio |

## Construcción

### 1 · Un nombre que se entienda

Esta es una biblioteca con dos funciones. Una lleva el letrero, y la otra no:

```text
#[unsafe(no_mangle)]
pub extern "C" fn doble(n: i32) -> i32 {
    n * 2
}

pub extern "C" fn triple(n: i32) -> i32 {
    n * 3
}
```

Se compila como una biblioteca que otros pueden cargar:

```text
$ rustc --edition 2024 --crate-type cdylib frontera.rs
```

Y sale `libfrontera.so` (en Windows sería un `.dll`, y en Mac un `.dylib`). Si le preguntas qué ofrece a los de fuera, con `nm -D`, contesta:

```text
doble
```

Ni rastro de `triple`. Para Rust es una función como otra cualquiera, con un nombre que se inventa él (algo como `_RNvCs…_8frontera6triple`, porque en un programa puede haber muchos `triple`, cada uno en su módulo), y no la ha sacado a la puerta. Con `no_mangle` le pides que deje el nombre tal cual, para que desde fuera se pueda llamar.

Fíjate en que el letrero lleva `unsafe`: si dos bibliotecas tuvieran una función `doble`, chocarían. Y eso, el compilador no lo puede comprobar.

### 2 · Python llama a la puerta

Desde Python, la puerta se abre con `ctypes`, que viene de serie:

```text
import ctypes

r = ctypes.CDLL("./libfrontera.so")
print(r.doble(21))
```

Escribe 42. Pero no siempre sale tan bien.

:::{tip} Predice
Antes de avanzar cada llamada, adivina qué escribirá Python.
:::

```{anywidget} ../widgets/frontera.mjs
{"config":{"titulo":"Lo que cruza la frontera","etiqueta":"ctypes","idea":"Python llama a una función de Rust. Elige una llamada y avanza: verás qué bytes salen, qué entiende Rust y qué vuelve.","rust":["#[unsafe(no_mangle)]","pub extern \"C\" fn doble(n: i32) -> i32 {","    n * 2","}"],"llamadas":[{"boton":"doble(21)","python":["import ctypes","r = ctypes.CDLL(\"./libfrontera.so\")","print(r.doble(21))"],"pasos":[{"narr":"Python no sabe nada de `doble`: ni qué recibe ni qué devuelve. Así que **supone** lo más sencillo: un entero de C, que mide 4 bytes."},{"ida":[["15","00","00","00"]],"idaTxt":"el 21, en 4 bytes","narr":"Mete el 21 en 4 bytes y lo deja en la frontera. Ojo, que van al revés: el byte pequeño, primero (capítulo 2)."},{"entiende":"n = 21","narr":"Rust recoge esos 4 bytes y los lee como un `i32`: 21. Hasta aquí, todo encaja, porque Python ha supuesto justo lo que era."},{"vuelta":["2a","00","00","00"],"vueltaTxt":"el 42","sale":"42","narr":"Rust deja el resultado en la frontera, y Python lo convierte en uno de sus números. Escribe `42`."}]},{"boton":"doble(4294967301)","python":["import ctypes","r = ctypes.CDLL(\"./libfrontera.so\")","print(r.doble(4294967301))"],"pasos":[{"narr":"Ahora, un número muy grande. Python vuelve a suponer que `doble` recibe 4 bytes."},{"ida":[["05","00","00","00"]],"idaTxt":"solo caben los 4 bytes de abajo","narr":"Pero 4 294 967 301 no cabe en 4 bytes. Python se queda con los cuatro de abajo, que son un 5, y **no avisa**."},{"entiende":"n = 5","narr":"Rust recibe un 5. No tiene manera de saber que le querían decir otra cosa."},{"vuelta":["0a","00","00","00"],"vueltaTxt":"el 10","sale":"10","mal":true,"narr":"Y Python escribe `10`, tan tranquilo. Es el error más peligroso: el que no da ningún error."}]},{"boton":"doble(2.5)","python":["import ctypes","r = ctypes.CDLL(\"./libfrontera.so\")","print(r.doble(2.5))"],"pasos":[{"narr":"Ahora, un número con decimales."},{"ida":[],"sale":"ArgumentError: argument 1: TypeError: Don't know how to convert parameter 1","mal":true,"narr":"Python no sabe cómo convertir un decimal en un entero de C, y se niega: `ArgumentError`. Esta vez, al menos, avisa. No ha cruzado nada."}]},{"boton":"media(7.0, 8.0)","rust":["#[unsafe(no_mangle)]","pub extern \"C\" fn media(a: f64, b: f64) -> f64 {","    (a + b) / 2.0","}"],"python":["import ctypes","r = ctypes.CDLL(\"./libfrontera.so\")","r.media.argtypes = [ctypes.c_double, ctypes.c_double]","print(r.media(7.0, 8.0))"],"pasos":[{"narr":"Para que no vuelva a pasar, le decimos a Python qué recibe `media`: dos `c_double`, decimales de 8 bytes. Lo que devuelve, se nos ha olvidado."},{"ida":[["00","00","00","00","00","00","1c","40"],["00","00","00","00","00","00","20","40"]],"idaTxt":"el 7.0 y el 8.0","narr":"Ahora sí: cruzan dos decimales, de 8 bytes cada uno."},{"entiende":"a = 7.0, b = 8.0","narr":"Rust los lee bien, y calcula 7.5."},{"vuelta":["00","00","00","00","00","00","1e","40"],"vueltaTxt":"el 7.5, en el cajón de los decimales","narr":"Y deja el 7.5 donde se dejan los decimales: en un **cajón** del procesador. Los enteros se dejan en otro."},{"sale":"2","mal":true,"narr":"Python, que no sabe que la respuesta es un decimal, mira en el cajón **de los enteros**, y escribe lo que haya allí. En mi ordenador, un `2`. Se arregla con una línea más: `r.media.restype = ctypes.c_double`."}]},{"boton":"divide(7, 0)","rust":["#[unsafe(no_mangle)]","pub extern \"C\" fn divide(a: i32, b: i32) -> i32 {","    a / b","}"],"python":["import ctypes","r = ctypes.CDLL(\"./libfrontera.so\")","print(r.divide(7, 0))","print(\"sigo aquí\")"],"pasos":[{"narr":"Por último, una división entre cero. Python no tiene ni idea de que eso no se puede hacer."},{"ida":[["07","00","00","00"],["00","00","00","00"]],"idaTxt":"el 7 y el 0","narr":"Cruzan un 7 y un 0."},{"entiende":"a = 7, b = 0: ¡pánico!","narr":"Rust intenta dividir y entra en **pánico**. Normalmente, un pánico deshace las funciones una a una hasta llegar a `main`. Pero aquí no hay `main` de Rust: lo que hay más abajo es Python."},{"vuelta":[],"sale":"Aborted: Python se ha caído entero","mal":true,"narr":"Un pánico **no puede cruzar** la frontera. Así que Rust para el proceso entero, en el acto. Y el proceso era Python: con sus ventanas, sus gráficos y lo que no hubieras guardado. Nunca llega a escribir `sigo aquí`."}]}]}}
```

Las cuatro sorpresas tienen la misma causa: **Python no ha podido leer la firma de la función**. Lo que viaja por la frontera son bytes sueltos, sin etiqueta. Así que Python supone, y lo que supone no siempre es verdad.

Por eso, la buena costumbre es hacer como el piloto: **repetir la orden**. Antes de llamar, se le dice a Python qué recibe la función y qué devuelve:

```text
r.media.argtypes = [ctypes.c_double, ctypes.c_double]
r.media.restype = ctypes.c_double
```

Y no hay manera de comprobar que lo que le dices es verdad. Si te equivocas, nadie te avisará.

### 3 · Ahora, al revés: Rust llama a C

Llamar a C desde Rust es lo mismo, pero del otro lado. En C hay una función, `abs`, que quita el signo a un número. Para usarla, hay que decirle a Rust cómo es:

```rust
unsafe extern "C" {
    fn abs(n: i32) -> i32;
}

fn main() {
    println!("{}", abs(-7));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/24-frontera-1.json","config":{"etiqueta":"E0133","idea":"Rust sabe que abs existe, pero no puede ver lo que hay dentro.","titulo":"Una función de C","traduce":{"call to unsafe function":"aquí se llama a una función peligrosa","call to unsafe function `abs` is unsafe and requires unsafe block":"llamar a `abs` es peligroso, y hay que hacerlo dentro de un `unsafe`"}}}
```

Rust no puede leer el código de `abs`: está en otra biblioteca, escrita en otro idioma. Solo tiene **tu palabra** de cómo es. Por eso, cualquier función de fuera es peligrosa, y llamarla se firma.

Pero hay funciones que no pueden hacer daño con ningún número. Para esas, quien escribe la declaración firma **una vez**, y escribe `safe fn`:

```rust
unsafe extern "C" {
    safe fn abs(n: i32) -> i32;
}

fn main() {
    let frio = -7;
    let grados = abs(frio);
    println!("{grados}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/24-frontera-2.json","config":{"etiqueta":"safe fn","idea":"Esta vez, quien la declara firma que abs es segura con cualquier número.","titulo":"Con la firma puesta"}}
```

Es el interruptor del capítulo 21: la firma está **en un solo sitio**, y quien la usa no tiene que preocuparse.

### 4 · Un texto es una dirección

¿Y si quieres pasarle un texto a C? Un texto no cruza. Lo que cruza es **dónde empieza**.

¿Y dónde acaba? En C, un texto acaba donde encuentra un byte que vale cero, el `\0`. Por eso, para saber cuánto mide, hay que recorrerlo entero. Es lo que hace `strlen`:

```rust
use std::ffi::c_char;

unsafe extern "C" {
    unsafe fn strlen(p: *const c_char) -> usize;
}

fn main() {
    let texto = b"hola\0que tal\0";
    let p = texto.as_ptr() as *const c_char;
    let n = unsafe { strlen(p) };
    println!("{n}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/24-frontera-3.json","config":{"etiqueta":"strlen","idea":"En texto hay dos frases. Cada una acaba con un \\0, como en C.","titulo":"Contar hasta el cero"}}
```

Cuatro. Se para en el primer cero, y lo de detrás no lo ve. ¿Y si no hubiera ningún cero? Seguiría leyendo, trastero tras trastero, hasta encontrar uno por casualidad. Por eso `strlen` es `unsafe fn`: es tu firma la que promete que el cero está.

En Rust, un texto lleva apuntado cuánto mide (capítulo 8), y no tiene ningún cero al final. Para dárselo a C hay que hacerle uno a su manera, con `CString`, o escribirlo así desde el principio: `c"hola"`.

### 5 · Una lista son dos papeles

Con las listas pasa lo mismo: cruzan **dónde empiezan** y **cuántos elementos tienen**, en dos papeles separados. Es un trozo del capítulo 8, desmontado.

Del lado de Rust, lo primero que se hace es volver a montarlo:

```rust
#[unsafe(no_mangle)]
pub unsafe extern "C" fn suma(p: *const i32, n: usize) -> i32 {
    // SAFETY: quien llama promete que en p hay n números.
    let notas = unsafe { std::slice::from_raw_parts(p, n) };
    let mut total = 0;
    for nota in notas {
        total += nota;
    }
    total
}

fn main() {
    let lista = [7, 8, 9];
    let total = unsafe { suma(lista.as_ptr(), 3) };
    println!("{total}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/24-frontera-4.json","config":{"etiqueta":"suma","idea":"main hace de Python: le pasa a suma una dirección y un número.","titulo":"Un trozo, en dos papeles"}}
```

Fíjate en la forma: la firma es fea, con sus punteros crudos, pero desde la línea 4 vuelves a estar en casa. Un trozo de verdad, y el inspector vigilando otra vez.

Desde Python se llama así:

```text
r.suma.argtypes = [ctypes.POINTER(ctypes.c_int), ctypes.c_size_t]
notas = (ctypes.c_int * 3)(7, 8, 9)
print(r.suma(notas, 3))
```

### 6 · ¿Quién recoge la mesa?

Los dueños tampoco cruzan la frontera. Si Rust le da a Python algo que vive en el montón, ¿quién lo devuelve?

:::{tip} Predice
`nueva` pide una hucha en el montón y le pasa a `main` su dirección. Al acabar el programa, ¿se devuelve?
:::

```rust
pub struct Hucha {
    monedas: u32,
}

#[unsafe(no_mangle)]
pub extern "C" fn nueva() -> *mut Hucha {
    Box::into_raw(Box::new(Hucha { monedas: 0 }))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn mete(h: *mut Hucha, n: u32) {
    unsafe {
        (*h).monedas += n;
    }
}

fn main() {
    let h = nueva();
    unsafe {
        mete(h, 5);
    }
    println!("listo");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/24-frontera-5.json","config":{"etiqueta":"into_raw","idea":"main hace de Python: pide una hucha, mete 5 monedas… y se va.","titulo":"¿Quién recoge la mesa?"}}
```

No. `into_raw` saca la hucha de su `Box`, y desde ese momento **no tiene dueño**: es una dirección en un papel (capítulo 21). Nadie la va a devolver por su cuenta.

¿La devuelve Python? No sabe. Para él, `h` es un número. ¿Y si le pide a C que la libere, con `free`? Tampoco: quien la pidió fue Rust, y cada uno devuelve los trasteros **en su propia ventanilla**.

La norma es la de siempre en los restaurantes: **quien saca el plato, lo recoge**. La biblioteca pone una función para eso:

```text
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tira(h: *mut Hucha) {
    unsafe { drop(Box::from_raw(h)) }
}
```

`from_raw` vuelve a meter la hucha en un `Box`, y el `Box` hace lo que sabe: al acabar, la devuelve. Ahora solo falta que Python se acuerde de llamarla, una vez y solo una. Eso tampoco lo vigila nadie.

### 7 · Un susto no cruza

En el visualizador del apartado 2, una división entre cero tiraba **Python entero**. Para que no pase, todo lo que pueda salir mal hay que convertirlo en un número, como se hace en C:

```text
#[unsafe(no_mangle)]
pub unsafe extern "C" fn divide(a: i32, b: i32, sale: *mut i32) -> i32 {
    if b == 0 {
        return 1;                  // 1: no se puede
    }
    unsafe { *sale = a / b };
    0                              // 0: todo bien
}
```

El resultado viaja por un papel, y lo que devuelve la función solo dice si ha ido bien. Así funcionan miles de bibliotecas de C. Funciona, pero hay que comprobar el número cada vez, y nadie te obliga a hacerlo.

### 8 · Un intérprete: PyO3

Todo esto es mucho trabajo y muy delicado. Así que alguien ha escrito un intérprete: [PyO3](https://github.com/PyO3/pyo3), un crate que traduce **todo lo demás**. Con él, tu función se escribe en Rust de siempre:

```text
#[pyfunction]
fn suma(notas: Vec<i32>) -> i32 {
    notas.iter().sum()
}
```

Y desde Python se llama como cualquier otra cosa: `calc.suma([7, 8, 9])`. Fíjate en lo que hace el intérprete cuando las cosas se tuercen:

| Desde Python | Con `ctypes` | Con PyO3 |
|---|---|---|
| `suma("hola")` | Cruza cualquier cosa | `TypeError` |
| Un número que no cabe | Se recorta, sin avisar | `OverflowError` |
| Un pánico en Rust | Python se cae entero | `PanicException`, que se puede capturar |
| Quién devuelve la lista | Tú, a mano | Se encarga él |

Detrás siguen cruzando números y direcciones, pero ya no los ves tú. Lo usaremos a lo grande en el último capítulo, el 27.

### 9 · ¿Merece la pena?

Lo he medido en mi ordenador, con PyO3. Esta cuenta da diez millones de vueltas:

```text
sum(n * n % 7 for n in range(10_000_000))
```

En Python tarda unos **0,6 segundos**. La misma función escrita en Rust tarda **0,011**: unas **cincuenta veces menos**.

Ahora, al revés. Un millón de veces `doble(n)`. En Python, 0,07 segundos. Pidiéndoselo a Rust por `ctypes`, de uno en uno: **0,24**. ¡Más del triple!

La frontera tiene **aduana**. Cruzarla cuesta mucho más que multiplicar por dos. Así que no se cruza para cada cosita: se cruza **una vez**, con todo el trabajo, y se vuelve con el resultado.

Es lo que han hecho muchas bibliotecas de Python que usa todo el mundo, como Polars o Pydantic, o el corrector Ruff. Por fuera son Python. Por dentro, Rust.

::::{div}
:class: afondo
### 10 · El orden de los campos

Si lo que cruza es un `struct`, entra un problema más. En el capítulo 9 vimos que Rust **reordena los campos** para que ocupen menos. C no lo hace nunca: los deja en el orden en que se escribieron. Si cada uno los coloca a su manera, se leerán los campos de otro.

```rust
struct Mezcla {
    a: u8,
    b: u32,
    c: u8,
}

#[repr(C)]
struct MezclaC {
    a: u8,
    b: u32,
    c: u8,
}

fn main() {
    let uno = Mezcla { a: 1, b: 2, c: 3 };
    let dos = MezclaC { a: 1, b: 2, c: 3 };
    println!("{} {}", size_of_val(&uno), size_of_val(&dos));
    println!("{}", uno.a + uno.c + dos.a + dos.c);
    println!("{}", uno.b + dos.b);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/24-frontera-6.json","config":{"etiqueta":"repr(C)","idea":"Los mismos tres campos, en el mismo orden. Solo cambia una línea.","titulo":"El orden de los campos"}}
```

Con `#[repr(C)]`, el `struct` se coloca como lo haría C, huecos incluidos: 12 bytes en vez de 8. Es lo que hay que poner a todo lo que vaya a cruzar.

Y si se te olvida, el compilador te avisa: un `struct` sin `repr(C)`, un `String` o un `Vec` en una función `extern "C"` dan un aviso, `improper_ctypes_definitions`: «no es seguro para cruzar».

### 11 · Que te llamen a ti

La frontera también se cruza hacia atrás: Python le puede pasar a Rust **una función suya**, para que Rust la llame. Por la frontera viaja la dirección de la función:

```text
#[unsafe(no_mangle)]
pub extern "C" fn aplica(f: extern "C" fn(i32) -> i32, n: i32) -> i32 {
    f(f(n))
}
```

```text
TIPO = ctypes.CFUNCTYPE(ctypes.c_int, ctypes.c_int)
mas_uno = TIPO(lambda n: n + 1)
print(r.aplica(mas_uno, 5))
```

Escribe 7. Rust ha llamado dos veces a una closure de Python, y cada vez la frontera se ha cruzado de ida y de vuelta.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| El idioma común | Lo habla con `extern "C"` | Es el suyo | Lo habla con `ctypes` |
| Un texto | Una dirección, y un cero al final | Una dirección, y un cero al final | `ctypes.c_char_p` |
| Si algo sale mal | Un número, y no un pánico | Un número | Una excepción, si la traduce alguien |
| Quién devuelve los trasteros | Quien los pidió | Quien los pidió | Quien los pidió |

Python habla C desde que nació: está escrito en C, y por eso puede cargar bibliotecas de cualquier lenguaje que sepa hablarlo.
:::

## Conexiones

- **Matemáticas.** Si tienes que elevar una matriz a 100, no la multiplicas cien veces. Pasas a la base en la que es **diagonal**, elevas cada número de la diagonal, y vuelves: $A^{100} = P\,D^{100}\,P^{-1}$. Cambiar de base cuesta, así que se hace una vez a la ida y otra a la vuelta, y todo el trabajo, allí. Es el apartado 9.
- **Los Rodeos, 1977.** En el aeropuerto de Tenerife Norte, un copiloto dijo por radio *we are now at takeoff*, «estamos ahora en despegue», y la torre entendió que estaban en la cabecera de la pista, esperando. No era así: el avión ya corría por la pista, y se encontró con otro. Murieron 583 personas, y es [el peor accidente de la historia de la aviación](https://en.wikipedia.org/wiki/Tenerife_airport_disaster). Desde entonces, la palabra *takeoff* solo se usa para autorizar el despegue. Un idioma común no basta. Hace falta que **cada palabra quiera decir una sola cosa**.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"python","ruta":"/capitulos/modulos","texto":"El otro lado de la frontera: a Python le da igual si un módulo está escrito en Python, en C o en Rust."},
{"libro":"c","ruta":"/capitulos/punteros","texto":"El idioma común, en su casa: aquí todo son direcciones y números."},
{"libro":"julia","ruta":"/capitulos/rendimiento#llamar-a-c","texto":"Julia llama a C sin intérprete: con ccall, una sola línea."},
{"libro":"go","ruta":"/capitulos/medir#id-9-cruzar-a-c-cgo","texto":"Su puerta a C se llama cgo. Y cruzarla, como aquí, cuesta."}
]}
```

## La grieta

«Unas cincuenta veces menos», he dicho. Y «más del triple», un poco más arriba.

¿Cómo lo sé? He ejecutado los programas una vez y he mirado el reloj. Pero ¿y si esa vez el ordenador estaba ocupado con otra cosa? ¿Y si el compilador se dio cuenta de que el resultado no se usaba y se saltó el trabajo? ¿Y si cambia de un día para otro?

Hemos dado cifras **sin medirlas bien**. ¿Cómo se mide, de verdad, lo rápido que va un programa?

## Ejercicios

1. **¿Cruza?** ¿Cuáles de estos tipos pueden ir en una función `extern "C"`? (a) `i32`; (b) `f64`; (c) `String`; (d) `*const u8`; (e) `Vec<i32>`; (f) `bool`.

2. **Sin letrero.** Python dice `AttributeError: undefined symbol: triple`, y la función está en la biblioteca. ¿Qué falta?

3. **Diez años.** Python llama a `doble(1500000000)`. Con la biblioteca compilada sin `-O`, Python se cae entero. Con `-O`, escribe `-1294967296`. ¿Qué ha pasado en cada caso?

4. **Un plato que ya no existe.** ¿Qué tiene de malo esta función?

   ```text
   #[unsafe(no_mangle)]
   pub extern "C" fn siete() -> *const i32 {
       let x = 7;
       &raw const x
   }
   ```

5. **La aduana.** Un compañero quiere sumar diez millones de números de una lista de Python, y llama a una función de Rust **por cada uno**: `total = r.suma_uno(total, n)`. ¿Irá más rápido que en Python? ¿Qué le propondrías?

6. **Una lista vacía.** ¿Qué pasa si Python llama a `suma` con una lista vacía, `n = 0`? ¿Y con `n = 5` y una lista de 3?

::::{div}
:class: afondo
7. **Contar vocales.** Escribe `vocales(p: *const c_char) -> usize`, que reciba un texto de C y cuente sus vocales. Pista: `std::ffi::CStr::from_ptr(p)` monta un `&CStr`, que sabe dónde acaba, y `to_bytes()` te da sus bytes.

8. **Una hucha que se recoge sola.** En Python, `with` sirve para que algo se recoja al salir de un bloque, pase lo que pase. Escribe en Python una clase `Hucha` que llame a `nueva` al crearse y a `tira` al salir del `with`. ¿Qué ventaja tiene sobre llamar a `tira` a mano?
::::

## Solucionario

1. (a), (b), (d) y (f). Son números o direcciones, y C tiene los mismos. (c) y (e) no: un `String` son tres piezas, con un dueño, y C no sabe nada de eso. El compilador avisa: `not FFI-safe`.
2. `#[unsafe(no_mangle)]`. Sin él, la función tiene un nombre inventado por Rust y no está a la vista. Python busca `triple`, y no la encuentra.
3. Tres mil millones no caben en un `i32`. Sin `-O`, Rust lo comprueba y entra en pánico, y el pánico no puede cruzar la frontera: se cae todo (apartado 7). Con `-O`, no lo comprueba y da la vuelta (capítulo 3). Las dos cosas son malas, pero la segunda es peor: no se nota.
4. `x` vive en la pila de `siete`, y cuando `siete` termina, su marco desaparece. Python recibe la dirección de un sitio que ya es de otro: es el papel viejo del capítulo 21. Hay que pedir sitio en el montón (con `Box::into_raw`) y dar también la función para devolverlo.
5. Irá **más lento**: cruza la frontera diez millones de veces (apartado 9). Que le pase la lista entera, con `suma(p, n)`, y que cruce una sola vez.
6. Con `n = 0`, `from_raw_parts` monta un trozo vacío y sale 0: no se lee nada. Eso sí, la dirección tiene que ser buena, aunque no se use. Con `n = 5` y 3 elementos, se leen dos números que no son de la lista: **comportamiento indefinido**. Quien llama había prometido que en `p` había `n` números, y ha mentido.

::::{div}
:class: afondo
7. Una manera:

   ```text
   #[unsafe(no_mangle)]
   pub unsafe extern "C" fn vocales(p: *const c_char) -> usize {
       // SAFETY: quien llama promete que p es un texto que acaba en cero.
       let texto = unsafe { CStr::from_ptr(p) };
       texto.to_bytes().iter().filter(|b| b"aeiou".contains(*b)).count()
   }
   ```

   Ojo: así solo cuenta las vocales sin tilde. Las letras con tilde ocupan dos bytes (capítulo 8).

8. Una manera:

   ```text
   class Hucha:
       def __enter__(self):
           self.h = r.nueva()
           return self
       def __exit__(self, *_):
           r.tira(self.h)
   ```

   Con `r.nueva.restype = ctypes.c_void_p` y `r.tira.argtypes = [ctypes.c_void_p]`: una dirección mide 8 bytes, y no 4. La ventaja es que `__exit__` se llama **también si hay un error** en medio. Es el `drop` de Rust, hecho a mano.
::::
