---
title: "Proyecto: un módulo rápido para Python"
subtitle: Cambiar el motor sin tocar el volante
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

Cuando a un coche le cambian el motor por uno mejor, el conductor no tiene que aprender nada. El volante está en el mismo sitio, los pedales también, y la llave arranca igual. Lo único que nota es que el coche corre más.

Muchas bibliotecas de Python que se usan a diario están hechas así. Por fuera son Python: se instalan con `pip` y se usan con `import`. Por dentro, el motor está escrito en otro lenguaje. NumPy lleva el suyo en C. Y cada vez más llevan uno en Rust: el núcleo de Pydantic, que comprueba los datos de medio mundo, o Polars, que hace lo mismo que pandas, más deprisa.

## La pregunta

En el capítulo 26, contar las palabras del *Quijote* le costaba a Python unos 0,3 segundos, y a Rust, menos de 30 milésimas. En el 24, Python ya llamaba a funciones de Rust, pero a mano, con ctypes, y solo podían cruzar números y direcciones.

¿Cómo se convierte el contador de Rust en un módulo de verdad, que Python use con un `import` como cualquier otro? ¿Que reciba un `str` de Python y devuelva un `dict` de Python? ¿Qué pasa en la frontera con un texto de 2 MB, con los errores, con los hilos? ¿Y cuánto se gana al final?

## La idea

Dos herramientas hacen el trabajo:

- **PyO3** es una biblioteca de Rust que hace de **aduana**. Escribes funciones normales de Rust con una etiqueta, `#[pyfunction]`, y PyO3 escribe por ti todo lo que en el capítulo 24 hacías a mano: comprobar los tipos, convertirlos y convertir los errores.
- **maturin** es la herramienta que compila el módulo y lo empaqueta como un paquete de Python, de los que se instalan con `pip`.

En la aduana, cada cosa se convierte así:

| De Python | A Rust | Y de vuelta |
|---|---|---|
| `str` | `&str`, prestado y sin copiar | `String` → `str` nuevo |
| `int` | `usize`, `u32`, `i64`…, si cabe | `u32` → `int` |
| `dict` | `HashMap` | `HashMap` → `dict` nuevo |
| `list` | `Vec` | `Vec<(String, u32)>` → lista de tuplas |
| | `Err(…)` | → la excepción que digas |
| | Un pánico | → `PanicException` |

Lo que entra se **presta** cuando se puede. Lo que sale se **crea**: Python necesita objetos suyos. Y ahí, como en toda aduana, se paga.

## Construcción

### 1 · Un módulo de verdad

Un módulo de PyO3 es un crate de Cargo (capítulo 22) que se compila como biblioteca para otros lenguajes, igual que en el capítulo 24:

```text
$ cargo new --lib palabras
$ cd palabras
$ cargo add pyo3
```

Y en su `Cargo.toml`, que la biblioteca sea de las que se cargan desde fuera:

```text
[lib]
crate-type = ["cdylib"]
```

El código es el contador del capítulo 26, con tres etiquetas. `#[pymodule]` dice que el `mod` es un módulo de Python. `#[pyfunction]`, qué funciones se ven desde Python. Y los comentarios con tres barras, `///`, se convierten en la ayuda de Python: lo que escribe `help(palabras.cuenta)`.

```text
use pyo3::prelude::*;

/// Contar palabras, con el motor en Rust.
#[pymodule]
mod palabras {
    use pyo3::exceptions::PyValueError;
    use pyo3::prelude::*;
    use std::collections::HashMap;

    fn trozos(texto: &str) -> HashMap<&str, u32> {
        let mut veces = HashMap::new();
        for p in texto
            .split(|c: char| !c.is_alphabetic())
            .filter(|p| !p.is_empty())
        {
            *veces.entry(p).or_insert(0) += 1;
        }
        veces
    }

    /// Cuántas veces sale cada palabra, en minúsculas.
    #[pyfunction]
    fn cuenta(texto: &str) -> HashMap<String, u32> {
        let minusculas = texto.to_lowercase();
        trozos(&minusculas)
            .into_iter()
            .map(|(p, n)| (p.to_string(), n))
            .collect()
    }
}
```

`trozos` no lleva etiqueta: es del obrador, no del mostrador (capítulo 22). Python no la ve.

Para compilarlo e instalarlo, maturin, dentro de un entorno virtual de Python:

```text
$ python3 -m venv .venv
$ source .venv/bin/activate
$ pip install maturin
$ maturin develop --release
```

Y desde Python, como cualquier otro módulo:

```text
>>> import palabras
>>> cuenta = palabras.cuenta(open("quijote.txt", encoding="utf-8").read())
>>> cuenta["quijote"]
2241
>>> type(cuenta)
<class 'dict'>
```

Un `dict` de Python, con las 22 943 palabras, igual que el que da `Counter`: lo he comprobado palabra por palabra. El conductor no ha notado nada. ¿Y el motor?

:::{tip} Predice
En el capítulo 26, Rust contaba el libro en unos 27 milisegundos, y Python, en unos 280. Llamando a Rust desde Python, ¿cuánto crees que tardará?
:::

```{anywidget} ../widgets/medidas.mjs
{"archivo":"datos/medidas/27-modulo-1.json","config":{"etiqueta":"el motor","titulo":"El mismo coche, otro motor","idea":"Las dos maneras cuentan el Quijote entero y dan el mismo resultado. Cada barra, cuántas de las 31 veces tardaron eso.","rayas":["mediana"],"notas":{"Python, con Counter":"La versión del capítulo 26: Python mira las letras una a una, y Counter cuenta.","Rust, desde Python":"Una línea de Python, palabras.cuenta(texto), y el trabajo lo hace Rust. Lo que tarda incluye cruzar la aduana en los dos sentidos."}}}
```

Unos **275 milisegundos** frente a unos **35**: casi ocho veces menos. No son las diez del capítulo 26, porque ahora hay que pagar la aduana. Eso es lo que mira el apartado 3.

### 2 · La aduana, de cerca

El módulo tiene más funciones. `mas_comunes(texto, n)` devuelve las `n` palabras que más salen, y `primera(texto)`, la primera palabra del texto. Esta última tiene un fallo a propósito.

:::{tip} Predice
En el capítulo 24, con ctypes, `doble(4294967301)` devolvía un 10 sin avisar. ¿Qué crees que pasará ahora si le pasas a `cuenta` algo que no es un `str`?
:::

```{anywidget} ../widgets/frontera.mjs
{"config": {"titulo": "La aduana de PyO3", "etiqueta": "PyO3", "idea": "Python llama al módulo de Rust. Elige una llamada y avanza: verás qué cruza, qué entiende Rust y qué vuelve.", "pyrotulo": "con import", "rsrotulo": "el módulo", "rust": ["#[pyfunction]", "fn cuenta(texto: &str) -> HashMap<String, u32> {", "    let minusculas = texto.to_lowercase();", "    trozos(&minusculas)", "        .into_iter()", "        .map(|(p, n)| (p.to_string(), n))", "        .collect()", "}"], "llamadas": [{"boton": "cuenta(\"¡Él, SEÑOR! Él\")", "python": ["import palabras", "print(palabras.cuenta(\"¡Él, SEÑOR! Él\"))"], "pasos": [{"narr": "Python llama a `cuenta` con un `str`. Esta vez Python no tiene que suponer nada, como con ctypes: PyO3 ha dejado escrito qué espera cada función."}, {"ida": [["str"]], "idaTxt": "prestado, en UTF-8: no se copia", "narr": "PyO3 comprueba que sea un `str` y le pide a Python su texto en UTF-8. Rust lo recibe como `&str`: un **préstamo** del propio objeto de Python. El texto no se copia, aunque fuera el *Quijote* entero."}, {"entiende": "texto = \"¡Él, SEÑOR! Él\"", "narr": "Rust cuenta como en el capítulo 26: pasa el texto a minúsculas y cuenta los trozos."}, {"vuelta": ["dict", "str", "int", "str", "int"], "vueltaTxt": "un dict nuevo, con sus claves y sus números", "sale": "{'él': 2, 'señor': 1}", "narr": "Rust devuelve un `HashMap<String, u32>`, y PyO3 lo convierte en un `dict` de Python. Para eso crea cada clave como un `str` de Python y cada número como un `int`. Aquí son pocos. Con el *Quijote*, uno por cada una de sus 22 943 palabras distintas, y su número. Y el orden de las claves puede cambiar de una vez a otra: un `HashMap` no guarda ninguno."}]}, {"boton": "cuenta(b\"hola\")", "python": ["import palabras", "print(palabras.cuenta(b\"hola\"))"], "pasos": [{"narr": "Ahora, `b\"hola\"`: unos bytes, que no son un `str`."}, {"ida": [], "sale": "TypeError: 'bytes' object is not an instance of 'str'", "mal": true, "narr": "PyO3 lo comprueba **antes** de llamar a Rust, y se niega con una excepción de Python. No cruza nada. Compáralo con el `doble(4294967301)` del capítulo 24, que pasaba sin un aviso."}]}, {"boton": "cuenta(\"\\ud800\")", "python": ["import palabras", "print(palabras.cuenta(\"\\ud800 hola\"))"], "pasos": [{"narr": "Un `str` raro: empieza por `\\ud800`, medio carácter de los que Python deja guardar y UTF-8 no."}, {"ida": [], "sale": "UnicodeEncodeError: 'utf-8' codec can't encode character '\\ud800' in position 0: surrogates not allowed", "mal": true, "narr": "Es un `str`, pero no se puede escribir en UTF-8. Y un `&str` de Rust siempre es UTF-8: es la promesa del capítulo 26. PyO3 la cumple en la frontera, y Python recibe un error suyo."}]}, {"boton": "mas_comunes(\"sí\", 0)", "rust": ["#[pyfunction]", "fn mas_comunes(texto: &str, n: usize) -> PyResult<Vec<(String, u32)>> {", "    if n == 0 {", "        return Err(PyValueError::new_err(\"n tiene que ser al menos 1\"));", "    }", "    // … cuenta, ordena y devuelve las n primeras", "}"], "python": ["import palabras", "print(palabras.mas_comunes(\"sí\", 0))"], "pasos": [{"narr": "`mas_comunes` recibe un texto y cuántas palabras quieres. ¿Y si pides 0?"}, {"ida": [["str"], ["int"]], "idaTxt": "el texto, prestado, y el 0, que cabe en un usize", "entiende": "texto = \"sí\", n = 0", "narr": "El 0 es un número válido para un `usize`, así que cruza. Pero no tiene sentido pedir cero palabras."}, {"vuelta": ["ValueError"], "vueltaTxt": "el Err se convierte en una excepción", "sale": "ValueError: n tiene que ser al menos 1", "mal": true, "narr": "La función devuelve un `Err` (capítulo 12) con un `PyValueError`, y PyO3 lo convierte en un `ValueError` de Python, con tu mensaje. Para quien llama desde Python, es un error como cualquier otro."}]}, {"boton": "mas_comunes(\"sí\", -1)", "rust": ["#[pyfunction]", "fn mas_comunes(texto: &str, n: usize) -> PyResult<Vec<(String, u32)>> {", "    if n == 0 {", "        return Err(PyValueError::new_err(\"n tiene que ser al menos 1\"));", "    }", "    // … cuenta, ordena y devuelve las n primeras", "}"], "python": ["import palabras", "print(palabras.mas_comunes(\"sí\", -1))"], "pasos": [{"narr": "Ahora, −1."}, {"ida": [], "sale": "OverflowError: can't convert negative int to unsigned", "mal": true, "narr": "Un `usize` no tiene negativos. PyO3 hace la conversión con cuidado, como el `try_from` del capítulo 3, y se niega antes de llamar a Rust. Tu `if n == 0` ni se llega a mirar."}]}, {"boton": "primera(\"1605\")", "rust": ["#[pyfunction]", "fn primera(texto: &str) -> String {", "    let minusculas = texto.to_lowercase();", "    let p = minusculas", "        .split(|c: char| !c.is_alphabetic())", "        .find(|p| !p.is_empty());", "    p.unwrap().to_string()", "}"], "python": ["import palabras", "print(palabras.primera(\"1605\"))"], "pasos": [{"narr": "`primera` tiene un fallo a propósito: no ha pensado en un texto sin palabras."}, {"ida": [["str"]], "idaTxt": "prestado", "entiende": "texto = \"1605\"", "narr": "`find` no encuentra ninguna palabra y devuelve `None`. Y `unwrap` entra en pánico."}, {"vuelta": ["PanicException"], "vueltaTxt": "PyO3 atrapa el pánico antes de que cruce", "sale": "PanicException: called `Option::unwrap()` on a `None` value", "mal": true, "narr": "Un pánico no puede cruzar a Python: sería deshacer la pila de un lenguaje desde otro (capítulo 24). PyO3 lo atrapa en la frontera y lo convierte en una excepción, `PanicException`. Pero ojo: no es un `Exception`, y un `except Exception` **no la atrapa**. Un pánico es un fallo del programa, no un error de quien lo usa."}]}]}}
```

Ni una llamada mala llega a hacer daño. La aduana de PyO3 comprueba cada cosa que entra, igual que el compilador comprueba cada cosa que escribes. Lo que en el capítulo 24 era tu responsabilidad, repetir la orden con `argtypes`, ahora lo hace la firma de la función. `fn cuenta(texto: &str)` es la orden, y PyO3 la cumple.

Los errores tienen dos caminos, y conviene elegir bien:

- Si el **problema es de quien llama**, como pedir cero palabras, devuelve un `Err` con la excepción de Python que le corresponda. La firma pasa a ser `PyResult<…>`, que es un `Result` con un error de Python dentro, y `PyValueError::new_err("…")` es el `ValueError` de siempre.
- Si el **problema es tuyo**, un fallo del programa, el pánico llega a Python como `PanicException`. Y como no es un `Exception`, no se esconde en un `except Exception` cualquiera: se ve.

### 3 · Lo que cuesta la aduana

Lo que entra casi no cuesta nada: el texto se presta. Lo que sale, sí: cada palabra del `dict` es un objeto nuevo de Python, con su `str` y su `int`.

:::{tip} Predice
Hay tres funciones que cuentan el libro entero, y solo cambia lo que devuelven: un número, las diez primeras o el `dict` entero. ¿Cuál tardará más? ¿Y cuánto más?
:::

```{anywidget} ../widgets/medidas.mjs
{"archivo":"datos/medidas/27-modulo-2.json","config":{"etiqueta":"la aduana","titulo":"Lo que se paga en la frontera","idea":"Las cinco cuentan el Quijote entero. Cambia lo que devuelven y cómo se reparten. Cada una, 101 veces.","rayas":["mediana"],"notas":{"Devuelve un número":"distintas(texto): cuenta y devuelve cuántas palabras distintas hay. Por la aduana pasa un solo int.","Devuelve las diez primeras":"mas_comunes(texto, 10): cuenta, ordena las 22 943 palabras y devuelve diez tuplas. Ordenar cuesta algo; cruzar diez tuplas, casi nada.","Devuelve el dict entero":"cuenta(texto): lo mismo, pero vuelven 22 943 claves y sus números. Unos 7 milisegundos más que el número solo: es lo que cuesta crear todos esos objetos de Python.","Dos hilos, con el GIL":"Dos hilos de Python, cada uno con medio libro, llamando a cuenta. Más lento que uno solo: el GIL deja trabajar a uno cada vez, y encima hay que juntar los dos dict.","Dos hilos, sin el GIL":"Lo mismo, con cuenta_suelta, que suelta el GIL mientras cuenta (apartado 4). Ahora sí trabajan los dos a la vez."}}}
```

Mira las medianas de las tres primeras. Solo contar, unos 26 milisegundos. Las diez primeras, unos 29: ordenar 22 943 palabras cuesta algo. Y el `dict` entero, unos 33. Los 7 milisegundos de diferencia con la primera son la aduana: crear 22 943 claves y 22 943 números de Python, y meterlos en un `dict`.

La regla es la del capítulo 24: **que crucen pocas cosas**. Si Python solo necesita las diez primeras, que no se lleve el libro entero de vuelta para ordenarlo él (ejercicio 5).

### 4 · Soltar el GIL

El GIL, del que hablaba el capítulo 26, es un cerrojo (capítulo 19): el cerrojo global de Python. Mientras lo tiene un hilo, ningún otro hilo de Python puede trabajar. Y cuando Python llama a una función de Rust, se lo pasa a esa función: mientras Rust cuenta, el resto de Python espera.

Pero contar palabras no toca ningún objeto de Python. El texto ya está prestado, y el `HashMap` es de Rust. Rust podría soltar el GIL mientras cuenta, y otro hilo de Python podría hacer otra cosa, o contar la otra mitad del libro.

```text
/// Como cuenta, pero suelta el GIL mientras cuenta.
#[pyfunction]
fn cuenta_suelta(py: Python<'_>, texto: &str) -> HashMap<String, u32> {
    py.detach(|| {
        let minusculas = texto.to_lowercase();
        trozos(&minusculas)
            .into_iter()
            .map(|(p, n)| (p.to_string(), n))
            .collect()
    })
}
```

El parámetro `py: Python<'_>` es la **prueba de que se tiene el GIL**. PyO3 te la da al llamar a la función, y solo se consigue teniendo el GIL. `py.detach` suelta el GIL, ejecuta la closure y lo vuelve a coger al acabar. Dentro de la closure no hay GIL, y por eso no se puede tocar ningún objeto de Python. Si lo intentas, no compila (A fondo, apartado 6).

Desde Python, dos hilos, cada uno con medio libro, y al final se juntan los dos `dict`:

```text
from collections import Counter
from concurrent.futures import ThreadPoolExecutor

def dos_hilos(f):
    with ThreadPoolExecutor(2) as hilos:
        a, b = hilos.map(f, mitades)
    total = Counter(a)
    total.update(b)
    return total
```

Vuelve al visualizador de arriba y mira las dos últimas series. Con `cuenta`, que no suelta el GIL, dos hilos tardan unos 43 milisegundos: más que uno solo. Los hilos se pasan el cerrojo, cada uno trabaja cuando el otro no, y encima al final hay que juntar los dos `dict`. Con `cuenta_suelta`, unos 25: los dos núcleos trabajan a la vez.

En C, esto mismo se hace con dos macros, `Py_BEGIN_ALLOW_THREADS` y `Py_END_ALLOW_THREADS`. Funcionan igual de bien, pero si entre las dos tocas un objeto de Python, nadie te avisa: el programa simplemente falla, alguna vez. En Rust, no compila.

::::{div}
:class: afondo
### 5 · Una rueda para cada Python

`maturin develop` compila e instala el módulo en tu ordenador. Para dárselo a otros, `maturin build --release` lo empaqueta en una **rueda**, un *wheel*, el formato de los paquetes que instala `pip`:

```text
$ maturin build --release
📦 Built wheel for CPython 3.13 to …/target/wheels/palabras-0.1.0-cp313-cp313-manylinux_2_34_x86_64.whl
```

El nombre lo dice todo: `palabras`, versión `0.1.0`, para **CPython 3.13** (`cp313`), y para Linux en un procesador `x86_64`. Con otra versión de Python, no vale: el módulo se ha compilado contra las tripas de la 3.13.

Hay otra opción. Python tiene una parte de su interfaz con C que promete no cambiar, la ABI estable, o `abi3`. Si el módulo solo usa esa parte, una sola rueda vale para todas las versiones a partir de una. En `Cargo.toml`:

```text
pyo3 = { version = "0.30.1", features = ["abi3-py310"] }
```

```text
📦 Built wheel for abi3 Python ≥ 3.10 to …/target/wheels/palabras-0.1.0-cp310-abi3-manylinux_2_34_x86_64.whl
```

Ahora es `cp310-abi3`: una rueda para Python 3.10 y todos los que vengan. ¿Por qué no desde la 3.9? Porque prestar un `str` como `&str` sin copiarlo necesita una función que no entró en la ABI estable hasta Python 3.10. Con una versión anterior, PyO3 no deja usar `&str` como argumento y habría que copiar el texto.

### 6 · El GIL, en los tipos

Un objeto de Python, para Rust, es un `Bound<'py, PyAny>`: lleva dentro la prueba de que se tiene el GIL, con su tiempo de vida `'py` (capítulo 10). Esta función quiere saber cuántas letras tiene un `str`, y lo pregunta sin el GIL:

```text
use pyo3::prelude::*;
use pyo3::types::PyString;

#[pyfunction]
fn letras(py: Python<'_>, texto: Bound<'_, PyString>) -> usize {
    py.detach(|| texto.len().unwrap())
}
```

```text
error[E0277]: `*mut pyo3::Python<'static>` cannot be shared between threads safely
```

E0277: el carné `Sync` del capítulo 19. `detach` solo acepta closures que se podrían llevar a otro hilo sin peligro. Y un objeto de Python no se puede: sin el GIL, otro hilo podría estar cambiándolo. PyO3 lo ha escrito en los tipos, con un campo que no tiene el carné, y el compilador hace el resto. Es la misma idea del libro entero: una norma que en C hay que recordar, aquí la vigila el compilador.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust, con PyO3 | C, con la API de CPython | Python |
|---|---|---|---|
| Declarar una función | `#[pyfunction]` | Una tabla de `PyMethodDef` | `def` |
| Recibir un `str` | `texto: &str`, prestado | `PyArg_ParseTuple(args, "s", &texto)` | Ya es suyo |
| Devolver un `dict` | `HashMap<String, u32>` | `PyDict_New` y `PyDict_SetItem`, uno a uno | `return` |
| Contar referencias | PyO3, solo | `Py_INCREF` y `Py_DECREF`, a mano | Solo |
| Errores | `Err(PyValueError::new_err(…))` | `PyErr_SetString` y devolver `NULL` | `raise` |
| Soltar el GIL | `py.detach`, y el compilador vigila | `Py_BEGIN_ALLOW_THREADS`, y nadie vigila | No se puede, salvo en el Python sin GIL |
| Empaquetar | maturin | setuptools | setuptools, o cualquier otro |

En C, olvidar un solo `Py_DECREF` es una fuga, y uno de más, un objeto liberado dos veces. Es el libro de C entero, otra vez, en cada función.
:::

## Conexiones

- **El problema de los dos lenguajes.** Se prueba una idea en un lenguaje cómodo, como Python, y cuando funciona se reescribe en uno rápido, como C. Este capítulo lo hace a pequeña escala: el volante en Python y el motor en Rust. En 2012, cuatro investigadores presentaron Julia precisamente para no tener que hacerlo, con un artículo que se titulaba [*Why We Created Julia*](https://julialang.org/blog/2012/02/why-we-created-julia): un lenguaje que fuera cómodo como Python y rápido como C a la vez. Dos respuestas a la misma pregunta: repartir el trabajo entre dos lenguajes, o hacer uno que sirva para las dos cosas.
- **Las bibliotecas que ya usas.** Lo que has hecho aquí es lo mismo que hacen, a lo grande, bibliotecas como [Pydantic](https://github.com/pydantic/pydantic-core), cuyo núcleo está escrito en Rust con PyO3 y maturin, o [Polars](https://github.com/pola-rs/polars). La lista de proyectos de [PyO3](https://github.com/PyO3/pyo3) tiene decenas más.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"python","ruta":"/capitulos/modulos","texto":"El otro lado de la aduana: a import le da igual en qué lenguaje esté escrito el motor."},
{"libro":"julia","ruta":"/capitulos/rendimiento","texto":"La otra respuesta al problema de los dos lenguajes: uno solo, cómodo y rápido a la vez."},
{"libro":"c","ruta":"/capitulos/palabras","texto":"El contador del que salió este, con su tabla a mano."},
{"libro":"go","ruta":"/capitulos/medir#id-9-cruzar-a-c-cgo","texto":"cgo: la aduana de Go para hablar con C, con su propio precio por cruzar."}
]}
```

## La grieta que queda

Aquí acaba este libro. Has visto la propiedad y los préstamos, los tipos que no dejan olvidar un caso, los hilos que no se pisan, lo que hace el compilador por dentro, y dos proyectos de verdad. Pero Rust tiene más rincones de los que caben en un libro: las macros que escriben código, los programas para placas sin sistema operativo, Rust en el navegador con WebAssembly, o la frontera de `unsafe` llevada hasta el final.

Y queda la grieta más grande: los otros lenguajes. El mismo *Quijote*, con las mismas reglas, se cuenta también en los libros de C, C++, Haskell y Go de esta colección. Haskell lo hace sin una sola variable que cambie. Go, con dos traductores que se pasan mensajes en vez de compartir nada. Cada lenguaje responde distinto a la misma pregunta, y ahí es donde se aprende qué se gana y qué se paga con cada uno.

## Ejercicios

1. **Una función más.** Añade al módulo `veces(texto: &str, palabra: &str) -> u32`, que diga cuántas veces sale una palabra. ¿Qué devuelve `palabras.veces(quijote, "quijote")`? ¿Y con `"Quijote"`, en mayúscula?

2. **Un texto vacío.** ¿Qué devuelve `palabras.cuenta("")`? ¿Es un error?

3. **Ningún texto.** ¿Qué pasa con `palabras.cuenta(None)`? ¿Quién da el error, Rust o PyO3?

4. **¿Por qué no un `ValueError`?** `mas_comunes("sí", 0)` da un `ValueError` con tu mensaje, pero `mas_comunes("sí", -1)` da un `OverflowError` que no has escrito. ¿Por qué?

5. **Ordenar en Python.** `Counter(palabras.cuenta(texto)).most_common(10)` y `palabras.mas_comunes(texto, 10)`: ¿dan lo mismo? ¿Cuál crees que tarda menos? Mídelo.

6. **¿Quién atrapa el pánico?** Envuelve `palabras.primera("1605")` en un `try` con `except Exception`. ¿Qué pasa? ¿Y con `except BaseException`?

::::{div}
:class: afondo
7. **La rueda universal.** Compila el módulo con `abi3-py310` y mira el nombre de la rueda. Cambia `texto: &str` por `texto: String` en `cuenta`: ¿qué cambia en lo que cuesta cruzar la aduana? ¿Por qué con `String` ya no haría falta Python 3.10?

8. **Sin el GIL, del todo.** En `cuenta_suelta`, ¿por qué se puede usar `texto` dentro de `detach`, si viene de un objeto de Python? Pista: mira su tipo, y lo que dice el apartado 6 sobre el carné `Sync`.
::::

## Solucionario

1. 2241. Con `"Quijote"` da 0: el módulo pasa el texto a minúsculas, pero no la palabra que buscas. Lo correcto es pasarla también a minúsculas dentro de `veces`, con `palabra.to_lowercase()`.

   ```text
   #[pyfunction]
   fn veces(texto: &str, palabra: &str) -> u32 {
       let minusculas = texto.to_lowercase();
       trozos(&minusculas)
           .get(palabra.to_lowercase().as_str())
           .copied()
           .unwrap_or(0)
   }
   ```
2. Un `dict` vacío, `{}`. No es un error: un texto sin palabras tiene cero palabras.
3. `TypeError: 'None' is not an instance of 'str'`. Lo da PyO3, en la aduana, antes de llamar a Rust. Rust nunca ve el `None`: para él, `texto` siempre es un `&str`.
4. Porque el `-1` no llega a tu función. `n` es un `usize`, que no tiene negativos, y PyO3 tiene que convertir el `int` de Python antes de llamar. No cabe, y esa conversión falla con su propio error, `OverflowError`. Si quisieras tu `ValueError` también para los negativos, `n` tendría que ser un `i64`, y la comprobación, `if n < 1`.
5. Dan lo mismo. Pero `mas_comunes` tarda menos: en mi ordenador, unos 29 milisegundos frente a unos 39. La versión de Python se trae las 22 943 palabras por la aduana para quedarse con diez.
6. `except Exception` no la atrapa: el programa se para con la `PanicException`. Con `except BaseException`, sí. Es a propósito: un pánico es un fallo del programa, y no conviene que se esconda entre los errores normales.

::::{div}
:class: afondo
7. La rueda pasa a llamarse `…-cp310-abi3-…`, y vale para Python 3.10 y posteriores. Con `texto: String`, PyO3 copia el texto entero a un `String` de Rust en cada llamada: con el *Quijote*, 2 MB más por llamada. Pero copiar sí se puede hacer con la ABI estable desde antes de la 3.10. Prestar sin copiar, no.
8. Porque `texto` es un `&str`, no un objeto de Python: unos bytes y una longitud. Un `&str` sí tiene el carné `Sync`, y no le importa quién tenga el GIL. Lo que no se puede es usar el objeto de Python del que salió, y no hace falta. Mientras dure la llamada, Python no puede liberar ni cambiar el `str` original, porque está en uso y los `str` de Python no se pueden cambiar.
::::
