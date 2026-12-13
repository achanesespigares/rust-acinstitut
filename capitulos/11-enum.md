---
title: "enum y match"
subtitle: Una cosa o la otra
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

En un centro de Correos hay una máquina que clasifica paquetes. Cada paquete lleva **una etiqueta**: carta, frágil o urgente. La máquina la lee y lo manda por su rampa.

El día que Correos inventa una etiqueta nueva, hay que montar otra rampa. Y lo peor que puede pasar es que nadie se acuerde: el primer paquete con esa etiqueta llega a la máquina, y la máquina no sabe qué hacer con él.

Ahora imagina una máquina que **no arranca si falta una rampa**.

## La pregunta

Un `struct` dice «y»: un alumno tiene un nombre **y** una nota. Pero un semáforo está en rojo, en ámbar **o** en verde. ¿Qué tipo es ese?

Se podría usar un número: 0, 1 y 2. Pero ¿qué color es el 7? Cualquier parte del programa podría escribirlo, y nadie se quejaría.

## La idea

Un **`enum`** («enumeración») es la lista completa de las etiquetas posibles. Cada una se llama **variante**.

```text
enum Semaforo {
    Rojo,
    Ambar,
    Verde,
}
```

Un `Semaforo` es siempre **una** de las tres, y nunca otra cosa. No hay ningún 7.

Y la máquina es **`match`**, que ya conoces del capítulo 4: mira la etiqueta y toma la rampa que toca. Si falta alguna rampa, el programa no compila.

## Construcción

### 1 · Una lista cerrada

:::{tip} Predice
¿Cuántos bytes hacen falta para guardar un color, si solo hay tres?
:::

```rust
enum Semaforo {
    Rojo,
    Ambar,
    Verde,
}

fn main() {
    for luz in [Semaforo::Rojo, Semaforo::Ambar, Semaforo::Verde] {
        match luz {
            Semaforo::Rojo => println!("Para"),
            Semaforo::Ambar => println!("Cuidado"),
            Semaforo::Verde => println!("Pasa"),
        }
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/11-enum-1.json","config":{"etiqueta":"enum","idea":"Cada vuelta, la luz es una de las tres. match mira cuál, y va directo a su línea.","titulo":"Los tres colores"}}
```

Uno. Por dentro, la etiqueta sí es un número: `00`, `01` o `02`. Pero eso queda entre el compilador y la memoria. Tú escribes `Semaforo::Rojo`, con `::`, que se lee «el rojo de los semáforos».

### 2 · La rampa que falta

Ahora hay semáforos que pueden estar apagados. Se añade la variante y… se olvida lo demás:

```rust
enum Semaforo {
    Rojo,
    Ambar,
    Verde,
    Apagado,
}

fn main() {
    let luz = Semaforo::Apagado;
    match luz {
        Semaforo::Rojo => println!("Para"),
        Semaforo::Ambar => println!("Cuidado"),
        Semaforo::Verde => println!("Pasa"),
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/11-enum-2.json","config":{"etiqueta":"E0004","idea":"El compilador recorre las variantes una a una y comprueba que todas tienen su rampa.","titulo":"La máquina no arranca"}}
```

No arranca. Y mejor todavía: si en tu programa hay veinte `match` sobre un semáforo, el compilador te da la lista de **todos** los que hay que arreglar. Añadir una variante deja de dar miedo.

Por eso, con un `enum` tuyo conviene pensárselo antes de escribir `_ =>` («cualquier otra»). Es una rampa para todo lo demás, y por ella se irán también, sin avisar, las etiquetas que inventes mañana.

### 3 · Etiquetas con algo dentro

Un pago se hace en efectivo, con una tarjeta de algún banco o desde un móvil con su número. Cada opción lleva **datos distintos**, y un `enum` puede guardarlos:

```rust
enum Pago {
    Efectivo,
    Tarjeta(String),
    Movil(u32),
}

fn main() {
    let visa = String::from("Visa");
    let pagos = [Pago::Efectivo, Pago::Tarjeta(visa), Pago::Movil(600)];
    for p in &pagos {
        match p {
            Pago::Efectivo => println!("En efectivo"),
            Pago::Tarjeta(banco) => {
                println!("Con una {banco}");
            }
            Pago::Movil(numero) => {
                println!("Desde el {numero}");
            }
        }
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/11-enum-3.json","config":{"etiqueta":"Tarjeta(banco)","idea":"El match hace dos cosas a la vez: mira la etiqueta y abre el paquete.","titulo":"Tres formas de pagar"}}
```

Mira lo que hace `Pago::Tarjeta(banco)`. Pregunta si el pago es una tarjeta y, si lo es, le pone el nombre `banco` a lo que lleva dentro. A esa forma de escribir la pregunta se le llama **patrón**.

Y fíjate en otra cosa: los tres pagos son muy distintos, pero son del mismo tipo, `Pago`. Por eso caben en un array.

### 4 · Primero, preguntar

¿Y si ya sabes que es una tarjeta? ¿No se puede ir directo al banco, como en un `struct`?

```rust
enum Pago {
    Efectivo,
    Tarjeta(String),
}

fn main() {
    let p = Pago::Tarjeta(String::from("Visa"));
    println!("{}", p.0);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/11-enum-4.json","config":{"etiqueta":"E0609","idea":"Tú sabes que es una tarjeta. El tipo solo dice que es un pago.","titulo":"Sin abrir la etiqueta"}}
```

No. Un `Pago` podría ser en efectivo, y entonces no hay banco. La única manera de llegar a los datos es **preguntar antes** por la etiqueta. Así, leer el banco de un pago en efectivo no es un error que haya que recordar no cometer: es algo que **no se puede escribir**.

### 5 · Cuánto ocupa

:::{tip} Predice
Un `f64` ocupa 8 bytes. ¿Cuánto ocupará un círculo, que tiene uno? ¿Y un rectángulo, que tiene dos?
:::

```rust
enum Figura {
    Circulo(f64),
    Rectangulo(f64, f64),
}

impl Figura {
    fn area(&self) -> f64 {
        match self {
            Figura::Circulo(r) => 3.14 * r * r,
            Figura::Rectangulo(a, b) => a * b,
        }
    }
}

fn main() {
    let rueda = Figura::Circulo(1.0);
    let campo = Figura::Rectangulo(3.0, 4.0);
    let uno = rueda.area();
    let otro = campo.area();
    println!("{uno} y {otro}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/11-enum-5.json","config":{"etiqueta":"24 bytes","idea":"Delante, la etiqueta. Detrás, sitio para la opción más grande.","titulo":"Dos figuras en cajas iguales"}}
```

Los dos, 24: ocho para la etiqueta y dieciséis para los datos. Todas las figuras tienen que medir lo mismo, porque el compilador reserva el sitio **antes** de saber cuál será. Así que reserva para la más grande, y en el círculo sobran ocho bytes.

De paso has visto que un `enum` también tiene métodos, y que `match` es una expresión: el resultado de `area` es el de la rampa elegida.

### 6 · Solo me interesa una

A veces solo importa una de las opciones. Escribir un `match` entero para eso cansa, y hay un atajo, **`if let`**: «si es esto, llámalo así».

```rust
enum Buzon {
    Vacio,
    Carta(String),
}

fn main() {
    let mut buzon = Buzon::Carta(String::from("Hola"));
    if let Buzon::Carta(texto) = buzon {
        let letras = texto.len();
        println!("He leído «{texto}»: {letras} letras");
    }
    buzon = Buzon::Vacio;
    match buzon {
        Buzon::Vacio => println!("No queda nada"),
        Buzon::Carta(_) => println!("Hay otra carta"),
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/11-enum-6.json","config":{"etiqueta":"if let","idea":"Si hay una carta, sácala y llámala texto. La carta cambia de dueña.","titulo":"Vaciar el buzón"}}
```

¿Has visto el paso 3? La carta se **mueve**. Sacar algo de un paquete es como sacar un campo de un `struct`: si lo de dentro no se copia, cambia de dueña. El buzón queda a medias, y hasta que no recibe otro valor, en la línea 12, no se puede usar.

Si solo quieres mirar, la solución es la del capítulo 7, una visita: `if let Buzon::Carta(texto) = &buzon`. Es lo que hacía el `for p in &pagos` del apartado 3.

### 7 · De un estado a otro

Con un `enum` y un método se describe cualquier cosa que pase por **estados**: un pedido, una partida, un semáforo.

```rust
#[derive(Debug)]
enum Semaforo {
    Rojo,
    Ambar,
    Verde,
}

impl Semaforo {
    fn siguiente(self) -> Semaforo {
        match self {
            Semaforo::Rojo => Semaforo::Verde,
            Semaforo::Verde => Semaforo::Ambar,
            Semaforo::Ambar => Semaforo::Rojo,
        }
    }
}

fn main() {
    let mut luz = Semaforo::Rojo;
    for _ in 0..3 {
        luz = luz.siguiente();
        println!("{luz:?}");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/11-enum-7.json","config":{"etiqueta":"estados","idea":"Entra un color y sale el que toca después. Las reglas enteras caben en tres líneas.","titulo":"Un semáforo que funciona"}}
```

El `self` sin `&` no es casual. El método se queda el color viejo y devuelve el nuevo, así que nadie puede seguir usando por error el que ya pasó.

::::{div}
:class: afondo
### 8 · Patrones con más detalle

En un patrón cabe bastante más que una variante.

Con **`if`** se pone una condición más, que se llama **guarda**:

```text
match figura {
    Figura::Rectangulo(a, b) if a == b => println!("Un cuadrado"),
    Figura::Rectangulo(..) => println!("Un rectángulo"),
    Figura::Circulo(_) => println!("Un círculo"),
}
```

El `_` dice «aquí hay un dato, pero no lo quiero», y `..`, «no quiero ninguno». Para cubrir todos los casos, las guardas no cuentan: el compilador no sabe si alguna vez se cumplirán, así que el segundo `Rectangulo` es obligatorio.

Las variantes también pueden llevar campos con nombre, como un `struct`, y el patrón los saca por su nombre:

```text
enum Pago {
    Efectivo,
    Tarjeta { banco: String, cuotas: u8 },
}

match &p {
    Pago::Tarjeta { banco, cuotas: 1 } => println!("{banco}, de una vez"),
    Pago::Tarjeta { banco, cuotas } => println!("{banco}, en {cuotas} cuotas"),
    Pago::Efectivo => println!("En efectivo"),
}
```

Y **`let … else`** es el contrario de `if let`. Si encaja, sigue adelante con el dato en la mano; si no, hay que marcharse: con `return`, con `break` o con `panic!`.

```text
let Pago::Tarjeta(banco) = p else {
    println!("Solo se admiten tarjetas");
    return;
};
println!("Cobrado con {banco}");
```

### 9 · La etiqueta escondida

Vuelve al apartado 6. Un `Buzon` mide 24 bytes, los mismos que el `String` que lleva dentro. Cuando está vacío enseña una etiqueta, `ff ff ff…`; pero con una carta pone «metida entre los datos». ¿Dónde está?

En la capacidad. La capacidad de un `String` es un número de 8 bytes que nunca pasa de la mitad de lo que cabe en ellos. Así que el compilador aprovecha los **valores imposibles**: si ahí hay un número absurdo, no es una carta, es un buzón vacío. La etiqueta sale gratis.

No lo hace siempre. En `Figura` no podía: en un `f64` vale cualquier combinación de bytes.

### 10 · La muñeca rusa

¿Puede un `enum` llevarse dentro a sí mismo? Parece la forma natural de hacer una lista: o se ha acabado, o es un número y, detrás, **otra lista**.

```rust
enum Lista {
    Fin,
    Nodo(i32, Lista),
}

fn main() {
    let vacia = Lista::Fin;
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/11-enum-8.json","config":{"etiqueta":"E0072","idea":"Para saber cuánto mide una Lista hay que saber cuánto mide una Lista.","titulo":"Una caja dentro de una caja"}}
```

El compilador reserva sitio para la opción más grande, que contiene otra `Lista`, que contiene otra… No acaba nunca. La solución es no guardar dentro la lista siguiente, sino **su dirección**, que siempre mide 8 bytes. Se hace con `Box`, en el capítulo 16.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Una de varias | `enum` | `enum`, que son números | `class Semaforo(Enum)` |
| Un valor que no está en la lista | No se puede escribir | Compila: `luz = 7` | `ValueError` al ejecutar |
| Cada una con sus datos | El mismo `enum` | Un `struct` con un `enum` y una `union`, a mano | Una clase para cada una |
| Elegir | `match` | `switch`, con un `break` en cada caso | `match` (desde Python 3.10) |
| Olvidarse de un caso | No compila | Compila; avisa con `-Wall` | No hace nada, y no avisa |
| Leer el dato de otra opción | No compila | Lee bytes sin sentido | `AttributeError` al ejecutar |

Comprobado con Rust 1.100, GCC 13 y Python 3.13.
:::

## Conexiones

- **Teléfonos.** El 15 de enero de 1990 se vino abajo la red de larga distancia de AT&T, que llevaba más del 70 % de esas llamadas en Estados Unidos. La causa era [un `break` mal puesto dentro de un `switch`](https://users.csc.calpoly.edu/~jdalbey/SWE/Papers/att_collapse), en un programa escrito en C: se saltaba unas líneas que había que ejecutar. En un `match` no hace falta ningún `break`: cada caso acaba donde acaba.
- **Matemáticas.** Un `struct` **multiplica** y un `enum` **suma**. Con un `bool` (2 valores) y un `Semaforo` (3), un `struct` que lleve los dos tiene $2 \times 3 = 6$ valores posibles; un `enum` que lleve uno o el otro, $2 + 3 = 5$. Es el producto cartesiano frente a la unión disjunta, y por eso se llaman **tipos producto** y **tipos suma**.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/capitulos/struct","texto":"La `union` también guarda una cosa o la otra en el mismo sitio. Pero no lleva etiqueta: acordarse de cuál es cosa tuya."},
{"libro":"haskell","ruta":"/capitulos/data","texto":"De aquí sale la idea. Allí casi todos los tipos son sumas y productos, y casi todo se hace con patrones."},
{"libro":"cpp","ruta":"/capitulos/opcional","texto":"`std::variant` hace lo mismo, y llegó muchos años después que el lenguaje."},
{"libro":"go","ruta":"/capitulos/interfaces#id-6-opciones-numeradas-iota","texto":"No tiene tipos suma. Se numeran las opciones con `iota`, y el compilador no avisa si falta una."}
]}
```

## La grieta

Hay un «o» que aparece en todos los programas. Buscas un contacto en la agenda: **está o no está**. Conviertes un texto en número: **se puede o no se puede**.

En muchos lenguajes, eso se resuelve devolviendo un valor especial, «nada», y confiando en que quien lo recibe se acuerde de mirarlo. Con lo que ya sabes, ¿cómo lo harías tú, para que **nadie pueda olvidarse**?

## Ejercicios

1. **Brújula.** Escribe un `enum Direccion` con los cuatro puntos cardinales y un método `opuesta(self) -> Direccion`. Escribe en la terminal la opuesta del norte.

2. **No arranca.** ¿Qué dice el compilador y cómo se arregla?

   ```text
   enum Talla { S, M, L }

   fn precio(t: Talla) -> u32 {
       match t {
           Talla::S => 10,
           Talla::M => 12,
       }
   }
   ```

3. **¿`struct` o `enum`?** (a) Una fecha: día, mes y año. (b) El palo de una carta. (c) El resultado de una prueba: aprobado, con una nota, o no presentado. (d) Una dirección postal.

4. **El perímetro.** Añade a `Figura` un método `perimetro(&self) -> f64`. ¿Cuánto da con la rueda de radio 1 y cuánto con el campo de 3 por 4?

5. **Contar.** ¿Cuántos valores distintos puede tener cada uno?

   ```text
   enum Semaforo { Rojo, Ambar, Verde }

   struct A { luz: Semaforo, encendido: bool }
   enum B { Color(Semaforo), Estado(bool) }
   struct C { izquierda: Semaforo, derecha: Semaforo }
   ```

6. **Leer dos veces.** Este programa no compila. ¿Por qué? Arréglalo añadiendo **un solo carácter**.

   ```text
   enum Buzon { Vacio, Carta(String) }

   fn main() {
       let buzon = Buzon::Carta(String::from("Hola"));
       if let Buzon::Carta(texto) = buzon {
           println!("{texto}");
       }
       if let Buzon::Vacio = buzon {
           println!("No hay nada");
       }
   }
   ```

::::{div}
:class: afondo
7. **Una calculadora.** Escribe un `enum Operacion` con cuatro variantes, `Suma`, `Resta`, `Mitad` y `Doble`. Las dos primeras llevan dos `f64`, y las otras, uno. Dale un método `calcula(&self) -> f64` y recorre con él un array de cuatro operaciones.

8. **Medir.** Con `size_of` se puede preguntar cuánto ocupa un tipo. ¿Cuánto da cada uno? ¿En cuál se ha escondido la etiqueta?

   ```text
   enum W { Si, No }
   enum X { Pequeno(u8), Grande(u64) }
   enum Y { Nada, Byte(u8) }
   enum Z { Nada, Texto(String) }
   ```
::::

## Solucionario

1. Escribe `Sur`:

   ```text
   #[derive(Debug)]
   enum Direccion {
       Norte,
       Sur,
       Este,
       Oeste,
   }

   impl Direccion {
       fn opuesta(self) -> Direccion {
           match self {
               Direccion::Norte => Direccion::Sur,
               Direccion::Sur => Direccion::Norte,
               Direccion::Este => Direccion::Oeste,
               Direccion::Oeste => Direccion::Este,
           }
       }
   }

   fn main() {
       println!("{:?}", Direccion::Norte.opuesta());
   }
   ```

2. Un E0004: `Talla::L` no tiene rampa. Se arregla añadiendo `Talla::L => 14,`. Un `_ => 14` también compila, pero el día que exista la talla XL costará 14 sin que nadie lo haya decidido.
3. (a) `struct`: tiene un día **y** un mes **y** un año. (b) `enum`: es uno de los cuatro. (c) `enum`, con un dato en una de las variantes: `Aprobado(f64)` y `NoPresentado`. (d) `struct`: calle **y** número **y** ciudad.
4. 6.28 y 14:

   ```text
   fn perimetro(&self) -> f64 {
       match self {
           Figura::Circulo(r) => 2.0 * 3.14 * r,
           Figura::Rectangulo(a, b) => 2.0 * (a + b),
       }
   }
   ```

5. `A`, $3 \times 2 = 6$. `B`, $3 + 2 = 5$. `C`, $3 \times 3 = 9$.
6. El primer `if let` saca la carta del buzón, la mueve a `texto`, y al mirar otra vez el buzón ya está a medias (E0382). Basta con un `&`: `if let Buzon::Carta(texto) = &buzon`.

::::{div}
:class: afondo
7. Escribe 5, 1, 4 y 10:

   ```text
   enum Operacion {
       Suma(f64, f64),
       Resta(f64, f64),
       Mitad(f64),
       Doble(f64),
   }

   impl Operacion {
       fn calcula(&self) -> f64 {
           match self {
               Operacion::Suma(a, b) => a + b,
               Operacion::Resta(a, b) => a - b,
               Operacion::Mitad(a) => a / 2.0,
               Operacion::Doble(a) => a * 2.0,
           }
       }
   }

   fn main() {
       let lista = [
           Operacion::Suma(3.0, 2.0),
           Operacion::Resta(3.0, 2.0),
           Operacion::Mitad(8.0),
           Operacion::Doble(5.0),
       ];
       for op in &lista {
           println!("{}", op.calcula());
       }
   }
   ```

8. `W`, 1: solo la etiqueta. `X`, 16: ocho para el `u64` y ocho para la etiqueta, que necesita un byte y arrastra siete de hueco. `Y`, 2. `Z`, 24, lo mismo que un `String`: ahí se ha escondido, en la capacidad.
::::
