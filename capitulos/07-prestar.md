---
title: "Prestar: & y &mut"
subtitle: Muchas visitas o una obra
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

Quieres enseñarle a una amiga lo que guardas en el trastero. ¿Le das la tarjeta? Claro que no. Vas con ella, abres, mira lo que quiera y se marcha. La tarjeta no ha salido de tu bolsillo.

Hay dos clases de personas que pueden entrar:

- **Las visitas**, que solo miran. Pueden entrar todas las que quepan: no se molestan.
- **Los de las obras**, que cambian cosas: mueven estanterías, añaden cajas, tiran un tabique. Esos tienen que entrar **solos**. Nadie quiere estar mirando un estante mientras otro lo arranca.

Y una norma más, de sentido común: no se vacía un trastero con gente dentro.

## La pregunta

En el capítulo 6, para que una función leyera un libro había que entregárselo, y se perdía. ¿Cómo se le deja un dato a alguien **sin dejar de ser su dueño**?

## La idea

Prestándolo. Un **préstamo** (o *referencia*) es la dirección de un dato que es de otro. Hay dos clases:

| Se escribe | Es | Deja… |
|---|---|---|
| `&libro` | Una visita | mirar |
| `&mut libro` | Una obra | mirar y cambiar |

Y dos reglas:

1. A la vez puede haber **muchas visitas o una sola obra**. Nunca las dos cosas.
2. Ningún préstamo puede durar más que el dato prestado.

Como siempre en Rust, se comprueban en tierra. Las vigila una parte del compilador que tiene nombre propio: el **verificador de préstamos**, o *borrow checker*.

## Construcción

### 1 · Una visita

Este es el programa del libro que no volvía, con dos `&` de más:

:::{tip} Predice
Cuando termine `lee`, ¿se liberará el texto?
:::

```rust
fn lee(libro: &String) {
    println!("Leo {libro}");
}

fn main() {
    let mio = String::from("El Quijote");
    lee(&mio);
    println!("{mio} sigue siendo mío");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-1.json","config":{"etiqueta":"&mio","idea":"libro no tiene la tarjeta: solo sabe dónde está quien la tiene. Al terminar, se va con las manos vacías.","titulo":"Un libro que sí vuelve"}}
```

Los dos `&` son las dos mitades del mismo trato:

- En la firma, `libro: &String` dice «me basta con que me lo prestes».
- En la llamada, `lee(&mio)` dice «te lo presto».

Fíjate en el marco de `lee`. `libro` no ocupa 24 bytes, sino 8: es solo una dirección, la de `mio`. Como no es la dueña, al desaparecer no libera nada. Y `mio` nunca sale tachada.

### 2 · Las visitas que quieras

```rust
fn main() {
    let mio = String::from("El Quijote");
    let ana = &mio;
    let luis = &mio;
    println!("{ana}, {luis} y {mio}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-2.json","config":{"etiqueta":"& &","idea":"Un solo texto, una sola dueña y dos visitas. En el montón no se copia nada.","titulo":"Tres formas de mirar lo mismo"}}
```

Un préstamo también se puede guardar en una variable. Aquí hay tres nombres para llegar al mismo texto, pero solo `mio` es la dueña. `ana` y `luis` ocupan 8 bytes cada una y contienen la misma dirección.

Mirar no molesta, así que puede haber cien.

### 3 · Se mira, pero no se toca

¿Y si una visita intenta cambiar algo?

```rust
fn dedica(libro: &String) {
    libro.push_str(", para Ana");
}

fn main() {
    let mio = String::from("El Quijote");
    dedica(&mio);
    println!("{mio}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-3.json","config":{"etiqueta":"E0596","idea":"La firma promete que solo va a mirar. El cuerpo intenta escribir.","titulo":"Una visita con rotulador"}}
```

No compila. Y eso es muy útil: cuando veas `&String` en una firma, sabes **sin leer la función** que tu texto saldrá de ella igual que entró.

### 4 · Una obra

Para cambiar algo prestado hace falta `&mut`:

```rust
fn dedica(libro: &mut String) {
    libro.push_str(", para Ana");
}

fn main() {
    let mut mio = String::from("El Quijote");
    dedica(&mut mio);
    println!("{mio}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-4.json","config":{"etiqueta":"&mut","idea":"La función escribe en el trastero de otro, con permiso. El dueño no cambia; lo de dentro, sí.","titulo":"Una obra con permiso"}}
```

Hay tres `mut`, y ninguno sobra:

- `let mut mio`: el dueño admite que su texto puede cambiar.
- `&mut mio`: al llamar, da permiso a **esta** función.
- `&mut String`: la función avisa de que lo va a cambiar.

Parece pesado, pero piensa en quien lee el programa un año después. Con ver `dedica(&mut mio)` ya sabe que `mio` puede salir distinto. No hay sorpresas.

### 5 · Visitas u obras

Ahora, las dos cosas a la vez:

```rust
fn main() {
    let mut mio = String::from("El Quijote");
    let visita = &mio;
    mio.push_str(", para Ana");
    println!("{visita}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-5.json","config":{"etiqueta":"E0502","idea":"La visita entró en la línea 3 y aún está dentro en la 5. En la 4 no puede haber obras.","titulo":"Obras con gente dentro"}}
```

El error cuenta la historia en tres momentos: aquí se presta para mirar, aquí se quiere cambiar y aquí **todavía se mira**. Quita cualquiera de los tres y desaparece el problema.

Quien mira cuenta con que lo que ve está quieto. Si pudiera cambiar a mitad, vería un texto a medio escribir, o algo peor. En el capítulo 8 verás qué es ese «algo peor».

### 6 · La visita acaba cuando se va

¿Hasta cuándo dura un préstamo? No hasta la `}`, como las variables. Dura **hasta la última vez que se usa**.

:::{tip} Predice
Es el programa anterior, con dos líneas cambiadas de orden. ¿Compila?
:::

```rust
fn main() {
    let mut mio = String::from("El Quijote");
    let visita = &mio;
    println!("{visita}");
    mio.push_str(", para Ana");
    println!("{mio}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-6.json","config":{"etiqueta":"hasta el último uso","idea":"La visita se va en la línea 4. En la 5 ya no queda nadie, y las obras pueden empezar.","titulo":"Primero la visita, después la obra"}}
```

Sí. La variable `visita` sigue en el marco, pero nadie vuelve a usarla, y para el compilador el préstamo ya ha terminado. Muchos errores E0502 se arreglan así: **cambiando de orden dos líneas**.

### 7 · Una sola obra

```rust
fn main() {
    let mut mio = String::from("El Quijote");
    let ana = &mut mio;
    let luis = &mut mio;
    ana.push_str(", de Ana");
    luis.push_str(", de Luis");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-7.json","config":{"etiqueta":"E0499","idea":"Dos personas cambiando lo mismo a la vez. El compilador no deja entrar a la segunda.","titulo":"Dos obras a la vez"}}
```

¿De quién es el libro, de Ana o de Luis? Si los dos escriben a la vez, el resultado depende de quién llegue antes. En este programa tan corto se ve venir; en uno con mil líneas, o con varias tareas en marcha al mismo tiempo, es un fallo dificilísimo de encontrar. En Rust no puede ocurrir.

### 8 · No se vacía con gente dentro

La segunda regla: lo prestado tiene que seguir ahí.

```rust
fn main() {
    let visita;
    {
        let libro = String::from("El Quijote");
        visita = &libro;
    }
    println!("{visita}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-8.json","config":{"etiqueta":"E0597","idea":"libro se libera en la línea 6. En la 7, visita querría mirar un trastero que ya no es de nadie.","titulo":"Una visita a ninguna parte"}}
```

En C, un programa así compila, y lo que escribe es impredecible. Se llama **puntero colgante**. En Rust, un préstamo siempre lleva a algo que existe.

::::{div}
:class: afondo
### 9 · Seguir la flecha: `*`

En el capítulo 5, `sube` recibía una copia de un número y no podía cambiar el original. Con un préstamo, sí:

```rust
fn sube(n: &mut i32) {
    *n += 1;
}

fn main() {
    let mut puntos = 5;
    sube(&mut puntos);
    println!("{puntos}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-9.json","config":{"etiqueta":"*n","idea":"n es una flecha. *n es lo que hay en la punta.","titulo":"Cambiar el número de otro"}}
```

`n` es una dirección; **`*n`** es lo que hay en esa dirección. `*n += 1` significa «ve adonde apunta `n` y súmale 1». Se llama **desreferenciar**.

¿Por qué antes no hacía falta? Porque con el punto, como en `libro.push_str(…)`, Rust sigue la flecha por su cuenta. Y `println!` también.

### 10 · La misma regla en todas partes

«Muchos leyendo o uno escribiendo» no es un invento de Rust. Es como funciona un documento en el que solo se puede editar por turnos, y como protegen sus datos los bancos.

Cuando dos tareas usan el mismo dato a la vez, y al menos una lo cambia, hay una **carrera de datos** (*data race*): el resultado depende de quién llegue primero. Las dos reglas de este capítulo la hacen imposible. Por eso, en el capítulo 19, repartir el trabajo entre varios hilos va a ser mucho menos peligroso que en otros lenguajes. Y no habrá que aprender nada nuevo: son estas mismas reglas.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Prestar para mirar | `lee(&x)` | `lee(&x)`, y la función pone `const` | `lee(x)`, y confiar |
| Prestar para cambiar | `cambia(&mut x)` | `cambia(&x)` | `cambia(x)` |
| ¿Se ve en la llamada si puede cambiar? | Sí, por el `mut` | No | No |
| Mirar y cambiar a la vez | No compila | Compila | Se puede, y da sorpresas |
| Mirar lo que ya no existe | No compila | Compila, y puede pasar cualquier cosa | No puede ocurrir |

Una sorpresa de Python: si vas recorriendo la lista `[1, 2, 3, 4]` y, en cada vuelta, quitas el número que ves, no se queda vacía. Queda `[2, 4]`.

Comprobado con Rust 1.100 y Python 3.13.
:::

## Conexiones

- **Bases de datos.** Si dos personas compran a la vez la última entrada de un concierto, solo una puede quedársela. La base de datos hace esperar a la segunda: una obra y luego la otra. Rust resuelve lo mismo en tierra, antes de que empiece el programa.
- **Matemáticas.** La primera regla es una condición lógica. Si $v$ es el número de visitas y $o$ el de obras, en todo momento tiene que cumplirse $(o = 0)$ o bien $(o = 1 \text{ y } v = 0)$.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/capitulos/punteros","texto":"Los mismos `&` y `*`, sin nadie que vigile: cualquier puntero puede cambiarlo todo, y nadie comprueba si lleva a algún sitio."},
{"libro":"sql","ruta":"/capitulos/transacciones","texto":"Dos personas y una sola plaza libre. La base de datos también hace esperar a la segunda."},
{"libro":"cpp","ruta":"/capitulos/funciones","texto":"Allí también hay referencias, con el mismo `&`. Pero evitar que cuelguen es cosa tuya."},
{"libro":"haskell","ruta":"/capitulos/nombres","texto":"Si nada puede cambiar, todo son visitas. Un lenguaje sin obras."}
]}
```

## La grieta

Hasta ahora hemos prestado el trastero entero. Pero muchas veces basta con **un estante**: del texto «El Quijote», la palabra «Quijote»; de una lista de mil notas, las diez primeras.

¿Se puede prestar un trozo? Y si mientras alguien mira ese estante, el dueño cambia todas las cajas a un trastero más grande, ¿qué ve el que se ha quedado mirando?

## Ejercicios

1. **¿Compila?** En todos, antes va `let mut s = String::from("a");`.

   ```text
   // (a)
   let x = &s;
   let y = &s;
   println!("{x} {y} {s}");

   // (b)
   let x = &s;
   s.push_str("b");
   println!("{s}");

   // (c)
   let x = &mut s;
   println!("{s}");
   x.push_str("b");

   // (d)
   let x = &mut s;
   x.push_str("b");
   println!("{s}");
   ```

2. **Dos lecturas, otra vez.** En el ejercicio 4 del capítulo 6 arreglaste este programa con `clone`. Arréglalo ahora sin copiar ni una letra.

   ```text
   fn lee(libro: String) {
       println!("Leo {libro}");
   }

   fn main() {
       let mio = String::from("El Quijote");
       for _ in 1..=2 {
           lee(mio);
       }
   }
   ```

3. **Gritar sin devolver.** Escribe `fn grita(texto: &mut String)`, que añada `"!"` al texto que le prestan, y llámala tres veces para que salga `Hola!!!`.

4. **¿Qué pides?** Para cada función, di si debería recibir un `String`, un `&String` o un `&mut String`: (a) una que escribe un texto en la terminal; (b) una que le pone un punto al final; (c) una que dice cuántos bytes ocupa; (d) una que lo destruye.

5. **Regalar lo prestado.** ¿Por qué no compila? Arréglalo cambiando de orden dos líneas.

   ```text
   fn main() {
       let mio = String::from("El Quijote");
       let visita = &mio;
       let regalo = mio;
       println!("Miro {visita}");
       println!("Regalo {regalo}");
   }
   ```

6. **Falta una palabra.** Con la función `dedica` del apartado 4, este `main` no compila. ¿Qué falta, y dónde?

   ```text
   fn main() {
       let mio = String::from("Platero");
       dedica(&mut mio);
       println!("{mio}");
   }
   ```

::::{div}
:class: afondo
7. **Intercambio.** Escribe `fn intercambia(a: &mut i32, b: &mut i32)`, que cambie entre sí dos números. ¿Por qué no compila `intercambia(&mut x, &mut x)`?

8. **Prestar lo que se va.** El compilador rechaza esta función con un E0106. Sin entrar en lo que dice, ¿qué tiene de absurdo lo que intenta hacer? ¿Cómo se arregla?

   ```text
   fn crea() -> &String {
       let s = String::from("hola");
       &s
   }
   ```
::::

## Solucionario

1. (a) Sí: son dos visitas. (b) Sí: `x` no se usa después, así que la visita ya se había ido. El compilador solo avisa de que `x` no sirve para nada. (c) No: hay una obra en marcha, porque `x` se usa después, y `println!` quiere mirar (E0502). (d) Sí: la obra termina en la segunda línea.
2. Basta con prestarlo: `fn lee(libro: &String)` y `lee(&mio)`.
3. El texto es siempre el mismo, y su dueña, también:

   ```text
   fn grita(texto: &mut String) {
       texto.push_str("!");
   }

   fn main() {
       let mut t = String::from("Hola");
       grita(&mut t);
       grita(&mut t);
       grita(&mut t);
       println!("{t}");
   }
   ```

4. (a) `&String`: solo mira. (b) `&mut String`: lo cambia. (c) `&String`. (d) `String`: para destruirlo hay que ser su dueña. La costumbre es pedir **lo menos posible**: si basta con mirar, no pidas más.
5. `regalo` se queda la tarjeta mientras `visita` aún está dentro: es un E0505, `cannot move out of mio because it is borrowed`. Si se escribe `println!("Miro {visita}");` antes de `let regalo = mio;`, la visita ya se ha ido y compila.
6. Falta el `mut` del dueño: `let mut mio`. No se puede dar permiso para cambiar algo que uno mismo ha declarado que no cambia (E0596).

::::{div}
:class: afondo
7. Hace falta una tercera variable para no perder el primer número:

   ```text
   fn intercambia(a: &mut i32, b: &mut i32) {
       let guarda = *a;
       *a = *b;
       *b = guarda;
   }

   fn main() {
       let mut x = 1;
       let mut y = 2;
       intercambia(&mut x, &mut y);
       println!("{x} {y}");
   }
   ```

   `intercambia(&mut x, &mut x)` serían dos obras a la vez en el mismo sitio: E0499.

8. `s` desaparece al terminar `crea`. Devolver `&s` sería prestar un trastero que ya se ha vaciado. La solución es no prestarlo, sino darlo: `fn crea() -> String`, y como última expresión, `s`. Sobre los préstamos que salen de una función trata el capítulo 10.
::::
