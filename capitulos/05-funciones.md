---
title: Funciones y la pila
subtitle: Llamadas en espera
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

Hablas por teléfono con Ana y te pregunta algo que no sabes. «Espera, que llamo a Luis». Dejas a Ana en espera y marcas. Luis tampoco lo sabe: «Espera, que llamo a Marta». Ahora hay dos llamadas en espera.

Marta contesta y cuelga. Luis sigue justo donde estaba, te da la respuesta y cuelga. Y tú vuelves con Ana, en el punto exacto en que la dejaste.

Las llamadas se amontonan: **la última en empezar es la primera en acabar**. Y cada uno tiene delante su propia libreta, con sus notas. Nadie ve las de los demás.

## La pregunta

¿Cómo se escribe algo una sola vez y se usa en muchos sitios? Y cuando ese trozo termina, ¿cómo sabe el programa adónde tiene que volver?

## La idea

Una **función** es un trozo de programa con nombre. Se escribe una vez y se **llama** todas las que quieras.

```text
fn doble(n: i32) -> i32 {
    n * 2
}
```

La primera línea es su **firma**, y dice todo lo que hay que saber para usarla:

- **`doble`**, cómo se llama;
- **`n: i32`**, qué necesita. Es un **parámetro**, y lleva siempre su tipo;
- **`-> i32`**, de qué tipo es lo que devuelve.

Entre las llaves está el cuerpo. Lo que devuelve es su última expresión, la que va sin punto y coma, igual que en un `if`. Así, `doble(21)` vale 42.

`main` también es una función: la que llama el sistema al arrancar el programa.

Y la libreta de cada llamada es su **marco**. Al llamar a una función, aparece un marco nuevo encima de la pila, con sus variables. Al terminar, desaparece.

## Construcción

### 1 · Una llamada

:::{tip} Predice
Mientras se calcula la media, ¿cuántos marcos hay en la pila? ¿Dónde está `m`?
:::

```rust
fn media(a: f64, b: f64, c: f64) -> f64 {
    (a + b + c) / 3.0
}

fn main() {
    let m = media(7.0, 8.5, 7.0);
    println!("La media es {m}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/05-funciones-1.json","config":{"etiqueta":"fn","idea":"Llamar a una función pone su marco encima de la pila. Al terminar, el marco se va y deja el resultado.","titulo":"Tres notas y una media"}}
```

El programa empieza por `main`, aunque esté escrita después. En la línea 6 se queda **en espera** y aparece el marco de `media`, con sus tres parámetros ya llenos. `m` todavía no existe: se está calculando su valor.

Cuando `media` termina, su marco desaparece entero, y `main` sigue donde lo había dejado, con el resultado en la mano.

### 2 · Un punto y coma de más

Un solo carácter cambia lo que devuelve una función.

```rust
fn doble(n: i32) -> i32 {
    n * 2;
}

fn main() {
    println!("{}", doble(21));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/05-funciones-2.json","config":{"etiqueta":"E0308","idea":"La firma es una promesa. Si el cuerpo no la cumple, el programa no compila.","titulo":"Una promesa sin cumplir"}}
```

Con el `;`, la línea 2 calcula el doble y lo tira. La función llega al final con las manos vacías, y en Rust ese «nada» también tiene un tipo: se escribe `()`. El compilador te da hasta la solución: `remove this semicolon to return this value`, «quita este punto y coma».

Una función que no tiene que devolver nada, como `main`, se escribe sin `->`.

:::{note} Por qué los tipos son obligatorios
Dentro de una función, Rust adivina casi todos los tipos. En la firma, nunca: es un **contrato** entre quien la escribe y quien la llama, y los dos tienen que poder leerlo. A cambio, si alguien no cumple, el error señala justo a quien ha fallado.
:::

### 3 · Escribirlo una sola vez

En el capítulo anterior, copiábamos el mismo `if` en varios sitios. Ya no hace falta.

```rust
fn aprueba(nota: i32) -> bool {
    nota >= 5
}

fn main() {
    if aprueba(7) {
        println!("Ana aprueba");
    }
    if aprueba(4) {
        println!("Luis aprueba");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/05-funciones-3.json","config":{"etiqueta":"fn … -> bool","idea":"Cada llamada estrena su propio marco. La regla está escrita en un solo sitio.","titulo":"¿Quién aprueba?"}}
```

Si mañana el aprobado sube a 6, se cambia **una línea**. Y hay otra ventaja: `if aprueba(7)` se lee casi como una frase.

### 4 · Dictar un número

:::{tip} Predice
La función cambia su `n`. ¿Qué valdrá el `n` de `main` después?
:::

```rust
fn sube(mut n: i32) {
    n += 1;
    println!("Dentro: {n}");
}

fn main() {
    let n = 5;
    sube(n);
    println!("Fuera: {n}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/05-funciones-4.json","config":{"etiqueta":"copia","idea":"Al llamar, el número se copia en el marco nuevo. A partir de ahí son dos variables distintas.","titulo":"Dos libretas"}}
```

Se llaman igual, pero son **dos variables**, en dos marcos y con dos direcciones distintas. Es como dictar un número por teléfono: Luis lo apunta en su libreta, y si luego lo tacha, en la tuya no cambia nada.

Por lo mismo, una función no puede usar las variables de otra. Si `sube` necesita un dato, hay que dárselo.

### 5 · Llamadas en espera

```rust
fn cuadrado(x: i32) -> i32 {
    x * x
}

fn suma_cuadrados(a: i32, b: i32) -> i32 {
    let s = cuadrado(a);
    let t = cuadrado(b);
    s + t
}

fn main() {
    let r = suma_cuadrados(3, 4);
    println!("{r}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/05-funciones-5.json","config":{"etiqueta":"la pila","idea":"Arriba del todo está quien habla; los demás esperan. El último en llegar es el primero en irse.","titulo":"Tres marcos"}}
```

Mientras trabaja `cuadrado`, esperan `suma_cuadrados` y `main`, como Luis y tú. Cada marco recuerda en qué línea se quedó. Y por eso se llama **pila**: es como una de platos, en la que solo se pone y se quita por arriba.

### 6 · Salir antes: `return`

A veces la respuesta se sabe enseguida. **`return`** termina la función en ese punto, aunque queden líneas.

```rust
fn billete(edad: i32) -> i32 {
    if edad < 4 {
        return 0;
    }
    if edad < 18 {
        return 5;
    }
    10
}

fn main() {
    let precio = billete(12);
    println!("{precio} euros");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/05-funciones-6.json","config":{"etiqueta":"return","idea":"return da el resultado y termina la función en el acto.","titulo":"El precio de un billete"}}
```

La línea 8 no se ejecuta: con 12 años, la función ya se ha ido en la 6. En Rust, `return` se guarda para esto, para salir antes; al final de la función basta con la expresión.

### 7 · Devolver dos cosas

Repartir 17 caramelos entre 5 personas tiene dos respuestas: cuántos tocan y cuántos sobran. Una función puede devolver las dos juntas, entre paréntesis. Se llama **tupla**.

```rust
fn reparte(total: i32, personas: i32) -> (i32, i32) {
    (total / personas, total % personas)
}

fn main() {
    let (tocan, sobran) = reparte(17, 5);
    println!("Tocan {tocan} y sobran {sobran}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/05-funciones-7.json","config":{"etiqueta":"tupla","idea":"Una tupla es un paquete de valores. Al recibirla, se puede abrir y poner nombre a cada uno.","titulo":"Dos respuestas"}}
```

::::{div}
:class: afondo
### 8 · Una función que se llama a sí misma

El factorial de 3 es 3 · 2 · 1 = 6. Visto de otra forma, es 3 por el factorial de 2. Y el de 2, 2 por el de 1. Y así hasta el de 0, que vale 1.

```rust
fn factorial(n: u32) -> u32 {
    if n == 0 {
        1
    } else {
        n * factorial(n - 1)
    }
}

fn main() {
    let f = factorial(3);
    println!("{f}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/05-funciones-8.json","config":{"etiqueta":"recursión","idea":"Cada llamada tiene su marco y su n. Se amontonan hasta llegar al caso fácil, y luego se van cerrando.","titulo":"El factorial de 3"}}
```

Eso es la **recursión**. No hay ninguna magia: son cuatro llamadas normales a la misma función, cada una con su libreta. Hacen falta dos cosas: un **caso fácil**, que se contesta sin llamar a nadie (`n == 0`), y que cada llamada se **acerque** a él (`n - 1`).

### 9 · Cuando la pila se acaba

La pila no es infinita: en Linux, la de `main` ocupa unos 8 MB. Esta función se llama a sí misma `n` veces:

```text
fn baja(n: u64) -> u64 {
    if n == 0 { 0 } else { 1 + baja(n - 1) }
}
```

`baja(10_000)` da 10000 sin problemas. Con `baja(10_000_000)`, los marcos ya no caben:

```text
thread 'main' has overflowed its stack
fatal runtime error: stack overflow, aborting
```

Es el famoso **desbordamiento de pila**, *stack overflow*. No es un pánico: el programa se corta en seco. Con `rustc -O`, este programa sí acaba, porque el optimizador se da cuenta de que la recursión se puede hacer dando vueltas. Pero es un favor, no una promesa: para dar diez millones de vueltas, usa un bucle.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Escribirla | `fn doble(n: i32) -> i32 { n * 2 }` | `int doble(int n) { return n * 2; }` | `def doble(n): return n * 2` |
| ¿Tipos en la firma? | Obligatorios | Obligatorios | Optativos, y no se comprueban |
| Olvidarse de devolver | No compila | Compila, y devuelve cualquier cosa | Devuelve `None` |
| Usarla antes de escribirla | Sí | Hay que anunciarla antes | Sí, si ya existe cuando se la llama |
| Devolver dos cosas | Una tupla | Con un `struct` o con punteros | Una tupla |
| Recursión sin fin | Se corta: *stack overflow* | Se corta: violación de segmento | `RecursionError` |

Comprobado con Rust 1.100, GCC 13 y Python 3.13.
:::

## Conexiones

- En Matemáticas, $f(x) = 2x$ dice lo mismo que `doble`: entra un número, sale otro. Y `suma_cuadrados` es una composición: unas funciones dentro de otras.
- El factorial se define así desde siempre: $0! = 1$ y $n! = n \cdot (n-1)!$. El programa es la definición, traducida.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/capitulos/funciones","texto":"La misma pila, con los dedos puestos en un libro de recetas. Y los prototipos, para anunciar una función antes de escribirla."},
{"libro":"julia","ruta":"/capitulos/funciones","texto":"Allí los tipos de la firma son optativos, y una misma función puede tener muchas versiones."},
{"libro":"haskell","ruta":"/capitulos/recursion","texto":"Todo son funciones y no hay bucles: la recursión del apartado 8 hace todo el trabajo."},
{"libro":"go","ruta":"/capitulos/funciones","texto":"Devolver dos cosas es lo normal: el resultado y, si algo ha ido mal, el error."}
]}
```

## La grieta

Hasta aquí, llamar a una función ha sido dictar un número por teléfono: cada uno se queda con su copia, y todos contentos.

Pero ¿y si lo que hay que pasar es un libro entero? Copiarlo a mano sería lentísimo. Y si en vez de copiarlo se lo prestas, ahora lo tenéis entre los dos: ¿quién lo guarda al terminar? ¿Y si los dos creéis que es cosa del otro, o los dos lo tiráis?

La respuesta de Rust es la idea que lo ha hecho famoso: cada cosa tiene **un solo dueño**.

## Ejercicios

1. **Misterio.** ¿Qué escribe este programa? ¿Qué nombre le pondrías a la función?

   ```text
   fn misterio(a: i32, b: i32) -> i32 {
       if a > b { a } else { b }
   }

   fn main() {
       println!("{}", misterio(3, 8));
       println!("{}", misterio(misterio(4, 1), 2));
   }
   ```

2. **Grados.** Para pasar de grados Celsius a Fahrenheit se multiplica por 1,8 y se suma 32. Escribe la función `fahrenheit` y úsala para pasar 25 °C.

3. **El contrato.** Con `fn doble(n: i32) -> i32`, ninguna de estas líneas compila. ¿Qué parte del contrato incumple cada una? (a) `doble(2.5)`; (b) `doble(2, 3)`; (c) `let x: f64 = doble(2);`.

4. **Dibuja la pila.** ¿Qué escribe este programa? ¿Cuántos marcos llega a haber a la vez?

   ```text
   fn c() {
       println!("c");
   }

   fn b() {
       c();
       println!("b");
   }

   fn a() {
       c();
       b();
       println!("a");
   }

   fn main() {
       a();
   }
   ```

5. **Primos.** Escribe `fn es_primo(n: u32) -> bool`. Pista: prueba a dividirlo entre 2, 3, 4… y, en cuanto una división sea exacta, sal con `return false`. Después, escribe los primos hasta el 30.

6. **Una variable perdida.** ¿Por qué no compila? Arréglalo sin tocar `doble`.

   ```text
   fn doble(n: i32) -> i32 {
       let r = n * 2;
       r
   }

   fn main() {
       doble(21);
       println!("{r}");
   }
   ```

::::{div}
:class: afondo
7. **Fibonacci.** En la sucesión 0, 1, 1, 2, 3, 5, 8…, cada número es la suma de los dos anteriores. Escribe `fib(n)` con recursión. ¿Cuánto vale `fib(10)`? ¿Y cuántas llamadas hacen falta para calcular `fib(5)`?

8. **Euclides.** El máximo común divisor de $a$ y $b$ es el mismo que el de $b$ y el resto de dividir $a$ entre $b$. Cuando $b$ es 0, la respuesta es $a$. Escribe `mcd` con recursión y calcula el de 48 y 18.
::::

## Solucionario

1. Escribe 8 y 4. Da el mayor de los dos, así que `mayor` o `maximo`. En la segunda llamada se hace primero la de dentro, que da 4, y después `misterio(4, 2)`.
2. 25 °C son 77 °F:

   ```text
   fn fahrenheit(c: f64) -> f64 {
       c * 1.8 + 32.0
   }

   fn main() {
       println!("{}", fahrenheit(25.0));
   }
   ```

3. (a) El tipo del parámetro: pide un entero y se le da un número con decimales (E0308). (b) Cuántos datos: pide uno y se le dan dos (E0061). (c) El tipo del resultado: devuelve un `i32`, y se quiere guardar como `f64` (E0308).
4. Escribe `c`, `c`, `b`, `a`, cada una en su línea. Llega a haber cuatro marcos: `main`, `a`, `b` y `c`, cuando `b` llama a `c`.
5. 2, 3, 5, 7, 11, 13, 17, 19, 23 y 29:

   ```text
   fn es_primo(n: u32) -> bool {
       if n < 2 {
           return false;
       }
       for d in 2..n {
           if n % d == 0 {
               return false;
           }
       }
       true
   }

   fn main() {
       for n in 1..=30 {
           if es_primo(n) {
               println!("{n}");
           }
       }
   }
   ```

6. `r` vive en el marco de `doble`, y `main` no lo ve: `cannot find value r in this scope` (E0425). Hay que recoger lo que devuelve: `let r = doble(21);`.

::::{div}
:class: afondo
7. `fib(10)` vale 55. Para `fib(5)` hacen falta 15 llamadas, porque se repiten muchas cuentas; para `fib(40)` son más de 300 millones.

   ```text
   fn fib(n: u32) -> u32 {
       if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
   }
   ```

8. El máximo común divisor de 48 y 18 es 6:

   ```text
   fn mcd(a: u32, b: u32) -> u32 {
       if b == 0 { a } else { mcd(b, a % b) }
   }
   ```
::::
