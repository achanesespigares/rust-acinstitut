---
title: "Option y Result"
subtitle: Errores sin sorpresas
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

Pides un libro en una biblioteca enorme. El bibliotecario baja al almacén y vuelve con **un paquete cerrado**. Dentro puede estar tu libro, o puede no haber nada.

En las mejores bibliotecas, además, el paquete vacío lleva **una nota con el motivo**: «prestado hasta el jueves», «perdido», «ese libro no existe».

Lo que no puedes hacer es sentarte a leer el paquete. Antes hay que abrirlo.

## La pregunta

Buscas un contacto que quizá no esté. Divides por un número que quizá sea cero. Conviertes en número un texto que quizá no lo sea.

Son cosas normales, que pasan todos los días. ¿Cómo se escribe una función que a veces **no tiene respuesta**? ¿Y cómo se consigue que nadie se olvide de comprobarlo?

## La idea

Con lo que ya sabes: un `enum`. O hay algo, o no hay nada.

```text
enum Option<T> {
    None,
    Some(T),
}
```

La `T` es «el tipo que sea»: un `Option<i32>` lleva un entero y un `Option<String>`, un texto. Es el paquete cerrado. Y como para abrir un `enum` hay que preguntar por su etiqueta, **nadie puede olvidarse**.

Cuando además importa el motivo, el paquete se llama `Result`:

```text
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

No hace falta que los escribas. Se usan tanto que Rust ya los trae, y deja poner `Some`, `None`, `Ok` y `Err` a secas, sin el `Option::` delante.

## Construcción

### 1 · Quizá no haya respuesta

:::{tip} Predice
¿Cuánto dará `divide(12, 0)`?
:::

```rust
fn divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        None
    } else {
        Some(a / b)
    }
}

fn main() {
    let uno = divide(12, 4);
    let otro = divide(12, 0);
    println!("{uno:?} {otro:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-1.json","config":{"etiqueta":"Option<i32>","idea":"La función devuelve siempre un paquete. Unas veces, lleno; otras, vacío.","titulo":"Dividir, si se puede"}}
```

`None`. Sin ese `if`, dividir entre cero haría que el programa entrara en pánico. Ahora es una respuesta más.

Lo importante está en la línea 1. La firma **avisa** de que quizá no haya resultado: quien use la función lo sabe antes de usarla.

### 2 · No se lee un paquete cerrado

```rust
fn divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        None
    } else {
        Some(a / b)
    }
}

fn main() {
    let uno = divide(12, 4);
    println!("{}", uno + 1);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-2.json","config":{"etiqueta":"E0369","idea":"Tú sabes que dentro hay un 3. El tipo solo dice que quizá haya un número.","titulo":"Sumarle uno a un paquete","traduce":{"Option<i32>":"esto es un paquete: quizá haya un entero, quizá nada","{integer}":"y esto es un entero","cannot add `{integer}` to `Option<i32>`":"no se le puede sumar un entero a un `Option<i32>`"}}}
```

Un `Option<i32>` no es un `i32`. Para sumarle uno hay que abrirlo, y al abrirlo hay que decir qué se hace si está vacío.

Es un cambio pequeño con una consecuencia enorme. En otros lenguajes, **cualquier** valor puede ser «nada», y hay que estar siempre alerta. En Rust, si en el tipo no pone `Option`, es seguro que hay algo.

### 3 · Abrirlo

Con `match`, como cualquier `enum`. En el capítulo 8, pedir un elemento que no existe acababa en pánico. `get` hace lo mismo que los corchetes, pero devuelve un paquete:

```rust
fn main() {
    let notas = [7, 9, 5];
    for i in [1, 8] {
        match notas.get(i) {
            Some(n) => println!("En la {i} hay un {n}"),
            None => println!("La {i} no existe"),
        }
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-3.json","config":{"etiqueta":"get","idea":"La misma pregunta dos veces. La primera hay respuesta; la segunda, no, y el programa sigue.","titulo":"Pedir sin caerse"}}
```

Y si solo interesa el caso en que hay algo, sirve el `if let` del capítulo 11: `if let Some(n) = notas.get(i) { … }`.

### 4 · Abrirlo a lo bruto

A veces uno está seguro de que el paquete está lleno y no quiere escribir un `match`. Para eso está **`unwrap`** («desenvuelve»), que ya has usado con `parse`:

```rust
fn main() {
    let notas = [7, 9, 5];
    let novena = notas.get(8);
    let n = novena.unwrap();
    println!("{n}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-4.json","config":{"etiqueta":"unwrap","idea":"unwrap rompe el envoltorio sin mirar. Si dentro no hay nada, el programa entra en pánico.","titulo":"Uno estaba seguro"}}
```

El mensaje lo dice claro: *called `Option::unwrap()` on a `None` value*, «se ha desenvuelto un `None`».

`unwrap` está bien para probar algo deprisa. En un programa de verdad es mejor **`expect`**, que hace lo mismo pero te obliga a escribir por qué estabas tan seguro: `notas.get(8).expect("el curso tiene nueve notas")`. Cuando falle, esa frase te dirá dónde mirar.

### 5 · Tener un plan B

Un sensor da la temperatura de la sala. El del patio se ha estropeado.

```rust
fn main() {
    let sala: Option<i32> = Some(21);
    let patio: Option<i32> = None;
    let a = sala.unwrap_or(0);
    let b = patio.unwrap_or(0);
    println!("Sala, {a} grados; patio, {b} grados");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-5.json","config":{"etiqueta":"unwrap_or","idea":"Si hay algo, sácalo. Si no, usa este otro valor.","titulo":"Dos sensores"}}
```

Cómodo y sin pánico. Pero lee otra vez lo que ha escrito: *patio, 0 grados*. **Es mentira.** En el patio no hace cero grados: no se sabe. Un plan B solo sirve si de verdad significa lo mismo que no tener nada; las veces que se ha pulsado un botón nuevo son cero, pero la temperatura de un sensor roto, no.

### 6 · El paquete con una nota

`parse` puede fallar por muchas razones, y conviene saber cuál. Por eso devuelve un `Result`:

```rust
fn main() {
    let bien = "42".parse::<i32>();
    let mal = "4z".parse::<i32>();
    match mal {
        Ok(n) => println!("Es el {n}"),
        Err(motivo) => println!("No vale: {motivo}"),
    }
    println!("{bien:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-6.json","config":{"etiqueta":"Result","idea":"El mismo sitio sirve para el número o para el motivo. La etiqueta dice cuál de los dos es.","titulo":"Un texto que no era un número"}}
```

El `::<i32>` le dice a `parse` en qué tipo tiene que convertirlo. Y el motivo, en inglés, es que hay un carácter que no es una cifra.

Un `Result` se abre como un `Option`: con `match`, con `if let`, con `unwrap`, con `expect` y con `unwrap_or`. Y si llamas a una función que devuelve uno y no haces **nada** con él, el compilador te lo recuerda: *unused `Result` that must be used*.

### 7 · Escribir tus propias notas

```rust
fn precio(texto: &str) -> Result<i32, String> {
    let n: i32 = match texto.parse() {
        Ok(n) => n,
        Err(_) => return Err(String::from("no es un número")),
    };
    if n < 0 {
        return Err(String::from("es negativo"));
    }
    Ok(n)
}

fn main() {
    for t in ["25", "-3", "gratis"] {
        match precio(t) {
            Ok(n) => println!("{t}: {n} euros"),
            Err(motivo) => {
                println!("{t}: {motivo}");
            }
        }
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-7.json","config":{"etiqueta":"Err(…)","idea":"Cada vez que algo no cuadra, la función sale por la puerta de atrás con una nota.","titulo":"Leer un precio"}}
```

La función tiene tres salidas: dos `Err` y, si llega al final, un `Ok`. Es una forma de escribir muy habitual: **primero se descarta lo que está mal**, y lo que queda ya es bueno.

### 8 · Que lo decida otro

Muchas veces la función que se encuentra el problema no sabe qué hacer con él. Lo natural es **pasárselo a quien la llamó**. Con `match` cansa, porque siempre es lo mismo:

```text
let x: i32 = match a.parse() {
    Ok(n) => n,
    Err(e) => return Err(e),
};
```

«Si ha ido bien, dame lo de dentro; si no, sal de la función con el motivo». Se usa tanto que tiene un símbolo propio, **`?`**:

```rust
use std::num::ParseIntError;

fn suma(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse()?;
    let y: i32 = b.parse()?;
    Ok(x + y)
}

fn main() {
    let uno = suma("3", "4");
    let otro = suma("3", "hola");
    println!("{uno:?}");
    println!("{otro:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-8.json","config":{"etiqueta":"?","idea":"Con 3 y 4 llega hasta el final. Con «hola», la función termina en la línea 5 y la 6 no se ejecuta.","titulo":"Una salida de emergencia"}}
```

Cada `?` es una **salida de emergencia** señalizada. Al leer la función ves la idea sin ruido, y a la vez ves todos los sitios por los que puede acabar antes de tiempo.

Como sale con un `Err`, la función tiene que devolver un `Result`. Si devuelve un `Option`, también sirve, pero entonces detrás de cada `?` tiene que haber un `Option`.

### 9 · ¿Pánico o `Result`?

Ya tienes las dos formas de fallar. La regla es sencilla:

- **`Result`**, para lo que puede pasar aunque el programa esté bien: el usuario se equivoca al escribir, el archivo no está, se va la conexión.
- **Pánico**, para lo que solo puede pasar si **el programa está mal**: pedir el elemento 8 de una lista de 3. Ahí no hay nada que decidir; hay que arreglarlo.

### 10 · Cuando escribe el usuario

El caso más claro de la primera lista es el teclado. Lo que escribe una persona no lo controla el programa: puede escribir un número, una palabra o nada. Así que lo que se lee del teclado llega como texto, y convertirlo en un número siempre da un `Result`.

Este programa pregunta una edad hasta que le dan una que sirve. En el visualizador, el usuario contesta tres veces: «veinte», «300» y «20».

```rust
use std::io;

fn main() {
    loop {
        println!("¿Cuántos años tienes?");
        let mut linea = String::new();
        io::stdin().read_line(&mut linea).expect("no se puede leer el teclado");
        match linea.trim().parse::<u8>() {
            Ok(edad) => {
                println!("El año que viene tendrás {}", edad + 1);
                break;
            }
            Err(motivo) => println!("«{}» no es una edad: {motivo}", linea.trim()),
        }
    }
}
```

:::{tip} Predice
«veinte» no es un número, así que no vale. ¿Y «300»? Es un número, pero la edad es un `u8`, como el cuentakilómetros del capítulo 3. ¿Qué crees que dirá el programa?
:::

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-10.json","config":{"etiqueta":"read_line","idea":"Lo que escribe el usuario llega como texto. Convertirlo en número puede salir bien o mal, y el programa tiene un camino para cada cosa.","titulo":"Pregunta hasta que te contesten","entrada":"veinte\n300\n20\n"}}
```

Tres detalles que conviene ver en la traza:

- `read_line` **añade** lo leído a lo que ya hubiera en el `String`, y deja también el salto de línea de la tecla Intro: `linea` pasa a valer `"veinte\n"`. Por eso se crea un `String` vacío en cada vuelta, y por eso hace falta `trim()`, que quita los espacios y los saltos de línea de los extremos.
- «300» no llega a la edad: no cabe en un `u8`, y `parse` lo dice con otro motivo, *number too large to fit in target type*. El mismo `Err`, otra nota dentro.
- `read_line` también devuelve un `Result`, porque leer del teclado puede fallar. Pero eso casi nunca pasa, y si pasa no hay nada sensato que hacer, así que se abre con `expect`: un `unwrap` que, si entra en pánico, dice por qué.

::::{div}
:class: afondo
### 11 · El último `?`

Si todos se lo pasan al de arriba, al final llega a `main`. Y `main` también puede devolver un `Result`:

```rust
use std::num::ParseIntError;

fn main() -> Result<(), ParseIntError> {
    let edad: u8 = "treinta".parse()?;
    println!("El año que viene, {}", edad + 1);
    Ok(())
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-9.json","config":{"etiqueta":"código 1","idea":"main se lo pasa al sistema operativo: escribe el motivo y acaba con el código 1.","titulo":"Cuando no queda nadie arriba"}}
```

El `()` es «nada»: si todo va bien, no hay resultado que dar, y por eso acaba en `Ok(())`. Si sale con un `Err`, Rust escribe el motivo y el programa termina con el código 1, que es como los programas de la terminal dicen que han fallado.

### 12 · Motivos con forma de `enum`

Un motivo escrito en un `String` sirve para enseñárselo a una persona. Si quien lo recibe es otra parte del programa, que tiene que **decidir** qué hacer, es mejor un `enum`:

```text
#[derive(Debug)]
enum Fallo {
    NoEsNumero,
    Negativo(i32),
}

impl From<ParseIntError> for Fallo {
    fn from(_: ParseIntError) -> Fallo {
        Fallo::NoEsNumero
    }
}

fn precio(texto: &str) -> Result<i32, Fallo> {
    let n: i32 = texto.parse()?;
    if n < 0 {
        return Err(Fallo::Negativo(n));
    }
    Ok(n)
}
```

Fíjate en el `?`. `parse` falla con un `ParseIntError`, pero `precio` devuelve un `Fallo`. El `?` hace la conversión solo, porque en el bloque del medio le has enseñado cómo. Esa forma de escribir, `impl … for …`, es la del capítulo 14.

### 13 · Un paquete que no pesa

¿Cuánto cuesta envolver? Un `Option<i32>` ocupa 8 bytes, el doble que un `i32`: hace falta sitio para la etiqueta. Pero un `Option<&i32>` ocupa 8, **lo mismo que un `&i32`**.

Es el truco del capítulo 11, la etiqueta escondida en un valor imposible. Un préstamo es una dirección, y ninguna dirección es cero. Así que ocho ceros quieren decir `None`.

Es, byte a byte, lo mismo que el `NULL` de C. La diferencia no está en el aire, sino en tierra: aquí el compilador no te deja usarlo sin mirar.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| «No hay nada» | `None`, de un `Option` | `NULL` | `None` |
| ¿Qué puede no tener nada? | Solo lo que diga `Option` | Cualquier puntero | Cualquier variable |
| Usarlo sin mirar | No compila | Compila, y suele acabar con el programa | `TypeError` al ejecutar |
| «Ha fallado, y este es el motivo» | `Result` | Un número especial, como −1 | Una excepción |
| ¿Se ve en la firma que puede fallar? | Sí | No | No |
| Pasárselo a quien llamó | `?` | Un `if` y un `return`, a mano | Va solo, sin que se vea |
| No hacer caso del fallo | El compilador avisa | No pasa nada, de momento | El programa se para |

Comprobado con Rust 1.100, GCC 13 y Python 3.13.
:::

## Conexiones

- **Historia.** La idea de que cualquier referencia pueda apuntar a «nada» la tuvo Tony Hoare en 1965, al diseñar un lenguaje llamado ALGOL W. Lo hizo, según él mismo, porque era muy fácil de programar. En 2009 dio una charla para reconocerlo, y le puso de título [«El error de los mil millones de dólares»](https://www.infoq.com/presentations/Null-References-The-Billion-Dollar-Mistake-Tony-Hoare/).
- **Matemáticas.** Dividir es una **función parcial**: en algunos puntos no está definida. Hay dos maneras de arreglarla. Una es recortar el dominio y quitar el cero. La otra es ampliar el conjunto de llegada con un valor más, «no hay resultado», y entonces está definida siempre. `Option` es la segunda.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/capitulos/punteros","texto":"`NULL`, el puntero que no apunta a ningún sitio. El compilador deja usarlo, y entonces el programa se estrella."},
{"libro":"sql","ruta":"/capitulos/where","texto":"Allí `NULL` es «no se sabe». Y no es igual a nada, ni siquiera a otro `NULL`."},
{"libro":"haskell","ruta":"/capitulos/maybe-either","texto":"Los mismos paquetes, con otros nombres: `Maybe` y `Either`."},
{"libro":"go","ruta":"/capitulos/errores","texto":"Las funciones devuelven dos cosas, el resultado y el error. Mirar el segundo es cosa tuya."}
]}
```

## La grieta

Con `Option` ya se puede escribir una agenda como es debido: le das un nombre y, si está, te da el teléfono. Pero la de este libro es un array, y tiene dos problemas. El primero es que **no crece**: si hay tres contactos, no cabe el cuarto. El segundo es que para encontrar a alguien hay que mirarlos **uno a uno**. Con tres, da igual. ¿Y con un millón?

## Ejercicios

1. **¿Qué devuelve?** Para cada función, elige entre un valor a secas, un `Option` y un `Result`: (a) la primera letra de un texto; (b) lo que hay escrito en un archivo; (c) la longitud de un texto; (d) el hermano mayor de una persona.

2. **¿Qué escribe?**

   ```text
   let a: Option<i32> = Some(5);
   let b: Option<i32> = None;
   println!("{}", a.unwrap_or(1));
   println!("{}", b.unwrap_or(1));
   println!("{:?} {}", a, b.is_some());
   println!("{}", b.unwrap());
   ```

3. **La raíz.** Escribe una función `raiz(x: f64) -> Option<f64>`, que no dé nada si el número es negativo. La raíz de `x` es `x.sqrt()`. Pruébala con 9 y con −1.

4. **No hay salida.** ¿Por qué no compila? Arréglalo.

   ```text
   fn mitad(texto: &str) -> i32 {
       let n: i32 = texto.parse()?;
       n / 2
   }
   ```

5. **Pedir la edad.** Escribe `edad(texto: &str) -> Result<u32, String>`, con dos motivos posibles: `"no es un número"` y `"nadie tiene tantos años"`, si pasa de 120. ¿Qué motivo daría con `"300"` si lo leyeras como un `u8`?

6. **¿Pánico o `Result`?** (a) El usuario escribe una fecha que no existe. (b) Una función que tú has escrito recibe un mes 13 de otra que también has escrito tú. (c) No hay conexión a internet. (d) El archivo con las preguntas, que va dentro del propio programa, está vacío.

::::{div}
:class: afondo
7. **Sumarlos todos.** Escribe una función `total(textos: &[&str]) -> Result<i32, ParseIntError>` que sume una lista de números escritos como textos. Pruébala con `["3", "4", "5"]` y con `["3", "x", "5"]`.

8. **Contar paquetes.** ¿Cuántos valores distintos puede tener un `Option<bool>`? ¿Y un `Option<Option<bool>>`? ¿Cuántos bytes ocupa cada uno? Compruébalo con `size_of` y explica cómo es posible.
::::

## Solucionario

1. (a) `Option`: el texto puede estar vacío. (b) `Result`: puede fallar por muchas razones, y conviene saber cuál. (c) Un valor: siempre la hay, aunque sea cero. (d) `Option`: no todo el mundo tiene, y eso no es ningún fallo.
2. `5`, `1` y `Some(5) false`. La última línea entra en pánico.
3. Con 9 da `Some(3.0)`; con −1, `None`:

   ```text
   fn raiz(x: f64) -> Option<f64> {
       if x < 0.0 {
           None
       } else {
           Some(x.sqrt())
       }
   }

   fn main() {
       println!("{:?} {:?}", raiz(9.0), raiz(-1.0));
   }
   ```

4. Es un E0277. El `?` sale de la función con un `Err`, pero la firma dice que devuelve un `i32`. Hay que cambiar la firma, y envolver el resultado:

   ```text
   fn mitad(texto: &str) -> Result<i32, std::num::ParseIntError> {
       let n: i32 = texto.parse()?;
       Ok(n / 2)
   }
   ```

5. Con un `u8`, `"300"` daría «no es un número», que no es cierto: lo que pasa es que no cabe. Por eso se lee como `u32`.

   ```text
   fn edad(texto: &str) -> Result<u32, String> {
       let n: u32 = match texto.parse() {
           Ok(n) => n,
           Err(_) => return Err(String::from("no es un número")),
       };
       if n > 120 {
           return Err(String::from("nadie tiene tantos años"));
       }
       Ok(n)
   }

   fn main() {
       println!("{:?} {:?} {:?}", edad("30"), edad("300"), edad("treinta"));
   }
   ```

6. (a) `Result`: los usuarios se equivocan. (b) Pánico: el programa tiene un error, y hay que arreglarlo. (c) `Result`. (d) Pánico: si va dentro del programa y está vacío, quien lo hizo se equivocó.

::::{div}
:class: afondo
7. El `?` también funciona dentro de un bucle: en cuanto uno falla, sale de la función entera. Escribe `Ok(12)` y `Err(ParseIntError { kind: InvalidDigit })`.

   ```text
   use std::num::ParseIntError;

   fn total(textos: &[&str]) -> Result<i32, ParseIntError> {
       let mut suma = 0;
       for t in textos {
           let n: i32 = t.parse()?;
           suma += n;
       }
       Ok(suma)
   }

   fn main() {
       println!("{:?}", total(&["3", "4", "5"]));
       println!("{:?}", total(&["3", "x", "5"]));
   }
   ```

8. Un `bool` tiene 2 valores; `Option` añade uno, así que 3; y otro `Option`, uno más: 4. Los dos ocupan **un solo byte**. En un byte caben 256 números y un `bool` solo usa el 0 y el 1, así que quedan 254 valores imposibles para esconder etiquetas.
::::
