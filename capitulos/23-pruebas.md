---
title: Pruebas y Clippy
subtitle: Alguien a quien no le da pereza
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

En el colegio, al acabar una división, la maestra decía: **haz la prueba**.

Si 47 entre 5 te daba 9, y de resto 2, multiplicabas $9 \times 5$, sumabas 2 y tenía que salir 47.

¿La hacías? Casi nunca, ¿verdad? Daba **pereza**. Ya tenías el resultado, y lo que querías era salir al patio.

Y, sin embargo, qué lista era la maestra. No te pedía que repitieras la división, porque te habrías vuelto a equivocar en el mismo sitio. Te pedía que llegaras a un número **que ya sabías**, por otro camino.

Imagina ahora un compañero al que **no le da pereza**. Le dejas una lista de pruebas, y las hace todas, en menos de un segundo, cada vez que tocas algo. A las tres de la mañana, si hace falta.

## La pregunta

El capítulo 22 acabó con un disgusto. El martes cambiaste la receta, probaste con tres barras y te fuiste a dormir. El jueves, un cliente pidió cero, y el programa se cayó.

¿Cómo se cambia un programa **sin miedo** a romper lo que ya funcionaba?

## La idea

Una **prueba** es una pregunta **de la que ya sabes la respuesta**. La escribes una vez, y se queda ahí para siempre.

En Rust tienes dos compañeros, y ninguno de los dos se cansa:

- **`cargo test`** hace todas tus pruebas. Te dice si el programa **sigue haciendo lo que hacía**.
- **`cargo clippy`** lee lo que has escrito. Te dice **qué se podría decir mejor** y, de vez en cuando, te salva de una buena.

## Construcción

### 1 · Una pregunta con respuesta

Una prueba es una función con un letrero encima: `#[test]`. Dentro, `assert_eq!` compara lo que sale con lo que tenía que salir.

:::{tip} Predice
Hay tres versiones de `precio`, y dos están mal. ¿Con cuáles pasará la prueba?
:::

```rust
fn precio(barras: u32) -> u32 {
    barras * 2
}

#[test]
fn tres_barras() {
    assert_eq!(precio(3), 6);
}
```

```{anywidget} ../widgets/pruebas.mjs
{"archivo":"datos/pruebas/23-pruebas-1.json","config":{"etiqueta":"una prueba","idea":"El precio de unas barras de pan, a 2 euros cada una. Hay tres versiones de la función.","titulo":"La primera prueba","versiones":[{"rotulo":"barras * 2","nota":"Tres barras, seis euros. Es justo lo que esperábamos."},{"rotulo":"barras * 3","cambia":{"barras * 2":"barras * 3"},"nota":"Y fíjate en lo que cuenta: qué ha salido, qué tenía que salir y en qué línea se ha dado cuenta."},{"rotulo":"barras + 3","cambia":{"barras * 2":"barras + 3"},"nota":"Y, sin embargo, <b>la función está mal</b>. Con tres barras da 6 de pura casualidad. Con diez, daría 13."}]}}
```

No hay nada más que aprender. Si los dos valores son iguales, `assert_eq!` no hace nada; si no lo son, entra en **pánico**. Y una prueba pasa si llega al final **sin entrar en pánico**.

Pero quédate con la tercera versión. Estaba mal, y la prueba ha salido en verde.

Una prueba en verde no dice «el programa está bien». Dice «**en este caso**, ha salido lo que esperabas».

### 2 · ¿Con qué números?

Pues con más casos. Pero ¿con cuáles? Probar con 3, con 4, con 5 y con 6 es hacer cuatro veces la misma pregunta.

Los fallos son como las goteras: salen **en las esquinas**. Cuando no hay nada. Cuando hay uno. En el primero, en el último y en el que ya no cabe.

:::{tip} Predice
La tercera versión es la del martes. Antes de pasar las pruebas, señala la que crees que va a fallar.
:::

```rust
fn precio(barras: u32) -> u32 {
    barras * 2
}

#[test]
fn ninguna() {
    assert_eq!(precio(0), 0);
}

#[test]
fn una() {
    assert_eq!(precio(1), 2);
}

#[test]
fn tres() {
    assert_eq!(precio(3), 6);
}

#[test]
fn cien() {
    assert_eq!(precio(100), 200);
}
```

```{anywidget} ../widgets/pruebas.mjs
{"archivo":"datos/pruebas/23-pruebas-2.json","config":{"etiqueta":"cuatro pruebas","idea":"Las cuatro pruebas de abajo son siempre las mismas. Lo que cambia es la receta.","titulo":"La noche del martes","versiones":[{"rotulo":"barras * 2","nota":"La receta de siempre."},{"rotulo":"barras + 3","cambia":{"barras * 2":"barras + 3"},"nota":"La de la casualidad ya no engaña a nadie."},{"rotulo":"2 + 2 * (barras - 1)","cambia":{"barras * 2":"2 + 2 * (barras - 1)"},"nota":"Es la del martes: «cobro la primera y, después, las demás». Con 1, con 3 y con 100 va bien. Con 0, hace <code>0 - 1</code>, y un <code>u32</code> no puede ser negativo."},{"rotulo":"if barras == 0 { 0 } else { … }","cambia":{"barras * 2":"if barras == 0 { 0 } else { 2 + 2 * (barras - 1) }"},"nota":"Es la del martes, arreglada. Da lo mismo que la de siempre, y ahora <b>lo sabes</b>."}]}}
```

Ahí estaba. Y lo importante es **cuándo** te has enterado: el martes por la noche, y no el jueves por teléfono.

De aquí sale la mejor costumbre de todo el capítulo. Cuando alguien encuentre un fallo:

1. **Antes de arreglarlo**, escribe la prueba que lo caza, y mírala en rojo.
2. Arréglalo, y mírala en verde.

Ese fallo no vuelve nunca más. Si un día alguien lo resucita sin querer, la prueba gritará.

### 3 · Las pruebas viven en el obrador

¿Dónde se escriben? Al final del mismo archivo, en un módulo aparte:

```text
pub fn precio(barras: u32) -> u32 {
    barras * unidad()
}

fn unidad() -> u32 {
    2
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn tres_barras() {
        assert_eq!(precio(3), 6);
    }

    #[test]
    fn la_unidad() {
        assert_eq!(unidad(), 2);
    }
}
```

`#[cfg(test)]` quiere decir «esto, solo cuando se hagan las pruebas». En el programa que entregas **no hay ni rastro** de ellas: puedes escribir mil, y no pesará ni un gramo más.

Y `use super::*` trae todo lo del local de fuera. Como las pruebas viven **dentro** del local, tienen llave: pueden probar hasta `unidad`, que es privada.

```text
$ cargo test
running 2 tests
test pruebas::la_unidad ... ok
test pruebas::tres_barras ... ok

test result: ok. 2 passed; 0 failed; …
```

También puedes escribirlas en una carpeta aparte, `tests/`. Esas son un cliente más: solo ven el mostrador.

### 4 · Que falle también se prueba

Un buen programa también sabe **decir que no**. Y eso hay que comprobarlo, como se comprueba que salta la alarma.

Para eso está `#[should_panic]`, que le da la vuelta a todo: la prueba pasa **si hay pánico**.

```rust
struct Hucha {
    monedas: u32,
}

impl Hucha {
    fn saca(&mut self, n: u32) {
        assert!(n <= self.monedas);
        self.monedas -= n;
    }
}

#[test]
fn saca_dos() {
    let mut h = Hucha { monedas: 5 };
    h.saca(2);
    assert_eq!(h.monedas, 3);
}

#[test]
#[should_panic]
fn no_hay_tanto() {
    let mut h = Hucha { monedas: 5 };
    h.saca(6);
}
```

```{anywidget} ../widgets/pruebas.mjs
{"archivo":"datos/pruebas/23-pruebas-3.json","config":{"etiqueta":"should_panic","idea":"En la hucha hay 5 monedas. Nadie debería poder sacar 6.","titulo":"La prueba que espera un susto","versiones":[{"rotulo":"n <= self.monedas","nota":"La segunda prueba ha entrado en pánico. Por eso pasa."},{"rotulo":"sin el assert!","cambia":{"        assert!(n <= self.monedas);\n        self.monedas -= n;":"        self.monedas = self.monedas.saturating_sub(n);"},"nota":"Pides 6, te da las que hay y se queda tan tranquila. La prueba esperaba un susto, y no ha llegado."},{"rotulo":"n < self.monedas","cambia":{"n <= self.monedas":"n < self.monedas"},"nota":"¿Seguro? Prueba a sacar <b>justo las 5</b>: con el <code>&lt;</code>, la hucha no te deja. La función está mal, y nadie se ha dado cuenta."}]}}
```

Guarda en la memoria la tercera versión: vuelve en el apartado 9.

(`assert!`, sin `_eq`, pide que algo sea verdad. Y si tu función devuelve un `Option` no hace falta ningún susto: basta con `assert_eq!(divide(7, 0), None)`.)

### 5 · Ejemplos que no mienten

Las instrucciones de un aparato traen ejemplos, y los ejemplos **envejecen**. Cambias el programa, se te olvida cambiar el ejemplo y, desde ese día, miente.

En Rust, lo que escribes detrás de `///` es la explicación de una función. Y si dentro pones un ejemplo, `cargo test` **lo ejecuta**:

````text
/// Lo que cuestan unas barras de pan.
///
/// ```
/// assert_eq!(panaderia::precio(3), 6);
/// ```
pub fn precio(barras: u32) -> u32 {
````

Sube el pan a 3 euros, olvídate del ejemplo, y se pondrá rojo.

Este libro hace lo mismo. Cada vez que cambia una coma, un ordenador vuelve a compilar y a ejecutar **todos los programas de todos los capítulos**. Si alguno ya no escribe lo que aquí se dice, suena la alarma.

### 6 · Clippy: el lápiz rojo

El inspector es un examen: o apruebas o suspendes. **Clippy** es esa profesora que, aunque hayas aprobado, te llena el margen de notas. «Esto está bien, pero se dice mejor así».

```rust
fn aprobados(notas: &Vec<i32>) -> usize {
    let mut cuenta = 0;
    for i in 0..notas.len() {
        if (notas[i] >= 5) == true {
            cuenta += 1;
        }
    }
    return cuenta;
}

fn main() {
    let notas = vec![7, 4, 9];
    println!("{}", aprobados(&notas));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/23-pruebas-4.json","config":{"etiqueta":"clippy","idea":"Cuenta los aprobados. Compila, y cuenta bien. ¿Qué le verá Clippy?","titulo":"Cuatro notas al margen","clippy":true,"traduce":{"writing `&Vec` instead of `&[_]` involves a new object where a slice will do":"pides un `&Vec`, y con un trozo, `&[i32]`, te bastaba","the loop variable `i` is only used to index `notas`":"la `i` solo te sirve para mirar en `notas`","equality checks against true are unnecessary":"comparar con `true` no hace falta","unneeded `return` statement":"ese `return` sobra","consider using an iterator":"Recorre la lista, y no los números: `for nota in notas`","change this to":"El capítulo 8: así también te pueden dar un trozo de una lista","remove `return`":"La última expresión de una función ya es su resultado"}}}
```

Si le haces caso en todo, la función se queda así:

```text
fn aprobados(notas: &[i32]) -> usize {
    let mut cuenta = 0;
    for nota in notas {
        if *nota >= 5 {
            cuenta += 1;
        }
    }
    cuenta
}
```

Hace lo mismo y se lee de un tirón. Y casi todo te lo puede arreglar él, con `cargo clippy --fix`. Hay otro que solo se ocupa de los márgenes y los espacios: `cargo fmt`.

Hasta aquí, cuestión de estilo. Pero, a veces, lo que ve Clippy es **un fallo**:

```rust
struct Fraccion {
    num: u32,
    den: u32,
}

fn iguales(a: &Fraccion, b: &Fraccion) -> bool {
    a.num * b.den == a.num * b.den
}

fn main() {
    let medio = Fraccion { num: 1, den: 2 };
    let tercio = Fraccion { num: 1, den: 3 };
    println!("{}", iguales(&medio, &tercio));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/23-pruebas-5.json","config":{"etiqueta":"clippy","idea":"Dos fracciones son iguales si, al multiplicar en cruz, sale lo mismo. Aquí se comparan 1/2 y 1/3, y escribe true.","titulo":"Una errata muy cara","clippy":true,"traduce":{"equal expressions as operands to `==`":"a los dos lados del `==` has escrito lo mismo"}}}
```

Tenía que ser `b.num * a.den`. Para el compilador todo está en orden: los tipos encajan. Pero nadie compara una cosa consigo misma **a propósito**, y por eso, esta vez, Clippy no ha escrito `warning`, sino `error`.

### 7 · ¿Cuántas pruebas hacen falta?

Edsger Dijkstra, uno de los padres de la informática, dejó dicho que las pruebas sirven para enseñar que **hay** fallos, pero nunca que **no los hay**.

Así que no busques un número. Busca **ponérselo difícil**:

- el caso normal, para empezar;
- las esquinas: nada, uno, el primero, el último, el que no cabe;
- lo que tiene que salir mal;
- y cada fallo que ya te haya mordido una vez.

::::{div}
:class: afondo
### 8 · Mil casos al azar

Volvamos a la maestra. Su prueba tenía algo especial: valía **para cualquier división**. No hacía falta saber el resultado de antemano.

Eso se llama una **propiedad**: algo que tiene que ser verdad siempre. Y si vale siempre, que las cuentas se las invente el ordenador. Hay una biblioteca que lo hace, `proptest`.

Esta función busca el número que está a mitad de camino entre otros dos:

```text
fn media(a: i32, b: i32) -> i32 {
    (a + b) / 2
}

proptest! {
    #[test]
    fn esta_en_medio(a in 0..=i32::MAX, b in 0..=i32::MAX) {
        let m = media(a, b);
        prop_assert!(a.min(b) <= m && m <= a.max(b));
    }
}
```

La media está siempre entre los dos. ¿Qué puede salir mal? Se lanza y, al momento:

```text
Test failed: attempt to add with overflow.
minimal failing input: a = 1829745620, b = 317738028
```

Suma los dos números: 2 147 483 648. Es **uno más** de lo que cabe en un `i32`. No ha encontrado un caso cualquiera que falla: cuando da con uno, lo va **encogiendo** hasta dejarlo justo en el borde, para que veas dónde está el problema.

Se arregla con `a + (b - a) / 2`. Y no es un fallo de juguete. Estuvo años dentro de la biblioteca de Java, en la búsqueda binaria, y la versión de la que venía hasta traía [una demostración de que era correcta](https://research.google/blog/extra-extra-read-all-about-it-nearly-all-binary-searches-and-mergesorts-are-broken/). Lo era, con los números de las matemáticas. Los de un ordenador **se acaban**.

### 9 · ¿Y quién vigila a las pruebas?

En el apartado 4 cambiamos un `<=` por un `<`. La función estaba mal, y las dos pruebas seguían en verde.

Eso es un truco muy fino, y se llama **prueba de mutación**: estropeas el programa **a propósito** y miras si alguna prueba se queja. Si ninguna dice nada, lo que está mal no es el programa. Es que **falta una prueba**:

```text
#[test]
fn saca_todas() {
    let mut h = Hucha { monedas: 5 };
    h.saca(5);
    assert_eq!(h.monedas, 0);
}
```

Es lo que has hecho tú todo el capítulo, cada vez que elegías otra versión. Y, claro, también hay quien lo hace sin pereza: `cargo mutants`.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Una prueba | `#[test]` | Un programa aparte, con `assert` | Una función `test_…` |
| Pasarlas todas | `cargo test` | Cada uno a su manera | `pytest` |
| El lápiz rojo | Clippy | `-Wall -Wextra`, `clang-tidy` | `ruff` |
| Márgenes y espacios | `cargo fmt` | `clang-format` | `ruff format` |

Las pruebas hacen más falta en Python que en ningún sitio: allí, hasta una errata en un nombre se descubre **al ejecutar** esa línea. En Rust, medio trabajo ya te lo ha hecho el inspector.
:::

## Conexiones

- **Matemáticas.** Prueba a calcular $n^2 + n + 41$. Con 0 sale 41, que es primo. Con 1, 43, primo. Con 2, 47, primo. Puedes seguir: con **los cuarenta primeros números**, de 0 a 39, [sale siempre un primo](https://oeis.org/A005846). Cuarenta pruebas en verde. ¿Está demostrado? Con 40 sale 1681, que es $41 \times 41$. Por eso un matemático no se fía de los ejemplos: mil a favor **no demuestran** nada, y uno solo en contra **lo tumba todo**.
- **El piloto.** ¿Te acuerdas de la lista de comprobación del capítulo 1? Un comandante con veinte años de vuelos lee hoy la misma que leyó ayer, en voz alta, punto por punto. Se la sabe de memoria. Pero también sabe que, el día que se la salte, será **justo ese**.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"lean","ruta":"/capitulos/induccion","texto":"Aquí no se prueba con cuarenta números: se demuestra para todos, de una vez."},
{"libro":"c","ruta":"/capitulos/indefinido","texto":"Donde una suma que no cabe ni siquiera avisa. Razón de más para probar los bordes."},
{"libro":"haskell","ruta":"/capitulos/quickcheck","texto":"De aquí viene lo de probar propiedades con casos al azar: se llama QuickCheck."},
{"libro":"go","ruta":"/capitulos/pruebas","texto":"También trae las pruebas de serie, y se lanzan casi igual: go test."}
]}
```

## La grieta

Ya tienes un módulo cerrado con llave, probado por las esquinas y con el visto bueno de Clippy. Es rápido y es de fiar.

El lunes lo llevas al trabajo, muy contento. Y resulta que allí **nadie sabe Rust**. El programa que usa todo el mundo, con sus gráficos y sus diez años de historia, está escrito **en Python**.

No te van a dejar tirarlo y empezar de cero. ¿Habrá manera de que Python llame a tu puerta?

## Ejercicios

1. **¿Verde o rojo?**

   ```text
   (a)  assert_eq!(7 / 2, 3);
   (b)  assert_eq!(0.1 + 0.2, 0.3);
   (c)  assert!("ana" < "luis");
   ```

2. **¿Con qué números?** Esta función devuelve el mayor de una lista, o `None` si está vacía. Di cinco listas con las que la probarías, y por qué.

   ```text
   fn mayor(notas: &[i32]) -> Option<i32>
   ```

3. **La prueba que no prueba nada.** Esta prueba está siempre en verde, aunque `precio` esté mal. ¿Por qué?

   ```text
   #[test]
   fn cobra_bien() {
       precio(3);
   }
   ```

4. **Haz tú de Clippy.** ¿Qué anotarías al margen de cada línea? En una, además, hay un fallo.

   ```text
   (a)  if lista.len() == 0 {
   (b)  total = total + nota;
   (c)  if nota >= nota {
   ```

5. **Búscale las cosquillas.** Las dos pruebas están en verde. Encuentra un año que ponga esta función en rojo, y arréglala.

   ```text
   fn bisiesto(anyo: u32) -> bool {
       anyo % 4 == 0
   }

   #[test]
   fn en_2024_si() {
       assert!(bisiesto(2024));
   }

   #[test]
   fn en_2023_no() {
       assert!(!bisiesto(2023));
   }
   ```

6. **La esquina de siempre.** ¿Qué prueba le falta a `media`? ¿Qué sale? ¿Cómo lo arreglarías?

   ```text
   fn media(notas: &[f64]) -> f64 {
       let mut suma = 0.0;
       for nota in notas {
           suma += nota;
       }
       suma / notas.len() as f64
   }

   #[test]
   fn de_dos() {
       assert_eq!(media(&[7.0, 8.0]), 7.5);
   }
   ```

::::{div}
:class: afondo
7. **Una propiedad coja.** Alguien ha escrito una función que ordena listas, y la prueba con mil listas al azar. La propiedad es: «el resultado está ordenado de menor a mayor». Escribe una función que la cumpla siempre y que **no sirva para nada**. ¿Qué otra propiedad hay que pedir?

8. **Los cuarenta primos.** Escribe `primo(n: u32) -> bool` y una prueba que compruebe que $n^2 + n + 41$ es primo para todos los `n` de 0 a 39. Cambia el 39 por un 40 y mírala en rojo. Y ahora, sin ordenador: ¿por qué tenía que fallar con 40? ¿Y con 41?
::::

## Solucionario

1. (a) Verde: entre enteros, $7/2$ es 3 (capítulo 1). (b) **Rojo**: sale 0.30000000000000004 (capítulo 3). Los decimales no se comparan con `assert_eq!`; se comprueba que la diferencia sea muy pequeña. (c) Verde: los textos se ordenan como en el diccionario.
2. La vacía, que es la esquina por excelencia. Una con un solo número. Una con el mayor al principio y otra con el mayor al final, por si el bucle se salta alguno. Y una **con todos negativos**: si alguien empezó con `let mut m = 0`, dirá que el mayor es 0, que ni siquiera está en la lista.
3. Porque no pregunta nada: calcula el precio y lo tira. Solo fallaría si `precio` entrara en pánico. Le falta el `assert_eq!`.
4. (a) `lista.is_empty()`, que dice lo que quieres decir. (b) `total += nota`. (c) Aquí está el fallo: cualquier nota es mayor o igual que ella misma. Seguro que una de las dos era otra cosa.
5. El 1900, o el 2100. Los que acaban en dos ceros no son bisiestos, salvo que se puedan dividir entre 400, como el 2000:

   ```text
   anyo % 4 == 0 && (anyo % 100 != 0 || anyo % 400 == 0)
   ```

   Y, antes de arreglarla, la prueba: `assert!(!bisiesto(1900))`.
6. La lista vacía. Sale `NaN`, que es lo que da $0/0$ con decimales. Lo mejor es que la función devuelva un `Option<f64>`, y probar que `media(&[])` es `None`. Y cuidado: la prueba `assert_eq!(media(&[]), f64::NAN)` está **siempre en rojo**, porque `NaN` no es igual a nada, ni a sí mismo.

::::{div}
:class: afondo
7. Una que devuelva siempre **la lista vacía**. Está ordenadísima. Hay que pedir, además, que el resultado tenga **los mismos elementos** que la lista de partida, cada uno las mismas veces.

8. Una manera:

   ```text
   fn primo(n: u32) -> bool {
       n >= 2 && (2..n).all(|d| n % d != 0)
   }

   #[test]
   fn los_de_euler() {
       for n in 0..=39 {
           assert!(primo(n * n + n + 41), "falla con {n}");
       }
   }
   ```

   El texto del final sale si la prueba falla, para saber con qué número. Con 40, $40^2 + 40 = 40 \times 41$; al sumarle 41 ya son 41 veces 41. Con 41 es aún más claro: los tres sumandos, $41^2$, 41 y 41, se pueden dividir entre 41.
::::
