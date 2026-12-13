---
title: "Box, Rc y RefCell"
subtitle: El último que salga, que apague la luz
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

Tres amigos montan un grupo de música y alquilan un trastero para guardar la batería. ¿De quién es? De nadie en particular. Cada uno lleva **su tarjeta**, y en la puerta hay **un contador** que dice cuántas tarjetas hay repartidas.

Si uno deja el grupo, devuelve la suya y el contador baja. A los demás les da igual: la batería sigue ahí. Solo cuando se devuelve **la última**, se vacía el trastero.

## La pregunta

Hasta ahora, cada dato ha tenido **una sola dueña** y **un tamaño conocido**. Y eso deja fuera dos cosas bastante normales:

- Algo que **no se sabe cuánto mide**. La lista del capítulo 11, que se contenía a sí misma, o las normas del capítulo 15, cada una de un tamaño.
- Algo que es **de varios**, como la batería.

¿Hay que saltarse las normas?

## La idea

No. Hay que contratar un servicio, y el contrato se lee en el tipo:

- **`Box`**: un trastero para **un solo dato**, con una sola tarjeta.
- **`Rc`**: un trastero con **varias tarjetas** y un contador en la puerta.
- **`RefCell`**: un **conserje** que apunta quién entra y quién sale, para poder hacer obras en un sitio compartido.

## Construcción

### 1 · Un trastero para un solo dato

Con `Box::new`, un dato cualquiera se guarda en el montón:

```rust
fn main() {
    let n = Box::new(7);
    let m = *n + 1;
    println!("{n} {m}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-1.json","config":{"etiqueta":"Box","idea":"El 7 está en el montón. En la pila solo queda la tarjeta, que mide 8 bytes.","titulo":"Un 7 en un trastero"}}
```

Para llegar al dato se escribe `*n`, como con los préstamos. Y como con los préstamos, muchas veces no hace falta: `println!` lo hace solo, y los métodos también.

Para un simple 7 no sirve de nada. Lo interesante es lo que queda en la pila: guarde lo que guarde, la tarjeta **mide siempre lo mismo**.

### 2 · La lista, por fin

En el capítulo 11, esta lista no compilaba porque una `Lista` contenía otra `Lista`, que contenía otra… Ahora solo contiene **una tarjeta**:

```rust
enum Lista {
    Fin,
    Nodo(i32, Box<Lista>),
}

use Lista::{Fin, Nodo};

fn suma(l: &Lista) -> i32 {
    match l {
        Fin => 0,
        Nodo(n, resto) => {
            n + suma(resto)
        }
    }
}

fn main() {
    let lista = Nodo(10, Box::new(Nodo(20, Box::new(Fin))));
    println!("{}", suma(&lista));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-2.json","config":{"etiqueta":"Box<Lista>","idea":"Dentro de cada trastero está la tarjeta del siguiente. Sigue las flechas.","titulo":"Una búsqueda del tesoro"}}
```

Es como una búsqueda del tesoro: cada pista dice dónde está la próxima, y la última, que ya no hay más.

Y mira cómo acaba. Al terminar `main` desaparece `lista`, que era la dueña del primer bloque, que era el dueño del segundo… **Se vacían todos, en cadena**, y no has escrito ni una línea para liberarlos.

### 3 · Cada una de un tamaño

Ya se puede contestar a la grieta del capítulo 15. Las normas no caben en el mismo `Vec` porque cada una mide una cosa. Pero **sus tarjetas** miden todas igual:

```rust
fn main() {
    let corte = 5;
    let paso = 2;
    let mut normas: Vec<Box<dyn Fn(i32) -> bool>> = Vec::new();
    normas.push(Box::new(move |n| n >= corte));
    normas.push(Box::new(move |n| n % paso == 0));
    for norma in &normas {
        println!("{}", norma(4));
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-3.json","config":{"etiqueta":"Box<dyn …>","idea":"En la lista no están las normas, sino sus tarjetas. Cada norma está en su bloque, con lo que se ha llevado.","titulo":"Una lista de normas"}}
```

El tipo asusta, pero se lee por partes: un `Vec` de `Box` de **algo que** (`dyn`) se pueda llamar con un `i32` y responda un `bool`. Es el `dyn` del capítulo 14: la tarjeta lleva también dónde están los métodos, y por eso aquí mide 16 bytes.

### 4 · Varias dueñas

Ahora, la batería. O mejor, el **bote** del grupo: cien euros que son de todos.

:::{tip} Predice
En la línea 7, `ana` deja el grupo. ¿Se queda `luis` sin bote?
:::

```rust
use std::rc::Rc;

fn main() {
    let ana = Rc::new(100);
    let luis = Rc::clone(&ana);
    println!("{}", Rc::strong_count(&ana));
    drop(ana);
    println!("{}", Rc::strong_count(&luis));
    println!("{luis}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-4.json","config":{"etiqueta":"Rc","idea":"Un solo bloque y dos tarjetas. Mira el contador.","titulo":"El bote del grupo"}}
```

No. **`Rc`** viene de *reference counted*, «con la cuenta de las tarjetas».

`Rc::clone` **no copia el dato**. Hace otra tarjeta y suma uno al contador; por muy grande que sea lo que hay dentro, cuesta lo mismo. `drop` devuelve una y resta uno. Y cuando se llega a cero, se libera el bloque.

### 5 · Solo para mirar

:::{tip} Predice
`luis` necesita gastar 30 euros del bote. ¿Le dejarán?
:::

```rust
use std::rc::Rc;

fn main() {
    let ana = Rc::new(100);
    let luis = Rc::clone(&ana);
    *luis -= 30;
    println!("{ana} {luis}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-5.json","config":{"etiqueta":"E0594","idea":"Lo que es de varios no lo cambia ninguno.","titulo":"Luis quiere gastar","traduce":{"cannot assign":"no se puede cambiar","cannot assign to data in an `Rc`":"no se puede cambiar lo que hay dentro de un `Rc`"}}}
```

Es la regla del capítulo 7, muchas visitas o una sola obra. Con varias tarjetas repartidas nadie puede asegurar que no haya alguien dentro mirando. Así que un `Rc` es **solo para mirar**.

### 6 · El conserje

El compilador vigila leyendo el programa, en tierra. Pero quién coincide con quién delante de un bote compartido no siempre se sabe hasta que el programa está **en el aire**. Para eso se pone un conserje en la puerta: un `RefCell`.

```rust
use std::cell::RefCell;

fn main() {
    let bote = RefCell::new(100);
    *bote.borrow_mut() -= 30;
    let mira = bote.borrow();
    println!("{mira}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-6.json","config":{"etiqueta":"RefCell","idea":"Se pide permiso al conserje: borrow para una visita y borrow_mut para una obra.","titulo":"Un permiso en la puerta"}}
```

Fíjate en la línea 4: `bote` **no lleva `mut`**, y aun así se ha cambiado lo de dentro. Para el compilador, `bote` no cambia; quien responde de lo que pase ahí dentro es el conserje.

La obra de la línea 5 ha empezado y ha acabado en la propia línea. Por eso, cuando llega la visita, el conserje no tiene a nadie apuntado.

### 7 · El conserje no perdona

¿Y si no se ha ido la visita cuando llega la obra?

```rust
use std::cell::RefCell;

fn main() {
    let bote = RefCell::new(100);
    let ana = bote.borrow();
    let mut luis = bote.borrow_mut();
    *luis -= 30;
    println!("{ana}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-7.json","config":{"etiqueta":"pánico","idea":"Con un & y un &mut, esto no habría compilado. Con un RefCell, compila.","titulo":"Una visita y una obra a la vez"}}
```

**Pánico.** Las normas no se han relajado: son las mismas, pero se comprueban más tarde. Lo que antes era un error en tierra, aquí es un accidente en el aire.

Y el conserje es más estricto que el compilador. No mira si vas a usar la visita otra vez: te tiene apuntado hasta que **sales**, al cerrarse las `{ }` o con un `drop(ana)`.

### 8 · Todo junto

Varias dueñas que pueden cambiar lo que comparten: un `Rc` con un `RefCell` dentro. El trastero con contador **y** con conserje.

```rust
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let ana = Rc::new(RefCell::new(100));
    let luis = Rc::clone(&ana);
    *luis.borrow_mut() -= 30;
    println!("{}", ana.borrow());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-8.json","config":{"etiqueta":"Rc<RefCell>","idea":"Luis gasta, y Ana lo nota: solo hay un bote.","titulo":"Un bote que se puede gastar"}}
```

Esto es, más o menos, lo que hace Python con **todo**, sin decírtelo. En Rust hay que pedirlo, y se ve en el tipo.

### 9 · ¿Cuál elijo?

| Si necesitas… | Usa | Lo que cuesta |
|---|---|---|
| Lo normal | El dato y, si hay que prestarlo, `&` | Nada |
| Guardar algo que no se sabe cuánto mide | `Box` | Pedir un bloque |
| Que tenga varias dueñas | `Rc` | Llevar la cuenta |
| Cambiar lo que está compartido | `RefCell` | Comprobarlo cada vez, y el riesgo de un pánico |

Empieza siempre por la primera fila. Un programa lleno de `Rc<RefCell<…>>` suele ser un programa en el que no se ha decidido **de quién es cada cosa**.

Y un aviso para más adelante: `Rc` y `RefCell` no sirven con varios hilos. En el capítulo 19 conocerás a sus primos, `Arc` y `Mutex`.

::::{div}
:class: afondo
### 10 · Quitar sin dejar un hueco

Una pila hecha con nodos. Para poner uno encima hay que sacar la lista que había y meterla detrás del nuevo. Pero `self` solo está prestado, y **de un préstamo no se puede sacar nada**: quedaría un hueco.

La solución es **`take`**, que saca lo que hay en un `Option` y deja `None` en su lugar.

```rust
struct Nodo {
    valor: i32,
    sig: Option<Box<Nodo>>,
}

struct Pila {
    cima: Option<Box<Nodo>>,
}

impl Pila {
    fn pon(&mut self, valor: i32) {
        let antes = self.cima.take();
        let nuevo = Nodo { valor, sig: antes };
        self.cima = Some(Box::new(nuevo));
    }
}

fn main() {
    let mut pila = Pila { cima: None };
    pila.pon(10);
    pila.pon(20);
    if let Some(nodo) = &pila.cima {
        println!("{} {}", nodo.valor, nodo.sig.is_some());
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-9.json","config":{"etiqueta":"take","idea":"La cima se vacía un momento, y enseguida recibe el nodo nuevo. Mira de quién es cada bloque.","titulo":"Poner uno encima"}}
```

Compáralo con C: allí son las mismas flechas, pero nadie te impide perder una por el camino.

### 11 · El círculo que no se rompe

El contador tiene un punto débil. Ana y Eva son socias. Ana guarda una tarjeta del trastero de Eva, y Eva, una del de Ana:

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Socia {
    otra: RefCell<Option<Rc<Socia>>>,
}

impl Drop for Socia {
    fn drop(&mut self) {
        println!("Adiós");
    }
}

fn main() {
    let ana = Rc::new(Socia { otra: RefCell::new(None) });
    let eva = Rc::new(Socia { otra: RefCell::new(None) });
    *ana.otra.borrow_mut() = Some(Rc::clone(&eva));
    *eva.otra.borrow_mut() = Some(Rc::clone(&ana));
    println!("{}", Rc::strong_count(&ana));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-10.json","config":{"etiqueta":"un ciclo","idea":"Drop dice qué hacer cuando algo desaparece: aquí, despedirse. ¿Cuántas veces se escribe?","titulo":"Nadie se despide"}}
```

Ninguna. Al terminar `main` se devuelven las tarjetas de `ana` y de `eva`, y los dos contadores bajan a 1. Pero no a cero: cada trastero guarda dentro la tarjeta del otro. Están cerrados, con la luz encendida, y **ya nadie puede entrar a apagarla**.

Rust promete que no usarás memoria que no es tuya, pero no que no la pierdas. El remedio se llama **`Weak`**: una tarjeta de invitado, que sabe dónde está el trastero pero **no cuenta**. Como puede que al llegar ya no haya nada, hay que preguntar antes, con `upgrade`, que devuelve un `Option`.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Un dato en el montón | `Box::new(7)` | `malloc`, y acordarse del `free` | Todos lo están |
| Varias dueñas | `Rc`, si se pide | Varios punteros, y ponerse de acuerdo en quién libera | Siempre: cada objeto lleva su contador |
| Cambiar lo compartido | `RefCell`: se comprueba | Se puede, sin comprobar nada | Se puede, sin comprobar nada |
| Un círculo | No se libera | No se libera | Lo encuentra un recolector de basura |

Comprobado con Rust 1.100, GCC 13 y Python 3.13.
:::

## Conexiones

- **Matemáticas.** Los números naturales se pueden construir así: el **cero** es un número, y el **siguiente** de un número también. Es exactamente nuestra `Lista`, sin el dato. Y por eso `suma` tiene dos ramas, igual que una demostración por **inducción**: el caso base, `Fin`, y el paso, en el que se supone resuelto `resto`.
- **Apagar la luz.** Python lleva la cuenta de las tarjetas de cada objeto, y libera el que llega a cero. Y como los círculos se le escaparían, de vez en cuando pasa un vigilante a buscar trasteros en los que nadie puede entrar: es el **recolector de basura**.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/capitulos/listas","texto":"La misma lista, con los punteros a la vista. Fíjate en lo que hay que hacer para liberarla."},
{"libro":"c","ruta":"/capitulos/arboles","texto":"Si cada nodo lleva dos flechas en lugar de una, sale un árbol."},
{"libro":"lean","ruta":"/capitulos/induccion","texto":"El caso base y el paso, pero para demostrar en lugar de calcular."},
{"libro":"cpp","ruta":"/capitulos/duenos","texto":"Los mismos trasteros con otro nombre: `unique_ptr`, `shared_ptr` y `weak_ptr`."},
{"libro":"haskell","ruta":"/capitulos/data","texto":"La lista se define igual y sin `Box`: allí ya está todo en el montón."}
]}
```

## La grieta

El conserje de un `RefCell` ve a quien entra de verdad. El compilador, en cambio, solo tiene los planos. Y a veces se queda corto:

```text
let mut v = vec![1, 2];
let a = &mut v[0];
let b = &mut v[1];
*a += 1;
*b += 1;
```

Son dos elementos **distintos**. Nadie molesta a nadie, y sin embargo no compila (E0499). El programa es correcto y el compilador lo rechaza.

¿Cómo razona exactamente? ¿Y qué se hace cuando te dice que no, y tienes razón?

## Ejercicios

1. **¿Cuál?** Elige entre nada especial, `Box`, `Rc` y `Rc<RefCell<…>>`:

   (a) una función que suma los números de una lista; (b) una carpeta que puede contener otras carpetas; (c) una foto enorme que aparece en tres álbumes; (d) un marcador que actualizan los dos equipos.

2. **¿Qué escribe?**

   ```text
   let a = Rc::new(5);
   {
       let b = Rc::clone(&a);
       println!("{} {}", b, Rc::strong_count(&a));
   }
   println!("{}", Rc::strong_count(&a));
   ```

3. **La longitud.** Escribe `cuantos(l: &Lista) -> u32`, que diga cuántos números hay en una lista como la del apartado 2.

4. **¿Error, pánico o nada?**

   ```text
   (a)  let x = Box::new(5);  let y = x;  println!("{x} {y}");
   (b)  let x = Rc::new(5);  let y = x;  println!("{x} {y}");
   (c)  let c = RefCell::new(5);  let a = c.borrow();  let b = c.borrow();  println!("{a} {b}");
   (d)  let c = RefCell::new(5);  let a = c.borrow_mut();  println!("{a} {}", c.borrow());
   ```

5. **Que salga la visita.** Este programa entra en pánico, aunque `ana` ya ha acabado de mirar. ¿Por qué? Arréglalo sin borrar ni cambiar ninguna línea.

   ```text
   let bote = RefCell::new(100);
   let ana = bote.borrow();
   println!("{ana}");
   *bote.borrow_mut() -= 30;
   println!("{}", bote.borrow());
   ```

6. **El último.** Escribe `ultimo(l: &Lista) -> Option<i32>`, que dé el último número de la lista, si lo hay.

::::{div}
:class: afondo
7. **Un árbol ordenado.** En un árbol de búsqueda, a la izquierda de cada número van los menores y a la derecha, los demás. Con `enum Arbol { Nada, Rama(Box<Arbol>, i32, Box<Arbol>) }`, escribe `mete`, que añade un número, y `lee`, que los escribe de menor a mayor. Pruébalo con 5, 2, 8 y 1.

8. **Del revés.** Escribe `invierte`, que reciba una lista de `Option<Box<Nodo>>`, como la del apartado 10, y la devuelva del revés **sin pedir ningún bloque nuevo**.
::::

## Solucionario

1. (a) Nada especial: basta con prestarla, `&[i32]`. (b) `Box`: se contiene a sí misma (o un `Vec<Carpeta>`, que por dentro también es una tarjeta). (c) `Rc`: varias dueñas, y solo se mira. (d) `Rc<RefCell<…>>`.
2. `5 2` y `1`. Al cerrarse las `{ }`, `b` devuelve su tarjeta.
3. Como `suma`, pero cada nodo cuenta uno:

   ```text
   fn cuantos(l: &Lista) -> u32 {
       match l {
           Fin => 0,
           Nodo(_, resto) => 1 + cuantos(resto),
       }
   }
   ```

4. (a) Error (E0382): una sola tarjeta, y se ha movido. (b) **También** (E0382): sin `Rc::clone`, la tarjeta se mueve; no aparece otra. (c) Nada: `5 5`. Dos visitas pueden coincidir. (d) Pánico: hay una obra en marcha.
5. `ana` sigue apuntada en la libreta del conserje hasta que se cierran las `{ }`, aunque no se use más. Basta con añadir `drop(ana);` detrás del primer `println!`. Escribe `100` y `70`.
6. El último es el que tiene detrás un `Fin`:

   ```text
   fn ultimo(l: &Lista) -> Option<i32> {
       match l {
           Fin => None,
           Nodo(n, resto) => match **resto {
               Fin => Some(*n),
               _ => ultimo(resto),
           },
       }
   }
   ```

   El primer asterisco atraviesa el préstamo y el segundo, el `Box`.

::::{div}
:class: afondo
7. Escribe `1`, `2`, `5` y `8`, uno por línea:

   ```text
   enum Arbol {
       Nada,
       Rama(Box<Arbol>, i32, Box<Arbol>),
   }

   use Arbol::{Nada, Rama};

   fn mete(a: Arbol, x: i32) -> Arbol {
       match a {
           Nada => Rama(Box::new(Nada), x, Box::new(Nada)),
           Rama(izq, n, der) => {
               if x < n {
                   Rama(Box::new(mete(*izq, x)), n, der)
               } else {
                   Rama(izq, n, Box::new(mete(*der, x)))
               }
           }
       }
   }

   fn lee(a: &Arbol) {
       if let Rama(izq, n, der) = a {
           lee(izq);
           println!("{n}");
           lee(der);
       }
   }

   fn main() {
       let mut a = Nada;
       for x in [5, 2, 8, 1] {
           a = mete(a, x);
       }
       lee(&a);
   }
   ```

8. Se va quitando el primero y poniéndolo delante de los que ya están del revés. Escribe `3`, `2` y `1`:

   ```text
   struct Nodo {
       valor: i32,
       sig: Option<Box<Nodo>>,
   }

   fn invierte(mut lista: Option<Box<Nodo>>) -> Option<Box<Nodo>> {
       let mut hecha = None;
       while let Some(mut nodo) = lista {
           lista = nodo.sig.take();
           nodo.sig = hecha;
           hecha = Some(nodo);
       }
       hecha
   }

   fn main() {
       let mut lista = None;
       for valor in [3, 2, 1] {
           lista = Some(Box::new(Nodo { valor, sig: lista }));
       }
       let mut p = &invierte(lista);
       while let Some(nodo) = p {
           println!("{}", nodo.valor);
           p = &nodo.sig;
       }
   }
   ```
::::
