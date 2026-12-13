---
title: "Vec y HashMap"
subtitle: Muchos datos juntos
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

Una doctora abre su consulta. El primer día tiene tres pacientes, y deja sus historiales **en fila** encima de la mesa. Cuando llega el cuarto, lo pone al final. Si la mesa se queda pequeña, los lleva todos a otra más larga.

Cinco años después tiene cinco mil. Buscar uno recorriendo la fila es desesperante. Compra **un archivador con cajones**: por el apellido sabe en qué cajón está cada uno, y va directa.

## La pregunta

Un array tiene siempre los mismos elementos: hay que decir cuántos al escribir el programa. Y para encontrar uno hay que mirarlos todos.

¿Cómo se guarda una lista que **crece**? ¿Y cómo se encuentra un dato **sin buscarlo**?

## La idea

Rust trae hechas las dos soluciones de la doctora.

- **`Vec`** es la fila. Guarda los datos uno detrás de otro, en el montón, y cuando no caben se muda a un sitio más grande.
- **`HashMap`** es el archivador. Guarda **parejas**: una clave, que es por lo que buscas, y un valor, que es lo que quieres encontrar.

Los dos cumplen las reglas de siempre. Son **dueños** de lo que guardan: lo que metes se mueve dentro, y cuando desaparecen, desaparece todo con ellos.

## Construcción

### 1 · Una lista que crece

:::{tip} Predice
`pop` saca el último elemento. ¿Qué podría pasar al llamarlo? ¿De qué tipo será entonces `ultima`?
:::

```rust
fn main() {
    let mut notas = Vec::new();
    notas.push(7);
    notas.push(9);
    notas.push(5);
    let ultima = notas.pop();
    println!("{notas:?} {ultima:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/13-colecciones-1.json","config":{"etiqueta":"Vec","idea":"push pone al final y pop saca del final. Mira la longitud y la capacidad.","titulo":"Poner y quitar"}}
```

Podría estar vacía, así que es un `Option`. Con el capítulo anterior, las colecciones empiezan a hablar solas.

Un `Vec` tiene las mismas tres piezas que un `String`: puntero, longitud y capacidad. No es casualidad: un `String` **es**, por dentro, un `Vec` de bytes. Por eso también se muda cuando se le acaba el sitio, como en el capítulo 8.

Si ya sabes lo que va dentro, se escribe de una vez: `vec![7, 9, 5]`.

### 2 · Recorrerla de tres formas

```rust
fn main() {
    let mut notas = vec![7, 9];
    for n in &notas {
        println!("{n}");
    }
    for n in &mut notas {
        *n += 1;
    }
    for n in notas {
        println!("{n}");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/13-colecciones-2.json","config":{"etiqueta":"&, &mut, nada","idea":"La misma lista tres veces: de visita, de obra y para llevársela.","titulo":"Tres bucles"}}
```

Son los tres modos que ya conoces:

| Se escribe | `n` es | Después, ¿sigue ahí la lista? |
|---|---|---|
| `for n in &notas` | Una visita a cada elemento | Sí, igual |
| `for n in &mut notas` | Una obra en cada elemento | Sí, quizá cambiada |
| `for n in notas` | El elemento, que pasa a ser tuyo | No |

Lo normal es el primero. El `*` de `*n += 1` significa «lo que hay en el sitio al que apunta `n`».

### 3 · No se toca mientras se recorre

```rust
fn main() {
    let mut notas = vec![7, 9, 5];
    for n in &notas {
        if *n == 5 {
            notas.push(10);
        }
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/13-colecciones-3.json","config":{"etiqueta":"E0502","idea":"El bucle tiene la lista prestada para mirarla, de la primera vuelta a la última.","titulo":"Cambiar el suelo que pisas"}}
```

Piénsalo en bytes. El bucle va apuntando a un elemento tras otro. Si en mitad del paseo `push` necesita más sitio, la lista **se muda**, y el bucle se queda señalando un trastero vacío.

Este error es un clásico en casi todos los lenguajes. En C es un fallo de memoria; en Python, el bucle se salta elementos o no acaba nunca. Aquí es un aviso en tierra.

### 4 · Con los corchetes no se saca nada

```rust
fn main() {
    let nombres = vec![String::from("Ana"), String::from("Luis")];
    let primero = nombres[0];
    println!("{primero}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/13-colecciones-4.json","config":{"etiqueta":"E0507","idea":"Un número se copiaría. Un String se mueve, y en la fila quedaría un hueco.","titulo":"Un hueco en la fila"}}
```

Con números funciona, porque se copian. Pero un `String` se movería, y la lista se quedaría con un hueco en medio. Eso no está permitido.

Antes de arreglarlo, piensa qué quieres:

- **Mirarlo**: una visita, `&nombres[0]`.
- **Una copia**: `nombres[0].clone()`.
- **Llevártelo**: `nombres.remove(0)`, que cierra el hueco.

### 5 · Llevárselo de verdad

```rust
fn main() {
    let mut nombres = vec![String::from("Ana"), String::from("Luis")];
    let primero = nombres.remove(0);
    let nuevo = String::from("Eva");
    nombres.push(nuevo);
    println!("{primero} y {nombres:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/13-colecciones-5.json","config":{"etiqueta":"remove, push","idea":"Uno sale de la lista y otro entra. Fíjate en quién es el dueño de cada bloque.","titulo":"Una que sale y otra que entra"}}
```

`remove(0)` saca a Ana y adelanta a todos los demás un puesto. Con dos da igual; con un millón, son un millón de pasos. Por el final, con `pop` y `push`, no hay que mover a nadie.

### 6 · El archivador

Ahora, la agenda. La clave es el nombre, y el valor, el teléfono. `HashMap` no está siempre a mano: hay que traerlo con `use`.

:::{tip} Predice
Ana se apunta dos veces. ¿Cuántas parejas habrá al final?
:::

```rust
use std::collections::HashMap;

fn main() {
    let mut agenda = HashMap::new();
    agenda.insert("Ana", 600);
    agenda.insert("Luis", 700);
    agenda.insert("Ana", 611);
    let ana = agenda.get("Ana");
    let eva = agenda.get("Eva");
    println!("{ana:?} {eva:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/13-colecciones-6.json","config":{"etiqueta":"HashMap","idea":"insert guarda una pareja y get busca por la clave. Ningún nombre está dos veces.","titulo":"Una agenda de verdad"}}
```

Dos: cada clave está **una sola vez**. Al guardar otra vez a Ana, el teléfono nuevo sustituye al viejo.

Y `get` devuelve, cómo no, un `Option`: quizá no esté.

Si la clave es un `String`, se mueve dentro, como en un `Vec`. Después de `agenda.insert(nombre, 600)` ya no puedes usar `nombre`.

### 7 · Contar

¿Cuántas veces sale cada palabra? Es el problema para el que parecen inventados los `HashMap`.

```rust
use std::collections::HashMap;

fn main() {
    let mut cuenta = HashMap::new();
    for palabra in ["sol", "mar", "sol"] {
        let n = cuenta.entry(palabra).or_insert(0);
        *n += 1;
    }
    println!("{:?}", cuenta.get("sol"));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/13-colecciones-7.json","config":{"etiqueta":"entry","idea":"Busca el cajón de la palabra. Si está vacío, pon un 0. Y después, súmale 1.","titulo":"Sol, mar, sol"}}
```

`entry` («entrada») abre el cajón de esa clave, y `or_insert(0)` dice qué poner si está vacío. Lo que devuelve es un préstamo para cambiarlo, un `&mut`: por eso `*n += 1` cambia lo que hay dentro del mapa.

Estas dos líneas las vas a escribir muchas veces. Volverán en el proyecto del capítulo 26, con un libro entero.

### 8 · Sin ningún orden

Un `HashMap` también se recorre, y cada vuelta da una pareja:

```text
for (nombre, tel) in &agenda {
    println!("{nombre}: {tel}");
}
```

Pero **el orden no es ninguno**. Ni el de llegada ni el alfabético: si ejecutas el programa dos veces, puede salir distinto. (Para que puedas leerlo con calma, el visualizador de este libro reparte siempre los cajones igual.)

Si necesitas las claves ordenadas, usa un **`BTreeMap`**. Se maneja igual, y las devuelve de menor a mayor.

::::{div}
:class: afondo
### 9 · Ir directo al cajón

¿Cómo sabe `HashMap` en qué casilla está `"martes"`? Con una cuenta. Una **función hash** convierte la clave en un número enorme, y del número sale la casilla. Para buscarla, hace la misma cuenta y mira solo allí.

```rust
use std::collections::HashMap;

fn main() {
    let mut letras = HashMap::new();
    for dia in ["lunes", "martes", "jueves", "viernes"] {
        letras.insert(dia, dia.len());
    }
    println!("{:?}", letras.get("martes"));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/13-colecciones-8.json","config":{"etiqueta":"casillas","idea":"Con cuatro casillas caben tres parejas. Al llegar la cuarta, mudanza a un archivador de ocho.","titulo":"Cuatro días y cuatro casillas"}}
```

Siempre deja alguna casilla libre. Si a dos claves les toca la misma, que se llama **colisión**, la segunda se pone en otra que esté vacía; y cuantas menos quedan, más hay que buscar. Por eso nunca se llena del todo: con siete de cada ocho casillas ocupadas, se muda al doble de casillas y **hace todas las cuentas de nuevo**.

Cómo se construye una tabla así desde cero está en el libro de C, en la ficha de más abajo.

### 10 · ¿Cuál elijo?

| Quiero… | Uso | Encontrar uno, entre un millón |
|---|---|---|
| Una lista en orden | `Vec` | Hasta un millón de pasos |
| Buscar por una clave | `HashMap` | Unos pocos |
| Buscar por una clave, con ellas ordenadas | `BTreeMap` | Unos veinte |
| Solo saber si algo está | `HashSet`, un `HashMap` sin valores | Unos pocos |
| Poner y quitar por los dos lados | `VecDeque` | Hasta un millón |

En la duda, `Vec`. Para listas pequeñas es el más rápido, porque tiene todo seguido en la memoria y al procesador le encanta leer seguido.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Una lista que crece | `Vec` | A mano, con `realloc` | `list` |
| `notas[8]`, si hay 3 | Pánico | Lee lo que haya allí | `IndexError` |
| Cambiar la lista mientras se recorre | No compila | Compila, y puede leer memoria ya liberada | Se salta elementos, sin avisar |
| Buscar por una clave | `HashMap` | No lo trae: hay que hacérselo | `dict` |
| Si la clave no está | `get` da `None` | — | `KeyError`; `get` da `None` |
| El orden al recorrerlo | Cualquiera | — | El de llegada |

Comprobado con Rust 1.100, GCC 13 y Python 3.13.
:::

## Conexiones

- **Seguridad.** ¿Por qué reparte Rust los cajones al azar? En diciembre de 2011 se demostró que [muchos lenguajes usaban siempre la misma cuenta](https://kb.cert.org/vuls/id/903934). Quien la conoce puede preparar miles de claves que caen **todas en la misma casilla**, mandarlas a un servidor y dejarlo bloqueado buscando. Con una cuenta distinta en cada ejecución, no se puede.
- **Matemáticas.** Hay infinitos nombres posibles y un número limitado de casillas, así que a la fuerza habrá dos nombres con la misma. Es el **principio del palomar**: si hay más palomas que nidos, en algún nido duermen dos. Ninguna función hash, por buena que sea, se libra de las colisiones.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/capitulos/hash","texto":"El mismo archivador, construido desde cero, con su función hash y sus colisiones."},
{"libro":"python","ruta":"/capitulos/diccionarios","texto":"El diccionario es un `HashMap` que además recuerda en qué orden llegaron las claves."},
{"libro":"sql","ruta":"/capitulos/indices","texto":"Un índice resuelve el mismo problema, encontrar sin buscar, cuando los datos están en un disco."},
{"libro":"cpp","ruta":"/capitulos/contenedores","texto":"Se llaman `std::vector` y `std::unordered_map`. Y cambiar la lista mientras se recorre sí compila."}
]}
```

## La grieta

Un `Vec` guarda números, textos, alumnos o lo que haga falta. Es un solo tipo, `Vec<T>`, y sirve para todos. ¿Cómo se escribe algo así? Si tú haces una función que busca el mayor de una lista de enteros, ¿tienes que escribirla otra vez para los decimales, y otra para los textos?

Y hay algo más. Prueba a usar una nota con decimales como clave de un `HashMap`:

```text
error[E0599]: the method `insert` exists for struct `HashMap<f64, &str>`,
              but its trait bounds were not satisfied
  = note: the following trait bounds were not satisfied:
          `f64: Eq`
          `f64: Hash`
```

Dice que a `f64` le faltan dos **traits**. ¿Qué es un trait?

## Ejercicios

1. **¿Array, `Vec` o `HashMap`?** (a) Los nombres de los siete días de la semana. (b) Las canciones de una lista de reproducción. (c) El precio de cada producto, por su código de barras. (d) Las pulsaciones de un corredor, una por segundo.

2. **¿Qué escribe?**

   ```text
   let mut v = vec![3, 1, 2];
   v.push(5);
   v.sort();
   let x = v.pop();
   println!("{v:?} {} {x:?}", v.len());
   ```

3. **La media.** Escribe `media(notas: &[f64]) -> Option<f64>`. ¿Por qué tiene que devolver un `Option`?

4. **¿Compila?** En todos, antes está `let mut v = vec![7, 9, 5];`.

   ```text
   // (a)
   for n in v {
       println!("{n}");
   }
   println!("{}", v.len());

   // (b)
   let p = &v[0];
   v.push(4);
   println!("{p}");

   // (c)
   let p = v[0];
   v.push(4);
   println!("{p}");
   ```

5. **Solo las aprobadas.** Escribe `aprobadas(notas: &[i32]) -> Vec<i32>`, que devuelva una lista nueva con las notas que llegan a 5.

6. **Letras.** Con un `HashMap`, cuenta cuántas veces sale cada letra en `"banana"`. Se recorren con `"banana".chars()`. ¿Cuántas `a` hay?

::::{div}
:class: afondo
7. **Dos que suman.** Escribe `suman(lista: &[i32], total: i32) -> Option<(i32, i32)>`, que encuentre dos números de la lista que sumen `total`. Es fácil con dos bucles, uno dentro de otro. Hazlo con **uno solo**: apunta en un `HashSet` los que ya has visto, y para cada número pregunta si ha pasado antes el que le falta.

8. **Del revés.** Escribe `del_reves(agenda: HashMap<String, u32>) -> HashMap<u32, String>`, para buscar un nombre por su teléfono. ¿Por qué conviene recibir la agenda **sin `&`**? ¿Qué pasa si dos personas comparten teléfono?
::::

## Solucionario

1. (a) Array: son siete y siempre lo serán. (b) `Vec`: se añaden y se quitan, y el orden importa. (c) `HashMap`: se busca por el código. (d) `Vec`: no se sabe cuántas serán, y van en orden.
2. `[1, 2, 3] 3 Some(5)`.
3. Porque una lista vacía no tiene media: habría que dividir entre cero.

   ```text
   fn media(notas: &[f64]) -> Option<f64> {
       if notas.is_empty() {
           return None;
       }
       let mut suma = 0.0;
       for n in notas {
           suma += n;
       }
       Some(suma / notas.len() as f64)
   }

   fn main() {
       println!("{:?} {:?}", media(&[7.0, 9.0]), media(&[]));
   }
   ```

4. (a) No: el bucle se ha quedado la lista (E0382). Se arregla con `for n in &v`. (b) No: `p` es una visita, y `push` necesita obra (E0502). (c) Sí: un `i32` se copia, y `p` ya no tiene nada que ver con la lista.
5. Con `[7, 3, 5]` da `[7, 5]`:

   ```text
   fn aprobadas(notas: &[i32]) -> Vec<i32> {
       let mut buenas = Vec::new();
       for n in notas {
           if *n >= 5 {
               buenas.push(*n);
           }
       }
       buenas
   }

   fn main() {
       println!("{:?}", aprobadas(&[7, 3, 5]));
   }
   ```

6. Tres. La clave es un `char`, y para buscarla hay que prestarla: `&'a'`.

   ```text
   use std::collections::HashMap;

   fn main() {
       let mut cuenta = HashMap::new();
       for letra in "banana".chars() {
           let n = cuenta.entry(letra).or_insert(0);
           *n += 1;
       }
       println!("{:?}", cuenta.get(&'a'));
   }
   ```

::::{div}
:class: afondo
7. Con `[3, 8, 5, 4]` y 9 da `Some((5, 4))`. Con dos bucles, una lista de un millón necesita hasta medio billón de comprobaciones; así, un millón.

   ```text
   use std::collections::HashSet;

   fn suman(lista: &[i32], total: i32) -> Option<(i32, i32)> {
       let mut vistos = HashSet::new();
       for n in lista {
           let falta = total - n;
           if vistos.contains(&falta) {
               return Some((falta, *n));
           }
           vistos.insert(*n);
       }
       None
   }

   fn main() {
       println!("{:?}", suman(&[3, 8, 5, 4], 9));
       println!("{:?}", suman(&[3, 8, 5, 4], 100));
   }
   ```

8. Sin `&`, los nombres son tuyos y **se mueven** de una agenda a otra, sin copiar ninguno. Si dos personas comparten teléfono, la segunda expulsa a la primera. Y como el orden al recorrer es cualquiera, ¡no se sabe cuál de las dos se queda!

   ```text
   use std::collections::HashMap;

   fn del_reves(agenda: HashMap<String, u32>) -> HashMap<u32, String> {
       let mut otra = HashMap::new();
       for (nombre, tel) in agenda {
           otra.insert(tel, nombre);
       }
       otra
   }

   fn main() {
       let mut agenda = HashMap::new();
       agenda.insert(String::from("Ana"), 600);
       agenda.insert(String::from("Luis"), 700);
       println!("{:?}", del_reves(agenda).get(&700));
   }
   ```
::::
