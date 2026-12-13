---
title: Expresiones, conversiones y desbordamiento
subtitle: Qué pasa cuando el número no cabe
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

Un coche antiguo tiene un cuentakilómetros de cinco ruedas. Cuando marca 99 999 y el coche avanza un kilómetro más, las cinco ruedas giran a la vez y marca **00 000**.

El coche no es nuevo. Pero quien mire el cuentakilómetros creerá que sí. Lo malo no es que el número no quepa: lo malo es que **nadie se ha enterado**.

## La pregunta

En un ordenador los números también tienen un número fijo de ruedas: los bytes de su tipo. ¿Qué debería hacer un programa cuando el resultado de una cuenta no cabe?

## La idea

Una cuenta como `7 + 8 * 2` es una **expresión**: un trozo de programa que, al calcularse, da un valor. Las expresiones de Rust cumplen dos reglas:

1. **Los dos lados de una operación son del mismo tipo**, y el resultado también lo es. Para mezclar, conviertes tú.
2. **Si el resultado no cabe en el tipo, nadie calla.** Si el compilador lo ve venir, no compila. Si no podía saberlo, el programa se para con un pánico en cuanto ocurre.

Puedes pedir otra cosa, como que dé la vuelta igual que el cuentakilómetros. Pero tienes que pedirlo.

## Construcción

### 1 · El orden de las cuentas

Las operaciones son `+`, `-`, `*`, `/` y `%`, que da el resto de la división entera. El orden es el de clase de Matemáticas: primero los paréntesis, después las multiplicaciones, divisiones y restos, y al final las sumas y restas. En caso de empate, de izquierda a derecha.

:::{tip} Predice
¿Valen lo mismo `a` y `b`?
:::

```rust
fn main() {
    let a = 7 + 8 + 9 / 3;
    let b = (7 + 8 + 9) / 3;
    let resto = 17 % 5;
    println!("{a} {b} {resto}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/03-expresiones-1.json","config":{"etiqueta":"+ - * / %","idea":"Una expresión se calcula entera, y lo que se guarda es el resultado.","titulo":"El orden de las cuentas"}}
```

No. En `a`, la división va primero: 7 + 8 + 3 = 18. En `b`, los paréntesis mandan sumar antes: 24 / 3 = 8. Es el error de siempre al hacer una media.

`17 % 5` da 2: 17 entre 5 son 3, y sobran 2.

Cuando una variable se cambia a partir de su propio valor hay una forma corta: `puntos += 5` quiere decir `puntos = puntos + 5`. Igual con `-=`, `*=`, `/=` y `%=`.

### 2 · No se mezclan

Tres bolígrafos a 2,50 €. La cuenta es fácil, pero el precio lleva decimales y la cantidad no.

```rust
fn main() {
    let precio = 2.5;
    let cantidad = 3;
    let total = precio * cantidad;
    println!("Son {total} euros");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/03-expresiones-2.json","config":{"etiqueta":"E0277","idea":"Multiplicar necesita dos números del mismo tipo. Rust no convierte ninguno por su cuenta.","titulo":"Un decimal por un entero","traduce":{"cannot multiply `{float}` by `{integer}`":"no se puede multiplicar un número con decimales por un entero"}}}
```

Es el mismo error que viste en el capítulo 1 al dividir `7 / 2.0`, ahora con variables. Y la misma razón: convertir un número en otro a veces pierde algo, y Rust quiere que lo sepas.

### 3 · Convertir con `as`

Para convertir se escribe `as` y el tipo: `cantidad as f64` es el valor de `cantidad`, convertido en un `f64`. La variable no cambia.

:::{tip} Predice
`total` vale 7.5. ¿Cuánto vale `total as i32`?
:::

```rust
fn main() {
    let precio = 2.5;
    let cantidad = 3;
    let total = precio * cantidad as f64;
    let euros = total as i32;
    println!("Son {total}, o sea, {euros} euros y pico");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/03-expresiones-3.json","config":{"etiqueta":"as","idea":"as da el valor convertido a otro tipo. La variable de la que sale se queda como estaba.","titulo":"Bolígrafos y euros"}}
```

De decimal a entero, `as` **quita los decimales**. No redondea: 7.5 da 7, y 7.99 también daría 7.

`as` se hace antes que la multiplicación. Por eso `precio * cantidad as f64` convierte solo `cantidad`.

### 4 · Lo que se pierde al convertir

`as` siempre obedece. Incluso cuando no cabe.

```rust
fn main() {
    let grande = 300;
    let chico = grande as u8;
    let negativo = -1;
    let positivo = negativo as u32;
    println!("{chico} {positivo}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/03-expresiones-4.json","config":{"etiqueta":"as, sin red","idea":"Entre enteros, as no hace cuentas: se queda con los bytes que caben y los lee de otra manera.","titulo":"Convertir sin mirar"}}
```

Mira los bytes, que lo explican todo:

- `grande` es `2c 01 00 00`. En un `u8` solo cabe el primero, `2c`, que es 44. El resto se pierde.
- `negativo` y `positivo` tienen **los mismos bytes**, `ff ff ff ff`. En un `i32`, que tiene signo, se leen como −1. En un `u32`, que no lo tiene, como 4 294 967 295.

Al escribir `as` firmas que sabes lo que haces. Es uno de los pocos sitios en los que Rust te deja perder datos sin decir nada.

### 5 · No cabe, y se ve en tierra

Volvamos al cuentakilómetros, con un `u8`, que llega hasta 255.

```rust
fn main() {
    let km: u8 = 255;
    let uno_mas = km + 1;
    println!("Llevas {uno_mas} km");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/03-expresiones-5.json","config":{"etiqueta":"no compila","idea":"El compilador hace la cuenta por adelantado, ve que no cabe y no deja despegar.","titulo":"255 + 1, a la vista","traduce":{"this arithmetic operation will overflow":"esta cuenta se va a desbordar","attempt to compute `u8::MAX + 1_u8`, which would overflow":"intenta calcular 255 + 1, que se desbordaría"}}}
```

Que el resultado no quepa se llama **desbordamiento**; en inglés, *overflow*. Aquí el compilador tiene los dos números delante, hace la cuenta y no lo deja pasar.

### 6 · No cabe, y se ve en el aire

En los programas de verdad, los números vienen de fuera: alguien los escribe, o están en un archivo. Llegan como texto y hay que convertirlos. Eso hace `"255".parse()`: lee el texto `"255"` y da el número 255. El `.unwrap()` de detrás quiere decir «y si no es un número, entra en pánico»; en el capítulo 12 verás formas mejores de decirlo.

Lo que importa ahora: el valor sale de un texto, y el compilador ya no lo calcula por adelantado.

```rust
fn main() {
    let km: u8 = "255".parse().unwrap();
    println!("Llevas {km} km");
    let uno_mas = km + 1;
    println!("Ahora llevas {uno_mas} km");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/03-expresiones-6.json","config":{"etiqueta":"pánico","idea":"Compila, porque el valor de km no se sabe hasta que el programa está en marcha. Pero al sumar, Rust comprueba.","titulo":"255 + 1, en pleno vuelo"}}
```

El programa despega, escribe la primera línea y, al sumar, se para: `attempt to add with overflow`, «intento de sumar con desbordamiento». La última línea no llega a ejecutarse.

Parece duro. Pero compáralo con el cuentakilómetros: un programa que se para avisando es mucho mejor que uno que sigue con un 0 creyendo que todo va bien.

### 7 · Decir qué quieres

A veces dar la vuelta es justo lo que hace falta. A las 23 h le siguen las 0 h, y está bien así. Para esos casos, los enteros traen sus propias formas de sumar.

```rust
fn main() {
    let km: u8 = 255;
    let vuelta = km.wrapping_add(1);
    let tope = km.saturating_add(1);
    let quiza = km.checked_add(1);
    println!("{vuelta} {tope} {quiza:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/03-expresiones-7.json","config":{"etiqueta":"tres formas de sumar","idea":"Cada una dice, en su nombre, qué hacer si el resultado no cabe.","titulo":"Desbordarse a propósito"}}
```

| Se escribe | Si no cabe… | 255 + 1 da |
|---|---|---|
| `km + 1` | se para | pánico |
| `km.wrapping_add(1)` | da la vuelta, como el cuentakilómetros | 0 |
| `km.saturating_add(1)` | se queda en el tope, como el volumen de un altavoz | 255 |
| `km.checked_add(1)` | dice que no hay resultado | `None` |

La última es especial: no da un número, sino un «quizá haya un número». Si cabe, da `Some(…)` con el resultado dentro; si no, `None`, «nada». Por eso su tipo no es `u8`, sino `Option<u8>`, y para escribirlo hace falta `{:?}` en lugar de `{}`. Es una de las mejores ideas de Rust, y tiene su capítulo, el 12.

También las hay para restar y multiplicar: `wrapping_sub`, `checked_mul`…

### 8 · Los decimales no son exactos

Una última sorpresa, que no es solo de Rust.

:::{tip} Predice
¿Es `0.1 + 0.2` igual a `0.3`?
:::

```rust
fn main() {
    let suma = 0.1 + 0.2;
    let tres = 0.3;
    println!("{suma} y {tres}");
    println!("¿Son iguales? {}", suma == tres);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/03-expresiones-8.json","config":{"etiqueta":"f64","idea":"Un f64 tiene 8 bytes, y en ellos no caben todos los números. Guarda el más cercano que puede.","titulo":"0.1 + 0.2"}}
```

No lo es. Los bytes se parecen mucho, pero el primero es `34` en uno y `33` en el otro.

La razón es la misma por la que 1/3 no se puede escribir entero con decimales: 0,3333… no acaba nunca. Un `f64` guarda los números en base 2, y en base 2 el que no acaba nunca es 0,1. Se guarda el más cercano que cabe. Al sumar, los errores se juntan y a veces asoman.

De ahí sale una regla de oro: **los números con decimales no se comparan con `==`**. Se mira si están cerca:

```text
let cerca = (suma - tres).abs() < 0.000001;
```

`abs` da el valor absoluto; para usarlo, el tipo tiene que estar escrito: `let suma: f64 = 0.1 + 0.2;`. Si la diferencia es menor que una millonésima, se dan por iguales. Con `==` sale `false`; con esto, `true`.

::::{div}
:class: afondo
### 9 · Con prisa, Rust no comprueba

Comprobar cada suma cuesta un poco de tiempo. Cuando se compila para publicar, con `cargo build --release` o con `rustc -O`, Rust **deja de comprobar el desbordamiento**, y la cuenta da la vuelta. El programa del apartado 6, compilado así:

```text
$ rustc --edition 2024 -O programa.rs
$ ./programa
Llevas 255 km
Ahora llevas 0 km
```

Por eso hay que probar los programas sin `--release`, y por eso, si dar la vuelta es lo que quieres, conviene escribir `wrapping_add`, que hace lo mismo siempre. Si prefieres que se compruebe también al publicar, existe `-C overflow-checks=on`; en Cargo, `overflow-checks = true` en el perfil `release` de `Cargo.toml`.

Ni siquiera entonces es como en C. En C, si se desborda un entero con signo, el resultado **no está definido**: el compilador puede hacer lo que quiera. En Rust da la vuelta, y punto.

### 10 · Conversiones con red

`as` obedece siempre. Hay otras dos formas de convertir que no pierden nada:

- **`from`**, cuando siempre cabe: `i64::from(7_i32)` da 7. Todo `i32` cabe en un `i64`, y por eso existe. `u8::from(300_i32)` ni siquiera compila.
- **`try_from`**, cuando quizá no quepa: `u8::try_from(200)` da `Ok(200)`, y `u8::try_from(300)` da un error, que puedes tratar como quieras.

De decimal a entero, `as` también tiene su tope: `1000.0 as u8` da 255, no 232.

### 11 · Dividir números negativos

`-7 / 2` da −3: se quitan los decimales de −3,5, acercándose al cero. Y `-7 % 3` da −1, porque el resto toma el signo del primero. Para el resto de las Matemáticas, el que nunca es negativo, está `rem_euclid`: `(-7_i32).rem_euclid(3)` da 2.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| 255 + 1, en un byte sin signo | Pánico | 0, sin avisar | 256: sus enteros crecen |
| El mayor `i32`, más 1 | Pánico | Indefinido: puede pasar cualquier cosa | Crece |
| Mezclar entero y decimal | Conviertes tú, con `as` | Convierte solo | Convierte solo |
| Quitar los decimales de 7.9 | `7.9 as i32` → 7 | `(int) 7.9` → 7 | `int(7.9)` → 7 |
| `0.1 + 0.2 == 0.3` | `false` | Falso (0) | `False` |

Comprobado con Rust 1.100, GCC 13 y Python 3.13.
:::

## Conexiones

- En 1996, el primer cohete Ariane 5 se destruyó menos de un minuto después de despegar: un número con decimales no cabía en un entero de 16 bits al convertirlo. El programa se dio cuenta y se paró, pero nadie había pensado qué hacer si eso pasaba. Pararse a tiempo es el primer paso; el segundo, prever el fallo, llega en el capítulo 12.
- Que 0,1 no sea exacto no es inevitable. El [libro de SageMath](https://sage.antonychanes.com/capitulos/exacto-aproximado) calcula con fracciones de verdad, y allí 1/10 + 2/10 es exactamente 3/10.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/capitulos/expresiones","texto":"Las mismas cuentas, sin nadie que compruebe. Allí los tipos se convierten solos, y el cuentakilómetros da la vuelta callado."},
{"libro":"sage","ruta":"/capitulos/exacto-aproximado","texto":"Cuándo un número es exacto y cuándo es solo una aproximación."},
{"libro":"haskell","ruta":"/capitulos/tipos","texto":"Dos enteros para elegir: `Int`, con un número fijo de ruedas, e `Integer`, que crece lo que haga falta."},
{"libro":"go","ruta":"/capitulos/numeros","texto":"Tampoco mezcla tipos sin permiso. Pero si una suma se desborda, da la vuelta sin avisar."}
]}
```

## La grieta

Nuestros programas van siempre en línea recta: primera línea, segunda, tercera, fin. El cuentakilómetros necesita algo más: «**si** marca 255, avisa; si no, suma 1». Y un viaje entero, más todavía: «suma 1, **y otra vez, y otra**, hasta llegar». ¿Cómo se le dice a un programa que elija, o que repita?

## Ejercicios

1. **Cuentas.** ¿Cuánto vale cada una? (a) `2 + 3 * 4`; (b) `(2 + 3) * 4`; (c) `20 / 3 * 3`; (d) `20 * 3 / 3`. ¿Por qué (c) y (d) no coinciden?

2. **La nota media.** Tienes tres notas enteras: 7, 8 y 8. `(7 + 8 + 8) / 3` da 7. Escribe la expresión que da la media con sus decimales.

3. **Horas, minutos y segundos.** Una película dura 7 384 segundos. Con `/` y `%`, escribe un programa que diga cuántas horas, minutos y segundos son.

4. **`as`.** ¿Cuánto vale cada una? (a) `3.99 as i32`; (b) `-3.99 as i32`; (c) `n as u8`, si `n` vale 256; (d) `true as i32`.

5. **¿En tierra o en el aire?** ¿En cuáles de estos casos no compila, en cuáles hay un pánico y en cuáles no pasa nada?

   ```text
   (a)  let x: u8 = 200 + 100;
   (b)  let y: u8 = "200".parse().unwrap();   y después   y + 100
   (c)  let z = 10 / 0;
   (d)  let w = 1.0 / 0.0;
   ```

6. **Elige la suma.** ¿Qué usarías en cada caso: `wrapping_add`, `saturating_add` o `checked_add`? (a) el volumen de un altavoz; (b) el ángulo de un mando giratorio guardado en un `u8`, donde a 255 le sigue 0; (c) el saldo de una cuenta bancaria.

::::{div}
:class: afondo
7. **A toda prisa.** Compila el programa del apartado 6 con `rustc --edition 2024 -O programa.rs`. ¿Qué escribe? Ahora añade `-C overflow-checks=on`. ¿Qué cambia?

8. **¿Qué día fue?** Numera los días desde el domingo, que es el 0, hasta el sábado, que es el 6. Hoy es miércoles, 3. ¿Qué día fue hace 9 días? Compara `(3 - 9) % 7` con `(3_i32 - 9).rem_euclid(7)`.
::::

## Solucionario

1. (a) 14. (b) 20. (c) 18: `20 / 3` da 6, sin decimales, y 6 · 3 = 18. (d) 20: `20 * 3` da 60, y 60 entre 3 son 20. No coinciden porque en (c) los decimales se pierden antes de multiplicar.
2. `(7 + 8 + 8) as f64 / 3.0`, que da 7.666666666666667. Hay que convertir **antes** de dividir: `((7 + 8 + 8) / 3) as f64` daría 7, porque los decimales ya se habrían perdido.
3. Son 2 h, 3 min y 4 s:

   ```text
   fn main() {
       let total = 7384;
       let horas = total / 3600;
       let minutos = total % 3600 / 60;
       let segundos = total % 60;
       println!("{horas} h {minutos} min {segundos} s");
   }
   ```

4. (a) 3. (b) −3: se quitan los decimales. (c) 0: 256 es `00 01 00 00`, y el primer byte es `00`. (d) 1; `false` daría 0.
5. (a) No compila: `this arithmetic operation will overflow`. (b) Compila, y hay un pánico al sumar: el compilador no sabe qué número hay en el texto. (c) No compila: `this operation will panic at runtime`. (d) No pasa nada malo: con decimales, `1.0 / 0.0` da `inf`, infinito.
6. (a) `saturating_add`: al llegar al máximo, se queda ahí. (b) `wrapping_add`: un mando que gira da la vuelta. (c) `checked_add`: con el dinero, si algo no cabe, hay que enterarse y decidir.

::::{div}
:class: afondo
7. Con `-O` escribe `Ahora llevas 0 km`: ha dado la vuelta sin avisar. Con `-C overflow-checks=on` vuelve el pánico.
8. `(3 - 9) % 7` da −6, que no es ningún día. `(3_i32 - 9).rem_euclid(7)` da 1: fue lunes.
::::
