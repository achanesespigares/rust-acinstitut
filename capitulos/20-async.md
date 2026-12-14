---
title: "async y await"
subtitle: Nadie se queda mirando la tostadora
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

Desayuno para uno: café y tostadas. El café tarda cinco minutos en subir. Las tostadas, cuatro. ¿Cuánto tardas en total?

Si has dicho nueve, te imagino de pie en la cocina, con los brazos cruzados, **mirando la tostadora**. Nadie desayuna así. Pones la cafetera y, mientras sube, metes el pan. En cinco minutos estás sentado.

Y sigues siendo **uno**. No te ha salido otro par de brazos. Lo que pasa es que un desayuno consiste, sobre todo, en **esperar**. Y esperar se puede esperar a varias cosas a la vez.

Solo hace falta un detalle: al volver a cada receta, acordarte de por dónde ibas. Para eso se inventó **el marcapáginas**.

## La pregunta

Los hilos eran más cocineros. Pero si lo único que van a hacer es mirar el horno, ¿para qué queremos más?

¿Se puede escribir una función que se quede **a medias**, nos deje hacer otra cosa y siga después por donde iba?

## La idea

Una función normal, cuando empieza, no suelta la cocina hasta que termina. Una función **`async`** es una receta con marcapáginas. En cada **`.await`** puede pararse: deja la señal, se aparta, y la cocina queda libre.

Alguien va de receta en receta preguntando «**¿está ya?**». Solo hay dos respuestas:

- **`Pending`**: todavía no.
- **`Ready`**: listo, aquí lo tienes.

Y ya está. Todo lo demás son detalles.

## Construcción

### 1 · Una receta no es un plato

:::{tip} Predice
¿Qué escribe este programa?
:::

```rust
async fn tostada() {
    println!("salta el pan");
}

fn main() {
    println!("buenos días");
    tostada();
    println!("¿y la tostada?");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/20-async-1.json","config":{"etiqueta":"async","idea":"La línea 7 llama a tostada. ¿O no?","titulo":"Una función que no hace nada"}}
```

No hay tostada. Llamar a una función `async` **no la ejecuta**: te da la receta. A eso lo llaman un **futuro** (*future*).

El compilador se lo huele, y lo dice en el aviso: *futures do nothing unless you `.await` or poll them*. Los futuros no hacen nada, si nadie los espera ni les pregunta.

Pues la esperamos:

```rust
async fn tostada() {
    println!("salta el pan");
}

fn main() {
    tostada().await;
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/20-async-2.json","config":{"etiqueta":"E0728","idea":"¿Qué le falta a main?","titulo":"main no tiene marcapáginas","traduce":{"this is not `async`":"`main` no es `async`","only allowed inside `async` functions and blocks":"el `.await` solo se puede usar dentro de algo `async`"}}}
```

`.await` quiere decir «si no está, déjalo a medias». Y `main` es una función normal: no se puede dejar a medias.

¿Y si ponemos `async fn main`? Tampoco (E0752). Sería otra receta más, y **alguien tiene que cocinar**.

### 2 · El marcapáginas

Vamos a cocinar nosotros. He preparado un archivo corto, [`cocina.rs`](https://github.com/achanesespigares/rust-acinstitut/blob/main/apoyo/cocina.rs), con dos utensilios:

- **`pregunta(&mut receta)`** pregunta «¿está ya?». La receta avanza todo lo que puede, y contesta.
- **`minutos(n)`** es algo que tarda. Las primeras `n` veces que le preguntan, dice que no. Un minuto es una pregunta: así no hay que esperar de verdad.

Y `Box::pin` guarda la receta en un trastero del montón, de donde no se moverá.

:::{tip} Predice
Se le pregunta tres veces. ¿Cuántas veces sale «pongo el pan»?
:::

```rust
mod cocina;

use cocina::{minutos, pregunta};

async fn tostada() -> i32 {
    println!("pongo el pan");
    let panes = 2;
    minutos(2).await;
    println!("salta el pan");
    panes
}

fn main() {
    let mut t = Box::pin(tostada());
    println!("{:?}", pregunta(&mut t));
    println!("{:?}", pregunta(&mut t));
    println!("{:?}", pregunta(&mut t));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/20-async-3.json","config":{"etiqueta":"poll","idea":"Mira dos cosas: el marco de tostada, que aparece y desaparece, y el bloque del montón, que no se va.","titulo":"Se va, y se acuerda"}}
```

Una. Y lo que acabas de ver no se parece a nada de los diecinueve capítulos anteriores.

Cuando la tostada contesta `Pending`, **su marco desaparece de la pila**. Como si hubiera terminado. Pero no ha terminado: la línea por la que iba y los `panes` que le hacen falta están guardados en el montón. A la siguiente pregunta, aparece un marco nuevo y salta derecho a la línea 8.

Una función normal apunta sus cosas en la pila, y la pila se borra al irse. Una función `async` **se lleva la libreta consigo**.

### 3 · ¿Y quién pone el marcapáginas?

El compilador. Y no tiene ningún misterio, porque ya sabes todo lo que hace falta para hacerlo tú.

Coge la función y **la corta por los `.await`**. Con los trozos hace un `enum` (capítulo 11): una opción por cada sitio en el que se puede parar, y dentro de cada opción, lo que hay que recordar.

```rust
enum Tostada {
    SinEmpezar,
    Esperando { panes: i32 },
    Terminada,
}

impl Tostada {
    fn pregunta(&mut self) -> Option<i32> {
        match self {
            Tostada::SinEmpezar => {
                println!("pongo el pan");
                *self = Tostada::Esperando { panes: 2 };
                None
            }
            Tostada::Esperando { panes } => {
                println!("salta el pan");
                let listo = *panes;
                *self = Tostada::Terminada;
                Some(listo)
            }
            Tostada::Terminada => panic!("¡ya está!"),
        }
    }
}

fn main() {
    let mut t = Tostada::SinEmpezar;
    println!("{:?}", t.pregunta());
    println!("{:?}", t.pregunta());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/20-async-4.json","config":{"etiqueta":"a mano","idea":"t pasa por las tres opciones. La etiqueta del enum es el marcapáginas.","titulo":"async, hecho a mano"}}
```

Donde pone `None`, lee `Pending`. Donde pone `Some(2)`, lee `Ready(2)`.

Eso es `async`: un `enum` y un `match` que no tienes que escribir. Hasta lo del `panic!` es verdad: a una receta terminada no se le vuelve a preguntar.

### 4 · Un solo cocinero

Ya podemos desayunar. Dos recetas, y uno que va de la una a la otra:

:::{tip} Predice
El café tarda dos minutos y la tostada, uno. ¿En qué orden salen las cuatro líneas?
:::

```rust
mod cocina;

use cocina::{Receta, minutos, pregunta};

async fn cafe() {
    println!("pongo el agua");
    minutos(2).await;
    println!("sirvo el café");
}

async fn tostada() {
    println!("pongo el pan");
    minutos(1).await;
    println!("unto la mantequilla");
}

fn main() {
    let mut recetas: Vec<Receta> =
        vec![Box::pin(cafe()), Box::pin(tostada())];
    while !recetas.is_empty() {
        recetas.retain_mut(|receta| {
            pregunta(receta).is_pending()
        });
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/20-async-5.json","config":{"etiqueta":"ejecutor","idea":"Dos recetas en el montón, cada una con su marcapáginas. Y una sola pila.","titulo":"El desayuno"}}
```

El agua, el pan, la mantequilla y el café. Las dos cosas **a la vez**, y aquí no hay ningún hilo.

Ese `while` es un **ejecutor** (*executor*). `retain_mut` repasa la lista y se queda solo con las que contesten «todavía no». Cuando no queda ninguna, a desayunar. Cinco líneas. Los de verdad tienen miles, pero hacen esto.

### 5 · `.await` es esperar

Ahora, el error que comete todo el mundo la primera vez:

:::{tip} Predice
¿Se tuesta el pan mientras sube el café?
:::

```rust
mod cocina;

use cocina::{minutos, pregunta};

async fn cafe() {
    println!("pongo el agua");
    minutos(1).await;
    println!("sirvo el café");
}

async fn tostada() {
    println!("pongo el pan");
    minutos(1).await;
    println!("unto la mantequilla");
}

async fn desayuno() {
    cafe().await;
    tostada().await;
}

fn main() {
    let mut d = Box::pin(desayuno());
    while pregunta(&mut d).is_pending() {}
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/20-async-6.json","config":{"etiqueta":".await","idea":"En el montón hay una sola receta, el desayuno, con otra dentro.","titulo":"Mirando la tostadora"}}
```

No. Primero el café entero, y después la tostada.

`.await` quiere decir **«de aquí no paso hasta que esté»**. Puede que el cocinero se vaya a hacer otra cosa, pero *esta receta* se queda parada ahí. Y como no hay otra, el cocinero tampoco tiene adónde ir.

Para que vayan a la vez, hay que **darle las dos**. Como en el apartado 4, o con `join!`, que verás ahora.

### 6 · Diez mil mesas

Volvamos al restaurante. Rust trae las recetas, pero **no trae cocinero**: lo eliges tú. Casi todo el mundo usa [Tokio](https://tokio.rs).

```text
use std::time::Duration;
use tokio::time::sleep;

async fn mesa() {
    sleep(Duration::from_secs(1)).await;
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut mesas = vec![];
    for _ in 0..10_000 {
        mesas.push(tokio::spawn(mesa()));
    }
    for m in mesas {
        m.await.unwrap();
    }
}
```

`#[tokio::main]` escribe por ti el `main` de verdad, y pone dentro al cocinero. `tokio::spawn` le pasa una receta y te da un recibo, igual que `thread::spawn`. Y si solo son dos, `tokio::join!(cafe(), tostada())` las cocina juntas.

Cada plato tarda un segundo. Una mesa detrás de otra, casi **tres horas**. Esto es lo que ha tardado de verdad:

| Diez mil mesas | Con hilos | Con Tokio |
|---|---|---|
| Cocineros | 10 000 | **1** |
| Tiempo | 1,6 s | **1,0 s** |
| Memoria que usa | 98 MB | **6 MB** |
| Memoria que reserva | 22 000 MB | **7 MB** |

Y una confesión. En el capítulo anterior te dije que diez mil cocineros no caben. **Sí caben**, pero mira la última fila: cada hilo pide de entrada [2 MiB de pila](https://doc.rust-lang.org/std/thread/index.html#stack-size), por si acaso. Una receta parada ocupa lo justo: su marcapáginas y sus cuatro cosas.

### 7 · ¿Hilos o `async`?

La pregunta es una sola: ¿tu programa **trabaja** o **espera**?

| El programa… | Usa |
|---|---|
| **hace cuentas** sin parar | Hilos. Un cocinero no pica cebolla más deprisa por tener marcapáginas |
| **espera muchas cosas** a la vez: páginas web, mensajes, archivos | `async` |
| **espera tres o cuatro** cosas | Hilos. Es más sencillo |

Y dos advertencias:

- **Se contagia.** Solo se puede esperar desde algo `async`. Si tu función espera, es `async`; y la que la llame, y la que llame a esa. Así, hasta arriba.
- **Es un pacto entre caballeros.** Al hilo que abusa, el sistema le quita el turno. A una receta, no: si no llega a un `.await`, **no suelta la cocina**. Una sola receta maleducada para el restaurante entero.

::::{div}
:class: afondo
### 8 · La cocina, por dentro

Esto es `cocina.rs`, entero:

```text
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

pub type Receta = Pin<Box<dyn Future<Output = ()>>>;

pub fn pregunta<F: Future + ?Sized>(receta: &mut Pin<Box<F>>) -> Poll<F::Output> {
    let mut contexto = Context::from_waker(Waker::noop());
    receta.as_mut().poll(&mut contexto)
}

pub async fn minutos(n: u32) {
    for _ in 0..n {
        let mut ha_pasado = false;
        std::future::poll_fn(|_| {
            if ha_pasado {
                return Poll::Ready(());
            }
            ha_pasado = true;
            Poll::Pending
        })
        .await;
    }
}
```

Un futuro es cualquier tipo con el trait **`Future`**, que tiene un solo método, **`poll`**: «¿está ya?». Al preguntar se le da un `Context`, y dentro va **un timbre**, el `Waker`. Sirve para que la receta avise cuando haya novedades.

El nuestro es `noop`: un timbre que no suena. Por eso nuestro cocinero pregunta sin parar, como un niño en el asiento de atrás. ¿Está ya? ¿Está ya? ¿Está ya?

### 9 · El timbre

Un buen cocinero no pregunta veinte millones de veces. Se sienta, y se levanta cuando suena el horno:

```text
struct Timbre(Thread);

impl Wake for Timbre {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn cocina<F: Future>(receta: F) -> F::Output {
    let mut receta = pin!(receta);
    let timbre = Arc::new(Timbre(thread::current())).into();
    let mut contexto = Context::from_waker(&timbre);
    loop {
        match receta.as_mut().poll(&mut contexto) {
            Poll::Ready(plato) => return plato,
            Poll::Pending => thread::park(),
        }
    }
}
```

`park` duerme al hilo, y `unpark` lo despierta. Quien pone algo al fuego se queda con una copia del timbre, y lo toca cuando esté.

Lo he probado con un bizcocho que tarda un segundo. El del timbre ha preguntado **dos** veces: una al meterlo y otra al sacarlo. El del asiento de atrás, **veinte millones**.

### 10 · Se ruega no mover

¿Qué es ese `pin` que sale por todas partes? Mira esta receta:

```text
async fn paella() {
    let gramos = [400, 2];
    let arroz = &gramos[0];
    minutos(1).await;
    println!("{arroz}");
}
```

Al pararse, hay que guardar dos cosas: `gramos` y `arroz`. Y `arroz` es un préstamo que **señala a `gramos`**, que está en la misma libreta. Dentro de su trastero, la receta se señala a sí misma.

Si alguien la mudase (y mover, desde el capítulo 6, es copiar los bytes a otro sitio), `arroz` seguiría señalando **a la casa vieja**.

`Pin` es la promesa de que no habrá mudanza. `Box::pin` clava la receta en el montón, y `pin!`, en la pila. Sin clavarla, el compilador no te deja ni preguntarle.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Una función con marcapáginas | `async fn` | No hay: te haces el `struct` y el `switch` | `async def` |
| Llamarla | No hace nada | – | No hace nada |
| Si te olvidas de esperarla | Avisa al compilar | – | Avisa al ejecutar: `was never awaited` |
| El cocinero | Lo eliges: Tokio | Lo escribes, con `poll` o `epoll` | Viene de serie: `asyncio` |
| Una receta parada es… | Un `enum`, del tamaño justo | Lo que tú te hagas | Un objeto en el montón |

Comprobado con Rust 1.100 y Python 3.13.
:::

## Conexiones

- **Matemáticas.** Una cosa detrás de otra, los tiempos **se suman**. A la vez, manda **el mayor**. ¿Y si se mezclan? Para el café hay que hervir agua (3 minutos) y después colarlo (2). Y mientras, el pan (4): $\max(3 + 2,\ 4) = 5$. Dibuja un grafo con lo que depende de qué, y busca **el camino más largo**. Se llama *camino crítico*, y con él se planifican edificios. Da igual cuánto corras en lo demás.
- **Ajedrez.** En febrero de 2011, en Teherán, el gran maestro Ehsan Ghaem Maghami jugó contra [604 personas a la vez](https://www.chess.com/news/view/simul-record-back-to-iran). Tardó poco más de un día. Si hubiera jugado las partidas una detrás de otra, a dos horas cada una, habría necesitado **cincuenta días**. ¿Su secreto? No esperar: mover, y al siguiente tablero. El marcapáginas es el propio tablero.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"go","ruta":"/capitulos/planificador","texto":"Aquí no se escribe async ni await en ninguna parte. El cocinero viene dentro del lenguaje."},
{"libro":"haskell","ruta":"/capitulos/stm","texto":"Sus hilos son tan ligeros que diez mil no asustan a nadie."},
{"libro":"cpp","ruta":"/capitulos/hilos#corrutinas","texto":"El mismo marcapáginas, con otro nombre: co_await. Y tampoco trae cocinero."},
{"libro":"c","ruta":"/capitulos/pila","texto":"La pila, donde todo se borra al irse. Es justo lo que aquí no podía ser."}
]}
```

## La grieta

Llevamos veinte capítulos con un inspector pegado a la espalda. No deja pasar una.

Pero hoy has usado `Pin`, que promete que nada se moverá. Y antes `Vec`, que pide trasteros y los devuelve. Y `Mutex`, que deja cambiar algo que es de todos. Los ha escrito alguien, en Rust. ¿Y **cómo le dejó el inspector**, si todo eso está prohibido?

Al fondo de la cocina hay una puerta cerrada, con un cartel: *«A partir de aquí, el inspector no entra. Lo que pase dentro es **responsabilidad suya**»*.

## Ejercicios

1. **¿Qué escribe?**

   ```text
   async fn saluda(n: i32) {
       println!("hola {n}");
   }

   fn main() {
       let a = Box::pin(saluda(1));
       let mut b = Box::pin(saluda(2));
       println!("adiós");
       let _ = pregunta(&mut b);
   }
   ```

2. **¿Cuántas preguntas?** ¿Cuántas veces hay que preguntar a cada una hasta que conteste `Ready`?

   ```text
   (a)  async fn una() { minutos(3).await; }
   (b)  async fn dos() { minutos(1).await; minutos(2).await; }
   (c)  async fn tres() {}
   ```

3. **Hacer la maleta.** Esta receta se para en el `.await`. ¿Qué variables se tiene que llevar?

   ```text
   async fn paella() {
       let arroz = 400;
       let sal = 2;
       let doble = sal * 2;
       minutos(doble).await;
       println!("{arroz} gramos, lista");
   }
   ```

4. **Turnos.** El cocinero del apartado 4 tiene estas dos recetas, en este orden. ¿Qué escribe?

   ```text
   async fn a() {
       println!("a1");
       minutos(1).await;
       println!("a2");
       minutos(1).await;
       println!("a3");
   }

   async fn b() {
       println!("b1");
       minutos(3).await;
       println!("b2");
   }
   ```

5. **El cocinero dormido.** Alguien ha escrito así la receta, y con diez mesas el restaurante tarda **diez segundos** en vez de uno. ¿Qué ha hecho mal?

   ```text
   async fn mesa() {
       std::thread::sleep(Duration::from_secs(1));
   }
   ```

6. **¿Hilos o `async`?** (a) Un chat con cinco mil personas conectadas. (b) Pasar mil fotos a blanco y negro. (c) Descargar doscientas páginas web. (d) Buscar números primos.

::::{div}
:class: afondo
7. **El enum del café.** Escribe a mano, como en el apartado 3, esta función. ¿Cuántas opciones tiene tu `enum`? El que escribe el compilador tiene una más. ¿Para qué será?

   ```text
   async fn cafe() -> i32 {
       println!("pongo el agua");
       minutos(1).await;
       println!("echo el café");
       minutos(1).await;
       1
   }
   ```

8. **Dos a la vez.** Escribe una función `async fn juntas(a: Receta, b: Receta)` que cocine las dos a la vez y termine cuando estén las dos. Pista: `std::future::poll_fn` convierte en futuro una closure que recibe el contexto y contesta `Poll::Pending` o `Poll::Ready(())`.
::::

## Solucionario

1. `adiós` y `hola 2`. A la primera no le pregunta nadie, así que no hace nada.
2. (a) Cuatro: tres «todavía no» y un «listo». (b) Cuatro también: $1 + 2$ veces que no, y una que sí. (c) Una. Aunque no espere nada, hay que preguntarle.
3. Solo `arroz`. `sal` ya ha hecho su trabajo, y `doble` se lo ha quedado `minutos`. Lo que no se vuelve a usar no se guarda.
4. `a1`, `b1`, `a2`, `a3`, `b2`. En cada vuelta se pregunta a las dos. La `a` termina en la tercera, y la `b`, que tiene que esperar tres minutos, en la cuarta.
5. No hay ningún `.await`: la receta no suelta la cocina. `thread::sleep` duerme **al cocinero**, y con él a todo el restaurante. Hay que poner a dormir solo la receta: `tokio::time::sleep(Duration::from_secs(1)).await`.
6. `async` en (a) y (c), que se pasan la vida esperando. Hilos en (b) y (d), que no esperan a nadie.

::::{div}
:class: afondo
7. Cuatro. La quinta es para cuando la receta entra en pánico: queda **rota**, y tampoco se le puede volver a preguntar.

   ```text
   enum Cafe {
       SinEmpezar,
       Calentando,
       Subiendo,
       Terminada,
   }

   impl Cafe {
       fn pregunta(&mut self) -> Option<i32> {
           match self {
               Cafe::SinEmpezar => {
                   println!("pongo el agua");
                   *self = Cafe::Calentando;
                   None
               }
               Cafe::Calentando => {
                   println!("echo el café");
                   *self = Cafe::Subiendo;
                   None
               }
               Cafe::Subiendo => {
                   *self = Cafe::Terminada;
                   Some(1)
               }
               Cafe::Terminada => panic!("ya te lo has bebido"),
           }
       }
   }
   ```

8. Es el cocinero del apartado 4, convertido en receta:

   ```text
   async fn juntas(a: Receta, b: Receta) {
       let mut faltan = vec![a, b];
       std::future::poll_fn(|contexto| {
           faltan.retain_mut(|r| r.as_mut().poll(contexto).is_pending());
           if faltan.is_empty() { Poll::Ready(()) } else { Poll::Pending }
       })
       .await
   }
   ```

   Ahora `juntas(Box::pin(cafe()), Box::pin(tostada())).await` sí que desayuna en condiciones.
::::
