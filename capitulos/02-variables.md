---
title: Variables y tipos
subtitle: Lo que puede cambiar y lo que no
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

A la entrada de un aula hay dos cosas escritas. Una placa atornillada dice «Aula 12». A su lado, una pizarra pequeña dice «Hoy, examen de Física».

Las dos se leen igual. Pero nadie las trata igual. Si mañana la pizarra dice otra cosa, ni te sorprende. Si mañana la placa dice «Aula 15», algo raro ha pasado, y vas a preguntar.

Saber **qué puede cambiar y qué no** te ahorra mirar la placa todos los días.

## La pregunta

En un programa largo hay cientos de datos. ¿Cómo sabe quien lo lee cuáles son placas y cuáles son pizarras?

## La idea

Una **variable** es un nombre para un valor guardado en la memoria. En Rust se crea con `let`:

```text
let edad = 17;
```

Y Rust contesta a la pregunta de la manera más sencilla: **todo es placa, mientras no digas lo contrario**. Una variable creada con `let` se queda con su valor. Si quieres una pizarra, lo escribes: `let mut`. `mut` viene de *mutable*, «que puede cambiar».

Además de un nombre y un valor, cada variable tiene un **tipo**. El tipo decide cuántos **bytes** ocupa en la memoria, qué valores caben en ellos y cómo se leen.

## Construcción

### 1 · Una variable

Para escribir una variable con `println!` basta con poner su nombre entre las llaves.

:::{tip} Predice
En ningún sitio dice de qué tipo son `edad` y `altura`. ¿Lo sabe el compilador?
:::

```rust
fn main() {
    let edad = 17;
    let altura = 1.72;
    println!("Tengo {edad} años y mido {altura} m");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/02-variables-1.json","config":{"etiqueta":"let","idea":"Cada let reserva un sitio en la memoria, le pone nombre y guarda en él un valor.","titulo":"Dos variables en la pila"}}
```

El compilador lo sabe: lo **deduce** del valor. `17` es un entero, y el tipo que Rust les da a los enteros, si nadie dice otra cosa, es `i32`, que ocupa 4 bytes. `1.72` lleva decimales, y su tipo es `f64`, que ocupa 8.

Mira los bytes de `edad`: `11 00 00 00`. Están en **hexadecimal**, que cuenta de 16 en 16 y usa dos cifras por byte. `11` en hexadecimal es 1 · 16 + 1, o sea, 17.

También puedes decir tú el tipo, después del nombre y con dos puntos: `let edad: i32 = 17;`. Es lo mismo.

### 2 · La placa no se borra

Ahora intentemos cambiar una variable que no se puede cambiar.

```rust
fn main() {
    let puntos = 10;
    println!("Vas por {puntos} puntos");
    puntos = 12;
    println!("Vas por {puntos} puntos");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/02-variables-2.json","config":{"etiqueta":"E0384","idea":"let crea una placa. Intentar cambiarla es un error, y se descubre en tierra.","titulo":"Cambiar lo que no cambia"}}
```

El compilador señala dos sitios: la línea 2, donde `puntos` recibe su primer valor, y la 4, donde intentas darle otro. Y al final propone el arreglo: `consider making this binding mutable`, con un `mut` añadido en la línea 2.

¿Por qué tanta severidad? Porque la mayoría de las variables de un programa no cambian nunca. Si son todas placas menos las que digas, al leer el programa de otro, o el tuyo dentro de un mes, sabes a cuáles hay que vigilar: a las que llevan `mut`.

### 3 · La pizarra: `let mut`

```rust
fn main() {
    let mut puntos = 10;
    println!("Vas por {puntos} puntos");
    puntos = 12;
    println!("Vas por {puntos} puntos");
    puntos = puntos + 5;
    println!("Vas por {puntos} puntos");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/02-variables-3.json","config":{"etiqueta":"mut","idea":"Con mut, la variable sigue en el mismo sitio de la memoria; lo que cambia son los bytes que hay en él.","titulo":"Una variable que cambia"}}
```

La dirección de `puntos` no se mueve. Cambian sus bytes: `0a` es 10, `0c` es 12 y `11` es 17.

Fíjate en la línea 6. El signo `=` no es el igual de las matemáticas: es una orden. «Calcula lo de la derecha y guárdalo en la variable de la izquierda». Lee 12, le suma 5 y guarda 17 en el mismo sitio.

Hay una cosa que `mut` **no** permite: cambiar de tipo. En `puntos` cabe otro entero, pero no un texto ni un número con decimales. Su sitio en la memoria tiene una forma, y es para siempre.

### 4 · Tapar una variable con otra

Rust deja hacer algo que, a primera vista, parece una trampa: volver a usar `let` con un nombre que ya existe.

:::{tip} Predice
¿Cuántas variables hay en la memoria después de la línea 3? ¿Y qué escribe la última línea?
:::

```rust
fn main() {
    let temperatura = 25;
    let temperatura = temperatura * 9 / 5 + 32;
    println!("{temperatura} grados Fahrenheit");
    {
        let temperatura = "calor";
        println!("Hace {temperatura}");
    }
    println!("{temperatura}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/02-variables-4.json","config":{"etiqueta":"tapar","idea":"Un let con un nombre repetido no cambia la variable: crea otra nueva, que tapa a la anterior.","titulo":"Tres variables con el mismo nombre"}}
```

Hay dos variables, cada una en su dirección. La segunda **tapa** a la primera: desde la línea 3, `temperatura` quiere decir la nueva. La de antes sigue en la memoria con su 25, pero ya no hay forma de nombrarla.

Las llaves de las líneas 5 y 8 encierran un **bloque**. La `temperatura` que se crea dentro, que además es un texto, vive solo hasta que el bloque se cierra. Entonces vuelve a verse la de fuera, y la última línea escribe 77.

En inglés se llama *shadowing*, «hacer sombra».

:::{important} Cambiar no es tapar
Con `mut` hay **una** variable que cambia de valor: mismo sitio, mismo tipo. Al tapar hay **dos** variables: dos sitios, y quizá dos tipos. Tapar sirve para dar un paso y quedarte con el resultado (25 grados, en Fahrenheit, 77) sin inventar un nombre nuevo.
:::

### 5 · Enteros de todas las tallas

Los enteros tienen tallas, como la ropa. El nombre del tipo lo dice todo: una letra y un número de **bits**. Un byte son 8 bits.

| Bytes | Solo positivos y el cero | Positivos y negativos |
|---|---|---|
| 1 | `u8`: de 0 a 255 | `i8`: de −128 a 127 |
| 2 | `u16`: de 0 a 65 535 | `i16`: de −32 768 a 32 767 |
| 4 | `u32`: hasta unos 4 300 millones | `i32`: hasta unos 2 100 millones |
| 8 | `u64`: hasta unos 18 trillones | `i64`: hasta unos 9 trillones |

La `u` es de *unsigned*, «sin signo»; la `i`, de *integer*, «entero». Con `n` bytes hay los mismos valores posibles en las dos columnas: en la de la derecha, la mitad se dedican a los negativos.

:::{tip} Predice
¿En qué se diferencian en la memoria el 200 de `a`, el de `c` y el de `d`? ¿Y `a` de `b`?
:::

```rust
fn main() {
    let a: u8 = 200;
    let b: i8 = -56;
    let c: u16 = 200;
    let d: i32 = 200;
    println!("{a} {b} {c} {d}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/02-variables-5.json","config":{"etiqueta":"u8 · i8 · u16 · i32","idea":"El mismo número puede ocupar más o menos bytes, y los mismos bytes pueden ser números distintos. Lo decide el tipo.","titulo":"El mismo número, en varias tallas"}}
```

Aquí hay dos sorpresas:

- `a`, `c` y `d` valen 200, pero ocupan 1, 2 y 4 bytes: `c8`, `c8 00` y `c8 00 00 00`. Los que sobran son ceros.
- `a` y `b` tienen **el mismo byte**, `c8`, y valen cosas distintas: 200 y −56. En la memoria no pone qué es cada cosa. Lo sabe el tipo.

### 6 · Cuando el número no cabe

¿Y si en un `u8`, que llega hasta 255, intentas guardar un 300?

```rust
fn main() {
    let edad: u8 = 300;
    println!("Tengo {edad} años");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/02-variables-6.json","config":{"etiqueta":"no cabe","idea":"El compilador sabe qué valores caben en cada tipo. Si ve que uno no cabe, no lo deja pasar.","titulo":"Un 300 en un u8"}}
```

El avión no despega. La nota de la terminal lo explica: `the literal 300 does not fit into the type u8 whose range is 0..=255`, «el número 300 no cabe en el tipo `u8`, que va de 0 a 255».

En C, el mismo programa compila. El compilador avisa, pero guarda un 44, y el programa sigue como si nada.

### 7 · Otros tipos: decimales, verdades y letras

```rust
fn main() {
    let gravedad: f64 = 9.81;
    let aprobado: bool = true;
    let letra: char = 'ñ';
    println!("{gravedad} {aprobado} {letra}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/02-variables-7.json","config":{"etiqueta":"f64 · bool · char","idea":"Decimales, verdadero o falso y letras: al final, todo son bytes.","titulo":"Decimales, verdades y letras"}}
```

- **`f64`**, un número con decimales, en 8 bytes. Hay otro más pequeño, `f32`, de 4 bytes y con menos cifras. Los dos guardan casi siempre un valor aproximado, y eso tiene consecuencias que verás en el capítulo 3.
- **`bool`**, verdadero o falso: `true` o `false`. Ocupa un byte, `01` o `00`.
- **`char`**, una sola letra, entre comillas simples. Ocupa **4 bytes**, porque ahí cabe cualquier letra de cualquier idioma, y también los emojis. La `ñ` es la letra número 241 de la lista mundial, que se llama Unicode: 241 en hexadecimal es `f1`.

::::{div}
:class: afondo
### 8 · El compilador mira hacia delante

Antes dije que el tipo de un entero, si nadie dice otra cosa, es `i32`. La gracia está en «nadie».

```rust
fn main() {
    let n = 5;
    let m: u8 = n;
    println!("{n} {m}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/02-variables-8.json","config":{"etiqueta":"deducir","idea":"El compilador no decide el tipo de n en la línea 2. Espera a ver qué se hace con ella.","titulo":"Un tipo que se decide después"}}
```

`n` no es un `i32`: es un `u8`, de un solo byte. La línea 3 guarda `n` en una variable que es `u8`, y para que eso tenga sentido `n` también ha de serlo. El compilador lee la función entera antes de decidir. Esta forma de deducir tipos viene de la familia de lenguajes de Haskell.

Si no hay forma de saberlo, pregunta. Con `let x;` y nada más, dice `type annotations needed`, error E0282: «hace falta que escribas el tipo».

### 9 · Constantes

Además de las variables que no cambian, hay **constantes**:

```text
const SEGUNDOS_POR_DIA: u32 = 24 * 60 * 60;
```

Se parecen, pero no son lo mismo. Una variable `let` se calcula cuando el programa llega a su línea. Una constante se calcula **al compilar**, y su valor se escribe en todos los sitios donde aparece. Por eso hay que decir siempre su tipo, no puede depender de una variable y se puede declarar fuera de `main`, para que la vean todas las funciones. Por costumbre, va en mayúsculas.

### 10 · Los avisos también enseñan

El compilador avisa de las variables que creas y no usas: `unused variable`. Casi siempre es un despiste. Si es a propósito, empieza el nombre con un guion bajo, `_sobra`, y callará. También avisa de un `mut` que no hace falta: `variable does not need to be mutable`.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Crear una variable | `let x = 5;` | `int x = 5;` | `x = 5` |
| ¿Puede cambiar? | No, salvo con `let mut` | Sí, salvo con `const` | Sí, siempre |
| ¿Puede cambiar de tipo? | No | No | Sí |
| ¿Hay que decir el tipo? | No, lo deduce | Sí | No |
| Un 300 en un byte | No compila | Avisa, y guarda 44 | Sus enteros crecen lo que haga falta |
| Una letra ocupa | 4 bytes (`char`) | 1 byte (`char`) | No hay tipo para una sola letra |

Comprobado con Rust 1.100, GCC 13 y Python 3.13.
:::

## Conexiones

- Rust deduce los tipos, y así se escribe casi tan poco como en [Python](https://python.antonychanes.com). Pero una vez deducidos no cambian, como en [C](https://c.antonychanes.com).
- Que las cosas no cambien es lo normal en matemáticas. Cuando escribes «sea $x = 5$», a nadie se le ocurre que tres líneas después $x$ valga 12.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/capitulos/variables","texto":"Los mismos bytes, vistos desde abajo. Allí una variable sin valor contiene restos de lo que había antes."},
{"libro":"haskell","ruta":"/capitulos/nombres","texto":"La placa, llevada al extremo: no hay `mut`. Ninguna variable cambia nunca, y aun así se puede programar de todo."},
{"libro":"cpp","ruta":"/capitulos/variables","texto":"Al revés que en Rust: todo puede cambiar, y para que algo no cambie se escribe `const`."},
{"libro":"go","ruta":"/capitulos/variables","texto":"`x := 5` también deduce el tipo. Y si no das valor a una variable, Go le pone un cero."}
]}
```

## La grieta

El compilador ha visto que 300 no cabe en un `u8` porque lo tenía escrito delante. Pero ¿y si el número sale de una cuenta que se hace en marcha? Un `u8` que vale 255, y alguien le suma 1. En tierra no se podía saber. ¿Qué hace Rust en el aire: guarda un 0, se calla, se para?

## Ejercicios

1. **¿Compila?** Di cuáles de estos trozos compilan y, en los que no, por qué.

   ```text
   (a)  let x = 5;        (b)  let mut x = 5;
        x = 6;                 x = 6;

   (c)  let x = 5;        (d)  let mut x = 5;
        let x = 6;             x = 5.5;
   ```

2. **Elige la talla.** ¿Qué tipo usarías para guardar cada cosa? (a) la edad de una persona; (b) la temperatura de un congelador, en grados enteros; (c) la población mundial, unos 8 000 millones; (d) si hoy llueve; (e) la altura de un edificio, en metros.

3. **Cuenta los bytes.** ¿Cuántos bytes ocupan en total estas cinco variables?

   ```text
   let a: u8 = 1;
   let b: i32 = 2;
   let c: f64 = 3.0;
   let d: char = 'x';
   let e: bool = true;
   ```

4. **Nombres repetidos.** ¿Qué escribe este programa?

   ```text
   fn main() {
       let x = 2;
       let x = x + 1;
       {
           let x = x * 10;
           println!("{x}");
       }
       println!("{x}");
   }
   ```

5. **Intercambiar.** `a` vale 1 y `b` vale 2. Escribe un programa que intercambie sus valores y los escriba. Pista: te hará falta una tercera variable. ¿Cuáles de las tres necesitan `mut`?

6. **Un byte, dos números.** En un `u8`, el byte `c8` es 200; en un `i8`, es −56. ¿Qué relación hay entre los dos? Con ella, di qué número es en un `i8` el byte que en un `u8` vale 255.

::::{div}
:class: afondo
7. **¿En qué línea está el error?** Este programa no compila. Antes de probarlo, di en qué línea lo señalará el compilador, y por qué.

   ```text
   fn main() {
       let n = 300;
       let m: u8 = n;
       println!("{n} {m}");
   }
   ```

8. **Una constante que no lo es.** ¿Por qué no compila esto? ¿Cómo lo arreglarías sin dejar de usar `const`?

   ```text
   fn main() {
       let horas = 24;
       const SEGUNDOS: u32 = horas * 60 * 60;
       println!("{SEGUNDOS}");
   }
   ```
::::

## Solucionario

1. Compilan (b) y (c). En (a), `x` no lleva `mut`: error E0384. En (d) sí lo lleva, pero `mut` deja cambiar el valor, no el tipo: `x` es un entero y 5.5 no lo es, error E0308. En (c) no se cambia nada: el segundo `let` crea otra variable que tapa a la primera.
2. (a) `u8`: nadie cumple 256 años. (b) `i8`: hace falta el signo, y llega hasta −128. (c) `u64` o `i64`: un `u32` se queda en unos 4 300 millones. (d) `bool`. (e) `f64`, o `f32`. Para (a) y (b), usar `i32` tampoco es un error: gasta 3 bytes más, y ya está.
3. 18: 1 + 4 + 8 + 4 + 1.
4. `30` y `3`. El segundo `let` crea una `x` que vale 3. Dentro del bloque, otra vale 30, y desaparece al cerrarse. Fuera vuelve a verse la que vale 3.
5. Este programa escribe `2 1`:

   ```text
   fn main() {
       let mut a = 1;
       let mut b = 2;
       let guardado = a;
       a = b;
       b = guardado;
       println!("{a} {b}");
   }
   ```

   Necesitan `mut` las dos que cambian, `a` y `b`. `guardado` recibe un valor y no cambia más: es una placa.
6. 200 − 256 = −56. Con un byte hay 256 valores; en un `i8`, los que pasan de 127 se leen restándoles 256. El 255 es 255 − 256 = −1.

::::{div}
:class: afondo
7. En la línea 2, la del `300`: `literal out of range for u8`. La línea 3 dice que `m` es un `u8`, así que `n` también ha de serlo. Y en un `u8` no cabe 300. El error se **descubre** gracias a la línea 3, pero **está** en la 2.
8. Una constante se calcula al compilar, y `horas` es una variable, que no existe hasta que el programa se ejecuta: `attempt to use a non-constant value in a constant`, error E0435. Se arregla haciendo que también sea constante: `const HORAS: u32 = 24;`.
::::
