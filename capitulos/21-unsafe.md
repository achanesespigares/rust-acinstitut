---
title: "unsafe y Miri"
subtitle: Una puerta en la que el inspector no entra
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

En tu casa hay una puertecita con un rayo pintado. Es **el cuadro eléctrico**, y dentro hay cables que pueden matarte. Seguramente hace años que no la abres.

Sin embargo, usas la electricidad cien veces al día. Le das al **interruptor** sin pensarlo. Dejas que lo toque un niño de dos años, que lo enciende y lo apaga cuarenta veces seguidas. Y no pasa nada.

El peligro no ha desaparecido: está **encerrado**. Un día, alguien que sabía lo que hacía abrió la puerta, tocó los cables, volvió a cerrar y dejó fuera un interruptor con el que **es imposible hacerse daño**.

Por eso, si un niño se electrocuta dándole a un interruptor, la culpa no es del niño. Es **del electricista**.

## La pregunta

Llevamos veinte capítulos con un inspector que no deja pasar una. Y, sin embargo, alguien escribió `Vec`, que pide trasteros y los devuelve, y `Mutex`, que deja cambiar algo que es de todos.

¿Cómo lo hicieron? ¿Qué pasa cuando de verdad hay que **tocar los cables**?

## La idea

**`unsafe`** es la puerta del cuadro. Lo que escribes dentro de sus llaves lo firmas tú: «esto, el compilador no lo puede comprobar; **lo he comprobado yo**».

Y hay dos normas:

- **Dentro**, lo menos posible.
- **Fuera**, un interruptor: una función normal y corriente con la que nadie, por mucho que se empeñe, pueda hacerse daño.

Además, hay un aparato para probar los cables. Se llama **Miri**.

## Construcción

### 1 · Solo cinco cosas

Empecemos por lo que `unsafe` **no** es.

:::{tip} Predice
Prestar un elemento y, con el préstamo vivo, alargar la lista. Ya sabes que no se puede. ¿Y dentro de un `unsafe`?
:::

```rust
fn main() {
    let mut lista = vec![7, 8];
    let primero = &lista[0];
    unsafe {
        lista.push(9);
    }
    println!("{primero}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-1.json","config":{"etiqueta":"E0502","idea":"El error de siempre, el del capítulo 7. ¿Lo calla el unsafe?","titulo":"El inspector sigue ahí"}}
```

Tampoco. `unsafe` **no despide al inspector**: todo lo que sabe comprobar, lo sigue comprobando. Es más, avisa de que ese `unsafe` sobra (*unnecessary `unsafe` block*): ahí no había ninguna puerta que abrir.

Lo que hace es permitir [cinco cosas](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html) que fuera están prohibidas:

| Con `unsafe` puedes… | |
|---|---|
| Seguir un **puntero crudo** | Apartado 2 |
| Llamar a una **función `unsafe`** | Apartado 7 |
| Usar una **variable global** que cambia, `static mut` | Ejercicio 5 |
| Firmar un **carné peligroso**, como el `Send` del capítulo 19 | Casi nunca |
| Leer un campo de una `union` | Casi nunca |

Cinco, y ni una más.

### 2 · Una dirección en un papel

Un préstamo es una visita, y el inspector la tiene en su lista: sabe cuándo entra y cuándo sale.

Un **puntero crudo** es otra cosa. Es **una dirección apuntada en un papel**. Nadie la vigila. Puede que lleve a tu trastero, puede que al de otro y puede que a un solar.

```rust
fn main() {
    let mut nota = 7;
    let p = &raw mut nota;
    *p = 8;
    println!("{nota}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-2.json","config":{"etiqueta":"E0133","idea":"Hay dos líneas sospechosas, la 3 y la 4. El compilador solo se queja de una.","titulo":"Apuntar y seguir","traduce":{"dereference of raw pointer":"aquí se sigue un puntero crudo","dereference of raw pointer is unsafe and requires unsafe block":"seguir un puntero crudo es peligroso, y hay que hacerlo dentro de un `unsafe`"}}}
```

La línea 3 no le molesta. **Apuntar una dirección es gratis**. Lo peligroso es **ir**.

Pues vamos, y firmamos:

```rust
fn main() {
    let mut nota = 7;
    let p = &raw mut nota;
    unsafe {
        *p = 8;
    }
    println!("{nota}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-3.json","config":{"etiqueta":"*mut","idea":"p no es un préstamo: es una dirección. Su tipo se escribe *mut i32.","titulo":"Ir a la dirección del papel"}}
```

Ha salido bien, porque la dirección era buena. Hay dos clases de papel: `*mut i32`, para cambiar lo que hay al llegar, y `*const i32`, solo para mirar.

### 3 · Un papel viejo

:::{tip} Predice
El libro se devuelve en la línea 6, y en la 7 vamos a buscarlo. ¿Compila? ¿Qué escribe?
:::

```rust
fn main() {
    let p;
    {
        let libro = Box::new(7);
        p = &raw const *libro;
    }
    println!("{}", unsafe { *p });
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-4.json","config":{"etiqueta":"papel viejo","azar":true,"idea":"Mira adónde apunta p cuando se cierran las llaves de la línea 6.","titulo":"Un trastero que ya no es tuyo"}}
```

Compila, y termina con el código 0, como si nada. Y lo que escribe es **una barbaridad**. Si lo ejecutas tú, te saldrá otra.

El trastero se devolvió, pero nadie avisó al papel. Y la línea 7 ha entrado en un sitio que ya no es suyo.

Con un préstamo, el inspector te habría parado en seco: es el E0597 del capítulo 7. Con un puntero crudo, habías firmado tú.

A esto se le llama **comportamiento indefinido** (*undefined behavior*). Y lo malo no es que salga mal. Lo malo es que **no avisa**.

### 4 · Miri

¿Y cómo se encuentra un fallo que no avisa? Con un aparato que pruebe los cables.

**Miri** ejecuta tu programa, pero no se lo pasa al procesador: lo va leyendo él, línea a línea. Y lleva una libreta con cada trastero que se pide, cada uno que se devuelve y quién tiene permiso para entrar.

Viene con la versión nocturna de Rust (*nightly*). En un proyecto de Cargo, se instala y se usa así:

```text
$ rustup toolchain install nightly --component miri
$ cargo +nightly miri run
```

Este es el mismo programa de antes, pero ahora lo ejecuta Miri:

```rust
fn main() {
    let p;
    {
        let libro = Box::new(7);
        p = &raw const *libro;
    }
    println!("{}", unsafe { *p });
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-5.json","config":{"etiqueta":"Miri","azar":true,"miri":"solo","idea":"El mismo programa. Antes callaba; ahora, no.","titulo":"El aparato pita"}}
```

Dónde se pidió, dónde se devolvió y dónde se ha usado cuando ya no tocaba. **Tres líneas, y el fallo a la vista.**

Pero no hace milagros:

- **Solo prueba los enchufes que usas.** Si tu programa no pasa por una línea, Miri tampoco.
- **Es lento.** Un bucle de cien mil vueltas, que se hace en menos de una milésima de segundo, a Miri le ha costado casi cuatro segundos.
- **Si pita, hay un fallo. Si calla**, puede que también.

### 5 · «Pero si funciona»

El papel viejo, al menos, daba un número raro. Este otro programa le pasa a `suma` **dos obras en el mismo sitio**, algo que el inspector jamás habría permitido. Lo hemos colado con un `unsafe`.

:::{tip} Predice
`a` y `b` son el mismo número, `x`. ¿Qué devuelve `suma`?
:::

```rust
#[inline(never)]
fn suma(a: &mut i32, b: &mut i32) -> i32 {
    *a = 1;
    *b = 2;
    *a
}

fn main() {
    let mut x = 0;
    let p = &raw mut x;
    let r = unsafe { suma(&mut *p, &mut *p) };
    println!("{r}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-6.json","config":{"etiqueta":"dos obras","miri":true,"idea":"Los dos préstamos van a x. Llega hasta el final, y después sigue: lo ejecuta Miri.","titulo":"Da 2. ¿Y ya está?","traduce":{"trying to retag from <1> for Unique permission at alloc1[0x0], but that tag does not exist in the borrow stack for this location":"se quiere usar una obra que ya no tiene permiso","<1> was created by a SharedReadWrite retag":"aquí se hace la primera obra","<1> was later invalidated by a Unique retag":"aquí se hace la segunda, en el mismo sitio, y la primera se queda sin permiso","this error occurs as part of function-entry retag":"y aquí se quiere usar la primera"}}}
```

Da 2, que es lo que esperabas. Miri protesta, pero tú lo has probado y **funciona**. ¿Qué más da?

Ahora compílalo con `-O`, sin tocar una letra:

```text
$ rustc --edition 2024 -O programa.rs
$ ./programa
1
```

**Uno.** El mismo programa, dos resultados. (El `#[inline(never)]` solo pide que `suma` no se copie dentro de `main`, como en el capítulo 18. Así se ve mejor.)

Para entenderlo, hay que mirar la hoja de la nevera. A la derecha, la misma función, pero con punteros crudos:

```rust
pub fn con_prestamos(a: &mut i32, b: &mut i32) -> i32 {
    *a = 1;
    *b = 2;
    *a
}

pub unsafe fn con_papeles(a: *mut i32, b: *mut i32) -> i32 {
    unsafe {
        *a = 1;
        *b = 2;
        *a
    }
}
```

```{anywidget} ../widgets/ensamblador.mjs
{"archivo":"datos/ensamblador/21-unsafe-7.json","config":{"etiqueta":"con -O","titulo":"Solo cambia una instrucción","idea":"rdi es la dirección de a; rsi, la de b. Lo que se devuelve va en eax.","antes":"Las dos tienen que devolver lo que haya en a. ¿Lo mirarán?","fichas":[{"fn":"con_prestamos","rotulo":"Con préstamos"},{"fn":"con_papeles","rotulo":"Con punteros crudos"}],"despues":"La de los préstamos <b>no vuelve a mirar <code>a</code></b>: da por hecho que sigue valiendo 1","notas":[["Escribe un 1 en <code>a</code>","Escribe un 2 en <code>b</code>","Devuelve un 1, sin mirar: es lo que acaba de escribir","Vuelve"],["Escribe un 1 en <code>a</code>","Escribe un 2 en <code>b</code>","Va a <code>a</code> y lee lo que hay. Por si acaso","Vuelve"]]}}
```

El compilador ha leído la firma: **dos `&mut`**. Dos obras. Y desde el capítulo 7 hay una norma sagrada: nunca hay dos obras en el mismo sitio. Así que `a` y `b` son cosas distintas, cambiar `b` no cambia `a`, y no hace falta volver a mirar.

El razonamiento es impecable. El que ha mentido eres tú. Y **te ha creído**.

Por eso, con `unsafe`, «lo he probado y funciona» no vale nada. Funciona hoy, sin `-O` y con esta versión.

### 6 · El interruptor

En el capítulo 17, el inspector no entendía que dos mitades de una lista **no se pisan** (E0499), y nos salvó una función de la biblioteca, `split_at_mut`. Vamos a abrirla. Por dentro es más o menos así:

```rust
fn parte(v: &mut [i32], i: usize) -> (&mut [i32], &mut [i32]) {
    let n = v.len();
    assert!(i <= n);
    let p = v.as_mut_ptr();
    // SAFETY: los dos trozos están dentro de v, y no se pisan.
    unsafe {
        let a = std::slice::from_raw_parts_mut(p, i);
        let b = std::slice::from_raw_parts_mut(p.add(i), n - i);
        (a, b)
    }
}

fn main() {
    let mut notas = [5, 6, 7, 8];
    let (ana, luis) = parte(&mut notas, 2);
    ana[0] = 10;
    luis[0] = 9;
    println!("{notas:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-8.json","config":{"etiqueta":"interruptor","miri":true,"idea":"v entra entera y salen dos préstamos, uno por mitad.","titulo":"split_at_mut, por dentro"}}
```

`from_raw_parts_mut` fabrica un préstamo a partir de una dirección y un número de elementos, y `p.add(i)` es la dirección que está `i` elementos más allá. Las dos son peligrosas. Pero fíjate en cómo está hecho lo de alrededor:

- **`assert!`** comprueba que el corte cabe en la lista. Si no cabe, pánico: feo, pero inofensivo. Es la tapa del enchufe.
- **`// SAFETY:`** explica por qué está bien. No es para el compilador. Es para el próximo electricista, que a lo mejor eres tú dentro de un año.
- La firma dice **`fn`**, a secas. Es un interruptor: puedes darle lo que quieras, que no te vas a hacer daño.

Así están hechos `Vec`, `Rc`, `Mutex` y `HashMap`. Por eso llevas veinte capítulos usándolos **sin escribir `unsafe` ni una vez**.

### 7 · Las normas del electricista

1. **Casi nunca hace falta.** Puedes pasarte años programando en Rust sin abrir esa puerta.
2. **Lo menos posible.** Cuanto más pequeño el `unsafe`, menos cables que revisar.
3. **Firma.** Encima de cada `unsafe`, un `// SAFETY:` que diga por qué está bien.
4. **Si no lo puedes comprobar, avisa.** Pon `unsafe fn`: es un interruptor con los cables pelados y un cartel. Quien la llame tendrá que firmar él. Por ejemplo, `v.get_unchecked(i)` es como `v[i]`, pero sin mirar si el índice cabe.
5. **Pásale Miri.** Siempre.

::::{div}
:class: afondo
### 8 · Una `Box` hecha a mano

Ya puedes fabricar las cosas que has usado todo el libro. Esta `Caja` es una `Box` que solo sirve para números:

```rust
use std::alloc::{Layout, alloc, dealloc};

struct Caja {
    p: *mut i32,
}

impl Caja {
    fn nueva(n: i32) -> Caja {
        let sitio = Layout::new::<i32>();
        // SAFETY: sitio no mide cero, y solo se escribe si lo hay.
        unsafe {
            let p = alloc(sitio) as *mut i32;
            assert!(!p.is_null());
            *p = n;
            Caja { p }
        }
    }

    fn mira(&self) -> &i32 {
        // SAFETY: p es nuestro, y vive hasta el drop.
        unsafe { &*self.p }
    }
}

impl Drop for Caja {
    fn drop(&mut self) {
        let sitio = Layout::new::<i32>();
        // SAFETY: se pidió en nueva, y drop solo pasa una vez.
        unsafe { dealloc(self.p as *mut u8, sitio) }
    }
}

fn main() {
    let c = Caja::nueva(7);
    println!("{}", c.mira());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-9.json","config":{"etiqueta":"Caja","miri":true,"idea":"El bloque no tiene dueño escrito: para el compilador, p es solo una dirección. El dueño lo ponemos nosotros, con drop.","titulo":"Pedir y devolver"}}
```

`alloc` pide el trastero, y `dealloc` lo devuelve. Son el `malloc` y el `free` de C. La diferencia está en el **`drop`**: quien use tu `Caja` no tiene que acordarse de nada.

### 9 · El fallo puede estar fuera

Alguien quiere copiar cajas, y le añade una línea inocente: `#[derive(Clone)]`. Ahí no hay ni un `unsafe`.

```rust
#[derive(Clone)]
struct Caja {
    p: *mut i32,
}

impl Drop for Caja {
    fn drop(&mut self) {
        // SAFETY: cada p tiene una sola dueña... ¿no?
        unsafe { drop(Box::from_raw(self.p)) }
    }
}

fn main() {
    let a = Caja { p: Box::into_raw(Box::new(7)) };
    let b = a.clone();
    println!("{}", a.p == b.p);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-10.json","config":{"etiqueta":"dos dueñas","idea":"a y b llevan apuntada la misma dirección. ¿Cuántas veces se devuelve el trastero?","titulo":"La copia del papel"}}
```

(`into_raw` saca de una `Box` la dirección, y `from_raw` vuelve a hacer la `Box`.)

`clone` ha copiado **el papel**, no el trastero. Ahora hay dos dueñas, y las dos lo devuelven. El sistema se da cuenta y para el programa.

¿Dónde está el fallo? En la línea 1, que es la más inofensiva de todas. Lo que se ha roto es una norma que **no estaba escrita en ninguna parte**: cada dirección tiene una sola dueña. Por eso un `unsafe` de una línea obliga a revisar **todo lo que toque sus datos**.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Tocar la memoria a pelo | Dentro de un `unsafe` | En cualquier línea | Con el módulo `ctypes` |
| Quién responde | El que firma | Tú, siempre | El que importa `ctypes` |
| Si hay un fallo, ¿dónde busco? | En los `unsafe` y en lo que tocan | En todo el programa | En lo que use `ctypes` |
| El aparato | Miri | Valgrind, `-fsanitize` | – |

En C, **la casa entera es el cuadro eléctrico**. Y hasta Python tiene su puertecita: `ctypes.string_at(0)` hace caer el programa.
:::

## Conexiones

- **Matemáticas.** Hay un principio de lógica que se llama *ex falso quodlibet*: de algo falso se deduce **cualquier cosa**. Se cuenta que a Bertrand Russell lo retaron a demostrar que, si $1 = 2$, él era el Papa. «El Papa y yo somos dos», contestó. «Como dos es igual a uno, **el Papa y yo somos uno**». Es justo lo del apartado 5: le has dado al compilador una premisa falsa, y ha razonado perfectamente.
- **Los electricistas también se equivocan.** En noviembre de 2026, un equipo de Microsoft publicó los fallos que había encontrado [dentro de la propia biblioteca de Rust](https://microsoft.com/en-us/security/blog/2026/11/09/forge-lab-uses-agentic-tools-to-identify-memory-safety-issues-in-rust). Con algunos bastaba un programa sin ningún `unsafe` para provocar un comportamiento indefinido. No es culpa del que toca el interruptor: es del que hizo la instalación. Y se puede arreglar **una vez, para todos**.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/capitulos/indefinido","texto":"El comportamiento indefinido, en su casa. Allí no hay ninguna puerta que abrir: ya estás dentro."},
{"libro":"lean","ruta":"/capitulos/negacion","texto":"De lo falso se deduce cualquier cosa. Aquí es una táctica, y se usa a diario."},
{"libro":"haskell","ruta":"/capitulos/io","texto":"También tiene su puerta, y el cartel se lee desde lejos: unsafePerformIO."},
{"libro":"go","ruta":"/capitulos/punteros","texto":"Aquí es un paquete entero. Se llama, por si quedaban dudas, unsafe."}
]}
```

## La grieta

La `Caja` del apartado 8 está bien hecha. Miri no ha dicho ni pío. Y aun así, cualquiera puede escribir esto, **sin ningún `unsafe`**:

```text
let mut c = Caja::nueva(7);
c.p = &raw mut otra_cosa;
```

Y al acabar, `drop` intentará devolver un trastero que nunca pidió.

Hemos puesto la puerta, el cartel y el interruptor. Lo que no hemos puesto es **la llave**. Todo el programa está en un solo archivo, y dentro de un archivo todo el mundo lo ve todo. ¿Cómo se cierra un cuadro para que nadie meta la mano?

## Ejercicios

1. **¿Compila?**

   ```text
   (a)  let n = 7;
        let p = &raw const n;
        println!("{}", p.is_null());

   (b)  let n = 7;
        let p = &raw const n;
        println!("{}", *p);

   (c)  unsafe {
            let x: i32 = "hola";
        }
   ```

2. **¿Hace falta firmar?** Di si hace falta un `unsafe` para: (a) apuntar una dirección en un papel; (b) leer lo que hay en esa dirección; (c) llamar a `split_at_mut`; (d) llamar a `get_unchecked`.

3. **Uno de más.** ¿Qué escribe este programa? ¿Y qué dirá Miri?

   ```text
   let notas = [7, 8, 9];
   let p = notas.as_ptr();
   for i in 0..=3 {
       println!("{}", unsafe { *p.add(i) });
   }
   ```

4. **Sin la tapa.** Quítale a `parte` el `assert!`, llama a `parte(&mut notas, 9)` y compila con `-O`. ¿Cuántos elementos crees que tendrá el trozo de Luis?

5. **La sal, otra vez.** Dos cocineros y una olla. He ejecutado este programa y ha escrito un 2. ¿Está bien? ¿Cómo lo arreglarías?

   ```text
   static mut SAL: i32 = 0;

   fn echa() {
       unsafe {
           SAL += 1;
       }
   }

   fn main() {
       let a = thread::spawn(echa);
       let b = thread::spawn(echa);
       a.join().unwrap();
       b.join().unwrap();
       println!("{}", unsafe { SAL });
   }
   ```

6. **¿De quién es la culpa?** Un amigo te pasa esta función. Tú la llamas con una lista vacía, y tu programa empieza a hacer cosas raras. ¿Quién se ha equivocado? ¿Cómo se arregla?

   ```text
   fn primero(v: &[i32]) -> i32 {
       unsafe { *v.as_ptr() }
   }
   ```

::::{div}
:class: afondo
7. **Tu propio interruptor.** Escribe `fn cambia(v: &mut [i32], i: usize, j: usize)`, que intercambia dos elementos usando punteros crudos. Que sea imposible hacerse daño con ella, y que lleve su `// SAFETY:`.

8. **Copiar la caja, bien.** Arregla la `Caja` del apartado 9 para que se pueda copiar. Pista: quita el `derive` y escribe tú el `impl Clone`.
::::

## Solucionario

1. (a) Sí. Preguntarle a un papel si está en blanco (`is_null`) no es ir a ninguna parte. (b) No: E0133, aquí sí que se va. (c) No: E0308. `unsafe` no cambia los tipos.
2. (a) No. (b) Sí. (c) No: es un interruptor. (d) Sí: es una `unsafe fn`.
3. Escribe `7`, `8`, `9` y **cualquier cosa**: en mi ordenador, un 0. Miri deja pasar los tres primeros y se para en el cuarto, porque la lista mide doce bytes y ese número empieza en el trece.
4. Según el programa, **18 446 744 073 709 551 611**. `n - i` es $4 - 9$, y un `usize` no puede ser negativo: con `-O`, da la vuelta (capítulo 3). Luis cree que tiene dieciocho trillones de notas, y puede escribir en todas. Eso es lo que evita el `assert!`.
5. No. Ha salido un 2 **por suerte**. Es la carrera de datos del capítulo 19: los dos pueden probar el caldo a la vez. Miri lo ve a la primera: `Data race detected`. Se arregla con un cucharón, y sin `unsafe`:

   ```text
   static SAL: Mutex<i32> = Mutex::new(0);

   fn echa() {
       *SAL.lock().unwrap() += 1;
   }
   ```
6. Tu amigo. Su función dice `fn`, a secas: ha prometido que es un interruptor, y con una lista vacía da calambre. Puede añadir `assert!(!v.is_empty())`, devolver un `Option<i32>` o, si no quiere comprobar nada, llamarla `unsafe fn` y avisar.

::::{div}
:class: afondo
7. Con el `assert!`, nadie puede salirse de la lista:

   ```text
   fn cambia(v: &mut [i32], i: usize, j: usize) {
       assert!(i < v.len() && j < v.len());
       let p = v.as_mut_ptr();
       // SAFETY: i y j están dentro de v, y v es nuestra mientras dure la función.
       unsafe {
           let x = *p.add(i);
           *p.add(i) = *p.add(j);
           *p.add(j) = x;
       }
   }
   ```

   ¿Y si `i` y `j` son el mismo? Tampoco pasa nada, y conviene haberlo pensado.

8. Copiar la caja no es copiar el papel. Es pedir **otro trastero** y copiar lo que hay dentro:

   ```text
   impl Clone for Caja {
       fn clone(&self) -> Caja {
           // SAFETY: p es nuestro, y vive hasta el drop.
           let n = unsafe { *self.p };
           Caja { p: Box::into_raw(Box::new(n)) }
       }
   }
   ```
::::
