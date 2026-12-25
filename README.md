# Mirar y ver · Rust · cómo piensa tu código

[![DOI](https://zenodo.org/badge/github/1490549265.svg)](https://doi.org/10.5281/zenodo.25641613)

Libro interactivo para aprender Rust viendo cómo piensa cada programa: línea a línea, con la memoria a la vista y sabiendo de quién es cada dato. De Antonio Chanes Espigares, con la marca AC Institut. Se lee en **https://rust.antonychanes.com**.

Es parte de la colección «Mirar y ver», con los libros de Python, R, Julia, SageMath, Lean 4, MATLAB, SQL y C. Hecho con Jupyter Book 2 (MyST).

## Comprobado con Rust de verdad

Cada visualizador lleva justo encima su programa, en un bloque ```` ```rust ````. En cada push, GitHub instala **Rust 1.100.1** y **gdb** (`.github/workflows/rust.yml`):

1. `herramientas/extraer.py` saca los programas de los capítulos a `programas/`.
2. `herramientas/trazar.py` compila cada programa y guarda lo que dice el compilador, también en piezas (cada error con sus líneas y sus etiquetas). Si compila, lo ejecuta dos veces: solo, para guardar lo que escribe, y dentro de gdb con `herramientas/rastro_gdb.py`, que copia la pila y el montón después de cada línea. Las dos ejecuciones tienen que hacer lo mismo. Del MIR, la forma intermedia del compilador, saca los tipos y en qué línea se mueve cada valor. Todo queda en `datos/trazas/`.
3. `herramientas/comprobar.py` ejecuta las comprobaciones de cada capítulo (`comprobaciones/*.rs`): cada dato que afirma el texto y no sale en un visualizador.
4. `herramientas/coincide.py` falla si algo no coincide con lo guardado.

## Trabajar con el libro

Requisitos: Node 18 o superior y, para las trazas, Rust 1.100.1 (`rustup toolchain install 1.100.1`), gdb, un compilador de C y Python 3 (Linux x86-64; el libro se comprueba en Ubuntu 24.04).

```bash
npm ci                                 # instala MyST en la versión fijada
npx myst start                         # vista previa local
python3 herramientas/extraer.py        # programas de los capítulos
python3 herramientas/trazar.py         # trazas
python3 herramientas/comprobar.py      # comprobaciones
python3 herramientas/coincide.py       # ¿coincide con lo guardado?
```

Los enlaces entre libros («El mismo hilo en otros libros», `widgets/hilo.mjs`) se encienden solos cuando un libro se marca como publicado en la lista única de la colección, <https://mirar-y-ver.antonychanes.com/coleccion.json> (repositorio `achanesespigares/mirar-y-ver`).

## Cómo citarlo

Chanes Espigares, A. (2026). *Mirar y ver · Rust · cómo piensa tu código* (versión 0.1.0). AC Institut. <https://doi.org/10.5281/zenodo.25641614>

Ese DOI lleva siempre a la 0.1.0. Para recomendar el libro en general, usa <https://doi.org/10.5281/zenodo.25641613>, que lleva a la última versión.

## Licencia

Texto, diagramas y diseño: [CC BY-NC-ND 4.0](https://creativecommons.org/licenses/by-nc-nd/4.0/deed.es) © Antonio Chanes Espigares. Además, los programas de ejemplo del libro pueden copiarse, modificarse y compartirse libremente para aprender o enseñar.
