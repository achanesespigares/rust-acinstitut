# Erratas del original en español

Lo que han visto los seis revisores de la edición en inglés (29·XII·2026) al comprobar cada afirmación ejecutándola. El español no se ha tocado: lo decide Tony.
Lo que en inglés ya está bien se dice en `en/diferencias.txt` («Corregido un error del original»); donde aquí pone «En inglés, igual», mira allí si ya se ha corregido.

## Vistas al montar la edición en inglés

- `widgets/frontera.mjs` (capítulo 27, apartado 2): el visualizador enseña los asteriscos de «el *Quijote*», porque solo entiende **negrita** y `código`.
- `widgets/laboratorio.mjs`: con el botón Miri, de un programa que no compila dice «Compila. Pero Miri… se para en seco: mismatched types». Cargo compila después de escribir «Running», y el error cae en la parte del programa. Pasa igual en el Rust Playground de verdad.
- Cabecera de la web: se sale 21 px a 320 px de ancho, y entre 38 y 190 px de 640 a 820 px (medido con Chromium).
- `.github/workflows/publicar.yml`: no tiene el paso «Mapa del sitio», y `sitemap.xml` lleva `http://pre.render` en sus 31 direcciones.

## Portada y capítulos 0 a 5

Errores del español vistos al comprobar. Los tres primeros son de hecho; los demás, matices.

- `capitulos/01-compilar.md`, línea 244. Dice «lo deja en unos 435 kB». Debería decir «unos 445 kB»: el ejecutable mide 445 000 bytes (`cargo new`, `cargo build --release`, `stat -c %s`; igual con otro nombre de proyecto). 435 son KiB, lo que enseña `ls -lh`, y los 4,5 MB de la frase anterior son decimales (4 493 128 bytes). En inglés, igual (está arriba como hallazgo).
- `capitulos/02-variables.md`, línea 213. Dice que en un `char` cabe «cualquier letra de cualquier idioma, y también los emojis». No todos: `'🇪🇸'` no compila (`character literal may only contain one codepoint`), porque son dos caracteres de Unicode; `'😀'` sí. Debería decir «y también casi todos los emojis». Ejecutado. En inglés, igual (arriba).
- `capitulos/01-compilar.md`, línea 51. Dice «El signo `!` forma parte de su nombre». El nombre de la macro es `println`; el `!` es la forma de llamarla. Lo dice el propio compilador en el ejercicio 4 del capítulo: `a macro named `println` exists in another namespace` y `use `!` to invoke the macro` (en/checks/01-compiling-d.txt). Podría decir «El signo `!` dice que es una **macro**…». En inglés, igual, línea 51: `The `!` is part of its name: it says that it's a **macro**` → `The `!` says that it's a **macro**`.
- `capitulos/05-funciones.md`, línea 94. Dice «Rust adivina casi todos los tipos», y el recuadro del capítulo 1 (línea 152) se titula «El compilador no adivina». El capítulo 2 dice «deduce». Debería decir «deduce». En inglés, igual (arriba).
- `capitulos/01-compilar.md`, línea 257. Dice «Comprobado con Rust 1.100, GCC 15.2 y Python 3.13»; los demás capítulos que lo dicen, del 2 al 19, ponen GCC 13, y en esta máquina hay GCC 13.3. No he podido saber con cuál se comprobó; el resultado de la tabla es el mismo con 13.3 (en/checks/01-compiling-j.txt). En inglés, igual, misma línea.
- `capitulos/03-expresiones.md`, línea 24. Dice «Los dos lados de una operación son del mismo tipo, y el resultado también lo es». Vale para `+ - * / %`, pero en el apartado 8 del mismo capítulo `suma == tres` da un `bool` con dos `f64`. Bastaría «Los dos lados de una cuenta…». En inglés, igual, línea 24.
- `capitulos/00-como-leer.md`, línea 70. «Tienes dos formas» de probar tu código no cuenta el laboratorio del propio libro, que la portada presenta en su línea 40 y que funciona sin instalar nada. En inglés, igual, línea 70.

## Capítulos 6 a 10

Los cuatro están igual en inglés; los tres primeros tienen arriba su corrección inglesa, y el cuarto está en «Fuera de los capítulos».

- `capitulos/06-propiedad.md`, línea 237. Dice: «Es lo que dice la última frase del error E0382: `String`, *which does not implement the `Copy` trait*». Debería decir: «Es lo que dice una de las tres frases del error E0382». En el mensaje, esa frase es la primera que se lee (línea 2 del programa), y el visualizador del apartado 4 también la enseña la primera. Comprobado al compilar el programa del apartado 4 con rustc 1.100.1 y en `datos/trazas/06-propiedad-4.json`.
- `capitulos/08-trozos.md`, línea 115. Dice: «Fíjate en la dirección del bloque 1 antes y después de la línea 4». Debería decir: «Fíjate en a qué bloque apunta `lista` antes y después de la línea 4». La dirección del bloque 1 no cambia (0x5555555abd60 las dos veces; solo pasa a «liberado»): lo que cambia es el puntero de `lista`, que pasa al bloque 3 (0x5555555abda0). Comprobado en `datos/trazas/08-trozos-4.json`.
- `capitulos/08-trozos.md`, línea 169. Dice: «y los emojis, cuatro o más». Debería decir: «y casi todos los emojis, cuatro o más». ✅, ⭐, ☕ y ⚡ ocupan tres bytes. Comprobado ejecutando `len()` con cada uno.
- `widgets/traza-rust.mjs`, línea 673. Dice: «En la pila ocupa N bytes, los de todos sus campos». Con `Mezcla` (capítulo 9, apartado 9) sale «ocupa 8 bytes, los de todos sus campos», y el texto acaba de decir que los campos suman 6 y que el resto son huecos. Debería decir algo como «ocupa N bytes, con todos sus campos dentro». Comprobado con `size_of` y `offset_of!`: `b` en el 0, `a` en el 4, `c` en el 5 y dos bytes de relleno.

Solo de matiz: `capitulos/08-trozos.md`, línea 83, «coge unas letras que están en el programa y se las lleva al montón». Se copian, no se van: el texto del programa sigue ahí. «Y las copia en el montón» es más exacto, y es lo que dice el capítulo 6 (línea 60).

## Capítulos 11 a 15

Errores del español, del más grave al más leve.

- `capitulos/14-traits.md`, línea 327. Dice: «Un array tiene que ser todo del mismo tipo, y miden distinto». Debería decir que son dos tipos distintos, no que miden distinto: por ejemplo, «Un array tiene que ser todo del mismo tipo, y un cuadrado y un círculo son dos tipos distintos». Comprobado: `size_of` da 8 bytes para `Cuadrado { lado: f64 }` y 8 para `Circulo { radio: f64 }`, y el visualizador del mismo apartado lo enseña. En inglés está igual (ver la entrada de `14-traits.md`, línea 327).
- `capitulos/15-closures.md`, líneas 104 y 144. Dice que la norma es «hasta esa marca» y «hasta la marca». «Hasta» es un máximo, y el programa es `n >= corte`, un mínimo. Debería decir «a partir de esa marca» o «que llegue a esa marca». Comprobado con la traza 15-closures-2: con 7 da `true`; con 3, `false`. En inglés está igual (ver las entradas de `15-closures.md`, líneas 104 y 144).
- `capitulos/12-option.md`, línea 285 (apartado 10). `edad + 1` con un `u8` entra en pánico si el usuario escribe `255`: `attempt to add with overflow`, código 101 (ejecutado). El apartado acaba de decir que lo que escribe el usuario no debe dar un pánico, y el «Predice» avisa del límite del `u8`. Se arregla con `edad as u32 + 1`, que obliga a volver a grabar la traza, o se convierte en una pregunta para el lector. En inglés está igual. No lo he puesto como entrada porque toca el programa.
- `capitulos/12-option.md`, línea 260. Dice: «detrás de cada `?` tiene que haber un `Option`». El `Option` va delante: `a?` (comprobado con `comprobaciones/12-option-j.rs`). Debería decir «delante de cada `?`». El inglés ya lo dice bien (“in front of each `?`”).
- `capitulos/15-closures.md`, línea 403. Dice que `any` y `all` son casos particulares de `fold`. Dan el mismo resultado, pero `any` y `all` paran en cuanto lo saben y `fold` llega siempre al final. Ejecutado con `[1, 9, 9]`: `any` mira 2 datos y `fold`, 3; y `(1u32..).any(|n| n > 3)` termina con una fila sin fin. Bastaría con «`any` y `all`, además, paran en cuanto lo saben». En inglés está igual.
- `datos/trazas/12-option-10.json`, último paso antes del final (línea 16). El visualizador enseña `linea` con el texto `�UU`: son los bytes que quedan en el bloque del montón cuando ya se ha liberado. `linea` ya no existe en esa línea. En inglés está igual (`en/datos/trazas/12-option-10.json`, paso 22).

## Capítulos 16 a 19

### capitulos/18-abstraer.md · línea 406
DICE: «Pista: el apartado 8 del capítulo 3.»
DEBERÍA DECIR: «Pista: el apartado 9 del capítulo 3.»
CÓMO LO SÉ: El 8 es «Los decimales no son exactos»; el que explica `-O` y `-C overflow-checks=on` es el 9, «Con prisa, Rust no comprueba» (03-expresiones.md, líneas 198 y 233). En inglés está igual.

### capitulos/17-verificador.md · línea 292
DICE: «Puedes ver el de cualquier programa con `rustc --emit=mir programa.rs`.»
DEBERÍA DECIR: `rustc --edition 2024 --emit=mir programa.rs`
CÓMO LO SÉ: Sin edición, rustc usa la 2015. Ejecutado con los 146 programas grabados que compilan: fallan 5 (cuatro del capítulo 20, con E0670, y 22-modulos-5, con E0432), y con la edición salen los 146. En inglés está igual.

### capitulos/17-verificador.md · línea 273-292
DICE: El MIR de `cuenta` lleva `_4 = copy _3;` y `_5 = AddWithOverflow(copy _4, …)`, y después se dice que se ve con `rustc --emit=mir`.
DEBERÍA DECIR: O se copia lo que da esa orden (`_4 = AddWithOverflow(copy _3, const 1_i32)`, `assert(!move (_4.1: bool), …)`, `_1 = move (_4.0: i32)`, sin la línea `_4 = copy _3`), o se avisa de que en el archivo sale ya un poco simplificado.
CÓMO LO SÉ: Ejecutado con rustc 1.100.1. Lo del libro está sacado con `-Zunpretty=mir -Zmir-opt-level=0` (comprobaciones/17-verificador-i.ordenes), que en la versión estable no se puede usar. Los argumentos del texto siguen valiendo. En inglés está igual; no le he puesto entrada porque hay que decidir cuál de las dos cosas se hace.

### capitulos/18-abstraer.md · línea 122 y 233
DICE: «Cada número ocupa 4 casas», «Ya no cuenta números, sino casas», «Avanza 4 casas», «no leer nunca una casa que no es tuya».
DEBERÍA DECIR: «4 bytes», «sino bytes», «Avanza 4 bytes», «no leer nunca memoria que no es tuya».
CÓMO LO SÉ: Buscado «casas», «calle» y «portal» en todos los capítulos: la memoria como una calle con casas no se presenta en este libro, y en el capítulo 9 una casa es un `struct`. En inglés está igual, y ahí van las cuatro correcciones.

### capitulos/19-hilos.md · línea 399
DICE: «Desde la 3.14 hay también un Python sin turnos»
DEBERÍA DECIR: «Desde la 3.14 tiene soporte oficial un Python sin turnos» (existe desde la 3.13, como experimento).
CÓMO LO SÉ: Leído en el PEP 779, que es el enlace del propio texto: la fase I, experimental, es la 3.13; el PEP pone las condiciones para pasar a «officially supported». En inglés está igual.

### capitulos/18-abstraer.md · línea 93, 122, 125 y 314
DICE: «un closure», «el closure» (dos veces), «Los closures».
DEBERÍA DECIR: «una closure», «la closure», «Las closures».
CÓMO LO SÉ: Contado en todo el libro: en los capítulos 15, 19, 20, 24, 26 y 27 es siempre femenino; solo el 18 lo pone en masculino. (La línea 275 dice «tu closure… distinto de todos los demás»: también habría que revisarla.) No afecta al inglés.

## Capítulos 20 a 23 y laboratorio

- `capitulos/23-pruebas.md`, línea 260. Dice: «Y casi todo te lo puede arreglar él, con `cargo clippy --fix`». Debería decir: «Y una parte te la puede arreglar él». Comprobado: `cargo clippy --fix` arregla dos de las cuatro notas del programa (`return` y `== true`) y deja `&Vec` y el bucle. En inglés está igual (entrada propuesta arriba).
- `capitulos/23-pruebas.md`, línea 148, contra `capitulos/22-modulos.md`, línea 165. El 23 dice «`use super::*` trae todo lo del local de fuera»; el 22, en negrita, que `use` «**no trae nada**», que solo se apunta el teléfono. Debería decir: «`use super::*` se apunta el teléfono de todo lo del local de fuera». En inglés está igual (entrada propuesta arriba).
- `capitulos/22-modulos.md`, líneas 212 y 215 (`datos/trazas/22-modulos-4.json`). El visualizador dice que `panaderia.rs` existe, y la prosa, que rustc, si ve el archivo al lado, sugiere el `mod`. Pero la traza se grabó sin el archivo, y su mensaje es otro: `help: you might be missing a crate named panaderia`. Con el archivo delante, rustc 1.100.1 dice `help: to make use of source file bakery.rs, use mod bakery in this file to declare the module`. Lo he ejecutado de las dos maneras, y también está en `en/checks/22-modules-c.txt`. Debería volver a grabarse con el archivo en la carpeta. En inglés está igual, y no se arregla tocando el texto.
- `capitulos/laboratorio.md`, línea 47. Dice: `rustup +nightly component add miri`. Debería decir: `rustup toolchain install nightly --component miri`, como el capítulo 21 (línea 154). Comprobado con rustup 1.29.2 y un RUSTUP_HOME vacío: sin la nocturna, funciona solo gracias a la instalación automática, que rustup avisa de que va a quitar. En inglés está igual (entrada propuesta arriba).

## Capítulos 24 a 27

- `capitulos/24-frontera.md`, línea 92. Dice «Las cuatro sorpresas tienen la misma causa: Python no ha podido leer la firma de la función», y propone declarar `argtypes`. La cuarta, `divide(7, 0)`, es un pánico y no tiene que ver con la firma. Debería decir «las tres primeras», y avisar de que `argtypes` no lo arregla todo. Comprobado: con `argtypes = [c_int]` y `restype = c_int`, `doble(4294967301)` sigue dando 10 sin avisar, `doble(2.5)` sigue dando `ArgumentError` y `divide(7, 0)` sigue tirando Python (código 134); solo se arregla `media`. En inglés está igual (entrada de arriba).
- `capitulos/27-modulo.md`, línea 228. Dice que con una ABI estable anterior a la 3.10 «PyO3 no deja usar `&str` como argumento y habría que copiar el texto». Con pyo3 0.30.1, la versión del capítulo, sí deja: compila y copia el texto por su cuenta en cada llamada. Debería decir que lo acepta, pero copiándolo. Comprobado compilando con `abi3-py39` y `abi3-py310`: la dirección del `&str` está fuera y dentro del objeto de Python, y 100 llamadas con 2 MB tardan 82 y 2,8 ms. En inglés está igual (entrada de arriba). La respuesta del ejercicio 7 sigue valiendo; su pregunta («¿Por qué con `String` ya no haría falta Python 3.10?») pierde algo de fuerza, porque con `&str` tampoco es obligatorio.
- `capitulos/26-palabras.md`, línea 114. Dice «entre `¡` y `É` no hay nada: un trozo vacío». El trozo vacío es el que hay entre el principio del texto y `¡`; entre `¡` y `É` no sale ningún trozo. Comprobado en la traza 26-palabras-3 (el primer trozo es `[]` y el segundo, `[Él]`). En inglés ya está bien, pero no consta en `en/diferencias.txt`.
- `capitulos/26-palabras.md`, línea 12. Dice que Cervantes «leyó en un margen «Dulcinea del Toboso», los compró todos por medio real y buscó a un morisco». En la novela no sabe leer árabe: busca primero al morisco, es el morisco quien lee el margen, y después compra los cartapacios. Comprobado en la traducción de Ormsby (Gutenberg 5906). En inglés está corregido a medias (entrada de arriba).
- `capitulos/26-palabras.md`, línea 20 («El libro de C de esta colección acaba con un proyecto») y `capitulos/25-medir.md`, línea 299 («el último proyecto fue contar las palabras del Quijote»). El último proyecto del libro de C es el 27, «Proyecto: escribir tu propio malloc»; el de las palabras es el 26. Comprobado en `c-acinstitut/capitulos`. En inglés, el 26 ya está bien y el 25 no (entrada de arriba).
- `capitulos/25-medir.md`, líneas 142 a 147. El bloque de `divan` no compila tal cual: la función del banco se llama `a_mano`, igual que la que mide, así que dentro se llama a sí misma con un `&Vec<i32>` (E0308: expected `Bencher`, found `&Vec<i32>`). Haría falta `super::a_mano(…)` u otro nombre. Comprobado con un `Bencher` de mentira, sin instalar `divan`. En inglés está igual, con `by_hand`; no he puesto entrada porque es código y tendría que cambiar en los dos.
- `capitulos/25-medir.md`, líneas 111 y 116. Dice «mil medidas de la misma suma», pero `suma(black_box(&v))` no es la `suma(hasta: u64)` de los apartados 1 y 2, sino otra que suma los 100 000 números de un Vec (`apoyo/medidas/25-medir-1.rs`), y `v` no sale en el bloque. Bastaría con decir «de una suma más corta, la de un Vec». En inglés está igual.
- `capitulos/24-frontera.md`, línea 414. El mensaje de verdad lleva delante el archivo: `AttributeError: ./libfrontera.so: undefined symbol: triple`. Es un recorte, no un error. En inglés, igual.
