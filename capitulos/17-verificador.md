---
title: "Cómo razona el verificador de préstamos"
subtitle: Leer los planos sin visitar la obra
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

Para hacer obras hace falta una licencia, y la licencia la da un **inspector**. Nunca va a la obra. Tiene una mesa, los planos y un sello.

Si los planos dicen claramente que todo irá bien, sella. Si ve un peligro, no sella. ¿Y si hay **una duda**? Tampoco. Alguna vez deniega una obra que habría salido perfecta, pero nunca se le ha caído un edificio.

## La pregunta

El capítulo anterior acababa con un programa correcto que Rust rechaza:

```text
let mut v = vec![1, 2];
let a = &mut v[0];
let b = &mut v[1];   // error: E0499
```

El compilador es ese inspector. Le llaman el **verificador de préstamos** (*borrow checker*), y tiene fama de antipático. ¿En qué se fija? ¿Se le puede ver venir?

## La idea

Sí, porque siempre hace lo mismo. Va línea a línea por los planos, y en cada una se hace **tres preguntas**:

1. ¿Qué se **presta** aquí?
2. ¿Qué préstamos de antes siguen **vivos**?
3. Lo que hace esta línea, ¿**choca** con alguno de ellos?

Y un préstamo está vivo mientras **se pueda usar más adelante**. Ni más, ni menos.

## Construcción

### 1 · Tres preguntas, tres marcas

```rust
fn main() {
    let mut lista = vec![7, 3];
    let primero = &lista[0];
    lista.push(5);
    println!("{primero}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/17-verificador-1.json","config":{"etiqueta":"E0502","idea":"La barra dorada es el préstamo: nace en la línea 3 y muere en la 5, en su último uso.","titulo":"El razonamiento, en el margen","vidas":[{"nombre":"lista","de":2,"a":5},{"nombre":"primero","de":3,"a":5,"presta":"lista"}]}}
```

Sigue al inspector:

| Línea | ¿Qué se presta? | ¿Qué está vivo? | ¿Choca? |
|---|---|---|---|
| 3 | `lista`, para mirar | Nada | No |
| 4 | `lista`, para cambiar: es un `push` | El de la línea 3, porque la 5 lo usa | **Sí** |

Ahora mira el error. Tiene **tres marcas**, y son las tres preguntas: aquí se prestó, aquí choca y aquí se sigue usando. Casi todos los errores de préstamos que verás tienen esa forma. La tercera marca, la que menos se mira, es la que te dice **por qué** seguía vivo.

### 2 · Cambiar el último uso

:::{tip} Predice
Se cambian de sitio las dos últimas líneas. ¿Compila?
:::

```rust
fn main() {
    let mut lista = vec![7, 3];
    let primero = &lista[0];
    println!("{primero}");
    lista.push(5);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/17-verificador-2.json","config":{"etiqueta":"compila","idea":"Mira la barra dorada. Ahora se acaba antes.","titulo":"Un préstamo más corto","vidas":[{"nombre":"lista","de":2,"a":6},{"nombre":"primero","de":3,"a":4,"presta":"lista"}]}}
```

Sí. En la línea 5, la variable `primero` aún existe, y desaparecerá al cerrarse las `{ }`. Pero ya **nadie la va a usar**, y el préstamo se da por terminado.

Lo que cuenta no es cuándo desaparece la variable, sino **cuándo se usa por última vez**.

### 3 · Dos préstamos con el mismo nombre

```rust
fn main() {
    let mut x = 5;
    let y = 8;
    let mut r = &x;
    println!("{r}");
    r = &y;
    x += 1;
    println!("{r} {x}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/17-verificador-3.json","config":{"etiqueta":"dos vidas","idea":"La variable r vive hasta el final. Pero el préstamo de x, no.","titulo":"Una visita que cambia de casa","vidas":[{"nombre":"r → x","de":4,"a":5,"presta":"x"},{"nombre":"r → y","de":6,"a":8,"presta":"y"}]}}
```

En la línea 7 se cambia `x`, y `r` se usa en la 8. ¿No choca? No, porque lo que se usa en la 8 es **otro préstamo**. El de `x` se acabó en la línea 5, y en la 6 `r` se fue a mirar a `y`.

El inspector no sigue variables: sigue **préstamos**.

### 4 · Todos los caminos

```rust
fn main() {
    let mut x = 5;
    let y = &x;
    let obras = false;
    if obras {
        x = 6;
    }
    println!("{x} {y}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/17-verificador-4.json","config":{"etiqueta":"E0506","idea":"Nunca se entra en el if: obras vale false. Pero eso es algo que se sabe en la obra, no en los planos.","titulo":"Por si acaso","vidas":[{"nombre":"x","de":2,"a":8},{"nombre":"y","de":3,"a":8,"presta":"x"}]}}
```

Es el mismo razonamiento de «por si llueve», en el capítulo 6. En los planos hay un `if`, así que hay **dos caminos**, y no se sabe por cuál se irá. Tienen que estar bien los dos.

Con los bucles pasa igual: se supone que pueden dar cualquier número de vueltas.

### 5 · Solo la fachada

Cuando una función llama a otra, el inspector **no mira dentro**. De la casa de al lado solo ve la fachada: su firma.

```rust
fn primero(v: &mut Vec<i32>) -> &i32 {
    v.push(0);
    &v[0]
}

fn main() {
    let mut v = vec![7];
    let p = primero(&mut v);
    let n = v.len();
    println!("{p} {n}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/17-verificador-5.json","config":{"etiqueta":"E0502","idea":"La función primero ya ha terminado, y aun así su obra sigue abierta. ¿Quién lo ha dicho?","titulo":"La firma manda","vidas":[{"nombre":"v","de":7,"a":10},{"nombre":"p","de":8,"a":10,"presta":"v"}]}}
```

Lo ha dicho la firma. Con sus tiempos de vida escritos es esta:

```text
fn primero<'a>(v: &'a mut Vec<i32>) -> &'a i32
```

«Lo que devuelvo forma parte de **la obra** que me has prestado.» Mientras se use `p`, la obra sigue abierta, y con una obra abierta no se puede ni contar los elementos.

¿Y por qué no mira dentro? Porque entonces, al retocar una línea del interior de `primero`, podrían dejar de compilar los programas de otras personas. La firma es **un contrato**, y solo si cambia el contrato hay que avisar.

### 6 · La grieta, resuelta

Con eso ya se entiende el programa del principio. `v[1]`, en un `Vec`, **es una llamada a una función**. Algo así:

```text
let a = elemento(&mut v, 0);
let b = elemento(&mut v, 1);
```

La fachada dice «préstame `v`», **entero**. El inspector no sabe qué hace con el 0 y con el 1.

En cambio, dos **campos** de un `struct` sí se ven en los planos, y se pueden prestar por separado:

```rust
struct Alumno {
    nombre: String,
    nota: i32,
}

fn main() {
    let mut ana = Alumno {
        nombre: String::from("Ana"),
        nota: 7,
    };
    let quien = &ana.nombre;
    let cuanto = &mut ana.nota;
    *cuanto += 1;
    println!("{quien} {}", ana.nota);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/17-verificador-6.json","config":{"etiqueta":"compila","idea":"Una visita en la habitación de al lado de la obra. En los planos se ve que hay un tabique.","titulo":"Dos habitaciones"}}
```

Pero en cuanto se hace lo mismo **con un método**, vuelve el problema:

```rust
struct Alumno {
    nombre: String,
    nota: i32,
}

impl Alumno {
    fn sube(&mut self) {
        self.nota += 1;
    }
}

fn main() {
    let mut ana = Alumno {
        nombre: String::from("Ana"),
        nota: 7,
    };
    let quien = &ana.nombre;
    ana.sube();
    println!("{quien} {}", ana.nota);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/17-verificador-7.json","config":{"etiqueta":"E0502","idea":"sube solo toca la nota. Pero su fachada dice &mut self: la alumna entera.","titulo":"El método se lo lleva todo"}}
```

### 7 · Cuando tienes razón

Si el inspector no sella y tú sabes que está bien, no se discute: **se le dibujan mejores planos**. Estas son las cinco salidas, de la más barata a la más cara:

| Salida | Cómo | Ejemplo |
|---|---|---|
| **Cambiar el orden** | Usar el préstamo antes de la obra | El apartado 2 |
| **Copiar el dato** | Si es pequeño, no hace falta prestarlo | `let primero = lista[0];` |
| **Quedarse con la posición** | Un número no es un préstamo | `let i = 0;`, y después `lista[i]` |
| **Prestar menos** | Dar el campo, y no el `struct` | `fn sube(nota: &mut i32)` |
| **Pedirlos a la vez** | Que los reparta una función que sepa | `split_at_mut`, `swap`, `iter_mut` |

La última resuelve la grieta. `split_at_mut(1)` parte la lista por la posición 1 y devuelve **los dos trozos a la vez**, con el tabique puesto:

```rust
fn main() {
    let mut v = vec![1, 2];
    let (a, b) = v.split_at_mut(1);
    a[0] += 10;
    b[0] += 20;
    println!("{v:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/17-verificador-8.json","config":{"etiqueta":"split_at_mut","idea":"Dos obras a la vez en la misma lista, cada una en su mitad.","titulo":"Con un tabique en medio"}}
```

¿Y cómo lo consigue ella, si las normas son iguales para todos? Con `unsafe`: alguien ha firmado que respondía de esa obra. Lo veremos en el capítulo 21.

:::{note} Antes de discutir con el inspector
Cuando salga un error de préstamos, busca la **tercera marca**: dónde se usa por última vez. Muchas veces basta con subir esa línea.
:::

::::{div}
:class: afondo
### 8 · Los planos de verdad

Los planos existen y se pueden leer. Antes de comprobar nada, el compilador traduce tu programa a otro más sencillo, el **MIR**, en el que cada línea hace una sola cosa. Esta función:

```text
fn cuenta() -> i32 {
    let mut x = 5;
    let y = &x;
    let z = *y;
    x = z + 1;
    x
}
```

se convierte en esta, un poco recortada:

```text
bb0: {
    _1 = const 5_i32;                                     // x = 5
    _2 = &_1;                                             // y = &x
    _3 = copy (*_2);                                      // z = *y
    _4 = copy _3;
    _5 = AddWithOverflow(copy _4, const 1_i32);           // z + 1
    assert(!move (_5.1: bool), …) -> [success: bb1, …];   // ¿se ha desbordado?
}

bb1: {
    _1 = move (_5.0: i32);                                // x = z + 1
    _0 = copy _1;                                         // lo que devuelve
    return;
}
```

Ya no hay `if`, ni `for`, ni `match`: solo **bloques** (`bb0`, `bb1`…) y flechas entre ellos. Con eso se hace las tres preguntas. Para saber si el préstamo `_2` está vivo en un punto, mira si **siguiendo las flechas** se llega a algún sitio que use `_2`. En `bb1` ya no, y por eso se puede cambiar `_1`.

Puedes ver el de cualquier programa con `rustc --emit=mir programa.rs`. De ahí ha sacado este libro, capítulo a capítulo, qué variable se mueve y adónde.

### 9 · Un permiso en dos tiempos

Con las reglas de este capítulo, esto no debería compilar:

```text
v.push(v.len());
```

`push` pide `v` para cambiarla, y antes de que acabe alguien la mira. Pero compila. El inspector tiene una excepción para las llamadas a métodos: la obra **se reserva** al principio y **no empieza** hasta que están listos todos los datos. Mientras tanto, se puede mirar.

### 10 · El inspector que viene

Este programa es correcto: si la clave está, devuelve su texto, y si no está, la añade.

```text
fn busca(m: &mut HashMap<i32, String>) -> &mut String {
    if let Some(s) = m.get_mut(&1) {
        return s;
    }
    m.insert(1, String::from("nuevo"));   // E0499
    m.get_mut(&1).unwrap()
}
```

No compila. Como `s` **sale** de la función, su préstamo tiene que durar hasta el final; y el inspector se lo apunta también al otro camino, el de que no estaba.

Lleva años siendo el ejemplo famoso, y tiene los días contados. El nuevo verificador se llama **Polonius**, entiende que por ese camino no hay ningún préstamo y acepta el programa. Desde agosto de 2026 está [activado en la versión nocturna](https://blog.rust-lang.org/2026/08/04/enabling-polonius-alpha-on-nightly) de Rust. En la 1.100, la de este libro, manda todavía el de siempre.

Lo que **no** cambiará son las tres preguntas. Ni la grieta: con Polonius, los dos elementos de un `Vec` siguen sin compilar.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| ¿Quién revisa los planos? | El compilador, siempre | Nadie | Nadie |
| Si hay una duda | No sella | Adelante | Adelante |
| Añadir a una lista mientras se mira un elemento | No compila | Compila, y puede pasar cualquier cosa | No hay peligro: el elemento no se mueve |
| Un programa **correcto**, ¿se puede rechazar? | Sí, a veces | No | No |
| Un programa **incorrecto**, ¿se puede colar? | Este tipo de errores, no | Sí | Se descubre al ejecutarlo |

Comprobado con Rust 1.100, GCC 13 y Python 3.13.
:::

## Conexiones

- **Matemáticas.** Una prueba médica puede fallar de dos maneras: con un **falso positivo**, si alarma a un sano, o con un **falso negativo**, si se le escapa un enfermo. El inspector nunca da un falso negativo y, a cambio, acepta dar algún falso positivo. ¿Y no podría acertar siempre? No. Está **demostrado** que ningún programa puede decidir, para todos los demás, si hacen o no una cosa al ejecutarse. Es un pariente del problema de la parada, de Turing.
- **Literatura.** *Neither a borrower nor a lender be*: ni pidas prestado ni prestes. Se lo aconseja a su hijo un personaje de *Hamlet* que se llama, claro, **Polonio**.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"lean","ruta":"/capitulos/nucleo","texto":"Otro inspector que lee sin ejecutar y no sella nada dudoso. Pero revisa demostraciones."},
{"libro":"c","ruta":"/capitulos/indefinido","texto":"Aquí se sella todo. Lo que pasa cuando la obra se cae."},
{"libro":"cpp","texto":"Tiene casi las mismas normas, escritas en un manual. Y ningún inspector."},
{"libro":"haskell","texto":"Si ningún dato cambia nunca, no hay obras. Y sin obras no hace falta inspector."}
]}
```

## La grieta

El inspector trabaja en tierra y se va a su casa. Cuando el programa despega, **no queda ni rastro de él**: no cuesta nada.

Pero ¿y todo lo demás? Este libro lleva dieciséis capítulos animándote a usar funciones pequeñas, genéricos, closures, iteradores, `Option`… Cada `map` es una llamada, y cada llamada es un marco. Un bucle de C escrito a mano, con sus índices, no lleva nada de eso.

¿Cuánto cuesta escribir bonito?

## Ejercicios

1. **Haz de inspector.** ¿De qué línea a qué línea vive cada préstamo? ¿Compila?

   ```text
   1  let mut s = String::from("sol");
   2  let a = &s;
   3  let b = &s;
   4  println!("{a}");
   5  println!("{b}");
   6  s.push('!');
   7  println!("{s}");
   ```

2. **¿Sella o no sella?**

   ```text
   (a)  let mut x = 1;  let r = &x;  let n = *r;  x = 2;  println!("{n} {x}");
   (b)  let mut x = 1;  let r = &mut x;  *r += 1;  println!("{x}");  *r += 1;
   (c)  let mut s = String::from("a");  let t = s.as_str();  s.push('b');  println!("{t}");
   (d)  let mut v = vec![1, 2];  for i in 0..v.len() { let n = v[i]; v.push(n); }
   ```

3. **Tres salidas.** Arregla el programa del apartado 1 de tres maneras distintas, de forma que al final la lista tenga el 5.

4. **Una firma que asusta.** Esta función no guarda nada de `ana`, y aun así el programa no compila. ¿Por qué? Arréglalo cambiando **solo la firma**.

   ```text
   fn premia(ana: &mut Alumno) -> &str {
       ana.nota += 1;
       "enhorabuena"
   }

   fn main() {
       let mut ana = Alumno { nombre: String::from("Ana"), nota: 7 };
       let m = premia(&mut ana);
       println!("{} {} {m}", ana.nombre, ana.nota);
   }
   ```

5. **Prestar menos.** Arregla el segundo programa del apartado 6 cambiando el método por una función que reciba solo lo que necesita.

6. **Sumar el primero.** Se quiere sumar el primer número de una lista a todos los demás, él incluido. ¿Por qué no compila? Arréglalo.

   ```text
   let mut v = vec![10, 2, 3];
   let p = &v[0];
   for x in v.iter_mut() {
       *x += p;
   }
   ```

::::{div}
:class: afondo
7. **Sin esperar a Polonius.** Reescribe `busca`, la del apartado 10, para que compile hoy. Pista: la API `entry` del capítulo 13.

8. **El inspector perfecto no existe.** La conjetura de Goldbach dice que todo número par mayor que 2 es la suma de dos primos. Desde 1742 nadie ha sabido demostrarla ni encontrar un par que no lo cumpla. Escribe `busca_fallo() -> bool`, que vaya probando los pares y devuelva `true` si encuentra uno que falla. Después úsala para escribir un programa tal que, si un inspector acertara **siempre**, habría resuelto la conjetura.
::::

## Solucionario

1. `a`, de la 2 a la 4; `b`, de la 3 a la 5. Los dos son para mirar, así que pueden coincidir, y en la línea 6 ya no queda ninguno. Compila, y escribe `sol`, `sol` y `sol!`.
2. (a) Sella: `n` es una copia, y el préstamo acaba en `*r`. Escribe `1 2`. (b) No (E0502): `println!` mira `x`, y la obra de `r` sigue abierta porque se usa después. (c) No (E0502): `t` es un préstamo de `s`. (d) Sella: `0..v.len()` son dos números, calculados al empezar, y `n` es una copia.
3. Por ejemplo, subiendo el `println!` antes del `push`; copiando el número, con `let primero = lista[0];`; o quedándose con la posición:

   ```text
   let mut lista = vec![7, 3];
   let i = 0;
   lista.push(5);
   println!("{}", lista[i]);
   ```

4. Entra un solo préstamo, así que Rust entiende que el que sale es de él: mientras se use `m`, `ana` está en obras (E0502). Pero `"enhorabuena"` está en el propio programa. La firma tiene que decirlo: `fn premia(ana: &mut Alumno) -> &'static str`. Escribe `Ana 8 enhorabuena`.
5. La función recibe solo la nota, y en los planos se ve que no es el nombre:

   ```text
   fn sube(nota: &mut i32) {
       *nota += 1;
   }
   ```

   Y se la llama con `sube(&mut ana.nota);`. Escribe `Ana 8`.
6. `p` está prestado para mirar mientras `iter_mut` lo cambia todo, incluido él (E0502). Y con razón: al sumarlo al primero, `p` pasaría a valer 20, y los demás se sumarían mal. Basta con copiarlo: `let p = v[0];`. La lista queda `[20, 12, 13]`.

::::{div}
:class: afondo
7. `entry` hace las dos cosas con un solo préstamo:

   ```text
   fn busca(m: &mut HashMap<i32, String>) -> &mut String {
       m.entry(1).or_insert_with(|| String::from("nuevo"))
   }
   ```

8. Este programa solo es incorrecto si `busca_fallo` devuelve `true` alguna vez. Para sellarlo con seguridad, o para rechazarlo con razón, habría que saber si la conjetura es cierta. El inspector de Rust ni lo intenta: ve dos caminos, uno choca, y lo rechaza (E0506).

   ```text
   fn es_primo(n: u64) -> bool {
       n > 1 && (2..n).all(|d| n % d != 0)
   }

   fn busca_fallo() -> bool {
       let mut n = 4;
       loop {
           if !(2..n).any(|p| es_primo(p) && es_primo(n - p)) {
               return true;
           }
           n += 2;
       }
   }

   fn main() {
       let mut x = 5;
       let y = &x;
       if busca_fallo() {
           x = 6;
       }
       println!("{y}");
   }
   ```
::::
