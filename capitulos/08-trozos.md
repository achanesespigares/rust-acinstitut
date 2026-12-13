---
title: "Trozos: String, &str y &[T]"
subtitle: Un estante, no el trastero entero
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

Le pides a un amigo que vaya a tu trastero y mire unas cajas. No hace falta que las mire todas. Le das una nota con **dos números**: «empieza en la caja 3 y mira 7».

Con esos dos números basta. No has movido nada, no has copiado nada, y la nota cabe en la palma de la mano, hables de siete cajas o de siete mil.

Ahora imagina que, mientras tu amigo va de camino, te quedas sin sitio y te mudas a un trastero más grande. Tu amigo llega, cuenta tres cajas… en un trastero que ya es de otra persona.

## La pregunta

¿Cómo se presta un trozo de algo? ¿Y cómo se evita que, a mitad, le cambien el sitio?

## La idea

Un **trozo** (*slice*) es esa nota: un préstamo con una **dirección**, dónde empieza, y una **longitud**, cuánto ocupa.

| Se escribe | Su tipo | Es un trozo de… |
|---|---|---|
| `&libro[3..10]` | `&str` | un texto |
| `&notas[1..3]` | `&[i32]` | una fila de números |

Como es un préstamo, cumple las dos reglas del capítulo 7. Y son justo esas reglas las que impiden la mudanza.

## Construcción

### 1 · Un estante

:::{tip} Predice
¿Se copian las letras de «Quijote»? ¿Cuántos bloques habrá en el montón?
:::

```rust
fn main() {
    let libro = String::from("El Quijote");
    let trozo = &libro[3..10];
    println!("{trozo}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-1.json","config":{"etiqueta":"&libro[3..10]","idea":"trozo no tiene letras: tiene una dirección y una longitud. Las letras siguen donde estaban.","titulo":"Siete letras prestadas"}}
```

Un solo bloque. En el montón se ven marcados los bytes que `trozo` deja ver: son los mismos, no otros.

Las posiciones se cuentan **desde 0**, así que la «Q» está en la 3. Y como en los rangos del capítulo 4, el último no entra: `3..10` son las posiciones de la 3 a la 9. Si falta un extremo, se llega hasta el final de ese lado:

| Trozo | Vale |
|---|---|
| `&libro[3..]` | `Quijote` |
| `&libro[..2]` | `El` |
| `&libro[..]` | `El Quijote` |

### 2 · Los textos entre comillas

Ya puedes saber qué es `"Hola"`. Es un `&str`.

```rust
fn main() {
    let saludo = "Hola";
    let otro = saludo;
    println!("{saludo} y {otro}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-2.json","config":{"etiqueta":"&str","idea":"El montón está vacío. Esas letras ya venían escritas dentro del programa.","titulo":"Un texto que no es de nadie"}}
```

No hay montón. Al compilar, las letras de los textos entre comillas se guardan **dentro del propio archivo del programa**, y `saludo` es un préstamo de ese sitio. Nadie puede cambiarlas, y duran lo mismo que el programa.

Fíjate además en que `saludo` no sale tachada. Un préstamo para mirar se **copia**: si a ti te han dejado ver algo, puedes decirle a otro dónde está.

Ahora se entiende lo que hace `String::from("Ana")`: coge unas letras que están en el programa y se las lleva al montón, donde ya son tuyas.

### 3 · Pide `&str`

¿Qué tipo debería pedir una función que solo quiere leer un texto?

```rust
fn grita(texto: &str) {
    println!("¡{texto}!");
}

fn main() {
    let libro = String::from("El Quijote");
    grita("Hola");
    grita(&libro);
    grita(&libro[3..]);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-3.json","config":{"etiqueta":"texto: &str","idea":"Las tres veces, grita recibe lo mismo: una dirección y una longitud.","titulo":"Le vale cualquier texto"}}
```

`&str`. Con `&String`, como en el capítulo 7, solo aceptaría textos del montón y enteros. Con `&str` acepta todo: un texto entre comillas, un `String` completo o un trozo. Donde se espera un `&str`, Rust convierte `&libro` sin que se lo pidas.

Es una costumbre que siguen todos los programas en Rust: **para leer, `&str`; para guardar, `String`**.

### 4 · La mudanza

Antes del error, la mudanza. ¿Qué pasa cuando un texto crece tanto que no cabe en su bloque?

:::{tip} Predice
Fíjate en la dirección del bloque 1 antes y después de la línea 4.
:::

```rust
fn main() {
    let mut lista = String::from("pan");
    let nota = String::from("hoy");
    lista.push_str(", leche, huevos y una docena de naranjas");
    println!("{nota}: {lista}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-4.json","config":{"etiqueta":"push_str","idea":"El bloque 1 tenía 3 bytes, y al lado está el de nota. No hay sitio para crecer.","titulo":"Un trastero más grande"}}
```

Se pide un bloque nuevo, se copian las letras y **se libera el viejo**. A `lista` no le importa: es la dueña, y su puntero se actualiza. Pero imagina que otra variable hubiera estado apuntando al bloque 1…

### 5 · Por qué no puede ocurrir

En el capítulo 7 nos quedamos con una pregunta: ¿qué hay de malo en mirar mientras otro cambia? Aquí está la respuesta.

```rust
fn main() {
    let mut libro = String::from("El Quijote");
    let trozo = &libro[3..];
    libro.push_str(", de Miguel de Cervantes");
    println!("{trozo}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-5.json","config":{"etiqueta":"E0502","idea":"Si el texto se muda en la línea 4, trozo se queda apuntando a un bloque liberado.","titulo":"Mirar un trastero vacío"}}
```

`trozo` apunta **directamente a las letras**. Si en la línea 4 el texto se muda, en la 5 estaría leyendo un bloque que ya se ha devuelto. En C compila, y unas veces funciona y otras no: depende de si había sitio para crecer. Es de los fallos más difíciles de encontrar, porque el programa puede ir bien durante años.

En Rust no hay que encontrarlo. La regla «muchas visitas o una obra» lo hace imposible.

### 6 · Una letra que ocupa dos

```rust
fn main() {
    let palabra = String::from("año");
    let bytes = palabra.len();
    let letras = palabra.chars().count();
    println!("{bytes} bytes y {letras} letras");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-6.json","config":{"etiqueta":"UTF-8","idea":"Mira los bytes del montón: 61 es la a, 6f es la o… y la ñ son dos, c3 y b1.","titulo":"La «ñ» ocupa el doble"}}
```

En Rust, los textos se guardan siempre en **UTF-8**, la forma de escribir texto que usa casi toda la web. Las letras del inglés ocupan un byte; las que llevan tilde, la «ñ» o la «ç», dos; el euro, tres; y los emojis, cuatro o más.

Por eso hay dos preguntas distintas. `len()` dice **cuántos bytes** ocupa, y es instantáneo, porque está apuntado en la pila. `chars().count()` cuenta **las letras**, y para eso tiene que recorrerlas.

### 7 · Cortar una letra por la mitad

Los trozos se miden en bytes. ¿Qué pasa si el corte cae en medio de la «ñ»?

```rust
fn main() {
    let palabra = String::from("año");
    println!("Voy a cortar {palabra}");
    let trozo = &palabra[0..2];
    println!("{trozo}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-7.json","config":{"etiqueta":"pánico","idea":"Los bytes 0 y 1 son la a y media ñ. Media letra no es un texto.","titulo":"Media «ñ»"}}
```

Compila, porque el compilador no sabe qué letras habrá. Pero al ejecutar, el programa entra en pánico, y el mensaje es estupendo: el byte 2 está **dentro de la «ñ»**, que ocupa los bytes 1 y 2.

Otros lenguajes te darían media letra sin decir nada, y verías en pantalla uno de esos textos rotos con símbolos raros.

### 8 · Una fila de números

Los trozos no son solo para textos. Un **array** es una fila de datos del mismo tipo, uno detrás de otro, y se escribe entre corchetes. De él también se prestan trozos.

```rust
fn suma(notas: &[i32]) -> i32 {
    let mut total = 0;
    for n in notas {
        total += n;
    }
    total
}

fn main() {
    let notas = [7, 9, 4, 6];
    let t = suma(&notas[1..3]);
    println!("{t}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-8.json","config":{"etiqueta":"&[i32]","idea":"La función recibe una dirección y una longitud. No sabe si hay más números antes o después.","titulo":"Las dos del medio"}}
```

El tipo de `notas` es `[i32; 4]`: cuatro enteros. Vive entero en la pila, y por eso su tamaño es fijo y forma parte del tipo. Si `suma` pidiera un `[i32; 4]`, solo valdría para filas de cuatro. Pidiendo `&[i32]`, vale para cualquiera: `suma(&notas)` suma las cuatro.

Y en `for n in notas`, `n` es un préstamo de cada número, uno por vuelta.

### 9 · La caja que no existe

Para leer un solo elemento se escribe su posición: `notas[1]`. ¿Y si no hay tantos?

```rust
fn saca(notas: &[i32], pos: usize) -> i32 {
    notas[pos]
}

fn main() {
    let notas = [7, 9, 4, 6];
    println!("{}", saca(&notas, 1));
    println!("{}", saca(&notas, 4));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-9.json","config":{"etiqueta":"pánico","idea":"Hay cuatro números, en las posiciones 0, 1, 2 y 3. La 4 no existe.","titulo":"Una posición de más"}}
```

Pánico: `the len is 4 but the index is 4`. Cada vez que usas una posición, Rust comprueba que exista. En C no se comprueba, y el programa lee **lo que haya en ese sitio de la memoria**, sea lo que sea.

`usize` es el tipo de las posiciones y las longitudes: un entero sin signo, porque no hay cajas negativas.

::::{div}
:class: afondo
### 10 · Crecer sin mudarse cada vez

Si un texto se mudara cada vez que crece, añadir mil letras de una en una serían mil mudanzas. Así que, cuando se queda sin sitio, pide **al menos el doble** de lo que tenía. Esto es lo que pasa al añadir seis veces `"Rust "`, que son 5 bytes:

| Vuelta | Longitud | Capacidad |
|---|---|---|
| 1 | 5 | 8 |
| 2 | 10 | 16 |
| 3 | 15 | 16 |
| 4 | 20 | 32 |
| 5 | 25 | 32 |
| 6 | 30 | 32 |

Seis añadidos y solo tres peticiones de bloque. Con mil vueltas, serían once. Y si sabes de antemano cuánto va a ocupar, `String::with_capacity(5000)` pide el sitio una sola vez.

### 11 · ¿Qué es una letra?

Ni siquiera `chars()` cuenta siempre lo que tú contarías:

| Texto | Bytes | `chars` |
|---|---|---|
| `é` | 2 | 1 |
| `é`, escrita como «e» más una tilde suelta | 3 | 2 |
| 👍 | 4 | 1 |
| 👨‍👩‍👧 | 18 | 5 |

La familia son tres personas unidas por dos caracteres invisibles. Por eso Rust no deja escribir `texto[3]`: te obliga a decir si quieres un byte, un carácter o un trozo, porque «la letra 3» no siempre significa algo.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Un trozo de un texto | `&s[3..10]`, sin copiar | No hay: se copia, o se lleva la cuenta a mano | `s[3:10]`, y lo copia |
| ¿Cómo sabe cuánto mide? | Lo lleva apuntado | Recorriéndolo hasta encontrar un 0 | Lo lleva apuntado |
| «año» mide… | 4, en bytes | 4, en bytes | 3, en letras |
| Una posición que no existe | Pánico | Lee lo que haya | `IndexError` |
| Un trozo que se sale | Pánico | Lee lo que haya | Lo recorta, sin avisar |

Comprobado con Rust 1.100, GCC 13 y Python 3.13.
:::

## Conexiones

- **Heartbleed.** En 2014 se descubrió que un programa en C usado por buena parte de las webs seguras no comprobaba una longitud. Bastaba con pedirle más bytes de los que había, y devolvía hasta 64 KB de lo que hubiera al lado en la memoria: [contraseñas y claves secretas incluidas](https://wiki.openssl.org/index.php/SECADV_20140407). Era el apartado 9, sin el pánico.
- **Matemáticas.** `3..10` es un intervalo semiabierto, $[3, 10)$. Tiene dos ventajas: su longitud es una resta, $10 - 3 = 7$, y dos seguidos, como $[0, 3)$ y $[3, 10)$, encajan sin pisarse ni dejar hueco.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/capitulos/cadenas","texto":"Allí un texto no sabe cuánto mide: hay que recorrerlo hasta encontrar un byte a cero. Y si alguien olvida ponerlo…"},
{"libro":"julia","ruta":"/capitulos/cadenas","texto":"También cuenta en bytes y también protesta si cortas una letra por la mitad."},
{"libro":"cpp","ruta":"/capitulos/referencias","texto":"Allí existe la misma nota de dos números, pero nadie vigila la mudanza."},
{"libro":"go","ruta":"/capitulos/slices","texto":"Los trozos son el pan de cada día. Pueden crecer, y a veces se mudan sin avisar al resto."}
]}
```

## La grieta

De cada alumno quieres guardar el nombre, la edad y la nota. Un array no sirve: son tres tipos distintos. Con tres variables sueltas, las funciones empiezan a pedir `nombre`, `edad`, `nota`, `grupo`, `correo`… y un día las pasas en el orden equivocado.

Lo que va junto debería viajar junto. ¿Se puede **inventar un tipo nuevo**?

## Ejercicios

1. **Recorta.** Con `let s = String::from("abecedario");`, ¿qué vale cada trozo? (a) `&s[0..3]`; (b) `&s[3..]`; (c) `&s[..5]`; (d) `&s[2..2]`.

2. **En la pila.** ¿De qué tipo es cada uno, y cuántos bytes ocupa **en la pila**? (a) `"Hola"`; (b) `String::from("Hola")`; (c) `[1, 2, 3]`; (d) `&s[1..]`, si `s` es un `String`.

3. **Cuenta bytes.** Sin ejecutar nada, ¿cuánto da `len()` con «casa», «mañana», «canción», «Zaragoza» y «pingüino»?

4. **El mayor.** Escribe `fn mayor(notas: &[i32]) -> i32`, que devuelva la nota más alta. Pista: empieza suponiendo que es `notas[0]`.

5. **Un trozo que estorba.** ¿Por qué no compila? Arréglalo moviendo una línea. (`clear` deja un texto vacío).

   ```text
   fn main() {
       let mut s = String::from("hola y adiós");
       let inicio = &s[..4];
       s.clear();
       println!("{inicio}");
   }
   ```

6. **La misma inicial.** Esta función dice si dos palabras empiezan igual. ¿Con qué palabras del castellano provoca un pánico? ¿Por qué?

   ```text
   fn misma_inicial(a: &str, b: &str) -> bool {
       a[..1] == b[..1]
   }
   ```

::::{div}
:class: afondo
7. **La primera palabra.** Escribe `fn primera(texto: &str) -> &str`, que devuelva la primera palabra **sin copiarla**. Pista: `for (i, c) in texto.char_indices()` recorre cada letra con su posición en bytes, y un espacio se escribe `' '`.

8. **Del revés.** Escribe `fn invierte(texto: &str) -> String`. Con «roma» tiene que dar «amor», y con «año», «oña». Pista: `texto.chars().rev()` recorre las letras de atrás adelante, y `s.push(c)` añade una letra a un `String`. ¿Por qué esta vez sí devuelve un `String`?
::::

## Solucionario

1. (a) `abe`. (b) `cedario`. (c) `abece`. (d) Un texto vacío: empieza y acaba en el mismo sitio, y no es un error.
2. (a) `&str`, 16 bytes. (b) `String`, 24 (y otros 4 en el montón). (c) `[i32; 3]`, 12. (d) `&str`, 16.
3. 4, 7, 8, 8 y 9. Cada «ñ», cada vocal con tilde y cada «ü» suma un byte de más. «Zaragoza» no tiene ninguna.
4. Con `[7, 9, 4, 6]` da 9:

   ```text
   fn mayor(notas: &[i32]) -> i32 {
       let mut m = notas[0];
       for n in notas {
           if *n > m {
               m = *n;
           }
       }
       m
   }
   ```

   `n` es un préstamo, así que para comparar y guardar el número hay que seguir la flecha: `*n`.

5. `inicio` es una visita que aún se usa en la última línea, y `clear` es una obra (E0502). Si se escribe `println!("{inicio}");` antes de `s.clear();`, compila.
6. Con las que empiezan por «ñ» o por vocal con tilde: «ñu», «árbol», «época»… Su primera letra ocupa dos bytes, y `[..1]` la corta por la mitad.

::::{div}
:class: afondo
7. En cuanto aparece un espacio, se devuelve lo que hay antes. Si no hay ninguno, la palabra es el texto entero:

   ```text
   fn primera(texto: &str) -> &str {
       for (i, c) in texto.char_indices() {
           if c == ' ' {
               return &texto[..i];
           }
       }
       texto
   }
   ```

   Esta función devuelve un préstamo. ¿Cómo sabe el compilador que no cuelga? Lo verás en el capítulo 10.

8. Las letras del revés no están en ningún sitio de la memoria, así que no se pueden prestar: hay que crear un texto nuevo.

   ```text
   fn invierte(texto: &str) -> String {
       let mut s = String::new();
       for c in texto.chars().rev() {
           s.push(c);
       }
       s
   }
   ```
::::
