---
title: Decidir y repetir
subtitle: Bifurcaciones y rotondas
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

Hasta ahora, nuestros programas eran una carretera recta: entran por arriba, salen por abajo y pasan una sola vez por cada sitio.

Las carreteras de verdad tienen dos cosas más. En una **bifurcación** hay que elegir: a la izquierda o a la derecha, pero no las dos. En una **rotonda** puedes dar una vuelta, y otra, y otra, hasta que ves tu salida.

Con rectas, bifurcaciones y rotondas se llega a cualquier sitio.

## La pregunta

¿Cómo se le dice a un programa que elija un camino? ¿Cómo se le dice que repita, y cuándo parar?

## La idea

En los dos casos, lo que manda es una **condición**: una expresión que da verdadero o falso, un `bool`.

- **`if`** («si») es la bifurcación. Si la condición se cumple, se entra en su bloque; si no, se pasa de largo, o se va al de `else` («si no»).
- **`while`** («mientras») es la rotonda. Mientras la condición se cumpla, se da otra vuelta.

Las condiciones se escriben con comparaciones: `==` (igual), `!=` (distinto), `<`, `>`, `<=` y `>=`. Y se combinan con `&&` («y»), `||` («o») y `!` («no»).

## Construcción

### 1 · Elegir un camino

:::{tip} Predice
Con un 7, ¿qué líneas se ejecutan y cuáles no?
:::

```rust
fn main() {
    let nota = 7;
    println!("Has sacado un {nota}");
    if nota >= 9 {
        println!("Excelente");
    } else if nota >= 5 {
        println!("Aprobado");
    } else {
        println!("Suspenso");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/04-decidir-1.json","config":{"etiqueta":"if · else","idea":"Las condiciones se prueban en orden. Se entra por la primera que se cumpla, y las demás ni se miran.","titulo":"Tres caminos"}}
```

La flecha salta de la línea 4 a la 6, porque 7 no llega a 9. Allí la condición sí se cumple: se ejecuta la 7, y se acaba la bifurcación. Las líneas 5 y 9 no se ejecutan nunca con esta nota.

El orden importa. Si preguntaras primero por `nota >= 5`, un 10 también entraría ahí, y nadie sacaría un excelente.

En Rust, la condición va sin paréntesis, y las llaves son obligatorias, aunque dentro haya una sola línea.

### 2 · Un `=` de menos

El error más famoso de la programación: escribir `=` (guardar) donde iba `==` (comparar).

```rust
fn main() {
    let nota = 7;
    if nota = 5 {
        println!("Aprobado por los pelos");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/04-decidir-2.json","config":{"etiqueta":"E0308","idea":"Una condición tiene que ser verdadera o falsa. Guardar un número no es ni lo uno ni lo otro.","titulo":"Guardar en lugar de comparar","traduce":{"expected `bool`, found `()`":"se esperaba un verdadero o falso, y guardar un valor no da nada"}}}
```

Y al final, la solución: `you might have meant to compare for equality`, «quizá querías comparar».

En C, este programa compila, guarda un 5 en `nota` y escribe «Aprobado por los pelos» siempre, saques lo que saques. Ha provocado fallos durante décadas. En Rust no llega a despegar, y la razón es muy simple: **una condición es un `bool`, y nada más**. Tampoco vale `if 1`.

### 3 · Un `if` también da un valor

En el capítulo 3, una expresión era un trozo de programa que da un valor, como `7 + 8`. En Rust, un `if` entero **también es una expresión**. Cada bloque da el valor de su última expresión, la que va **sin punto y coma**.

```rust
fn main() {
    let nota = 7;
    let texto = if nota >= 5 { "aprobado" } else { "suspenso" };
    println!("Has {texto}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/04-decidir-3.json","config":{"etiqueta":"let … = if","idea":"La bifurcación entera vale algo: lo que valga el camino por el que se va.","titulo":"Una bifurcación que vale algo"}}
```

Dicho en voz alta: «`texto` es "aprobado" si la nota llega a 5, y si no, "suspenso"». Fíjate en que `texto` no necesita `mut`: recibe un valor, uno u otro, y no cambia más. Es una placa.

### 4 · Los dos caminos, del mismo tipo

Si `texto` sale de una bifurcación, ¿de qué tipo es? Tiene que ser el mismo, se vaya por donde se vaya.

```rust
fn main() {
    let nota = 7;
    let resultado = if nota >= 5 {
        "aprobado"
    } else {
        0
    };
    println!("{resultado}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/04-decidir-4.json","config":{"etiqueta":"E0308","idea":"El compilador tiene que saber de qué tipo es resultado antes de saber por qué camino se irá.","titulo":"Un texto o un número"}}
```

El compilador va marcando: en la primera rama ve un texto, y por eso espera otro en la segunda. Y encuentra un `0`.

### 5 · La rotonda: `while`

Un viaje de tres kilómetros.

:::{tip} Predice
¿Cuántas veces se **comprueba** la condición de la línea 3?
:::

```rust
fn main() {
    let mut km = 0;
    while km < 3 {
        km += 1;
        println!("Kilómetro {km}");
    }
    println!("Hemos llegado");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/04-decidir-5.json","config":{"etiqueta":"while","idea":"Antes de cada vuelta se mira la condición. En cuanto deja de cumplirse, se sale.","titulo":"Vueltas a la rotonda"}}
```

Cuatro: con `km` valiendo 0, 1, 2 y 3. Las tres primeras se cumple y se da una vuelta; la cuarta, no, y se sale.

Una rotonda necesita algo que cambie. Si quitas la línea 4, `km` vale 0 para siempre y el programa no termina nunca. Se para con Ctrl + C.

### 6 · Contar: `for`

Cuando sabes cuántas vueltas quieres, no hace falta que lleves tú la cuenta. Lo hace `for`.

```rust
fn main() {
    let mut suma = 0;
    for i in 1..=4 {
        suma += i;
    }
    println!("La suma es {suma}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/04-decidir-6.json","config":{"etiqueta":"for","idea":"for toma los valores de uno en uno. Cada vuelta crea una variable nueva con el siguiente.","titulo":"Sumar del 1 al 4"}}
```

`1..=4` es un **rango**: los números del 1 al 4. Hay dos clases, y se confunden mucho:

| Rango | Valores | Cuántos |
|---|---|---|
| `0..4` | 0, 1, 2, 3 | 4: el último **no** entra |
| `0..=4` | 0, 1, 2, 3, 4 | 5: el `=` dice que el último entra |

`i` aparece al empezar cada vuelta y desaparece al terminarla. Por eso no lleva `mut`: no es una variable que cambia, son cuatro variables, una detrás de otra.

Con `for` no puedes olvidarte de sumar 1 ni quedarte dando vueltas sin fin. Si sabes sobre qué vas a repetir, usa `for`; deja `while` para cuando no lo sepas.

### 7 · Vueltas sin final escrito: `loop`

`loop` es una rotonda sin señales: da vueltas hasta que alguien dice `break` («sal»). Sirve cuando la condición para salir se ve a mitad de la vuelta.

¿Cuál es la primera potencia de 2 que pasa de 20?

```rust
fn main() {
    let mut n = 1;
    let pasa = loop {
        n *= 2;
        if n > 20 {
            break n;
        }
    };
    println!("La primera que pasa de 20 es {pasa}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/04-decidir-7.json","config":{"etiqueta":"loop · break","idea":"loop repite hasta que un break lo corta. Y el break puede llevarse un valor.","titulo":"Hasta que alguien diga basta"}}
```

`break n` hace dos cosas: sale del bucle y se lleva `n`, que pasa a ser el valor del `loop` entero. Como el `if` del apartado 3, un `loop` también es una expresión.

Hay otra palabra para las rotondas, **`continue`**: se salta lo que queda de vuelta y empieza la siguiente.

::::{div}
:class: afondo
### 8 · Muchos caminos: `match`

Cuando lo que se mira es un valor y hay muchos casos, una cadena de `else if` se hace larga. `match` los pone en una tabla.

```rust
fn main() {
    let dia = 6;
    println!("Día {dia}");
    let tipo = match dia {
        1..=5 => "laborable",
        6 | 7 => "fin de semana",
        _ => "no existe",
    };
    println!("{tipo}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/04-decidir-8.json","config":{"etiqueta":"match","idea":"match compara un valor con cada caso, en orden, y da el resultado del primero que encaje.","titulo":"Un día de la semana"}}
```

`1..=5` es un rango; `6 | 7`, «6 o 7»; y `_`, «cualquier otro». Lo mejor de `match` es que **no te deja olvidarte de ninguno**. Si quitas la línea del `_`, no compila:

```text
error[E0004]: non-exhaustive patterns: `i32::MIN..=0_i32` and `8_i32..=i32::MAX` not covered
```

«Hay casos sin cubrir: del menor `i32` hasta el 0, y del 8 hasta el mayor». El compilador ha hecho la cuenta de todos los `i32` posibles. Cuando los casos los inventes tú, en el capítulo 11, esto será una red de seguridad enorme.

### 9 · Salir de dos rotondas a la vez

Un `break` sale solo del bucle en el que está. Para salir de uno de fuera, se le pone una etiqueta, que empieza con un apóstrofo:

```text
fn main() {
    'fuera: for a in 1..=9 {
        for b in 1..=9 {
            if a * b == 42 {
                println!("{a} por {b} son 42");
                break 'fuera;
            }
        }
    }
}
```

Escribe solo `6 por 7 son 42`. Sin la etiqueta seguiría buscando y encontraría también `7 por 6`.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Elegir | `if x > 5 { … } else { … }` | `if (x > 5) { … } else { … }` | `if x > 5:` … `else:` |
| Elegir un valor | `if x > 5 { a } else { b }` | `x > 5 ? a : b` | `a if x > 5 else b` |
| Condición con un `=` | No compila | Compila, y guarda | No se ejecuta |
| ¿Vale `if 1`? | No | Sí | Sí |
| Repetir con 0, 1 y 2 | `for i in 0..3` | `for (int i = 0; i < 3; i++)` | `for i in range(3)` |
| Repetir sin fin | `loop { … }` | `while (1) { … }` | `while True:` |

Comprobado con Rust 1.100, GCC 13 y Python 3.13.
:::

## Conexiones

- Que un `if` dé un valor no es raro en Matemáticas: es una función definida a trozos. El valor absoluto vale $x$ si $x \geq 0$, y $-x$ si no.
- Sumar los números del 1 al $n$ dando vueltas funciona, pero para $n = 100$ hay un atajo: $\frac{100 \cdot 101}{2} = 5050$.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/capitulos/decidir","texto":"Las mismas carreteras, con menos señales: allí cualquier número sirve de condición, y el `=` de menos se cuela."},
{"libro":"julia","ruta":"/capitulos/decidir-repetir","texto":"También allí un `if` da un valor, como en Rust."},
{"libro":"haskell","ruta":"/capitulos/recursion","texto":"Un lenguaje sin rotondas. ¿Cómo se repite algo, si ninguna variable puede cambiar?"},
{"libro":"go","ruta":"/capitulos/decidir","texto":"Una sola rotonda para todo: `for` sirve de `for`, de `while` y de `loop`."}
]}
```

## La grieta

Imagina que en tres sitios del programa tienes que decidir si una nota aprueba. Copias el mismo `if` tres veces. Un mes después, el aprobado sube a 6, y cambias dos… ¿y el tercero? Hace falta escribir una cosa **una sola vez**, ponerle nombre y usarla donde quieras. Y en la pila, por fin, va a haber más de un marco.

## Ejercicios

1. **Por un pelo.** ¿Qué escribe este programa? ¿Es lo que querría quien lo escribió?

   ```text
   fn main() {
       let edad = 18;
       if edad > 18 {
           println!("Mayor de edad");
       } else {
           println!("Menor de edad");
       }
   }
   ```

2. **Par o impar.** Con un solo `let … = if`, guarda en `clase` el texto `"par"` o `"impar"`, según sea un número `n`. Pista: ¿qué resto da un número par al dividirlo entre 2?

3. **Cuenta las vueltas.** ¿Cuántas vueltas da un `for` sobre cada rango? (a) `0..5`; (b) `0..=5`; (c) `1..5`; (d) `5..1`.

4. **La tabla del 7.** Escribe un programa que escriba la tabla de multiplicar del 7, del `7 x 1 = 7` al `7 x 10 = 70`.

5. **Solo los pares.** ¿Cuánto suman los números pares del 1 al 100? Escribe el programa con un `for` y un `if` dentro.

6. **Falta algo.** Este programa no compila. ¿Por qué? Piensa en qué valdría `premio` si la nota fuera un 3.

   ```text
   fn main() {
       let nota = 7;
       let premio = if nota >= 5 { "una bici" };
       println!("{premio}");
   }
   ```

::::{div}
:class: afondo
7. **El primero que pasa.** Con `loop` y `break`, encuentra el primer número cuyo cuadrado pasa de 500.

8. **FizzBuzz.** Un clásico de las entrevistas de trabajo. Escribe los números del 1 al 15, uno por línea; pero si es múltiplo de 3, escribe `Fizz`; si lo es de 5, `Buzz`; y si lo es de los dos, `FizzBuzz`. Pista: se puede hacer un `match` de dos cosas a la vez, `match (n % 3, n % 5)`.
::::

## Solucionario

1. `Menor de edad`. No es lo que querría: con 18 años ya se es mayor de edad. `>` deja fuera el 18; hacía falta `>=`. Los fallos por uno son de los más frecuentes: conviene probar siempre justo en el borde.
2. `let clase = if n % 2 == 0 { "par" } else { "impar" };`
3. (a) 5. (b) 6. (c) 4: 1, 2, 3 y 4. (d) Ninguna: el rango está vacío, y no es un error. Para ir hacia atrás se escribe `(1..=5).rev()`.
4. El `for` lleva la cuenta:

   ```text
   fn main() {
       for i in 1..=10 {
           println!("7 x {i} = {}", 7 * i);
       }
   }
   ```

5. 2550:

   ```text
   fn main() {
       let mut suma = 0;
       for i in 1..=100 {
           if i % 2 == 0 {
               suma += i;
           }
       }
       println!("{suma}");
   }
   ```

6. Falta el `else`. Si la nota fuera un 3, `premio` no valdría nada, y una variable tiene que valer algo. El compilador dice `if may be missing an else clause`, error E0317.

::::{div}
:class: afondo
7. El 23, porque 22² = 484 y 23² = 529:

   ```text
   fn main() {
       let mut n = 1;
       let primero = loop {
           if n * n > 500 {
               break n;
           }
           n += 1;
       };
       println!("{primero}");
   }
   ```

8. El orden de los casos importa: primero, el de los dos.

   ```text
   fn main() {
       for n in 1..=15 {
           match (n % 3, n % 5) {
               (0, 0) => println!("FizzBuzz"),
               (0, _) => println!("Fizz"),
               (_, 0) => println!("Buzz"),
               _ => println!("{n}"),
           }
       }
   }
   ```
::::
