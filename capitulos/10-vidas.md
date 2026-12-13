---
title: Tiempos de vida
subtitle: El calendario del compilador
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

En un museo hay una exposición que dura del 1 al 30 de junio. Si la dibujas en un calendario, es **una barra**. Tu visita, del 10 al 12, es otra barra, más corta. La visita está bien si su barra cabe **dentro** de la otra.

Ahora te ofrecen un pase doble. Vale para dos exposiciones: una acaba el 15 y la otra, el 30. Cuál de las dos te tocará, no te lo dicen hasta llegar. ¿Hasta qué día puedes ir con seguridad?

Hasta el 15. Si no sabes cuál será, solo puedes contar con **la que acaba antes**.

Ya está. Has entendido los tiempos de vida.

## La pregunta

Un préstamo no puede durar más que lo prestado. Pero ¿cómo lo sabe el compilador? ¿Y qué pasa cuando el préstamo **sale de una función** o se guarda **dentro de un `struct`**?

## La idea

Cada dato tiene una **vida**: desde que se crea hasta que desaparece. Y cada préstamo, otra: desde que se presta hasta la última vez que se usa. El compilador las dibuja como barras y comprueba que la del préstamo cabe dentro de la del dato.

Casi siempre lo hace solo. Pero en la frontera de una función no puede, porque **solo lee la firma**, nunca el cuerpo. Y si la firma no aclara de quién es el préstamo que sale, tienes que decirlo tú.

Para eso se les pone nombre a las vidas: `'a`, que se lee «a» o «vida a». Un apóstrofo y una letra.

:::{important} Lo único que hay que recordar
`'a` **no alarga ni acorta la vida de nada**. Solo le cuenta al compilador quién depende de quién.
:::

## Construcción

### 1 · Dos barras

Este programa ya sabes hacerlo. Lo nuevo son las barras que hay junto a los números de línea.

```rust
fn main() {
    let libro = String::from("El Quijote");
    let visita = &libro;
    println!("{visita}");
    println!("Fin");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/10-vidas-1.json","config":{"etiqueta":"vidas","idea":"La barra azul es la vida del dato. La dorada, la del préstamo. La dorada cabe dentro de la azul.","titulo":"Una visita dentro de plazo","vidas":[{"nombre":"libro","de":2,"a":6},{"nombre":"visita","de":3,"a":4,"presta":"libro"}]}}
```

`libro` vive hasta la última `}`. El préstamo de `visita` acaba en la línea 4, que es la última en la que se usa. Todo en orden.

### 2 · Una barra que se sale

Y este es el que no compilaba en el capítulo 7. Ahora se **ve** por qué:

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
{"archivo":"datos/trazas/10-vidas-2.json","config":{"etiqueta":"E0597","idea":"La barra dorada sobresale por debajo de la azul. La parte rayada es una visita a un museo cerrado.","titulo":"Una visita fuera de plazo","vidas":[{"nombre":"libro","de":4,"a":6},{"nombre":"visita","de":5,"a":7,"presta":"libro"}]}}
```

`libro` muere en la línea 6 y `visita` se usa en la 7. El mensaje, `does not live long enough`, significa justo eso: «no vive lo suficiente».

### 3 · ¿De quién es lo que sale?

Hasta aquí, el compilador lo ve todo. Las dificultades empiezan con una función que recibe **dos** préstamos y devuelve **uno**:

```rust
fn mas_largo(a: &str, b: &str) -> &str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let sol = String::from("sol");
    let luna = String::from("luna");
    let gana = mas_largo(&sol, &luna);
    println!("{gana}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/10-vidas-3.json","config":{"etiqueta":"E0106","idea":"La función devuelve un préstamo. ¿De a o de b? La firma no lo dice.","titulo":"Un pase doble sin fecha"}}
```

Es el pase doble. Lo que sale de `mas_largo` es un trozo de `sol` o un trozo de `luna`, y no se sabrá hasta que el programa vuele. Entonces, ¿hasta cuándo vale `gana`? El compilador no puede dibujar su barra, y pregunta:

```text
this function's return type contains a borrowed value, but the signature
does not say whether it is borrowed from `a` or `b`
```

«Lo que devuelves es prestado, pero la firma no dice si es de `a` o de `b`».

### 4 · Ponerle nombre

La respuesta es «de cualquiera de los dos». Así se escribe:

```rust
fn mas_largo<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let sol = String::from("sol");
    let luna = String::from("luna");
    let gana = mas_largo(&sol, &luna);
    println!("{gana}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/10-vidas-4.json","config":{"etiqueta":"'a","idea":"La barra de gana tiene que caber dentro de las otras dos. Y cabe.","titulo":"El pase, con fecha","vidas":[{"nombre":"sol","de":6,"a":10},{"nombre":"luna","de":7,"a":10},{"nombre":"gana","de":8,"a":9,"presta":["sol","luna"]}]}}
```

Impresiona un poco, así que despacio:

- **`<'a>`**, después del nombre: «voy a hablar de una vida, y la llamaré `'a`».
- **`a: &'a str, b: &'a str`**: «los dos préstamos valen, como mínimo, durante `'a`».
- **`-> &'a str`**: «lo que devuelvo vale durante `'a`».

Todo junto es la regla del pase doble: **lo que sale vale mientras valgan los dos que entran**. O sea, hasta que acabe el primero.

El cuerpo de la función no ha cambiado ni una letra, y el programa no hace nada distinto. Solo se ha añadido una explicación.

### 5 · Hasta que acabe el primero

:::{tip} Predice
Ahora `luna` vive menos que `sol`. ¿Compila?
:::

```rust
fn mas_largo<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let sol = String::from("sol");
    let gana;
    {
        let luna = String::from("luna");
        gana = mas_largo(&sol, &luna);
    }
    println!("{gana}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/10-vidas-5.json","config":{"etiqueta":"E0597","idea":"gana cabe dentro de la barra de sol, pero no dentro de la de luna. Y tiene que caber en las dos.","titulo":"La que acaba antes","vidas":[{"nombre":"sol","de":6,"a":13},{"nombre":"luna","de":9,"a":11},{"nombre":"gana","de":10,"a":12,"presta":["sol","luna"]}]}}
```

No, y menos mal: la más larga es «luna», así que en la línea 12 se estaría leyendo un texto ya liberado.

¿Y si `sol` fuera el más largo? Tampoco compilaría. El compilador no mira qué textos son, ni lo que hace la función por dentro: se fía de la firma, y la firma dice «de cualquiera de los dos».

### 6 · Decir la verdad

Si la función devuelve **siempre** el primero, la firma puede decirlo, y entonces el segundo queda libre:

```rust
fn primero<'a>(a: &'a str, b: &str) -> &'a str {
    println!("Descarto {b}");
    a
}

fn main() {
    let sol = String::from("sol");
    let gana;
    {
        let luna = String::from("luna");
        gana = primero(&sol, &luna);
    }
    println!("{gana}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/10-vidas-6.json","config":{"etiqueta":"solo 'a","idea":"La firma dice que el resultado solo depende de a. Que luna muera antes ya no importa.","titulo":"Un pase para una sola exposición","vidas":[{"nombre":"sol","de":7,"a":14},{"nombre":"luna","de":10,"a":12},{"nombre":"gana","de":11,"a":13,"presta":"sol"}]}}
```

`b` no lleva `'a`, porque no tiene nada que ver con lo que sale. `gana` solo depende de `sol`, y el programa compila.

¿Y si mientes? ¿Si pones `'a` solo en `a`, pero luego devuelves `b`? El compilador lee el cuerpo para comprobar que cumples tu firma, y no te deja (E0621).

### 7 · Por qué casi nunca se ven

En el capítulo 8 escribiste `fn primera(texto: &str) -> &str` y compiló. ¿Por qué entonces no hizo falta `'a`?

Porque **no había duda**. Si solo entra un préstamo, el que sale tiene que ser de él. Hay tres casos tan claros que Rust los rellena por ti:

| Firma | Lo que sale es de… |
|---|---|
| Entra un solo préstamo: `fn f(x: &str) -> &str` | `x` |
| Es un método con `&self`: `fn f(&self, x: &str) -> &str` | `self` |
| No sale ningún préstamo: `fn f(x: &str, y: &str) -> bool` | No hay nada que decir |

Con eso se cubre casi todo. En un programa normal pasan días sin escribir una `'a`.

### 8 · Un `struct` que guarda un préstamo

Volvamos a la grieta del capítulo 9. Un `struct` con un préstamo dentro depende de otro dato, y tiene que avisarlo en su nombre:

```rust
struct Alumno<'a> {
    nombre: &'a str,
    nota: f64,
}

fn main() {
    let lista = String::from("Ana Luis Eva");
    let ana = Alumno { nombre: &lista[..3], nota: 8.5 };
    println!("{}: {}", ana.nombre, ana.nota);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/10-vidas-7.json","config":{"etiqueta":"Alumno<'a>","idea":"El alumno no tiene su nombre: lo tiene apuntado. El texto es de lista.","titulo":"Un nombre prestado","vidas":[{"nombre":"lista","de":7,"a":10},{"nombre":"ana","de":8,"a":9,"presta":"lista"}]}}
```

`Alumno<'a>` se lee: «un alumno que **no puede vivir más** que aquello que mira». No se ha copiado ni una letra, y a cambio `ana` está atada a `lista`. Si alguien tira la lista, el alumno no sirve:

```rust
struct Alumno<'a> {
    nombre: &'a str,
    nota: f64,
}

fn main() {
    let lista = String::from("Ana Luis Eva");
    let ana = Alumno { nombre: &lista[..3], nota: 8.5 };
    drop(lista);
    println!("{}: {}", ana.nombre, ana.nota);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/10-vidas-8.json","config":{"etiqueta":"E0505","idea":"lista se tira en la línea 9. ana todavía la necesita en la 10.","titulo":"Tirar la lista antes de tiempo","vidas":[{"nombre":"lista","de":7,"a":9},{"nombre":"ana","de":8,"a":10,"presta":"lista"}]}}
```

¿Cuándo conviene? Cuando el `struct` se usa un momento y se tira. Para guardarlo mucho tiempo, o devolverlo, **un `String` da menos guerra**: cuesta una copia, pero es suyo y no depende de nadie.

Si un `struct` así tiene métodos, el bloque se abre con `impl<'a> Alumno<'a>`.

::::{div}
:class: afondo
### 9 · Lo que no puede salir

Hay algo que ningún `'a` puede arreglar:

```rust
fn saluda(nombre: &str) -> &str {
    let mut s = String::from("Hola, ");
    s.push_str(nombre);
    &s
}

fn main() {
    println!("{}", saluda("Ana"));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/10-vidas-9.json","config":{"etiqueta":"E0515","idea":"s muere al acabar la función. No hay ningún momento, fuera de ella, en el que ese préstamo valga.","titulo":"Un pase para una exposición cerrada"}}
```

`s` nace y muere dentro de `saluda`. Devolver `&s` es dar un pase para una exposición que cierra en ese instante. La salida no es poner nombres, sino **entregar el dato**: devolver un `String`.

Cuando te veas peleando con los tiempos de vida, hazte esta pregunta: ¿quién es el dueño de esto? Nueve veces de cada diez, la respuesta es «debería serlo el que lo recibe», y sobran todos los apóstrofos.

### 10 · `'static`

Hay una vida con nombre propio: **`'static`**, la que dura todo el programa. Es la de los textos entre comillas, que viven en el propio archivo:

```text
fn lema() -> &'static str {
    "El que lee mucho y anda mucho, ve mucho y sabe mucho"
}
```

No entra ningún préstamo, así que el compilador no puede adivinar de quién es el que sale. `'static` contesta: de nadie, siempre estará ahí.

A veces, el compilador te sugiere `'static` para arreglar un error. Desconfía: casi siempre es que el dato debería ser un `String`.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Devolver uno de dos préstamos | Hay que decir de quién es | No se dice, y hay que leer el manual | Se devuelve, y ya está |
| Devolver un préstamo de una variable de la función | No compila | Compila, con un aviso, y falla | No hay problema: el dato sigue vivo |
| Un `struct` que mira un texto de fuera | `struct Alumno<'a>` | `char *nombre`, y un comentario | Siempre es así |
| ¿Quién sabe hasta cuándo vale? | El compilador | Quien lo programó | Python, mientras funciona |

En C y C++, los tiempos de vida también existen. Solo que no se escriben, y nadie comprueba que se cumplan.

Comprobado con Rust 1.100, GCC 13 y Python 3.13.
:::

## Conexiones

- **Matemáticas.** Una vida es un intervalo. «El préstamo cabe en el dato» es una inclusión, $P \subseteq D$. Y la vida `'a` de `mas_largo` es una intersección: lo que sale vale en $A \cap B$.
- **Historia.** La idea viene de la investigación universitaria: los autores de Rust [reconocen la influencia](https://doc.rust-lang.org/reference/influences.html) de ML Kit y de Cyclone, un C experimental que quería ser seguro.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/capitulos/malloc","texto":"Los punteros colgantes, en directo: qué se lee cuando el dato ya no está."},
{"libro":"cpp","ruta":"/capitulos/referencias","texto":"Los mismos peligros con las mismas barras, pero dibujarlas es cosa tuya."},
{"libro":"go","ruta":"/capitulos/punteros","texto":"Si devuelves la dirección de una variable de la función, Go se lleva la variable al montón para que no muera."}
]}
```

## La grieta

Aquí termina la parte II, la más difícil del libro. **Propiedad, préstamos y vidas**: lo más propio de Rust ya está contado. A partir de ahora, todo es usarlo.

Y para usarlo falta una pieza. Un `struct` sirve para decir «y»: un alumno tiene un nombre **y** una nota. Pero ¿cómo se dice «**o**»? Un semáforo está en rojo, en ámbar **o** en verde. Un pago es en efectivo, con una tarjeta que tiene un número **o** con un móvil que tiene otro. ¿Qué tipo es ese?

## Ejercicios

1. **Dibuja las barras.** ¿De qué línea a qué línea vive `a`? ¿Y cada préstamo?

   ```text
   1  fn main() {
   2      let a = String::from("sol");
   3      let r = &a;
   4      println!("{r}");
   5      let s = &a;
   6      println!("{s}");
   7  }
   ```

2. **¿Hace falta?** ¿Cuáles de estas firmas necesitan una `'a` para compilar?

   ```text
   (a) fn f(x: &str) -> usize
   (b) fn f(x: &str) -> &str
   (c) fn f(x: &str, n: usize) -> &str
   (d) fn f(x: &str, y: &str) -> &str
   (e) fn f(x: &str, y: &str) -> String
   ```

3. **Dos arreglos.** El programa del apartado 5 no compila. Arréglalo de dos formas, cambiando de sitio **una sola línea** en cada una y sin tocar `mas_largo`.

4. **Verdadero o falso.** (a) Escribir `'a` hace que un dato viva más tiempo. (b) Un préstamo puede durar menos que el dato prestado. (c) Un programa con muchas `'a` es más lento. (d) `"hola"` vive hasta que acaba el programa.

5. **Saludar de verdad.** Arregla la función `saluda` del apartado 9.

6. **Una cita.** Escribe un `struct Cita` con dos campos, `texto` y `autor`, los dos prestados, y una función `fn muestra(c: &Cita)` que los escriba. ¿Dónde hace falta `'a`?

::::{div}
:class: afondo
7. **Una firma mentirosa.** ¿Por qué no compila esta función? Arréglala cambiando solo la firma.

   ```text
   fn mas_largo<'a>(a: &'a str, b: &str) -> &'a str {
       if a.len() > b.len() { a } else { b }
   }
   ```

8. **Quitar el principio.** Escribe `quita(texto, prefijo)`, que devuelva, sin copiar nada, lo que queda del texto al quitarle el principio: `quita("Sr. Ruiz", "Sr. ")` da `"Ruiz"`. Si no empieza así, lo devuelve entero. Pista: `texto.starts_with(prefijo)`. ¿Cuál de los dos parámetros lleva `'a`?
::::

## Solucionario

1. `a` vive de la 2 a la 7; el préstamo `r`, de la 3 a la 4; el préstamo `s`, de la 5 a la 6.
2. Solo la (d): entran dos préstamos y sale uno. En la (a) y la (e) no sale ninguno; en la (b) y la (c) solo entra uno.
3. Hay que conseguir que la barra de `gana` quepa en la de `luna`. Se puede acortar la primera, llevando `println!("{gana}");` a la línea siguiente a `gana = …`, dentro de las llaves. O alargar la segunda, sacando `let luna = …` de las llaves, justo antes de `{`.
4. (a) Falso: solo da información. (b) Verdadero: es lo normal. (c) Falso: todo se comprueba en tierra, y en el programa no queda ni rastro. (d) Verdadero: es `'static`.
5. Hay que entregar el texto, no prestarlo:

   ```text
   fn saluda(nombre: &str) -> String {
       let mut s = String::from("Hola, ");
       s.push_str(nombre);
       s
   }
   ```

6. Solo en el `struct`. En la función no, porque no devuelve ningún préstamo.

   ```text
   struct Cita<'a> {
       texto: &'a str,
       autor: &'a str,
   }

   fn muestra(c: &Cita) {
       println!("«{}», {}", c.texto, c.autor);
   }

   fn main() {
       let c = Cita { texto: "Solo sé que no sé nada", autor: "Sócrates" };
       muestra(&c);
   }
   ```

::::{div}
:class: afondo
7. La firma promete que lo que sale es de `a`, pero el cuerpo a veces devuelve `b` (E0621). Hay que ponerle `'a` también a `b`.

8. Solo lo lleva `texto`, porque lo que sale es siempre un trozo suyo. El prefijo puede desaparecer en cuanto termine la función.

   ```text
   fn quita<'a>(texto: &'a str, prefijo: &str) -> &'a str {
       if texto.starts_with(prefijo) {
           &texto[prefijo.len()..]
       } else {
           texto
       }
   }

   fn main() {
       println!("{} {}", quita("Sr. Ruiz", "Sr. "), quita("Ana", "Sr. "));
   }
   ```
::::
