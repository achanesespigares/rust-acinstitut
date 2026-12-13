---
title: Compilar y ejecutar
subtitle: Lo que se puede descubrir antes de despegar
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

Antes de despegar, el piloto y el copiloto repasan una lista en voz alta. Combustible. Puertas. Flaps. Si un solo punto falla, el avión no se mueve. Nadie dice «ya lo miraremos en el aire».

La lista no lo evita todo: una tormenta no se puede comprobar en tierra. Pero todo lo que **sí** se puede comprobar antes, se comprueba antes. Porque en tierra un fallo es un retraso, y en el aire es otra cosa.

## La pregunta

¿Qué errores de un programa se pueden descubrir antes de ejecutarlo? ¿Y qué pasa con los que no?

## La idea

El procesador de un ordenador no entiende Rust. Entiende **código máquina**: instrucciones muy sencillas, escritas como números. Alguien tiene que traducir el programa entero, y ese alguien es el **compilador** de Rust, que se llama `rustc`.

Pero `rustc` no es solo un traductor. Antes de traducir, **repasa la lista**: que no falte un punto y coma, que no mezcles cosas que no se pueden mezclar y, sobre todo, que no uses mal la memoria. Si algo falla, no hay programa.

Por eso hay dos momentos, y conviene no confundirlos.

1. **Compilar.** `rustc` lee `programa.rs`, lo repasa y, si todo está bien, crea un archivo nuevo, `programa`, con el código máquina.
2. **Ejecutar.** Pones en marcha `programa`. El compilador ya no está.

En una terminal de Linux o de Mac, los dos momentos son dos órdenes:

```text
rustc --edition 2024 programa.rs
./programa
```

La primera compila. `--edition 2024` elige la **edición** de Rust, la versión de las reglas con la que está escrito el programa; la de 2024 es la más reciente. La segunda ejecuta: `./` quiere decir «el que está en esta carpeta».

:::{important} Un error al compilar no es un error al ejecutar
Si `rustc` encuentra un error, no hay programa: no se ha ejecutado ni una línea, y el avión sigue en tierra. Un error al ejecutar pasa con el programa en marcha. Rust está pensado para que casi todos sean de los primeros.
:::

## Construcción

### 1 · Hola, mundo

El programa más pequeño que hace algo visible.

- `fn main()` es la **función principal**. `fn` viene de *function*. Todo programa en Rust empieza por `main`, esté donde esté en el archivo. Lo que hace va entre llaves.
- `println!` escribe una línea en la terminal. El signo `!` forma parte de su nombre: dice que es una **macro**, un trozo de código que el compilador cambia por otro antes de traducir. De momento, basta con no olvidarlo.

Cada instrucción acaba en punto y coma.

:::{tip} Predice
¿Cuántas líneas se van a ejecutar? ¿Qué hay en la memoria mientras tanto?
:::

```rust
fn main() {
    println!("Hola, mundo");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/01-compilar-1.json","config":{"etiqueta":"println!","idea":"El compilador repasa y traduce el archivo entero antes de ejecutar nada. Después, el programa empieza por main.","titulo":"Hola, mundo"}}
```

Se ejecuta una línea, la de `println!`. Las otras dos marcan dónde empieza y dónde acaba `main`.

En la pila hay un único marco, el de `main`, y está vacío: este programa no tiene variables. Las tendrá en el capítulo 2.

Fíjate en la terminal. Antes de `./programa` está la orden que compila, y el compilador no dice nada. Que no diga nada es la lista repasada entera sin un fallo.

### 2 · Escribir números

`println!` también escribe números. En el texto se pone `{}` donde va cada valor, y los valores van después, separados por comas, en el mismo orden.

:::{tip} Predice
¿Cuánto vale `7 / 2` en Rust?
:::

```rust
fn main() {
    println!("{} + {} = {}", 2, 3, 2 + 3);
    println!("7 / 2 = {}", 7 / 2);
    println!("7.0 / 2.0 = {}", 7.0 / 2.0);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/01-compilar-2.json","config":{"etiqueta":"{}","idea":"Cada {} del texto se cambia por el siguiente valor. La cuenta se hace antes de escribir.","titulo":"Números en println!"}}
```

`7 / 2` da **3**. `7` y `2` son enteros, y la división entre dos enteros da un entero: se quitan los decimales, sin redondear. `7.0` y `2.0` son números con decimales, y la cuenta da 3.5.

El mismo `{}` vale para los dos: es `println!` quien mira qué clase de número le ha llegado.

### 3 · Un punto y coma de menos

Ahora un error. Falta el punto y coma del primer `println!`.

:::{tip} Predice
¿En qué línea dirá el compilador que está el error?
:::

```rust
fn main() {
    println!("Hola, mundo")
    println!("Adiós, mundo");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/01-compilar-3.json","config":{"etiqueta":"no compila","idea":"Si algo no está bien escrito, no hay programa que ejecutar. Avanza para ver qué ha visto el compilador.","titulo":"Un error al compilar","traduce":{"unexpected token":"esto no es lo que tocaba aquí"}}}
```

El compilador ha ido leyendo. Al terminar la línea 2 esperaba un `;`, y lo que ha encontrado es el `println` de la línea 3. Su mensaje se lee así:

- `error:` y lo que pasa: `` expected `;`, found `println` ``, «esperaba `;`, y he encontrado `println`».
- `--> programa.rs:2:28` es el sitio: el archivo, la línea y la columna.
- Debajo copia las líneas, marca el sitio con `^` y hasta propone el arreglo: `` help: add `;` here ``, «ayuda: añade `;` aquí».

Los mensajes están en inglés, y en este libro los verás tal cual, como en tu ordenador. Acostúmbrate a leerlos enteros. Los de Rust están escritos para ayudarte, y en muchos la solución está en la última línea.

### 4 · Mezclar clases de números

Otro error, y este no es de escritura: la línea está perfectamente escrita. El problema es lo que pide.

:::{tip} Predice
En muchos lenguajes, `7 / 2.0` da 3.5. ¿Qué hará Rust?
:::

```rust
fn main() {
    println!("7 / 2.0 = {}", 7 / 2.0);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/01-compilar-4.json","config":{"etiqueta":"E0277","idea":"Un entero y un número con decimales son cosas distintas. Rust no convierte uno en otro sin que se lo digas.","titulo":"Dividir un entero entre un decimal","traduce":{"cannot divide `{integer}` by `{float}`":"no se puede dividir un entero entre un número con decimales"}}}
```

`` cannot divide `{integer}` by `{float}` ``: no sabe dividir un entero entre un número con decimales. Podría adivinar que quieres 3.5, como hacen C y Python. Rust prefiere no adivinar: si quieres decimales, escribe `7.0 / 2.0`.

Este error lleva un código, **E0277**. Con él puedes pedir una explicación larga, con ejemplos:

```text
rustc --explain E0277
```

:::{important} El compilador no adivina
Es la regla que más se repite en este libro. Cuando algo se puede entender de dos maneras, Rust no elige por ti: te pregunta. Al principio parece que pone pegas. Después te das cuenta de que cada pega es un error que no has tenido que buscar.
:::

### 5 · Un fallo en pleno vuelo

No todo se puede comprobar en tierra. Hay programas que pasan la lista y fallan al ejecutarse: les falta un archivo, o alguien escribe letras donde iba un número. Cuando un programa de Rust llega a una situación en la que no puede seguir, entra en **pánico**. La macro `panic!` lo provoca a propósito.

```rust
fn main() {
    println!("Despegamos");
    panic!("Algo ha ido mal");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/01-compilar-5.json","config":{"etiqueta":"panic!","idea":"El programa compila sin problemas. El fallo está en lo que hace, y solo se ve al ejecutarlo.","titulo":"El pánico"}}
```

El compilador no ha dicho nada: el programa está bien escrito. Al ejecutarlo, la línea 2 escribe, y en la 3 el programa se para. El mensaje dice dónde, `programa.rs:3:5`, y por qué, `Algo ha ido mal`.

Todo programa, al terminar, le deja un número a quien lo puso en marcha: es el **código de salida**. 0 quiere decir que todo ha ido bien. Un pánico deja el **101**. En la terminal, `echo $?` enseña el código del último programa.

### 6 · Cargo: el jefe de obra

`rustc` compila un archivo. Un programa de verdad tiene muchos, usa código de otras personas, se prueba y se publica. De todo eso se encarga **Cargo**, que viene instalado con Rust. `rustc` es el albañil; Cargo, el jefe de obra que sabe a quién llamar y cuándo.

Esta orden crea un proyecto nuevo:

```text
cargo new hola
```

Y esto es lo que crea:

```text
hola
├── Cargo.toml        la ficha del proyecto: su nombre, su versión, su edición
└── src
    └── main.rs       tu programa
```

`main.rs` ya trae un saludo escrito. Dentro de la carpeta `hola`, una sola orden compila y ejecuta:

```text
$ cargo run
   Compiling hola v0.1.0 (/tmp/mirar-y-ver-rust/hola)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.16s
     Running `target/debug/hola`
Hello, world!
```

Si la repites sin cambiar nada, la línea `Compiling` ya no sale: Cargo sabe que no hace falta. Hay otra orden que usarás a todas horas:

```text
cargo check
```

Repasa la lista y no crea el programa. Es la forma más rápida de preguntarle al compilador si vas bien.

En este libro, los programas caben en un archivo, y por eso los verás con `rustc`. Los tuyos, hazlos con Cargo.

::::{div}
:class: afondo
### 7 · Lo que pasa dentro de `rustc`

Entre el texto y el programa hay varias etapas, y se pueden mirar una a una.

1. **Desplegar las macros.** `println!` se cambia por el código que representa. El Hola, mundo queda así:

   ```text
   fn main() { { ::std::io::_print(format_args!("Hola, mundo\n")); }; }
   ```

2. **Pasarlo a MIR.** Es una forma intermedia, muy simple, en la que todo son pasos pequeños. Se ve con `rustc --edition 2024 --emit mir programa.rs`:

   ```text
   bb0: {
       _2 = Arguments::<'_>::from_str(const "Hola, mundo\n") -> [return: bb1, unwind continue];
   }

   bb1: {
       _1 = std::io::_print(move _2) -> [return: bb2, unwind continue];
   }
   ```

   Aparece una palabra que dará mucho que hablar: `move`. Sobre el MIR trabaja el **verificador de préstamos**, la parte del compilador que vigila la memoria. Es la protagonista de la parte II, y en el capítulo 17 se abre por dentro.

3. **Traducir a código máquina.** De eso se encarga **LLVM**, el mismo traductor que usa Clang, un compilador de C.

4. **Enlazar.** Junta tu código con la biblioteca estándar de Rust y crea el ejecutable.

El resultado pesa más de lo que esperarías: unos 4,5 MB para un saludo. Dentro van la parte de la biblioteca estándar que necesita y mucha información para depurar. `cargo build --release` compila pensando en el resultado y no en la prisa, y lo deja en unos 435 kB.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Ponerlo en marcha | `rustc programa.rs` y después `./programa` | `gcc programa.c -o programa` y después `./programa` | `python3 programa.py` |
| Cuándo se traduce | Antes, entero | Antes, entero | Mientras se ejecuta |
| Escribir una línea | `println!("Hola, mundo");` | `printf("Hola, mundo\n");` | `print("Hola, mundo")` |
| `7 / 2` | 3 | 3 | 3.5 |
| `7 / 2.0` | No compila | 3.5 | 3.5 |

Comprobado con Rust 1.100, GCC 15.2 y Python 3.13. C convierte el 7 en 7.0 sin decir nada; Python divide siempre con decimales; Rust te pide que lo digas tú.
:::

## Conexiones

- Traducir antes o traducir sobre la marcha es la diferencia entre un compilador y un **intérprete**, como el del [libro de Python](https://python.antonychanes.com).
- Repasarlo todo antes de ejecutar es lo que hace también [Lean 4](https://lean.antonychanes.com), y lleva la idea al extremo: allí, lo que el compilador comprueba es que una demostración matemática sea correcta.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/capitulos/compilar","texto":"El mismo camino, con GCC. Allí el compilador traduce y avisa; de la memoria respondes tú."},
{"libro":"cpp","ruta":"/capitulos/compilar","texto":"Empieza donde acaba C: también compila antes, y añade formas de que la memoria se libere sola."},
{"libro":"haskell","ruta":"/capitulos/ghci","texto":"Otro compilador muy exigente. Además de los tipos, vigila qué funciones pueden escribir en la terminal y cuáles no."},
{"libro":"go","ruta":"/capitulos/compilar","texto":"La apuesta contraria: un lenguaje pequeño que compila tan deprisa que casi parece un intérprete."}
]}
```

## La grieta

Los programas de este capítulo no guardan nada: la pila tiene un marco, pero está vacío. Para guardar un número hace falta una **variable**. Y aquí Rust da su primera sorpresa: una variable, si no dices lo contrario, **no puede variar**. ¿Por qué iba a querer alguien una variable que no cambia?

## Ejercicios

1. **Tu saludo.** Cambia el Hola, mundo para que escriba dos líneas: `Hola, soy`, y tu nombre en la segunda. Hazlo con dos `println!`. ¿Se puede con uno solo? Pista: dentro de un texto, `\n` es un salto de línea.

2. **Sin salto.** Existe otra macro, `print!`, sin `ln`. Cambia `println!` por `print!` en el Hola, mundo y ejecútalo en una terminal. ¿Dónde aparece lo siguiente que escribe la terminal?

3. **Divisiones.** ¿Qué escribe `println!("{} {} {}", 10 / 4, 10 % 4, 10.0 / 4.0);`? El operador `%` da el resto de la división entera. Predícelo antes de comprobarlo.

4. **Sin la exclamación.** ¿Qué pasa si escribes `println("Hola, mundo");`, sin el `!`? Lee el mensaje hasta la última línea: ¿qué te propone?

5. **Huecos de más.** ¿Compila `println!("{} {}", 2);`? ¿Por qué crees que es una suerte?

6. **¿En tierra o en el aire?** Sin ejecutar nada, di cuáles de estos fallos descubre el compilador y cuáles solo se ven al ejecutar: (a) falta una llave; (b) el archivo que el programa quiere leer no existe; (c) `7 / 2.0`; (d) `panic!("fin")`.

::::{div}
:class: afondo
7. **Lo que nunca se ejecuta.** Añade una línea `println!("Aterrizamos");` después del `panic!` del apartado 5. El programa compila, pero el compilador avisa. ¿De qué? ¿En qué se diferencia un aviso de un error?

8. **Elegir el código de salida.** `std::process::exit(3)` termina el programa en el acto con el código 3. Escribe un programa que diga `Algo ha ido mal` y termine así. ¿En qué se diferencia de un pánico lo que ves en la terminal?
::::

## Solucionario

1. Con dos: `println!("Hola, soy");` y `println!("Tony");`. Con uno solo: `println!("Hola, soy\nTony");`. Escriben lo mismo.
2. El programa escribe `Hola, mundo` sin terminar la línea, y lo siguiente que escribe la terminal (el indicador, como `$`) aparece pegado detrás.
3. `2 2 2.5`. `10 / 4` es una división entre enteros y da 2; el resto, `10 % 4`, también es 2; `10.0 / 4.0` lleva decimales y da 2.5.
4. No compila: `` cannot find function `println` in this scope ``, error E0423. No hay ninguna función con ese nombre, pero sí una macro, y el compilador lo sabe: al final dice `` use `!` to invoke the macro `` y te enseña la línea corregida.
5. No: `2 positional arguments in format string, but there is 1 argument`. Hay dos huecos y un solo valor. Es una suerte porque se descubre en tierra. En C, un `printf` con un hueco de más compila, y al ejecutarlo escribe lo que encuentra por ahí.
6. El compilador descubre (a) y (c). Los otros dos solo se ven al ejecutar: (b) porque depende de qué archivos haya ese día en ese ordenador, y (d) porque el programa está bien escrito; es lo que hace lo que lo para.

::::{div}
:class: afondo
7. Avisa de que esa línea no se ejecutará nunca: `warning: unreachable statement`. Después de un `panic!` no hay nada. Un **error** impide crear el programa; un **aviso** (*warning*) señala algo sospechoso, pero el programa se crea y funciona.
8. El programa es:

   ```text
   fn main() {
       println!("Algo ha ido mal");
       std::process::exit(3);
   }
   ```

   Con `exit` solo sale lo que has escrito tú, y `echo $?` da 3. Con un pánico sale además el mensaje que dice en qué línea ha sido, y el código es 101. `exit` es una salida prevista; el pánico, un fallo.
::::
