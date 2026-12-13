---
title: Módulos, crates y Cargo
subtitle: El mostrador y el obrador
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

Entras en una panadería. Hay un **mostrador**: pides tres barras, pagas y te las llevas.

Detrás hay una puerta con un cartel: **solo personal**. Es el **obrador**, donde están el horno, la harina y la receta. Ahí no entras.

¿Desconfían de ti? No. Es que, mientras tú no entres, el panadero es **libre**. Puede cambiar de horno esta noche, o de harina, o contratar a su primo. Mañana pedirás tres barras, te darán tres barras y **no te habrás enterado de nada**.

Si cada cliente entrase a coger la harina con su propia cuchara, no podría cambiar ni el saco de sitio.

## La pregunta

Hasta ahora, nuestros programas cabían en una página y todo estaba a la vista. El capítulo 21 acabó mal por eso mismo: cualquiera podía meter la mano dentro de una `Caja`.

¿Cómo se parte un programa en trozos, cada uno con su mostrador y su obrador? ¿Y cómo compro en la panadería **de otro**?

## La idea

Son tres tamaños:

| | Qué es | En la calle |
|---|---|---|
| **Módulo** | Un trozo de programa, con su puerta | Un local |
| **Crate** | Lo que se compila de una vez: un programa o una biblioteca | Un cajón de mercancía |
| **Cargo** | El que trae los cajones de los demás | El que hace los pedidos |

*Crate* significa justo eso, cajón de embalaje. Y *cargo*, carga. Todo queda en casa.

La norma es una sola: **dentro de un módulo, todo es obrador**. Para sacar algo al mostrador hay que escribir **`pub`**.

## Construcción

### 1 · Solo personal

:::{tip} Predice
El módulo se abre con `mod`, y sus cosas se piden con `::`. ¿Cuál de las dos peticiones de `main` le molestará al compilador?
:::

```rust
mod panaderia {
    pub fn pide(barras: i32) -> i32 {
        barras * precio()
    }

    fn precio() -> i32 {
        2
    }
}

fn main() {
    println!("{}", panaderia::pide(3));
    println!("{}", panaderia::precio());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/22-modulos-1.json","config":{"etiqueta":"E0603","idea":"Dentro del módulo hay dos funciones. Solo una lleva pub.","titulo":"La puerta del obrador","traduce":{"private function":"esta función es privada","function `precio` is private":"la función `precio` es privada"}}}
```

La segunda. Y fíjate en la línea 3: `pide` llama a `precio` sin ningún problema, porque **trabaja allí**.

No hemos escrito «privado» en ninguna parte. No hace falta: si no dices nada, la puerta está cerrada.

### 2 · La llave

Los campos de un `struct` también tienen puerta, y cada uno la suya. Vamos a hacerle una maldad a un `Vec`: tiene dos elementos, y le vamos a decir que tiene cien.

```rust
fn main() {
    let mut v = vec![7, 8];
    v.len = 100;
    println!("{}", v.len());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/22-modulos-2.json","config":{"etiqueta":"E0616","idea":"Por dentro, un Vec lleva apuntado cuántos elementos tiene. ¿Y si lo cambiamos?","titulo":"Cien elementos, porque lo digo yo","traduce":{"private field":"este campo es privado","field `len` of struct `Vec` is private":"el campo `len` del struct `Vec` es privado"}}}
```

¡Menos mal! Si pudiéramos, `v[50]` leería un trastero que no es nuestro.

Esta es la llave que le faltaba a nuestra `Caja`. Basta con meterla en un módulo, y dejar **el campo sin `pub`**:

```text
mod caja {
    pub struct Caja {
        p: *mut i32,        ← sin pub
    }

    impl Caja {
        pub fn nueva(n: i32) -> Caja { … }
        pub fn mira(&self) -> &i32 { … }
    }
}
```

Desde fuera, ahora, `c.p = …` es un E0616. El cuadro eléctrico ya está cerrado.

¿Y por qué antes no lo estaba? Porque **la llave es del módulo**, no del `struct`. Los que están en el mismo local comparten la llave, y en un programa sin módulos están todos en el mismo local.

### 3 · Una norma que se convierte en ley

:::{tip} Predice
Una hucha en la que se pueden meter monedas y contarlas. Después de este programa, ¿cómo sacarías una moneda?
:::

```rust
mod hucha {
    pub struct Hucha {
        monedas: u32,
    }

    impl Hucha {
        pub fn nueva() -> Hucha {
            Hucha { monedas: 0 }
        }

        pub fn mete(&mut self, n: u32) {
            self.monedas += n;
        }

        pub fn cuenta(&self) -> u32 {
            self.monedas
        }
    }
}

use hucha::Hucha;

fn main() {
    let mut h = Hucha::nueva();
    h.mete(3);
    h.mete(2);
    println!("{}", h.cuenta());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/22-modulos-3.json","config":{"etiqueta":"hucha","idea":"Para cambiar las monedas, main tiene que pasar siempre por el mostrador.","titulo":"Meter, sí; sacar, no"}}
```

**No puedes.** Nadie ha puesto esa ranura, y desde fuera del módulo no se puede abrir una.

Piensa en lo que significa. «De la hucha no se saca dinero» era una norma tuya, de las que se escriben en un comentario y alguien se salta en marzo. Ahora es **una ley**: un programa que se la salte no compila.

Y si un día las monedas no cuadran, ya sabes dónde mirar. El fallo está **dentro del módulo**, porque nadie más ha podido tocarlas.

### 4 · `use`: apuntarse el teléfono

El nombre completo de la hucha es `hucha::Hucha`, como una dirección: el local y, dentro, la cosa. Escribirlo cada vez cansa, y por eso el programa de antes lleva esta línea:

```text
use hucha::Hucha;
```

`use` **no trae nada**. La hucha ya estaba ahí. Solo te apuntas el teléfono para no marcar el número entero cada vez.

Las direcciones pueden empezar de tres maneras:

| Empieza por | Quiere decir |
|---|---|
| `crate::` | Desde la entrada de mi programa |
| `super::` | Desde el local que tiene dentro a este |
| `std::` o `rand::` | Desde otro cajón: la biblioteca estándar, o uno que he pedido |

### 5 · Un archivo para cada local

Cuando un módulo crece, se muda a su propio archivo. Solo hay que cambiar sus llaves por un punto y coma:

```text
// src/main.rs
mod panaderia;

fn main() {
    println!("{}", panaderia::pide(3));
}
```

```text
// src/panaderia.rs
pub fn pide(barras: i32) -> i32 {
    barras * precio()
}

fn precio() -> i32 {
    2
}
```

`mod panaderia;` le dice al compilador: «aquí va un módulo, y su contenido está en `panaderia.rs`».

:::{tip} Predice
El archivo `panaderia.rs` está en la carpeta, junto a este. ¿Compila?
:::

```rust
fn main() {
    println!("{}", panaderia::pide(3));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/22-modulos-4.json","config":{"etiqueta":"E0433","idea":"panaderia.rs existe y está bien escrito. ¿Basta con eso?","titulo":"El archivo está ahí al lado","traduce":{"use of unresolved module or unlinked crate `panaderia`":"no conozco ningún módulo ni ningún crate que se llame `panaderia`","cannot find module or crate `panaderia` in this scope":"aquí no encuentro ningún módulo ni ningún crate que se llame `panaderia`"}}}
```

No. **Tener el local no basta: hay que ponerlo en el plano.** El compilador empieza por `main.rs` y solo conoce los módulos que alguien le ha nombrado con un `mod`. Si ve el archivo ahí al lado, te lo sugiere, pero no se toma la confianza de añadirlo él.

### 6 · Cargo: hacer un pedido

Vamos a tirar un dado. Pero Rust no sabe: su biblioteca estándar todavía tiene los números al azar **en pruebas**, y en la versión normal no te deja usarlos.

Habrá que pedirlo. Las bibliotecas que publica la gente están en [crates.io](https://crates.io), y la del azar se llama `rand`:

```text
$ cargo add rand
```

Esa orden solo escribe un renglón en `Cargo.toml`, que es la **hoja de pedido**:

```text
[dependencies]
rand = "0.10.5"
```

Y con eso, ya tienes dado:

```text
fn main() {
    println!("{}", rand::random_range(1..=6));
}
```

Al hacer `cargo run`, Cargo baja el cajón, lo compila y lo une a tu programa. Aquí no hace falta ningún `mod`: los cajones pedidos los conoce todo el mundo.

¿Qué ha llegado exactamente? Pregúntaselo:

```text
$ cargo tree
dado v0.1.0
└── rand v0.10.5
    ├── chacha20 v0.10.2
    │   ├── cfg-if v1.0.5
    │   ├── cpufeatures v0.3.2
    │   └── rand_core v0.10.1
    ├── getrandom v0.4.4
    │   ├── cfg-if v1.0.5
    │   ├── libc v0.2.191
    │   └── rand_core v0.10.1
    └── rand_core v0.10.1
```

Cuéntalas. **Has pedido una y han llegado siete**: `rand` también tiene sus proveedores, y sus proveedores, los suyos.

### 7 · ¿Qué versión?

El número de una versión no es un adorno. Es **un mensaje** de quien la escribe, con tres huecos:

| Cambia el… | De 1.4.0 a… | Quiere decir |
|---|---|---|
| tercero | 1.4.1 | He arreglado un fallo |
| segundo | 1.5.0 | Hay cosas nuevas, pero lo de antes sigue igual |
| **primero** | **2.0.0** | **He cambiado el mostrador.** Puede que tu programa deje de funcionar |

Y por eso, cuando escribes `"1.4.0"` en el pedido, Cargo no entiende «la 1.4.0». Entiende «la 1.4.0 **o una más nueva que no me rompa nada**».

```{anywidget} ../widgets/pedido.mjs
{"config":{"titulo":"¿Cuál traerá Cargo?","etiqueta":"versiones","idea":"Elige arriba lo que pides y señala abajo la versión que crees que llegará.","hay":["1.4.0","1.4.7","1.9.2","2.0.1"],"pedidos":[{"pide":"1.4.0","valen":["1.4.0","1.4.7","1.9.2"],"nota":"Valen todas las que empiezan por <code>1.</code> y no son más viejas que la que pediste, y Cargo se queda con la más nueva. La <code>2.0.1</code> no vale: ha cambiado el primer número, y eso quiere decir que algo puede dejar de funcionar."},{"pide":"=1.4.0","valen":["1.4.0"],"nota":"Con un <code>=</code> delante solo vale esa, y ninguna más. Tampoco te llegarán los arreglos."},{"pide":"2","valen":["2.0.1"],"nota":"Pedir <code>2</code> es decir «una dos, la que sea»."},{"pide":"0.3.1","hay":["0.3.1","0.3.8","0.4.0"],"valen":["0.3.1","0.3.8"],"nota":"Un cero delante quiere decir «todavía estamos en obras». Ahí, el que avisa de que algo se rompe es el <b>segundo</b> número, y por eso la <code>0.4.0</code> no vale."}]}}
```

Entonces, ¿tu programa puede cambiar de un día para otro sin que tú toques nada? No, porque hay otro papel. La primera vez que llega el pedido, Cargo apunta en **`Cargo.lock`** qué versión exacta ha venido. Es **el albarán**. A partir de ahí, traerá siempre lo mismo, hasta que tú digas `cargo update`.

- `Cargo.toml` es **lo que pides**, y lo escribes tú.
- `Cargo.lock` es **lo que llegó**, y lo escribe Cargo.

### 8 · ¿De quién te fías?

Cada cajón que pides es **código de un desconocido** que se ejecuta en tu ordenador.

El 20 de agosto de 2026, alguien se hizo con la cuenta del autor de `arrayref`, una biblioteca que usaban cientos de otras, y [publicó una versión nueva](https://blog.rust-lang.org/2026/08/20/supply-chain-attack-on-arrayref/). Solo añadía un proveedor: se llamaba `proc-macro1`. Parece inofensivo, porque hay uno famosísimo que se llama `proc-macro2`. Pero el falso, **al compilar**, descargaba un programa malicioso. Ni siquiera hacía falta ejecutar el tuyo.

La encontraron y la quitaron en **86 minutos**. Los que tenían su albarán guardado y no lo actualizaron en ese rato no recibieron nada.

Así que:

- **Pide poco.** Si son diez líneas, escríbelas tú.
- **Lee el nombre letra a letra**, que las imitaciones se parecen mucho.
- **Guarda `Cargo.lock`** con tu código.

::::{div}
:class: afondo
### 9 · Más clases de llave

Los módulos pueden ir unos dentro de otros, y entonces hay matices. Aquí hay una tienda con una panadería dentro:

```rust
mod tienda {
    pub mod panaderia {
        pub fn pide(barras: i32) -> i32 {
            super::apunta(barras);
            barras * 2
        }
    }

    fn apunta(barras: i32) {
        println!("van {barras}");
    }

    pub use panaderia::pide;
}

fn main() {
    println!("{}", tienda::pide(3));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/22-modulos-5.json","config":{"etiqueta":"pub use","idea":"main no sabe que dentro de la tienda hay una panadería. Ni falta que le hace.","titulo":"Una tienda con una panadería dentro"}}
```

Hay dos cosas nuevas:

- **El de dentro ve lo de fuera.** `apunta` es privada de la tienda, y la panadería la usa con `super::`. El hijo ve las cosas del padre; el padre, del hijo, solo lo que lleve `pub`.
- **`pub use`** pone en tu mostrador algo que se hace en otro sitio. `main` pide en la tienda, y la tienda puede reorganizarse por dentro cuanto quiera.

Y entre el obrador y el mostrador hay un término medio, **`pub(crate)`**: lo puede usar todo tu programa, pero no los que se lleven tu cajón.

### 10 · Dos versiones a la vez

Pides `rand` 0.10. Otra biblioteca que también usas pide `rand` 0.8, y las dos son incompatibles. ¿Quién gana?

Ninguna. **Llegan las dos**, cada una en su cajón, y no se molestan. Hasta puedes pedirlas tú a la vez, si le cambias el nombre a una:

```text
[dependencies]
rand = "0.10"
rand_viejo = { package = "rand", version = "0.8" }
```

El precio es que, para el compilador, son **dos bibliotecas distintas**. Un generador de la vieja no le sirve a una función de la nueva, aunque se llame igual. De ahí sale un error de los que desconciertan, que viene a decir: «esperaba un `Dado`, y me has dado un `Dado`».
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Un módulo es | Un `mod` | Una pareja `.h` y `.c` | Un archivo `.py` |
| Usarlo | `use`: abrevia el nombre | `#include`: copia el texto | `import`: ejecuta el archivo |
| Lo privado | Todo, salvo `pub` | Lo que lleve `static` | Lo que empiece por `_`, y buena fe |
| Pedir bibliotecas | Cargo | Cada uno a su manera | `pip` |

En C, el mostrador es un archivo aparte, el `.h`, y hay que escribirlo a mano. En Python, la puerta del obrador es **un cartel**: `c._x = 2` funciona perfectamente, pero queda feo.
:::

## Conexiones

- **Matemáticas.** Usas el teorema de Pitágoras sin repetir su demostración. El **enunciado** es `pub`, y la **demostración** es privada. Mañana alguien encuentra otra más corta, y tus ejercicios siguen bien. Hasta tienen versiones: corregir una errata es pasar a la 1.0.1; añadir un corolario, a la 1.1.0. Y cambiar las hipótesis es una 2.0.0, porque hay que revisar todo lo que se apoyaba en él.
- **Once líneas.** En marzo de 2016, un programador enfadado [retiró sus bibliotecas](https://en.wikipedia.org/wiki/Npm_left-pad_incident) del almacén de JavaScript. Una se llamaba `left-pad`, tenía **once líneas** y servía para rellenar un texto con espacios. Ese día dejaron de poder instalarse miles de proyectos en todo el mundo. La mayoría ni sabía que la usaba: era el proveedor de un proveedor de un proveedor.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"python","ruta":"/capitulos/modulos","texto":"Aquí import no es un teléfono: es una visita. Ejecuta el archivo entero, de arriba abajo."},
{"libro":"c","ruta":"/capitulos/compilar","texto":"De dónde viene todo esto: #include copia el texto de un archivo dentro de otro. A lo bruto."},
{"libro":"go","ruta":"/capitulos/paquetes","texto":"Sin pub: si el nombre empieza por mayúscula, está en el mostrador; si empieza por minúscula, en el obrador."},
{"libro":"haskell","ruta":"/capitulos/modulos","texto":"Un módulo puede enseñar el nombre de un tipo y callarse cómo está hecho por dentro."}
]}
```

## La grieta

La puerta cerrada te hace libre: puedes cambiar el obrador cuando quieras, y los clientes no se enterarán.

Siempre que las barras **sigan saliendo iguales**.

Cambias la receta un martes por la noche. Compila. Pruebas con tres barras, sale 6 y te vas a dormir. El jueves llama un cliente: con cero barras, el programa se cae. ¿Tienes que probarlo todo a mano, **cada vez que tocas algo**?

## Ejercicios

1. **¿Compila?** Con la hucha del apartado 3, di qué líneas puede escribir `main`:

   ```text
   (a)  h.monedas += 1;
   (b)  let g = Hucha { monedas: 100 };
   (c)  let n = h.cuenta();
   ```

2. **¿Mostrador u obrador?** Escribes el módulo de un cajero automático. ¿A cuáles les pondrías `pub`? `saca`, `cuenta_billetes_que_quedan`, `consulta_saldo`, `abre_la_trampilla`.

3. **¿Cuál traerá Cargo?** En la estantería están la 1.2.0, la 1.2.3, la 1.3.0 y la 2.0.0, y no hay `Cargo.lock`. ¿Cuál llega si pides: (a) `"1.2.3"`; (b) `"=1.2.3"`; (c) `"2"`?

4. **¿Qué número toca?** Tu biblioteca va por la 1.2.3. ¿Cuál será la siguiente si: (a) arreglas un fallo; (b) añades una función; (c) le cambias el nombre a una función `pub`; (d) le cambias el nombre a una función privada?

5. **El local dentro del local.** Este `panaderia.rs` parece perfecto, y `main.rs` empieza por `mod panaderia;`. Pero `panaderia::pide(3)` da un E0425: no encuentra la función. ¿Por qué?

   ```text
   mod panaderia {
       pub fn pide(barras: i32) -> i32 {
           barras * 2
       }
   }
   ```

6. **En mi ordenador funciona.** Le pasas tu proyecto a Luis: los `.rs` y el `Cargo.toml`. A ti te va bien. A él, con el mismo código, le sale otra cosa. ¿Qué se te ha olvidado darle?

::::{div}
:class: afondo
7. **Romper la hucha.** Añádele a la hucha una función `rompe` que devuelva todas las monedas, y que después de usarla **sea imposible** volver a meter una. Pista: capítulo 6.

8. **Una fracción de fiar.** Escribe un módulo `fraccion` con un tipo `Fraccion` de números positivos en el que sea imposible tener un cero en el denominador, y que esté siempre simplificada. Pista: que `nueva` devuelva un `Option<Fraccion>`.
::::

## Solucionario

1. Solo (c). La (a) es un E0616: el campo es privado. La (b) es un E0451, y es más interesante: si no puedes tocar un campo, tampoco puedes **fabricar** una hucha a mano. Hay que pasar por `nueva`.
2. `saca` y `consulta_saldo`. Las otras dos son del obrador: si `abre_la_trampilla` fuese `pub`, nadie volvería a llamar a `saca`.
3. (a) La 1.3.0. (b) La 1.2.3. (c) La 2.0.0.
4. (a) 1.2.4. (b) 1.3.0. (c) 2.0.0: a tus clientes les dejará de compilar. (d) 1.2.4, o ninguna: desde fuera, no ha cambiado nada.
5. Porque el archivo **ya es** el módulo. Al escribir dentro otro `mod panaderia`, ha hecho una panadería dentro de la panadería, y la función está en `panaderia::panaderia::pide`. Sobran la primera línea y la última.
6. **El `Cargo.lock`**. Sin albarán, Cargo le ha traído a Luis las versiones más nuevas que hay hoy, que no son las que te llegaron a ti.

::::{div}
:class: afondo
7. Que `rompe` se quede con la hucha: `self`, sin `&`.

   ```text
   pub fn rompe(self) -> u32 {
       self.monedas
   }
   ```

   Después de `h.rompe()`, la hucha ya no es tuya, y `h.mete(1)` da un E0382. No hay hucha en la que meter nada.

8. Los campos, sin `pub`. La única manera de tener una es pasar por `nueva`, y `nueva` es exigente:

   ```text
   mod fraccion {
       pub struct Fraccion {
           num: u32,
           den: u32,
       }

       impl Fraccion {
           pub fn nueva(num: u32, den: u32) -> Option<Fraccion> {
               if den == 0 {
                   return None;
               }
               let d = mcd(num, den);
               Some(Fraccion { num: num / d, den: den / d })
           }

           pub fn partes(&self) -> (u32, u32) {
               (self.num, self.den)
           }
       }

       fn mcd(a: u32, b: u32) -> u32 {
           if b == 0 { a } else { mcd(b, a % b) }
       }
   }
   ```

   Con 6 y 8 sale $\tfrac{3}{4}$. Y `mcd` se queda en el obrador: es cosa nuestra.
::::
