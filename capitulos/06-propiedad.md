---
title: "La propiedad: un solo dueño"
subtitle: La tarjeta del trastero
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

Hay cosas que no caben en casa, y para eso están los trasteros. Alquilas uno, metes tus cajas y te dan **una tarjeta** que abre la puerta. La tarjeta va en el bolsillo; las cajas, no.

Imagina una empresa de trasteros con tres normas:

1. Cada trastero tiene un titular: quien lleva la tarjeta.
2. Solo hay una tarjeta. Puedes dársela a otra persona, pero entonces **tú ya no entras**.
3. Cuando el titular se va, antes vacía el trastero y lo devuelve.

Con esas normas hay tres problemas que no pueden ocurrir. Nadie paga años por un trastero olvidado. Nadie vacía el trastero de otro. Y nadie abre con una tarjeta vieja una puerta que ya es de otra persona.

## La pregunta

Un número cabe en un marco de la pila. Pero ¿y un texto, que puede tener tres letras o tres millones? ¿Dónde se guarda? Y, sobre todo, **¿quién lo tira cuando ya no hace falta?**

## La idea

Lo que no cabe en la pila se guarda en el **montón**: una zona de la memoria en la que se piden trozos, llamados **bloques**, del tamaño que haga falta. Es la nave de los trasteros.

En la pila se queda la tarjeta: la dirección del bloque y poco más.

Y en Rust, los bloques siguen las tres normas. Se llaman reglas de **propiedad** (*ownership*):

1. Cada dato tiene un **dueño**: una variable.
2. Solo tiene **uno**. Si se lo das a otra variable, el dato **se mueve**, y la primera deja de servir.
3. Cuando el dueño desaparece, el dato **se libera**.

Son solo tres, pero de ellas sale casi todo lo que hace distinto a Rust. Y hay algo mejor: no se comprueban en el aire, mientras el programa vuela. Se comprueban **en tierra**. Si un programa incumple una, no compila.

## Construcción

### 1 · La tarjeta y el trastero

:::{tip} Predice
`edad` es un número y `nombre` es un texto. ¿Cuál de los dos necesita un bloque en el montón?
:::

```rust
fn main() {
    let edad = 20;
    let nombre = String::from("Ana");
    println!("{nombre} tiene {edad} años");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-1.json","config":{"etiqueta":"String","idea":"El número vive entero en la pila. Del texto, en la pila solo está la tarjeta; las letras están en el montón.","titulo":"Un número y un texto"}}
```

`String` es el tipo de los textos que pueden crecer y cambiar, y `String::from("Ana")` crea uno: pide un bloque en el montón y copia en él las letras.

La tarjeta es la propia variable `nombre`. Ocupa 24 bytes en la pila, tanto si el texto tiene tres letras como si tiene tres millones. Son tres números de 8 bytes:

| Qué guarda | Aquí | Qué significa |
|---|---|---|
| Una dirección, el **puntero** | la del bloque 1 | En qué trastero está |
| La longitud | 3 | Cuántos bytes hay dentro |
| La capacidad | 3 | Cuántos caben sin pedir otro más grande |

Y en el último paso, sin que nadie se lo pida, Rust devuelve el bloque.

### 2 · Quien se va, recoge

Una variable desaparece al llegar a la `}` que cierra el trozo de programa en el que vive. Si es la dueña de algo, en ese momento se libera.

```rust
fn main() {
    let ciudad = String::from("Barcelona");
    {
        let calle = String::from("Aribau");
        println!("{calle}, {ciudad}");
    }
    println!("{ciudad}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-2.json","config":{"etiqueta":"}","idea":"Cada bloque del montón vive lo mismo que su dueña. Ni un paso más, ni un paso menos.","titulo":"Dos dueñas, dos vidas"}}
```

`calle` vive poco, y su texto también. `ciudad` llega hasta el final.

Es lo que en C se hace a mano, con `free`. Rust lo hace por ti, pero no hay nadie vigilando mientras el programa funciona: el compilador sabe dónde acaba cada variable, y **escribe él mismo la instrucción** en ese punto.

### 3 · Dar la tarjeta

:::{tip} Predice
Después de la línea 3, ¿cuántos bloques habrá en el montón? ¿Uno o dos?
:::

```rust
fn main() {
    let libro = String::from("El Quijote");
    let regalo = libro;
    println!("{regalo}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-3.json","config":{"etiqueta":"mover","idea":"Se entrega la tarjeta, no las cajas. El bloque sigue donde estaba y solo cambia de dueña.","titulo":"Un regalo"}}
```

**Uno.** En el montón no se toca ni una letra. Lo único que pasa de `libro` a `regalo` son los 24 bytes de la tarjeta, y por eso mover es rapidísimo: cuesta lo mismo con un título que con la novela entera.

Desde la línea 3, `libro` sale tachada. Ha dado su tarjeta.

### 4 · La que ya no la tiene

Entonces, ¿qué ocurre si se usa `libro`?

```rust
fn main() {
    let libro = String::from("El Quijote");
    let regalo = libro;
    println!("{regalo}");
    println!("{libro}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-4.json","config":{"etiqueta":"E0382","idea":"El compilador sigue la pista de cada tarjeta, y ve que libro ya la ha dado.","titulo":"Una tarjeta que ya no es tuya"}}
```

Es el error más famoso de Rust, el **E0382**. Lo verás cientos de veces, y siempre cuenta la misma historia en tres frases: dónde se dio la tarjeta, dónde se quiere usar después y por qué se dio en vez de copiarse.

:::{note} ¿Por qué tanto rigor?
Los 24 bytes de `libro` siguen ahí. ¿Por qué no dejar que se usen? Porque entonces habría **dos** tarjetas del mismo trastero. Al llegar a la última `}`, se irían las dos dueñas, y las dos intentarían vaciarlo. La segunda vaciaría un sitio que ya no es suyo, y que a lo mejor es ya de otro dato. En C eso compila, y es uno de los peores fallos que hay.
:::

### 5 · Dársela a una función

Con los números, llamar a una función era dictar. Con un `String`, es **entregar**.

:::{tip} Predice
¿En qué momento se libera el texto? ¿Al acabar `main` o antes?
:::

```rust
fn lee(libro: String) {
    println!("Leo {libro}");
}

fn main() {
    let mio = String::from("El Quijote");
    lee(mio);
    println!("Fin");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-5.json","config":{"etiqueta":"lee(mio)","idea":"La tarjeta pasa al parámetro de la función. Y cuando la función termina, se va con ella.","titulo":"Un libro que no vuelve"}}
```

Antes: cuando termina `lee`. El parámetro `libro` es una variable como las demás, y ahora es la dueña. Al irse su marco, se va ella, y el texto se libera. `main` sigue en marcha, pero su libro ya no existe.

### 6 · Y que te la devuelva

Igual que entra, la tarjeta puede salir: basta con devolverla.

```rust
fn encuaderna(mut libro: String) -> String {
    libro.push_str(" (en piel)");
    libro
}

fn main() {
    let mio = String::from("El Quijote");
    let nuevo = encuaderna(mio);
    println!("{nuevo}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-6.json","config":{"etiqueta":"-> String","idea":"La tarjeta va de mio a libro, y de libro a nuevo. En cada momento la tiene una sola.","titulo":"Ida y vuelta"}}
```

`push_str` añade letras al final de un texto. Como no caben en el bloque, Rust pide que se lo agranden. `encuaderna` puede hacerlo porque es la dueña: con su trastero, cada uno hace lo que quiere.

Y aunque `libro` desaparece al terminar la función, esta vez no se libera nada. Ya no es la dueña.

### 7 · Otro trastero igual

¿Y si de verdad quieres dos? Pues se pide otro y se copia todo, a propósito:

```rust
fn main() {
    let mio = String::from("El Quijote");
    let tuyo = mio.clone();
    println!("{mio} y {tuyo}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-7.json","config":{"etiqueta":"clone","idea":"Dos bloques, dos dueñas, dos tarjetas distintas. Lo que le pase a uno no le importa al otro.","titulo":"Dos ejemplares"}}
```

`clone` copia el bloque entero. Con un título no se nota; con la novela completa, sí. Por eso Rust nunca lo hace por su cuenta: **si algo cuesta, se ve escrito** en el programa.

Cuando un programa no compile, te tentará ir poniendo `.clone()` hasta que funcione. Funciona, pero casi siempre hay algo mejor, y es el capítulo que viene.

### 8 · Lo que no lleva tarjeta

Entonces, ¿por qué en el capítulo 2 podíamos escribir `let b = a;` con números y seguir usando los dos?

```rust
fn main() {
    let a = 5;
    let b = a;
    let libro = String::from("Platero");
    let regalo = libro;
    println!("{a}, {b} y {regalo}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-8.json","config":{"etiqueta":"Copy","idea":"Las líneas 3 y 5 se escriben igual. Pero el número se copia y el texto se mueve.","titulo":"Copiar o mover"}}
```

Porque un 5 cabe entero en la pila. No hay trastero, ni tarjeta, ni nada que devolver: copiar sus 4 bytes da dos números completos e independientes. A los tipos así, Rust los llama **`Copy`**:

| Se copian | Se mueven |
|---|---|
| Los enteros: `i32`, `u8`… | `String` |
| Los números con decimales: `f64` | `Vec`, que verás en el capítulo 13 |
| `bool` y `char` | Casi todo lo que tiene algo en el montón |

Es lo que dice la última frase del error E0382: `String`, *which does not implement the `Copy` trait*, «que no es de los que se copian».

::::{div}
:class: afondo
### 9 · Devolverlo antes de tiempo

Si un texto muy grande ya no hace falta, no hay que esperar a la `}`. `drop` («suelta») lo libera en el acto:

```rust
fn main() {
    let borrador = String::from("Querida Ana");
    let carta = borrador.clone();
    drop(borrador);
    println!("{carta}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-9.json","config":{"etiqueta":"drop","idea":"drop se queda con la tarjeta… y se va.","titulo":"Romper el borrador"}}
```

Lo bonito es cómo está hecha. La función `drop` de Rust tiene el cuerpo **vacío**: recibe el dato, pasa a ser su dueña y termina. Con la regla 3 ya está todo dicho.

### 10 · «Puede que la haya dado»

:::{tip} Predice
`llueve` vale `false`, así que nunca se entra en el `if` y `paraguas` nunca se mueve. ¿Compila?
:::

```rust
fn main() {
    let llueve = false;
    let paraguas = String::from("negro");
    if llueve {
        let mochila = paraguas;
        println!("{mochila}");
    }
    println!("{paraguas}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-10.json","config":{"etiqueta":"E0382","idea":"Al compilador no le basta con que hoy no llueva. Tiene que estar bien siempre.","titulo":"Por si llueve"}}
```

No compila. El compilador trabaja en tierra: no sabe por qué camino irá el programa, y ni siquiera mira cuánto vale `llueve`. Si **algún** camino da la tarjeta, después de juntarse los caminos la da por perdida.

Así que Rust rechaza algunos programas que habrían funcionado. Es el precio de que todos los que acepta estén bien.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Con un dato del montón, `b = a`… | Mueve: `a` deja de servir | Copia la dirección: los dos apuntan a lo mismo | Pone otro nombre a lo mismo |
| Copiarlo de verdad | `a.clone()` | `strdup(a)`, o `malloc` y copiar | `a.copy()`, en una lista |
| ¿Quién lo libera? | Su dueño, al desaparecer | Tú, con `free` | Python, cuando ya nadie lo usa |
| ¿Cuándo se sabe? | En tierra | Nunca: hay que acordarse | En el aire: lleva la cuenta de quién lo usa |
| Usarlo después de liberarlo | No compila | Compila, y puede pasar cualquier cosa | No puede ocurrir |
| Liberarlo dos veces | No compila | Compila, y falla al ejecutar | No puede ocurrir |

C confía en ti. Python no, y lo comprueba todo mientras el programa trabaja. Rust tampoco, pero lo comprueba antes.

Comprobado con Rust 1.100, GCC 13 y Python 3.13.
:::

## Conexiones

- **Seguridad.** Según Microsoft, cerca del 70 % de los fallos de seguridad que corregía cada año venían de usar mal la memoria ([su centro de seguridad, 2019](https://msrc.microsoft.com/blog/2019/07/we-need-a-safer-systems-programming-language)). Son, sobre todo, programas en C y C++ que se salen de su sitio o usan lo que ya no es suyo. Por eso Rust ha llegado a Windows, a Android y al núcleo de Linux.
- **Matemáticas.** A cada bloque le corresponde una variable, y solo una. Es una función inyectiva: dos dueños distintos nunca tienen el mismo bloque.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/capitulos/malloc","texto":"Los trasteros sin normas: cualquiera copia la tarjeta, y devolverlos es cosa tuya. Allí se ven los tres desastres."},
{"libro":"cpp","ruta":"/capitulos/destructor","texto":"Donde nació la idea de que el dueño recoja al irse. También se puede mover, pero nadie te impide usar lo que ya has dado."},
{"libro":"julia","ruta":"/capitulos/memoria","texto":"Otra solución: un servicio de limpieza que pasa de vez en cuando y vacía los trasteros que ya no usa nadie."},
{"libro":"haskell","ruta":"/capitulos/listas","texto":"Allí nada cambia nunca, así que compartir no tiene peligro, y no hacen falta dueños."}
]}
```

## La grieta

Vuelve al apartado 5. Solo queríamos **leer** un libro, y para eso hemos tenido que entregar la tarjeta y nos hemos quedado sin él. La salida era pedir que nos la devolvieran, como en el 6. Pero es absurdo: nadie cambia el titular de un trastero para que un amigo mire qué hay dentro.

Lo normal sería abrirle la puerta, que mire y que se vaya, sin soltar la tarjeta. Eso, en Rust, se llama **prestar**.

## Ejercicios

1. **Sigue la tarjeta.** Al final de este programa, ¿cuántos bloques hay en el montón? ¿Quién es la dueña? ¿Qué variables ya no se pueden usar?

   ```text
   fn main() {
       let a = String::from("uno");
       let b = a;
       let c = b;
       println!("{c}");
   }
   ```

2. **¿Compila?** Decide sin ejecutar nada:

   ```text
   // (a)
   let a = 5;
   let b = a;
   println!("{a} {b}");

   // (b)
   let a = String::from("x");
   let b = a;
   println!("{b}");

   // (c)
   let a = String::from("x");
   let b = a;
   let c = a;
   println!("{b} {c}");

   // (d)
   let a = String::from("x");
   let b = a.clone();
   let c = a;
   println!("{b} {c}");
   ```

3. **¿Cuándo se libera?** ¿En qué línea se libera el texto de `a`? ¿Y el de `b`? Cuidado: hay trampa.

   ```text
   fn main() {
       let a = String::from("sol");
       {
           let b = String::from("luna");
           let c = a;
           println!("{b} y {c}");
       }
       println!("Fin");
   }
   ```

4. **Dos lecturas.** Este programa no compila. ¿Qué pasa en la segunda vuelta? Arréglalo con `clone`.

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

5. **Gritar.** Escribe `fn grita(texto: String) -> String`, que añada `"!"` al final del texto y lo devuelva. Úsala dos veces seguidas con `"Hola"`, para que salga `Hola!!`.

6. **Cuenta trasteros.** ¿Cuántos bloques vivos hay en el montón justo después de la línea 4? ¿Cuántos hubo como máximo?

   ```text
   fn main() {
       let a = String::from("x");
       let b = a.clone();
       let c = b;
       println!("{a} {c}");
   }
   ```

::::{div}
:class: afondo
7. **De C a Rust.** Este trozo de C compila, pero usa un texto que ya se ha liberado. Tradúcelo a Rust línea por línea, con `drop` en lugar de `free`. ¿En qué línea se queja el compilador?

   ```text
   char *a = strdup("Ana");
   char *b = a;
   free(a);
   puts(b);
   ```

8. **El más largo.** Escribe `fn mas_largo(a: String, b: String) -> String`, que devuelva el texto más largo de los dos. Pista: `a.len()` da cuántos bytes ocupa. ¿Qué le pasa al que no se devuelve?
::::

## Solucionario

1. Hay un solo bloque, y su dueña es `c`. `a` y `b` han dado la tarjeta, y ya no se pueden usar.
2. (a) Sí: los números se copian. (b) Sí: `a` ya no sirve, pero nadie la usa. (c) No: en la tercera línea, `a` ya no tiene la tarjeta (E0382). (d) Sí: `b` tiene su propio ejemplar, y `a` aún tenía el suyo para dárselo a `c`.
3. Los dos, en la línea 7, en la `}` de dentro. La trampa es que el texto de `a` se ha movido a `c`, y `c` desaparece ahí. Quien manda es la dueña del momento, no la primera.
4. En la primera vuelta, `mio` entrega la tarjeta; en la segunda ya no la tiene. El compilador lo dice así: `value moved here, in previous iteration of loop`, «movido aquí, en la vuelta anterior». Con `lee(mio.clone());` compila: cada vuelta entrega un ejemplar nuevo.
5. La tarjeta entra y sale dos veces:

   ```text
   fn grita(mut texto: String) -> String {
       texto.push_str("!");
       texto
   }

   fn main() {
       let t = grita(grita(String::from("Hola")));
       println!("{t}");
   }
   ```

6. Dos, y ese es también el máximo. `clone` pide el segundo; `let c = b;` solo cambia la tarjeta de mano.

::::{div}
:class: afondo
7. En `drop(a)`, con un E0382: `use of moved value`. Al escribir `let b = a;`, la dueña pasó a ser `b`, así que `a` no puede liberar nada.

   ```text
   let a = String::from("Ana");
   let b = a;
   drop(a);
   println!("{b}");
   ```

8. El que no se devuelve se libera al terminar `mas_largo`, porque su dueña, `a` o `b`, desaparece con el marco.

   ```text
   fn mas_largo(a: String, b: String) -> String {
       if a.len() > b.len() { a } else { b }
   }

   fn main() {
       let t = mas_largo(String::from("sol"), String::from("luna"));
       println!("{t}");
   }
   ```
::::
