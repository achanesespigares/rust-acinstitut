---
title: "Rendimiento: medir"
subtitle: ¿Cuánto tardas en llegar al trabajo?
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

¿Cuánto tardas en llegar al trabajo?

Un lunes de agosto, con la ciudad vacía, quince minutos. Un miércoles de lluvia, con un accidente en la ronda, cuarenta y cinco. Si te preguntan, no dices ni quince ni cuarenta y cinco. Dices: «normalmente, unos veinte».

Y si un amigo te dice que su atajo es más rápido, no te basta con probarlo un día. Si ese día no había tráfico, cualquier camino lo parece.

Medir **un día** no dice casi nada. Hay que medir muchos y mirarlos todos juntos.

## La pregunta

El capítulo 24 acabó con una confesión. Di cifras, «cincuenta veces» y «más del triple», ejecutando el programa una vez y mirando el reloj.

¿Cómo se mide de verdad lo rápido que va un programa? ¿Y cómo se sabe por dónde empezar a acelerarlo?

## La idea

Medir un programa tiene tres trampas, y cada una tiene su remedio:

| La trampa | El remedio |
|---|---|
| El compilador se salta el trabajo que nadie mira | `--release`, y `black_box` |
| Cada vez sale un número distinto | Medir muchas veces y quedarse con la **mediana** |
| Aceleras lo que no importa | **Perfilar** antes de tocar nada |

## Construcción

### 1 · Un cronómetro

Rust trae un cronómetro, `Instant`. Se pone en marcha con `now`, y `elapsed` dice cuánto ha pasado:

```text
use std::time::Instant;

fn suma(hasta: u64) -> u64 {
    let mut t = 0;
    for n in 0..hasta {
        t += n * n % 7;
    }
    t
}

fn main() {
    let reloj = Instant::now();
    let r = suma(10_000_000);
    println!("{r}, en {:?}", reloj.elapsed());
}
```

En mi ordenador, compilado como siempre, tarda unos **70 milisegundos**. Con `-O`, o con `cargo run --release`, unos **11**. Seis o siete veces menos, con el mismo programa.

Así que la primera norma es fácil: **nunca midas sin optimizar**. Sería como cronometrar a un corredor con las botas de montaña puestas.

### 2 · El trabajo que nadie mira

Ahora, con `-O`, medimos lo mismo, pero sin guardar el resultado:

```text
let reloj = Instant::now();
suma(10_000_000);
println!("{:?}", reloj.elapsed());
```

**Unos 60 nanosegundos**: casi doscientas mil veces menos. ¿Hemos descubierto un truco? No: el compilador ha visto que nadie usa el resultado, y **no ha hecho la suma**.

:::{tip} Predice
Hay dos funciones. Las dos llaman a la misma suma. ¿Cuántas instrucciones tendrá cada una?
:::

```rust
use std::hint::black_box;

fn suma(hasta: u64) -> u64 {
    let mut t = 0;
    for n in 0..hasta {
        t += n * n % 7;
    }
    t
}

pub fn tirado() {
    suma(10_000_000);
}

pub fn mirado() {
    let n = black_box(10_000_000);
    black_box(suma(n));
}
```

```{anywidget} ../widgets/ensamblador.mjs
{"archivo":"datos/ensamblador/25-medir-1.json","config":{"etiqueta":"black_box","titulo":"El trabajo que nadie mira","idea":"Las dos llaman a la misma suma de diez millones de números. Solo cambia quién mira el resultado.","antes":"¿Cuántas instrucciones tendrá cada una?","fichas":[{"fn":"tirado","rotulo":"Nadie mira"},{"fn":"mirado","rotulo":"Con black_box","calla":true}],"despues":"Nadie mira: <b>una sola instrucción</b>, volver. Con <code>black_box</code>, la suma entera, de verdad","notas":[["Vuelve. Y nada más: ni bucle, ni multiplicaciones, ni suma"]]}}
```

Es la hoja de la nevera del capítulo 18: el cocinero no prepara un plato que nadie se va a comer.

**`black_box`** es una caja negra. Lo que metes en ella, el compilador no sabe adónde va ni de dónde viene. Así que tiene que calcularlo de verdad, y no puede adivinarlo antes de tiempo. Se pone en las dos puntas: alrededor de lo que entra y de lo que sale.

### 3 · Mil veces lo mismo

Ya no hay trampa. Pero si lo ejecutas dos veces, saldrán dos números distintos. Hagamos mil medidas de la misma suma, una detrás de otra, y luego mil más mientras el ordenador está ocupado con otros cuatro programas:

```text
for _ in 0..1000 {
    let reloj = Instant::now();
    black_box(suma(black_box(&v)));
    println!("{}", reloj.elapsed().as_nanos());
}
```

:::{tip} Predice
Con el ordenador ocupado, ¿qué se moverá más: la mediana o la media?
:::

```{anywidget} ../widgets/medidas.mjs
{"archivo":"datos/medidas/25-medir-1.json","config":{"etiqueta":"el ruido","titulo":"Mil veces lo mismo","idea":"Cada barra cuenta cuántas de las mil medidas han tardado eso. Enciende las rayas y compara las dos series.","rayas":["mediana"],"notas":{"Ordenador tranquilo":"Casi todas caen en un montón estrecho. Pero hay unas pocas, a la derecha, que han tardado bastante más: en ese momento, el ordenador estaba a otra cosa.","Con cuatro programas más":"El montón es casi igual, y la mediana apenas se mueve. Pero enciende la media: dos medidas de más de un milisegundo la han <b>disparado</b>. Ahora 988 de las mil medidas tardan menos que la media."}}}
```

La **mediana** es la medida de en medio: si las pones en fila, de la más rápida a la más lenta, la que queda en el puesto 500. La **media** las suma todas y las reparte.

La media se la lleva cualquier medida rara, porque basta una muy grande para arrastrarla. La mediana, no: a la que está en el puesto 500 le da igual lo que tarde la del puesto 1000.

Así que, para decir cuánto tarda un programa, la mediana. Y si quieres saber cuánto podría tardar como mucho, por ejemplo una página que no puede hacer esperar a nadie, mira la cola: el puesto 990 de mil.

### 4 · Un banco de pruebas

Hacer todo eso a mano cansa. Para eso hay bancos de pruebas. Uno sencillo es [`divan`](https://crates.io/crates/divan): repite cada función cientos de veces, y te da el mínimo, la mediana y la media.

¿Te acuerdas del combate del capítulo 18? Contamos instrucciones, y la bonita tenía **una menos por vuelta**. Dijimos que ganaba. Vamos a medirlo:

```text
#[divan::bench]
fn a_mano(b: divan::Bencher) {
    let v: Vec<i32> = (0..10_000).map(|n| n % 100).collect();
    b.bench(|| a_mano(black_box(&v)));
}
```

```text
$ cargo bench
suma       fastest       │ slowest       │ median        │ mean
├─ a_mano  3.502 µs      │ 52.27 µs      │ 3.505 µs      │ 4.037 µs
╰─ bonita  3.501 µs      │ 7.094 µs      │ 3.505 µs      │ 3.546 µs
```

**Empate**: la misma mediana, al nanosegundo. Lo he repetido varias veces, y a veces gana por poco una y a veces la otra. Una instrucción menos, de las más baratas, no se ve en el reloj. Contar instrucciones da pistas, pero **no es medir**.

Y fíjate en la columna `slowest`: una de las cien medidas de `a_mano` tardó quince veces más que las demás. Por eso la media (`mean`) de `a_mano` sale más alta. La mediana ni se inmuta.

### 5 · La estantería

Pero a veces el reloj dice algo que no se ve en el código.

El procesador no va a la memoria a por un número. Va a por **una tira entera**: 64 bytes, ocho números de los nuestros. Y los guarda en un bolsillo que tiene al lado, la **caché**, de la que sacarlos es muy rápido. Como cuando vas a la biblioteca a por un libro: el bibliotecario no te trae un libro, te trae el estante.

:::{tip} Predice
Tres maneras de guardar el mismo millón de números. En las tres, un millón de sumas. ¿Tardarán lo mismo?
:::

```{anywidget} ../widgets/medidas.mjs
{"archivo":"datos/medidas/25-medir-2.json","config":{"etiqueta":"la caché","titulo":"El mismo millón de sumas","idea":"Las tres sumas hacen exactamente lo mismo: un millón de números, del 0 al 999 999. Solo cambia dónde están guardados. Cada una, 101 veces.","rayas":["mediana"],"notas":{"Vec, en orden":"Todos los números, uno detrás de otro. Cada vez que el procesador va a la memoria, se trae una tira entera, y los siete siguientes ya están en el bolsillo.","Lista enlazada":"Cada número está en su propio trastero, y cada trastero dice dónde está el siguiente. El procesador no puede pedir el siguiente hasta haber abierto este.","Vec, a saltos":"Los mismos números, en el mismo Vec, pero sumados en un orden revuelto. De cada tira que se trae, usa uno y tira el resto."}}}
```

Mira las medianas. El mismo trabajo, **diez veces** más lento.

Con el Vec en orden, de cada viaje a la estantería salen ocho sumas. A saltos, una sola: las otras siete se quedan en el bolsillo sin usar, y cuando por fin se necesitan, ya no están. Y la lista enlazada es peor de lo que parece: para saber dónde está el número siguiente, hay que esperar a haber leído este. No se puede pedir nada por adelantado.

Por eso, en Rust, la respuesta casi siempre es **un Vec**. Lo dijimos en el capítulo 13, en la tabla «¿Cuál elijo?». Ahora sabes por qué.

### 6 · ¿Dónde se va el tiempo?

Supón que un programa lee dos mil notas, las ordena y busca la del medio, y quieres que vaya más rápido. ¿Por dónde empiezas?

**Por no adivinar.** Un **perfilador** ejecuta el programa y apunta en qué función se pasa cada instrucción. Uno que viene en casi todos los Linux es `valgrind --tool=callgrind`:

```text
fn lee(texto: &str) -> Vec<u32>          // trocea el texto en números
fn ordena(v: &mut [u32])                 // el método de la burbuja
fn mediana(v: &[u32]) -> u32             // coge la del medio
```

```text
$ valgrind --tool=callgrind ./notas
$ callgrind_annotate --inclusive=yes callgrind.out.*
20,745,982 (100.0%)  PROGRAM TOTALS
19,019,519 (91.68%)  => …::ordena (1x)
   379,566 ( 1.83%)  => …::lee (1x)
         7 ( 0.00%)  => …::mediana (1x)
```

Más del 90 % del trabajo está en `ordena`. Si hubieras dedicado la tarde a mejorar `lee`, lo mejor que podrías haber ganado es menos de un 2 %. Y `mediana`, siete instrucciones: ni la mires.

Cambiando la burbuja por el `sort_unstable` de la biblioteca, el programa entero pasa de unos 20,7 millones de instrucciones a **1,8**. Una sola línea, en el sitio justo.

Donald Knuth lo dejó escrito en 1974, en un [artículo](https://doi.org/10.1145/356635.356640) que se cita mucho y se lee poco: hay que olvidarse de las pequeñas mejoras casi siempre, porque optimizar antes de tiempo es **la raíz de todos los males**. Y en la frase siguiente añadía que el 3 % que queda **no se debe dejar escapar**. Pero para encontrar ese 3 %, primero hay que medir.

### 7 · Lo que debía del capítulo 24

Ahora sí, lo he medido como se debe: cada cosa siete veces, la mediana, y todo dentro de funciones, para que Python juegue en igualdad de condiciones.

| | Una vez, en el 24 | Siete veces, la mediana |
|---|---|---|
| Diez millones de cuentas, Python frente a Rust | 53 veces más rápido | **unas 60** veces |
| Un millón de `doble`, cruzando la frontera | más del triple de lento | **unas 4 veces y media** más lento |

Las conclusiones aguantan: hacer todo el trabajo en Rust compensa, y cruzar la frontera para cada cosita, no. Pero los números no eran exactos. Ni lo son estos: una tarde me salieron 56 veces, y otra, 64. Por eso se dan redondos. Y la primera vez, sin darme cuenta, ni siquiera estaba midiendo exactamente lo mismo.

::::{div}
:class: afondo
### 8 · Cuando la estadística también se engaña

Otro banco de pruebas, [Criterion](https://crates.io/crates/criterion), va un paso más allá: compara cada medida con la anterior y te dice si el cambio es de verdad o es ruido. Lo he ejecutado dos veces seguidas, **sin cambiar ni una coma**:

```text
bonita    time:   [3.6308 µs 3.6526 µs 3.6779 µs]
          change: [−8.0824% −5.8042% −3.7494%] (p = 0.00 < 0.05)
          Performance has improved.
```

«Ha mejorado un 6 %», y con mucha seguridad. Pero no he tocado nada. Y una tercera vez, otra vez sin tocar nada:

```text
bonita    time:   [3.7056 µs 3.7467 µs 3.7942 µs]
          change: [+3.6086% +4.9928% +6.3919%] (p = 0.00 < 0.05)
          Performance has regressed.
```

Ahora «ha empeorado un 5 %».

Las cuentas están bien hechas. Lo que falla es una premisa: que el ordenador esté igual en las dos medidas. El mío es un servidor que comparte procesador con otros, y entre una medida y otra, alguien había terminado su trabajo. Es lo que en estadística se llama un **error sistemático**: repetir más veces no lo arregla, porque empuja todas las medidas hacia el mismo lado.

Remedios: medir las dos versiones **intercaladas**, en vez de una después de otra; repetir el experimento otro día; y desconfiar de cualquier mejora pequeña que no sepas explicar.

### 9 · Contar en vez de cronometrar

Hay otra manera de medir que no tiene ruido: **contar instrucciones**. Callgrind ejecuta el programa en un procesador de mentira, y cuenta. La suma del apartado 1, con `-O`:

```text
$ valgrind --tool=callgrind ./suma
I   refs:      115,299,407
$ valgrind --tool=callgrind ./suma
I   refs:      115,299,407
```

El mismo número, al dígito, una vez y otra. Es perfecto para comparar dos versiones de un programa sin que el ruido moleste.

Pero tiene dos pegas. El programa va muchísimo más lento mientras lo cuentas: el del apartado 6, que tarda unos 5 milisegundos, con callgrind tarda más de 400.

Y, sobre todo, una instrucción que espera a la memoria cuenta igual que una que no espera. He contado el Vec del apartado 5, sumado en orden y a saltos, con el mismo programa:

| | Instrucciones | Tiempo de las sumas |
|---|---|---|
| En orden | 132 434 246 | unos 10 ms |
| A saltos | 132 434 257 | unos 27 ms |

Once instrucciones de diferencia, entre ciento treinta y dos millones. Para callgrind, es el mismo trabajo. El reloj, en cambio, dice que tarda casi el triple.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| El cronómetro | `Instant::now()` | `clock_gettime` | `time.perf_counter()` |
| Que no se salte el trabajo | `black_box` | `volatile`, o un truco con ensamblador | No hace falta: no se lo salta nunca |
| El banco de pruebas | `divan`, Criterion | Un bucle a mano con el cronómetro | `timeit` |
| ¿Dónde se va el tiempo? | callgrind, `perf` | callgrind, `perf` | `cProfile` |

Python no se salta nunca el trabajo porque no tiene un compilador que optimice como el de Rust. Por eso, en Python, la trampa del apartado 2 no existe. Y por eso mismo va más lento.
:::

## Conexiones

- **Matemáticas.** Si en un bar hay diez personas que ganan 2000 euros al mes y entra una que gana dos millones, el sueldo **medio** del bar pasa a ser de unos 180 000 euros. El **mediano** sigue en 2000. Por eso las estadísticas de sueldos dan la mediana, y por eso los bancos de pruebas también. En estadística, a la mediana se la llama **robusta**: aguanta que algunos datos sean disparatados.
- **El 3 % de Knuth.** El programa del apartado 6 pasaba más del 90 % del tiempo en una función de nueve líneas. No es casualidad: en casi todos los programas, el tiempo se concentra en muy pocos sitios. Lo difícil no es arreglarlos, sino **encontrarlos**. Y la ley de Amdahl, que vimos con los hilos en el capítulo 19, dice cuánto puedes ganar como mucho: si una parte pesa menos del 2 %, por mucho que la mejores, el programa no irá ni un 2 % más rápido.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"julia","ruta":"/capitulos/rendimiento","texto":"Allí medir es costumbre: con @btime, que también repite y se queda con lo mejor."},
{"libro":"c","ruta":"/capitulos/optimizador","texto":"Lo que hace el optimizador cuando nadie le mira, y por qué hay que esconderle los resultados."},
{"libro":"python","ruta":"/capitulos/tuplas-y-conjuntos#medir-con-timeit","texto":"timeit, de serie: repite, y te aconseja fijarte en la medida más rápida."},
{"libro":"go","ruta":"/capitulos/medir","texto":"Los bancos de pruebas vienen con el lenguaje: go test -bench."}
]}
```

## La grieta

Ya tienes todas las herramientas. Sabes dejar que el compilador te ayude, partir el programa en módulos, probarlo, hablar con otros lenguajes y medir.

Es hora de usarlas todas juntas, en algo de verdad. En el libro de C, el último proyecto fue **contar las palabras del Quijote**: más de dos millones de bytes, con su tabla hash hecha a mano, sus `malloc` y sus `free`, en unos treinta o cincuenta milisegundos.

¿Cómo se hace en Rust? ¿Saldrá igual de rápido sin tocar ni un puntero? ¿Y si usamos los dos núcleos del ordenador a la vez?

## Ejercicios

1. **Tres fallos.** Este programa quiere saber cuánto tarda `ordena`. Encuentra tres cosas que hacen que la medida no valga. Pista: se compila con `rustc programa.rs`.

   ```text
   let reloj = Instant::now();
   ordena(&mut notas);
   println!("{:?}", notas);
   println!("{:?}", reloj.elapsed());
   ```

2. **Media o mediana.** Nueve medidas, en microsegundos: 12, 11, 13, 12, 250, 12, 11, 13 y 12. Calcula la media y la mediana. ¿Cuál dirías, si te preguntan cuánto tarda?

3. **Demasiado rápido.** Un compañero te enseña orgulloso que su función de cuadrados ya tarda 0 nanosegundos. Esta es su medida. ¿Qué ha pasado? ¿Cómo lo arreglarías?

   ```text
   let reloj = Instant::now();
   for n in 0..1_000_000 {
       let _ = cuadrado(n);
   }
   println!("{:?}", reloj.elapsed());
   ```

4. **Filas o columnas.** Una tabla de 2000 × 2000 números está guardada en un Vec, fila tras fila. ¿Qué irá más rápido, sumarla recorriendo las filas o recorriendo las columnas? ¿Por qué?

5. **¿Dónde merece la pena?** Un programa tarda 10 segundos. El perfilador dice: `ordena`, 92 %; `lee`, 2 %; el resto, 6 %. ¿Cuánto tardará si haces `lee` diez veces más rápida? ¿Y si haces lo mismo con `ordena`?

6. **¿Es justo?** Alguien compara el mismo algoritmo en Rust y en Python. El de Rust lo compila con `cargo build` y lo mide una vez, mientras se actualiza el sistema. ¿Qué le dirías?

::::{div}
:class: afondo
7. **¿Siempre el HashMap?** Para buscar un nombre entre diez, ¿qué crees que irá más rápido: recorrer un `Vec` de diez parejas, o preguntarle a un `HashMap`? Escribe un banco de pruebas con `divan` y compruébalo.

8. **Lo que no ve el contador.** Callgrind dice que el programa que suma el Vec en orden y el que lo suma a saltos ejecutan las mismas instrucciones, a once de diferencia. ¿Cómo puede ser que uno tarde casi el triple? ¿Qué medirías para verlo?
::::

## Solucionario

1. (1) Está sin optimizar: hay que compilar con `-O`. (2) Mide una sola vez. (3) Dentro del cronómetro está también el `println!` de las notas, que escribir en la terminal es lentísimo: el `elapsed` debe ir justo después de `ordena`. Y aún hay una cuarta: si las notas ya estaban ordenadas de antes, la medida no dice nada de una lista desordenada.
2. Ordenadas: 11, 11, 12, 12, **12**, 12, 13, 13, 250. La mediana es 12. La media, $346 / 9 \approx 38{,}4$: tres veces más, y ninguna de las nueve medidas se parece a ella. Diría 12 µs, y que una vez tardó 250.
3. Nadie mira el resultado, y el compilador se ha saltado el bucle entero (apartado 2). Con `black_box(cuadrado(black_box(n)))`.
4. Por filas, porque recorre la memoria en orden, y cada tira que trae el procesador se aprovecha entera. Por columnas, salta 2000 números cada vez. En mi ordenador, unos 12 milisegundos por filas y unos 17 por columnas. La diferencia es pequeña porque su caché es enorme y la tabla casi cabe entera. En un portátil se nota mucho más.
5. `lee` pasa de 0,2 s a 0,02: el programa tarda 9,82 s. Has ganado menos de un 2 %. `ordena` pasa de 9,2 s a 0,92: el programa tarda **1,72** s, casi seis veces menos.
6. Tres cosas: que compile con `--release`; que mida muchas veces y dé la mediana; y que lo haga con el ordenador tranquilo. Y, ya puestos, que mida también el de Python con `timeit`, en las mismas condiciones.

::::{div}
:class: afondo
7. Con diez, el `Vec`. En mi ordenador, buscar en el Vec tarda unos 5 nanosegundos, y en el HashMap, unos 17: para responder, el HashMap tiene que calcular primero un hash del nombre, y eso cuesta más que mirar diez parejas que están todas juntas en la caché. Con mil nombres, la cosa cambia. Por eso se mide.
8. Porque las instrucciones no son todo: a saltos, muchas tienen que **esperar** a que llegue el número de la memoria, y la espera no cuenta como instrucción. Hay que mirar el reloj, o contar los fallos de caché. Callgrind también sabe contarlos, con `--cache-sim=yes`.
::::
