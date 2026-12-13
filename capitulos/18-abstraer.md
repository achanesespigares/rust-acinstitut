---
title: "Abstraer sin pagar"
subtitle: El libro de recetas y la hoja de la nevera
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

En un buen libro de recetas no se repite nada. La de la lasaña dice «prepara una bechamel (página 40)». La página 40 dice «tuesta la harina (página 12)». Es una maravilla de leer, y si algún día mejoras la bechamel, la corriges una sola vez.

Pero cocinar con él es un suplicio. Página 40, página 12, vuelta a la 40… y con los dedos llenos de mantequilla.

Por eso un buen cocinero **no cocina con el libro**. La noche antes lo lee entero y se escribe **una hoja**: todo seguido, sin un solo «véase», con las cuentas hechas. La pega en la nevera. Y al día siguiente, en la cocina, solo existe la hoja.

## La pregunta

El capítulo anterior acababa con una sospecha. Este libro te anima a usar funciones pequeñas, genéricos, closures, iteradores… ¿Cuánto cuesta escribir bonito? ¿Va más lento esto

```text
v.iter().copied().take_while(|n| *n >= 0).sum()
```

que un bucle escrito a mano, con sus índices, como en C?

## La idea

No. El compilador es ese cocinero. Tu programa es el libro, y por la noche, **en tierra**, él se escribe la hoja: copia cada receta donde hace falta, hace las cuentas que se pueden hacer y tacha lo que sobra.

El procesador no ve nunca tus funciones, ni tus closures, ni tus iteradores. Solo ve la hoja.

> **El libro es para ti. La hoja, para el procesador.**

## Construcción

### 1 · Cocinar con el libro abierto

```rust
fn doble(n: i32) -> i32 {
    n * 2
}

fn main() {
    let x = doble(doble(5)) + 1;
    println!("{x}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/18-abstraer-1.json","config":{"etiqueta":"sin optimizar","idea":"Cada llamada, un viaje a otra página: abrir una libreta, hacer una cuenta y volver.","titulo":"Dos viajes para multiplicar por cuatro"}}
```

Así ha trabajado Rust en todo el libro: cada llamada abre su marco. Es que se lo pedíamos con prisa. `rustc` a secas no prepara ninguna hoja: traduce y sale corriendo, que es lo cómodo mientras pruebas.

Para que se tome la noche entera hay que decírselo: `rustc -O` o, con Cargo, `cargo build --release`.

### 2 · La noche antes

Desde aquí, los visualizadores son distintos. No recorren el programa: enseñan **la hoja**, las instrucciones que de verdad ejecuta el procesador. No hace falta entenderlas. Se trata de **contarlas y compararlas**, y en gris tienes lo que hace cada una.

Solo una palabra nueva: los nombres cortos, como `eax` o `rdi`, son **registros**, los pocos huecos que el procesador tiene a mano. Los datos de una función llegan en ellos, y el resultado sale en uno.

:::{tip} Predice
La función `bonita` llama dos veces a `doble`. Cuando rustc se toma su tiempo, ¿cuántas llamadas quedarán?
:::

```rust
fn doble(n: i32) -> i32 {
    n * 2
}

pub fn bonita(n: i32) -> i32 {
    doble(doble(n)) + 1
}

pub fn a_mano(n: i32) -> i32 {
    4 * n + 1
}
```

```{anywidget} ../widgets/ensamblador.mjs
{"archivo":"datos/ensamblador/18-abstraer-2.json","config":{"etiqueta":"en línea","titulo":"Copiar la página","idea":"La misma función con prisa y con calma. Y al lado, la que escribiría un maniático.","antes":"¿Cuántas veces se llamará a <code>doble</code> en cada una?","fichas":[{"fn":"bonita","nivel":"0","rotulo":"Bonita, con prisa"},{"fn":"bonita","nivel":"O","rotulo":"Bonita, con calma"},{"fn":"a_mano","nivel":"O","rotulo":"A mano"}],"despues":"Con prisa, dos llamadas (<code>call</code>). Con calma, ninguna","notas":[["Guarda sitio en la pila: empieza el marco","Primer viaje a <code>doble</code>","El resultado del primer viaje es el dato del segundo","Segundo viaje a <code>doble</code>","Suma el 1","Lo guarda en el marco","Toma nota de si la suma se ha desbordado","Si se ha desbordado, al pánico: la 12","Recupera el resultado","Recoge el marco","Vuelve a quien la llamó","Solo se llega aquí si se ha desbordado: prepara el aviso","Y el pánico"],["Todo en una sola cuenta: <code>eax = 4 · n + 1</code>. El dato llega en <code>rdi</code> y el resultado sale en <code>eax</code>","Vuelve a quien la llamó"]]}}
```

Ninguna. El compilador ha copiado `doble` donde hacía falta, ha visto que el doble del doble es el cuádruple y lo ha dejado en **una sola cuenta**. Copiar una función en lugar de llamarla se dice ponerla **en línea** (*inline*).

`bonita` y `a_mano` han quedado tan iguales que rustc no guarda dos hojas: guarda una, con dos nombres.

### 3 · Un bucle contra una cadena

Ahora, el combate de verdad. Hay que sumar los puntos de una lista hasta el primer número negativo. A un lado, un bucle como los de C. Al otro, tres métodos y un closure.

:::{tip} Predice
¿Cuántas instrucciones **de más** tendrá la bonita en cada vuelta?
:::

```rust
pub fn a_mano(v: &[i32]) -> i32 {
    let mut total = 0;
    let mut i = 0;
    while i < v.len() {
        if v[i] < 0 {
            break;
        }
        total += v[i];
        i += 1;
    }
    total
}

pub fn bonita(v: &[i32]) -> i32 {
    v.iter()
        .copied()
        .take_while(|n| *n >= 0)
        .sum()
}
```

```{anywidget} ../widgets/ensamblador.mjs
{"archivo":"datos/ensamblador/18-abstraer-3.json","config":{"etiqueta":"iteradores","titulo":"El combate","idea":"La lista llega en dos registros: rdi, dónde empieza, y rsi, cuántos números tiene.","antes":"¿Cuál tendrá más instrucciones? ¿Y cuántas más?","fichas":[{"fn":"a_mano","rotulo":"A mano, como en C"},{"fn":"bonita","rotulo":"Bonita"}],"despues":"La barra dorada es el bucle: ocho instrucciones por vuelta a mano, siete la bonita. <b>Gana la bonita</b>","notas":[["Mira si la lista está vacía","Si lo está, salta al final: la 14","El total (<code>edx</code>) empieza en 0","El índice (<code>rcx</code>) empieza en 0. Es la <code>i</code>","<b>Aquí empieza la vuelta.</b> Lee <code>v[i]</code>. Cada número ocupa 4 casas, y por eso multiplica por 4","Mira cómo es el número","Si es negativo, se acabó: a la 16","Le suma el total","<code>i += 1</code>","Guarda el total en su sitio","Compara el índice con el número de elementos","Si quedan, otra vuelta: a la 5","Vuelve, con el total en <code>eax</code>","La lista estaba vacía: el total es 0","Vuelve","Salió por un negativo: coloca el total donde debe salir","Vuelve"],["Mira si la lista está vacía","Si lo está, salta al final: la 14","Multiplica <code>rsi</code> por 4. Ya no cuenta números, sino casas","El total (<code>eax</code>) empieza en 0","La posición (<code>rcx</code>) empieza en 0","<b>Aquí empieza la vuelta.</b> Lee un número de la lista","Mira cómo es: este es el closure, <code>|n| *n &gt;= 0</code>, o lo que queda de él","Si es negativo, se acabó: este es el <code>take_while</code>","Lo suma al total: este es el <code>sum</code>","Avanza 4 casas, hasta el número siguiente: este es el <code>iter</code>","Compara la posición con el final","Si quedan números, otra vuelta: a la 6","Vuelve, con el total en <code>eax</code>","La lista estaba vacía: el total es 0","Vuelve"]]}}
```

Ninguna de más: tiene **una de menos**. Búscale el closure, el `take_while` o el iterador. No están. Era una llamada dentro de otra, dentro de otra, y todas se han copiado en el sitio hasta formar un bucle, el mismo que se escribiría con un `for`.

¿Y por qué ha ganado? Porque la bonita **dice lo que quiere**, recorrer la lista, y el cocinero elige cómo. La escrita a mano le da los pasos hechos, con un índice que hay que ir llevando.

Eso sí: ganar por una instrucción no quiere decir llegar antes. En el capítulo 25 las cronometramos, y ya verás.

A esto se le llama **abstracción sin coste** (*zero-cost abstraction*). Lo que no quiere decir que todo sea gratis: quiere decir que, a mano, no lo harías mejor.

### 4 · Cuentas que se hacen de noche

Si en la receta ya están todos los datos, no hay nada que cocinar mañana.

:::{tip} Predice
La función `cien` suma los números del 1 al 100. ¿Cuántas vueltas dará el bucle? ¿Y el de `hasta`, que suma los números menores que `n`?
:::

```rust
pub fn cien() -> u32 {
    (1..=100).sum()
}

pub fn hasta(n: u32) -> u32 {
    (0..n).sum()
}
```

```{anywidget} ../widgets/ensamblador.mjs
{"archivo":"datos/ensamblador/18-abstraer-4.json","config":{"etiqueta":"constantes","titulo":"Una suma sin sumar","idea":"La de la izquierda lo tiene todo para hacerse hoy. A la de la derecha le falta un dato, n, que no llegará hasta mañana.","antes":"¿Dónde habrá un bucle?","fichas":[{"fn":"cien","rotulo":"Del 1 al 100"},{"fn":"hasta","rotulo":"Los menores que n"}],"despues":"En ninguna de las dos hay barra dorada: <b>no hay ningún bucle</b>","notas":[["El resultado, escrito ya en la hoja. La suma se hizo en tierra","Vuelve"],["Mira si <code>n</code> es 0","Si lo es, no hay nada que sumar: a la 10","<code>eax = n − 1</code>","<code>ecx = n − 2</code>","<code>rcx = (n − 1) · (n − 2)</code>","Lo divide entre 2, corriendo los bits un sitio","Le suma <code>n</code>","Le resta 1. En total, <code>(n − 1)(n − 2)/2 + n − 1</code>, que es lo mismo que <code>n(n − 1)/2</code>","Vuelve","Aquí solo se llega si <code>n</code> era 0: el resultado es 0","Vuelve"]]}}
```

Ninguna. La de `cien` ya está hecha: 5050. Y la de `hasta` no puede estarlo, porque falta `n`; pero tampoco da vueltas. Síguela instrucción a instrucción: multiplica dos números, divide entre dos y suma. **Es una fórmula.**

Se cuenta que, de niño, Gauss dejó pasmado a su maestro sumando del 1 al 100 de un vistazo: en lugar de ir uno a uno, emparejó los números y multiplicó. Tu compilador hace lo mismo, y sin que se lo pidas.

### 5 · Una hoja por plato

¿Y un genérico? En el libro hay una sola receta, «empanada de *lo que quieras*». Pero en la hoja no puede poner «lo que quieras».

```rust
fn mayor<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

pub fn enteros(a: i32, b: i32) -> i32 {
    mayor(a, b)
}

pub fn decimales(a: f64, b: f64) -> f64 {
    mayor(a, b)
}
```

```{anywidget} ../widgets/ensamblador.mjs
{"archivo":"datos/ensamblador/18-abstraer-5.json","config":{"etiqueta":"genéricos","titulo":"La misma receta, dos hojas","idea":"Las dos llaman a la misma función, mayor. ¿Se parecerán?","antes":"¿Tendrán las mismas instrucciones?","fichas":[{"fn":"enteros","rotulo":"Con i32"},{"fn":"decimales","rotulo":"Con f64"}],"despues":"No se parecen en nada. Cada una es la mejor para su tipo","notas":[["Copia <code>b</code> en el registro de salida, por si acaso","Compara <code>a</code> con <code>b</code>","Si <code>a</code> es mayor, la copia encima","Vuelve"],["El mayor de los dos, de una vez. Los decimales tienen sus propios registros, los <code>xmm</code>","Vuelve"]]}}
```

El cocinero escribe **una hoja para cada tipo** que uses. Es la monomorfización del capítulo 14. Y gana algo más que no llamar a nadie: cada hoja aprovecha lo suyo. El procesador tiene una instrucción que da directamente el mayor de dos decimales, y ahí está, `maxsd`.

### 6 · Lo que no se sabe hasta la cena

Con `&dyn Figura`, la receta dice «la salsa que pida el cliente». Esta noche no se puede copiar ninguna, porque **no se sabe cuál**.

```rust
pub trait Figura {
    fn area(&self) -> f64;
}

pub struct Cuadrado(f64);

impl Figura for Cuadrado {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

pub fn conocida(f: &Cuadrado) -> f64 {
    f.area()
}

pub fn cualquiera(f: &dyn Figura) -> f64 {
    f.area()
}
```

```{anywidget} ../widgets/ensamblador.mjs
{"archivo":"datos/ensamblador/18-abstraer-6.json","config":{"etiqueta":"dyn","titulo":"La salsa que pida el cliente","idea":"Una sabe que es un cuadrado. La otra solo sabe que es una figura.","antes":"Cuidado con esta: ¿cuál tendrá menos instrucciones?","fichas":[{"fn":"conocida","rotulo":"Un cuadrado"},{"fn":"cualquiera","rotulo":"La figura que sea"}],"despues":"La de <code>dyn</code> tiene menos, sí. Pero no hace la cuenta: <b>se va a otra página</b>","notas":[["Lee el lado del cuadrado. Es el cuerpo de <code>area</code>, copiado aquí","Lo multiplica por sí mismo","Vuelve, con el área en <code>xmm0</code>"],["Busca en la tabla del trait (capítulo 14) la dirección de <code>area</code> y se va allí. Quién sabe a qué función"]]}}
```

Tres contra una, y aun así pierde la de una: ese `jmp` es «ve a mirar la página». Aquí sí se paga. Es muy poco, un salto. Pero detrás va lo importante: lo que no se puede copiar **tampoco se puede simplificar**.

### 7 · El último vigilante

Otra cosa que no se sabe hasta mañana: si el índice cabe en la lista.

```rust
pub fn corchetes(v: &[i32], i: usize) -> i32 {
    v[i]
}

pub fn con_get(v: &[i32], i: usize) -> Option<&i32> {
    v.get(i)
}
```

```{anywidget} ../widgets/ensamblador.mjs
{"archivo":"datos/ensamblador/18-abstraer-7.json","config":{"etiqueta":"índices","titulo":"¿Cabe o no cabe?","idea":"rdi, dónde empieza la lista; rsi, cuántos números tiene; rdx, el índice.","antes":"¿Cuánto costará comprobar el índice?","fichas":[{"fn":"corchetes","rotulo":"Con corchetes"},{"fn":"con_get","rotulo":"Con get"}],"despues":"Comprobar el índice son dos instrucciones: comparar y saltar. El resto de <code>corchetes</code>, del 5 en adelante, es el pánico, y solo se ejecuta si te pasas","notas":[["Compara el índice con el número de elementos","Si no cabe, al pánico: la 5","Cabe: lee el número","Vuelve","Solo se llega aquí si no cabe. Prepara el aviso","Busca en qué línea del programa ha pasado","Le pasa al pánico el índice…","…y la línea. El número de elementos ya estaba en <code>rsi</code>","Y el pánico"],["De entrada, un 0: el <code>None</code>","Compara el índice con el número de elementos","Calcula la dirección del elemento, sin leerla: el <code>Some</code>","Si el índice cabe, cambia el 0 por la dirección. Ni siquiera hace falta saltar","Vuelve"]]}}
```

Es el precio de no leer nunca una casa que no es tuya. Y muchas veces ni se paga. En el combate del apartado 3 había un `v[i]` y no ha quedado ni rastro de la comprobación: con `while i < v.len()` encima, el cocinero ha visto que siempre cabe.

Fíjate también en `con_get`. ¿Dónde está el `Option`? Su `None` es **la dirección 0**, que ninguna referencia puede tener. Un `Option<&i32>` pesa y cuesta lo mismo que una dirección a secas.

### 8 · La cuenta, por favor

| Lo que escribes | Lo que pagas en el aire |
|---|---|
| Préstamos y tiempos de vida | Nada: no salen de tierra |
| Funciones pequeñas, métodos, closures | Nada |
| Genéricos, `impl Trait` | Nada |
| Cadenas de iteradores | Nada, y a veces ganas |
| `Option<&T>`, `Option<Box<T>>` | Nada |
| `v[i]` | Una comparación, si el índice no está claro |
| `&dyn Trait` | Un salto, y que no se pueda copiar |
| `Rc`, `RefCell` | Llevar un contador |
| `Box`, `Vec`, `String`, `clone`, `collect` | **Un viaje a la nave de los trasteros** |

Solo la última fila es cara. Si un día un programa va lento, no desconfíes de las funciones: busca los `clone` y los `collect` que sobran.

¿Y quién paga lo que sale gratis? **La noche.** Con `-O` se tarda más en compilar, y cada hoja ocupa sitio: si usas `mayor` con cinco tipos, en el programa hay cinco. Compilas una vez y se ejecuta muchas, así que suele salir a cuenta.

:::{note} Antes de afearlo
Escribe el programa bonito. Compílalo con `--release`. Si aun así va lento, **mide** antes de tocar nada: lo haremos en el capítulo 25. Nada de esto es una promesa del lenguaje, sino el trabajo de un cocinero muy bueno.
:::

::::{div}
:class: afondo
### 9 · La hoja que C no puede escribir

Para ordenar, C tiene `qsort`. Sirve para cualquier cosa, y por eso hay que darle una función que compare:

```text
qsort(v, n, sizeof(int), compara);
```

Pero `qsort` está en la biblioteca, ya cocinada desde hace años. Cuando la cocinaron, nadie sabía qué ibas a comparar. Así que la llama **en cada comparación**: si ordenas un millón de números, unos veinte millones de viajes.

```text
v.sort_by(|a, b| a.cmp(b));
```

En Rust, `sort_by` es un genérico, y tu closure tiene un tipo propio, distinto de todos los demás. Se escribe una hoja **solo para él**, con la comparación copiada dentro. La biblioteca de Rust no llega cocinada: llega con las recetas.

### 10 · De ocho en ocho

Esta función suma una lista entera:

```text
pub fn suma(v: &[i32]) -> i32 {
    v.iter().sum()
}
```

En su hoja no hay un bucle que sume de uno en uno. Los procesadores tienen registros anchos, en los que caben cuatro números, y una instrucción, `paddd`, que suma los cuatro a la vez. El cocinero usa dos, así que cada vuelta se lleva **ocho números**.

Con un bucle escrito a mano hace lo mismo. Con uno que puede pararse a la mitad, como el del apartado 3, no se atreve.

### 11 · La frase

La idea es de Bjarne Stroustrup, el creador de C++, que la resume en dos mandamientos. El primero: no pagas por lo que no usas. El segundo: lo que sí usas, a mano no lo habrías hecho mejor. El [libro oficial de Rust](https://doc.rust-lang.org/book/ch13-04-performance.html) los adopta.

Por eso Rust no lleva recolector de basura, ni un intérprete, ni nada que esté funcionando mientras tu programa vuela. No es que sea malo: es que lo pagarían también los que no lo necesitan.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust, con `-O` | C, con `-O2` | Python |
|---|---|---|---|
| Una función pequeña | Se copia y desaparece | Igual | Se llama siempre |
| Sumar del 1 al 100 | Ya está hecho: 5050 | Ya está hecho: 5050 | Se suma cada vez |
| `map`, `filter`, `sum`… | Un solo bucle | No los tiene: el bucle lo escribes tú | Cada paso se hace de verdad |
| Ordenar con tu criterio | Una hoja para ti | Una llamada por comparación | Una llamada por elemento |
| ¿Cuándo se prepara la hoja? | Al compilar | Al compilar | Casi no hay noche |

Comprobado con Rust 1.100, GCC 13 y Python 3.13.
:::

## Conexiones

- **Matemáticas.** Simplificar una expresión es hacer la hoja: $2(2x)+1$ y $4x+1$ son **la misma función** escrita de dos maneras, y nadie calcularía con la primera. El compilador busca, entre todas las formas de escribir tu función, la más barata. Para eso tiene que estar seguro de que son la misma: cada truco que usa es, en el fondo, un teorema.
- **Arquitectura.** Un arco de piedra se construye encima de un armazón de madera, la **cimbra**. Sin ella no hay quien lo levante. Cuando se coloca la última piedra, se quita, y el arco no pesa ni un gramo más por haberla tenido. Los closures y los iteradores son cimbras.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/capitulos/optimizador","texto":"La regla que le da permiso al cocinero: puede cambiarlo todo, con tal de que el plato salga igual."},
{"libro":"julia","ruta":"/capitulos/rendimiento","texto":"Otro cocinero de los buenos. Pero este escribe la hoja cuando el cliente ya está sentado."},
{"libro":"cpp","ruta":"/capitulos/rendimiento","texto":"Donde nació la idea. Y el primero que escribió una hoja por cada tipo."},
{"libro":"haskell","ruta":"/capitulos/medir","texto":"Aquí todo son funciones pequeñas. Sin una buena hoja, no habría quien cocinara."}
]}
```

## La grieta

El cocinero no puede hacerlo mejor: una hoja perfecta, ni un paso de más. Y, sin embargo, mira la cocina. Hay ocho fogones, y solo se usa **uno**.

Tu ordenador tiene varios procesadores, y todos los programas de este libro han ocupado uno solo. Podríamos contratar más cocineros. Pero en cuanto dos metan la mano en la misma olla, vuelve la pregunta con la que empezó todo: ¿**de quién es**?

¿Pueden cocinar ocho a la vez sin que nadie se queme?

## Ejercicios

1. **¿Se paga o no?** De estas líneas, ¿cuáles cuestan algo cuando el programa se ejecuta, compilado con `-O`?

   ```text
   (a)  let r = &nombre;
   (b)  let t = nombre.clone();
   (c)  let m = mayor(a, b);
   (d)  let u: Vec<i32> = v.iter().map(|n| n + 1).collect();
   (e)  for n in v.iter().skip(1) { … }
   (f)  let f: &dyn Figura = &c;  f.area();
   ```

2. **Haz de cocinero.** Sin ordenador, ¿qué hoja dejarías tú para esta función?

   ```text
   pub fn f() -> i32 {
       let v = [1, 2, 3];
       v.iter().map(|n| n * n).sum()
   }
   ```

3. **¿Cuántas hojas?** ¿Cuántas copias de `muestra` habrá en este programa?

   ```text
   fn muestra<T: std::fmt::Display>(x: T) {
       println!("{x}");
   }

   fn main() {
       muestra(3);
       muestra(4);
       muestra(2.5);
       muestra("hola");
       muestra(String::from("hola"));
   }
   ```

4. **Ponlo bonito.** Escribe esta función con una cadena. ¿Saldrá más lenta?

   ```text
   pub fn pares(v: &[i32]) -> usize {
       let mut cuantos = 0;
       for n in v {
           if n % 2 == 0 {
               cuantos += 1;
           }
       }
       cuantos
   }
   ```

5. **El viaje que sobra.** Esta función es bonita, pero paga algo que no debería. ¿Qué es? Quítaselo.

   ```text
   pub fn total(v: &[i32]) -> i32 {
       let dobles: Vec<i32> = v.iter().map(|n| n * 2).collect();
       dobles.iter().sum()
   }
   ```

6. **Sigue la hoja.** Con `n = 5`, ve apuntando qué hay en cada registro después de cada instrucción de `hasta`, la del apartado 4. ¿Sale lo que debe?

::::{div}
:class: afondo
7. **Prohibido copiar.** Escribe `#[inline(never)]` encima de `doble`, en el programa del apartado 2, y mira la hoja con

   ```text
   rustc --edition 2024 --crate-type lib -O --emit asm programa.rs
   ```

   El resultado se queda en `programa.s`. ¿Qué ha cambiado? Pista: para encontrar `bonita`, ponle encima `#[unsafe(no_mangle)]`.

8. **El bucle que vuelve.** La función `hasta` no tiene bucle. Pero si se compila con `-O -C overflow-checks=on`, **vuelve a tenerlo**. ¿Por qué no le sirve ya la fórmula? Pista: el apartado 8 del capítulo 3.
::::

## Solucionario

1. Cuestan (b) y (d), que van al montón, y un poco (f), por el salto, si el compilador no logra averiguar qué figura es. Aquí, con la `c` a la vista en la misma línea, lo averigua. Las demás no cuestan nada.
2. `1 + 4 + 9`, o sea, `mov eax, 14` y `ret`. Es exactamente la que hace rustc.
3. Cuatro: una para `i32`, que sirve para el 3 y para el 4; una para `f64`; una para `&str`, y otra para `String`.
4. Así. Y más lenta no es: la hoja sale incluso algo más corta que la del bucle, 42 instrucciones contra 47.

   ```text
   pub fn pares(v: &[i32]) -> usize {
       v.iter().filter(|n| *n % 2 == 0).count()
   }
   ```

5. El `collect`: pide un trastero, lo llena, lo recorre y lo devuelve, para nada. Basta con no pararse a la mitad:

   ```text
   pub fn total(v: &[i32]) -> i32 {
       v.iter().map(|n| n * 2).sum()
   }
   ```

6. Entra 5 en `edi`. No es 0, así que no salta. Después: `eax = 4`; `ecx = 3`; `rcx = 3 · 4 = 12`; `rcx = 12 / 2 = 6`; `eax = 5 + 6 = 11`; `eax = 10`. Y, en efecto, 0 + 1 + 2 + 3 + 4 = 10.

::::{div}
:class: afondo
7. Vuelven las dos llamadas: `bonita` pasa de 2 instrucciones a 7. Y no es solo el viaje. Como ya no ve lo que hace `doble`, el compilador tampoco puede juntar las dos cuentas en una.
8. Porque ahora tiene que haber un pánico si alguna suma **por el camino** se desborda, y la fórmula no pasa por el camino: va directa al final. El bucle vuelve para vigilar. Y lo más curioso es que, cuando termina sin pánico, el resultado lo saca de la fórmula.
::::
