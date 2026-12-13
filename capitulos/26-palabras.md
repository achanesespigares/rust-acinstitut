---
title: "Proyecto: contar palabras, de C a Rust"
subtitle: El Quijote entero, traducido sin quitar ni añadir nada
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Punto de partida

En el capítulo IX de la primera parte del *Quijote*, Cervantes cuenta cómo encontró el resto de la historia. Estaba en el Alcaná de Toledo, un mercado, y un muchacho vendía unos cartapacios viejos escritos en árabe. Leyó en un margen «Dulcinea del Toboso», los compró todos por medio real y buscó a un morisco que se los tradujera.

Le pidió que los pusiera en castellano «sin quitarles ni añadirles nada». El traductor cobró dos arrobas de pasas y dos fanegas de trigo, y en poco más de mes y medio lo tradujo todo.

Un buen traductor no cambia cada palabra por otra. Lee lo que quiere decir cada frase, y lo dice como lo diría alguien de la otra lengua. Lo que no puede hacer es cambiar la historia.

## La pregunta

El libro de C de esta colección acaba con un proyecto: un programa que lee el *Quijote* entero y dice qué palabras usa más Cervantes. Tiene 173 líneas, con su tabla hash hecha a mano, sus `malloc` y sus `free`.

¿Cómo se traduce ese programa a Rust? No línea a línea, sino como lo escribiría alguien que piensa en Rust. ¿Qué desaparece? ¿Qué sale nuevo? ¿Y qué pasa si, en vez de un traductor, ponemos dos?

## La idea

El programa de C hace cinco cosas, una detrás de otra. En Rust, cada una tiene ya su pieza:

| Lo que hace | En C | En Rust |
|---|---|---|
| **Leer** el libro | `fread` y `realloc` en un bucle | `fs::read_to_string` |
| **Partir** en palabras | `letra`, mirando los bytes de UTF-8 | `split` y `is_alphabetic` |
| **Contar** cada palabra | Una tabla hash a mano | `HashMap` y `entry` |
| **Ordenar** | `qsort` con `compara` | `sort_by` |
| **Liberar** | `vacia` y varios `free` | Nada: cada dueño libera lo suyo |

La traducción tiene que ser **fiel**: con el mismo libro y las mismas reglas, tiene que escribir exactamente lo mismo que el programa de C. Las reglas son las de siempre en esta colección:

- Una **palabra** es un trozo de letras seguidas. Cualquier otra cosa la corta: un espacio, una coma, una raya o un número.
- Todo se pasa a **minúsculas**, pero las tildes se quedan: `á` no es `a`.
- Se **ordenan** de más a menos veces y, si empatan, por orden alfabético de sus bytes.

El texto es `textos/quijote.txt`, en el [repositorio de este libro](https://github.com/achanesespigares/rust-acinstitut/blob/main/textos/quijote.txt), el mismo que usa el libro de C. Es *El ingenioso hidalgo don Quijote de la Mancha*, de Miguel de Cervantes (1605 y 1615), de dominio público. La transcripción es de Joaquín Cuenca Abela y de un voluntario anónimo, sacada de [Project Gutenberg](https://www.gutenberg.org/ebooks/2000) sin su licencia ni sus menciones del principio y del final. Son 2 168 288 bytes. Para ejecutar los programas del capítulo, descárgalo y déjalo junto al programa.

## Construcción

Los cuatro primeros apartados traducen las piezas, una a una, con textos cortos. El quinto las junta y lee el libro entero. El sexto las prueba. Y los dos últimos van más allá del programa de C: sin copias, y con dos hilos.

### 1 · Leer el libro entero

:::{tip} Predice
En C, `lee_todo` empezaba con un bloque pequeño y lo iba duplicando con `realloc`. El archivo tiene 61 bytes. ¿Cuántos bytes tendrá el bloque en Rust?
:::

```rust
use std::fs;

fn main() {
    let texto = fs::read_to_string("mancha.txt").unwrap();
    println!("{} bytes: {texto}", texto.len());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-1.json","config":{"etiqueta":"leer","titulo":"Una sola reserva","idea":"Antes de leer, read_to_string pregunta cuánto ocupa el archivo, y pide justo eso."}}
```

Una línea hace lo que en C eran veinte. Y lo hace mejor: antes de leer, `read_to_string` pregunta al sistema cuánto ocupa el archivo, y reserva **61 bytes justos**. Ni un `realloc`, ni bytes de sobra.

Pero lo importante no es lo que ahorra, sino lo que devuelve: un `String`. Y un `String`, en Rust, es una promesa: dentro solo hay **UTF-8 correcto**. En C, el texto eran bytes, sin más. ¿Y si el archivo no es UTF-8?

:::{tip} Predice
`espana.txt` tiene la palabra «España» escrita como se escribía antes de UTF-8: la `ñ` es un solo byte, `0xF1`. ¿Qué hará `read_to_string`?
:::

```rust
use std::fs;

fn main() {
    match fs::read_to_string("espana.txt") {
        Ok(texto) => println!("{texto}"),
        Err(e) => println!("No se puede: {e}"),
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-2.json","config":{"etiqueta":"UTF-8","titulo":"Un byte que no encaja","idea":"El archivo se lee bien, pero el byte 0xF1, solo, no es UTF-8. Y un String no puede tenerlo."}}
```

No se puede: *stream did not contain valid UTF-8*, «el contenido no era UTF-8 válido». El programa de C habría seguido adelante: para su `letra`, el byte `0xF1` no es una letra, y habría partido «España» en «espa» y «a» sin avisar.

Rust lo comprueba **una vez**, al leer. A partir de ahí, todo el programa puede fiarse: cada `&str` que salga de este texto será UTF-8 correcto, y nadie tendrá que volver a mirarlo. Si de verdad quieres los bytes sin comprobar, existe `fs::read`, que devuelve un `Vec<u8>`.

### 2 · Partir en palabras

:::{tip} Predice
El texto es `"¡Él, SEÑOR!"`, y se parte por todo lo que no es una letra. ¿Cuántos trozos saldrán?
:::

```rust
fn main() {
    let texto = String::from("¡Él, SEÑOR!");
    for p in texto.split(|c: char| !c.is_alphabetic()) {
        let m = p.to_lowercase();
        println!("[{p}] → [{m}]");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-3.json","config":{"etiqueta":"split","titulo":"Cortar por lo que no es letra","idea":"Cada trozo p es un &str que señala dentro de texto: no se copia nada. Solo to_lowercase pide un bloque nuevo."}}
```

Salen **cinco** trozos, y tres están vacíos. `split` corta en cada carácter que no es una letra, y entre `¡` y `É` no hay nada: un trozo vacío. Entre `,` y el espacio, otro. Y después de `!`, otro más. Por eso, en el programa de verdad, irá detrás un `.filter(|p| !p.is_empty())`, que se queda solo con los que tienen algo.

Fíjate en el montón. Los trozos `p` no ocupan nada nuevo: cada uno es un `&str`, una dirección y una longitud que señalan **dentro** de `texto` (capítulo 8). Lo único que pide un bloque es `to_lowercase`, que escribe la palabra en minúsculas en un `String` nuevo.

¿Y las letras de dos bytes? `is_alphabetic` trabaja con `char`, que es ya la letra entera: `É` es un `char`, aunque en UTF-8 ocupe dos bytes. Toda la cuenta de bytes que hacía `letra` en C, Rust la hace por debajo. Para las letras que salen en el *Quijote*, `is_alphabetic` dice lo mismo que la regla de C. Para otras lenguas, no siempre (ejercicio 8).

### 3 · Contar

:::{tip} Predice
Ocho palabras, y algunas se repiten. ¿Cuántas casillas tendrá el `HashMap` al final?
:::

```rust
use std::collections::HashMap;

fn main() {
    let mut cuenta: HashMap<&str, u32> = HashMap::new();
    let texto = "el sol y el mar y el cielo";
    for p in texto.split(' ') {
        *cuenta.entry(p).or_insert(0) += 1;
    }
    println!("{} distintas", cuenta.len());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-4.json","config":{"etiqueta":"entry","titulo":"El archivador que crece solo","idea":"entry busca la palabra. Si no está, or_insert la mete con un 0. Y en los dos casos devuelve dónde está su número, para sumarle 1."}}
```

Es el archivador del capítulo 13. La tabla del libro de C, con su `hash`, sus cubetas, su `crece` y su `vacia`, aquí es una línea:

```text
*cuenta.entry(p).or_insert(0) += 1;
```

`entry` busca la palabra **una sola vez**. Si ya está, devuelve dónde está su número. Si no, `or_insert(0)` la mete con un 0. En los dos casos, el `*` llega hasta el número y le suma 1.

Y la tabla crece sola, como la de C. Mira el montón: con la primera palabra pide un bloque de 4 casillas, y cuando ya no caben más, uno de 8, al que se muda. Al final hay 8 casillas para 5 palabras: un archivador lleno sería lento, y siempre se dejan huecos.

### 4 · Ordenar

:::{tip} Predice
`el` sale 3 veces, `y` 2, y las demás 1. Entre `cielo`, `mar` y `sol`, que empatan, ¿cuál irá primero?
:::

```rust
use std::collections::HashMap;

fn main() {
    let mut cuenta: HashMap<&str, u32> = HashMap::new();
    for p in "el sol y el mar y el cielo".split(' ') {
        *cuenta.entry(p).or_insert(0) += 1;
    }
    let mut todas: Vec<(&&str, &u32)> = cuenta.iter().collect();
    todas.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (p, n) in &todas {
        println!("{n:7} {p}");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-5.json","config":{"etiqueta":"sort_by","titulo":"De más a menos","idea":"todas no copia las palabras: cada pareja son dos préstamos de lo que hay en cuenta."}}
```

Un `HashMap` no tiene orden: guarda cada palabra donde le dice su hash. Para ordenarlas, hay que sacarlas a un `Vec` y ordenarlo.

`sort_by` recibe una closure (capítulo 15) que compara dos parejas y dice cuál va antes. Primero, `b.1.cmp(a.1)`: el número de veces, al revés, para que vaya de más a menos. `then` solo se mira si empatan: entonces, `a.0.cmp(b.0)`, por orden alfabético. Así sale `cielo`, `mar` y `sol`. Es lo mismo que hacía `compara` en C, con `strcmp`.

`todas` no tiene ninguna palabra suya: `cuenta.iter()` presta cada pareja. ¿Y si alguien vaciara `cuenta` antes de usar `todas`?

:::{tip} Predice
Ahora se libera `cuenta` justo después de sacar las parejas. En C, sería llamar a `vacia` antes de escribir. ¿Qué pasará?
:::

```rust
use std::collections::HashMap;

fn main() {
    let mut cuenta: HashMap<&str, u32> = HashMap::new();
    for p in "el sol y el mar y el cielo".split(' ') {
        *cuenta.entry(p).or_insert(0) += 1;
    }
    let mut todas: Vec<(&&str, &u32)> = cuenta.iter().collect();
    drop(cuenta);
    todas.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (p, n) in &todas {
        println!("{n:7} {p}");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-6.json","config":{"etiqueta":"E0505","titulo":"Vaciar el archivador con la lista en la mano","idea":"todas está hecha de préstamos de cuenta. Mientras alguien vaya a usarla, cuenta no se puede soltar.","vidas":[{"nombre":"cuenta","de":4,"a":9},{"nombre":"todas","de":8,"a":12,"presta":"cuenta"}]}}
```

No compila: E0505, no se puede soltar `cuenta` mientras está prestada. En C, el mismo error compila sin una queja: `todas` se queda llena de punteros a entradas liberadas, y el programa escribe lo que haya en esa memoria. Con suerte, basura. Con mala suerte, la respuesta correcta, hasta el día que deja de serlo. Es justo lo que vigilaban ASan y Valgrind en el libro de C. Aquí lo vigila el compilador, antes de ejecutar nada.

### 5 · El libro entero

:::{tip} Predice
¿Cuántas líneas tendrá el programa en Rust? El de C tenía 173.
:::

```text
use std::collections::HashMap;
use std::fs;

fn main() {
    let texto = fs::read_to_string("quijote.txt").expect("no se puede leer quijote.txt");
    let mut cuenta: HashMap<String, u32> = HashMap::new();
    let mut total = 0;
    for p in texto.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()) {
        *cuenta.entry(p.to_lowercase()).or_insert(0) += 1;
        total += 1;
    }
    let mut todas: Vec<(&String, &u32)> = cuenta.iter().collect();
    todas.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("{total} palabras, {} distintas", cuenta.len());
    for (p, n) in todas.iter().take(10) {
        println!("{n:7} {p}");
    }
}
```

Dieciocho líneas. Y esto es lo que escribe:

```text
383633 palabras, 22943 distintas
  20769 que
  18410 de
  18272 y
  10492 la
   9876 a
   8285 en
   8265 el
   6346 no
   4769 los
   4752 se
```

Lo mismo, byte a byte, que el programa de C y que el de Python de la caja de abajo: lo he comprobado con `diff`. La palabra que más usa Cervantes es `que`, y detrás vienen `de` e `y`: las que unen a las demás.

Solo hay una diferencia con el de C, y no se ve en la salida. Valgrind (capítulo 23 del libro de C) cuenta cuántos bloques pide cada uno:

| | Reservas | Liberaciones | Fugas |
|---|---|---|---|
| C | 45 918 | 45 918 | Ninguna |
| Rust | 383 660 | 383 658 | Ninguna |

Ninguno de los dos pierde nada. A Rust le quedan dos bloques sin liberar, de la propia biblioteca, que Valgrind encuentra todavía en uso al acabar el programa: no son fugas. Pero Rust pide **ocho veces más bloques**. ¿Por qué? Mira otra vez la línea que cuenta: `p.to_lowercase()` escribe la palabra en un `String` nuevo **cada vez**, aunque la palabra ya esté en la tabla. Son 383 633 palabras y 383 633 reservas. El programa de C solo copiaba una palabra la primera vez que la veía. Lo arreglaremos en el apartado 7.

### 6 · Probar las piezas

Que el libro entero dé lo mismo que el de C es una buena señal, pero no prueba las reglas una a una. Las mismas nueve pruebas que en el libro de C, ahora con `#[test]` (capítulo 23):

:::{tip} Predice
La segunda versión usa `is_alphanumeric`, que acepta letras **y números**. La tercera, `split_whitespace`, que corta solo por los espacios. ¿Qué pruebas fallarán con cada una?
:::

```rust
fn palabras(texto: &str) -> Vec<String> {
    texto
        .split(|c: char| !c.is_alphabetic())
        .filter(|p| !p.is_empty())
        .map(|p| p.to_lowercase())
        .collect()
}

#[test]
fn una_frase() {
    assert_eq!(palabras("En un lugar de la Mancha").len(), 6);
}

#[test]
fn vacio() {
    assert_eq!(palabras("").len(), 0);
}

#[test]
fn solo_signos() {
    assert_eq!(palabras("¿¡—!?").len(), 0);
}

#[test]
fn tilde() {
    assert_eq!(palabras("¡ÉL!"), ["él"]);
}

#[test]
fn enie() {
    assert_eq!(palabras("SEÑOR"), ["señor"]);
}

#[test]
fn dieresis() {
    assert_eq!(palabras("PINGÜINO"), ["pingüino"]);
}

#[test]
fn guion() {
    assert_eq!(palabras("bien-hecho"), ["bien", "hecho"]);
}

#[test]
fn numero() {
    assert_eq!(palabras("año 1605"), ["año"]);
}

#[test]
fn por() {
    assert_eq!(palabras("3×4").len(), 0);
}
```

```{anywidget} ../widgets/pruebas.mjs
{"archivo":"datos/pruebas/26-palabras-9.json","config":{"etiqueta":"nueve pruebas","titulo":"Las reglas, una a una","idea":"Las nueve pruebas son siempre las mismas. Lo que cambia es la manera de partir.","versiones":[{"rotulo":"is_alphabetic","nota":"La de verdad. Una prueba por regla, y todas en verde."},{"rotulo":"is_alphanumeric","cambia":{"!c.is_alphabetic()":"!c.is_alphanumeric()"},"nota":"Los números pasan por palabras: «1605», y el «3» y el «4» de «3×4». El signo × sigue cortando."},{"rotulo":"split_whitespace","cambia":{".split(|c: char| !c.is_alphabetic())":".split_whitespace()"},"nota":"Es lo que hace <code>wc -w</code>: una palabra es lo que hay entre espacios. Los signos se quedan pegados: «¡él!», «bien-hecho»."},{"rotulo":"sin filter","cambia":{"        .filter(|p| !p.is_empty())\n":""},"nota":"Sin el filtro, los trozos vacíos cuentan como palabras. Y hay muchos: entre una coma y un espacio siempre hay uno."}]}}
```

Cada prueba es una regla con nombre. Si un día alguien cambia la manera de partir, la prueba que se pone en rojo dice **qué regla** ha roto.

### 7 · Sin copias

El programa del apartado 5 pide un bloque por cada palabra que lee, solo para escribirla en minúsculas. La idea para no hacerlo es sencilla: pasar a minúsculas **el libro entero, una sola vez**, y después contar trozos de ese texto, sin copiar ninguno. Las claves del `HashMap` ya no son `String`, sino `&str`: préstamos del texto.

:::{tip} Predice
`cuenta` devuelve un `HashMap<&str, u32>`. ¿A quién apuntan sus claves?
:::

```rust
use std::collections::HashMap;

fn cuenta(texto: &str) -> HashMap<&str, u32> {
    let mut veces = HashMap::new();
    for p in texto
        .split(|c: char| !c.is_alphabetic())
        .filter(|p| !p.is_empty())
    {
        *veces.entry(p).or_insert(0) += 1;
    }
    veces
}

fn main() {
    let minusculas = "Sí y SÍ".to_lowercase();
    let veces = cuenta(&minusculas);
    println!("{} distintas; «sí», {} veces", veces.len(), veces["sí"]);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-7.json","config":{"etiqueta":"&str","titulo":"Claves prestadas","idea":"Cada clave del HashMap es un trozo de minusculas: una dirección y una longitud. Las palabras no se copian nunca."}}
```

Las claves señalan dentro de `minusculas`. La firma de `cuenta` lo dice todo: entra un `&str` y sale un `HashMap<&str, u32>`. Por las reglas del capítulo 10, los préstamos que salen vienen del que entra. El `HashMap` vive de prestado, y el compilador no le dejará vivir más que el texto.

:::{tip} Predice
Ahora `minusculas` se crea dentro de unas llaves, y el `HashMap` se usa fuera. ¿Compila?
:::

```rust
use std::collections::HashMap;

fn cuenta(texto: &str) -> HashMap<&str, u32> {
    let mut veces = HashMap::new();
    for p in texto
        .split(|c: char| !c.is_alphabetic())
        .filter(|p| !p.is_empty())
    {
        *veces.entry(p).or_insert(0) += 1;
    }
    veces
}

fn main() {
    let veces;
    {
        let minusculas = "Sí y SÍ".to_lowercase();
        veces = cuenta(&minusculas);
    }
    println!("{} distintas", veces.len());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-8.json","config":{"etiqueta":"E0597","titulo":"Un archivador de papeles ajenos","idea":"Las claves de veces son trozos de minusculas. Cuando minusculas se libera en la línea 19, veces se quedaría con claves que no señalan a nada.","vidas":[{"nombre":"minusculas","de":17,"a":19},{"nombre":"veces","de":18,"a":20,"presta":"minusculas"}]}}
```

E0597: `minusculas` no vive lo suficiente. En C, esta trampa no tiene guardia: si la tabla guardara punteros al texto en vez de copias con `strdup`, y alguien liberara el texto antes, la tabla se llenaría de punteros colgantes. Por eso el programa de C copiaba cada palabra nueva: para no tener que fiarse de nadie. En Rust, el compilador vigila los plazos, y se puede prestar sin miedo.

Con el libro entero:

| | Reservas | Liberaciones |
|---|---|---|
| C | 45 918 | 45 918 |
| Rust, una copia por palabra | 383 660 | 383 658 |
| Rust, sin copias | 28 | 26 |

De 383 660 bloques a 28: el texto, su copia en minúsculas, el archivador y sus mudanzas, y poco más. Y la salida, la misma.

### 8 · Dos traductores

El morisco de Toledo tardó mes y medio. Con dos traductores, cada uno con medio libro, ¿habrían tardado la mitad? Solo si los dos trabajan a la vez y cada uno sin esperar al otro. Mi ordenador tiene dos núcleos (capítulo 19): dos traductores.

El plan es este:

1. **Cortar** el texto en dos mitades, sin partir ninguna palabra.
2. Cada hilo pasa **su mitad** a minúsculas y la **cuenta** en su propio `HashMap`. No comparten nada: no hace falta ningún `Mutex`.
3. Al final, se **juntan** los dos `HashMap` en uno, sumando.

```text
fn corte(texto: &str) -> usize {
    let mut i = texto.len() / 2;
    while !texto.is_char_boundary(i) || texto[i..].starts_with(char::is_alphabetic) {
        i += 1;
    }
    i
}

fn main() {
    let texto = fs::read_to_string("quijote.txt").expect("no se puede leer quijote.txt");
    let (a, b) = texto.split_at(corte(&texto));
    let (a, b) = thread::scope(|s| {
        let otro = s.spawn(|| a.to_lowercase());
        let b = b.to_lowercase();
        (otro.join().unwrap(), b)
    });
    let total = thread::scope(|s| {
        let otro = s.spawn(|| cuenta(&a));
        let mut mia = cuenta(&b);
        for (p, n) in otro.join().unwrap() {
            *mia.entry(p).or_insert(0) += n;
        }
        mia
    });
    // … y se ordena y se escribe como antes
}
```

`corte` empieza en la mitad del texto y avanza hasta un sitio donde se pueda cortar. Tiene que cumplir dos cosas. La primera, `is_char_boundary`: no estar a media letra, entre los dos bytes de una `ñ` (A fondo, apartado 9). La segunda, no estar a media palabra: si lo que viene es una letra, sigue avanzando.

Después, dos veces lo mismo: `thread::scope` (capítulo 19) lanza **otro** hilo con la mitad `a`, y el hilo principal, mientras, hace la `b`. Así trabajan los dos a la vez. Los hilos toman prestados `a` y `b`, y `scope` garantiza que acaban antes de que se suelten. Por eso no hace falta ni `move` ni `Arc`.

Y lo que dice el reloj, como en el capítulo 25: 101 veces cada uno, contando el libro desde que ya está leído hasta que la tabla está llena.

:::{tip} Predice
¿Irá más deprisa el programa de C o el primero de Rust? ¿Y cuánto ganarán los dos hilos?
:::

```{anywidget} ../widgets/medidas.mjs
{"archivo":"datos/medidas/26-palabras-1.json","config":{"etiqueta":"el reloj","titulo":"Contar el Quijote","idea":"Las cuatro maneras cuentan lo mismo. Cada barra, cuántas de las 101 veces tardaron eso.","rayas":["mediana"],"notas":{"En C (gcc -O2)":"El programa del libro de C, con su tabla a mano, compilado con <code>gcc -O2</code>. Copia cada palabra nueva con <code>strdup</code>, y mira los bytes de UTF-8 uno a uno.","Una copia por palabra":"La traducción directa, la del apartado 5. Pide un bloque por palabra, y aun así va igual de deprisa que la de C: pedir un bloque pequeño es muy rápido.","Sin copias":"Pasar a minúsculas el libro entero y contar trozos prestados. Algo más rápido, y con 28 reservas en lugar de 383 660.","Sin copias, dos hilos":"Dos núcleos, cada uno con medio libro. No tarda la mitad: juntar los dos archivadores, al final, lo hace un solo hilo."}}}
```

El programa de C y la traducción directa de Rust van **igual de deprisa**: unos 27 a 29 milisegundos. Rust no gana por ser Rust. Sin copias gana un poco más. Y con dos hilos, unos 16 milisegundos: no es la mitad, porque hay una parte que no se reparte. Juntar los dos archivadores lo hace un solo hilo, mientras el otro espera. Es la ley de Amdahl, del capítulo 19.

Lo que sí cambia es lo que ha costado escribirlo. Hacer esto mismo en C, con dos hilos, es posible. Pero cada hilo necesitaría su tabla a mano, habría que juntarlas a mano, y ningún compilador avisaría si los dos hilos tocaran la misma tabla a la vez. En Rust, si lo intentas, no compila.

::::{div}
:class: afondo
### 9 · Cortar sin romper nada

:::{tip} Predice
`"año"` tiene 3 letras, pero 4 bytes. Si lo cortas por la mitad, en el byte 2, ¿qué queda a cada lado?
:::

```rust
fn main() {
    let texto = String::from("año");
    let mitad = texto.len() / 2;
    let (a, b) = texto.split_at(mitad);
    println!("[{a}] [{b}]");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-10.json","config":{"etiqueta":"pánico","titulo":"Media ñ","idea":"La ñ son los bytes 1 y 2. Cortar en el 2 la partiría por la mitad, y un &str no puede empezar a media letra."}}
```

Pánico. El byte 2 es la segunda mitad de la `ñ`, y ningún `&str` puede empezar ni acabar ahí: no sería UTF-8. `split_at` lo comprueba, y prefiere pararlo todo a dar un trozo roto. Es la misma promesa del apartado 1: un `String` siempre es UTF-8 correcto, también cuando lo cortas.

En C, el mismo corte se haría sin un aviso, y cada mitad tendría medio carácter. Por eso `corte` pregunta antes con `is_char_boundary`.

La segunda condición de `corte`, no partir palabras, no la vigila nadie más que tú. Si cortas `caber` en `c` y `aber`, el programa no se queja: simplemente cuenta dos palabras que no existen (ejercicio 7).

### 10 · El hash de C, en Rust

El `HashMap` de Rust no usa la función `hash` del libro de C, sino una llamada **SipHash**. Es más lenta, pero tiene una ventaja: lleva una clave al azar, distinta en cada ejecución. Así nadie puede preparar un texto con miles de palabras que caigan en la misma casilla, que es el ataque de 2011 que vimos en el capítulo 13.

Pero el hash es una pieza que se puede cambiar. Basta con escribir un `Hasher`, un trait (capítulo 14) con dos métodos: `write`, que recibe los bytes, y `finish`, que da el resultado.

```text
use std::hash::{BuildHasherDefault, Hasher};

#[derive(Default)]
struct Djb2(u64);

impl Hasher for Djb2 {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = self.0.wrapping_mul(33).wrapping_add(b as u64);
        }
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

type Djb2Rapido = BuildHasherDefault<Djb2>;
```

Es el mismo `h = h * 33 + c` del libro de C. Falta el 5381 del principio: `Default` lo deja en 0. Con `HashMap<&str, u32, Djb2Rapido>`, el archivador usa este hash en vez de SipHash. En el libro sin copias, contar pasa de unos 19 milisegundos a unos 17. Ahorras un 10 %, a cambio de la protección. Para contar las palabras del *Quijote*, nadie te va a atacar. Para un servidor que cuenta lo que le mandan, mejor quedarse con SipHash.
::::

:::{admonition} La misma idea en tres lenguajes
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Leer el libro | `fs::read_to_string`, que comprueba el UTF-8 | `fread` y `realloc` | `open(…).read()` |
| Partir en palabras | `split(\|c\| !c.is_alphabetic())` | `letra`, mirando los bytes | `c.isalpha()`, letra a letra |
| Contar | `HashMap` y `entry` | Una tabla hash a mano | `collections.Counter` |
| Ordenar | `sort_by` con `then` | `qsort` con `compara` | `most_common(10)` |
| Liberar | Solo, al acabar cada bloque | `vacia` y `free` | El recolector |
| Con dos núcleos | `thread::scope`, y el compilador vigila | Hilos a mano, y nadie vigila | Procesos: los hilos del Python de siempre no calculan a la vez |

Este es el programa de Python. Escribe exactamente lo mismo que el de Rust y el de C, comprobado con `diff`:

```python
from collections import Counter
texto = open("quijote.txt", encoding="utf-8").read()
palabras = "".join(c.lower() if c.isalpha() else " " for c in texto).split()
cuenta = Counter(palabras)
print(len(palabras), "palabras,", len(cuenta), "distintas")
for p, n in cuenta.most_common(10):
    print(f"{n:7d} {p}")
```

En el Python de siempre, un cerrojo global, el GIL, deja calcular a un solo hilo a la vez. Desde Python 3.14 hay también una versión sin él, que [ya es oficial](https://peps.python.org/pep-0779/), pero se instala aparte.
:::

## Conexiones

- **La ley de Zipf.** Multiplica el puesto de cada palabra por las veces que sale. La décima, `se`: 10 × 4752 = 47 520. La vigésima, `como`: 20 × 2270 = 45 400. La centésima, `mis`: 100 × 388 = 38 800. La milésima, `obligado`: 1000 × 36 = 36 000. Salvo la primera, que va por libre, del puesto 2 al 1000 el producto siempre queda entre 35 640 y 57 855. Las veces que sale una palabra son, más o menos, **inversamente proporcionales** a su puesto. Lo observó el lingüista George Zipf en los años treinta, y pasa en casi cualquier libro, en casi cualquier lengua. Por eso hay tantas palabras que salen una sola vez: en el *Quijote*, 11 151, casi la mitad de las distintas.
- **MapReduce.** Lo de los dos hilos, partir el trabajo, contar cada trozo por su cuenta y juntar al final, tiene nombre. En 2004, dos ingenieros de Google, Jeffrey Dean y Sanjay Ghemawat, lo convirtieron en un sistema para repartir un cálculo entre miles de ordenadores. Y el ejemplo con el que lo explicaban en su [artículo](https://www.usenix.org/legacy/events/osdi04/tech/full_papers/dean/dean_html/index.html) era este mismo: contar cuántas veces sale cada palabra en un montón de documentos.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/capitulos/palabras","texto":"El original de la traducción: la tabla hash a mano, Valgrind y Cachegrind."},
{"libro":"python","ruta":"/capitulos/diccionarios","texto":"Counter, el archivador que ya sabe contar."},
{"libro":"cpp","ruta":"/capitulos/palabras","texto":"El mismo proyecto, con la tabla de la biblioteca y los destructores haciendo de free."},
{"libro":"haskell","ruta":"/capitulos/palabras","texto":"El mismo proyecto, con el mismo libro y la misma salida, sin una sola variable que cambie."},
{"libro":"go","ruta":"/capitulos/palabras","texto":"El mismo proyecto. Y los dos traductores, con gorrutinas y canales."}
]}
```

## La grieta

El programa de Python de la caja es el más corto de los tres. Pero en mi ordenador tarda unos 0,3 segundos en contar el libro, y el de Rust, menos de 30 milésimas. Diez veces más.

En el capítulo 24, Python llamaba a funciones de Rust. ¿Y si este contador, el rápido, se pudiera usar desde Python como si fuera de Python, con un `import` y nada más? Un módulo de verdad, que reciba un texto de Python y devuelva un diccionario de Python. Es el último proyecto: *Un módulo rápido para Python*.

## Ejercicios

1. **Las veinte primeras.** Cambia el `take(10)` por `take(20)`. ¿Qué palabras salen de la 11 a la 20?

2. **Los personajes.** Con `cuenta.get("quijote")`, ¿cuántas veces salen `quijote`, `sancho`, `dulcinea` y `rocinante`? ¿Por qué `get` devuelve un `Option`?

3. **Una sola vez.** ¿Cuántas palabras distintas salen una sola vez? Pista: `cuenta.values().filter(…).count()`.

4. **La más larga.** ¿Cuál es la palabra más larga del *Quijote*? ¿Es la misma si cuentas bytes, con `len`, que si cuentas letras, con `chars().count()`? Busca una palabra de 18 letras que tenga 19 bytes.

5. **Sin el filtro.** Quita el `.filter(|p| !p.is_empty())` del apartado 5. ¿Cuántas «palabras» cuenta ahora? ¿Cuál sale la primera, y cuántas veces?

6. **Tres y cuatro hilos.** Reparte el libro en tres trozos, o en cuatro. En un ordenador de dos núcleos, ¿crees que irá más deprisa que con dos? Mídelo con la mediana.

::::{div}
:class: afondo
7. **Cortar sin mirar.** En el programa de los dos hilos, cambia `corte(&texto)` por `texto.len() / 2`. Con el *Quijote*, ¿hay pánico? ¿Da lo mismo? ¿Qué palabra se ha partido?

8. **¿Antes o después?** El apartado 7 pasa a minúsculas el texto entero y después lo parte. El 5, al revés: parte y después pasa a minúsculas cada palabra. Con el *Quijote* da lo mismo. ¿Y con `"İstanbul"`, con la `İ` mayúscula y con punto del turco? Pruébalo, y mira qué letras salen de `"İ".to_lowercase()`.
::::

## Solucionario

1. `con` (4275), `por` (3945), `lo` (3492), `las` (3486), `le` (3420), `su` (3388), `don` (2714), `del` (2536), `me` (2345) y `como` (2270). Las mismas que en el libro de C.
2. `quijote`, 2241 veces; `sancho`, 2174; `dulcinea`, 286; `rocinante`, 207. `get` devuelve un `Option<&u32>` porque la palabra puede no estar: `cuenta.get("rust")` es `None`, y no un 0 inventado.
3. 11 151, casi la mitad de las 22 943 distintas (la ley de Zipf, en las conexiones).

   ```text
   let solas = cuenta.values().filter(|&&n| n == 1).count();
   ```
4. `bienintencionadamente`, 21 letras y 21 bytes: no tiene ninguna letra de dos bytes. Con `len` y con `chars().count()` sale la misma, pero no siempre el mismo orden: `correspondiéndoles` tiene 18 letras y 19 bytes, por la `é`.
5. 459 386 trozos, de los cuales 75 753 están vacíos. Y el primero de la lista sería la «palabra» vacía, con 75 753 veces, muy por delante de `que`. Las distintas pasan a ser 22 944: todas las de antes y la vacía.
6. No: en mi ordenador, con dos núcleos, tres y cuatro hilos van **más despacio** que dos, unos 15 y 16 milisegundos frente a 11 (contando solo el libro ya en minúsculas). Los hilos de más no tienen núcleo libre: se turnan, y encima hay más archivadores que juntar al final.

::::{div}
:class: afondo
7. No hay pánico: el byte 1 084 144 cae entre dos letras, no a media `ñ`. Pero cae a media palabra, la de «puede caber»: la parte en `c` y `aber`. Salen 383 634 palabras, una más, y 22 944 distintas, porque `aber` no existía. Las diez primeras no cambian. El fallo está ahí, pero no se ve. Por eso no basta con mirar la salida: hay que pensar dónde se corta.
8. `"İ".to_lowercase()` da dos caracteres: una `i` y un punto que se pone encima, U+0307. Y ese punto **no es una letra** para `is_alphabetic`. Partiendo primero, `İstanbul` es una palabra, `i̇stanbul`. Pasando primero a minúsculas, el punto corta: salen `i` y `stanbul`. Con el *Quijote* da lo mismo porque no tiene ninguna `İ`. Las reglas de las minúsculas son más complicadas de lo que parecen.
::::
