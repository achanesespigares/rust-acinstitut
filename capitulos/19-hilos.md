---
title: "Hilos, canales y Mutex"
subtitle: Dos cocineros y una sola olla
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

En la cocina de un restaurante no cabe más trabajo, y contratas a un segundo cocinero. Cada uno tiene **su libreta** y va a lo suyo. La despensa es de los dos.

Todo va como la seda hasta que coinciden en **la misma olla**. El primero prueba el caldo: está soso. En ese instante, el segundo también lo prueba: está soso. El primero echa una cucharada de sal. El segundo, otra.

Ninguno se ha equivocado. Y el caldo se ha echado a perder.

Los restaurantes lo arreglan de dos maneras. Una, que nadie meta mano en lo de otro: los platos se pasan por **una ventanilla**. La otra, colgar **un solo cucharón** al lado de la olla: sin él en la mano, no se toca.

## La pregunta

Todos los programas de este libro han tenido un solo cocinero. Tu ordenador tiene varios procesadores, y casi todos han estado mirando.

¿Podemos ponerlos a trabajar a la vez? ¿Y quién nos asegura que no van a salar el caldo dos veces?

## La idea

Cada cocinero es un **hilo** (*thread*). Tiene **su propia pila**, la libreta con sus cuentas pendientes, pero **el montón es de todos**.

El peligro es que dos hilos usen el mismo dato a la vez y alguno lo cambie. Y eso, en este libro, ya estaba prohibido: **muchas visitas o una sola obra**. Rust no ha tenido que inventar nada. Son las reglas del capítulo 7, aplicadas a más gente.

## Construcción

### 1 · Un ayudante

:::{tip} Predice
¿En qué orden saldrán las tres líneas?
:::

```rust
use std::thread;

fn main() {
    let ayudante = thread::spawn(|| {
        println!("pelo patatas");
    });
    println!("corto cebolla");
    ayudante.join().unwrap();
    println!("a la mesa");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-1.json","config":{"etiqueta":"spawn","idea":"Desde la línea 4 hay dos cocineros, y cada uno tiene su pila. El número de la flecha dice a quién le toca.","titulo":"Dos pilas a la vez","hilos":{"azar":true}}}
```

`thread::spawn` pone en marcha un hilo nuevo, y lo que tiene que hacer se le da en una closure. `join` es **esperarle**: hasta que no acabe, de ahí no se pasa.

Por eso «a la mesa» sale siempre la última. ¿Y las otras dos? **No se sabe.** El visualizador enseña un orden, y podría haber sido el otro. Para este libro se ha ejecutado diez mil veces seguidas: 9997 ha salido primero la cebolla. **Y tres, las patatas.**

Quédate con esas tres, porque son el problema de este capítulo. Si lo pruebas cien veces, jurarás que siempre sale igual. Y el día que de verdad importa, saldrán las patatas.

:::{note} Si no se le espera
Cuando `main` termina, el programa se acaba, y los ayudantes desaparecen a media patata. Prueba a quitar la línea del `join`.
:::

### 2 · Llevárselo puesto

El ayudante necesita una lista que tiene `main`. Una closure puede mirar a su alrededor (capítulo 15), así que no parece difícil:

```rust
use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    let ayudante = thread::spawn(|| {
        println!("{v:?}");
    });
    ayudante.join().unwrap();
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-2.json","config":{"etiqueta":"E0373","idea":"La closure pide v prestada. ¿Qué tiene de malo, si main espera al ayudante en la línea 8?","titulo":"Un préstamo sin fecha"}}
```

El ayudante va por libre. Podría seguir mirando `v` cuando `main` ya se haya ido a casa y la haya tirado. Tú ves el `join`, pero el inspector solo lee la fachada de `spawn` (capítulo 17), y ahí no dice cuándo acaba nadie.

Se arregla con una palabra: `move`. Que se la lleve.

:::{tip} Predice
La lista está en el montón. ¿Quién la tirará ahora, `main` o el ayudante?
:::

```rust
use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    let ayudante = thread::spawn(move || {
        let mut suma = 0;
        for n in &v {
            suma += n;
        }
        suma
    });
    let total = ayudante.join().unwrap();
    println!("{total}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-3.json","config":{"etiqueta":"move","idea":"La tarjeta del trastero cambia de pila. El trastero no se mueve del sitio.","titulo":"Se la ha llevado"}}
```

El ayudante, que es el dueño. Mira el bloque del montón: no se ha copiado ni un número. Solo ha cambiado de manos la tarjeta.

Fíjate también en el camino de vuelta. Lo que devuelve la closure, el 6, sale por el `join`. Lo que te da `spawn`, por tanto, es **un recibo**: lo cambias por el plato cuando esté hecho.

### 3 · Prestarle media lista

Llevárselo todo es mucho llevarse. Lo natural sería que cada cocinero mirase **media lista**, y al final la lista siguiera siendo nuestra. Hace falta que alguien garantice que el ayudante acabará a tiempo:

```rust
use std::thread;

fn suma(trozo: &[i32]) -> i32 {
    trozo.iter().sum()
}

fn main() {
    let v = vec![1, 2, 3, 4];
    let total = thread::scope(|s| {
        let ayudante = s.spawn(|| suma(&v[..2]));
        let mia = suma(&v[2..]);
        mia + ayudante.join().unwrap()
    });
    println!("{total}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-4.json","config":{"etiqueta":"scope","idea":"Los dos están dentro de suma al mismo tiempo, cada uno con su trozo. Y la lista no se la lleva nadie.","titulo":"Los dos en la misma función","hilos":{"orden":"1222"}}}
```

Es `thread::scope`, y su `{ }` es una puerta que **no se abre hasta que han salido todos**. Como eso sí lo pone en la fachada, el inspector deja prestar. Sin `move` y sin copiar nada.

Dos visitas a la vez a la misma lista. ¿Y si fueran veinte? Igual. Mirar no molesta.

### 4 · La ventanilla

Ahora, lo contrario: nadie comparte nada. Los platos pasan de mano en mano por un **canal** (*channel*), que tiene dos extremos: `tx`, por donde se mete, y `rx`, por donde se saca.

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        tx.send(String::from("sopa")).unwrap();
        tx.send(String::from("pan")).unwrap();
    });
    for plato in rx {
        println!("{plato}");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-5.json","config":{"etiqueta":"canal","idea":"Mira la ventanilla, y quién es el dueño de cada bloque del montón.","titulo":"Un plato cambia de manos","hilos":{"orden":"11211111"}}}
```

El `for` **espera** si la ventanilla está vacía, y termina cuando ya no queda nadie al otro lado.

:::{tip} Predice
El cocinero pasa un plato por la ventanilla y después le quiere dar un último vistazo. ¿Puede?
:::

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let plato = String::from("sopa");
        tx.send(plato).unwrap();
        println!("{plato}");
    });
    println!("{:?}", rx.recv());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-6.json","config":{"etiqueta":"E0382","idea":"Otro cocinero podría estar comiéndoselo.","titulo":"Lo que se pasa ya no es tuyo"}}
```

No. Es el error más viejo del libro, el E0382 del capítulo 6: lo que se entrega **se mueve**. Aquella regla, que parecía una manía, ahora impide que dos hilos tengan el mismo plato.

### 5 · Dos en la misma olla

Llegó el momento. Los dos echan sal en el mismo caldo:

```rust
use std::thread;

fn main() {
    let mut sal = 0;
    thread::scope(|s| {
        s.spawn(|| {
            sal += 1;
        });
        s.spawn(|| {
            sal += 1;
        });
    });
    println!("{sal}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-7.json","config":{"etiqueta":"E0499","idea":"Dos obras a la vez en el mismo sitio.","titulo":"Rust no te deja salar dos veces","traduce":{"argument requires that `sal` is borrowed for `'1`":"el hilo puede estar usando `sal` hasta que termine el `scope`","has type `&'1 Scope<'1, '_>`":"el `scope`: a lo que dura, el compilador lo llama `'1`"}}}
```

¿Y tan grave sería? Solo suman uno. Pero `sal += 1` son **tres pasos**: leer, sumar y guardar. Y se pueden cruzar:

| Un cocinero | El otro | `sal` |
|---|---|---|
| lee 0 | | 0 |
| | lee 0 | 0 |
| suma: le da 1 | | 0 |
| | suma: le da 1 | 0 |
| guarda 1 | | 1 |
| | guarda 1 | **1** |

Dos cucharadas, y se ha contado una. Es una **carrera de datos** (*data race*). Este mismo programa, en C y con un millón de cucharadas cada uno, compila sin un solo aviso. Debería dar dos millones. Estas son cinco ejecuciones seguidas:

```text
1120266
1378707
1026940
988088
1332369
```

Cada vez, un número distinto. Ninguno es el bueno. Y en uno se han perdido **más de la mitad**.

En Rust no hay carreras de datos. No es que sean raras: **no compilan**.

### 6 · Un solo cucharón

Pero a veces hay que compartir la olla de verdad. Entonces se cuelga un cucharón: un **`Mutex`**, de *mutual exclusion*.

:::{tip} Predice
El segundo cocinero llega cuando el primero tiene el cucharón en la mano. ¿Qué hace?
:::

```rust
use std::sync::Mutex;
use std::thread;

fn main() {
    let sal = Mutex::new(0);
    thread::scope(|s| {
        s.spawn(|| {
            let mut cucharon = sal.lock().unwrap();
            *cucharon += 1;
        });
        s.spawn(|| {
            let mut cucharon = sal.lock().unwrap();
            *cucharon += 1;
        });
    });
    println!("{}", sal.into_inner().unwrap());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-8.json","config":{"etiqueta":"Mutex","idea":"Fíjate en el hilo 3. Llega en mal momento.","titulo":"Espera tu turno","hilos":{"orden":"1111233223"}}}
```

Espera. `lock` pide el cucharón y, si lo tiene otro, **se queda ahí** hasta que vuelva al gancho. Ahora salen dos, siempre.

Tiene dos cosas que no tiene casi ningún otro lenguaje:

- **No se puede olvidar.** El dato está *dentro* del `Mutex`. Sin pedir el cucharón no hay manera de llegar a él.
- **Se devuelve solo.** No hay que escribir nada: cuando la variable `cucharon` desaparece, al cerrarse las `{ }`, vuelve a su sitio.

¿Te suena? Es el conserje del `RefCell` (capítulo 16), con mejor carácter: al que llega tarde no le monta un escándalo. Le hace esperar.

### 7 · Un carné para salir de la cocina

Con `scope`, los hilos pueden tomar prestado el `Mutex`. Con `spawn`, no: cada uno tiene que **ser dueño**. ¿Varios dueños de un mismo dato? Eso era `Rc`.

```rust
use std::rc::Rc;
use std::thread;

fn main() {
    let bote = Rc::new(5);
    let otro = Rc::clone(&bote);
    thread::spawn(move || {
        println!("{otro}");
    });
    println!("{bote}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-9.json","config":{"etiqueta":"E0277","idea":"Nadie va a cambiar el bote. ¿Por qué no se puede?","titulo":"Un Rc no puede viajar","traduce":{"within this `{closure@programa.rs:7:19: 7:26}`":"dentro de esta closure","`Rc<i32>` cannot be sent between threads safely":"un `Rc<i32>` no puede pasar de un hilo a otro sin peligro"}}}
```

El bote no, pero **el contador** de la puerta sí cambia: suma uno cada vez que se hace una copia de la tarjeta. Dos hilos a la vez, y ya tenemos la cucharada perdida. Un contador que se queda corto tira la casa con gente dentro.

¿Y cómo lo sabe el compilador? Por un **carné**, un trait (capítulo 14) que se llama **`Send`**: «puede pasar de un hilo a otro». Lo tienen casi todos los tipos, y se reparte solo. `Rc` no lo tiene.

El que sí lo tiene es **`Arc`**: un `Rc` cuyo contador aguanta los empujones. Cuesta un poco más, y por eso existen los dos. La pareja `Arc<Mutex<…>>`, varios dueños y un cucharón, la verás en todas partes:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let sal = Arc::new(Mutex::new(0));
    let suya = Arc::clone(&sal);
    let ayudante = thread::spawn(move || {
        *suya.lock().unwrap() += 1;
    });
    ayudante.join().unwrap();
    println!("{}", sal.lock().unwrap());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-10.json","config":{"etiqueta":"Arc<Mutex>","idea":"Una sola olla, en el montón, con dos dueños: uno en cada pila.","titulo":"Varios dueños y un cucharón"}}
```

### 8 · ¿Cuál elijo?

| Quiero que el hilo… | Uso |
|---|---|
| **mire** algo mío, y vuelva | `thread::scope`, y un préstamo |
| **se quede** con algo | `thread::spawn`, y `move` |
| **me vaya pasando** cosas | Un canal |
| **cambie** algo que es de todos | `Mutex`, y un `Arc` si no hay `scope` |

Por ese orden. Compartir una olla es lo último que se intenta.

::::{div}
:class: afondo
### 9 · Cuando todos esperan

Rust impide las carreras de datos. No impide esto:

```text
// un cocinero
let a = olla.lock().unwrap();
let b = sarten.lock().unwrap();

// el otro
let b = sarten.lock().unwrap();
let a = olla.lock().unwrap();
```

Cada uno coge un cucharón y espera el del otro. Para siempre. Es un **abrazo mortal** (*deadlock*): el programa no falla, no avisa, no hace nada. Compila perfectamente.

La receta es de cajón: **que todos los cojan en el mismo orden**.

### 10 · Otros cucharones

- **`RwLock`** distingue entre visitas y obras: deja entrar a muchos a mirar, o a uno solo a cambiar. El capítulo 7, con cola.
- **`AtomicI32`** y compañía hacen el `+= 1` en un solo paso, sin cucharón: `sal.fetch_add(1, Ordering::Relaxed)`. El contador de un `Arc` es uno de estos.
- **El `unwrap` de `lock().unwrap()`** está por si un hilo entra en pánico con el cucharón en la mano. El `Mutex` queda **envenenado**, y los demás se enteran: puede que la olla esté a medias.

Hay un segundo carné, **`Sync`**: «lo pueden mirar varios hilos a la vez». Un `Mutex<i32>` lo tiene; un `RefCell<i32>`, no, porque la libreta de su conserje tampoco aguanta empujones.

### 11 · ¿Cuánto se gana?

Menos de lo que parece. Nueve cocineros no hacen un asado nueve veces más deprisa: el horno tarda lo que tarda.

Si una parte $p$ del trabajo se puede repartir y el resto no, con $n$ cocineros se va, como mucho,

$$\frac{1}{(1-p) + \dfrac{p}{n}}$$

veces más deprisa. Es la **ley de Amdahl**. Si se puede repartir el 90 %, con diez cocineros no llegas a ir seis veces más rápido. Y con un millón, no llegas a diez.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| ¿Dos hilos a la vez, de verdad? | Sí | Sí | En la versión normal, por turnos |
| Dos hilos cambian el mismo dato | No compila | Compila, y se estropea | Se puede, y nadie avisa |
| Olvidarse del cucharón | Imposible: el dato está dentro | Compila | Se puede, y nadie avisa |
| Devolver el cucharón | Solo | Lo haces tú | Solo, con `with` |
| La ventanilla | `mpsc` | Te la fabricas | `queue.Queue` |

Comprobado con Rust 1.100, GCC 13 y Python 3.13. Desde la 3.14 hay también [un Python sin turnos](https://peps.python.org/pep-0779/), que hay que instalar aparte.
:::

## Conexiones

- **Matemáticas.** ¿Por qué no basta con probar el programa muchas veces? Cuenta los órdenes posibles. Con dos hilos de 3 pasos cada uno, son $\binom{6}{3} = 20$. Con 10 pasos, $\binom{20}{10} = 184\,756$. Y un programa de verdad da millones de pasos. Puedes probar mil órdenes y que el malo sea el mil uno.
- **Historia.** Entre 1985 y 1987, una máquina de radioterapia, la **Therac-25**, dio a seis pacientes dosis brutales de radiación. Varios murieron. Uno de los fallos era una carrera: solo aparecía si la operadora corregía los datos **muy deprisa**. Por eso nadie lo encontraba al probarla. La [investigación](https://web.mit.edu/6.033/2004/wwwdocs/papers/Therac_1.html) se estudia todavía hoy.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"sql","ruta":"/capitulos/transacciones","texto":"La misma olla, con mil personas delante. Una base de datos es, en buena parte, un reparto de cucharones."},
{"libro":"go","ruta":"/capitulos/canales","texto":"Un lenguaje entero construido alrededor de la ventanilla."},
{"libro":"haskell","ruta":"/capitulos/stm","texto":"¿Y si en vez de esperar, lo pruebas, y si se ha cruzado alguien lo repites?"},
{"libro":"cpp","ruta":"/capitulos/hilos","texto":"Los mismos hilos y los mismos cucharones. Pero el cucharón está fuera de la olla, y te puedes olvidar."}
]}
```

## La grieta

Un restaurante con diez mil mesas. ¿Contratamos diez mil cocineros? Cada uno necesita su fogón, su libreta, su sueldo. No caben.

Y además, fíjate en lo que hacen. Este espera a que hierva el agua. Ese, a que suba el bizcocho. Aquel, a que le traigan el pescado. Diez mil cocineros **de brazos cruzados**, mirando el horno.

Un solo cocinero, si fuera listo, pondría el agua a hervir y, mientras tanto, **haría otra cosa**.

## Ejercicios

1. **¿Qué puede salir?** De estas seis salidas, ¿cuáles son posibles?

   ```text
   let a = thread::spawn(|| println!("A"));
   let b = thread::spawn(|| println!("B"));
   a.join().unwrap();
   println!("C");
   b.join().unwrap();
   ```

   `ABC` · `ACB` · `BAC` · `BCA` · `CAB` · `CBA`

2. **¿Compila?** En todos, `let mut v = vec![1, 2, 3];`.

   ```text
   (a)  let h = thread::spawn(move || v.len());
        println!("{v:?}");
   (b)  thread::scope(|s| { s.spawn(|| println!("{v:?}")); println!("{v:?}"); });
   (c)  thread::scope(|s| { s.spawn(|| v.push(4)); s.spawn(|| v.push(5)); });
   (d)  thread::scope(|s| { s.spawn(|| v.push(4)); });
        println!("{v:?}");
   ```

3. **Cuatro cocineros.** Suma los números de una lista con cuatro hilos. Pista: `v.chunks(n)` da los trozos de `n` en `n`, y los recibos se pueden guardar en un `Vec`.

4. **El restaurante que no cierra.** Dos cocineros usan la misma ventanilla, cada uno con su copia de `tx`. Los platos llegan, pero el programa **no termina nunca**. ¿Por qué? Arréglalo con una línea.

   ```text
   let (tx, rx) = mpsc::channel();
   for nombre in ["Ana", "Luis"] {
       let suyo = tx.clone();
       thread::spawn(move || suyo.send(nombre).unwrap());
   }
   for plato in rx {
       println!("{plato}");
   }
   ```

5. **Con cucharón y todo.** Dos hilos ejecutan esto, y usan un `Mutex`. Al final, `sal` vale unas veces 2 y otras veces 1. ¿Cómo puede ser?

   ```text
   let n = *sal.lock().unwrap();
   *sal.lock().unwrap() = n + 1;
   ```

6. **¿Quién tiene carné?** ¿Cuáles de estos tipos se pueden llevar a otro hilo? `i32`, `String`, `Rc<String>`, `Arc<String>`, `Vec<Rc<i32>>`, `Mutex<i32>`.

::::{div}
:class: afondo
7. **Desabrazarse.** El programa del apartado 9 no tiene por qué bloquearse siempre. ¿De qué depende? Escríbelo entero, con un `thread::sleep` que haga que se bloquee **seguro**, y después arréglalo.

8. **Dieciocho de veinte.** Dos hilos hacen `sal += 1`, cada uno en sus tres pasos: leer, sumar y guardar. Hay 20 órdenes posibles. ¿En cuántos sale bien?
::::

## Solucionario

1. `ABC`, `ACB` y `BAC`. Lo único seguro es que la A sale antes que la C, porque hay un `join` en medio. La B, cuando quiera.
2. (a) No (E0382): el hilo se ha llevado `v`. (b) Sí: dos visitas. (c) No (E0499): dos obras. (d) Sí: una sola obra, y cuando `main` mira, el `scope` ya ha terminado.
3. Con un `scope`, que deja prestar:

   ```text
   let v: Vec<i32> = (1..=100).collect();
   let total: i32 = thread::scope(|s| {
       let recibos: Vec<_> = v.chunks(25).map(|t| s.spawn(move || t.iter().sum::<i32>())).collect();
       recibos.into_iter().map(|r| r.join().unwrap()).sum()
   });
   println!("{total}");   // 5050
   ```

   El `collect` de en medio no sobra: sin él, la fila es perezosa y cada hilo no empezaría hasta que hubiera acabado el anterior.
4. El `for` acaba cuando no queda **ningún** emisor, y queda uno: el `tx` original, que sigue en `main` sin que nadie lo use. Se tira antes del `for`, con `drop(tx);`.
5. El cucharón se coge dos veces, y **entre medias se suelta**. Uno lee 0, suelta; el otro lee 0, suelta; y cada uno guarda 1. No es una carrera de datos, pero sí una carrera. Hay que hacerlo todo sin soltarlo: `*sal.lock().unwrap() += 1;`. De los fallos de memoria te salva Rust. De los de lógica, no.
6. Todos menos `Rc<String>` y `Vec<Rc<i32>>`. El carné se hereda: basta una pieza sin carné para que no lo tenga el conjunto.

::::{div}
:class: afondo
7. Depende de que los dos lleguen al segundo cucharón cuando el otro ya tiene el suyo. Si uno va muy por delante, no pasa nada. Con una pausa en medio, se bloquea seguro:

   ```text
   let olla = Mutex::new(0);
   let sarten = Mutex::new(0);
   thread::scope(|s| {
       s.spawn(|| {
           let _a = olla.lock().unwrap();
           thread::sleep(Duration::from_millis(100));
           let _b = sarten.lock().unwrap();
       });
       s.spawn(|| {
           let _b = sarten.lock().unwrap();
           thread::sleep(Duration::from_millis(100));
           let _a = olla.lock().unwrap();
       });
   });
   ```

   Se arregla haciendo que el segundo coja también primero la olla y después la sartén.
8. En **dos**. Para que no se pierda ninguna cucharada, uno tiene que leer cuando el otro ya ha guardado. Es decir, o va entero el primero y después entero el segundo, o al revés. En los otros dieciocho, los dos leen el mismo 0.
::::
