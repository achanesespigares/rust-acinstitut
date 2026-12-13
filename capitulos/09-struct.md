---
title: "struct y métodos"
subtitle: Tus propios tipos
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

Una promotora construye cien casas iguales. No las piensa de una en una: dibuja **un plano**, que dice qué habitaciones hay y cómo se llama cada una. El plano no es una casa; nadie puede vivir en él. Pero con él se construyen todas las que hagan falta, y cada una tendrá sus muebles y su gente.

Y con una casa se pueden hacer cosas: visitarla, reformarla, venderla. Es lo mismo en las cien.

## La pregunta

El nombre de un alumno es un texto, y su nota, un número. Van siempre juntos, pero son de tipos distintos, y en un array no caben. ¿Se puede **inventar un tipo** que los junte?

## La idea

Sí. Un **`struct`** es un plano: el nombre de un tipo nuevo y la lista de sus **campos**, que son las habitaciones.

```text
struct Alumno {
    nombre: String,
    nota: f64,
}
```

A partir de ahí, `Alumno` es un tipo como los demás. Puede haber variables de tipo `Alumno`, funciones que lo reciben y funciones que lo devuelven. Y cumple las reglas de todos: tiene una dueña, se mueve y se presta.

Lo que se puede hacer con él se escribe en un bloque **`impl`** («implementación»). Son sus **métodos**.

## Construcción

### 1 · El plano y la casa

:::{tip} Predice
Un `String` ocupa 24 bytes en la pila y un `f64`, 8. ¿Cuánto ocupará `ana`?
:::

```rust
struct Alumno {
    nombre: String,
    nota: f64,
}

fn main() {
    let ana = Alumno { nombre: String::from("Ana"), nota: 8.5 };
    println!("{} tiene un {}", ana.nombre, ana.nota);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-1.json","config":{"etiqueta":"struct","idea":"Una sola variable con dos campos dentro, uno detrás de otro.","titulo":"Dos datos que viajan juntos"}}
```

32 bytes, la suma. Las líneas 1 a 4 no ejecutan nada: son el plano. La 7 construye una casa, y hay que decir **qué va en cada habitación**. Si te olvidas de una, no compila: `missing field nota` (E0063).

Para entrar en un campo se usa el punto: `ana.nota` se lee «la nota de Ana».

Por costumbre, los nombres de los tipos empiezan por mayúscula, y los de las variables, por minúscula.

### 2 · Cambiar un campo

```rust
struct Alumno {
    nombre: String,
    nota: f64,
}

fn main() {
    let mut ana = Alumno { nombre: String::from("Ana"), nota: 8.5 };
    ana.nota = 9.0;
    ana.nombre.push_str(" Ruiz");
    println!("{}: {}", ana.nombre, ana.nota);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-2.json","config":{"etiqueta":"ana.nota = …","idea":"Cada campo se puede cambiar por separado, si la variable es mut.","titulo":"Una reforma"}}
```

El `mut` es **de la variable entera**. No se puede decir que la nota cambia y el nombre no: o se puede reformar la casa, o no se puede.

### 3 · Prestarlo

Un `struct` se presta como cualquier dato, con `&`:

```rust
struct Alumno {
    nombre: String,
    nota: f64,
}

fn aprueba(a: &Alumno) -> bool {
    a.nota >= 5.0
}

fn main() {
    let ana = Alumno { nombre: String::from("Ana"), nota: 8.5 };
    if aprueba(&ana) {
        println!("{} aprueba", ana.nombre);
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-3.json","config":{"etiqueta":"&Alumno","idea":"La función recibe 8 bytes: la dirección de la casa. Da igual lo grande que sea.","titulo":"Una visita"}}
```

Aquí ya se ve la ventaja. La función pide **un** dato, no dos, y no hay forma de pasarlos en el orden equivocado. Si mañana un alumno tiene también edad, grupo y correo, la firma de `aprueba` no cambia.

### 4 · Métodos

`aprueba` solo tiene sentido con alumnos. Lo natural es que forme parte del tipo, y eso es un **método**:

```rust
struct Alumno {
    nombre: String,
    nota: f64,
}

impl Alumno {
    fn aprueba(&self) -> bool {
        self.nota >= 5.0
    }

    fn sube(&mut self, puntos: f64) {
        self.nota += puntos;
    }
}

fn main() {
    let mut luis = Alumno { nombre: String::from("Luis"), nota: 4.5 };
    luis.sube(1.0);
    let si = luis.aprueba();
    println!("¿Aprueba {}? {si}", luis.nombre);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-4.json","config":{"etiqueta":"impl","idea":"self es el alumno con el que se llama al método. Y delante se dice cómo se recibe.","titulo":"Luis y el punto que faltaba"}}
```

Se llaman con un punto, `luis.aprueba()`, y dentro el alumno se llama siempre **`self`** («uno mismo»). Lo que lleva delante es justo lo que aprendiste en el capítulo 7:

| Se escribe | Qué hace con la casa | Después, ¿sigue siendo tuya? |
|---|---|---|
| `&self` | La visita | Sí, igual que estaba |
| `&mut self` | La reforma | Sí, quizá cambiada |
| `self` | Se la queda | No |

Con solo leer la firma ya sabes qué le puede pasar a tu dato. Y al llamar no hace falta escribir el `&`: en `luis.sube(1.0)`, Rust pone el `&mut` por ti.

### 5 · Fabricar alumnos

Dentro de `impl` también caben funciones **sin** `self`. No necesitan un alumno: lo crean.

```rust
struct Alumno {
    nombre: String,
    nota: f64,
}

impl Alumno {
    fn nuevo(nombre: &str) -> Alumno {
        Alumno { nombre: String::from(nombre), nota: 0.0 }
    }
}

fn main() {
    let ana = Alumno::nuevo("Ana");
    println!("{}: {}", ana.nombre, ana.nota);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-5.json","config":{"etiqueta":"Alumno::nuevo","idea":"Se construye dentro de la función y se entrega hecho. Quien llama pasa a ser el dueño.","titulo":"Una casa recién construida"}}
```

Se llaman con el nombre del tipo y `::`, porque todavía no hay ningún alumno al que ponerle el punto. Y esto ya lo conocías: `String::from` es exactamente eso, una función del tipo `String` que fabrica uno.

Fíjate en las dos costumbres del capítulo 8: para leer el nombre, pide un `&str`; para guardarlo, lo convierte en `String`.

### 6 · Un método que se lo queda

```rust
struct Alumno {
    nombre: String,
    nota: f64,
}

impl Alumno {
    fn diploma(self) -> String {
        self.nombre
    }
}

fn main() {
    let ana = Alumno { nombre: String::from("Ana"), nota: 8.5 };
    println!("{}", ana.nota);
    let texto = ana.diploma();
    println!("{texto}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-6.json","config":{"etiqueta":"self","idea":"Sin &, el método se queda la casa entera. Saca de ella lo que quiere y lo demás se tira.","titulo":"Un alumno que se gradúa"}}
```

Con `self` a secas, la casa se **vende**. `diploma` pasa a ser la dueña, se lleva el nombre y lo demás desaparece con su marco. Después de la línea 15, `ana` ya no existe, y usarla sería un E0382.

Sirve para lo que solo se puede hacer una vez: enviar un mensaje, cerrar un archivo, acabar una partida. El compilador garantiza que nadie lo hace dos veces.

### 7 · Llevarse un mueble

¿Y si alguien saca un solo campo?

:::{tip} Predice
Después de la línea 8, ¿se puede usar `ana.nota`? ¿Y `ana.nombre`?
:::

```rust
struct Alumno {
    nombre: String,
    nota: f64,
}

fn main() {
    let ana = Alumno { nombre: String::from("Ana"), nota: 8.5 };
    let nombre = ana.nombre;
    println!("{nombre} tiene un {}", ana.nota);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-7.json","config":{"etiqueta":"a medias","idea":"Solo se ha movido un campo. El compilador lleva la cuenta de cada uno por separado.","titulo":"Una casa sin sofá"}}
```

`ana.nota` sí, porque sigue ahí. `ana.nombre` no, porque se ha movido. Y tampoco `ana` entera: no se puede prestar ni vender una casa a la que le falta algo (E0382).

Si solo querías leer el nombre, la solución es la de siempre, pedirlo prestado: `let nombre = &ana.nombre;`.

### 8 · Lo que se aprende solo

Un tipo tuyo no sabe hacer casi nada. Ni siquiera se puede escribir: `println!("{ana}")` da un E0277, porque el compilador no sabe **cómo** quieres que se vea un alumno. Pero hay cosas tan normales que sabe hacerlas él, si se lo pides:

```rust
#[derive(Debug, Clone)]
struct Alumno {
    nombre: String,
    nota: f64,
}

fn main() {
    let ana = Alumno { nombre: String::from("Ana"), nota: 8.5 };
    let copia = ana.clone();
    println!("{copia:?}");
    println!("{} y {}", ana.nombre, ana.nota);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-8.json","config":{"etiqueta":"derive","idea":"La primera línea le pide al compilador que escriba por ti dos habilidades.","titulo":"Dos habilidades de regalo"}}
```

**`derive`** («deduce») va delante del `struct`:

- **`Clone`** le enseña a copiarse entero, con `ana.clone()`. Clona campo por campo: por eso aparece otro bloque en el montón.
- **`Debug`** le enseña a escribirse, con `{:?}` en lugar de `{}`. Es para quien programa, no para el público. Con `{:#?}` sale en varias líneas.

Cómo enseñarle las demás, a mano, lo verás en el capítulo 14.

::::{div}
:class: afondo
### 9 · Los huecos

`Mezcla` tiene 1 + 4 + 1 = 6 bytes de datos. ¿Cuánto ocupa?

```rust
struct Mezcla {
    a: u8,
    b: u32,
    c: u8,
}

fn main() {
    let m = Mezcla { a: 1, b: 2, c: 3 };
    println!("{} {} {}", m.a, m.b, m.c);
    println!("{} bytes", size_of::<Mezcla>());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-9.json","config":{"etiqueta":"+4, +0, +5","idea":"El número gris dice a cuántos bytes del principio está cada campo. No van en el orden del plano.","titulo":"Muebles recolocados"}}
```

Ocho. Un `u32` tiene que empezar en una dirección múltiplo de 4, porque así el procesador lo lee de un golpe. Si los campos fueran en el orden escrito, harían falta tres bytes de hueco después de `a` y otros tres al final: 12 en total. Es lo que hace C, que respeta tu orden.

Rust se reserva el derecho a **recolocar los muebles**. Ha puesto primero `b` y después los dos pequeños, y se ha ahorrado un tercio. Por eso no puedes contar con el orden. Si lo necesitas, por ejemplo para entenderte con un programa en C, se pide con `#[repr(C)]`.

### 10 · Dos números que no se mezclan

Un `struct` puede no tener nombres en los campos. Con uno solo, sirve para algo muy valioso: **darle significado a un número**.

```rust
struct Metros(f64);
struct Pies(f64);

fn salta(altura: Metros) {
    println!("Salto {} metros", altura.0);
}

fn main() {
    let liston = Pies(6.0);
    salta(liston);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-10.json","config":{"etiqueta":"E0308","idea":"Por dentro, los dos son un f64. Para el compilador, son tan distintos como un texto y un número.","titulo":"Seis pies no son seis metros"}}
```

Un `Metros` ocupa lo mismo que un `f64` y es igual de rápido. Solo existe en tierra, para que el compilador te avise.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| El plano | `struct Alumno { nombre: String, nota: f64 }` | `struct alumno { char *nombre; double nota; };` | `class Alumno:` y su `__init__` |
| Olvidarse de un campo | No compila | Compila, y vale 0 | Falla al ejecutar |
| Un método | `fn aprueba(&self)`, dentro de `impl` | No hay: una función que recibe un puntero | `def aprueba(self):` |
| ¿Dice si cambia el dato? | Sí: `&self` o `&mut self` | Si alguien puso `const` | No |
| `b = a` | Mueve `a` | Copia todos los campos | Otro nombre para lo mismo |
| Orden en la memoria | Lo elige el compilador | El que escribas | No se ve |

Comprobado con Rust 1.100, GCC 13 y Python 3.13.
:::

## Conexiones

- **Espacio.** En 1999, la NASA perdió la sonda *Mars Climate Orbiter* al llegar a Marte. Un programa en tierra daba los datos de empuje en unidades inglesas, y el que los usaba [los esperaba en unidades métricas](https://llis.nasa.gov/llis_lib/pdf/1009464main1_0641-mr.pdf). Los dos eran números, y nadie se dio cuenta. Es el apartado 10.
- **Matemáticas.** Un `struct` con un `String` y un `f64` es un producto cartesiano: todas las parejas (texto, número). Como un punto del plano, $(x, y)$, es una pareja de $\mathbb{R} \times \mathbb{R}$.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/capitulos/struct","texto":"El mismo `struct`, sin métodos. Allí se ven los huecos entre los campos, porque el orden lo mandas tú."},
{"libro":"julia","ruta":"/capitulos/tipos-propios","texto":"Los métodos no viven dentro del tipo, y pueden elegirse mirando el tipo de todos los datos a la vez."},
{"libro":"cpp","ruta":"/capitulos/clases","texto":"`struct` y `class` son casi lo mismo, y hay un método especial que se ejecuta cuando el objeto desaparece."},
{"libro":"go","ruta":"/capitulos/struct","texto":"Muy parecido a Rust: planos por un lado, métodos por otro, y ninguna clase."}
]}
```

## La grieta

El `Alumno` guarda su nombre en un `String`, que es suyo. Pero si el nombre ya está en otro sitio, ¿para qué copiarlo? Bastaría con **apuntarlo prestado**: `nombre: &str`. Al intentarlo, el compilador contesta algo muy raro:

```text
error[E0106]: missing lifetime specifier
 --> programa.rs:2:13
  |
2 |     nombre: &str,
  |             ^ expected named lifetime parameter
```

«Falta decir el **tiempo de vida**». ¿La vida de quién?

## Ejercicios

1. **Rectángulos.** Escribe un `struct Rectangulo` con `ancho` y `alto`, de tipo `f64`, y un método `area`. ¿Cuánto da uno de 3 por 4?

2. **¿Qué `self`?** Para cada método de `Rectangulo`, elige entre `&self`, `&mut self` y `self`: (a) `es_cuadrado`, que dice si sus lados son iguales; (b) `gira`, que intercambia el ancho y el alto; (c) `recorta`, que lo corta en dos y devuelve los trozos: el original ya no existe.

3. **Una palabra.** Esta línea falla con un E0594, `cannot assign to ana.nota`. ¿Qué le falta al programa?

   ```text
   let ana = Alumno { nombre: String::from("Ana"), nota: 8.5 };
   ana.nota = 9.0;
   ```

4. **¿Compila?** En todos, antes se ha creado `ana`, de tipo `Alumno`.

   ```text
   // (a)
   let otra = ana;
   println!("{}", ana.nota);

   // (b)
   let n = ana.nota;
   println!("{} {n}", ana.nombre);

   // (c)
   let n = &ana.nombre;
   println!("{n} {}", ana.nombre);
   ```

5. **El banco.** Escribe un `struct Cuenta` con un `saldo: i32`, y dos métodos: `ingresa(&mut self, euros: i32)` y `retira(&mut self, euros: i32) -> bool`. El segundo devuelve `false`, sin tocar nada, si no hay bastante dinero.

6. **Cuadrados.** Añade a `Rectangulo` una función `cuadrado(lado: f64) -> Rectangulo`. ¿Cómo se llama desde `main`? ¿Por qué no lleva `self`?

::::{div}
:class: afondo
7. **Hacer sitio.** ¿Cuántos bytes ocupa este `struct` en C, en el orden escrito? ¿Y en Rust? Un `u64` tiene que empezar en un múltiplo de 8, y un `u32`, en uno de 4; el tamaño total es múltiplo del campo mayor.

   ```text
   struct A {
       a: u8,
       b: u64,
       c: u8,
       d: u32,
   }
   ```

8. **Fracciones.** Escribe un `struct Fraccion` con `num` y `den`, y un método `suma(&self, otra: &Fraccion) -> Fraccion`. Comprueba que 1/2 + 1/3 da 5/6. ¿Por qué `otra` se recibe prestada?
::::

## Solucionario

1. Da 12:

   ```text
   struct Rectangulo {
       ancho: f64,
       alto: f64,
   }

   impl Rectangulo {
       fn area(&self) -> f64 {
           self.ancho * self.alto
       }
   }

   fn main() {
       let r = Rectangulo { ancho: 3.0, alto: 4.0 };
       println!("{}", r.area());
   }
   ```

2. (a) `&self`: solo mira. (b) `&mut self`: lo cambia. (c) `self`: se lo queda.
3. El `mut`: `let mut ana`. Sin él, ninguno de sus campos puede cambiar.
4. (a) No: se ha movido la casa entera, aunque la nota sea solo un número (E0382). (b) Sí: un `f64` se copia, así que `ana` queda completa. (c) Sí: son dos visitas.
5. El `if` es la expresión final, y vale `true` o `false`:

   ```text
   struct Cuenta {
       saldo: i32,
   }

   impl Cuenta {
       fn ingresa(&mut self, euros: i32) {
           self.saldo += euros;
       }

       fn retira(&mut self, euros: i32) -> bool {
           if euros > self.saldo {
               false
           } else {
               self.saldo -= euros;
               true
           }
       }
   }

   fn main() {
       let mut c = Cuenta { saldo: 50 };
       c.ingresa(20);
       println!("{} {}", c.retira(100), c.saldo);
       println!("{} {}", c.retira(30), c.saldo);
   }
   ```

   Escribe `false 70` y `true 40`.

6. Se llama `Rectangulo::cuadrado(5.0)`. No lleva `self` porque todavía no hay ningún rectángulo: precisamente lo está creando.

   ```text
   fn cuadrado(lado: f64) -> Rectangulo {
       Rectangulo { ancho: lado, alto: lado }
   }
   ```

::::{div}
:class: afondo
7. En C, 24: `a` en el 0, siete bytes de hueco, `b` en el 8, `c` en el 16, tres de hueco y `d` en el 20. En Rust, 16: poniendo primero `b`, después `d` y al final los dos pequeños, solo sobran dos bytes.

8. Se recibe prestada porque para sumar basta con mirarla. Así, las dos fracciones se pueden seguir usando.

   ```text
   struct Fraccion {
       num: i32,
       den: i32,
   }

   impl Fraccion {
       fn suma(&self, otra: &Fraccion) -> Fraccion {
           Fraccion {
               num: self.num * otra.den + otra.num * self.den,
               den: self.den * otra.den,
           }
       }
   }

   fn main() {
       let a = Fraccion { num: 1, den: 2 };
       let b = Fraccion { num: 1, den: 3 };
       let s = a.suma(&b);
       println!("{}/{}", s.num, s.den);
   }
   ```
::::
