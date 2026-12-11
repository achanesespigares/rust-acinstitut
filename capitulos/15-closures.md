---
title: "Closures e iteradores"
subtitle: Dar una norma como quien da un número
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

En una feria hay un vigilante en la puerta de cada atracción. Todos hacen lo mismo: miran a quien llega y dicen «pasa» o «no pasa».

Lo que cambia es **la norma**. En la noria, los que lleguen a una marca pintada en la pared. En el tren, los menores de seis años. En los autos de choque, los que traigan ficha. No hace falta un vigilante especial para cada sitio: se contrata al de siempre y **se le da la norma**.

## La pregunta

En el capítulo anterior han quedado tres funciones que solo se diferencian en una línea. Esta es la primera:

```text
fn aprobadas(notas: &[i32]) -> Vec<i32> {
    let mut buenas = Vec::new();
    for n in notas {
        if *n >= 5 {          // ← en las otras dos: *n > 8, *n % 2 == 0
            buenas.push(*n);
        }
    }
    buenas
}
```

¿Se puede escribir una sola función y **darle la condición**, como quien le da un número?

## La idea

Sí. Una función también es un valor: se puede guardar en una variable y entregar a otra función.

Y para no tener que escribir una función entera cada vez, hay una forma corta, la **closure**: una función sin nombre.

```text
|n| n >= 5
```

Entre las barras, lo que se le da; detrás, lo que responde. Se lee «dado `n`, di si es 5 o más». Es la norma del vigilante.

## Construcción

### 1 · Entregar una función

:::{tip} Predice
Mira la línea 17: `aprueba` va sin paréntesis. ¿Se llama a `aprueba` en esa línea?
:::

```rust
fn filtra(notas: &[i32], vale: fn(i32) -> bool) -> Vec<i32> {
    let mut buenas = Vec::new();
    for n in notas {
        if vale(*n) {
            buenas.push(*n);
        }
    }
    buenas
}

fn aprueba(n: i32) -> bool {
    n >= 5
}

fn main() {
    let notas = [7, 3];
    let buenas = filtra(&notas, aprueba);
    println!("{buenas:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-1.json","config":{"etiqueta":"fn(i32) -> bool","idea":"filtra recibe una función en la variable vale, y la llama cuando la necesita.","titulo":"El vigilante y su norma"}}
```

No. Sin paréntesis, `aprueba` es **la función misma**, la norma escrita en un papel. Quien la llama es `filtra`, una vez por cada nota.

El tipo de `vale` es `fn(i32) -> bool`: cualquier función que reciba un `i32` y responda sí o no. Por eso `filtra` sirve también para las altas y para las pares.

### 2 · La marca de la pared

Con una closure, la norma se escribe donde hace falta. Y puede hacer algo que una función normal no puede: **usar lo que tiene alrededor**.

```rust
fn main() {
    let corte = 5;
    let aprueba = |n| n >= corte;
    let a = aprueba(7);
    let b = aprueba(3);
    println!("{a} {b}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-2.json","config":{"etiqueta":"closure","idea":"A la closure le dan n. Pero corte no se lo da nadie: lo ha cogido de main.","titulo":"Una norma que mira la marca de la pared"}}
```

En la línea 3 no se compara nada. Solo se escribe la norma.

La norma dice «hasta esa marca», y la marca, `corte`, no viene con `n`: está en la pared. Se dice que la closure **captura** `corte`. Fíjate en que `aprueba` lleva dentro un préstamo: sabe **dónde está** la marca.

### 3 · Todo junto

```rust
fn filtra(notas: &[i32], vale: impl Fn(i32) -> bool) -> Vec<i32> {
    let mut buenas = Vec::new();
    for n in notas {
        if vale(*n) {
            buenas.push(*n);
        }
    }
    buenas
}

fn main() {
    let notas = [7, 3];
    let corte = 5;
    let buenas = filtra(&notas, |n| n >= corte);
    println!("{buenas:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-3.json","config":{"etiqueta":"impl Fn","idea":"La norma se escribe en la propia llamada. Mira cómo vuelve a ella en cada nota.","titulo":"Una sola función para todas las normas"}}
```

El tipo de `vale` ha cambiado a `impl Fn(i32) -> bool`. `Fn` es un **trait**, un carné como los del capítulo 14: «se le puede llamar como a una función». Hace falta porque una closure, con lo que captura, ya no es una simple función.

Las tres del principio ya son una:

```text
filtra(&notas, |n| n >= 5)
filtra(&notas, |n| n > 8)
filtra(&notas, |n| n % 2 == 0)
```

### 4 · La marca no se toca

:::{tip} Predice
La norma dice «hasta la marca». En la línea 4, alguien repinta la marca más arriba. ¿Qué pasará?
:::

```rust
fn main() {
    let mut corte = 5;
    let aprueba = |n| n >= corte;
    corte = 6;
    println!("{corte}");
    println!("{}", aprueba(5));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-4.json","config":{"etiqueta":"E0506","idea":"La closure tiene prestada la marca. Mientras se vaya a usar, nadie la cambia.","titulo":"Prohibido repintar la pared"}}
```

Es la regla del capítulo 7: lo que está prestado para mirar no se cambia. Capturar es **pedir prestado**, aunque no se vea ningún `&`.

Si de verdad quieres otra marca, escribe otra norma después de cambiarla.

### 5 · Visita, obra o mudanza

Una closure coge lo de alrededor de tres maneras. Son las de siempre: mirar, cambiar y quedárselo. El compilador elige la más suave que le sirva.

Para **cambiar**, hay que declararla con `mut`:

```rust
fn main() {
    let mut total = 0;
    let mut suma = |n| total += n;
    suma(7);
    suma(3);
    println!("{total}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-5.json","config":{"etiqueta":"FnMut","idea":"El vigilante lleva la cuenta en una pizarra que está fuera.","titulo":"Una norma que apunta"}}
```

Y si la norma tiene que irse lejos, donde no se vea la pared, se lleva la marca consigo. Se pide con **`move`**:

```rust
fn main() {
    let nombre = String::from("Ana");
    let saluda = move || println!("Hola, {nombre}");
    saluda();
    saluda();
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-6.json","config":{"etiqueta":"move","idea":"El texto ya no es de main: se lo ha llevado la closure. Mira quién es el dueño del bloque.","titulo":"Se lleva lo que necesita"}}
```

Las barras vacías, `||`, son una closure a la que no se le da nada. Se usará mucho en el capítulo 19: un hilo se va por su cuenta y tiene que llevarse lo suyo.

Según lo que haga con lo capturado, una closure tiene un carné u otro:

| Carné | Qué hace con lo de fuera | ¿Cuántas veces se puede llamar? |
|---|---|---|
| `Fn` | Mirarlo | Las que quieras |
| `FnMut` | Cambiarlo | Las que quieras, si nadie más lo está mirando |
| `FnOnce` | Gastarlo: entregarlo a otro | Una |

### 6 · La fila

La otra mitad del capítulo es la gente que espera. Un **iterador** es una fila, y con una fila solo se hace una cosa: decir «**¡el siguiente!**».

```rust
fn main() {
    let notas = [7, 3];
    let mut fila = notas.iter();
    let a = fila.next();
    let b = fila.next();
    let c = fila.next();
    println!("{a:?} {b:?} {c:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-7.json","config":{"etiqueta":"next","idea":"Cada vez que se pide, la fila entrega uno. ¿Y cuando no queda nadie?","titulo":"¡El siguiente!"}}
```

`next` devuelve un `Option`, el paquete del capítulo 12: `Some` con el siguiente, o `None` si ya no queda nadie.

Y ahora se puede decir qué es un `for`: **llamar a `next` hasta que salga `None`**. Todo lo que tenga el carné `Iterator`, es decir, todo lo que sepa decir `next`, se puede recorrer con un `for`.

Los tres bucles del capítulo 13 son tres filas distintas:

| El bucle | Es lo mismo que | La fila entrega |
|---|---|---|
| `for n in &notas` | `for n in notas.iter()` | préstamos para mirar |
| `for n in &mut notas` | `for n in notas.iter_mut()` | préstamos para cambiar |
| `for n in notas` | `for n in notas.into_iter()` | los propios datos |

### 7 · Vigilantes en la fila

A lo largo de la fila se ponen puestos, y a cada uno se le da una norma:

- **`map`** cambia a cada uno por otra cosa, como quien sella un pase.
- **`filter`** decide quién sigue, como el vigilante.
- **`collect`** está al final: los recoge a todos en un `Vec`.

Este profesor sube un punto a todos y se queda con los aprobados:

:::{tip} Predice
El punto se suma en la línea 4. ¿Cuándo: al pasar por ella o más tarde?
:::

```rust
fn main() {
    let notas = [7, 2, 4];
    let fila = notas.iter();
    let subidas = fila.map(|n| n + 1);
    let buenas = subidas.filter(|n| *n >= 5);
    println!("Todavía nada");
    let lista: Vec<i32> = buenas.collect();
    println!("{lista:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-8.json","config":{"etiqueta":"map · filter · collect","idea":"Los puestos se montan en las líneas 4 y 5. Mira cuándo empiezan a trabajar.","titulo":"Nadie se mueve hasta que se llama"}}
```

Más tarde, cuando el programa llega a la 7. Las líneas 4 y 5 solo **montan los puestos**; no pasa nadie. Quien llama es `collect`, y entonces sí: pide uno, que recorre la fila entera, y luego pide otro. Se dice que los iteradores son **perezosos**.

Eso tiene dos ventajas. No se guarda ninguna lista intermedia, y si al final solo hacen falta tres, no se trabaja para el resto.

En la práctica no se pone nombre a cada puesto. Se encadenan, uno por línea:

```text
let lista: Vec<i32> = notas
    .iter()
    .map(|n| n + 1)
    .filter(|n| *n >= 5)
    .collect();
```

Y se lee de arriba abajo, como una receta: de las notas, suma uno, quédate con las de cinco o más y júntalas.

:::{note} ¿Por qué `*n` en `filter`?
`filter` solo **enseña** cada dato a la norma, prestado, porque si pasa tiene que seguir en la fila. `map` se lo entrega.
:::

Si se te olvida el final, el compilador te avisa de que no has hecho nada: `unused Map that must be used`.

### 8 · Al final de la fila

`collect` no es la única manera de llamar. Con `let notas = [7, 2, 4];`:

| Al final | Qué hace | Da |
|---|---|---|
| `notas.iter().sum::<i32>()` | Suma | `13` |
| `notas.iter().count()` | Cuenta | `3` |
| `notas.iter().max()` | El mayor; un `Option`, por si no hay nadie | `Some(7)` |
| `notas.iter().any(\|n\| *n < 5)` | ¿Alguno cumple? | `true` |
| `notas.iter().all(\|n\| *n < 5)` | ¿Todos? | `false` |
| `notas.iter().position(\|n\| *n == 4)` | ¿Dónde está? | `Some(2)` |

Y hay más puestos para el medio:

| En medio | Qué hace | La fila entrega |
|---|---|---|
| `.enumerate()` | Reparte números | `(0, 7)`, `(1, 2)`, `(2, 4)` |
| `.zip(otra)` | Junta dos filas, como una cremallera | Parejas |
| `.rev()` | Al revés | `4`, `2`, `7` |
| `.take(2)` | Solo los primeros | `7`, `2` |

### 9 · Closures en todas partes

Muchas funciones que ya conoces admiten una norma. Un `Option`, por ejemplo, se puede usar **sin abrir el paquete**:

```text
let doble = Some(4).map(|n| n * 2);       // Some(8)
let nada: Option<i32> = None;
let doble = nada.map(|n| n * 2);          // None: no había nada que doblar
```

`map` abre, aplica la norma y vuelve a cerrar; si estaba vacío, lo deja como está. Cuando la propia norma puede fallar, se usa `and_then`.

Y para ordenar, la norma dice **por qué** se ordena:

```text
let mut nombres = ["Marta", "Ana", "Enric"];
nombres.sort_by_key(|n| n.len());         // ["Ana", "Marta", "Enric"]
```

::::{div}
:class: afondo
### 10 · Una closure por dentro

¿Qué es una closure en la memoria? Un **`struct`** con lo que captura. Ni más ni menos.

```rust
fn suma_un(cuanto: i32) -> impl Fn(i32) -> i32 {
    move |n| n + cuanto
}

fn main() {
    let mas_dos = suma_un(2);
    let mas_diez = suma_un(10);
    let a = mas_dos(1);
    let b = mas_diez(1);
    println!("{a} {b}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-9.json","config":{"etiqueta":"impl Fn","idea":"Una función que fabrica funciones. Cada una recuerda su número.","titulo":"La fábrica de sumadores"}}
```

`mas_dos` y `mas_diez` ocupan 4 bytes cada una: el `i32` que se han llevado. El código es el mismo para las dos, y no está dentro. Una closure que no captura nada ocupa **0 bytes**.

El `move` es obligatorio. Sin él, la closure tendría prestado `cuanto`, que desaparece al terminar `suma_un` (E0373).

### 11 · Una fila inventada

Para que algo tuyo se recorra con un `for` basta con darle el carné `Iterator`, que solo pide una cosa: saber decir `next`.

```rust
struct Cuenta {
    n: u32,
}

impl Iterator for Cuenta {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.n == 0 {
            None
        } else {
            self.n -= 1;
            Some(self.n + 1)
        }
    }
}

fn main() {
    let mut cuenta = Cuenta { n: 2 };
    let a = cuenta.next();
    let b = cuenta.next();
    let c = cuenta.next();
    println!("{a:?} {b:?} {c:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-10.json","config":{"etiqueta":"impl Iterator","idea":"Una fila que no guarda a nadie: cada dato se calcula cuando se pide.","titulo":"La cuenta atrás"}}
```

`type Item` dice qué entrega la fila. Y por escribir `next` te regalan todo lo demás: `Cuenta { n: 5 }.map(…)`, `.filter(…)`, `.sum()`. Son los métodos de serie del trait.

Como los datos no están guardados en ningún sitio, la fila puede ser **infinita**. `(1..)` son todos los números desde el 1, y `(1..).take(3)` es perfectamente razonable.

### 12 · La madre de todas

`sum`, `count`, `max`, `any` y `all` son casos particulares de **`fold`**, «plegar»: se empieza con un valor y se va combinando con cada uno.

```text
notas.iter().fold(0, |total, n| total + n)     // la suma
notas.iter().fold(0, |total, _| total + 1)     // la cuenta
```

Y el precio de todo esto, comparado con un `for` escrito a mano, es **ninguno**: el compilador deshace los puestos y los funde en un solo bucle. Lo comprobaremos en el capítulo 18.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Función sin nombre | `\|n\| n >= corte` | No hay | `lambda n: n >= corte` |
| Entregar una función | `impl Fn(i32) -> bool` | Un puntero a función, sin nada capturado | Cualquiera |
| Cambiar `corte` después de capturarlo | No compila | — | La norma cambia sin avisar |
| Filtrar y transformar | `.map(…).filter(…).collect()` | Un `for` con un `if` | `[n + 1 for n in notas if n + 1 >= 5]` |
| «El siguiente», y ya no quedan | `None` | Lo que decidas tú | La excepción `StopIteration` |

Comprobado con Rust 1.100, GCC 13 y Python 3.13.
:::

## Conexiones

- **Matemáticas.** $\{\,n + 1 \mid n \in A\,\}$ es un `map`, y $\{\,n \in A \mid n \ge 5\,\}$, un `filter`. El sumatorio $\sum_{n \in A} n^2$ es `.map(|n| n * n).sum()`: la letra que va debajo de la $\Sigma$ es la que va entre las barras.
- **Funciones de funciones.** La derivada recibe una función y devuelve otra, exactamente igual que `suma_un` recibe un número y devuelve una función. En Matemáticas a eso se le llama operador.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"python","ruta":"/capitulos/funciones-valores","texto":"Allí las funciones también se guardan en variables. Compara: ¿qué pasa si cambias lo que una `lambda` ha capturado?"},
{"libro":"python","ruta":"/capitulos/comprensiones","texto":"Un `map` y un `filter` escritos como se escriben los conjuntos en Matemáticas."},
{"libro":"c","ruta":"/capitulos/qsort","texto":"También se entrega una función a otra. Pero sin llevarse nada de alrededor."},
{"libro":"r","ruta":"/capitulos/programacion-funcional","texto":"El libro de R dedica un capítulo entero a las funciones que reciben funciones."},
{"libro":"haskell","ruta":"/capitulos/pereza","texto":"El lenguaje perezoso por excelencia: allí no trabaja nadie hasta que lo llaman, en ninguna parte."}
]}
```

## La grieta

Con las normas escritas aparte, apetece guardarlas en una lista:

```text
let normas = vec![|n: i32| n >= 5, |n: i32| n % 2 == 0];
let cosas = vec![|n: i32| n >= corte, |n: i32| n % paso == 0];
```

La primera línea compila: como no capturan nada, se las puede tratar como simples funciones. La segunda, no (E0308). Cada closure que captura es de **un tipo distinto**, aunque hagan lo mismo, y cada una puede tener su tamaño. En un `Vec`, todas las casillas miden igual.

Es el mismo muro del capítulo 11, cuando la lista se contenía a sí misma y no había forma de saber cuánto ocupaba. ¿Dónde se guarda **algo que no se sabe cuánto mide**?

## Ejercicios

1. **Escribe la norma.** Con una closure: (a) que diga si un número es múltiplo de 3; (b) que dé el cuadrado de un número; (c) que, dados dos números, dé el mayor.

2. **¿Qué escribe?**

   ```text
   let v = [1, 2, 3, 4];
   let x: Vec<i32> = v.iter().map(|n| n * n).filter(|n| *n > 3).collect();
   println!("{x:?}");
   ```

3. **Sin bucles.** Con `let precios = [12, 30, 8, 25];`, calcula en una línea cada cosa: (a) cuánto suman; (b) cuántos pasan de 10; (c) la suma de los que pasan de 10; (d) una lista con todos al doble.

4. **¿Compila?**

   ```text
   (a)  let x = 3;  let f = |n| n + x;  println!("{} {}", f(1), x);
   (b)  let f = |n| n + 1;  println!("{} {}", f(1), f(2.5));
   (c)  let s = String::from("a");  let f = move || s.len();  println!("{} {s}", f());
   (d)  let mut c = 0;  let f = || c += 1;  f();
   ```

5. **¿Cuántas veces?** ¿Cuántas veces se llama a cada closure?

   ```text
   let v = [5, 1, 8, 2, 9];
   let x: Vec<i32> = v.iter().map(|n| n + 1).filter(|n| *n > 5).take(2).collect();
   ```

6. **Parejas.** Con `let nombres = ["Ana", "Luis"];` y `let notas = [9, 6];`, escribe `Ana: 9` y `Luis: 6` con un solo `for` y `zip`.

::::{div}
:class: afondo
7. **Fibonacci.** Escribe un iterador infinito, `struct Fib { a: u64, b: u64 }`, que entregue 1, 1, 2, 3, 5, 8… Después, en una línea, suma los pares que no pasen de cuatro millones. Pista: `take_while`.

8. **Componer.** Escribe `compone(f, g)`, que reciba dos funciones de `f64` en `f64` y devuelva $g \circ f$. ¿Qué es `compone(f, g)(3.0)` si $f(x) = x + 1$ y $g(x) = x^2$? ¿Y `compone(g, f)(3.0)`?
::::

## Solucionario

1. (a) `|n| n % 3 == 0`. (b) `|n| n * n`. (c) `|a, b| if a > b { a } else { b }`.
2. `[4, 9, 16]`. Los cuadrados son 1, 4, 9 y 16, y pasan los mayores que 3.
3. (a) `precios.iter().sum::<i32>()`, 75. (b) `precios.iter().filter(|p| **p > 10).count()`, 3. (c) `precios.iter().filter(|p| **p > 10).sum::<i32>()`, 67. (d) `precios.iter().map(|p| p * 2).collect::<Vec<i32>>()`, `[24, 60, 16, 50]`.

   Aquí van dos asteriscos porque `iter` ya entrega préstamos, y `filter` los presta otra vez.
4. (a) Sí: escribe `4 3`. La closure solo mira `x`. (b) No (E0308): aunque no se escriba, `n` tiene **un** tipo, el de la primera llamada. (c) No (E0382): la closure se ha llevado `s`. (d) No (E0596): la closure cambia `c`, así que hay que declararla con `let mut f`.
5. La de `map`, 3 veces, y la de `filter`, 3. Pasan el 5 (que da 6) y el 8 (que da 9); entre los dos, el 1, que no pasa. Con dos ya hay bastante, y al 2 y al 9 no los llama nadie.
6. La cremallera:

   ```text
   for (nombre, nota) in nombres.iter().zip(notas) {
       println!("{nombre}: {nota}");
   }
   ```

::::{div}
:class: afondo
7. La suma es 4613732:

   ```text
   struct Fib {
       a: u64,
       b: u64,
   }

   impl Iterator for Fib {
       type Item = u64;

       fn next(&mut self) -> Option<u64> {
           let sale = self.a;
           self.a = self.b;
           self.b += sale;
           Some(sale)
       }
   }

   fn main() {
       let fib = Fib { a: 1, b: 1 };
       let suma: u64 = fib.take_while(|n| *n <= 4_000_000).filter(|n| n % 2 == 0).sum();
       println!("{suma}");
   }
   ```

8. `compone(f, g)(3.0)` es 16, $(3 + 1)^2$, y `compone(g, f)(3.0)` es 10, $3^2 + 1$. Componer no es conmutativo.

   ```text
   fn compone(f: impl Fn(f64) -> f64, g: impl Fn(f64) -> f64) -> impl Fn(f64) -> f64 {
       move |x| g(f(x))
   }

   fn main() {
       let f = |x| x + 1.0;
       let g = |x| x * x;
       println!("{} {}", compone(f, g)(3.0), compone(g, f)(3.0));
   }
   ```
::::
