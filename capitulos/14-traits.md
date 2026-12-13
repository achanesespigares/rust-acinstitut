---
title: "Traits y genéricos"
subtitle: Una función para muchos tipos
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

Una empresa de reparto pone un anuncio: «Se busca conductor. **Imprescindible carné de conducir**».

No dice si tiene que ser alta o bajo, de aquí o de fuera. Le da igual quién sea; solo le importa **lo que sabe hacer**. Y no tiene que examinar a nadie: si traes el carné, es que alguien ya comprobó que sabes.

## La pregunta

Una función que diga cuál es el mayor de dos enteros es fácil. Pero si la quieres para decimales, hay que escribirla otra vez. Y otra para los textos:

```text
fn mayor_entero(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
fn mayor_real(a: f64, b: f64) -> f64 { if a > b { a } else { b } }
fn mayor_texto<'a>(a: &'a str, b: &'a str) -> &'a str { if a > b { a } else { b } }
```

Son tres copias de la misma idea. ¿Se puede escribir **una sola vez**?

## La idea

Sí, con dos piezas que van juntas.

Un **genérico** es un tipo sin decidir: en lugar de `i32` se escribe **`T`**, «el que sea». Es el puesto de trabajo del anuncio, que todavía no tiene nombre.

Un **trait** es el carné: una lista de cosas que un tipo **sabe hacer**. Comparar, sumar, escribirse en la terminal…

Y la firma de la función es el anuncio: `fn mayor<T: PartialOrd>` se lee «se busca un tipo `T`; imprescindible, saber compararse».

## Construcción

### 1 · Un tipo cualquiera

:::{tip} Predice
Se cambia `i32` por `T` en todas partes. ¿Compilará?
:::

```rust
fn mayor<T>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}

fn main() {
    println!("{}", mayor(7, 9));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-1.json","config":{"etiqueta":"E0369","idea":"Si T puede ser cualquier cosa, también puede ser algo que no se sepa comparar.","titulo":"Se busca a quien sea","traduce":{"T":"de esto solo se sabe que es de un tipo `T`, el que sea","binary operation `>` cannot be applied to type `T`":"no se sabe hacer `>` con un tipo `T`"}}}
```

No. El `<T>` de detrás del nombre es lo que declara el genérico: «en esta función hay un tipo `T`». Pero el anuncio no pide nada, y podría presentarse cualquiera. ¿Qué es mayor, un alumno o un semáforo?

### 2 · Pedir el carné

El que hace falta para usar `>` y `<` se llama **`PartialOrd`**:

```rust
fn mayor<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}

fn main() {
    let uno = mayor(7, 9);
    let otro = mayor("sol", "mar");
    println!("{uno} {otro}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-2.json","config":{"etiqueta":"T: PartialOrd","idea":"La misma función, con enteros y con textos. Mira el nombre que tiene en cada llamada.","titulo":"Imprescindible, saber comparar"}}
```

Los enteros traen el carné y los textos también: se comparan como en un diccionario. Y fíjate en los marcos: la primera vez se llama `mayor<i32>` y la segunda, `mayor<&str>`. **Son dos funciones distintas**. El compilador ha escrito las copias por ti.

### 3 · Inventar un carné

Los traits también se inventan. Se hace en tres pasos: decir qué hay que saber, demostrar quién lo sabe y pedirlo.

```rust
trait Figura {
    fn area(&self) -> f64;
}

struct Cuadrado {
    lado: f64,
}

struct Circulo {
    radio: f64,
}

impl Figura for Cuadrado {
    fn area(&self) -> f64 {
        self.lado * self.lado
    }
}

impl Figura for Circulo {
    fn area(&self) -> f64 {
        3.14 * self.radio * self.radio
    }
}

fn botes<T: Figura>(f: &T) -> f64 {
    f.area() / 8.0
}

fn main() {
    let suelo = Cuadrado { lado: 4.0 };
    let mesa = Circulo { radio: 2.0 };
    let a = botes(&suelo);
    let b = botes(&mesa);
    println!("{a} y {b} botes de pintura");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-3.json","config":{"etiqueta":"impl … for","idea":"botes no sabe qué figura es. Solo sabe que se le puede preguntar el área.","titulo":"Pintar lo que sea"}}
```

1. **`trait Figura`** es el examen: para tener este carné hay que saber decir el área.
2. **`impl Figura for Cuadrado`** es aprobarlo: así la calcula un cuadrado.
3. **`T: Figura`** es pedirlo.

`botes` está escrita para cualquier figura. Si mañana inventas el triángulo, le sacas el carné y funciona, sin tocar una línea de `botes`.

Para casos sencillos hay una forma más corta de pedirlo: `fn botes(f: &impl Figura) -> f64`. Significa lo mismo.

### 4 · Sin carné

```rust
trait Figura {
    fn area(&self) -> f64;
}

struct Linea {
    largo: f64,
}

fn botes<T: Figura>(f: &T) -> f64 {
    f.area() / 8.0
}

fn main() {
    let raya = Linea { largo: 3.0 };
    println!("{}", botes(&raya));
    println!("{}", raya.largo);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-4.json","config":{"etiqueta":"E0277","idea":"No basta con parecerse. Alguien tiene que haber escrito el impl.","titulo":"Una raya no es una figura"}}
```

El error E0277 ya te ha salido varias veces en este libro. Ahora sabes leerlo: **a este tipo le falta un carné**.

### 5 · Lo que viene de serie

Un trait puede traer ya hecho algún método. Quien se saca el carné lo tiene gratis, y si quiere, lo cambia:

```rust
trait Saluda {
    fn nombre(&self) -> String;

    fn saluda(&self) {
        println!("Hola, soy {}", self.nombre());
    }
}

struct Persona;
struct Robot;

impl Saluda for Persona {
    fn nombre(&self) -> String {
        String::from("Ana")
    }
}

impl Saluda for Robot {
    fn nombre(&self) -> String {
        String::from("R2")
    }

    fn saluda(&self) {
        println!("Bip bip");
    }
}

fn main() {
    Persona.saluda();
    Robot.saluda();
    println!("{}", Robot.nombre());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-5.json","config":{"etiqueta":"de serie","idea":"La persona usa el saludo que viene con el carné. El robot ha escrito el suyo.","titulo":"Dos maneras de saludar"}}
```

`nombre` es obligatorio: no trae nada escrito. `saluda`, no. (Y sí, un `struct` puede no tener ningún campo: ocupa cero bytes.)

### 6 · Los carnés de toda la vida

Rust trae muchos, y llevas todo el libro usándolos:

| Carné | Qué sabe hacer quien lo tiene | Lo has visto en |
|---|---|---|
| `Debug` | Escribirse con `{:?}` | Capítulo 9 |
| `Display` | Escribirse con `{}` | Todas partes |
| `Clone` | Copiarse con `.clone()` | Capítulo 6 |
| `Copy` | Copiarse solo, sin moverse | Capítulo 6 |
| `PartialEq` | Compararse con `==` | Capítulo 4 |
| `PartialOrd` | Compararse con `<` y `>` | Capítulo 4 |
| `From` | Fabricarse a partir de otra cosa | `String::from` |

Casi todos se consiguen con `#[derive(…)]`, que es como una **academia**: te saca el carné sin que estudies. Pero `Display` no. ¿Cómo quieres que se vea un alumno? Eso solo lo sabes tú:

```rust
use std::fmt;

struct Alumno {
    nombre: String,
    nota: f64,
}

impl fmt::Display for Alumno {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} ({})", self.nombre, self.nota)
    }
}

fn main() {
    let ana = Alumno { nombre: String::from("Ana"), nota: 8.5 };
    println!("{ana}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-6.json","config":{"etiqueta":"Display","idea":"Al llegar al {}, println! llama a tu función y le deja escribir.","titulo":"Un alumno que se presenta"}}
```

La primera línea del método es siempre igual; se copia y ya está. `write!` es como `println!`, pero en lugar de escribir en la terminal escribe en `f`, que es donde le han dicho.

### 7 · Hasta las sumas

¿Qué es `a + b`? Para Rust, un método. El signo `+` llama a `add`, del trait **`Add`**, y quien tenga ese carné se puede sumar:

```rust
use std::ops::Add;

struct Punto {
    x: i32,
    y: i32,
}

impl Add for Punto {
    type Output = Punto;

    fn add(self, otro: Punto) -> Punto {
        Punto { x: self.x + otro.x, y: self.y + otro.y }
    }
}

fn main() {
    let a = Punto { x: 1, y: 2 };
    let b = Punto { x: 10, y: 20 };
    let c = a + b;
    println!("({}, {})", c.x, c.y);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-7.json","config":{"etiqueta":"Add","idea":"El + de la línea 19 es una llamada a una función como otra cualquiera.","titulo":"Sumar dos puntos"}}
```

La línea `type Output` dice de qué tipo es el resultado. Podría ser otro: restar dos fechas no da una fecha, sino un número de días.

### 8 · El carné que le falta a `f64`

Con esto se resuelve el misterio del capítulo anterior. Un decimal no puede ser clave de un `HashMap`. Y tampoco se puede ordenar una lista de decimales con `sort`:

```rust
fn main() {
    let mut notas = vec![7.5, 9.0, 5.0];
    notas.sort();
    println!("{notas:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-8.json","config":{"etiqueta":"E0277","idea":"sort pide un carné más exigente que PartialOrd: Ord, el de quien siempre sabe decidir.","titulo":"Tres notas sin ordenar"}}
```

La culpa es de un valor muy raro, `NaN` («no es un número»), que es lo que da, por ejemplo, `0.0 / 0.0`. `NaN` **no es igual a nada, ni a sí mismo**, y tampoco es mayor ni menor que nada. ¿Dónde se pondría en una lista ordenada?

Por eso hay dos carnés. **`PartialOrd`** es «sé comparar, casi siempre», y **`Ord`**, «siempre». Lo mismo pasa con `PartialEq` y `Eq`. A `f64` solo se le da el primero de cada pareja.

Si sabes que no hay ningún `NaN`, se ordena así: `notas.sort_by(f64::total_cmp)`.

::::{div}
:class: afondo
### 9 · Lo que cuesta un genérico

Nada. En el apartado 2, el compilador ha escrito dos funciones, `mayor<i32>` y `mayor<&str>`, cada una a medida de su tipo. Cuando el programa se ejecuta, no queda ni rastro de la `T`: es tan rápido como si las hubieras escrito tú.

Se llama **monomorfización**, «darle una sola forma». El precio se paga en tierra: más trabajo para el compilador y un programa algo más largo. Lo mediremos en el capítulo 18.

### 10 · Una lista de cosas distintas

Con un genérico, cada llamada tiene **un** tipo. Pero ¿y una lista con un cuadrado **y** un círculo? Un array tiene que ser todo del mismo tipo, y miden distinto.

La solución es guardar préstamos a «algo que tenga el carné», **`&dyn Figura`**:

```rust
trait Figura {
    fn area(&self) -> f64;
}

struct Cuadrado {
    lado: f64,
}

struct Circulo {
    radio: f64,
}

impl Figura for Cuadrado {
    fn area(&self) -> f64 {
        self.lado * self.lado
    }
}

impl Figura for Circulo {
    fn area(&self) -> f64 {
        3.14 * self.radio * self.radio
    }
}

fn main() {
    let suelo = Cuadrado { lado: 4.0 };
    let mesa = Circulo { radio: 2.0 };
    let lista: [&dyn Figura; 2] = [&suelo, &mesa];
    for f in lista {
        println!("{}", f.area());
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-9.json","config":{"etiqueta":"dyn","idea":"Un préstamo con dos direcciones: dónde está la figura y dónde están sus métodos.","titulo":"Un cuadrado y un círculo en la misma lista"}}
```

`dyn` es de «dinámico». Un `&dyn Figura` ocupa 16 bytes: además de la dirección del dato lleva la de una tabla con los métodos de su tipo. En cada vuelta, el programa mira en la tabla a qué `area` hay que llamar. Cuesta un poco más, porque se decide **en el aire**.

La regla: genéricos por costumbre, y `dyn` cuando de verdad haya que mezclar.

### 11 · No se falsifican carnés

¿Y si quieres que los `Vec` se escriban con `{}`? El trait es de Rust y el tipo, también. No te deja (E0117). Para escribir un `impl`, **uno de los dos tiene que ser tuyo**.

Parece un capricho, pero evita un lío. Si tu programa usa dos bibliotecas y cada una dice cómo se escribe un `Vec`, ¿a cuál se hace caso?

Siempre queda la solución del capítulo 9: un `struct` tuyo con el `Vec` dentro.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Una función para varios tipos | `fn mayor<T: PartialOrd>` | Con `void *` y un puntero a función, como `qsort` | Cualquiera: los tipos no se dicen |
| ¿Dónde pone lo que tiene que saber hacer? | En la firma | En ningún sitio | En la documentación, si alguien la escribió |
| Darle algo que no sabe hacerlo | No compila | Compila, y puede pasar cualquier cosa | `TypeError` al ejecutar |
| Enseñarle a escribirse | `impl Display` | Una función aparte | `__str__` |
| Enseñarle a sumarse | `impl Add` | No se puede | `__add__` |

Comprobado con Rust 1.100, GCC 13 y Python 3.13.
:::

## Conexiones

- **Matemáticas.** Un **espacio vectorial** es cualquier conjunto en el que se sabe sumar y multiplicar por números cumpliendo unas reglas. Lo son los vectores, los polinomios y las matrices, y un teorema demostrado para espacios vectoriales vale para todos, sin repetirlo. Es exactamente un genérico: `fn teorema<T: EspacioVectorial>`.
- **La letra pequeña.** Hay una diferencia. El compilador comprueba que has escrito la suma, pero no que sea asociativa. Las reglas de un trait son una **promesa** tuya. `f64` no tiene `Eq` precisamente porque Rust se la toma en serio.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"lean","ruta":"/capitulos/ring","texto":"Allí sí se comprueban las reglas: para decir que algo es un anillo hay que demostrarlo. Y entonces `ring` vale para todos."},
{"libro":"julia","ruta":"/capitulos/despacho-multiple","texto":"También elige la función según el tipo. Pero mirando el de todos los datos a la vez, y sin pedir ningún carné."},
{"libro":"haskell","ruta":"/capitulos/clases","texto":"De aquí vienen los traits. Se llaman clases de tipos, y fueron los primeros."},
{"libro":"go","ruta":"/capitulos/interfaces","texto":"Los carnés se dan solos: si un tipo tiene los métodos, ya lo tiene, sin decirlo."}
]}
```

## La grieta

Ya sabes escribir una función para muchos **tipos**. Ahora mira estas tres:

```text
fn aprobadas(notas: &[i32]) -> Vec<i32>   // las que son 5 o más
fn altas(notas: &[i32]) -> Vec<i32>       // las que pasan de 8
fn pares(notas: &[i32]) -> Vec<i32>       // las que son pares
```

Los tipos son los mismos. Todo es lo mismo, menos **una condición**. ¿Se puede escribir una sola función y darle la condición, como quien le da un número?

## Ejercicios

1. **¿Qué carné?** Para cada cosa que una función hace con un `T`, di qué trait hay que pedirle: (a) `a > b`; (b) `println!("{a}")`; (c) `a.clone()`; (d) `a == b`; (e) `a + b`.

2. **El menor.** Escribe `menor`, genérica, y pruébala con dos enteros, dos decimales y dos `char`.

3. **Un punto bien escrito.** Haz que un `struct Punto { x: i32, y: i32 }` se escriba con `{}` como `(3, 4)`.

4. **¿Compila?** Con la función `mayor` del apartado 2:

   ```text
   (a)  mayor(7, 2.5)
   (b)  mayor(String::from("sol"), String::from("mar"))
   (c)  mayor('a', 'z')
   (d)  mayor(Punto { x: 1, y: 2 }, Punto { x: 3, y: 4 })
   ```

5. **Animales.** Escribe un `trait Animal` con un método obligatorio, `sonido`, que devuelva un `&str`, y otro de serie, `habla`, que lo escriba dos veces. Dáselo a un `Perro` y a un `Gato`.

6. **La academia.** Este programa no compila. Arréglalo añadiendo **una línea**.

   ```text
   struct Punto {
       x: i32,
       y: i32,
   }

   fn main() {
       let a = Punto { x: 1, y: 2 };
       let b = Punto { x: 1, y: 2 };
       println!("{}", a == b);
   }
   ```

::::{div}
:class: afondo
7. **Sumar lo que sea.** Escribe `suma<T>(lista: &[T], cero: T) -> T`, que sume una lista de lo que sea. ¿Qué dos traits hacen falta? Pista: uno se pide así, `Add<Output = T>`.

8. **Un grupo.** En Matemáticas, un grupo es un conjunto con una operación, un elemento neutro y un inverso para cada elemento. Escribe un `trait Grupo` con tres métodos, `neutro() -> Self`, `opera(&self, otro: &Self) -> Self` e `inverso(&self) -> Self`, y dáselo a un `struct Hora(u32)`, las horas de un reloj de 12. Después escribe `potencia`, genérica, que opere un elemento consigo mismo `n` veces. ¿Qué hora es si se suma cinco horas, tres veces? ¿Qué parte de la definición de grupo **no** comprueba el compilador?
::::

## Solucionario

1. (a) `PartialOrd`. (b) `Display`. (c) `Clone`. (d) `PartialEq`. (e) `Add`.
2. Da `3`, `2.5` y `a`:

   ```text
   fn menor<T: PartialOrd>(a: T, b: T) -> T {
       if a < b {
           a
       } else {
           b
       }
   }

   fn main() {
       println!("{} {} {}", menor(7, 3), menor(2.5, 8.0), menor('a', 'z'));
   }
   ```

3. Con `write!`:

   ```text
   use std::fmt;

   struct Punto {
       x: i32,
       y: i32,
   }

   impl fmt::Display for Punto {
       fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
           write!(f, "({}, {})", self.x, self.y)
       }
   }

   fn main() {
       println!("{}", Punto { x: 3, y: 4 });
   }
   ```

4. (a) No: `a` y `b` son los dos del mismo tipo `T`, y aquí hay un entero y un decimal (E0308). (b) Sí, y los dos textos se mueven a la función. (c) Sí. (d) No: `Punto` no tiene `PartialOrd` (E0277).
5. Escribe `guau guau` y `miau miau`:

   ```text
   trait Animal {
       fn sonido(&self) -> &str;

       fn habla(&self) {
           println!("{0} {0}", self.sonido());
       }
   }

   struct Perro;
   struct Gato;

   impl Animal for Perro {
       fn sonido(&self) -> &str {
           "guau"
       }
   }

   impl Animal for Gato {
       fn sonido(&self) -> &str {
           "miau"
       }
   }

   fn main() {
       Perro.habla();
       Gato.habla();
   }
   ```

6. A `Punto` le falta `PartialEq` (E0369). La línea, encima del `struct`, es `#[derive(PartialEq)]`. Dos puntos son iguales si lo son todos sus campos, y escribe `true`.

::::{div}
:class: afondo
7. `Add`, para sumar, y `Copy`, para poder sacar los números de la lista sin moverlos. Escribe `6` y `4`.

   ```text
   use std::ops::Add;

   fn suma<T: Add<Output = T> + Copy>(lista: &[T], cero: T) -> T {
       let mut total = cero;
       for x in lista {
           total = total + *x;
       }
       total
   }

   fn main() {
       println!("{}", suma(&[1, 2, 3], 0));
       println!("{}", suma(&[1.5, 2.5], 0.0));
   }
   ```

8. Las tres. El compilador no comprueba que la operación sea asociativa, ni que el neutro y el inverso lo sean de verdad. Eso tienes que demostrarlo tú.

   ```text
   trait Grupo {
       fn neutro() -> Self;
       fn opera(&self, otro: &Self) -> Self;
       fn inverso(&self) -> Self;
   }

   struct Hora(u32);

   impl Grupo for Hora {
       fn neutro() -> Hora {
           Hora(0)
       }

       fn opera(&self, otro: &Hora) -> Hora {
           Hora((self.0 + otro.0) % 12)
       }

       fn inverso(&self) -> Hora {
           Hora((12 - self.0) % 12)
       }
   }

   fn potencia<G: Grupo>(g: &G, n: u32) -> G {
       let mut r = G::neutro();
       for _ in 0..n {
           r = r.opera(g);
       }
       r
   }

   fn main() {
       let cinco = Hora(5);
       println!("{}", potencia(&cinco, 3).0);
       println!("{}", cinco.inverso().0);
   }
   ```
::::
